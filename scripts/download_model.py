import os
import pathlib
import time
from huggingface_hub import hf_hub_download

REPO = os.environ["COLAB_LLM_REPO"]
SHARD1 = os.environ["COLAB_LLM_SHARD1"]
NGRAM = os.environ.get("COLAB_LLM_NGRAM", "").strip()
DRAFT_FILE = os.environ.get("COLAB_LLM_DRAFT_FILE", "").strip()
MODELS = pathlib.Path("/content/models")
MODELS.mkdir(parents=True, exist_ok=True)

t0 = time.time()
print(f"Checking/downloading {SHARD1}...", flush=True)
shard1 = pathlib.Path(hf_hub_download(REPO, SHARD1, local_dir=MODELS))
print(f"Shard 1 ready in {time.time() - t0:.1f}s ({shard1.stat().st_size / 1e9:.2f} GB)", flush=True)

if NGRAM:
    t1 = time.time()
    print(f"Checking/downloading {NGRAM}...", flush=True)
    ngram = pathlib.Path(hf_hub_download(REPO, NGRAM, local_dir=MODELS))
    print(f"N-gram ready in {time.time() - t1:.1f}s ({ngram.stat().st_size / 1e9:.2f} GB)", flush=True)
    shard2 = shard1.with_name(shard1.name.replace("-00001-of-00002", "-00002-of-00002"))
    if shard2.is_symlink() or shard2.exists():
        shard2.unlink()
    shard2.symlink_to(ngram)
    print(f"Symlink: {shard2.name} -> {ngram}", flush=True)

if DRAFT_FILE:
    t2 = time.time()
    print(f"Checking/downloading draft model {DRAFT_FILE}...", flush=True)
    draft = pathlib.Path(hf_hub_download(REPO, DRAFT_FILE, local_dir=MODELS))
    print(f"Draft ready in {time.time() - t2:.1f}s ({draft.stat().st_size / 1e9:.2f} GB)", flush=True)

print(f"MODEL_PATH={shard1}", flush=True)
