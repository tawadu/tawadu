# Changelog

All notable changes to Tawadu. Versioning follows semver for the desktop app.

## [0.2.0] — 2026-12-17

The "clarity and flow" release: the desktop app is calmer, more honest, and
much easier to use. No new runtime dependencies; settings stay additive
(a v0.1.x settings file opens unchanged).

### Concepts, stated plainly

- **Adhan vs Iqamah.** The adhan is the call to prayer (a pack's recitation).
  The iqamah is when the prayer starts — its own offsets, owned by each
  **mosque profile**. With no mosque chosen, the iqamah falls back to the
  built-in chime or the legacy setting, and says so. An iqamah is never an
  adhan replay by accident.
- **Alerts vs Mosques.** *Reminders* (Settings → Reminders) are what the app
  tells you and when: before adhan, at iqamah, at the athkar windows.
  *Mosques* hold only the iqamah offsets for a place. The duplicated iqamah
  steppers were removed from Reminders.

### Added

- **Athkar session** — a start screen with four sets (morning, evening,
  after-prayer, sleep) and honest per-set progress; one dhikr at a time with a
  large tap-to-count target that briefly shows *Done* and moves on by itself
  (rapid taps are ignored, never skip); a calm completion state; two-step
  reset confirmation; the full list kept as a **Review** view; and a home
  **Today** summary ("Athkar · N of 4 sets complete") whose rows open that set
  directly.
- **Sound page** — dedicated master-detail page: four events on the left
  (Adhan, Iqamah, Athkar, Alert chime) with the current voice and mode; on the
  right the voice detail (Default first — for Iqamah that row is the
  **Built-in chime**; packs with their reciter), a "What plays" line, an
  honest warning when a pack has no athkar clips, Sequential/Shuffle with
  *Reset to pack default*, event-aware **Preview / Stop**, and voice-pack
  management (import, remove, attribution, pack preview) as a sub-view. Only
  the voice list scrolls; the page never jumps when you pick a voice.
- **Reminder preview** — Reminders shows the actual next reminders derived
  from the scheduler ("Before adhan", "Iqamah"), so what you see is what will
  happen.
- **12/24-hour time format** setting (default 24h) used by every surface, the
  tray tooltip, the reminder preview and quiet hours; the countdown stays a
  duration.
- **Mosque editor** — name required, Arabic name optional, per-prayer iqamah
  offsets; names and offsets summarized readably per row; always-visible
  **Add mosque**.

### Changed

- **Settings** rebuilt as a two-pane layout: one decision per screen, a single
  auto-save model (no Save button; the footer shows *Saving… / Saved / Couldn't
  save*), explicit Done.
- **Stopping the adhan** is one action: the Stop button (in-app bar, tray, and
  Sound preview) silences whatever is playing immediately — the trim is now
  labelled as a **maximum length**, not the stop.
- **Iqamah offsets live only in Mosques.** Existing users get an explicit
  legacy migration card ("Use as default mosque"); the old setting is kept as
  a labelled read-only fallback until migrated.
- **High-latitude handling** shows `—` with an explanation instead of a
  made-up time, and the fine-tune controls moved next to the rule that uses
  them.

### Fixed

- Choosing a voice no longer collapses/reflows the page (the root cause — an
  inline-expanding list — was removed, not patched).
- Voice selections no longer touch volume, trim or playback mode.
- The Iqamah default row now reads **Built-in chime** everywhere.
- A removed voice pack falls back to the default with a clear status line.
- Stepper labels no longer clip ("Auto-stop after" in the Sound page).

### Documentation & QA

- `docs/development.md` (originally `agent-guide.md`) — the contributor guide (repo map, the
  gate command, workflow, hard rules, troubleshooting).
- `docs/archive/phase6-5-clarity-plan.md` (§5.8–§5.11 record what actually
  landed and every deviation), `docs/ROADMAP.md`, `docs/architecture.md`
  updated.
- The workspace suite (core + audio + app, including the real-GUI tray
  lifecycle test) green; `fmt` and `clippy -D warnings` clean; i18n parity
  guard (343 keys per locale, en = ar).
- Performance re-check on the release build: 0.26 s cold start, ~91–105 MB
  steady, idle CPU ≈ 1.5 % of one core — no regression.
- New captures in `docs/archive/screenshots/phase6-5/` (EN + AR, Plaster + Ink): home
  summary, athkar start/session/complete/review, Sound page, voice packs,
  Reminders, mosque editor.

### Upgrade notes

- Install over v0.1.x: your settings, mosque profiles and athkar progress are
  read as-is. Legacy global iqamah offsets appear as a migration card in
  Mosques → *Use as default mosque* (or leave them as the fallback).
- Nothing is sent anywhere; no account; no telemetry.

## [0.1.2] — 2026-12-06

Everything in 0.1.1, plus two fixes to how the app starts and how the installer
is built:

- The app launches **without a console window**; logs go to a file and stderr
  without panicking when there is no console.
- Packaging builds the release binary **before** checking that it exists (the
  installer no longer ships a stale or missing exe).

## [0.1.1] — 2026-12-05

- The Tawadu mark is embedded as the **Windows exe icon**.
- Formatting fix restoring a green `cargo fmt --check` in CI.

## [0.1.0] — 2026-12-05

First packaged public build: **Windows installer (NSIS) + portable zip**,
produced by the release workflow on a `v*` tag. It carried the Phase 6 feature
set: prayer times (all methods, high-latitude rules, per-prayer adjustments),
adhan audio with voice packs, athkar, Hijri calendar, tray + notifications,
offline-first with no account and no telemetry.

## [Unreleased]

A refactor pass over all three crates, the UI and the repository itself — no
new runtime dependencies, no data-format break (settings stay additive; an
older database opens unchanged).

### Repository & docs
- **Linux and macOS release packaging**: `packaging/scripts/build_linux_tarball.sh`
  (tarball with binary, `cities.db`, `.desktop`, icon) and the macOS `.app` zip
  job now run in `release.yml` alongside Windows, with one `SHA256SUMS`; see
  `packaging/README.md`. Scripts + workflow validated on Windows; not yet run
  on the real runners.
- **Logging default**: `env_logger` now defaults to `info` when `RUST_LOG` is
  unset, so `tawadu.log` is no longer empty on a healthy run.
- **Docs housekeeping**: `docs/agent-guide.md` is now `docs/development.md`;
  internal review-role names removed from docs; the README is redesigned with a
  hero banner (`design/readme-hero.png`) and a fresh 980×620 screenshot set in
  `screenshots/v0.2.0/`; older gate captures moved to
  `docs/archive/screenshots/`. The Add-mosque dialog now sizes to its content.

### Correctness

- **Athkar retention no longer reads the wall clock.** `record_athkar_repeat`
  prunes relative to the **caller-supplied local day** instead of SQLite's UTC
  `date('now')`, and the day just written is never deleted. Fixes the time bomb
  that turned 5 app tests and 2 core tests red on 2026-12-20 (fixed test dates
  paired with wall-clock-relative code) and that could delete real progress on
  a skewed device clock.
- **Prayer times are computed per civil day.** `prayer::compute_local` anchors
  on local noon so date-line zones (Pacific/Kiritimati UTC+14, Etc/GMT+12) stay
  on the requested civil date; app call sites use it.
- **Nested settings defaults.** Container-level `serde(default)` on nested
  settings structs, so adding a field can no longer turn an old settings blob
  into `LoadOutcome::Corrupt`.
- **Schema downgrade guard.** A database written by a newer schema version is
  refused instead of silently downgraded; its version marker stays untouched
  and is parsed strictly.
- **`parse_time` no longer guesses.** Ambiguous unmarked 12-hour input (`12:30`)
  is rejected instead of read as `00:30`.
- **City search ordering.** Population `ORDER BY` now runs before the `LIMIT`
  in the prefix and `LIKE` scans (a broad query keeps the largest cities).
- **The stored location is the single source of truth** — the legacy name
  lookup that could open `Paris, TX` as Paris, FR is gone.
- **One athkar-window table** (`athkar::WINDOWS`) drives both the scheduler's
  window events and `active_context()`; **AfterPrayer is now scheduled**
  (Dhuhr + 30) instead of being a context with no event. `Method::NAMED` is the
  single list for the variance figure (the picker and CLI keep their labelled
  tables); `provenance_from` reuses the day's computed times.
- **Audio safety** — one routing/sequence table (an athkar-only pack can no
  longer voice the athan and vice versa); render cache written atomically, with
  a format version in the key and a 512 MB oldest-first quota; the athan gets
  the built-in chime as an explicit floor; bundled packs materialise via
  staging + rename and always reload; pack reloads validate manifests (rejects
  path escapes, empty clips, missing checksums); zip import enforces
  entry/size/total limits with an RAII temp dir; manifest edit/fade values are
  bounded and saturating; a truncated decode is an honest unknown.

### Interface & experience
- **Brand mark in tray and taskbar**: the tray icon is rasterised from the brand
  arch-and-dot mark at runtime, the window/taskbar icon uses it, and the Windows
  executable embeds `assets/icons/tawadu.ico` (generated by
  `assets/icons/build_ico.py`) so shortcuts and the taskbar no longer show the
  default exe icon.

- **Visible fields everywhere**: a `LabeledField` component (border, fill,
  placeholder, focus ring, error slot) now replaces every bare `TextInput` —
  the mosque editor's name fields, quiet hours, city search and manual
  coordinates.
- **Home Qibla fact**: the home header shows the bearing to the Kaaba as a
  whole degree plus a localized 8-point cardinal word (`244° SW` /
  `جنوب غرب 244°`), re-derived when the location changes.
  `tawadu-core::qibla` exposes a language-free `Cardinal` enum (`cardinal_of`)
  while keeping `cardinal()` for existing callers; the app composes both runs
  through the Fluent catalog (10 new keys, 383 per locale).
- **Themed danger + contrast**: `Palette.danger` is themed for Plaster / Ink /
  Ramadan (≥ 4.5:1), opacity-based dimming is gone (day cells, disabled
  actions, GPS card use ink tokens), and all error text uses the danger colour.
- **City picker** scrolls; the results list stretches; "Enter coordinates
  manually" sits in the header so it is always reachable at 980×620.
- **Single header**: the home header renders only on Home (no double chrome on
  sub-pages), and an **Athkar** action now sits in the home header.
- **Athkar** session card fills the available height with a fixed reference
  footnote; the review view renders Arabic in Amiri 22px.
- **Hit targets** raised to ≥ 36 px (steppers, method rows, chips, pills,
  calendar chevrons, Today summary header).
- **Sound → Voice packs** has one Back and a 3-column pack grid; Sound preview
  toggles and preview flags follow the playback generation (no early clear).
- **Bilingual everywhere**: coordinate/timezone/mosque validation messages,
  quiet-hours rejection feedback and the tray tooltip/menu now come from the
  Fluent catalogs (no Arabic+Latin mixed string); the calendar selected-day and
  home reminder weekday/month names are localised; the "how these times are
  computed" strip is composed from Fluent keys in both languages (core returns
  language-free `ExplainFacts`).
