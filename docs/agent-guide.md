# Agent guide — working on Tawadu

This file is the front door for **any** contributor or coding agent (local model,
cloud model, or human) picking up this repository. Read it before touching code.
It tells you what the project is, where everything lives, the one command gate
your change must pass, and the conventions that are not obvious from the source.

> Root `AGENTS.md` is intentionally not created from an agent session; this
> guide is the maintained copy. If you add a root `AGENTS.md`, make it point here.

---

## 1. What this is

Tawadu (تواضع) is a calm, offline-first prayer companion: prayer times, adhan
audio with voice packs, mosque iqamah profiles, athkar, Hijri calendar, tray +
notifications. Rust workspace with a Slint desktop UI. No network, no account,
no telemetry.

**Current release v0.2.0.** What is next is [`ROADMAP.md`](ROADMAP.md) §7 and
nothing else.

**Read these next, in this order:**

1. [`ROADMAP.md`](ROADMAP.md) — §1 is the current state, §7 is the only
   next-steps list, §4 is the pitfalls, §6 is the open debt.
2. [`architecture.md`](architecture.md) — core concepts, correctness rules,
   Slint gotchas, `TAWADU_DEBUG_*` knobs, and the app module map.
3. [`README.md`](README.md) — the documentation index: every doc, and whether
   it is canonical, reference or archive.

Phase 6.5 (`archive/phase6-5-clarity-plan.md`) is **complete and archived** —
land/decision history only, released as v0.2.0; do not pick work from it. The
delivered phases are tabulated in [`ROADMAP.md`](ROADMAP.md) §3, and the
release-by-release record is [`../CHANGELOG.md`](../CHANGELOG.md).

When a document and the code disagree, the code wins — and fix the document in
the same change.

---

## 2. Repository map

```
crates/tawadu-core/     pure logic, platform-free (shared with future mobile shell)
    prayer.rs           adhan-based calculation (methods, madhab, high-lat, rounding)
    scheduler.rs        day timeline: prayers, iqamah, pre-alerts, athkar windows
    athkar.rs           corpus + context windows + progress math
    mosques.rs          MosqueProfile, effective_iqamah (active → legacy → none)
    settings.rs         Settings model (serde default for every new field)
    storage.rs          SQLite schema + migrations (SCHEMA_VERSION 5: meta, settings, fired, athkar_progress, mosque_profiles)
    time.rs             TimeFormat, format_time/parse_time (the ONLY clock formatter)
    notify.rs           should_notify policy (quiet hours; athan is essential)
    locations.rs, cities.rs, hijri.rs, qibla.rs

crates/tawadu-audio/    audio engine + voice packs (NO UI types)
    engine.rs           rodio thread, PlayRequest/PlaybackPlan, hard stop
    routing.rs          per-event voice resolution (Default → pack → built-in chime)
    edit.rs, render.rs  trim/fade math + non-destructive render cache
    library.rs, import.rs, manifest.rs, probe.rs, bundled.rs, chime.rs, sequence.rs

crates/tawadu-app/      desktop shell — the binary
    main.rs             BOOT ONLY: parse CLI, load settings/storage, build AppState,
                        create window, start timers, run event loop
    state.rs            AppState + UI substates (AthkarUi, PickerUi, CalendarUi),
                        SaveDebounce, PlaybackSession
    callbacks.rs        every Slint callback handler (`wire`, `wire_audio`)
    debug_hooks.rs      TAWADU_DEBUG_* startup overrides + timed QA knobs (off by default)
    runtime.rs          controlled clock, scheduler thread, notifications, logging, fonts
    home.rs             home render + pure helpers (hhmm, day, next_iqamah, reminder preview)
    settings_ui.rs      settings / Sound page / credits renderers, pack & voice builders, import worker
    athkar_ui.rs        athkar state refresh (tick), view model builder
    calendar_ui.rs      Hijri/Gregorian calendar view model
    mosque.rs           mosque editor save (save_mosque_editor), legacy-iqamah migration
    picker.rs           city search worker + location apply
    playback.rs         shared playback session (in-app bar, tray Stop, scheduler)
    theme.rs            theme tokens → `Palette` global
    i18n.rs             Fluent service: load catalogs, `tr(key, args)`
    i18n_apply.rs       pushes every AppI18n string (one `set_*` per key)
    tray.rs, autostart.rs, gps.rs, restore.rs, cli.rs, util.rs
    tests.rs            unit tests for the shell (cfg(test))

ui/main.slint           all screens + `AppI18n` global + `Palette` fallbacks
ui/types.slint          structs shared with Rust (AthkarItemView, MosqueProfile, …)
locales/{en,ar}/*.ftl   GENERATED catalogs — never edit by hand
docs/*-ui-strings.md    bilingual copy tables — the source of truth for strings
scripts/gen_locales.py  turns the string docs into the .ftl catalogs
scripts/                city DB builder, corpus/audio verifiers, bench scripts
assets/                 bundled fonts, athkar corpus, cities.db, voices, licences
design/                 brand tokens + style-guide.html (look & feel is a feature)
screenshots/            visual-gate captures (phase6/rtl/…)
packaging/              Windows NSIS installer + build script
docs/README.md          documentation index (canonical | reference | archive)
docs/ROADMAP.md, docs/architecture.md, docs/adr/0001-0002
docs/archive/           superseded proposals, audits and plans — history, not plans

Scratch / generated (gitignored): target/, scratch/, dist/, artifacts/, *.log
```

