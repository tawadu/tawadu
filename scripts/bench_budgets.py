#!/usr/bin/env python3
"""Measure the documented startup / idle performance budgets (B1-B3).

Targets come from docs/phase6-performance-budgets.md §1:
  B1 idle CPU    ~ 0 % of one core
  B2 memory      < 120 MB working set
  B3 cold start  < 1.5 s   (spawn -> the 'Tawadu starting' log line)

Usage:
  python3 scripts/bench_budgets.py            # measure + print (always exit 0)
  python3 scripts/bench_budgets.py --check    # exit 1 if a documented budget
                                              # is exceeded (or could not be
                                              # measured)

Windows-only: the harness launches target/release/tawadu-app.exe against a
throwaway APPDATA/LOCALAPPDATA under the system temp dir (never the repo's
scratch/). On any other platform it prints a notice and exits 0.
Requires psutil — see scripts/requirements.txt.
"""
from __future__ import annotations

import argparse
import os
import shutil
import subprocess
import sys
import tempfile
import time
from pathlib import Path

REPO = Path(__file__).resolve().parent.parent
APP = REPO / "target" / "release" / "tawadu-app.exe"

SAMPLE_INTERVAL_S = 0.25
AUTOQUIT_MS = 22000        # the app exits on its own; also bounds the loop
IDLE_WINDOW_S = 5.0        # idle CPU is averaged over the last N seconds
MAX_RUN_S = AUTOQUIT_MS / 1000.0 + 5.0  # hard cap if autoquit never fires

# Budgets — docs/phase6-performance-budgets.md §1.
BUDGET_COLD_START_S = 1.5   # B3
BUDGET_MEMORY_MB = 120.0    # B2 (peak working set)
# B1 is documented as "≈ 0 %". Measured baseline is ~1.5 % of one core, so the
# gate is set at 5 %: it catches a real regression without flaking on a noisy
# runner.
BUDGET_IDLE_CPU_PCT = 5.0


def idle_cpu_percent(samples: list[tuple[float, float, float]]) -> float | None:
    """Average CPU use (% of one core) over the last IDLE_WINDOW_S of samples."""
    if len(samples) < 2:
        return None
    cutoff = samples[-1][0] - IDLE_WINDOW_S
    window = [s for s in samples if s[0] >= cutoff]
    if len(window) < 2:
        window = samples[-2:]
    t0, _, cpu0 = window[0]
    t1, _, cpu1 = window[-1]
    if t1 <= t0:
        return None
    return (cpu1 - cpu0) / (t1 - t0) * 100.0


