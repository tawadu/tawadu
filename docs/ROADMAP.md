# Tawadu — roadmap

A calm, offline-first, no-ads, open-source prayer companion.
Cross-platform (Windows first, then macOS and Linux), Arabic + English.

This document is the plan of record, and it is kept **current**: §1 says what
ships today, §3 says what was delivered and where the record lives, and §7 is
the only list of what comes next. Landed detail is not kept here — it is in
[`CHANGELOG.md`](../CHANGELOG.md), the delivered phases, and
[`archive/`](archive/).

---

## 1. Where we are

Current release **v0.2.0** (workspace version in `Cargo.toml`).

| Area | State today |
|---|---|
| **Core (`tawadu-core`)** | Prayer times via `adhan` 0.2 — 12 named methods plus `Custom`, Shafi/Hanafi Asr, high-latitude rule, rounding, per-prayer adjustments; Umm al-Qura Hijri; the bundled GeoNames `cities1000` database (**172,046 cities**, 807,552 AR/EN search aliases, IANA timezones); a day timeline (prayers, iqamah offsets, pre-alerts, athkar windows); typed settings, SQLite persistence; CLI (`tawadu times`, `tawadu cities`). |
| **Desktop shell (`tawadu-app`)** | Slint home (with a quiet Qibla fact in the header: degree bearing + localized cardinal), two-pane auto-save settings, Sound page, mosque editor, Reminders, Hijri calendar + Ramadan mode, athkar session with today summary, tray + notifications with in-app banner fallback, themes (Plaster / Ink / Ramadan). |
| **Audio (`tawadu-audio`)** | One `rodio` player, one master volume, non-destructive render cache, a generated built-in chime as the licence-free floor for the alert chime and iqamah, voice packs with import / remove / preview. Two CC0 starter packs ship in `assets/voices/`. |
| **i18n** | Fluent en/ar generated from `docs/*-ui-strings.md` by `scripts/gen_locales.py`: **766 keys, 383 per locale**, full en/ar parity, RTL layout. |
| **RTL / visual gate** | Passed on Windows; residual items are recorded as accepted risk in [`archive/phase6-rtl-gate.md`](archive/phase6-rtl-gate.md). macOS/Linux visual shaping is not gated. |
| **Packaging** | Windows installer (NSIS) + portable zip via `packaging/build_windows.ps1`; Linux tarball via `packaging/scripts/build_linux_tarball.sh`; macOS `.app` zip via `packaging/scripts/build_macos_app.sh`. `release.yml` builds all three (plus one `SHA256SUMS`) on a `v*` tag. Published so far: v0.1.0–v0.2.0, Windows only. Nothing is code-signed or notarised. See [`../packaging/README.md`](../packaging/README.md). |
| **CI** | `fmt`, `clippy --workspace --all-targets -D warnings` and tests on ubuntu / windows / macOS (`.github/workflows/ci.yml`). The test count is whatever CI reports — the badge in [`README.md`](../README.md) is the source of truth. |
| **Performance** | Measured on the v0.2.0 release build: 0.26 s cold start, ~91–105 MB steady, idle CPU ≈ 1.5 % of one core; the budget table and method are in [`phase6-performance-budgets.md`](phase6-performance-budgets.md). |

---

## 2. Principles (do not trade these away)

1. **Offline-first.** No account, no telemetry, no ads, no tracking. Network features
   are opt-in and must degrade silently.
2. **Astronomy in UTC; local offset only at the edge.** Never convert inside a
   calculation module.
3. **"Next prayer" means the next *obligatory* prayer.** Sunrise and qiyam are not
   prayers; including them names the wrong event after Isha.
4. **The day is an ordered timeline of events**, and "what is next?" is answered
   from that timeline — not by scheduling each feature separately.
5. **Never invent a time.** A polar day with no sunrise is `None`, and the UI says `—`.
6. **Cross-source differences up to ~2 minutes are normal.** Expose per-prayer
   adjustments instead of claiming one source is exact.
7. **Assets keep their own licences.** Never commit an asset without a licence entry
   in `assets/licenses/` and in [`attribution.md`](attribution.md).
8. **Look and feel is a feature, not a coat of paint.**

---

## 3. Phases — delivered

Each phase ended with a green gate: `cargo fmt --check`, `cargo clippy --workspace
--all-targets -- -D warnings`, `cargo test --workspace`, a three-OS CI run, and a
visual check on a real desktop.

