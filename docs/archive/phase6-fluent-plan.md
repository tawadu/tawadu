# Phase 6 — Fluent catalog plan (AR / EN)

> **Phase 6 prep, docs-only.** This file is the migration contract from the three
> shipped bilingual string documents to Fluent `.ftl` catalogs. No code or UI
> change is made here. Forge consumes this plan for Phase 6 slice 1.
>
> **Authorship note (honest):** this plan was written by Atlas on 2026-11-28
> because Quill's assigned model was exhausted until 07:00 AST and four prior
> bot attempts died on provider rate limits. The key counts and flags below are
> extracted from the shipped documents, but the **native-review queue in §5
> **has not been re-confirmed by Quill** — Quill must review it before copy
> freeze.
>
> **Status (2026-11-29): reviewed — copy frozen.** Quill (acting, full team
> takeover) closed all 15 flags + 3 in-context items: 12 approved, 3 fixed.
> Record: [`phase6-native-review.md`](phase6-native-review.md).

Sources: [`audio-ui-strings.md`](audio-ui-strings.md) §2,
[`athkar-ui-strings.md`](athkar-ui-strings.md) §2/§6,
[`phase5-ui-strings.md`](phase5-ui-strings.md) §2/§6/§12,
[`ROADMAP.md`](ROADMAP.md) Phase 6, [`phase6-performance-budgets.md`](phase6-performance-budgets.md).

## 1. What actually exists (measured, not guessed)

Key counts were extracted programmatically from the `| \`key\` |` table rows of
the three catalogs:

| Catalog | Keys | Family breakdown |
|---|---:|---|
| `audio-ui-strings.md` | 69 | `audio-error` 12, `audio-pack` 6, `audio-remove` 4, `audio-event` 4, `audio-voice` 4, `audio-mode` 3, `audio-trim` 3, `audio-empty` 3, `audio-import` 3, `audio-preview` 2, misc 25 |
| `athkar-ui-strings.md` | 43 | `athkar-context` 8, `athkar-time` 7, `athkar-corpus` 4, `athkar-error` 4, `athkar-reset` 3, `athkar-item` 3, `athkar-progress` 3, `athkar-complete` 2, `athkar-empty` 2, misc 7 |
| `phase5-ui-strings.md` | 129 | `phase5-city` 34, `phase5-highlat` 31, `phase5-mosque` 24, `phase5-cal` 23, `phase5-ramadan` 10, `phase5-error` 4, `phase5-notify` 2, misc 1 |
| **Total** | **241** | Three separate catalogs, one key namespace per source document. |

The "129-key catalog" in earlier notes means **Phase 5 only**. Phase 6 must
migrate all **241** keys; treating 129 as the whole app is an orphan-source bug.
Reproduce with:
`grep -oE '\| \`[a-z][a-z0-9_.-]+\` \|' docs/*-ui-strings.md | sort -u`.

## 2. `.ftl` layout

One locale directory per language, one module per UI surface:

```
locales/en/{common,audio,athkar,city,highlat,mosque,calendar,credits}.ftl
locales/ar/{common,audio,athkar,city,highlat,mosque,calendar,credits}.ftl
```

Key names keep their existing identifiers verbatim (hyphens are legal in Fluent
identifiers) so each row in the source docs maps 1:1 and a review can diff the
two sides mechanically. Group by family name above; do not rename on migration.

- `common.ftl` — shared cancel/close/error labels (`phase5-cancel`, …).
- `audio*.ftl` — audio pack, event routing, preview, trim, import errors, credits.
- `athkar*.ftl` — contexts, times, counters, corpus attribution/errors.
- `city/highlat/mosque/calendar*.ftl` — the Phase 5 families, Ramadan in `calendar.ftl`.

## 3. Syntax mapping (binding)

1. `{ $… }` placeholders in the source docs become Fluent variables:
   `{ $minutes }` → `{$minutes}`. Latin values (coordinates, country names,
   IANA timezone ids, rule names, numbers) stay **variables**, never literal
   text inside an Arabic string.
