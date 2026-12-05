# T1 — Finish the Phase 6B RTL/i18n visual gate and merge 6B → main

**Goal:** pass the acceptance gate in `docs/phase6-rtl-gate.md`, then merge
`feat/phase6b-i18n-rtl` into `main` (via PR, like all 11 previous PRs).

## Exit criteria (from `docs/phase6-rtl-gate.md` — read it before starting)

- All **8 screens** verified in AR and EN (exact table at the bottom of
  `docs/phase6-rtl-gate.md`): S1 home, S2 settings top (LOCATION + MOSQUES),
  S3 settings AUDIO, S4 athkar view, S5 city picker (`مكة` search),
  S6 calendar, S7 Tromsø home (June + December), S8 empty states
  (mosque-empty / no-results / import-error).
- No mixed-script text runs (one script per run), no clipping or overlap,
  fonts render correctly (Arabic shaping with Amiri/IBM Plex Arabic), controls
  (lists, badges, toggles, steppers) point the right way in each language,
  Tromsø shows "No sunrise" / equivalent in both languages.
- **Every Result cell in the gate tables is filled** with PASS + evidence
  reference or a documented flag: the `T1–T8` bidi/shaping rows, the `L1–L6`
  locale rows, and `C1` contrast row (all currently `PASS / FAIL [ ]` — empty
  means FAIL). L6 alone demands both AR and EN captured for every S1–S8.
- T6 (macOS/Linux shaping): no such machine here → record an **explicit
  documented flag** in the table (the gate explicitly allows this).
- Green gate (`fmt + clippy -D warnings + tests`) on the merge commit.
- `docs/ROADMAP.md` 6B checkboxes + `HANDOFF.md` §4/§5 updated.

## What already exists (verified 2026-12-03)

- `crates/tawadu-app/src/i18n.rs` — `I18n` service over the real `fluent`
  crate; 8 catalogue files per language (`locales/{en,ar}/*.ftl`, 241 keys).
  `include_str!` at compile time → **no codegen step**: adding a key = edit
  `.ftl` + add the `AppI18n` property in `ui/main.slint` + setter call in
  `main.rs` (see `apply_i18n` there).
- `main.slint` has the `AppI18n` global; `main.rs` applies strings on startup
  and on locale change; missing keys degrade to the English default.
- Fonts embedded via `fontique` (Amiri, IBM Plex Sans, IBM Plex Sans Arabic) —
  Arabic shaping works (see existing screenshots).
- Prior work left scratch scripts: `scratch/pass_d_mirror.py`,
  `scratch/transform_main_slint.py` etc. — manual mirror passes were used
  before. **Before repeating that, check Slint 1.19's automatic RTL support**
  (`Window` `direction` property): if automatic mirroring works, it is the
  right fix and the manual passes become unnecessary.
- Screenshots on disk: `S1-ar-plaster-win.png`, `S2-…`, `S3-…`, `S4-…`,
  `S6-…` (AR, i18n applied but with the defects below). **Missing: S5, S7,
  S8** — and the EN counterparts of all 8.

## Verified defects (2026-12-03, from screenshots + grep — fix list)

1. **Hardcoded English in `ui/main.slint`** (exact lines at HEAD `7da098e`):
   - `"NEXT PRAYER"` — lines 1151, 1452
   - `"NEXT IQAMAH"` — lines 1191, 1492
   - `"Primary:"` — lines 2726, 2749
   - `"Auto"` — lines 3384, 3435
   - `"Tawadu · تواضع"` — lines 1048, 1103 (mixed-script run; make it
     locale-driven: `Tawadu` alone, or the localised title)
   - `"seconds"` unit label on the settings slider (visible in S3)
   - (`"+"`, `"−"`, `"%"` are fine as-is.)
2. **Prayer names in the day list are English** ("Fajr, Sunrise, Dhuhr, Asr,
   Maghrib, Isha") — they come from Rust (timeline data → `main.rs`). Add
   per-prayer keys to both `.ftl` files (ar: الفجر، شروق، الظهر، العصر،
   المغرب، العشاء — verify the AR words with the project's existing AR
   conventions in `locales/ar/common.ftl`) and wire them through.
3. **Rust-side English strings**: banner body "The prayer has started at the
   mosque" (`main.rs:2377` — visible as the EN toast in S3); also check
   "Saved", "Default" (voice pill), and any other user-facing literals in
   `main.rs`/`notify` paths.
4. **S3 clipping**: the "استيراد من ملف…" button is cut off — widen or
   shorten the string.
5. **Bad AR translation**: "تواني" on the settings screen is not a word —
   should be ثانية/ثوانٍ. Check `locales/ar/common.ftl` for this key.
6. **Mirroring incomplete**: layout is still LTR (day list on the left,
   header order "Riyadh · الرياض" reads LTR). The gate expects mirrored
   sections in AR. City names (Riyadh in Latin) are an accepted **flag** per
   the gate — do not block on them.

## Steps

1. Read `docs/phase6-rtl-gate.md` + `HANDOFF.md` §6 (Slint conventions).
2. Verify current gate state: run the green gate, run the app, confirm the
   defect list above (line numbers may have drifted if you rebase).
3. Investigate Slint 1.19 automatic RTL (`direction` on `Window`). Decide:
   automatic (preferred) vs. explicit mirror passes.
4. Add missing Fluent keys (en+ar), `AppI18n` properties, and `main.rs`
   setters for: card headers (next prayer / iqamah), prayer names ×6,
   banner strings, "Saved", "Default", "Primary:", "Auto", "seconds", title.
5. Localize the Rust-side strings (item 3) — keep `tawadu-core` UI-free:
   strings are applied in `tawadu-app` (`main.rs`), not in core.
6. Fix clipping (item 4) and the bad AR word (item 5).
7. RTL mirror pass (item 6), whichever mechanism you chose in step 3.
8. Re-screenshot **all 8 screens in AR and EN**. Use
   `TAWADU_DEBUG_NOW` for S7 (Tromsø, e.g. 2026-06-21 and 2026-12-21) and S8
   (no city / empty states). Name per the convention in the README handoff.
9. Review each screenshot: mixed runs? clipping? control direction? Fill the
   gate table Result cells with screenshot references; record T6 as a flag.
10. Green gate → commit → **PR to main** (title pattern:
    `6B: … — visual gate PASS`) → CI ×3 green → merge.
11. Update `docs/ROADMAP.md` (6B done) and `HANDOFF.md` §4/§5.

## Pitfalls

- Slint callbacks take **unnamed params**; `TextInput.edited` takes **no
  args** (read `self.text`); use `SharedString` in callback closures;
  callbacks register on the **strong** handle while closures capture `Weak`;
  the settings page is inside a `Flickable` (five cards outgrow the window) —
  keep it there.
- Plaster screenshots do **not** count as PASS evidence.
- One script per text run — no `EnAr` mixing inside a single `Text`.
- Never invent a time: Tromsø polar-day cells must say "No sunrise", not a
  fake value.
- Don't commit the 80 MB `packaging/` staging — that's T2's problem, not
  yours; leave it untracked.
