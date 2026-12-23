import json
import pathlib
import re
import subprocess
import urllib.request

data = {
    "gpu_name": "Unknown",
    "vram_used_mb": 0,
    "vram_total_mb": 0,
    "ram_used_gb": 0.0,
    "ram_total_gb": 0.0,
    "llama_pid": None,
    "tunnel_pid": None,
    "llama_healthy": False,
    "base_url": None,
    "last_prompt_tps": None,
    "last_gen_tps": None,
}

# GPU
try:
    out = subprocess.run(
        ["nvidia-smi", "--query-gpu=name,memory.used,memory.total", "--format=csv,noheader,nounits"],
        capture_output=True, text=True, timeout=5,
    ).stdout.strip().splitlines()[0]
    parts = [p.strip() for p in out.split(",")]
    data["gpu_name"] = parts[0]
    data["vram_used_mb"] = int(float(parts[1]))
    data["vram_total_mb"] = int(float(parts[2]))
except Exception:
    pass

# RAM
try:
    out = subprocess.run(["free", "-m"], capture_output=True, text=True, timeout=5).stdout
    for line in out.splitlines():
        if line.startswith("Mem:"):
            cols = line.split()
            data["ram_total_gb"] = round(int(cols[1]) / 1024.0, 1)
            data["ram_used_gb"] = round(int(cols[2]) / 1024.0, 1)
            break
except Exception:
    pass

# PIDs
try:
    out = subprocess.run(["pgrep", "-f", "/content/llama-server"], capture_output=True, text=True).stdout.strip()
    if not out:
        out = subprocess.run(["pgrep", "-f", "/content/studio/server.py"], capture_output=True, text=True).stdout.strip()
    if out:
        data["llama_pid"] = int(out.splitlines()[0])
except Exception:
    pass

try:
    out = subprocess.run(["pgrep", "-f", "cloudflared tunnel"], capture_output=True, text=True).stdout.strip()
    if out:
        data["tunnel_pid"] = int(out.splitlines()[0])
except Exception:
    pass

# Health (LLM port 11434 or Image Studio port 7860)
try:
    with urllib.request.urlopen("http://127.0.0.1:11434/health", timeout=2) as r:
        data["llama_healthy"] = (r.status == 200)
except Exception:
    try:
        with urllib.request.urlopen("http://127.0.0.1:7860/api/health", timeout=2) as r:
            body = r.read().decode("utf-8", "replace")
            data["llama_healthy"] = ('"ok":true' in body.replace(" ", ""))
    except Exception:
        pass

# Base URL
url_file = pathlib.Path("/content/base_url.txt")
if url_file.exists():
    val = url_file.read_text().strip()
    if val:
        data["base_url"] = val

# Last tok/s from llama-server.log
log_file = pathlib.Path("/content/llama-server.log")
if log_file.exists():
    tail = log_file.read_text(errors="replace")[-16000:]
    pm = re.findall(r"prompt eval time\s*=\s*[\d.]+\s*ms\s*/\s*\d+\s*tokens\s*\([^,]+,\s*([\d.]+)\s*tokens per second\)", tail)
    em = re.findall(r"(?<!prompt )eval time\s*=\s*[\d.]+\s*ms\s*/\s*\d+\s*tokens\s*\([^,]+,\s*([\d.]+)\s*tokens per second\)", tail)
    if pm:
        data["last_prompt_tps"] = float(pm[-1])
    if em:
        data["last_gen_tps"] = float(em[-1])

print(f"METRICS_JSON={json.dumps(data)}", flush=True)