**Dependency direction is one-way:** `tawadu-app → tawadu-audio → tawadu-core`.
Never add a UI or platform type to `tawadu-core`. Never let `tawadu-audio` read
settings storage; routing is pure over `(installed packs, AudioSettings)`.

---

## 3. The gate — one command, must be green before any commit

```bash
cd ~/Projects/tawadu
cargo fmt --all -- --check && \
cargo clippy --workspace --all-targets -- -D warnings && \
cargo test --workspace
```

- If `fmt --check` fails run `cargo fmt --all` and re-run the gate.
- `clippy -D warnings` is strict: no new warnings, no `#[allow]` unless you
  explain it in a comment.
- CI runs the same three steps on ubuntu / windows / macOS
  (`.github/workflows/ci.yml`); the tray lifecycle test launches the real GUI
  binary, so on Linux it runs under xvfb with a stub SNI watcher.
- **Run the gate; CI is the source of truth.** No document in this repo carries a
  hardcoded test count — it goes stale the moment a test is added. The count is
  whatever `cargo test --workspace` prints and whatever the CI badge in
  [`../README.md`](../README.md) reports. When a test is added or removed, nothing
  in the docs needs updating; if you find a hardcoded count, delete it.

**Windows pitfalls**

- The shell is **bash** (git-bash), not PowerShell. Use POSIX syntax.
- A running `tawadu-app.exe` locks `target/debug/tawadu-app.exe`: `cargo build`
  fails with "Access denied" and a stale binary then looks like a regression.
  Check the exe timestamp after building, or kill the app first (announce it
  before closing a window the user may be running).
- Pass native programs forward-slash paths (`C:/Users/...`), not `/c/...`.
- Write scratch probes to `$TMPDIR`, not `/tmp`.
- **Blank window in a screenshot capture** is usually the GPU renderer on this
  desktop, not your change: verify against the committed build before
  debugging, and launch the app with `SLINT_BACKEND=winit-software` for QA
  captures (pixel-identical for static screens). Combine it with the
  `TAWADU_DEBUG_VIEW` / `TAWADU_DEBUG_ATHKAR_SCREEN` knobs to reach a specific
  screen; QA capture scripts are not kept in the repo.

---

## 4. How a change is done here

1. **Pick the task from the plan**, not from your imagination. The current
   release is **v0.2.0** (see [`../CHANGELOG.md`](../CHANGELOG.md)); the only
   next-steps list is [`ROADMAP.md`](ROADMAP.md) §7. Phase 6.5 and the other
   delivered phases are history — the plan that drove them is in
   `docs/archive/` and is not a source of work.
2. **Write the pure logic in core first with tests** (RED → GREEN). The task
   description says what to assert; the "Definition of done" lives in the task,
   not in an archived plan.
3. **Then the app wiring**: state (`state.rs`) → callback(s) (`callbacks.rs`)
   → renderer (`*_ui.rs`) → Slint (`ui/main.slint`, `ui/types.slint`).
4. **Strings**: never hardcode a visible English/Arabic literal in Rust or
   Slint. Add the key to the right `docs/*-ui-strings.md` §4 table (EN + AR
   columns, one script per value), expose it as an `AppI18n` property, and set
   it in `i18n_apply.rs`. Then regenerate:
   ```bash
   python3 scripts/gen_locales.py        # rewrites locales/**/*.ftl + manifest.json
   ```
   The i18n parity test and the wiring test (`tests/i18n_wiring.rs` — every `AppI18n.*` read by Slint must have a `g.set_*` call in `src/i18n_apply.rs`, and every setter must target a declared property) guard this.
5. **Run the gate**, then **look at the UI** (a real desktop or the
   `TAWADU_DEBUG_VIEW=…` screenshot capture) in English and Arabic, Plaster and
   Ink. Slint RTL/Arabic shaping is only true when you see it.
6. **Update the records in the same change**: add the user-visible change to
   `CHANGELOG.md` under `[Unreleased]`; refresh `docs/ROADMAP.md` §1 (current
   state) and, if you closed or opened something, §6/§7; update
   `docs/architecture.md` when a concept, module or rule moved; update
   `docs/attribution.md` for any new asset. Never write a test count into a
   document.
7. **Commit** small and green: `feat(phase6.5): phase 3 — athkar session` style.
   The repo convention is branch → PR → CI ×3 → merge; the maintainer may also
   land commits directly on `main`.

---

## 5. UI / Slint conventions that are not obvious

Read `docs/architecture.md` § "Slint UI notes" — every bullet there was learned
from a real bug. The short list:

