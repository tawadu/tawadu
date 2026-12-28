# Architecture

Tawadu is three crates plus a Slint interface. The rule that shapes everything:
**the core is pure logic — no UI, no platform types — so it can be shared with a
future mobile shell.**

> New here? Start with [`development.md`](development.md): the repo map, the
> gate command, the hard rules. The full document list is [`README.md`](README.md).
> This file is the architecture reference behind it.

```
crates/tawadu-core     pure logic        (prayer, scheduler, locations, hijri, qibla, athkar, settings, storage)
crates/tawadu-audio    audio engine      (one player, render cache, voice-pack routing/import/edit, chime)
crates/tawadu-app      desktop shell     (Slint UI, tray, notifications, scheduler wiring)
ui/                    .slint components and themes
assets/                voices, athkar corpus, fonts, licences, cities.db
design/                brand & visual style (tokens are the source of truth)
```

## Core concepts

- **Timeline** — for a date + location + method, an ordered list of absolute
  events: the five prayers, sunrise, `iqamah_<prayer>` (offset), athkar windows
  (morning / evening / sleep / after-prayer) and pre-alerts (`−N` minutes).
- **Scheduler** — computes the next event, sleeps until it, fires it, recomputes.
  Recomputes on start-up, location/method change, settings change, system clock
  change, **wake from sleep**, and every midnight. `Timeline::due` sweeps
  `(watermark, now]` after a wake, so an alert missed while asleep is not
  dropped; a fired-event ledger (SQLite table `fired`) prevents double-firing
  and repeat-firing after a restart.
- **Prayer times per civil day** — `prayer::compute_local` anchors each day on
  local noon so date-line zones (UTC+14, UTC−12) stay on the requested civil
  date. `adhan` returns bare UTC clock readings, so `prayer.rs` resolves each
  reading to the right absolute instant (see *Calculation backend*).
- **Playback session** — one session at a time, owned by the shell
  (`PlaybackSession` in `state.rs`): `idle → playing → stopped`. Stop is a hard
  stop that silences the player immediately; the configured trim is a
  **maximum length**, not the stop. There is no snooze, dismiss or post-athan
  dua step — the model is start, stop, done.
- **Audio engine (`tawadu-audio`)** — a **single** `rodio` player driven by a
  command channel (`play`, `stop`, `set-volume`, `shutdown`) with **one master
  volume**. It is not a multi-channel mixer: nothing ducks, nothing mixes, and
  there is no output-device selection. Clips are rendered non-destructively on
  demand (trim / fade) into a cache keyed by
  `(source sha256, edit, stop_after_ms)`, so edits never rewrite a pack's bytes.
  Routing is pure over `(AudioSettings, &[InstalledPack])`; the **alert chime
  and iqamah have a licence-free floor** — the built-in generated chime
  (`crates/tawadu-audio/src/chime.rs`, synthesised, no asset) — so an iqamah
  never silently falls through to an adhan pack.
- **Voice-pack editor** — decode → trim → fade → (resample) → concatenate → encode,
  entirely offline. See [voice-pack-format.md](voice-pack-format.md).
- **Persistence** — SQLite (`meta`, `settings`, `fired`, `athkar_progress`,
  `mosque_profiles`). There is no history table and no JSON export; settings are
  a versioned JSON blob with `serde(default)` on the whole nested structure, so
  an older blob still loads when a field is added. A database written by a newer
  schema version is refused rather than downgraded.
- **Storage never consults a wall clock for retention.** Athkar retention prunes
  relative to the **caller-supplied local day** (`record_athkar_repeat(…, day)`),
  not SQLite's UTC `date('now')` — the day being written is never deleted. The
  only clock read in the storage layer stamps `updated_at` metadata; it never
  decides what is kept.
- **Qibla (`tawadu-core/src/qibla.rs`) — wired on Home.** `bearing_to_kaaba`
  and the language-free `Cardinal` / `cardinal_of` API live in core; the app
  maps the cardinal to a localized word (8 Fluent keys) and renders the
  home-header fact (`244° SW` / `جنوب غرب 244°`). `cardinal()` keeps the short
  Latin letter code for tests. The module stays platform- and copy-free.

## Desktop shell module map (`tawadu-app`)

`main.rs` is the boot sequence only (CLI, settings/storage load, `AppState`,
window, timers, event loop). Everything else lives in one module per concern:

