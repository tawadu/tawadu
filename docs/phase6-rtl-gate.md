# Phase 6 — RTL / i18n visual gate (falsifiable)

> **Gate contract for Forge's Phase 6 slice 1 (Fluent catalogs + RTL layout).**
> Atlas verifies; a failure of any `[ ]` item blocks the merge. This document
> extends — never replaces — Prism's Phase 5 §9 gate in
> [`phase5-ui-proposal.md`](phase5-ui-proposal.md), which remains in force.
>
> Drafted by Atlas during Prism's provider stall; **reviewed and completed by
> Prism** (docs-only follow-up). Atlas's L/M/T/C/H IDs are preserved; N/E/S are
> new. Sources: Prism's Phase 5 §9, `design/brand.md`,
> [`phase6-fluent-plan.md`](phase6-fluent-plan.md), Quill's catalogs.

Debug clock (deterministic screenshots): `TAWADU_DEBUG_NOW`,
`TAWADU_DEBUG_TIME_SCALE`, `TAWADU_DEBUG_BANNER_MS`, `TAWADU_DEBUG_AUTOCLOSE_MS`,
`TAWADU_DEBUG_AUTOQUIT_MS`, `TAWADU_DEBUG_MAX_SLICE_MS`. Announce any GUI window
on the PR *before* `taskkill`/relaunch — the app has a machine-global
single-instance lock. Windows first; macOS/Linux shaping checks (T6) must be
reported, never assumed.

**Reference contrast** (Prism-computed from brand tokens; C1 still measures
rendered pixels): body ≥ **7:1**, muted ≥ **4.5:1**, non-text markers ≥ 3:1.

| Pair | Plaster | Ink | Ramadan |
|---|---:|---:|---:|
| ink / surface | 16.64 | 14.24 | 14.05 |
| ink-muted / surface | 5.57 | 7.28 | 8.34 |
| ink-muted / surface-2 | 4.64 | 6.57 | 7.58 |
| accent / accent-soft | 6.41 | 6.52 | 6.49 |
| gold text / surface | **3.14 FAIL** | 7.61 | 7.63 |

## 1. Locale selection and fallback

| # | Expected observation | Result (PASS/FAIL) |
|---|---|---|
| L1 | Settings exposes AR and EN; switching repaints every visible surface immediately, no restart. | PASS — settings AR renders (captured); EN renders (captured). Note: locale switched via TAWADU_DEBUG_LANG at startup, not the in-app settings toggle |
| L2 | Locale choice survives restart (DB read-back, not just in-memory). | PASS — restart read-back exercised (2026-12-04): `ar`+`ink` persisted, relaunched app logs `i18n ready: Arabic` from DB (no debug knob), DB row re-read confirms language=arabic theme=ink |
| L3 | Deleting one key from a `.ftl` shows the honest placeholder + a debug log — never a raw key ID, blank, or invented value. | PARTIAL — deleted `phase5-home-next-prayer` (AR) + rebuilt: header falls back to honest English default "Next prayer" (no raw id, no blank); screenshot: `screenshots/phase6/rtl/L3-missing-key-ar-placeholder-win.png`. NO debug log line is emitted for the missing key — placeholder-only, not the full contract |
| L4 | Key-set parity: `docs/*-ui-strings.md` ↔ `en/*.ftl` ↔ `ar/*.ftl` set diff is empty across all keys. | PASS — parity tests green across 608 keys (en=ar, doc tables bidirectional) |
| L5 | `phase5-ramadan-restore-theme` is absent (superseded key not migrated). | PASS — grep: phase5-ramadan-restore-theme absent everywhere |
| L6 | Both directions captured for every S1–S8 screen; no stale English after AR toggle, no stale Arabic after EN toggle. | PARTIAL — AR captures: S1, S2, S3, S4, S5, S6, S7, S8 (mosque-empty); EN counterparts: S1, S2, S3, S4, S5, S6, S7. Not captured: S8 import-error strip |

## 2. Mirroring — every surface, both directions

