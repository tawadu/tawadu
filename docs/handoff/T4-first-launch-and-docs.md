# T4 — First-run experience, About page, and the stale-doc refresh

**Goal:** close ROADMAP Phase 6 task 6 ("a first-run experience and an in-app
about/licences page") and bring the docs back in line with reality (README,
ROADMAP boxes, HANDOFF, PIPELINE snapshot). Small, low-risk work — good second
session after T1, or parallel with T2/T3 on main.

## Part A — About / first-run (ROADMAP Phase 6 task 6)

What exists (verified): a **credits & licences page** already exists
(`credits-*` keys in `ui/main.slint`: "Credits and licences", fonts,
libraries, source labels — built in Phase 3). Themes (Plaster/Ink/Ramadan)
are real (`Theme` in `tawadu-core`, `apply_theme` in `main.rs`).

What's missing:
1. **About section** — where to put it is a design call, but the minimal bar:
   app name + version (from Cargo), a one-line description, links to the repo
   (`github.com/tawadu/tawadu`) and licence (MIT), and the credits/licences
   content. Natural home: a settings tab or a section inside the existing
   credits view. Keep the look-and-feel (design tokens, `Palette`,
   `RowText`/card patterns from `types.slint`) — this is a feature, not a
   coat of paint.
2. **First-run experience** — decide and build the smallest honest version.
   The app already: defaults to Riyadh (a defensible first run), asks
   opt-in questions at the right moments (autostart is opt-in, GPS is
   opt-in). A full onboarding wizard is probably overkill for this project's
   tone — the likely right answer is: *no wizard*; make first run *feel
   finished* (everything labelled, locale offered early, no empty dead
   space). **Document the decision** (ADR or ROADMAP note) either way —
   "we decided first-run is the polished default state" is a valid closure,
   but it has to be an explicit decision, not silence.
   - Either way: **first launch must work fully offline** (it does —
     offline-first is principle #1; just verify no network path fires).
3. All new strings go through the Fluent catalogs (en+ar) — no hardcoded
   literals (T1's gate rules apply).

## Part B — Stale-doc refresh

- **`README.md`** — currently says "Phase 1 in progress", 42 tests,
  `cargo test --no-run`. Rewrite: what the app is today (phases 1–6 state),
  features list, build/run instructions (green gate, `cargo run`), i18n,
  themes, city DB, packaging status, contributing pointer. ~70 lines, like
  the rest of this repo's docs.
- **`docs/ROADMAP.md`** — tick Phase 6 boxes as their task lands (task 2
  fonts: already done in main → tick with the 6B font commit reference;
  task 3 themes: verify the settings picker exists, tick or file the gap).
- **`HANDOFF.md` §3–5** — update "done / bugs / next steps" to the Phase 6
  state (keep §1–2, §6–7 as-is). §4's old bug list should list what's
  actually left (or point at `docs/handoff/`).
- **`PIPELINE.md`** — it's a finished team-pipeline log (last beat
  2026-11-21). Don't rewrite it; add one dated line under the status
  snapshot saying the pipeline log ended and `docs/handoff/` is the new
  starting point.
- **Dupes:** `docs/athkar-ui-strings.md` and
  `docs/athkar-ui-strings-needed.md` — check which is canonical, archive the
  other into `_Archive` or delete with a note (ask the user if unsure).

## Done-when

- About page exists, is in both locales, shows the real Cargo version.
- First-run decision is written down and first launch verified offline.
- README/ROADMAP/HANDOFF describe the app as it actually is; no "Phase 1 in
  progress" anywhere.
- Green gate; PR → CI ×3 green → merge.

## Pitfalls

- Version string: pull from `Cargo.toml` (build script or
  `CARGO_PKG_VERSION` in `main.rs`) — never hardcode twice.
- New slint strings: same rules as T1 (one script per run, `SharedString`,
  callbacks on the strong handle).
- Don't scope-creep the onboarding: the project's tone is *calm and quiet*.
  A first-run wizard with 4 steps is against the grain; document the
  restraint as the feature.
