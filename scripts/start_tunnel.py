import json
import os
import pathlib
import re
import shutil
import subprocess
import time
import urllib.error
import urllib.request
from openai import OpenAI

PORT = int(os.environ.get("COLAB_LLM_PORT", "11434"))
ALIAS = os.environ.get("COLAB_LLM_ALIAS", "qwen4-35b-a3b")
API_KEY = pathlib.Path("/content/api_key.txt").read_text().strip()
CF_LOG = pathlib.Path("/content/cloudflared.log")
CF_BIN = pathlib.Path("/content/cloudflared")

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
proc = subprocess.Popen(
    [str(CF_BIN), "tunnel", "--no-autoupdate", "--url", f"http://127.0.0.1:{PORT}"],
    stdin=subprocess.DEVNULL,
    stdout=cf_log_f,
    stderr=subprocess.STDOUT,
    start_new_session=True,
)
cf_log_f.close()

tunnel_url = None
pattern = re.compile(r"https://[a-zA-Z0-9-]+\.trycloudflare\.com")
for _ in range(60):
    if proc.poll() is not None:
        raise RuntimeError("cloudflared exited early:\n" + CF_LOG.read_text(errors="replace"))
    m = pattern.search(CF_LOG.read_text(errors="replace"))
    if m:
        tunnel_url = m.group(0)
        break
    time.sleep(1)

if not tunnel_url:
    raise RuntimeError("Timed out waiting for trycloudflare URL")

base_url = tunnel_url + "/v1"
pathlib.Path("/content/base_url.txt").write_text(base_url + "\n")
print(f"Tunnel started: {base_url}", flush=True)

time.sleep(5)
unauth_status = None
for _ in range(10):
    try:
        urllib.request.urlopen(f"{base_url}/models", timeout=10)
        unauth_status = 200
        break
    except urllib.error.HTTPError as e:
        unauth_status = e.code
        break
    except Exception:
        time.sleep(3)

client = OpenAI(base_url=base_url, api_key=API_KEY)
t0 = time.time()
resp = client.chat.completions.create(
    model=ALIAS,
    messages=[{"role": "user", "content": "Reply with one short word: OK"}],
    max_tokens=32,
)
dt = time.time() - t0
toks = resp.usage.completion_tokens if resp.usage else 0
tps = round(toks / max(dt, 0.1), 1)

result = {
    "base_url": base_url,
    "tunnel_pid": proc.pid,
    "unauth_status": unauth_status,
    "test_toks": toks,
    "test_secs": round(dt, 2),
    "test_tps": tps,
}
print(f"TUNNEL_READY_JSON={json.dumps(result)}", flush=True)
