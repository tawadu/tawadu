# Tawadu · تواضع

[![CI](https://github.com/tawadu/tawadu/actions/workflows/ci.yml/badge.svg)](https://github.com/tawadu/tawadu/actions/workflows/ci.yml)
[![License: MIT](https://img.shields.io/badge/license-MIT-green.svg)](LICENSE)
![Platform](https://img.shields.io/badge/platform-Windows%20%7C%20macOS%20%7C%20Linux-blue)
![Offline-first](https://img.shields.io/badge/offline--first-no%20account%20no%20tracking-orange)

**A calm, offline-first prayer companion.** Accurate prayer times, real adhan audio, your mosque's iqamah, and your athkar — no ads, no account, no tracking.

![Tawadu home — Ink theme, English](screenshots/phase6/rtl/C1-home-ink-en-plaster-win.png)

---

## Download

**Windows:** grab the latest release — an installer (Start menu + uninstall) or a portable zip. → **[Download Tawadu](../../releases/latest)**

macOS and Linux builds are on the roadmap (CI builds them; not yet signed/notarized).

---

## What it is

Tawadu is a cross-platform desktop app (Windows, macOS, Linux) built in **Rust** with a **Slint** interface. It is offline-first: prayer times are computed on your machine, the adhan and athkar audio live on your disk, and nothing is sent anywhere. Arabic and English, fully localized and right-to-left where Arabic.

The design identity lives in [`design/`](design/) — see [`design/brand.md`](design/brand.md) and the interactive [`design/style-guide.html`](design/style-guide.html).

---

## Features

- **Prayer times** — all major methods (incl. Umm al-Qura), Hanafi/Shafi Asr, high-latitude rules, per-prayer adjustments, DST-safe timezones. Honest `—` when the sun doesn't rise/set (polar night / midnight sun) — never a fabricated time.
- **Countdown** — live `HH:MM:SS` to the next prayer, tray tooltip, mini-mode.
- **Iqamah** — per-prayer offsets and a separate iqamah alert; mosque profiles.
- **Athan** — per-prayer voices, volume, fade, output device, full/short/Fajr variants, plus a **voice-pack editor** (trim, fade, sequence, shuffle).
- **Athkar** — morning/evening/sleep/after-prayer sets, random or sequential, word-by-word audio, tasbih counter, memorisation, share-as-card.
- **More** — Hijri calendar (dual numbering), Ramadan mode, monthly timetable, dua & 99 names, Qibla, themes (Plaster/Ink/Ramadan), backup.
- **Honest by design** — missing translations fall back gracefully, broken audio shows "not available", a corrupt settings file falls back to defaults calmly, and a bad pack shows *why* it failed (never a generic error).

---

## Screenshots

| Home | Settings |
|---|---|
| ![Home — Ink](screenshots/phase6/rtl/C1-home-ink-en-plaster-win.png) | ![Settings — Ramadan](screenshots/phase6/rtl/S2-settings-ramadan-en-win.png) |

| Athkar | Calendar |
|---|---|
| ![Athkar](screenshots/phase6/rtl/S4-athkar-en-plaster-win.png) | ![Calendar](screenshots/phase6/rtl/S6-calendar-en-plaster-win.png) |

High-latitude, done honestly — Tromsø in June (midnight sun) and December (polar night) shows `—` instead of a fake time:

![Tromsø](screenshots/phase6/rtl/S7-tromso-en-plaster-win.png)

Full set of captures: [`screenshots/phase6/rtl/`](screenshots/phase6/rtl/) (Arabic + English, all three themes).

---

## Design

A quiet, warm, spacious identity — the mark abstracts the mihrab niche and the worshipper into one arch and one dot (standing in the niche, bowed). Surfaces, ink, accent, gold, radii, spacing, and the three font roles (IBM Plex Sans for Latin, IBM Plex Sans Arabic for UI Arabic, Amiri for scripture) are defined once in [`design/brand.md`](design/brand.md) and exercised in the interactive [`design/style-guide.html`](design/style-guide.html).

---

## Status

| | |
|---|---|
| Core (prayer, qibla, hijri, locations, scheduler, storage, CLI) | **done** |
| Home + settings surfaces, notifications + tray | **done** (merged) |
| Audio (packs, trim/fade/sequence, import) | **built** |
| Coverage (city picker, high-latitude honesty, Ramadan, calendar) | **built** |
| i18n + RTL (Fluent en/ar, 608 keys, RTL layout) | **gate pass** — residual rows recorded as accepted risk in [`docs/phase6-rtl-gate.md`](docs/phase6-rtl-gate.md) |
| Packaging (Windows installer + portable) | **released v0.1.0** — installer + portable zip in [Releases](../../releases/latest) |
| Tests | workspace suite green (core + audio + app + tray); `fmt` + `clippy -D warnings` + CI ×3 green |

The plan of record — phases, pitfalls, known debt and open decisions — is [`docs/ROADMAP.md`](docs/ROADMAP.md).

---

## Build from source

```bash
cargo check --workspace
cargo test --workspace
cargo run -p tawadu-app          # GUI
cargo run -p tawadu-app -- times --city "Riyadh" --method umm-al-qura
cargo run -p tawadu-app -- cities
```

On Linux, Slint needs `libfontconfig1-dev libfreetype6-dev libxkbcommon-dev libwayland-dev libx11-dev libxdo-dev` (the CI workflow lists the same set). Release build: `cargo build --release --bin tawadu-app`.

---

## Licence

MIT — see [LICENSE](LICENSE). Bundled audio, fonts and datasets remain under their own licences; see [docs/attribution.md](docs/attribution.md).