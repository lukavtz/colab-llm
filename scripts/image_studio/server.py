import base64
import io
import os
import pathlib
import random
import threading
import time
import torch
import uvicorn
from diffusers import DiffusionPipeline, EulerAncestralDiscreteScheduler
from fastapi import FastAPI, Header, HTTPException
from fastapi.responses import HTMLResponse, JSONResponse
from pydantic import BaseModel

MODEL_ID = os.environ.get("WAI_MODEL_ID", "dhead/wai-nsfw-illustrious-sdxl-v140-sdxl")
API_KEY = os.environ.get("WAI_API_KEY", "").strip()
PORT = int(os.environ.get("WAI_PORT", "7860"))
INDEX_HTML = pathlib.Path("/content/studio/index.html").read_text(encoding="utf-8")

app = FastAPI(title="WAI Studio")
pipe = None
gpu_lock = threading.Lock()


class GenRequest(BaseModel):
    prompt: str
    negative_prompt: str = "lowres, bad anatomy, bad hands, worst quality, low quality, blurry, watermark, text"
    width: int = 1024
    height: int = 1024
    steps: int = 24
    cfg: float = 6.0
    seed: int = -1


@app.on_event("startup")
def load_model():
    global pipe
    print(f"Loading {MODEL_ID}...", flush=True)
    t0 = time.time()
    p = DiffusionPipeline.from_pretrained(
        MODEL_ID,
        torch_dtype=torch.float16,
        use_safetensors=True,
    )
    p.scheduler = EulerAncestralDiscreteScheduler.from_config(p.scheduler.config)
    p.to("cuda")
    p.set_progress_bar_config(disable=True)
    pipe = p
    print(f"Model ready in {time.time() - t0:.1f}s!", flush=True)


@app.get("/", response_class=HTMLResponse)
def index():
    return INDEX_HTML


@app.get("/api/health")
def health():
    total = torch.cuda.get_device_properties(0).total_memory / 1e9
    used = torch.cuda.memory_allocated(0) / 1e9
    return {
        "ok": pipe is not None,
        "model": MODEL_ID,
        "gpu": torch.cuda.get_device_name(0),
        "vram_used_gb": round(used, 1),
        "vram_total_gb": round(total, 1),
    }


@app.post("/api/generate")
def generate(req: GenRequest, x_api_key: str = Header(default="")):
    if API_KEY and x_api_key != API_KEY:
        raise HTTPException(status_code=401, detail="Invalid API key")
    if pipe is None:
        raise HTTPException(status_code=503, detail="Model still loading")

    w = max(512, min(1536, (req.width // 64) * 64))
    h = max(512, min(1536, (req.height // 64) * 64))
    steps = max(8, min(50, req.steps))
    cfg = max(1.0, min(15.0, req.cfg))
    seed = req.seed if req.seed >= 0 else random.randint(0, 2**31 - 1)

    with gpu_lock:
        t0 = time.time()
        img = pipe(
            prompt=req.prompt,
            negative_prompt=req.negative_prompt,
            width=w,
            height=h,
            num_inference_steps=steps,
            guidance_scale=cfg,
            generator=torch.Generator("cuda").manual_seed(seed),
        ).images[0]
        elapsed = round(time.time() - t0, 2)

    buf = io.BytesIO()
    img.save(buf, format="PNG")
    b64 = base64.b64encode(buf.getvalue()).decode("ascii")
    return JSONResponse({
        "image_base64": b64,
        "width": w,
        "height": h,
        "steps": steps,
        "cfg": cfg,
        "seed": seed,
        "elapsed_s": elapsed,
    })


if __name__ == "__main__":
    uvicorn.run(app, host="127.0.0.1", port=PORT, log_level="warning")
