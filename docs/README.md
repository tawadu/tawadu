# Tawadu documentation index

Every document in `docs/`, what it is, and whether it is still **canonical**
(describes and governs what ships), **reference** (a record or ledger you
consult), or **archive** (history — do not build from it).

Start at the repo root: [`README.md`](../README.md) for what Tawadu is,
[`CONTRIBUTING.md`](../CONTRIBUTING.md) for ground rules,
[`SECURITY.md`](../SECURITY.md) for reporting, then
[`development.md`](development.md) if you are about to change code.

## Canonical — describes and governs the shipped app

| File | What it is |
|---|---|
| [`development.md`](development.md) | Development guide: repo map, the gate command, workflow, hard rules, troubleshooting. |
| [`architecture.md`](architecture.md) | The one architecture reference: core concepts, module map, calculation backend, correctness rules, Slint notes, debug knobs. |
| [`ROADMAP.md`](ROADMAP.md) | Plan of record: current state (§1), principles, delivered phases, pitfalls, open decisions, and **the only** next-steps list (§7). |
| [`voice-pack-format.md`](voice-pack-format.md) | The voice-pack manifest contract (`tawadu-pack/1`). |
| [`attribution.md`](attribution.md) | Licence ledger: what is bundled, under which licence, with evidence. |
| [`phase5-city-sources.md`](phase5-city-sources.md) | Licence ledger for the GeoNames-derived city database (`assets/cities.db`). |
| [`audio-sources.md`](audio-sources.md) | Licence ledger for adhan / athkar audio sources (bundled and rejected). |
| [`athkar-corpus.md`](athkar-corpus.md) | Provenance and pin for the bundled athkar corpus (text). |
| [`phase5-ui-strings.md`](phase5-ui-strings.md) | Bilingual string source of truth — city, mosques, high-latitude, calendar, settings; **generator input**. |
| [`audio-ui-strings.md`](audio-ui-strings.md) | Bilingual string source of truth — audio, Sound page, credits; **generator input**. |
| [`athkar-ui-strings.md`](athkar-ui-strings.md) | Bilingual string source of truth — athkar; **generator input**. |
| [`adr/0001-slint-ui.md`](adr/0001-slint-ui.md) | Decision record: Slint for the interface. |
| [`adr/0002-tray-close-to-tray.md`](adr/0002-tray-close-to-tray.md) | Decision record: close-to-tray via Slint's close hook + KeepAlive. |

The three `*-ui-strings.md` files are the **only** place user-facing copy is
written; `scripts/gen_locales.py` turns them into `locales/{en,ar}/*.ftl` and
[`locales/manifest.json`](../locales/manifest.json). Never edit the `.ftl`
files by hand.

## Reference — records, measurements, accepted risk

| File | What it is |
|---|---|
| [`phase6-performance-budgets.md`](phase6-performance-budgets.md) | Measured performance budgets (idle CPU, memory, cold start, athan latency, city search, mosque writes) and how they were measured. |
| [`adr/`](adr/) | Architecture decision records. |

## Archive — history, not plans

[`archive/`](archive/) holds superseded proposals, audits, gate records and
plans that have landed. Each carries a banner naming what superseded it. They
are kept for decision history only — **do not build from them**; the shipped
behaviour is described in the canonical docs above.

| File | What it is |
|---|---|
| [`archive/phase6-5-clarity-plan.md`](archive/phase6-5-clarity-plan.md) | Phase 6.5 plan (complete — released as v0.2.0); §5.8–§5.11 record what landed and every deviation. |
| [`archive/phase6-fluent-plan.md`](archive/phase6-fluent-plan.md) | Fluent catalog migration plan (Phase 6) — the contract `scripts/gen_locales.py` is cited against. |
| [`archive/phase6-rtl-gate.md`](archive/phase6-rtl-gate.md) | Phase 6 RTL / i18n visual gate record, incl. accepted residual risk. |
| [`archive/phase6-native-review.md`](archive/phase6-native-review.md) | Arabic copy native-review record. |
| [`archive/phase5-ui-proposal.md`](archive/phase5-ui-proposal.md) | Phase 5 UI proposal (design contract, pre-implementation). |
| [`archive/audio-ui-proposal.md`](archive/audio-ui-proposal.md) | Phase 3 audio settings UI proposal. |
| [`archive/phase5-city-audit.md`](archive/phase5-city-audit.md) | Licence audit of the city-source ledger. |
| [`archive/phase6-packaging-sources.md`](archive/phase6-packaging-sources.md) | Installer / signing research for Phase 6. |
| [`archive/phase6-prep-audit.md`](archive/phase6-prep-audit.md) | Audit of the (removed) Phase 6 prep pack. |

## Outside `docs/`

| Path | What it is |
|---|---|
| [`../README.md`](../README.md) | Front door: what Tawadu is, download, screenshots, status, build. |
| [`../CHANGELOG.md`](../CHANGELOG.md) | Release history from 0.1.0 to today, plus `[Unreleased]`. |
| [`../CONTRIBUTING.md`](../CONTRIBUTING.md) | Ground rules, setup, pull-request expectations. |
| [`../SECURITY.md`](../SECURITY.md) | How to report a vulnerability, scope, posture. |
| [`../CODE_OF_CONDUCT.md`](../CODE_OF_CONDUCT.md) | Community expectations. |
| [`../design/`](../design/) | Brand tokens (`brand.md`), style guide, README hero (`readme-hero.svg`/`.png`), sketches — the look and feel. |
| [`../screenshots/v0.2.0/`](../screenshots/v0.2.0/) | Current README captures. Older gate captures live in [`archive/screenshots/`](archive/screenshots/). |
| [`../assets/`](../assets/) | Bundled fonts, athkar corpus, city database, starter voice packs, licences. |

## Conventions

- **The code wins.** When a document and the code disagree, fix the document in
  the same change.
- **One home per fact.** The module map lives in `architecture.md`; next steps
  live in `ROADMAP.md` §7; string copy lives in the `*-ui-strings.md` tables;
  licence facts live in the ledgers above.
- **Archived documents are frozen.** Add new history to `CHANGELOG.md`; do not
  revive an archived plan.