| Module | Owns |
|---|---|
| `state.rs` | `AppState`, `SaveDebounce`, `PlaybackSession`, UI substates (`AthkarUi`, `PickerUi`, `CalendarUi`) |
| `callbacks.rs` | Every Slint callback handler: `wire` (pages/settings/mosques/picker/athkar/calendar) and `wire_audio` |
| `debug_hooks.rs` | `TAWADU_DEBUG_*` startup view override + timed QA knobs |
| `runtime.rs` | Controlled clock (`now()`), scheduler thread, notifications, fonts, logging, single instance |
| `home.rs` | Home render + pure helpers (`hhmm`, `day`, `next_iqamah_text`, `reminder_preview`, `iqamah_helper`) |
| `settings_ui.rs` | Settings / Sound / credits renderers, pack & voice rows, import worker, removed-pack fallback |
| `athkar_ui.rs` | Athkar tick/refresh + view model builder + localized context labels |
| `calendar_ui.rs` | Hijri/Gregorian calendar view model |
| `mosque.rs` | Mosque editor save (`save_mosque_editor`), activation, legacy-iqamah migration |
| `picker.rs` | City-search worker, results, `apply_location` |
| `playback.rs` | Shared playback session helpers (`begin_playback`, `stop_playback`, labels) |
| `theme.rs` | Theme tokens → `Palette` global + `TAWADU_DEBUG_THEME` override |
| `i18n.rs` / `i18n_apply.rs` | Fluent service / pushing every `AppI18n` string |
| `tray.rs`, `autostart.rs`, `gps.rs`, `restore.rs`, `cli.rs`, `util.rs` | Platform integrations and small helpers |
| `tests.rs` | Unit tests for the shell (`#[cfg(test)] mod tests`); `tests/i18n_wiring.rs` and `tests/tray_lifecycle.rs` are integration tests |

Rules for new code: pure helpers that can be tested headlessly go in the
module that owns the concern (not in `callbacks.rs`); state lives in `state.rs`;
a renderer never persists; `main.rs` never grows a feature.

## Calculation backend

`adhan` 0.2 computes the times. It exposes every knob — method, madhab,
high-latitude rule, rounding, shafaq, polar-circle resolution — so `PrayerConfig`
maps onto it directly. Twelve named methods plus `Custom` (own Fajr/Isha angles).

`adhan` returns UTC **clock readings with no date attached**, so `prayer.rs`
reconstructs the absolute instant by anchoring each reading to the day's transit:
a reading that belongs to the previous UTC day (anywhere far enough east, e.g.
Auckland) steps back, and one that belongs to the next day steps forward.
`compute_local` builds on that to keep the whole day on the local civil date.

## Known limitations

- **The city database is the full bundled GeoNames derivation** — 172,046 cities,
  807,552 search aliases, IANA timezones (see
  [`phase5-city-sources.md`](phase5-city-sources.md)). Search is offline over
  that bundle; there is no online lookup.
- **macOS and Linux release packaging is new and lightly tested.** CI builds and
  tests both and the release workflow produces a `.app` zip and a Linux tarball
  from the next tag; neither has a full visual/RTL gate on those platforms yet.
- Inside the polar circles a time can be genuinely undefined (the midnight sun has
  no sunrise). `PrayerTimes` holds `Option`s for exactly that reason and the UI
  shows `—`.
- **Qibla has no desktop surface** (see above).
- Cold start is measured to the backend's log line, not first paint; there is no
  first-frame instrumentation.

## Correctness rules (non-negotiable)

1. Astronomy is computed in **UTC**; local offsets are added only at the edge.
2. High-latitude rules are explicit; polar day/night never panics.
3. The countdown is anchored to a wall clock and ticked monotonically — no drift.
4. Audio and IO never block the UI thread.
5. Everything fails soft: no audio device → notification only; no city database →
   manual entry; no network → fully functional.
6. **Never announce stale prayers**: events more than 120 s late are intentionally
   dropped, never announced. A 20-min-late athan is worse than silence; the home
   screen still shows the correct next prayer.
7. **Time is injected** into calculation and storage paths: "now" is a parameter,
   never a clock read inside a module. A fixed-date test must never depend on the
   wall clock — see [`ROADMAP.md`](ROADMAP.md) §4.

## Platform integration

