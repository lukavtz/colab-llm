import json
import os
import pathlib
import socket
import subprocess
import time
import urllib.request

SERVER = pathlib.Path("/content/llama-server")
MODELS = pathlib.Path("/content/models")
SHARD1_NAME = os.environ["COLAB_LLM_SHARD1"]
SHARD1 = MODELS / SHARD1_NAME
PORT = int(os.environ.get("COLAB_LLM_PORT", "11434"))
CTX = int(os.environ.get("COLAB_LLM_CTX", "49152"))
NP = int(os.environ.get("COLAB_LLM_NP", "3"))
KV_UNIFIED = os.environ.get("COLAB_LLM_KV_UNIFIED", "1") == "1"
KV_CACHE = os.environ.get("COLAB_LLM_KV_CACHE", "f16").strip()
ALIAS = os.environ.get("COLAB_LLM_ALIAS", "qwen4-35b-a3b")
API_KEY = os.environ["COLAB_LLM_API_KEY"].strip()
DRAFT_FILE = os.environ.get("COLAB_LLM_DRAFT_FILE", "").strip()
EXTRA_ARGS = os.environ.get("COLAB_LLM_EXTRA_ARGS", "").split()
LOG = pathlib.Path("/content/llama-server.log")

pathlib.Path("/content/api_key.txt").write_text(API_KEY + "\n")
SERVER.chmod(0o755)
assert SERVER.exists(), "llama-server not found"
assert SHARD1.exists(), f"Model shard not found: {SHARD1}"

subprocess.run(["pkill", "-9", "-f", "/content/llama-server"], capture_output=True)
for _ in range(20):
    s = socket.socket()
    try:
        s.connect(("127.0.0.1", PORT))
        s.close()
        time.sleep(0.5)
    except OSError:
        s.close()
        break

base_extra = []
if KV_UNIFIED:
    base_extra.append("--kv-unified")
if NP > 0:
    base_extra.extend(["-np", str(NP)])
if KV_CACHE and KV_CACHE != "f16":
    base_extra.extend(["-ctk", KV_CACHE, "-ctv", KV_CACHE])
if DRAFT_FILE:
    draft_path = MODELS / DRAFT_FILE
    if draft_path.exists():
        base_extra.extend(["-md", str(draft_path), "-ngld", "99"])
base_extra.extend(EXTRA_ARGS)

attempts = [
    {"ngl": "99" if DRAFT_FILE else "auto", "ctx": CTX, "extra": base_extra},
    {"ngl": "auto", "ctx": CTX, "extra": base_extra},
    {"ngl": "auto", "ctx": min(CTX, 32768), "extra": base_extra},
    {"ngl": "auto", "ctx": min(CTX, 32768), "extra": [*base_extra, "--n-cpu-moe", "999"]},
    {"ngl": 0, "ctx": min(CTX, 16384), "extra": []},
]

chosen = None
for n, a in enumerate(attempts, 1):
    cmd = [
        str(SERVER),
        "-m", str(SHARD1),
        "--alias", ALIAS,
        "--api-key", API_KEY,
        "-c", str(a["ctx"]),
        "--jinja",
        "--reasoning-format", "deepseek",
        "--host", "127.0.0.1",
        "--port", str(PORT),
        "-ngl", str(a["ngl"]),
        *a["extra"],
    ]
    safe = " ".join(API_KEY[:10] + "..." if x == API_KEY else x for x in cmd)
    print(f"Attempt {n}: {safe}", flush=True)
    log_f = open(LOG, "wb")
    proc = subprocess.Popen(
        cmd,
        stdin=subprocess.DEVNULL,
        stdout=log_f,
        stderr=subprocess.STDOUT,
        env=os.environ.copy(),
        start_new_session=True,
    )
    ready = False
    for i in range(90):
        if proc.poll() is not None:
            print(f"Exited early (code {proc.returncode})", flush=True)
            break
        try:
            with urllib.request.urlopen(f"http://127.0.0.1:{PORT}/health", timeout=2) as r:
                if r.status == 200:
                    ready = True
                    break
        except Exception:
            pass
        if i % 3 == 0:
            print(f"Loading model... ({(i + 1) * 3}s)", flush=True)
        time.sleep(3)
    log_f.close()
    if ready:
        chosen = {"pid": proc.pid, "ctx": a["ctx"], "ngl": str(a["ngl"]), "np": NP}
        print(f"SERVER_READY_JSON={json.dumps(chosen)}", flush=True)
        break
    print(LOG.read_text(errors="replace")[-1500:], flush=True)
    if proc.poll() is None:
        proc.terminate()
        try:
            proc.wait(15)
        except Exception:
            proc.kill()
else:
    raise RuntimeError("llama-server failed to start in all fallback modes")
