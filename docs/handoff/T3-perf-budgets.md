# T3 — Measure the four open Phase 6 performance budgets (B1–B4)

**Goal:** honest, reproducible measurements for B1–B4 in
`docs/phase6-performance-budgets.md`, each with method, machine, build, and
the number — then update the table and ROADMAP. Enforce with a measurement,
not a claim (ROADMAP Phase 6 task 4).

## The open budgets (from `docs/phase6-performance-budgets.md` §1)

| # | Budget | Target |
|---|--------|--------|
| B1 | idle CPU | ≈ 0 % |
| B2 | memory | < 120 MB |
| B3 | cold start | < 1.5 s |
| B4 | athan latency | < 300 ms |

(B5 city search and B6 mosque writes are already closed — don't re-measure
them as new work; cite PRs #10/#11.)

## Known facts that shape the measurements

- The app has a **1 s home tick** by design (countdown + athkar context).
  "Idle CPU ≈ 0 %" must be read as *average over time with the tick* — say so
  in the method note, don't pretend the tick doesn't exist.
- Release build is mandatory for all four numbers; debug numbers are
  meaningless. Build with the same profile the user will run
  (`cargo build --release`).
- The machine is this one: Windows 11, note CPU/RAM model in the doc
  (`wmic cpu get name` / `systeminfo`). Numbers are machine-bound — the
  table should record the machine, like the Phase 5 baselines did.

## Suggested protocol (adapt, but record exactly what you did)

- **B1 idle CPU:** launch release app, Riyadh defaults, let it sit 5 min,
  sample the process's CPU % every few seconds (Task Manager export,
  `typeperf`, or PowerShell `Get-Counter`) → report mean + max. Expect a
  small sawtooth from the 1 s tick; the budget question is whether the
  *average* stays ≈ 0.
- **B2 memory:** same run, sample Private Bytes / working set after 10 min
  idle and after opening settings/calendar/athkar once each → report
  steady-state + worst-case. Compare to 120 MB.
- **B3 cold start:** kill all tawadu processes, measure from launch (e.g.
  `Measure-Command { Start-Process }` + first-paint log line if one exists,
  or `TAWADU_DEBUG_*` timing hooks if `main.rs` already logs first tick)
  to the window being interactable. Repeat 3×, report best/median. If there
  is no first-paint log line, that's a finding — add a debug log line (small
  PR) or measure to tray-icon-ready and say so.
- **B4 athan latency:** event → first audible audio. Use a pre-alert with
  a generated chime or a voice pack; trigger via the debug env vars
  (`TAWADU_DEBUG_BANNER_MS`, a fake `TAWADU_DEBUG_NOW` near a prayer time)
  and time from trigger to first sample out (an oscilloscope is overkill;
  a recorded wav or the engine's own callback timing is fine if it exists).
  Check `crates/tawadu-audio` for an existing latency/timing hook before
  inventing one.

## Rules

- **Never estimate or copy a plausible number.** If a measurement is
  unreliable, say "not reliably measured, method X failed because Y" — that
  is an acceptable row, a guess is not.
- If a budget is missed: that's a legitimate finding. Write it up with the
  number and the breakdown (like the Phase 5 `riyadh` 73.8 ms breakdown in
  the same doc) and stop — fixing it is a new task, not part of this one.
- Update the table Status cells (e.g. `measured 2026-12-… — 2.1 % avg
  (machine: …)`), add a short method+results section, tick the ROADMAP
  Phase 6 task 4 box for the measured subset, PR → merge.

## Verification

- Every number in the doc has its method + machine + build next to it.
- Green gate on the branch (a debug log line, if added, must not break it).
