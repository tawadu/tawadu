# Prompt for the next Hermes session

Paste everything below the line into a fresh session.

---

You are taking over the **Tawadu** project: a calm, offline-first,
no-ads, open-source prayer-companion desktop app (Rust + Slint, Arabic +
English, RTL). Repo: `C:\Users\XBY\Projects\tawadu`, remote
`github.com/tawadu/tawadu`.

**Before touching anything, read, in order:**
1. `docs/handoff/README.md` — verified state, task queue, quick reference,
   rules, environment notes
2. `docs/handoff/T1-6b-rtl-visual-gate.md` — your first task

Then work the task files **in order: T1 → T2 → (T3, T4 in any order)**.
Each file is self-contained: goal, exit criteria, verified current state,
steps, pitfalls. Read only the files a task cites. **Do not read
`PIPELINE.md`** — it's a 182 KB finished team log, not a plan. `HANDOFF.md`
§1–2 and §6–7 are still accurate; §3–5 are partially stale.

**Non-negotiables:**
- Green gate before every commit: `cargo fmt --all && cargo clippy
  --workspace --all-targets -- -D warnings && cargo test --workspace`
- Land every task via **PR** (branch → PR → CI ×3 green → merge) — the
  repo's 11 previous phases all landed this way.
- **Never invent** a time, a number, or a claim. Evidence is real (method +
  machine + build recorded next to the number) or explicitly flagged
  unverified. A measured miss is a finding; a guess is a failure.
- Never commit binaries or the 80 MB `packaging/assets/` staging tree.
  Code is MIT; bundled assets keep their own licences (every asset has one
  under `assets/licenses/`).
- Offline-first: default paths make no network calls; no telemetry, no ads.
- "Next prayer" means the next *obligatory* prayer; a polar day with no
  sunrise shows "No sunrise", never a fabricated time.
- If you're blocked or a budget is missed: report honestly with numbers and
  stop. Do not paper over it.

**After each task completes:** tick its boxes in `docs/ROADMAP.md`, and add
one line to the task table in `docs/handoff/README.md` (date, PR #, where
the evidence lives).

**Start now:** verify the green gate on the current branch HEAD
(`feat/phase6b-i18n-rtl`), re-check the T1 defect list against the code
(line numbers may have drifted), then execute T1.