- The dead mosque write-debounce subsystem (production-dead, self-referential
  tests) is removed; the real Done-save path is extracted to
  `mosque::save_mosque_editor` with real-path tests.
- Poisoned `AppState` locks recover with an error log (`state_lock`) instead of
  panicking every handler.

### Tooling, CI & packaging

- `rust-toolchain.toml` pins 1.96.0; CI adds `permissions: contents: read`,
  job timeouts, `--locked`, runs `scripts/verify_athkar_corpus.py` and the new
  `scripts/gen_locales.py --check` (383 keys per locale, 766 total).
- `release.yml` gates packaging on a tag == workspace-version check plus the
  full gate, pins NSIS, and emits `SHA256SUMS`.
- Installer writes HKCU `InstallDir` and the `Uninstall\Tawadu` key set so the
  app appears in Settings → Apps, hard-fails without `APP_VERSION`, and guards
  `RmDir /r`; macOS bundle substitutes the version from cargo metadata, builds
  `AppIcon.icns` when tools exist, ad-hoc codesigns; the non-functional AppImage
  script is removed; `build_windows.ps1` stages in `dist/` and cleans up;
  `scripts/clean.{sh,ps1}` (dry-run default); bench harness `--check`.
- 457 MB of untracked residue (old `dist/`, `artifacts/`, `packaging/stage/`,
  `scratch/`) removed.

### Documentation

- `docs/README.md` — a documentation index (canonical | reference | archive).
- Superseded proposals, audits and plans moved to `docs/archive/` with a banner
  naming what superseded them; `docs/athkar-ui-strings-needed.md` removed.
- `docs/ROADMAP.md` §1 rewritten as current state; `docs/architecture.md` core
  concepts rewritten to the shipped model (single player, no ducking/snooze/JSON
  export); `docs/development.md`, `SECURITY.md` (real report URL, false
  cargo-deny claim removed) and `docs/attribution.md` (bundled CC0 packs)
  corrected; `CHANGELOG.md` gains 0.1.0 / 0.1.1 / 0.1.2 entries.


[Unreleased]: https://github.com/tawadu/tawadu/compare/v0.2.0...HEAD
[0.2.0]: https://github.com/tawadu/tawadu/compare/v0.1.2...v0.2.0
[0.1.2]: https://github.com/tawadu/tawadu/compare/v0.1.1...v0.1.2
[0.1.1]: https://github.com/tawadu/tawadu/compare/v0.1.0...v0.1.1
[0.1.0]: https://github.com/tawadu/tawadu/releases/tag/v0.1.0
