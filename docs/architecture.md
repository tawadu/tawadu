# Architecture

Tawadu is three crates plus a Slint interface. The rule that shapes everything:
**the core is pure logic — no UI, no platform types — so it can be shared with a
future mobile shell.**

> New here (human or AI agent)? Start with [`agent-guide.md`](agent-guide.md):
> where the plan lives, the one gate command, and the hard rules. This file is
> the architecture reference behind it.

```
crates/tawadu-core     pure logic        (prayer, scheduler, locations, hijri, qibla, athkar, settings, storage)
crates/tawadu-audio    audio engine      (mixer, fades, voice-pack editor)
crates/tawadu-app      desktop shell     (Slint UI, tray, notifications, scheduler wiring)
ui/                    .slint components and themes
assets/                voices, athkar corpus, sounds, fonts, licences
design/                brand & visual style (tokens are the source of truth)
```

## Core concepts

- **Timeline** — for a date + location + method, an ordered list of absolute
  events: the five prayers, sunrise, `iqamah_<prayer>` (offset), athkar windows
  (morning / evening / sleep / after-prayer) and pre-alerts (`−N` minutes).
- **Scheduler** — computes the next event, sleeps until it, fires it, recomputes.
  Recomputes on start-up, location/method change, settings change, system clock
  change, **wake from sleep**, and every midnight.
- **Athan state machine** — `idle → pre-alert → playing → (post-athan dua/athkar) → idle`,
  with snooze / dismiss / manual play.
- **Audio engine** — one mixer, channels `athan` / `athkar` / `chime`; per-channel
  volume, fade envelopes, ducking, output-device selection, hard stop.
- **Voice-pack editor** — decode → trim → fade → (resample) → concatenate → encode,
  entirely offline. See [voice-pack-format.md](voice-pack-format.md).
- **Persistence** — SQLite for settings, history, athkar progress, pack metadata
  and mosque profiles; JSON export for portability.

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
| `settings_ui.rs` | Settings/audio/credits renderers, pack/voice rows, import worker, removed-pack fallback |
| `athkar_ui.rs` | Athkar tick/refresh + view model builder + localized context labels |
| `calendar_ui.rs` | Hijri/Gregorian calendar view model |
| `mosque.rs` | Mosque drafts, debounced writes, activation, legacy-iqamah migration |
| `picker.rs` | City-search worker, results, `apply_location` |
| `playback.rs` | Shared playback session helpers (`begin_playback`, `stop_playback`, labels) |
| `theme.rs` | Theme tokens → `Palette` global + `TAWADU_DEBUG_THEME` override |
| `i18n.rs` / `i18n_apply.rs` | Fluent service / pushing every `AppI18n` string |
| `tray.rs`, `autostart.rs`, `gps.rs`, `restore.rs`, `cli.rs`, `util.rs` | Platform integrations and small helpers |
| `tests.rs` | Unit tests for the shell (`#[cfg(test)] mod tests`) |

Rules for new code: pure helpers that can be tested headlessly go in the
module that owns the concern (not in `callbacks.rs`); state lives in `state.rs`;
a renderer never persists; `main.rs` never grows a feature.

## Calculation backend

`adhan` 0.2 computes the times. It exposes every knob — method, madhab,
high-latitude rule, rounding, shafaq, polar-circle resolution — so `PrayerConfig`
maps onto it directly.

`adhan` returns UTC **clock readings with no date attached**, so `prayer.rs`
reconstructs the absolute instant by anchoring each reading to the day's transit:
a reading that belongs to the previous UTC day (anywhere far enough east, e.g.
Auckland) steps back, and one that belongs to the next day steps forward.

## Known limitations

- The city database is a small bundled list; the full GeoNames set is a later addition.
- Inside the polar circles a time can be genuinely undefined (the midnight sun has
  no sunrise). `PrayerTimes` holds `Option`s for exactly that reason.

## Correctness rules (non-negotiable)

1. Astronomy is computed in **UTC**; local offsets are added only at the edge.
2. High-latitude rules are explicit; polar day/night never panics.
3. The countdown is anchored to a wall clock and ticked monotonically — no drift.
4. Audio and IO never block the UI thread.
5. Everything fails soft: no audio device → notification only; no city database →
   manual entry; no network → fully functional.
6. **Never announce stale prayers**: events more than 120 s late are intentionally
   dropped, never announced (Sentinel confirmed, Atlas ratified). A 20-min-late
   athan is worse than silence; the home screen still shows the correct next prayer.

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
- The settings page is inside a `Flickable` because the cards outgrow the window.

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

- **Reference fixtures** — captured prayer times for ~20 cities × 12 months × all
  methods; assert within 1 minute.
- Unit tests for methods, madhabs, high-latitude, DST, Hijri, iqamah offsets.
- Property tests: timeline is monotonic; no overlapping athan; offsets ≥ 0.
- Manual QA: sleep/wake, clock change, DST, timezone travel, no-audio, no-network,
  125/150% DPI.

See [adr/](adr/) for decision records.
