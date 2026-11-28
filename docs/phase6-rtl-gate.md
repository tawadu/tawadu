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
| L1 | Settings exposes AR and EN; switching repaints every visible surface immediately, no restart. | PASS / FAIL [ ] |
| L2 | Locale choice survives restart (DB read-back, not just in-memory). | PASS / FAIL [ ] |
| L3 | Deleting one key from a `.ftl` shows the honest placeholder + a debug log — never a raw key ID, blank, or invented value. | PASS / FAIL [ ] |
| L4 | Key-set parity: `docs/*-ui-strings.md` ↔ `en/*.ftl` ↔ `ar/*.ftl` set diff is empty across all 241 keys (69 audio + 43 athkar + 129 phase5). | PASS / FAIL [ ] |
| L5 | `phase5-ramadan-restore-theme` is absent (superseded key not migrated). | PASS / FAIL [ ] |
| L6 | Both directions captured for every S1–S8 screen; no stale English after AR toggle, no stale Arabic after EN toggle. | PASS / FAIL [ ] |

## 2. Mirroring — every surface, both directions

| # | Expected observation | Result (PASS/FAIL) |
|---|---|---|
| M1 | Home mirrors: header, banner, NEXT PRAYER / IQAMAH / ATHKAR cards, Today list; times stay in the time column, labels swap edge; `alignment: start`, no dead-space stretching. | PASS / FAIL [ ] |
| M2 | Settings bands mirror in both columns: LOCATION, MOSQUES, ALERTS / CALCULATION, APPEARANCE, NOTIFICATIONS, AUDIO; steppers −/+ swap order by reading direction, values stay centered; no card inflated by a taller sibling. | PASS / FAIL [ ] |
| M3 | ATHKAR view mirrors: category list, Arabic corpus right-aligned, Amiri scripture intact; counter/reference read in correct visual order; no flipped dhikr text. | PASS / FAIL [ ] |
| M4 | City picker mirrors: search field icon, result rows, recents, manual-coordinate form; ↑/↓/Enter/Esc still work with focus in the field. | PASS / FAIL [ ] |
| M5 | Calendar month grid mirrors; day cells, today ring and nav buttons stay attached to the correct edges; dual numbering readable. | PASS / FAIL [ ] |
| M6 | AR→EN returns to the original layout pixel-for-pixel apart from translated text (no sticky RTL state). | PASS / FAIL [ ] |
| M7 | Mixed-locale flows (Arabic UI + Latin coordinates/IANA ids/country names, English UI + Arabic athkar corpus and Hijri month names) keep each script in its own run. Credits + tray/banner mirror; attribution legible in both. | PASS / FAIL [ ] |

## 3. Text integrity

| # | Expected observation | Result (PASS/FAIL) |
|---|---|---|
| T1 | Zero mixed-script `text:` literals in the diff; Arabic strings in their own `Text` runs, RLM (`U+200F`) only where a date forces one run. | PASS / FAIL [ ] |
| T2 | Arabic runs shaped and RTL on **Windows**; no letter-spacing on any Arabic run (incl. small-caps eyebrows). | PASS / FAIL [ ] |
| T3 | Fluent placeables (`{$x}`) and Latin placeholders (IANA ids, country codes, coordinates, `CC BY 4.0`, SPDX ids, reciter/pack names) render as their own runs; bidi never reorders a sentence. | PASS / FAIL [ ] |
| T4 | Counted-noun keys pick the correct CLDR form in both locales (Arabic: zero/one/two/few/many/other; English: one/other). Spot-check `phase5-city-results-cap` and `phase5-highlat-variance`. | PASS / FAIL [ ] |
| T5 | N6 composed copulas (`{is|are}`, `{has|have}`) are Fluent select expressions; no literal brace text reaches the UI. | PASS / FAIL [ ] |
| T6 | macOS + Linux Arabic shaping verified **or** explicitly flagged unverified in the PR report — never claimed. | PASS / FAIL [ ] |
| T7 | UI Arabic uses IBM Plex Sans Arabic; scripture/athkar display uses Amiri; no fallback serif/tofu in either direction. | PASS / FAIL [ ] |
| T8 | Long Arabic strings (calculation explanation, licence attribution, polar-night strip) wrap inside their card at 980×620 and 125%/150% DPI: no clipping, no ellipsis outside the designed state, no overlap. | PASS / FAIL [ ] |

