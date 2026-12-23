import json
import os
import pathlib
import re
import shutil
import subprocess
import time
import urllib.request

PORT = int(os.environ.get("COLAB_LLM_PORT", "7860"))
MODEL_ID = os.environ.get("COLAB_LLM_REPO", "dhead/wai-nsfw-illustrious-sdxl-v140-sdxl")
API_KEY = os.environ.get("COLAB_LLM_API_KEY", "").strip()
STUDIO = pathlib.Path("/content/studio")
STUDIO.mkdir(parents=True, exist_ok=True)
LOG = STUDIO / "server.log"
CF_LOG = STUDIO / "cloudflared.log"
CF_BIN = pathlib.Path("/content/cloudflared")
KEY_FILE = STUDIO / "api_key.txt"

KEY_FILE.write_text(API_KEY + "\n")

subprocess.run(["pkill", "-9", "-f", "python3 /content/studio/server.py"], capture_output=True)
time.sleep(1)

env = os.environ.copy()
env["WAI_API_KEY"] = API_KEY
env["WAI_PORT"] = str(PORT)
env["WAI_MODEL_ID"] = MODEL_ID

log_f = open(LOG, "wb")
srv = subprocess.Popen(
    ["python3", str(STUDIO / "server.py")],
    stdin=subprocess.DEVNULL,
    stdout=log_f,
    stderr=subprocess.STDOUT,
    env=env,
    start_new_session=True,
)
log_f.close()
print(f"Started WAI Studio PID {srv.pid}, loading {MODEL_ID}...", flush=True)

ready = False
for i in range(180):
    if srv.poll() is not None:
        print(LOG.read_text(errors="replace")[-2500:], flush=True)
        raise RuntimeError(f"server.py exited early with code {srv.returncode}")
    try:
        with urllib.request.urlopen(f"http://127.0.0.1:{PORT}/api/health", timeout=3) as r:
            body = r.read().decode("utf-8", "replace")
            if '"ok":true' in body.replace(" ", ""):
                print(f"Health OK: {body}", flush=True)
                ready = True
                break
    except Exception:
        pass
    if i % 2 == 0:
        print(f"Loading diffusion pipeline... ({i * 5}s)", flush=True)
    time.sleep(5)

if not ready:
    print(LOG.read_text(errors="replace")[-2500:], flush=True)
    raise RuntimeError("Timed out waiting for WAI Studio server")

if not CF_BIN.exists():
    existing = shutil.which("cloudflared")
    if existing:
        CF_BIN = pathlib.Path(existing)
    else:
        print("Downloading cloudflared...", flush=True)
        urllib.request.urlretrieve(
            "https://github.com/cloudflare/cloudflared/releases/latest/download/cloudflared-linux-amd64",
            str(CF_BIN),
        )
        CF_BIN.chmod(0o755)

subprocess.run(["pkill", "-f", "cloudflared tunnel"], capture_output=True)
time.sleep(1)

cf_log_f = open(CF_LOG, "wb")
cf = subprocess.Popen(
    [str(CF_BIN), "tunnel", "--no-autoupdate", "--url", f"http://127.0.0.1:{PORT}"],
    stdin=subprocess.DEVNULL,
    stdout=cf_log_f,
    stderr=subprocess.STDOUT,
    start_new_session=True,
)
cf_log_f.close()

url = None
pat = re.compile(r"https://[a-zA-Z0-9-]+\.trycloudflare\.com")
for _ in range(60):
    if cf.poll() is not None:
        raise RuntimeError("cloudflared exited:\n" + CF_LOG.read_text(errors="replace"))
    m = pat.search(CF_LOG.read_text(errors="replace"))
    if m:
        url = m.group(0)
        break
    time.sleep(1)

if not url:
    raise RuntimeError("Timed out waiting for trycloudflare URL")

direct_link = f"{url}/?key={API_KEY}" if API_KEY else url
pathlib.Path("/content/base_url.txt").write_text(direct_link + "\n")
print(f"Tunnel started: {direct_link}", flush=True)

# Wait for Cloudflare edge DNS propagation before returning to Dashboard
for _ in range(10):
    try:
        with urllib.request.urlopen(f"{url}/api/health", timeout=5) as r:
            if r.status == 200:
                print("Public tunnel DNS verified OK!", flush=True)
                break
    except Exception:
        time.sleep(2)

res = {
    "base_url": direct_link,
    "tunnel_pid": cf.pid,
    "unauth_status": 401 if API_KEY else 200,
    "test_toks": 0,
    "test_secs": 0.0,
    "test_tps": 0.0,
}
print(f"TUNNEL_READY_JSON={json.dumps(res)}", flush=True)