- Rust owns all state; Slint only reports edits through callbacks. Nothing in
  `.slint` persists anything.
- Every page is an `if (page == "…") : …` block in `ui/main.slint`. RTL screens
  are written as separate `if (AppI18n.rtl)` / `if (!AppI18n.rtl)` blocks —
  follow that pattern for new components.
- Arabic and Latin never share one `text:` string (bidi reorders them). Use
  separate `Text` runs or compose in Rust.
- Structs crossing the Rust↔Slint boundary are declared in `ui/types.slint` and
  imported by `ui/main.slint`.
- Timers must not rebuild expensive models. The 1 s tick updates the countdown
  text and the athkar card only; rebuilds happen when `dirty`/state changes.
- Window is designed at **980×620**. Content that can grow scrolls inside a
  designated `Flickable`/region, not by resizing the page.

---

## 6. Controlled clock & QA knobs (all off by default)

`TAWADU_DEBUG_NOW` (RFC 3339 base), `TAWADU_DEBUG_TIME_SCALE`, `TAWADU_DEBUG_VIEW`
(home/settings/calendar/athkar/city-picker/credits), `TAWADU_DEBUG_SETTINGS_SECTION`,
`TAWADU_DEBUG_LANG`, `TAWADU_DEBUG_THEME`, `TAWADU_DEBUG_SEARCH_QUERY`,
`TAWADU_DEBUG_BANNER_MS`, `TAWADU_DEBUG_MAX_SLICE_MS`,
`TAWADU_DEBUG_AUTOCLOSE_MS`, `TAWADU_DEBUG_AUTOQUIT_MS`,
`TAWADU_DEBUG_TOUCH_SETTING_MS`, `TAWADU_DEBUG_RAMADAN_REQUEST_MS`,
`TAWADU_DEBUG_RAMADAN_ON_MS`, `TAWADU_DEBUG_HOW_COMPUTED_MS`, `TAWADU_DEBUG_SOUND_EVENT`,
`TAWADU_DEBUG_SOUND_PACKS` (with `TAWADU_DEBUG_VIEW=sound`), `TAWADU_DEBUG_ATHKAR_SCREEN`,
`TAWADU_DEBUG_ATHKAR_CTX` (with `TAWADU_DEBUG_VIEW=athkar`).
They live in `runtime.rs` / `debug_hooks.rs`; `docs/architecture.md` has the table.

---

## 7. Hard rules (do not break these)

1. **Never invent a time.** High-latitude `None` stays `None`; the UI says `—`.
2. **Astronomy in UTC**, local offset added only at the edge.
3. **"Next prayer" means next obligatory prayer** (not sunrise).
4. **The athan is never suppressed** by quiet hours; other kinds may be.
5. **Never announce stale events** (>120 s late is dropped on purpose).
6. **One source of truth for iqamah**: mosque profiles own offsets; legacy
   `settings.iqamah` is a read-only fallback with an explicit label.
7. **Auto-save with explicit status** — no Save button mixed with live edits.
8. **Honest counters**: never show a fabricated progress number; never
   over-count past a target; morning/evening progress are independent.
9. **Assets need a licence entry** before they are committed.
10. **Data migrations are additive** (`serde(default)` / SQLite schema step),
    with a test loading the old blob/DB.
11. **No new runtime dependency** without a note in the change; no network call
    in any default path.
12. **Don't commit runtime artefacts** (`dist/`, `target/`, `scratch/`, logs,
    screenshots taken by a throwaway probe) — `.gitignore` covers the usual
    suspects; check `git status` before `git add -A`.
13. **Tests must never pair a fixed calendar date with wall-clock-relative
    production code.** Prefer injectable time: pass `now` / `day` in. A test that
    asserts `day = "2026-12-04"` while production prunes against `date('now')`
    passes on the day it is written and fails 30 days later — that is exactly
    how the athkar retention bug shipped (SQLite's UTC `date('now')` deleting rows
    written with a fixed day). If a code path needs "today", it takes it as an
    argument.
14. **Retention and pruning are relative to the caller's day**, never the wall
    clock: storage keeps what the caller says is today.

---

## 8. Where to look when something is wrong

| Symptom | Start here |
|---|---|
| A string stays English in Arabic | `i18n_apply.rs` (missing `set_*`), `tests/i18n_wiring.rs` |
| Time is wrong by an hour / day | `tawadu-core/src/prayer.rs` (UTC anchoring), `storage.rs` (old blob) |
| Notification did not fire | `notify.rs` policy, `runtime.rs` scheduler, `settings.notifications` |
| Audio silent | `routing.rs` resolution, `engine.rs` device, set `RUST_LOG=debug` |
| Tray/close behaviour | `tray.rs` + ADR 0002, `tests/tray_lifecycle.rs` |
| Settings "ignored" | `state.rs` debounce → `flush_save`; `settings_ui.rs` apply |
| Locale regeneration fails | `scripts/gen_locales.py` validation message names the offending key/doc |

Logs: `<data dir>/tawadu.log` on Windows (also stderr).