## 4. Numerals and direction edge cases

| # | Expected observation | Result (PASS/FAIL) |
|---|---|---|
| N1 | Countdown (`03:21:35`) stays LTR and tabular in AR UI, colon order unchanged, no digit reversal. | PASS / FAIL [ ] |
| N2 | Prayer times and Sunrise stay tabular and in the time column in both directions; `—` stays in the time slot. | PASS / FAIL [ ] |
| N3 | Iqamah offsets (`+15` / `−5 min`) keep the sign attached to the number in AR; the unit is its own Arabic run. | PASS / FAIL [ ] |
| N4 | Hijri date (`هـ 1448 جمادى الآخرة 9`) reads in correct visual order with RLM; no digit flip; Gregorian date never inherits Arabic digits unless the catalog says so. | PASS / FAIL [ ] |
| N5 | Calendar cells show both numbering systems in both locales; primary toggle changes size/weight only, never digit order. | PASS / FAIL [ ] |
| N6 | Arabic-Indic vs ASCII digits follow the catalog decision consistently; no mixed digit sets inside one value (e.g. `٠٠:09:٥٠`). | PASS / FAIL [ ] |

## 5. Themes and contrast (both directions)

| # | Expected observation | Result (PASS/FAIL) |
|---|---|---|
| C1 | Plaster/Ink/Ramadan × AR/EN over all S1–S8: body ≥ 7:1, muted ≥ 4.5:1 against **rendered** tokens (reference table above). | PASS / FAIL [ ] |
| C2 | Gold remains non-text in Plaster; Ramadan gold-as-accent doesn't degrade muted text. | PASS / FAIL [ ] |
| C3 | Every card/column keeps natural height in both directions; no stretching, clipped shadow or lost borders in dark themes. | PASS / FAIL [ ] |
| C4 | Theme switching while in AR keeps mirroring and fonts (no EN-only theme state). | PASS / FAIL [ ] |

## 6. Honesty survives i18n (exit criterion)

| # | Expected observation | Result (PASS/FAIL) |
|---|---|---|
| H1 | Tromsø June: sunrise **and Maghrib** show `—` in AR and EN; strip visible at 980×620 without scrolling; Fajr/Isha labelled `estimated` in both. | PASS / FAIL [ ] |
| H2 | Tromsø December: "never rises" variant in both locales; no fabricated time. | PASS / FAIL [ ] |
| H3 | Oslo / Auckland / Riyadh: numeric times in both locales; "How computed" names method/madhab/rule/rounding/adjustments; Auckland within ±1 min of fixtures. | PASS / FAIL [ ] |
| H4 | No `None` renders as `00:00`, blank, or hidden row in either direction — grep the render path for the `—` branch. | PASS / FAIL [ ] |
| H5 | Ramadan banner appears only in the Hijri month; suggest-then-confirm card works in AR; manual enable path in the calendar header stays available. | PASS / FAIL [ ] |
| H6 | City picker attribution caption (GeoNames CC BY 4.0) visible without scrolling and matches Scout's ledger string in both locales. | PASS / FAIL [ ] |
| E1 | No-mosques / no-iqamah empty state is translated, right-aligned in AR, and names the next action — never a blank card. | PASS / FAIL [ ] |
| E2 | City picker "no matches" in AR keeps the query in its own run and lists all three offers (Arabic name / coordinates / location). | PASS / FAIL [ ] |
| E3 | Audio pack unknown duration shows the honest `—`/"غير متاح" run in AR; import-error strip shows the exact reason, not a generic failure. | PASS / FAIL [ ] |
| E4 | GPS denied/unavailable and storage-failure states are translated and calm in AR; no red-urgency icons introduced. | PASS / FAIL [ ] |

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
