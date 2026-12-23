import os
import pathlib
import subprocess
import urllib.request

SERVER = pathlib.Path("/content/llama-server")
SERVER_URL = os.environ.get("COLAB_LLM_SERVER_URL", "").strip()

if not SERVER.exists():
    if SERVER_URL:
        print(f"Downloading llama-server from {SERVER_URL}...", flush=True)
        urllib.request.urlretrieve(SERVER_URL, str(SERVER))
        print(f"Downloaded {SERVER.stat().st_size / 1e6:.1f} MB", flush=True)
    else:
        raise FileNotFoundError("llama-server not found on VM and no server_binary_url configured")
else:
    print(f"llama-server already present ({SERVER.stat().st_size / 1e6:.1f} MB)", flush=True)

SERVER.chmod(0o755)

ver = subprocess.run([str(SERVER), "--version"], capture_output=True, text=True)
print((ver.stdout or ver.stderr).strip(), flush=True)

devs = subprocess.run([str(SERVER), "--list-devices"], capture_output=True, text=True)
print((devs.stdout or devs.stderr).strip(), flush=True)
if devs.returncode != 0:
    raise RuntimeError("llama-server failed --list-devices")
