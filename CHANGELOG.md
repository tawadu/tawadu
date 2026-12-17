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

- `docs/agent-guide.md` — the contributor/AI-agent front door (repo map, the
  gate command, workflow, hard rules, troubleshooting).
- `docs/phase6-5-clarity-plan.md` (§5.8–§5.11 record what actually landed and
  every deviation), `docs/ROADMAP.md`, `docs/architecture.md` updated.
- 345 workspace tests (core + audio + app including the real-GUI tray
  lifecycle test); `fmt` and `clippy -D warnings` clean; i18n parity guard
  (343 keys per locale, en = ar).
- Performance re-check on the release build: 0.26 s cold start, ~91–105 MB
  steady, idle CPU ≈ 1.5 % of one core — no regression.
- New captures in `screenshots/phase6-5/` (EN + AR, Plaster + Ink): home
  summary, athkar start/session/complete/review, Sound page, voice packs,
  Reminders, mosque editor.

### Upgrade notes

- Install over v0.1.x: your settings, mosque profiles and athkar progress are
  read as-is. Legacy global iqamah offsets appear as a migration card in
  Mosques → *Use as default mosque* (or leave them as the fallback).
- Nothing is sent anywhere; no account; no telemetry.

## [0.1.2] — earlier

Initial packaged desktop release: prayer times, adhan audio with voice packs,
athkar, Hijri calendar, tray + notifications (Windows installer + portable
zip).
