# Phase 6 — RTL / i18n visual gate (falsifiable)

> **Gate contract for Forge's Phase 6 slice 1 (Fluent catalogs + RTL layout).**
> Atlas verifies; a failure of any `[ ]` item blocks the merge. This document
> extends — never replaces — Prism's Phase 5 §9 gate in
> [`phase5-ui-proposal.md`](phase5-ui-proposal.md), which remains in force.
>
> **Authorship note (honest):** written by Atlas on 2026-11-28 because Prism's
> session was stuck in a provider rate-limit retry and the gate was needed for
> Forge's PR. It is derived from Prism's §9, the brand tokens in
> `design/brand.md`, and the catalog rules in
> [`phase6-fluent-plan.md`](phase6-fluent-plan.md). **Prism must review this
> checklist before it is final**; that review is a docs-only follow-up.

Debug clock (deterministic screenshots): `TAWADU_DEBUG_NOW`,
`TAWADU_DEBUG_TIME_SCALE`, `TAWADU_DEBUG_BANNER_MS`, `TAWADU_DEBUG_AUTOCLOSE_MS`,
`TAWADU_DEBUG_AUTOQUIT_MS`, `TAWADU_DEBUG_MAX_SLICE_MS`. Announce any GUI window
on the PR *before* `taskkill`/relaunch — the app has a machine-global
single-instance lock.

## 1. Locale selection and fallback

| # | Check (expected observation) | Pass |
|---|---|---|
| L1 | Settings exposes AR and EN; switching repaints every visible surface immediately, no restart. | [ ] |
| L2 | Locale choice survives restart (DB read-back, not just in-memory). | [ ] |
| L3 | Deleting one key from a `.ftl` shows the honest placeholder + a debug log — never a raw key ID, blank, or invented value. | [ ] |
| L4 | Key-set parity: `docs/*-ui-strings.md` ↔ `en/*.ftl` ↔ `ar/*.ftl` set diff is empty across all 241 keys (69 audio + 43 athkar + 129 phase5). | [ ] |
| L5 | `phase5-ramadan-restore-theme` is absent (superseded key not migrated). | [ ] |

## 2. Mirroring — every surface, both directions

| # | Check | Pass |
|---|---|---|
| M1 | EN→AR mirrors the home surface (banner, next-prayer card, athkar card) with `alignment: start`; no dead-space stretching. | [ ] |
| M2 | Settings bands mirror: AUDIO, CALENDAR/appearance, city/mosque sections, per-event voice rows, Credits. | [ ] |
| M3 | Athkar item view mirrors; counter and reference stay in the correct visual order. | [ ] |
| M4 | City picker mirrors: search field icon, result rows, recents, manual-coordinate form; ↑/↓/Enter/Esc still work with focus in the field. | [ ] |
| M5 | Calendar month grid mirrors; day cells, today ring and nav buttons stay attached to the correct edges; dual numbering readable. | [ ] |
| M6 | AR→EN returns to the original layout pixel-for-pixel apart from translated text (no sticky RTL state). | [ ] |
| M7 | Mixed-locale flows (Arabic UI + Latin coordinates/IANA ids/country names, English UI + Arabic athkar corpus and Hijri month names) keep each script in its own run. | [ ] |

## 3. Text integrity

| # | Check | Pass |
|---|---|---|
| T1 | Zero newly added mixed-script `text:` strings — grep the diff for Arabic and Latin in one literal. | [ ] |
| T2 | Arabic runs are shaped and RTL on Windows; no letter-spacing on any Arabic run. | [ ] |
| T3 | Fluent placeables (`{$x}`) render as their own run; bidi never reorders a sentence. | [ ] |
| T4 | Counted-noun keys pick the correct CLDR form in both locales (Arabic: zero/one/two/few/many/other; English: one/other). Spot-check `phase5-city-results-cap` and `phase5-highlat-variance`. | [ ] |
| T5 | N6 composed copulas (`{is|are}`, `{has|have}`) are Fluent select expressions; no literal brace text reaches the UI. | [ ] |
| T6 | macOS/Linux Arabic shaping verified or explicitly flagged as unverified in the PR report — never claimed. | [ ] |

## 4. Themes and contrast (all four views × three skins)

| # | Check | Pass |
|---|---|---|
| C1 | Plaster, Ink, Ramadan each render all four views with body ≥ 7:1 and muted ≥ 4.5:1 contrast, measured against the actual rendered tokens. | [ ] |
| C2 | Gold remains non-text in Plaster; Ramadan gold-as-accent doesn't degrade muted text. | [ ] |
| C3 | No card or column stretches into dead space in either direction. | [ ] |

## 5. Honesty survives i18n (exit criterion)

| # | Check | Pass |
|---|---|---|
| H1 | Tromsø June: sunrise is `—` in AR and EN; strip visible at 980×620 without scrolling; Fajr/Isha labelled `estimated` in both. | [ ] |
| H2 | Tromsø December: "never rises" variant in both locales; no fabricated time. | [ ] |
| H3 | Oslo / Auckland / Riyadh: numeric times in both locales; "How computed" names method/madhab/rule/rounding/adjustments; Auckland within ±1 min of fixtures. | [ ] |
| H4 | No `None` renders as `00:00`, blank, or hidden row in either direction — grep the render path for the `—` branch. | [ ] |
| H5 | Ramadan banner appears only in the Hijri month; suggest-then-confirm card works in AR; manual enable path in the calendar header stays available. | [ ] |
| H6 | City picker attribution caption (GeoNames CC BY 4.0) visible without scrolling and matches Scout's ledger string in both locales. | [ ] |

## 6. Gate execution

1. Forge opens the PR with a table of the checks above marked pass/fail plus
   screenshot paths for C1–C3 and H1–H3.
2. Sentinel reviews the diff (no GUI); verdict posted as a PR comment.
3. Atlas runs the GUI checks in an announced window with the debug clock, then
   posts the §9 verdict. A docs push to main during CI cancels the run — let
   the successor green finish before merging.
4. Unresolved §5 native-review items in the Fluent plan do **not** block code
   merge, but they must be closed before copy freeze.