| Phase | Delivered | Record |
|---|---|---|
| 1 — Make it usable | Settings surface, SQLite write path, city search, honest storage errors | [`CHANGELOG.md`](../CHANGELOG.md) v0.1.x |
| 2 — Notifications + tray | Scheduler loop, notification taxonomy, tray, close-to-tray, autostart, quiet hours | [ADR 0002](adr/0002-tray-close-to-tray.md) |
| 3 — Audio | `tawadu-audio` engine, voice-pack format, importer, starter packs, per-event voice choice | [`voice-pack-format.md`](voice-pack-format.md), [`audio-sources.md`](audio-sources.md) |
| 4 — Athkar engine | Bundled corpus (132 categories), context windows, progress, review list | [`athkar-corpus.md`](athkar-corpus.md) |
| 5 — Accuracy & coverage | GeoNames city DB + search/GPS, honest high-latitude UI, mosque profiles, calendar, Ramadan | [`phase5-city-sources.md`](phase5-city-sources.md) |
| 6 — Polish, i18n, perf, packaging | Fluent en/ar + RTL pass, themes and fonts, measured budgets, Windows installer | [`phase6-performance-budgets.md`](phase6-performance-budgets.md), [`archive/phase6-fluent-plan.md`](archive/phase6-fluent-plan.md) |
| 6.5 — Clarity and flow | Immediate stop, 12/24 h time, mosque editor, reminders preview, two-pane settings, iqamah migration, athkar session + Today summary, Sound master-detail — **released as v0.2.0** | [`archive/phase6-5-clarity-plan.md`](archive/phase6-5-clarity-plan.md) §5.8–§5.11 |

Phase 7 (mobile) is not started — see §7.

---

## 4. Keep in mind (pitfalls)

- **Always confirm the build succeeded before launching.** On Windows a running
  instance locks `target/debug/*.exe`, so `cargo build` fails with "Access denied"
  and you end up launching a stale binary — which looks exactly like a regression.
  Check for `BUILD OK` and the exe timestamp.
- **Cross-source variance is not a bug.** Asr especially differs by ~2 minutes.
  Assert within 2, and give the user adjustments.
- **The reference API takes `DD-MM-YYYY`.** `YYYY-MM-DD` is silently misread and
  returns a different day, producing a fixture that looks like a maths bug.
- **Derive "current/next" from an injectable `now`**, never from a clock read inside
  a calculation module.
- **Never pair a fixed calendar date in a test with production code that reads the
  wall clock.** It passes today and fails on some later date — that is exactly how
  the athkar retention bug shipped (`date('now')` pruning rows written with a fixed
  day) and turned seven tests red on 2026-12-20. Inject the day, or pass it in.
- **Check that a crate's configuration types are nameable from outside** before
  building on it. `salah` kept `HighLatitudeRule` private; that cost a migration.
- **Slint RTL and Arabic shaping are verified on Windows only.** macOS and Linux
  shaping has never been visually gated; assume nothing until it is screenshotted.
- **A timer callback must not redo expensive work.** Compute once, tick the text.
- **Do not bundle an asset without a licence entry.** One missing file can force a
  re-release.
- **The MoIA clearance is verbal.** Keep the message saved; stores and platforms may
  ask for written proof. (No MoIA recording is bundled.)

---

## 5. Open decisions

| Decision | Options | Where it stands |
|---|---|---|
| macOS / Linux release assets | `.app` zip + Linux tar.gz shipped from the next tag; `.deb` / AppImage later | Scripts + workflow jobs landed; awaiting the next tag |
| Code signing / notarisation | now / later | Later, when there are real users; a cost decision, not a task |
| Mobile shell | Slint / native | Slint, on top of `tawadu-core` (which is platform-free), after the desktop settles |

---

## 6. Known debt (open items only)

1. **No benchmark assertions on the UI-thread budgets.** B5 (city search) and B6
   (mosque writes) were closed by fixes, not by an assertion — the harness that
   would stop them regressing is still owed; see
   [`phase6-performance-budgets.md`](phase6-performance-budgets.md) §4.
2. **No first-frame timing instrumentation.** Cold start is measured to the backend
   log line, so it is a lower bound. Idle CPU was sampled over one 22 s window.
3. **The day timeline is rebuilt on every refresh.** Fine at this scale; revisit if
   the tick ever costs more than a few hundred microseconds.
4. **Slint-side tests are thin.** The shell has unit tests plus a real-GUI tray
   lifecycle test, but screens are otherwise verified by the QA capture path and a
   human look, not by automated UI tests.

---

## 7. Immediate next steps

1. **T4 — first-run experience + in-app about/licences page** (Phase 6 task 6).
   The Credits surface exists; there is no first-run flow and no dedicated about
   page.
2. **A benchmark harness for the budgets** — assert B5 (city search p95 < 16 ms on
   the bundled `assets/cities.db`) and B6 (≤ 1 write per pause) so they cannot
   regress. See [`phase6-performance-budgets.md`](phase6-performance-budgets.md) §4.
3. **Phase 7 — mobile shell** on the platform-free `tawadu-core`, once the desktop
   has settled.

Nothing else is scheduled. If a document or a comment disagrees with this list, this
list is the plan of record and the other text is stale — fix it in the same change.
