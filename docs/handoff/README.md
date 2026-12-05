# Tawadu — handoff for the next session

> Written 2026-12-03 (verified on disk, not from memory). This folder is the
> starting point for a fresh Hermes session. **Read this file, then exactly one
> task file, then only the files that task file cites.** Do not read
> `PIPELINE.md` (182 KB of finished heartbeat log) or the whole repo — the
> state below is verified.

## Repo state (verified 2026-12-03)

- Working tree: `C:\Users\XBY\Projects\tawadu`, remote `github.com/tawadu/tawadu`
  (branch `feat/phase6b-i18n-rtl`, HEAD `7da098e`).
- `main` is at `3174534` (6B font bundling). The working branch is **exactly one
  commit ahead of main, unmerged**: `7da098e` "6B visual gate: i18n application +
  RTL layout pass on UI" (adds `AppI18n` global with 241 keys, i18n applied in
  `main.rs`, RTL mirror passes, 5 AR screenshots S1/S2/S3/S4/S6).
- **Green gate verified on HEAD this session**: `cargo fmt --all --check` ✓,
  `cargo clippy --workspace --all-targets -- -D warnings` ✓,
  `cargo test --workspace` ✓ (124 core + app suites, 0 failed).
- **Untracked (in-progress, NOT committed): `packaging/`** — NSIS script, WiX
  XML, build scripts, an 80 MB staging copy of assets, and a built
  `tawadu-app.exe`. `artifacts/` and `dist/` exist and are empty. **Never commit
  the staging binaries or the 80 MB tree** (`.gitignore` covers `*.exe` and
  `dist/` only — the `.db`/`.ttf`/`.ogg` staging copies are NOT ignored).
- CI (`.github/workflows/ci.yml`): fmt + clippy `-D warnings` + `cargo test`
  on ubuntu/windows/macos, on push to main + PRs + manual dispatch. **No
  packaging job exists.**
