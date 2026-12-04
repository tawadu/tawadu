import os, subprocess, time, sys
from pathlib import Path
import psutil

REPO = Path(__file__).resolve().parent.parent
APP = REPO / "target" / "release" / "tawadu-app.exe"
LOG = REPO / "scratch" / "bench-app.log"
BENCH_APPDATA = Path(os.environ.get("APPDATA_BENCH", str(REPO / "scratch" / "bench_home" / "appdata")))
BENCH_LOCAL = Path(os.environ.get("LOCALAPPDATA_BENCH", str(REPO / "scratch" / "bench_home" / "local")))
BENCH_APPDATA.mkdir(parents=True, exist_ok=True)
BENCH_LOCAL.mkdir(parents=True, exist_ok=True)

env = dict(os.environ)
env["APPDATA"] = str(BENCH_APPDATA)
env["LOCALAPPDATA"] = str(BENCH_LOCAL)
env["RUST_LOG"] = "info"
env["TAWADU_DEBUG_NOW"] = "2026-12-04T09:00:00Z"
env["TAWADU_DEBUG_AUTOQUIT_MS"] = "22000"
env["TAWADU_DEBUG_BANNER_MS"] = "100"

log_file = open(LOG, "w", encoding="utf-8")
t0 = time.time()
proc = subprocess.Popen([str(APP)], env=env, stdout=log_file, stderr=subprocess.STDOUT, close_fds=True)
print(f"pid={proc.pid} t0={t0:.3f}")
log_file.flush()

samples = []
t_starting = None
while True:
    time.sleep(0.25)
    try:
        p = psutil.Process(proc.pid)
    except psutil.NoSuchProcess:
        print("process exited")
        break
    mem = p.memory_info().rss / (1024*1024)
    cpu = p.cpu_times().user + p.cpu_times().system
    samples.append((time.time() - t0, mem, cpu))
    try:
        content = LOG.read_text(encoding="utf-8", errors="ignore")
    except Exception:
        content = ""
    if t_starting is None and "Tawadu starting" in content:
        t_starting = time.time() - t0
        print(f"[t={t_starting:.3f}s] 'Tawadu starting' logged")
    if proc.poll() is not None:
        break

time.sleep(0.5)
print(f"t_starting={t_starting}")
print(f"samples={len(samples)}")
for ts, mem, cpu in samples:
    print(f"  t={ts:6.2f}s mem={mem:6.1f} MB cpu={cpu:.2f}s")
