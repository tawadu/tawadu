# Tawadu · تواضع

[![CI](https://github.com/tawadu/tawadu/actions/workflows/ci.yml/badge.svg)](https://github.com/tawadu/tawadu/actions/workflows/ci.yml)
[![License: MIT](https://img.shields.io/badge/license-MIT-green.svg)](LICENSE)
![Platform](https://img.shields.io/badge/platform-Windows%20%7C%20macOS%20%7C%20Linux-blue)
![Offline-first](https://img.shields.io/badge/offline--first-no%20account%20no%20tracking-orange)

**A calm, offline-first prayer companion.** Accurate prayer times, real adhan audio, your mosque's iqamah, and your athkar — no ads, no account, no tracking.

![Tawadu home — the athkar Today summary, English, Plaster theme](screenshots/phase6-5/home-athkar-summary-en.png)

---

## Download

**Windows:** grab the latest release — an installer (Start menu + uninstall) or a portable zip. → **[Download Tawadu](https://github.com/tawadu/tawadu/releases/latest)** · what changed: [`CHANGELOG.md`](CHANGELOG.md)

macOS and Linux are **not released yet**: CI compiles and tests both, but there are no installers or archives for them and nothing is signed or notarised. Windows is the only platform with release assets (unsigned).

---

## What it is

Tawadu is a cross-platform desktop app (Windows, macOS, Linux) built in **Rust** with a **Slint** interface. It is offline-first: prayer times are computed on your machine, the adhan audio ships with the app (and you can import your own voice packs), and nothing is sent anywhere. Arabic and English, fully localized and right-to-left where Arabic.

The design identity lives in [`design/`](design/) — see [`design/brand.md`](design/brand.md) and the interactive [`design/style-guide.html`](design/style-guide.html).

---

## Features

- **Prayer times** — all major methods (incl. Umm al-Qura), Hanafi/Shafi Asr, high-latitude rules, per-prayer adjustments, DST-safe timezones. Honest `—` when the sun doesn't rise/set (polar night / midnight sun) — never a fabricated time.
- **Countdown** — live `HH:MM:SS` to the next obligatory prayer, in the window and in the tray tooltip.
- **Iqamah & Reminders** — mosque profiles are the only place iqamah offsets live (dedicated editor, name required, explicit active mosque, readable offset summaries, legacy-iqamah migration); Reminders say before or after ("Before adhan", "Iqamah") with a scheduler-derived next-reminders preview; Settings use a two-pane auto-save layout (no Save button, explicit Saving…/Saved status).
- **Athan** — a dedicated **Sound** page: pick a voice per event (Adhan, Iqamah, Athkar, Alert chime) from installed packs or the built-in chime, with a stable detail view (no layout jumps), event-aware Preview/Stop, master volume, a maximum-length trim, and voice-pack management (import, remove, attribution, pack preview).
- **Athkar** — a calm one-dhikr-at-a-time session across morning, evening, after-prayer and sleep sets: a start screen with honest per-set progress, a large tap-to-count target that auto-advances, a quiet completion state, and the full list as a review view (132 categories in the bundled corpus).
- **More** — Hijri calendar (dual Gregorian/Hijri numbering), Ramadan mode, themes (Plaster/Ink/Ramadan), and a headless CLI (`tawadu times`, `tawadu cities`).
- **Honest by design** — missing translations fall back gracefully, broken audio shows "not available", a corrupt settings file falls back to defaults calmly, and a bad pack shows *why* it failed (never a generic error).

---

## Screenshots

**v0.2.0 — the calm surfaces**

| Home: athkar "Today" summary | Athkar — choose a set |
|---|---|
| ![Home — Today summary](screenshots/phase6-5/home-athkar-summary-en.png) | ![Athkar start](screenshots/phase6-5/athkar-start-en.png) |

| Athkar session (one dhikr at a time) | Athkar complete |
|---|---|
| ![Athkar session](screenshots/phase6-5/athkar-session-en.png) | ![Athkar complete](screenshots/phase6-5/athkar-complete-en.png) |

| Sound — master-detail | Sound — Arabic (Ink) |
|---|---|
| ![Sound](screenshots/phase6-5/sound-athan-en.png) | ![Sound AR](screenshots/phase6-5/sound-iqamah-ar-ink.png) |

| Reminders (two-pane settings) | Mosque editor |
|---|---|
| ![Reminders](screenshots/phase6-5/settings-reminders-en.png) | ![Mosque editor](screenshots/phase6-5/mosque-editor-en.png) |

| Home — Arabic, Ink | Athkar session — Arabic, Ink |
|---|---|
| ![Home AR](screenshots/phase6-5/home-athkar-summary-ar-ink.png) | ![Athkar AR](screenshots/phase6-5/athkar-session-ar.png) |

High-latitude, done honestly — Tromsø in June (midnight sun) and December (polar night) shows `—` instead of a fake time:

![Tromsø](screenshots/phase6/rtl/S7-tromso-en-plaster-win.png)

Earlier captures (calendar, city picker, Ramadan, high-latitude): [`screenshots/phase6/rtl/`](screenshots/phase6/rtl/). v0.2.0 set: [`screenshots/phase6-5/`](screenshots/phase6-5/).

---

## Design

A quiet, warm, spacious identity — the mark abstracts the mihrab niche and the worshipper into one arch and one dot (standing in the niche, bowed). Surfaces, ink, accent, gold, radii, spacing, and the three font roles (IBM Plex Sans for Latin, IBM Plex Sans Arabic for UI Arabic, Amiri for scripture) are defined once in [`design/brand.md`](design/brand.md) and exercised in the interactive [`design/style-guide.html`](design/style-guide.html).

---

## Documentation

The full index — every document in `docs/`, marked canonical, reference or
archive — is [`docs/README.md`](docs/README.md). The short path for someone
working on the code: [`docs/agent-guide.md`](docs/agent-guide.md) (repo map, gate
command, hard rules) and [`docs/architecture.md`](docs/architecture.md).

---

## Status

Current release **v0.2.0**.

| | |
|---|---|
| Core (prayer, hijri, locations, scheduler, storage, CLI; qibla as a library module with no desktop surface) | **done** |
| Home, settings (two-pane, auto-save), Sound page, mosque editor, Reminders, calendar, tray + notifications | **done** |
| Audio (voice packs: import, remove, preview, trim/fade/sequence/shuffle; one player, one master volume, built-in chime) | **done** |
| Coverage (city picker over 172,046 bundled cities, high-latitude honesty, Ramadan, calendar) | **done** |
| i18n + RTL (Fluent en/ar, 746 keys — 373 per locale, full parity, RTL layout) | **gate pass** on Windows — residual rows recorded as accepted risk in [`docs/archive/phase6-rtl-gate.md`](docs/archive/phase6-rtl-gate.md); macOS/Linux shaping not gated |
| Phase 6.5 clarity — all five phases (immediate stop, 12/24 h format, mosque editor, reminders preview, settings IA + one save model, iqamah migration, athkar session + Today summary, Sound master-detail, release polish) | **done — v0.2.0** ([`CHANGELOG.md`](CHANGELOG.md), [`docs/archive/phase6-5-clarity-plan.md`](docs/archive/phase6-5-clarity-plan.md)) |
| Packaging | **Windows only, v0.2.0 built** — installer + portable zip via `packaging/build_windows.ps1`, produced by `.github/workflows/release.yml` on a `v*` tag; all releases in [Releases](https://github.com/tawadu/tawadu/releases) |
| Perf (release build) | 0.26 s cold start (to the backend log line), ~91–105 MB steady, idle CPU ≈ 1.5 % of one core — see [`docs/phase6-performance-budgets.md`](docs/phase6-performance-budgets.md) |
| Tests & CI | `fmt`, `clippy --workspace --all-targets -D warnings` and `cargo test --workspace` on ubuntu / windows / macOS. The **CI badge above is the source of truth for the test count** — run `cargo test --workspace` to see it locally |

Current state, known debt and the only next-steps list: [`docs/ROADMAP.md`](docs/ROADMAP.md) (§1, §6, §7).

## Build from source

```bash
cargo check --workspace
cargo test --workspace
cargo run -p tawadu-app          # GUI
cargo run -p tawadu-app -- times --city "Riyadh" --method umm-al-qura
cargo run -p tawadu-app -- cities
```

On Linux, Slint needs `libfontconfig1-dev libfreetype6-dev libxkbcommon-dev libxkbcommon-x11-dev libwayland-dev libx11-dev libxdo-dev`, audio needs `libasound2-dev`, and the tray lifecycle test runs under `xvfb` with a stub SNI watcher (the same set as `.github/workflows/ci.yml`). Release build: `cargo build --release --bin tawadu-app`.

Working on the code — human or AI agent? Start with [`docs/agent-guide.md`](docs/agent-guide.md) (repo map, the gate command, hard rules); the architecture reference is [`docs/architecture.md`](docs/architecture.md). Every doc, with its status, is indexed in [`docs/README.md`](docs/README.md).

---

## Licence

MIT — see [LICENSE](LICENSE). Bundled audio, fonts and datasets remain under their own licences; see [docs/attribution.md](docs/attribution.md).