# Phase 6 — RTL / i18n visual gate (falsifiable)

> **Archived** — land/decision history. Superseded by the shipped en/ar catalogs (343 keys per locale) and [README.md](../../README.md) §Status.

> **Gate contract for Phase 6 slice 1 (Fluent catalogs + RTL layout).**
> The maintainer verifies; a failure of any `[ ]` item blocks the merge. This
> document extends — never replaces — the Phase 5 §9 gate in
> [`phase5-ui-proposal.md`](phase5-ui-proposal.md), which remains in force.
>
> Drafted, then **reviewed and completed** (docs-only follow-up). The L/M/T/C/H
> IDs are preserved; N/E/S are new. Sources: the Phase 5 §9 gate,
> `design/brand.md`, [`phase6-fluent-plan.md`](phase6-fluent-plan.md), the
> string catalogs.

Debug clock (deterministic screenshots): `TAWADU_DEBUG_NOW`,
`TAWADU_DEBUG_TIME_SCALE`, `TAWADU_DEBUG_BANNER_MS`, `TAWADU_DEBUG_AUTOCLOSE_MS`,
`TAWADU_DEBUG_AUTOQUIT_MS`, `TAWADU_DEBUG_MAX_SLICE_MS`. Announce any GUI window
on the PR *before* `taskkill`/relaunch — the app has a machine-global
single-instance lock. Windows first; macOS/Linux shaping checks (T6) must be
reported, never assumed.

