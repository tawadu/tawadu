<p align="center">
  <img src="design/readme-hero.png" alt="Tawadu — تواضع — a calm, offline-first prayer companion" width="100%">
</p>

<p align="center">
  <a href="https://github.com/tawadu/tawadu/actions/workflows/ci.yml"><img src="https://github.com/tawadu/tawadu/actions/workflows/ci.yml/badge.svg" alt="CI"></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/licence-MIT-2E5C4E?style=flat-square" alt="MIT licence"></a>
  <a href="https://github.com/tawadu/tawadu/releases/latest"><img src="https://img.shields.io/github/v/release/tawadu/tawadu?style=flat-square&color=2E5C4E" alt="Latest release"></a>
</p>

Tawadu is a desktop prayer companion for Windows, macOS and Linux. Prayer times are
worked out on your machine, the adhan comes with the app, and your athkar, mosque
iqamah times and settings stay on your disk. No account, no telemetry, no network
in normal use.

## Install

**Windows** — the installer (Start menu entry and a proper uninstaller) or the
portable zip, from the [latest release](https://github.com/tawadu/tawadu/releases/latest).

**Linux** — build from source below, or use the `tawadu-<version>-linux-x64.tar.gz`
that the next tag will ship (binary, `cities.db`, `tawadu.desktop`, icon). Layout
and app-menu steps are in [`packaging/README.md`](packaging/README.md).

**macOS** — build from source below, or the `.app` zip from the next tag (ad-hoc
signed, not notarised).

The current release (v0.2.0) has Windows downloads only, unsigned. The code builds
and passes CI on all three platforms, and the release workflow processes are ready
for Linux and macOS.

## What it does

- **Prayer times** — the usual calculation methods including Umm al-Qura, Hanafi
  or Shafi Asr, high-latitude rules, per-prayer minute adjustments. Where the sun
  genuinely does not rise or set (polar night, midnight sun) Tawadu shows `—`
  instead of inventing a time.
- **Countdown** to the next obligatory prayer, in the window and in the tray
  tooltip.
- **Adhan and reminders** — a Sound page for choosing a voice per event (Adhan,
  Iqamah, Athkar, alert chime) from the bundled packs or your own imported packs,
  with preview, volume, and a trim length. Reminders can fire before the adhan or
  at iqamah, with a preview of what's next.
- **Mosque iqamah profiles** — your mosque's offsets for each prayer in a small
  editor; the active profile drives the countdown and the reminders.
- **Athkar** — morning, evening, after-prayer and sleep sets from a bundled corpus
  of 132 categories: one dhikr at a time with a tap counter, honest per-set
  progress, and the full list to read through.
- **Hijri calendar**, Ramadan mode, and two calm themes (Plaster and Ink).
- **Qibla** — the bearing to the Kaaba to the degree, with a direction word.
- **Arabic and English**, fully translated, right-to-left where Arabic.
- A small CLI: `tawadu times --city Riyadh --method umm-al-qura`, `tawadu cities`.

## Screenshots

| Home | Home — Arabic (Ink) |
|---|---|
| ![Home](screenshots/v0.2.0/home-en.png) | ![Home in Arabic](screenshots/v0.2.0/home-ar-ink.png) |

| Athkar — choose a set | Athkar — one dhikr at a time |
|---|---|
| ![Athkar start](screenshots/v0.2.0/athkar-start-en.png) | ![Athkar session](screenshots/v0.2.0/athkar-session-en.png) |

| Sound — voice per event | Mosque iqamah editor |
|---|---|
| ![Sound](screenshots/v0.2.0/sound-en.png) | ![Mosque editor](screenshots/v0.2.0/mosque-editor-en.png) |

Earlier QA captures (high-latitude cases, city picker, Ramadan, RTL gate) are kept
in [`docs/archive/screenshots/`](docs/archive/screenshots/).

## Build from source

```bash
cargo check --workspace
cargo test --workspace
cargo run -p tawadu-app                 # desktop app
cargo build --release --bin tawadu-app  # release binary in target/release
```

On Debian/Ubuntu you also need `libasound2-dev libfontconfig1-dev libfreetype6-dev
libxkbcommon-dev libxkbcommon-x11-dev libwayland-dev libx11-dev libxdo-dev`.
Packaging scripts for all three platforms are described in
[`packaging/README.md`](packaging/README.md).

## Documentation

- [`docs/architecture.md`](docs/architecture.md) — how the crates, calculation and audio engine fit together
- [`docs/development.md`](docs/development.md) — repo map, the gate command, conventions, troubleshooting
- [`docs/ROADMAP.md`](docs/ROADMAP.md) — current state and what's next
- [`CHANGELOG.md`](CHANGELOG.md) — release history
- [`docs/README.md`](docs/README.md) — the full document index

## Licence

MIT — see [LICENSE](LICENSE). Bundled audio, fonts and datasets keep their own
licences; [`docs/attribution.md`](docs/attribution.md) lists each one with its
source. The brand mark and palette live in [`design/`](design/).