def main(argv: list[str] | None = None) -> int:
    ap = argparse.ArgumentParser(
        description="Measure Tawadu's documented startup/idle budgets (B1-B3)."
    )
    ap.add_argument(
        "--check",
        action="store_true",
        help="exit non-zero when a documented budget is exceeded or unmeasured",
    )
    args = ap.parse_args(argv)

    if sys.platform != "win32":
        print(f"bench_budgets: skipped — harness is Windows-only (host is {sys.platform})")
        return 0
    try:
        import psutil
    except ImportError:
        print(
            "bench_budgets: psutil is required (pip install -r scripts/requirements.txt)",
            file=sys.stderr,
        )
        return 2
    if not APP.is_file():
        print(
            f"bench_budgets: release binary not found: {APP}\n"
            "  build it first: cargo build --release --locked --bin tawadu-app",
            file=sys.stderr,
        )
        return 2

    workdir = Path(tempfile.mkdtemp(prefix="tawadu-bench-"))
    bench_appdata = workdir / "appdata"
    bench_local = workdir / "local"
    bench_appdata.mkdir(parents=True, exist_ok=True)
    bench_local.mkdir(parents=True, exist_ok=True)
    log_path = workdir / "bench-app.log"

    env = dict(os.environ)
    env["APPDATA"] = str(bench_appdata)
    env["LOCALAPPDATA"] = str(bench_local)
    env["RUST_LOG"] = "info"
    env["TAWADU_DEBUG_NOW"] = "2026-12-04T09:00:00Z"
    env["TAWADU_DEBUG_AUTOQUIT_MS"] = str(AUTOQUIT_MS)
    env["TAWADU_DEBUG_BANNER_MS"] = "100"

    samples: list[tuple[float, float, float]] = []
    t_starting: float | None = None
    proc: subprocess.Popen[bytes] | None = None
    try:
        # The child inherits the log handle; closing our copy right after
        # Popen (the `with` block) is safe and avoids leaking the descriptor.
        with open(log_path, "wb") as log_file:
            t0 = time.time()
            proc = subprocess.Popen(
                [str(APP)],
                env=env,
                stdout=log_file,
                stderr=subprocess.STDOUT,
                close_fds=True,
            )
            print(f"pid={proc.pid} t0={t0:.3f} log={log_path}")

            while proc.poll() is None:
                time.sleep(SAMPLE_INTERVAL_S)
                ts = time.time() - t0
                try:
                    p = psutil.Process(proc.pid)
                    mem = p.memory_info().rss / (1024 * 1024)
                    cpu = p.cpu_times().user + p.cpu_times().system
                except psutil.NoSuchProcess:
                    print("process exited")
                    break
                samples.append((ts, mem, cpu))
                if t_starting is None:
                    try:
                        content = log_path.read_text(encoding="utf-8", errors="ignore")
                    except OSError:
                        content = ""
                    if "Tawadu starting" in content:
                        t_starting = ts
                        print(f"[t={t_starting:.3f}s] 'Tawadu starting' logged")
                if ts > MAX_RUN_S:
                    print(f"autoquit did not fire within {MAX_RUN_S:.0f}s — terminating")
                    proc.terminate()
                    break
            try:
                proc.wait(timeout=10)
            except subprocess.TimeoutExpired:
                proc.kill()
    finally:
        if proc is not None and proc.poll() is None:
            proc.kill()
        # Temp dir only — nothing was written into the repo.
        shutil.rmtree(workdir, ignore_errors=True)

    peak_mem = max((m for _, m, _ in samples), default=0.0)
    cpu_pct = idle_cpu_percent(samples)

    print(f"t_starting={t_starting}")
    print(f"samples={len(samples)}")
    for ts, mem, cpu in samples:
        print(f"  t={ts:6.2f}s mem={mem:6.1f} MB cpu={cpu:.2f}s")

    # name, measured text, budget text, ok (None = not measured)
    results: list[tuple[str, str, str, bool | None]] = [
        (
            "cold start",
            "not measured" if t_starting is None else f"{t_starting:.3f} s",
            f"< {BUDGET_COLD_START_S:.1f} s",
            None if t_starting is None else t_starting < BUDGET_COLD_START_S,
        ),
        (
            "peak memory",
            f"{peak_mem:.1f} MB" if samples else "not measured",
            f"< {BUDGET_MEMORY_MB:.0f} MB",
            (peak_mem < BUDGET_MEMORY_MB) if samples else None,
        ),
        (
            "idle CPU (last {:g}s)".format(IDLE_WINDOW_S),
            "not measured" if cpu_pct is None else f"{cpu_pct:.2f} % of one core",
            f"~ 0 % (gate <= {BUDGET_IDLE_CPU_PCT:.0f} %)",
            None if cpu_pct is None else cpu_pct <= BUDGET_IDLE_CPU_PCT,
        ),
    ]

    print("")
    print(f"{'metric':<24}{'measured':<28}{'budget':<28}verdict")
    exceeded = 0
    for name, measured, budget, ok in results:
        verdict = "not measured" if ok is None else ("PASS" if ok else "EXCEEDED")
        if ok is False:
            exceeded += 1
        print(f"{name:<24}{measured:<28}{budget:<28}{verdict}")

    print("")
    if exceeded:
        print(f"BUDGET EXCEEDED: {exceeded} of {len(results)} documented budgets failed")
        return 1 if args.check else 0
    if any(ok is None for *_, ok in results):
        print("INCOMPLETE: at least one budget could not be measured")
        return 1 if args.check else 0
    print("all documented budgets met")
    return 0


if __name__ == "__main__":
    sys.exit(main())