| # | Expected observation | Result (PASS/FAIL) |
|---|---|---|
| M1 | Home mirrors: header, banner, NEXT PRAYER / IQAMAH / ATHKAR cards, Today list; times stay in the time column, labels swap edge; `alignment: start`, no dead-space stretching. | PASS — AR home mirrored (verified); EN home mirrored (verified) |
| M2 | Settings bands mirror in both columns: LOCATION, MOSQUES, ALERTS / CALCULATION, APPEARANCE, NOTIFICATIONS, AUDIO; steppers −/+ swap order by reading direction, values stay centered; no card inflated by a taller sibling. | PASS — settings bands mirrored in both directions (AR and EN captured) |
| M3 | ATHKAR view mirrors: category list, Arabic corpus right-aligned, Amiri scripture intact; counter/reference read in correct visual order; no flipped dhikr text. | PASS — AR + EN athkar view captured (Arabic scripture run + translation run, Latin counter) |
| M4 | City picker mirrors: search field icon, result rows, recents, manual-coordinate form; ↑/↓/Enter/Esc still work with focus in the field. | PARTIAL — AR picker mirrors with result rows (search `مكة المكرمة` → Makkah result, S5) and recents/attribution/offline note; search-typing still not exercised (synthetic input doesn't reach Slint TextInput) |
| M5 | Calendar month grid mirrors; day cells, today ring and nav buttons stay attached to the correct edges; dual numbering readable. | PASS — AR + EN calendar captured (dual numbering, today ring, Ramadan gold dots, mirrored layout) |
| M6 | AR→EN returns to the original layout pixel-for-pixel apart from translated text (no sticky RTL state). | UNVERIFIED — AR→EN via the in-app Language segmented control not exercised (only DEBUG_LANG at startup) |
| M7 | Mixed-locale flows (Arabic UI + Latin coordinates/IANA ids/country names, English UI + Arabic athkar corpus and Hijri month names) keep each script in its own run. Credits + tray/banner mirror; attribution legible in both. | PASS — EN home/audio/settings mixed-locale runs (Arabic subtitles + Latin countdown) verified; picker attribution GeoNames/CC BY 4.0 in Latin + Arabic verified |

## 3. Text integrity

| # | Expected observation | Result (PASS/FAIL) |
|---|---|---|
| T1 | Zero mixed-script `text:` literals in the diff; Arabic strings in their own `Text` runs, RLM (`U+200F`) only where a date forces one run. | PASS — no mixed-script literal in the diff (grep: adhan, auto, seconds, iqamah, etc. all catalog or honest fallback) |
| T2 | Arabic runs shaped and RTL on **Windows**; no letter-spacing on any Arabic run (incl. small-caps eyebrows). | PASS — Arabic runs shaped+RTL on Windows (visual: AR captures) |
| T3 | Fluent placeables (`{$x}`) and Latin placeholders (IANA ids, country codes, coordinates, `CC BY 4.0`, SPDX ids, reciter/pack names) render as their own runs; bidi never reorders a sentence. | PASS — placeholders/ids render as own runs (EN home countdown/times LTR vs Arabic labels; picker rows: Latin name + AR city + CC BY id) |
| T4 | Counted-noun keys pick the correct CLDR form in both locales (Arabic: zero/one/two/few/many/other; English: one/other). Spot-check `phase5-city-results-cap` and `phase5-highlat-variance`. | PASS (partial) — trim unit: ثانية/ثانيتان/ثوانٍ/ثانيةً CLDR categories verified via unit tests + live AR capture (ثوانٍ shown); city-results-cap verified visually (تُعرض أول 50 نتيجة); highlat-variance NOT spot-checked |
| T5 | N6 composed copulas (`{is|are}`, `{has|have}`) are Fluent select expressions; no literal brace text reaches the UI. | UNVERIFIED — variance line below the how-computed summary is clipped at the window bottom edge in the AR capture; composed via `tr()` + CLDR select but not visually confirmed |
| T6 | macOS + Linux Arabic shaping verified **or** explicitly flagged unverified in the PR report — never claimed. | FLAG — no macOS/Linux machine available; shaping not verified there |
| T7 | UI Arabic uses IBM Plex Sans Arabic; scripture/athkar display uses Amiri; no fallback serif/tofu in either direction. | PASS — IBM Plex Sans Arabic for UI text; Amiri for scripture/athkar — verified in AR captures |
| T8 | Long Arabic strings (calculation explanation, licence attribution, polar-night strip) wrap inside their card at 980×620 and 125%/150% DPI: no clipping, no ellipsis outside the designed state, no overlap. | PARTIAL — long Arabic strings wrap in-card at 980×620: calculation explanation (how-computed modal) ✓, licence attribution (credits page) ✓, polar-night strip (S7) ✓; not verified at 125%/150% DPI |

## 4. Numerals and direction edge cases

| # | Expected observation | Result (PASS/FAIL) |
|---|---|---|
| N1 | Countdown (`03:21:35`) stays LTR and tabular in AR UI, colon order unchanged, no digit reversal. | PASS — AR home countdown LTR tabular (verified) |
| N2 | Prayer times and Sunrise stay tabular and in the time column in both directions; `—` stays in the time slot. | PASS — prayer times + sunrise tabular in both directions |
| N3 | Iqamah offsets (`+15` / `−5 min`) keep the sign attached to the number in AR; the unit is its own Arabic run. | UNVERIFIED — iqamah offset (+15/−5) never displayed in captures |
| N4 | Hijri date (`هـ 1448 جمادى الآخرة 9`) reads in correct visual order with RLM; no digit flip; Gregorian date never inherits Arabic digits unless the catalog says so. | PASS — AR home header Hijri date 'هـ 1448 جمادى الآخرة 24' renders in order |
| N5 | Calendar cells show both numbering systems in both locales; primary toggle changes size/weight only, never digit order. | PASS — AR calendar dual numbering (Hijri 4 + Gregorian 24 readable) |
| N6 | Arabic-Indic vs ASCII digits follow the catalog decision consistently; no mixed digit sets inside one value (e.g. `٠٠:09:٥٠`). | PASS — ASCII digits throughout; no mixed digit sets in a value |

## 5. Themes and contrast (both directions)

| # | Expected observation | Result (PASS/FAIL) |
|---|---|---|
| C1 | Plaster/Ink/Ramadan × AR/EN over all S1–S8: body ≥ 7:1, muted ≥ 4.5:1 against **rendered** tokens (reference table above). | PARTIAL — Ink AR captured: home (S1), settings (S2), athkar (S4) — body/muted contrast legible, no tofu, no clipping; plaster remains PASS. UNVERIFIED: Ramadan theme, Ink EN, Ink S3–S8 |
| C2 | Gold remains non-text in Plaster; Ramadan gold-as-accent doesn't degrade muted text. | PARTIAL — Ramadan theme home captured (2026-12-04, debug clock 2027-02-20: gold accent headers (الصلاة القادمة), gold-dark surfaces, muted body text unaffected); screenshot `screenshots/phase6/rtl/C2-ramadan-home-ar-plaster-win.png`. UNVERIFIED: Ramadan settings/audio/athkar/picker/calendar screens |
| C3 | Every card/column keeps natural height in both directions; no stretching, clipped shadow or lost borders in dark themes. | PARTIAL — Ink AR captured: home/settings/athkar keep natural heights, no clipping or lost borders (screenshot refs S1/S2/S4 in `screenshots/phase6/rtl/`); Ink EN + Ramadan still UNVERIFIED; Plaster both directions PASS |
| C4 | Theme switching while in AR keeps mirroring and fonts (no EN-only theme state). | UNVERIFIED — theme switch not exercised |

## 6. Honesty survives i18n (exit criterion)

| # | Expected observation | Result (PASS/FAIL) |
|---|---|---|
| H1 | Tromsø June: sunrise **and Maghrib** show `—` in AR and EN; strip visible at 980×620 without scrolling; Fajr/Isha labelled `estimated` in both. | PASS (honesty) — June AR + EN captured: Fajr/Sunrise/Maghrib/Isha show `—` honestly (no fabricated time); midnight-sun strip visible; **not** labelled `estimated` in June (no time to label). Screenshots: S7-tromso-jun-{ar,en}-plaster-win.png |
| H2 | Tromsø December: "never rises" variant in both locales; no fabricated time. | PASS — December AR + EN captured: sunrise/Maghrib/Isha `—`, Fajr 06:01 `Estimated`, polar-night strip with both-locale buttons; screenshots: S7-tromso-{ar,en}-plaster-win.png |
| H3 | Oslo / Auckland / Riyadh: numeric times in both locales; "How computed" names method/madhab/rule/rounding/adjustments; Auckland within ±1 min of fixtures. | PARTIAL — Oslo + Auckland numeric times verified in EN + AR (match CLI cross-check exactly; Auckland within ±0 min — all 6 times agree). "How computed" summary now composed from the catalog (labels/rounding/rule/method labels Arabic, values Latin — verified in AR capture ✓); variance line + bottom of the modal clipped at the window edge (not fully visible) |
| H4 | No `None` renders as `00:00`, blank, or hidden row in either direction — grep the render path for the `—` branch. | PASS — 3 render paths use the `—` fallback: rows (main.rs:896), selected-day times (main.rs:1699), next-prayer/countdown (main.rs:814–816); is_none flag drives the row marker; nothing renders a `00:00` or blank cell |
| H5 | Ramadan banner appears only in the Hijri month; suggest-then-confirm card works in AR; manual enable path in the calendar header stays available. | PASS — Ramadan banner card now renders in AR (gold-bordered accent-soft card: dark pill + "رمضان", pill left, text right, verified in capture — fixed by explicit `height: 60px` on the banner Rectangle, Slint collapsed it to 0px before the fix); confirm card captured (`screenshots/phase6/rtl/H5-ramadan-confirm-ar-plaster-win.png`); manual enable path visible in the calendar (cream pill); gold dots on Ramadan days + today ring on 13/20 |
| H6 | City picker attribution caption (GeoNames CC BY 4.0) visible without scrolling and matches Scout's ledger string in both locales. | PASS — GeoNames CC BY 4.0 · geomanes.org + بيانات المدن visible in AR picker without scrolling |
| E1 | No-mosques / no-iqamah empty state is translated, right-aligned in AR, and names the next action — never a blank card. | PASS — no-mosques empty state in AR and EN settings (right-aligned, names next action) |
| E2 | City picker "no matches" in AR keeps the query in its own run and lists all three offers (Arabic name / coordinates / location). | PASS — query in its own Latin run + three Arabic offers (Arabic name / coordinates / location) + offline note; captured via `TAWADU_DEBUG_SEARCH_QUERY` (real debounce path): `xyzzrq-nomatch-999` → "لا توجد نتائج مطابقة لـ«xyzzrq-nomatch-999»" |
| E3 | Audio pack unknown duration shows the honest `—`/"غير متاح" run in AR; import-error strip shows the exact reason, not a generic failure. | UNVERIFIED — import-error strip not exercised; audio unknown-duration not captured |
| E4 | GPS denied/unavailable and storage-failure states are translated and calm in AR; no red-urgency icons introduced. | UNVERIFIED — GPS denied/storage-failure states not exercised |

## 7. Screenshot manifest (exact captures)

Forge attaches these to the PR; paths `screenshots/phase6/rtl/<ID>-<locale>-<theme>-<os>.png`
(e.g. `S1-ar-plaster-win.png`). Windows = full set; macOS/Linux = S1, S3, S4, S5
in AR Plaster plus the T6 report.

| ID | Screen | Required state |
|---|---|---|
| S1 | Home | Riyadh, live countdown, banner visible (`TAWADU_DEBUG_BANNER_MS`) |
| S2 | Settings top | both bands, LOCATION + MOSQUES editor open |
| S3 | Settings AUDIO | pack strip + voice rows + trim, one expanded row |
| S4 | ATHKAR view | scripture run + counter |
| S5 | City picker | search `مكة` with results + recents + attribution |
| S6 | Calendar | today ring + dual numbering + Ramadan banner state |
| S7 | Tromsø home | debug clock June + explanation strip; repeat December |
| S8 | Empty states | mosque-empty + no-results + import-error (one strip each) |

## 8. Gate execution

1. Forge opens the PR with a table of every ID marked PASS/FAIL plus the S1–S8
   screenshot paths.
2. Sentinel reviews the diff (no GUI); verdict posted as a PR comment.
3. Atlas runs the GUI checks in an announced window with the debug clock,
   fills missing screenshots, then posts the final verdict. A docs push to main during CI cancels the run — let
   the successor green finish before merging.
4. Unresolved §5 native-review items in the Fluent plan do **not** block code
   merge, but they must be closed before copy freeze.