- Phases 1–5 are done and merged (PRs #1–11 all MERGED, none open). Phase 6
  status: **6A (Fluent i18n) done → in main. 6B (visual gate) in progress on
  this branch. 6C (packaging) started, untracked. Performance budgets 2 of 6
  measured. First-launch/About docs not done. README is stale.**

## Task queue (in order)

| # | File | Task | Gate |
|---|------|------|------|
| T1 | `T1-6b-rtl-visual-gate.md` | Finish the Phase 6B RTL visual gate and merge `feat/phase6b-i18n-rtl` → main | Blocks everything else |
| T2 | `T2-6c-packaging.md` | Windows NSIS installer (build, install-verify, evidence), macOS/Linux flagged or CI-packaged | Needs main current |
| T3 | `T3-perf-budgets.md` | Measure the 4 remaining Phase 6 performance budgets | Independent; any time |
| T4 | `T4-first-launch-and-docs.md` | First-launch/About/licenses page, README + ROADMAP + stale-doc refresh | Independent; any time |

T1 first — it is the gate. T3/T4 can proceed on main in parallel with T2
after the merge.

> **2026-12-04 session (PR #12 open, NOT merged):** Added Ink dark-theme AR
> captures (home/settings/athkar), Ramadan-theme home capture (debug clock
> 2027-02-20 = هـ 1448 رمضان 13), L2 restart read-back PASS (ar+ink persist
> through a clean restart, log+DB confirm), L3 missing-key honest fallback
> verified (no debug log emitted — placeholder only). Remaining cells that
> block merge: L3 (debug-log half), L6 (S5 results + S8 empty + EN S4/S6/S7),
> M6 (in-app AR→EN toggle), T5, T8, N3, C4 (theme switch), H3 (modal),
> H5 Ramadan banner, E2/E3/E4, T6 (flag). Working tree = `3c40925`
> (docs+screenshots only, all pushed). App STOPPED; scratch profiles live in
> `scratch/gate-*` / `l2-home` / `l3-home` / `ramadan-home`.
> GUI clicks via computer_use: Slint publishes no internal AX nodes; only
> raw screenshot-coord×1.27→native clicks work, and window origin shifts
> between launches — re-derive coordinates per launch; calendar/settings
> navigation is unreliable, so banner/modal/toggle cells remain blocked.

## Quick reference

- **Green gate** (run before every commit): `cargo fmt --all && cargo clippy
  --workspace --all-targets -- -D warnings && cargo test --workspace`
- **Run the app**: `cargo run --release` (debug build is fine; release for
  perf work). Settings DB on Windows: `%APPDATA%\tawadu\tawadu.db`.
- **Debug env vars**: `TAWADU_DEBUG_NOW` (fake now), `TAWADU_DEBUG_TIME_SCALE`
  (fake clock speed), `TAWADU_DEBUG_BANNER_MS`, `TAWADU_DEBUG_AUTOCLOSE_MS`,
  `TAWADU_DEBUG_AUTOQUIT_MS`, `TAWADU_DEBUG_MAX_SLICE_MS`,
  `TAWADU_DEBUG_TOUCH_SETTING_MS`, `TAWADU_DEBUG_VIEW` (open a page at startup:
  home/settings/calendar/athkar/city-picker/credits — mirrors the on_open_*
  handlers; dev knob for reliable screenshots, same pattern as
  TAWADU_DEBUG_LANG), `TAWADU_DEBUG_SEARCH_QUERY` (city-picker: submits a
  query through the real debounce → worker path — pair with
  TAWADU_DEBUG_VIEW=city-picker), `TAWADU_DEBUG_HOW_COMPUTED_MS` (single-shot
  timer: opens the "How these times are computed" expander at N ms),
  `TAWADU_DEBUG_RAMADAN_REQUEST_MS` / `TAWADU_DEBUG_RAMADAN_ON_MS` (open the
  Ramadan confirm card / simulate the confirm — pair with
  TAWADU_DEBUG_VIEW=calendar). Use `TAWADU_DEBUG_NOW` for the Tromsø (S7) and
  empty-state (S8) screenshots.
- **Screenshots**: name them `screenshots/phase6/rtl/S{n}-{lang}-{platform}.png`
  (e.g. `S7-ar-plaster-win.png`). Plaster = placeholder strings; plaster shots
  do NOT count as gate PASS evidence — the gate needs real i18n strings.
- **Assets keep their own licences** — every bundled asset has a licence file
  under `assets/licenses/`; never commit an asset without one.
- **Conventions**: all previous phases landed via **PR** (11 merged PRs);
  follow the same (branch → PR → CI ×3 green → merge). Code is MIT; see
  `HANDOFF.md` §1 for the eight project principles (offline-first, no invented
  times, "next prayer" = next *obligatory* prayer, per-prayer adjustments, …).

## Stale-doc map (do not trust without re-checking)

| Doc | State |
|-----|-------|
| `README.md` | **Stale** — says "Phase 1 in progress", 42 tests, `cargo test --no-run` |
| `HANDOFF.md` §1–2, §6–7 | Still accurate (goals, stack, conventions, quick ref) |
| `HANDOFF.md` §3–5 (done / bugs / next steps) | **Partially stale** (2026-11-19; 6B/6C moved on) |
| `PIPELINE.md` status snapshot | Stale (last beat 2026-11-21) — it's a log, not a plan |
| `docs/ROADMAP.md` | Plan of record — Phase 6 checkboxes need updating as tasks land |

## Environment notes (this machine)

- Windows 11, Git Bash as shell. `terminal` runs bash, but **native tools
  (cargo, gh, python) do NOT get MSYS path conversion** — pass
  `C:/Users/XBY/Projects/tawadu`-style paths, not `/c/Users/...`.
- `gh` CLI is authenticated (the `gh pr list` above worked).
- Rust toolchain is installed; a warm `cargo` build takes a few minutes.
- No macOS/Linux machine available here — anything requiring them is a
  **flag or a CI job**, not something you can verify locally.
