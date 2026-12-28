import os, subprocess, time, re
from pathlib import Path
import psutil

REPO = Path(__file__).resolve().parent.parent
APP = REPO / "target" / "release" / "tawadu-app.exe"
LOG = REPO / "scratch" / "bench-athan-app.log"
APPDATA = Path(os.environ.get("APPDATA_BENCH", str(REPO / "scratch" / "bench_home2" / "appdata")))
LOCALAPPDATA = Path(os.environ.get("LOCALAPPDATA_BENCH", str(REPO / "scratch" / "bench_home2" / "local")))

APPDATA.mkdir(parents=True, exist_ok=True)
LOCALAPPDATA.mkdir(parents=True, exist_ok=True)

# Maghrib 17:04 Riyadh = 14:04Z today; start 25 s before it.
BASE = "2026-12-04T14:03:40Z"
EVENT = "2026-12-04T14:04:00Z"

env = dict(os.environ)
env.update({
    "APPDATA": str(APPDATA),
    "LOCALAPPDATA": str(LOCALAPPDATA),
    "RUST_LOG": "info",
    "TAWADU_DEBUG_NOW": BASE,
    "TAWADU_DEBUG_AUTOQUIT_MS": "80000",
    "TAWADU_DEBUG_BANNER_MS": "1500",
    "TAWADU_DEBUG_MAX_SLICE_MS": "1000",
})
log = open(LOG, "w", encoding="utf-8")
t0 = time.time()
proc = subprocess.Popen([str(APP)], env=env, stdout=log, stderr=subprocess.STDOUT, close_fds=True)
print("pid", proc.pid, "t0", t0)

fired = False
while True:
    time.sleep(0.5)
    try:
        proc.poll()
        p = psutil.Process(proc.pid)
    except psutil.NoSuchProcess:
        break
    content = LOG.read_text(encoding="utf-8", errors="ignore")
    lines = content.splitlines()
    for ln in lines:
        if "firing" in ln:
            print("FIRED:", ln)
            fired = True
    if fired:
        time.sleep(1.5)
        break
    if proc.poll() is not None:
        break

print("done t=", time.time() - t0)
print("--- log tail ---")
print(LOG.read_text(encoding="utf-8", errors="ignore")[-3000:])