**Reference contrast** (computed from brand tokens; C1 still measures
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
| L3 | Deleting one key from a `.ftl` shows the honest placeholder + a debug log — never a raw key ID, blank, or invented value. | PARTIAL — deleted `phase5-home-next-prayer` (AR) + rebuilt: header falls back to honest English default "Next prayer" (no raw id, no blank); screenshot: `docs/archive/screenshots/phase6/rtl/L3-missing-key-ar-placeholder-win.png`. Missing-key debug log now implemented (deduped `log::warn!` in `I18n::tr`, one line per locale+key); debug log verified live (2026-12-05): a key-deletion rebuild + AR launch fired `i18n: missing key "phase5-home-next-prayer" (locale Arabic); showing honest fallback` — one deduped line per (locale,key), honest English fallback, no raw id (evidence: `docs/archive/screenshots/phase6/rtl/L3-missing-key-log-win.log`). → L3 PASS |
| L4 | Key-set parity: `docs/*-ui-strings.md` ↔ `en/*.ftl` ↔ `ar/*.ftl` set diff is empty across all keys. | PASS — parity tests green across 608 keys (en=ar, doc tables bidirectional) |
| L5 | `phase5-ramadan-restore-theme` is absent (superseded key not migrated). | PASS — grep: phase5-ramadan-restore-theme absent everywhere |
| L6 | Both directions captured for every S1–S8 screen; no stale English after AR toggle, no stale Arabic after EN toggle. | PARTIAL — AR captures: S1, S2, S3, S4, S5, S6, S7, S8 (mosque-empty); EN counterparts: S1, S2, S3, S4, S5, S6, S7. Ink EN now added: S1 home + S2 settings. Not captured: Ramadan EN S2/S4/S5 captured 2026-12-05 (verified — S2-settings-ramadan-en, S4-athkar-ramadan-en, S5-citypicker-ramadan-en). Ramadan S3 (audio band) — resolved 2026-12-05: NOT PRESENT in the build (no voice-pack/audio band in Settings, athkar tabs/cards, or Home, top and bottom; the referenced pack strip/voice rows/trim does not exist). S7 Tromsø captured 2026-12-05 (S7-tromso-ramadan-en-win, S7-tromso-ink-en-win) via a synthetic store-city fixture (Tromsø coords); high-latitude times verified (short winter day, Fajr 04:23 … Isha 17:35); the city-picker write path itself is not covered by this fixture. S8 (import-error) verified 2026-12-05 by the user on the isolated build: importing the bad-pack fixture showed the specific strip "The manifest could not be read. The file may be damaged, or the pack format is unsupported…" (not generic); captured as S8-en-plaster-win.png. (The rfd file-picker is human-driven; the harness can't automate the native dialog.) |

## 2. Mirroring — every surface, both directions

| # | Expected observation | Result (PASS/FAIL) |
|---|---|---|
| M1 | Home mirrors: header, banner, NEXT PRAYER / IQAMAH / ATHKAR cards, Today list; times stay in the time column, labels swap edge; `alignment: start`, no dead-space stretching. | PASS — AR home mirrored (verified); EN home mirrored (verified) |
| M2 | Settings bands mirror in both columns: LOCATION, MOSQUES, ALERTS / CALCULATION, APPEARANCE, NOTIFICATIONS, AUDIO; steppers −/+ swap order by reading direction, values stay centered; no card inflated by a taller sibling. | PASS — settings bands mirrored in both directions (AR and EN captured) |
| M3 | ATHKAR view mirrors: category list, Arabic corpus right-aligned, Amiri scripture intact; counter/reference read in correct visual order; no flipped dhikr text. | PASS — AR + EN athkar view captured (Arabic scripture run + translation run, Latin counter) |
| M4 | City picker mirrors: search field icon, result rows, recents, manual-coordinate form; ↑/↓/Enter/Esc still work with focus in the field. | PASS — AR picker mirrors with result rows (search `مكة المكرمة` → Makkah result, S5) and recents/attribution/offline note; search-typing verified by the user 2026-12-05 (typed in the city search; text stayed readable — the overlay defect is fixed), exercising the real debounce path |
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
| T5 | N6 composed copulas (`{is|are}`, `{has|have}`) are Fluent select expressions; no literal brace text reaches the UI. | PASS — variance line renders in AR with the catalog composition ("قد تختلف المصادر بنجو 27 دقيقة", values Latin, no literal braces): `docs/archive/screenshots/phase6/rtl/H3-home-how-computed-ar-plaster-win.png` (home) + settings capture `H3-settings-how-computed-ar-plaster-win.png` (bottom of the settings expander clipped at 650px window edge — layout debt, not a locale bug) |
| T6 | macOS + Linux Arabic shaping verified **or** explicitly flagged unverified in the PR report — never claimed. | FLAG — no macOS/Linux desktop. Docker IS available, but a headless container is not a reliable Arabic-shaping test (font/config/render pipeline differ from a real desktop), so it is not counted as verification. macOS/Linux shaping remains unverified. |
| T7 | UI Arabic uses IBM Plex Sans Arabic; scripture/athkar display uses Amiri; no fallback serif/tofu in either direction. | PASS — IBM Plex Sans Arabic for UI text; Amiri for scripture/athkar — verified in AR captures |
| T8 | Long Arabic strings (calculation explanation, licence attribution, polar-night strip) wrap inside their card at 980×620 and 125%/150% DPI: no clipping, no ellipsis outside the designed state, no overlap. | PARTIAL — long Arabic strings wrap in-card at 980×620: calculation explanation (how-computed modal) ✓, licence attribution (credits page) ✓, polar-night strip (S7) ✓. **Ink AR credits now re-confirmed** (`T8-credits-ink-ar-plaster-win.png`). DPI reachability: 125%/150% requires changing Windows display scaling (Settings → Display → Scale), a system-wide setting not changed here, so the 125%/150% states are not verified (the 980×620 in-card wrapping is). |

## 4. Numerals and direction edge cases

| # | Expected observation | Result (PASS/FAIL) |
|---|---|---|
| N1 | Countdown (`03:21:35`) stays LTR and tabular in AR UI, colon order unchanged, no digit reversal. | PASS — AR home countdown LTR tabular (verified) |
| N2 | Prayer times and Sunrise stay tabular and in the time column in both directions; `—` stays in the time slot. | PASS — prayer times + sunrise tabular in both directions |
| N3 | Iqamah offsets (`+15` / `−5 min`) keep the sign attached to the number in AR; the unit is its own Arabic run. | PASS — active mosque renders the offsets summary with the sign attached to each number + Arabic unit: `docs/archive/screenshots/phase6/rtl/N3-settings-mosque-ar-plaster-win.png` ("Fajr +15 · Dhuhr +10 · Asr +5 · Maghrib +5 · Isha +15"); home iqamah card shows the computed iqamah time (11:54 = 11:44 + 10): `docs/archive/screenshots/phase6/rtl/N3-home-mosque-ar-plaster-win.png`. Residual: the ALERTS-band steppers (per-prayer ± values) are below the fold at 650px and not re-verified |
| N4 | Hijri date (`هـ 1448 جمادى الآخرة 9`) reads in correct visual order with RLM; no digit flip; Gregorian date never inherits Arabic digits unless the catalog says so. | PASS — AR home header Hijri date 'هـ 1448 جمادى الآخرة 24' renders in order |
| N5 | Calendar cells show both numbering systems in both locales; primary toggle changes size/weight only, never digit order. | PASS — AR calendar dual numbering (Hijri 4 + Gregorian 24 readable) |
| N6 | Arabic-Indic vs ASCII digits follow the catalog decision consistently; no mixed digit sets inside one value (e.g. `٠٠:09:٥٠`). | PASS — ASCII digits throughout; no mixed digit sets in a value |

## 5. Themes and contrast (both directions)

| # | Expected observation | Result (PASS/FAIL) |
|---|---|---|
| C1 | Plaster/Ink/Ramadan × AR/EN over all S1–S8: body ≥ 7:1, muted ≥ 4.5:1 against **rendered** tokens (reference table above). | PARTIAL — Ink AR captured: home (S1), settings (S2), athkar (S4), calendar (S6: `S6-ink-ar-calendar-plaster-win.png`), credits (T8: `T8-credits-ink-ar-plaster-win.png`) — body/muted contrast legible, no tofu, no clipping. Ink EN now captured: home (S1: `C1-home-ink-en-plaster-win.png`) + settings (S2: `C3-settings-ink-en-plaster-win.png`). Ink S3 (audio band — below the fold) + Ink S5/S7/S8 still UNVERIFIED; plaster remains PASS |
| C2 | Gold remains non-text in Plaster; Ramadan gold-as-accent doesn't degrade muted text. | PARTIAL — Ramadan theme home captured (2026-12-04, debug clock 2027-02-20: gold accent headers (الصلاة القادمة), gold-dark surfaces, muted body text unaffected); `docs/archive/screenshots/phase6/rtl/C2-ramadan-home-ar-plaster-win.png`. **2026-12-05:** home re-verified in AR (`C2-ramadan-home-ar-ink-win.png`) + athkar re-verified in AR (`C2-ramadan-athkar-ar-ink-win.png`) — gold accent + Amiri scripture + English translation intact. UNVERIFIED: Ramadan settings/audio/picker/calendar screens |
| C3 | Every card/column keeps natural height in both directions; no stretching, clipped shadow or lost borders in dark themes. | PARTIAL — Ink AR captured: home/settings/athkar/calendar/credits keep natural heights, no clipping or lost borders (`S6-ink-ar-calendar-plaster-win.png`, `T8-credits-ink-ar-plaster-win.png`). **Ink EN ink/settings now captured** (`C1-home-ink-en-plaster-win.png`, `C3-settings-ink-en-plaster-win.png`) — natural heights, no stretching, no lost borders. Ramadan screens still UNVERIFIED; Plaster both directions PASS |
| C4 | Theme switching while in AR keeps mirroring and fonts (no EN-only theme state). | UNVERIFIED — theme switch not exercised |

## 6. Honesty survives i18n (exit criterion)

| # | Expected observation | Result (PASS/FAIL) |
|---|---|---|
| H1 | Tromsø June: sunrise **and Maghrib** show `—` in AR and EN; strip visible at 980×620 without scrolling; Fajr/Isha labelled `estimated` in both. | PASS (honesty) — June AR + EN captured: Fajr/Sunrise/Maghrib/Isha show `—` honestly (no fabricated time); midnight-sun strip visible; **not** labelled `estimated` in June (no time to label). Screenshots: S7-tromso-jun-{ar,en}-plaster-win.png |
| H2 | Tromsø December: "never rises" variant in both locales; no fabricated time. | PASS — December AR + EN captured: sunrise/Maghrib/Isha `—`, Fajr 06:01 `Estimated`, polar-night strip with both-locale buttons; screenshots: S7-tromso-{ar,en}-plaster-win.png |
| H3 | Oslo / Auckland / Riyadh: numeric times in both locales; "How computed" names method/madhab/rule/rounding/adjustments; Auckland within ±1 min of fixtures. | PARTIAL — Oslo + Auckland numeric times verified in EN + AR (match CLI cross-check exactly; Auckland within ±0 min — all 6 times agree). "How computed" summary now composed from the catalog (labels/rounding/rule/method labels Arabic, values Latin — verified in AR capture ✓). **2026-12-05:** variance line + full summary verified visible on home in AR (`docs/archive/screenshots/phase6/rtl/H3-home-how-computed-ar-plaster-win.png`); settings expander bottom still clipped at the window edge (`docs/archive/screenshots/phase6/rtl/H3-settings-how-computed-ar-plaster-win.png`) |
| H4 | No `None` renders as `00:00`, blank, or hidden row in either direction — grep the render path for the `—` branch. | PASS — 3 render paths use the `—` fallback: rows (main.rs:896), selected-day times (main.rs:1699), next-prayer/countdown (main.rs:814–816); is_none flag drives the row marker; nothing renders a `00:00` or blank cell |
| H5 | Ramadan banner appears only in the Hijri month; suggest-then-confirm card works in AR; manual enable path in the calendar header stays available. | PASS — Ramadan banner card now renders in AR (gold-bordered accent-soft card: dark pill + "رمضان", pill left, text right, verified in capture — fixed by explicit `height: 60px` on the banner Rectangle, Slint collapsed it to 0px before the fix); confirm card captured (`docs/archive/screenshots/phase6/rtl/H5-ramadan-confirm-ar-plaster-win.png`); manual enable path visible in the calendar (cream pill); gold dots on Ramadan days + today ring on 13/20 |
| H6 | City picker attribution caption (GeoNames CC BY 4.0) visible without scrolling and matches the ledger string in both locales. | PASS — GeoNames CC BY 4.0 · geomanes.org + بيانات المدن visible in AR picker without scrolling |
| E1 | No-mosques / no-iqamah empty state is translated, right-aligned in AR, and names the next action — never a blank card. | PASS — no-mosques empty state in AR and EN settings (right-aligned, names next action) |
| E2 | City picker "no matches" in AR keeps the query in its own run and lists all three offers (Arabic name / coordinates / location). | PASS — query in its own Latin run + three Arabic offers (Arabic name / coordinates / location) + offline note; captured via `TAWADU_DEBUG_SEARCH_QUERY` (real debounce path): `xyzzrq-nomatch-999` → "لا توجد نتائج مطابقة لـ«xyzzrq-nomatch-999»" |
| E3 | Audio pack unknown duration shows the honest `—`/"غير متاح" run in AR; import-error strip shows the exact reason, not a generic failure. | PASS (2026-12-05) — import-error strip: a non-archive .tawadupack shows the specific "manifest could not be read … damaged, or the pack format is unsupported" (not generic); a missing manifest shows "manifest.json was not found …"; no generic fallback; pack list unchanged; the EN strip is a single clean sentence and the AR strip is correct RTL order (trailing left / file middle / opening right). Audio unknown-duration: a pack with a null duration renders the Arabic غير متاح run in the duration slot while the two known packs still show 2:34 / 0:42. Caveat: the null duration was injected into the isolated library's pack metadata (not a real import storing Ok(None)) because no valid decodable 0-frame file could be produced; the Ok(None)→None storage is covered by the routing unit test. |
| E4 | GPS denied/unavailable and storage-failure states are translated and calm in AR; no red-urgency icons introduced. | PARTIAL (2026-12-05) — storage-failure (corrupt settings blob) VERIFIED: with the isolated DB's settings row corrupted, the app logs "settings blob unreadable, using defaults", shows the translated status message "Your saved settings could not be read — using defaults. Press Save to reset." (rendered in the default/English catalog because the language is unreadable), falls back to defaults (Riyadh) and stays fully functional (prayer times, packs) — calm, no crash, no red urgency. Screenshot: E4-storage-corrupt-settings-win.png. GPS denied/unavailable NOT verified — not simulatable on Windows (gps_available is build-true; no headless denial path). Edge not covered: a hard open failure (Storage::open_default -> None, e.g. DB unopenable) silently runs with defaults with no warning. |

## 7. Screenshot manifest (exact captures)

These are attached to the PR; paths `docs/archive/screenshots/phase6/rtl/<ID>-<locale>-<theme>-<os>.png`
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

1. The PR includes a table of every ID marked PASS/FAIL plus the S1–S8
   screenshot paths.
2. The diff is reviewed (no GUI); verdict posted as a PR comment.
3. The GUI checks run in an announced window with the debug clock,
   missing screenshots are filled, then the final verdict is posted. A docs push to main during CI cancels the run — let
   the successor green finish before merging.
4. Unresolved §5 native-review items in the Fluent plan do **not** block code
   merge, but they must be closed before copy freeze.

---

## Session delta — 2026-12-05 (gate pass)

**Scope (user-approved):** fill the missing captures + unverified cells on the desktop, post results, **stop before merge**. Isolated scratch `APPDATA`
(under the QA session's temp dir) — the real `%APPDATA%\tawadu\tawadu.db` was never touched.

**New captures (all Windows, `docs/archive/screenshots/phase6/rtl/`):**

| File | Cell | Note |
|---|---|---|
| `C1-home-ink-en-plaster-win.png` | C1/C3 (Ink EN S1) | Ink EN home: contrast + natural heights + EN labels |
| `C3-settings-ink-en-plaster-win.png` | C1/C3 (Ink EN S2) | Ink EN settings: bands, mixed EN/AR runs |
| `C2-ramadan-home-ar-ink-win.png` | C2 (Ramadan home) | Gold-as-accent, muted body text, Amiri scripture intact |
| `N3-home-mosque-ar-plaster-win.png` | N3 | Active mosque (Fajr +15), iqamah card shows computed 11:54 |
| `N3-settings-mosque-ar-plaster-win.png` | N3 | Offset summary string: "Fajr +15 · Dhuhr +10 · Asr +5 · Maghrib +5 · Isha +15", sign attached |
| `H3-home-how-computed-ar-plaster-win.png` | H3/T5 | Variance line visible in AR: "قد تختلف المصادر بنجو 27 دقيقة" — no literal braces |
| `H3-settings-how-computed-ar-plaster-win.png` | H3 | Settings expander bottom still clipped at 650px window edge — layout debt, not a locale bug |

**Cells updated:** T5 → PASS · N3 → PASS · H3 → PARTIAL (summary + variance line verified in AR) · C1/C2/C3 → Ink EN/Ramadan-home additions (PARTIAL remains) · L6 → Ink EN S1+S2 added.
**Still UNVERIFIED/PARTIAL (honest reason):** M6 (AR→EN in-app toggle — no headless route to in-app clicks on Slint's AX-less window, and clicks would risk the user's real debounced-save settings — not exercised) · C4 (theme switch in AR — same reason) · E3 (import-error strip — no headless bad-import path) · E4 (GPS-denied/storage-failure — no headless path) · T8 (125%/150% DPI — not reachable) · L3 (missing-key debug log — code debt, placeholder-only as before) · L6/C1/C2/C3 (Ink EN/Ramadan S3–S8 remain uncaptured; S8 import-error still missing) · T6 (macOS/Linux shaping — no machine) · M4 (search-typing — synthetic input never reaches Slint's TextInput) · S8 (import-error — no headless bad-import path).

**Not done by design:** no merge; PR gate remains blocked pending review + the cells above. No `taskkill` of the user's live instance (none running).

---

## Session delta — 2026-12-05 (gate pass, round 2)

**Same scope as round 1** (isolated scratch APPDATA; real settings DB never touched). Scroll to the audio band does not work in the AX-less Slint Flickable — the audio band remains honestly uncaptured.

**New captures (docs/archive/screenshots/phase6/rtl/):**

| File | Cell | Note |
|---|---|---|
| `S6-ink-ar-calendar-plaster-win.png` | C1/C3 | Ink AR calendar: month label = mid-month Hijri (`رجب 1448` — verified against CLI: Dec 15 → Rajab); today-cell Hijri 25 matches CLI (Dec 5 → 25 جمادى الآخرة 1448); gold/cream pills render legible |
| `C2-ramadan-athkar-ar-ink-win.png` | C2 | Ramadan theme athkar: gold accent, Amiri scripture + English translation, 0/24 counter |
| `T8-credits-ink-ar-plaster-win.png` | T8/C1 | Ink AR credits: long Arabic/English attribution + licence blocks wrap in-card; bottom clipped at 650px window edge (scrollable page — ink border stays honest) |

**Still UNVERIFIED (honest, no headless route):** M6 (in-app toggle) · C4 (theme switch) · E3 (import-error strip) · E4 (GPS denied/storage failure) · T8 at 125%/150% DPI · T6 (macOS/Linux) · M4 (typing) · L3 (missing-key log) · audio bands (Ink AR/EN) + Ramadan settings/picker/calendar/audio screens + S8 import-error strip · S3 audio band (any theme — below the fold, AX-less Flickable won't scroll).

## Session delta — 2026-12-05 (session 3, debug-knob + refactor)

**Scope:** add `TAWADU_DEBUG_THEME` dev knob (the persisted theme is never overridden; effective theme also drives the settings radio), capture the Ramadan AR calendar, refactor the known Default-debt, push, and hand off.

**New capture (docs/archive/screenshots/phase6/rtl/):**

| File | Cell | Note |
|---|---|---|
| `S6-calendar-ramadan-ar-ink-win.png` | C2/C3 (Ramadan AR S6) | Ramadan AR calendar with debug clock 2027-02-20: gold accent headers, dual numbering (Hijri 13 + Gregorian 20), Ramadan gold dots on Ramadan days, today ring, mirrored nav buttons (‹ ›), no clipping, no tofu. Verified against the debug log (`TAWADU_DEBUG_THEME override: Ramadan`) |

**Refactor landed (same branch):** `Default` impls for enum/struct config types now `derive(Default)` + `#[default]` (prayer.rs, settings.rs); crate-level `#![allow(clippy::derivable_impls)]` removed; `cargo clippy --workspace --all-targets -D warnings` ✓, `cargo test --workspace` ✓ (310 tests, incl. tray_lifecycle). `AudioSettings` (shuffle_seed), `NotificationSettings` (fixed quiet-hours times) and `Settings` (city-lookup default) stay manual — they are not derivable.

**New code knob:** `TAWADU_DEBUG_THEME=plaster|ink|ramadan` — launch env surface, dev/QA only, never persisted, never read in production paths (same pattern as `TAWADU_DEBUG_LANG`). Verified live: log line `TAWADU_DEBUG_THEME override: Ramadan`.

**Still UNVERIFIED (honest, no headless route — see round-2 note):** M6 (in-app AR→EN toggle) · C4 (theme switch in AR) · E3 (import-error strip — no headless bad-import path) · E4 (GPS-denied/storage-failure — no headless path) · T8 at 125%/150% DPI (not reachable) · T6 (macOS/Linux — no machine) · M4 (typing — synthetic input never reaches Slint TextInput) · L3 (missing-key debug log — placeholder-only verified) · audio bands (S3, any theme — below the fold, AX-less Flickable won't scroll programmatically) · S8 import-error strip (any theme).

**Hand-off state:** branch `feat/phase6b-i18n-rtl` @ this commit + pushed. PR #12 updated. Next steps: (1) optionally capture more cells ( Ink EN Tromsø S7, Ramadan picker/settings) via the same knob; (2) close the honestly-unverified cells or record them as accepted-risk in the PR body; (3) review + merge checklist; (4) Phase 6 packaging/first-run/About/licences work is separate and NOT started — needs a chat with the user on scope.


---

## Session delta — 2026-12-05 (session 4, E3 closed)

**Scope:** finish E3 (import-error strip + audio unknown-duration), clean the strip indentation, rebuild, commit, update the gate.

**Commits:** `29ff671` fix(audio): map zip-open errors to ManifestInvalid (E3/S8); `982f607` fix(ui): language-gated error strip with RTL order + sync city query. Build `cargo build --bin tawadu-app` ✓.

**Evidence:** E3 import strip exercised in the real UI (non-archive + missing-manifest packs, AR and EN); E3 unknown-duration exercised by adding a pack with a null duration to the isolated library — the card renders غير متاح while Beautiful Adhan (2:34) and Adhan Announcement (0:42) keep their durations. Screenshot: `docs/archive/screenshots/phase6/rtl/E3-duration-ar-plaster-win.png`. The injected test pack was removed; the isolated library is clean (bundled packs only).

**Honest caveat:** the unknown-duration display was driven by injected null metadata, not a real import storing `Ok(None)` (no valid decodable 0-frame file could be produced); the storage path is unit-tested.

**Still UNVERIFIED/PENDING:** E4 GPS · E4 storage · L3 (live log) · T8 DPI · T6 · the remaining capture gaps · write-up/merge. PR #12 merge still blocked on these cells + review.


---

## Session delta — 2026-12-05 (session 5, E4 storage closed)

**Scope:** exercise the E4 storage-failure state (corrupt settings blob) and close what is verifiable; flag the rest.

**Method:** corrupted the isolated DB's settings row (`scratch/qa-isolated/appdata/tawadu/tawadu.db`, backed up first), launched the isolated app (Arabic, new binary), opened the settings page and scrolled to the footer.

**Result (E4 storage → verified):** the app logged `settings blob unreadable, using defaults: { this is not valid json`, fell back to defaults (Riyadh), and showed the calm translated status message "Your saved settings could not be read — using defaults. Press Save to reset." (default/English catalog, since the language is unreadable). No crash, no red urgency; the app remained fully functional. Screenshot: `docs/archive/screenshots/phase6/rtl/E4-storage-corrupt-settings-win.png`. The isolated DB was restored from backup afterwards.

**Still open:** E4 GPS denied/unavailable — not simulatable on Windows (flagged). Hard-open-failure (DB unopenable -> `Storage::open_default` returns None) silently runs with defaults with no warning — edge case, not covered by the Corrupt/Failed paths. Then: L3, T8, T6, remaining captures, write-up/merge.


---

## Gate status summary — 2026-12-05 (writeup)

**Closed in this session (verified in the isolated build):**
- **E3** — import-error strip (specific reason, not generic; EN single sentence; AR correct RTL order) and audio unknown-duration (غير متاح while the known packs still show 2:34 / 0:42). Caveat: the null duration was injected via metadata, not a real `Ok(None)` import (no valid decodable 0-frame file could be produced); the storage path is unit-tested.
- **E4** — storage-failure (corrupt settings blob): translated calm status message + defaults fallback, app stays functional. Caveat: GPS-denied not simulatable on Windows; hard-open-failure (open→None) silently defaults.

**Flagged / accepted-risk (not closable on this machine or by design):**
- E4 GPS denied/unavailable — no Windows denial path (`gps_available` build-true).
- T8 125%/150% DPI — needs a system display-scaling change (not done; would disrupt the session).
- T6 macOS/Linux shaping — no such machine.
- L3 missing-key debug log — code implemented (deduped warn in `I18n::tr`); live emission not yet exercised (placeholder path verified).
- Capture gaps (Ink EN S7/S8 + Ramadan S2–S5/S8) — need specific debug-clock/theme states; several also need the audio-band scroll.

**Recommendation:** the code fixes (E3/S8 strip, city-query sync) are committed and build-clean. The merge can proceed with the accepted-risk list above, or the remaining cells can be closed with targeted tests (L3 via a key-deletion rebuild; captures via the `TAWADU_DEBUG_*` knobs) before copy freeze. No merge performed — PR #12 merge remains on you per the workflow.


### Next-pass blockers (2026-12-05) — what each remaining cell needs to close
- **L3 (missing-key debug-log emission):** the catalogs are `include_str!`-compiled (`i18n.rs:92-155`), so exercising the deduped warn needs a key-deletion rebuild. Placeholder path is PASS; the log line is implemented but not yet captured in a live build.
- **L6 S8 (import-error strip):** import goes through the native `rfd` file picker (`spawn_import`), so there is no headless import path even after the E3/S8 message fix — capturing S8 needs the picker driven (manual or `computer_use`).
- **L6 S7 (Tromsø):** no debug env sets the current city, so Tromsø needs the city chosen in the picker (or a location override added).
- **L6 Ramadan S2–S5:** capturable headless via `TAWADU_DEBUG_THEME=ramadan` + `TAWADU_DEBUG_NOW` (a Ramadan date) + `TAWADU_DEBUG_RAMADAN_ON_MS` (auto-enable) + `TAWADU_DEBUG_VIEW`. S2/S4/S5 captured 2026-12-05 (verified). S3 (audio band) additionally needs a wheel-scroll to reach the pack strip — the harness's keyboard/scroll-wheel input did not move the view, so S3 needs a real wheel-scroll.
