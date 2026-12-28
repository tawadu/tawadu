# Phase 6 — Native-review record (Quill, 2026-11-29)

> **Archived** — land/decision history. Superseded by the shipped en/ar catalogs (343 keys per locale) — see [phase5-ui-strings.md](../phase5-ui-strings.md) §12.

> Executes the native-review queue of [`phase6-fluent-plan.md`](phase6-fluent-plan.md) §5
> (15 flags from `phase5-ui-strings.md` §12) plus the three in-context items,
> before copy freeze. Verdicts are final for the shipped catalogs; any future
> change re-opens this queue.

## Method

Each flag was checked against the shipped AR copy in `locales/ar/*.ftl`
(generator output from the string docs) and, where the flag concerned a value
or an in-context phrase, against the live code (`crates/tawadu-core/src/cities.rs`,
`crates/tawadu-app/src/main.rs`) and the UI surface. Fixes were applied to the
source docs (the single copy source) and the catalogs regenerated with
`scripts/gen_locales.py`; parity tests (en ≡ ar, 239 keys) re-pass after
regeneration.

## Flag verdicts

| # | Key | Verdict | Rationale |
|---|---|---|---|
| 1 | `phase5-city-results-cap` | **APPROVED** | Cap is 50 (`main.rs`: `hits.len() >= 50`). In the 11–99 range the Arabic counted noun takes the **singular** — "أول 50 نتيجة" is grammatically correct as shipped. "مدخل" is a weaker word for search results, and the noun-free phrasing would drop the count the EN carries. |
| 2 | `phase5-highlat-variance` | **APPROVED** | "قد تختلف المصادر بنحو …" reads naturally; the six-CLDR table is correct (numeral dropped for one/two; accusative `دقيقةً` for many; bare `دقيقة` for 100+). |
| 3 | `phase5-highlat-rule-*-desc` | **FIXED (3 keys)** | The implied subject is the feminine rule (القاعدة) and the doc's own `selector-caption` already uses the feminine verb ("تغيّر هذه القواعد"). The three descs used masculine "يقدّر"/"يضع" — changed to **"تقدّر"** (middle, seventh) and **"تضع"** (angle) for consistent agreement. |
| 4 | `phase5-highlat-explain-body-*` | **APPROVED** | Both polar sentences read as complete sentences after the facts the engine cannot supply are omitted; "لا تغيب/لا تشرق الشمس أبداً، فلا يوجد شروق أو غروب يُحسب" is natural. |
| 5 | `phase5-ramadan-banner-title` | **APPROVED** | Bare "رمضان" confirmed. The banner is an informational month marker with a mode affordance, not a greeting card; a festive "رمضان كريم/مبارك" would be out of place in a system banner and would have no EN parallel. |
| 6 | `phase5-mosque-done` | **FIXED** | "إتمام" in a mosque/worship context risks reading as "completion of worship" (إتمام الصلاة). Replaced with **"تم"** — the standard, unambiguous UI Done. EN "Done" unchanged. |
| 7 | Hijri month 04 | **APPROVED** | Kept **ربيع الآخر**: it is the standard form in Saudi official usage (the app's target audience); `hijridate`'s ربيع الثاني is the variant, not an error. The app's table is the source of truth for display. |
| 8 | `phase5-city-use-location-privacy` | **APPROVED** | "تُقرأ مرة واحدة وتبقى على هذا الجهاز. لا يُرسَل شيء إلى أي مكان." is accurate (the app sends nothing, assisted-GPS or not) and reads naturally as a collective-feminine subject (the read data). |
| 9 | `phase5-highlat-strip-rule-estimated` / `-plain-estimated` | **APPROVED (with note)** | The events run is always masculine (prayer names: الفجر/الظهر/…/العشاء), so the singular passive "يُقدَّر" agrees via the first conjunct for one and for two events. A strict dual "يُقدَّران" is unreachable in a single template without adding a count argument the contract forbids; the shipped form is the accepted practice and reads fine. |
| 10 | `phase5-highlat-strip-undefined` | **APPROVED** | " {$events}: لا وقت محدد." — the colon construction reads as a complete label-sentence and avoids dual/plural copula agreement. |
| 11 | `phase5-highlat-moonsighting-substitution` | **FIXED** | Preposed demonstrative "عند هذا خط العرض" was awkward; reordered to the natural postposed form **"عند خط العرض هذا"**. The meaning (seasonal estimate by the Moonsighting Committee method) survives intact. |
| 12 | `phase5-highlat-sun-never-reaches` / `-sun-computed` | **APPROVED** | "لذا" connects correctly to whatever composed event sentences follow (they are full clauses). "الشروق والغروب محسوبان من الشمس" — dual "محسوبان" is correct. |
| 13 | `phase5-notify-suhur` / `-iftar` | **APPROVED** | "تذكير بالسحور · { $title }" — the `·` separator is neutral, the base-title hand-off works for any composed title, and the prefix reads naturally as a notification title. |
| 14 | `phase5-city-tz-search-placeholder` | **APPROVED** | "ابحث عن منطقة زمنية" is clear without the IANA acronym; the acronym adds nothing for the target user. |
| 15 | `phase5-city-manual-error-both` | **APPROVED** | Two well-formed sentences; the repeated { $min }/{ $max } values read cleanly in the "بين X و Y" construction. |

## In-context items (must be seen in context)

1. **N7 Ramadan confirm card** (`confirm-on-title` / `confirm-off-title` /
   `confirm-off-body`): "أتريد تفعيل وضع رمضان؟" / "أتريد إيقاف وضع رمضان؟" /
   "أأستعيد السمة السابقة؟ تتوقف أسماء تنبيهي السحور والإفطار وعلامات التقويم."
   — **APPROVED.** "أتريد" is the natural Gulf-MSA question form for this
   audience; the off-body's subject (reminder names + calendar marks) agrees
   with "تتوقف" and the consequence is stated exactly.
2. **إتمام** (mosque editor Done): reviewed in context — it sits in the mosque
   profile editor under worship-related labels, which is exactly where the
   connotation risk is real. **FIXED to "تم"** (flag 6).
3. **Hijri month 04**: reviewed against the calendar surface and the engine
   table — **APPROVED, kept ربيع الآخر** (flag 7).

## Outcome

- **12 approved as shipped, 3 fixed** (5 catalog keys changed:
  `phase5-mosque-done`, `phase5-highlat-rule-middle-desc`,
  `phase5-highlat-rule-seventh-desc`, `phase5-highlat-rule-angle-desc`,
  `phase5-highlat-moonsighting-substitution`).
- Fixes applied in `phase5-ui-strings.md` (source of truth); catalogs
  regenerated; 18/18 i18n tests pass (parity, parse, plural tables).
- **Copy is frozen** as of this record. Any wording change after freeze
  requires a new review entry here.
