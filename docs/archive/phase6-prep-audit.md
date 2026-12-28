# Phase 6 prep — Sentinel audit

> **Archived** — land/decision history. Superseded by [ROADMAP.md](../ROADMAP.md) §7 (next steps) and [CHANGELOG.md](../../CHANGELOG.md).

> **Note:** citations to `PIPELINE.md` refer to the team's internal pipeline log,
> removed from the public repo on 2026-12-09 (it contained local paths and account
> details). A backup is held outside the repo by the maintainer.

Scope: docs-only audit of the Phase 6 prep pack on `main`. No product code, GUI, or
process changes. Evidence is file:line from the current working tree.

## Verdict

**The Phase 6 prep pack is safe to build on.** All four requested checks pass; the
open items below belong to Phase 6 task work, not to the prep pack.

## (a) B5/B6 measured-closed with PR numbers — PASS

- `docs/phase6-performance-budgets.md:19-20` — B5 (city search on UI thread,
  p95 < 16 ms) marked "closed — PR #10"; B6 (mosque profile writes, ≤ 1 write
  per pause) marked "closed — PR #11".
- `docs/phase6-performance-budgets.md:25-33` — PR #10 `07b87cc` (LIKE escaping,
  chunked `IN (…)`, worker thread; broad query `al` 17.8 → 1.3 ms) and PR #11
  (800 ms pause on the 200 ms tick, unconditional flush at quit/switch/remove,
  F4 gate untouched).
- `docs/phase6-performance-budgets.md:87-99` and `:140-156` — per-budget designs
  marked implemented; the WAL + `synchronous=NORMAL` option is explicitly
  measured and *not taken*, recorded as a decision.
- `PIPELINE.md:50` (10j/10k) — "Phase 6 prep — 7/7 DONE — COMPLETE", N10/N11 done
  at main `526c87f` with **PR #10 `07b87cc`** and **PR #11 `526c87f`**; budgets
  B5/B6 closed.
- `docs/ROADMAP.md:169-173` — task 4 points to the same budget document.

## (b) 129-key catalog + Ramadan suggest-then-confirm — PASS

- `PIPELINE.md:49` — N7 Ramadan **suggest-then-confirm**, mode description rendered,
  APPEARANCE row gated, manual enable path (PR #9 `1b73bdc`), catalog **126→129**,
  recorded as a user decision after a 2-1 panel split.
- `PIPELINE.md:23` — 129-key migration map + native-review queue assigned to Quill.
- `docs/ROADMAP.md:168` — Ramadan theme remains a user-selectable skin; no prep
  doc reverses the suggest-then-confirm decision.

## (c) Honest `None` / high-latitude rules intact — PASS

- `docs/ROADMAP.md:154` — Phase 5 exit: explain the rule, show `None` honestly.
- `docs/architecture.md:53` — high-latitude rules explicit; polar day/night never
  panics.
- `docs/phase5-city-sources.md:421` and `:499` — core returns `None` honestly
  (`crates/tawadu-core/src/prayer.rs:287-301`); show real coordinates, render
  `None` honestly, disambiguation never silent.
- `docs/phase5-ui-strings.md:47`, `:70`, `:177-185` — `None` display and
  high-latitude honesty shipped as strings; "rules explain, they do not rescue";
  the high-latitude rule label stays visible, not hidden.
- `docs/phase5-city-audit.md:94` and `PIPELINE.md:143` — licence/audit and merge
  evidence for high-latitude honesty UI (`7af9d43`).
- No Phase 6 prep document (`ROADMAP.md:161-179`,
  `phase6-performance-budgets.md`, `phase6-packaging-sources.md`) modifies these
  rules. Product code was not audited (docs-only scope); this is a prep-pack
  consistency check, not a runtime re-test.

## (d) No licensing/telemetry blocker in Scout's packaging ledger — PASS

`docs/phase6-packaging-sources.md` headings: `:20` verdict summary, `:38` Windows,
`:71` bundler ledger, `:85`/`:138` signing research (no decision), `:105` macOS,
`:153` Linux, `:180` asset obligations, `:207` offline/no-telemetry, `:223` open
decisions, `:238` dead ends.

- `:20-37` — all chosen tools USE-OK; unsigned distribution POSSIBLE on all three
  OSes, "no legal blocker found"; signing is INFORMATION ONLY (matches
  `docs/ROADMAP.md:174-175`: later, separately funded decision).
- `:207-222` — build-time-only network operations; runtime stays fully offline;
  "no telemetry" (no analytics/crash-reporting dependency added); do **not**
  enable AppImageUpdate; store distribution not selected.
- `:238-258` — gaps are honest and bounded: Inno Setup / RPM toolchain not
  primary-verified, volatile prices, Mac App Store out of scope, MoIA clearance
  recorded in `HANDOFF.md` §4. None blocks starting Phase 6.

Carry-forward conditions (not blockers): WiX OSMF binary EULA only above
US$10,000 annual gross revenue (user decision, or self-compile MS-RL source);
`assets/licenses/` + Credits screen must ship in every package (`:216`); AppImage
contents are the app author's responsibility.

## Open, but not prep blockers

- Enforcement benchmark for B5/B6 still owed — `docs/phase6-performance-budgets.md:160-172`;
  `PIPELINE.md:50` ("Owed: the enforcement benchmark").
- B1–B4 unmeasured (Phase 6 task 4 proper) — `phase6-performance-budgets.md:15-18`, `:178`.
- N8d accessible-label API absent in pinned Slint 1.19 — `PIPELINE.md:49`.

SENTINEL: APPROVE (phase 6 prep)