2. **One script per rendered `Text` run** (rule inherited from
   `audio-ui-strings.md` §2 and `main.slint`'s header comment). Fluent keeps
   the variable as a separate placeable; the UI must render that placeable in
   its own run. Do not concatenate Arabic and Latin into one Slint `text:`.
3. Composed code choices in the source docs become Fluent variants, not
   literal brace text: N6's `{is|are}` / `{has|have}` copulas and the
   `-estimated` strip keys are **select expressions** on a `count`-derived
   variable. Rust chooses the category; the string files carry the wording.
4. `phase5-ramadan-restore-theme` is **superseded** by the N7 Ramadan decision
   (suggest-then-confirm). Do not migrate it: mark it retired in the map.
5. Missing key → visible honest fallback (an em dash plus a debug log), never a
   raw key ID and never a fabricated number/time. An honest empty label beats a
   plausible-looking value.
6. `tawadu-core` stays free of UI and locale types: the plural-category helper
   lives in `tawadu-app`, fed only by the count already computed for the view.

## 4. Plural variants (the quality bar)

From `phase5-ui-strings.md` §6 and `athkar-ui-strings.md` §6:

- Arabic counted nouns use the six CLDR categories: `zero`, `one`, `two`,
  `few`, `many`, `other`. Keep the shipped distinctions — e.g. the variance
  `دقيقة واحدة` is the `[one]` form; do not collapse to a single plural.
- English uses `one` / `other`.
- A select variant is required for every key whose source table shows a
  counted-noun form or a `{…|…}` composition. Keys with no count keep a single
  variant; a plural selector on a fixed string is noise, not correctness.

## 5. Native-review queue (carry forward before freeze)

From `phase5-ui-strings.md` §12 (15 flags) — these are **unresolved**, not
approved translations:

1. `phase5-city-results-cap` — نتيجة vs مدخل vs noun-free phrasing.
2. `phase5-highlat-variance` — "about N minutes" phrasing + plural table.
3. `phase5-highlat-rule-*-desc` — read plain-language wording aloud.
4. `phase5-highlat-explain-body-*` — confirm stripped sentences still read whole.
5. `phase5-ramadan-banner-title` — bare "رمضان" vs "Ramadan Mubarak".
6. `phase5-mosque-done` — إتمام must not read as completion of worship.
7. Hijri month 04 — shipped **ربيع الآخر**, `hijridate` says **ربيع الثاني**; confirm.
8. `phase5-city-use-location-privacy` — "nothing leaves this device" wording.
9. `phase5-highlat-strip-rule-estimated` / `-plain-estimated` — Arabic verbal
   forms for one and for two events.
10. `phase5-highlat-strip-undefined` — colon construction completeness.
11. `phase5-highlat-moonsighting-substitution` — reordered sentence meaning.
12. `phase5-highlat-sun-never-reaches` / `-sun-computed` — connector agreement.
13. `phase5-notify-suhur` / `-iftar` — `·` separator + base-title hand-off.
14. `phase5-city-tz-search-placeholder` — IANA acronym deliberately dropped in AR.
15. `phase5-city-manual-error-both` — repeated variables in two AR sentences.

Plus the Ramadan confirm-card copy from N7, `إتمام`, and Hijri month 04 are the
three phrases the native reviewer must see in context, not in isolation.

## 6. Migration checklist (per family, not per row)

- [ ] All 241 keys accounted for: 69 audio + 43 athkar + 129 phase5; union check
      against the three source docs passes with zero orphans.
- [ ] Retired key `phase5-ramadan-restore-theme` excluded explicitly.
- [ ] Every Latin value is a Fluent variable rendered as its own run.
- [ ] Every counted-noun key has the required variants in both locales.
- [ ] Composed N6 copulas replaced with select expressions.
- [ ] §5 flags carried into the native-review queue with source line references.
- [ ] Missing-key fallback tested (honest placeholder, no raw ID, no invented value).
- [ ] Quill reviews §5 before copy freeze (deferred from this Atlas-authored plan).

## 7. Verification for the Phase 6 gate

- Programmatic key-set parity: source docs ↔ `en/*.ftl` ↔ `ar/*.ftl` (set diff,
  not a hand-counted claim).
- Unit tests for locale selection, fallback and plural-category mapping,
  written RED before the implementation.
- Visual spot-check in both directions using Prism's RTL gate contract
  (`docs/phase6-rtl-gate.md` when landed), with a window announced first.