| Concern | Crate | Notes |
|---|---|---|
| Tray | `tray-icon` | Linux needs AppIndicator/StatusNotifier |
| Notifications | `notify-rust` | Windows/macOS/Linux; always keep an in-app fallback |
| Autostart | `auto-launch` | |
| Single instance | `single-instance` | |
| File dialogs | `rfd` | |
| Hotkeys | `global-hotkey` | X11 caveat on Linux |

## Slint UI notes (learned the hard way)

- **A `Text` inside a fixed-height `Rectangle` must set `height: parent.height`**;
  `vertical-alignment: center` alone centres within the text's own box and glyphs sit
  high.
- **Arabic and Latin never share one `text:` string.** Bidi reorders them (a hijri
  date rendered as `Riyadh · 1448 جمادى الآخرة 8 · الرياض`). Use separate `Text` runs.
- **A `Rectangle` outside a layout with no `height` fills its parent** — that is how
  the banner once became a 360×620 slab.
- **Layouts default to `alignment: Stretch`**, so a short column's cards inflate to a
  tall column's height. Set `alignment: start` when you want natural heights.
- **A `global` declared in an *imported* file is inlined away** and unreachable from
  Rust. Declare it in the compiled root (`ui/main.slint`) to get a `global_*` accessor.
- **Component definitions must precede their use** in the file.
- Callbacks take **unnamed** parameters; `component X extends Y` → `inherits Y`;
  `TextInput.edited` takes **no arguments** and you read `self.text`; use `SharedString`
  in callback closures; callbacks must be registered on the **strong** handle while
  closures capture a `Weak`.
- The settings page is inside a `Flickable` because the cards outgrow the window; the
  Sound page scrolls only its voice list so selecting a voice never reflows the page.
- RTL screens are written as separate `if (AppI18n.rtl)` / `if (!AppI18n.rtl)` blocks.

## Controlled clock (testing notifications)

All env vars are off by default; the app reads them at startup.

| Var | Effect |
|---|---|
| `TAWADU_DEBUG_NOW` | RFC 3339 base instant; advances in real time from process start |
| `TAWADU_DEBUG_TIME_SCALE` | multiplies elapsed real time (e.g. `12` = 60 s behaves as 12 min) |
| `TAWADU_DEBUG_BANNER_MS` | overrides the 8 s banner auto-hide |
| `TAWADU_DEBUG_AUTOCLOSE_MS` | dispatches a real `CloseRequested` after N ms (tray regression test) |
| `TAWADU_DEBUG_AUTOQUIT_MS` | calls `quit_event_loop()` after N ms; flushes pending debounced save |
| `TAWADU_DEBUG_TOUCH_SETTING_MS` | mutates `pre_alert_minutes` via the normal change path after N ms (debounce durability test) |
| `TAWADU_DEBUG_MAX_SLICE_MS` | overrides the scheduler's 60 s max sleep slice (REAL time). Needed at high time scales: use `5000` with scale 12 |

This is how the sleep/wake path was proven without putting the machine to sleep:
launch 1 minute before the Fajr pre-alert with scale `12`, wait ~65 s, and the sweep
fires the athan and iqamah while correctly dropping the stale pre-alert.

## Testing

- **Reference checks** for a handful of city/method pairs (Riyadh and Makkah
  Umm al-Qura, London ISNA), plus Hanafi vs Shafi Asr, per-prayer adjustments,
  ordering, far-east UTC-day anchoring, high-latitude rules, and polar day/night
  (Tromsø June and December, Oslo June).
- Unit tests for methods, madhabs, DST/timezones, Hijri, iqamah offsets, settings
  migrations (`serde(default)` on an old blob), storage schema steps and the
  downgrade guard, and the athkar retention day maths.
- Shell: `crates/tawadu-app/src/tests.rs`, plus `tests/i18n_wiring.rs` (every
  `AppI18n.*` read by Slint has a setter) and `tests/tray_lifecycle.rs` (launches
  the real GUI binary; under xvfb on Linux).
- Shell behaviour that needs eyes is checked with the `TAWADU_DEBUG_*` view
  overrides and a screenshot, in English and Arabic.
- **The gate is the source of truth for the count**: `cargo test --workspace`
  (three OSes in CI). Do not hardcode a test number in a document.

See [adr/](adr/) for decision records.
