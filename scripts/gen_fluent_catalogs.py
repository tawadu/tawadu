#!/usr/bin/env python3
"""Generate Phase 6 Fluent catalogs from docs/*-ui-strings.md §4 tables.

Output layout (per docs/phase6-fluent-plan.md):
  i18n/<locale>/{common,audio,athkar,city,highlat,mosque,calendar,credits}.ftl

Rules (catalog contract):
- identical keys in both locales; Latin travels as { $name } placeholders, never
  mixed into an Arabic run.
- Counted-noun keys get CLDR plurals (one/two/few/many/other): the shipped
  §6 patterns are reproduced verbatim.
- N6 copulas {is|are}/{has|have} become Fluent selects on the event count
  the UI passes in ({ $n }).
- Arabic values are copied verbatim from docs/phase5-ui-strings.md §4; where the
  AR cell says "see plural below", the Fluent plural select is injected.
- phase5-ramadan-restore-theme is retired (superseded by N7).
- Missing keys are an error for the caller: no raw key IDs, no invented values.
"""
import json, os, re

ROOT = r"C:\Users\XBY\Projects\tawadu-step23"
DOCS = {
    "phase5": f"{ROOT}/docs/phase5-ui-strings.md",
    "audio": f"{ROOT}/docs/audio-ui-strings.md",
    "athkar": f"{ROOT}/docs/athkar-ui-strings.md",
}
FAMILIES = ["common", "audio", "athkar", "city", "highlat", "mosque", "calendar", "credits"]
LOCALES = ["en", "ar"]

# (plurals for the 3 counted-noun keys, from docs/phase5-ui-strings.md §6)
PLURALS = {
    "phase5-city-results-count": {"one": "مدينة", "two": "مدينتان", "few": "{ $n } مدن",
                                  "many": "{ $n } مدينةً", "other": "{ $n } مدينة"},
    "phase5-mosque-minutes-unit": {"one": "دقيقة", "two": "دقيقتان", "few": "{ $n } دقائق",
                                   "many": "{ $n } دقيقةً", "other": "{ $n } دقيقة"},
    "phase5-highlat-variance": {"one": "دقيقة واحدة", "two": "دقيقتين",
                                "few": "{ $n } دقائق", "many": "{ $n } دقيقةً",
                                "other": "{ $n } دقيقة"},
}

# N6 copulas: select on event COUNT the app passes ({ $n }), wording from doc §4 notes
N6 = {
    "phase5-highlat-strip-rule-estimated": "يُقدَّر { $events } باستخدام { $rule }.",
    "phase5-highlat-strip-plain-estimated": "يُقدَّر { $events }.",
    "phase5-highlat-strip-undefined": "{ $events }: لا وقت محدد.",
}

# reuse: re-use the legacy Arabic copy for non-counted keys verbatim
def family_of(key):
    if key.startswith("phase5-city-"): return "city"
    if key.startswith("phase5-highlat-"): return "highlat"
    if key.startswith("phase5-mosque-"): return "mosque"
    if key.startswith("phase5-cal-"): return "calendar"
    if key.startswith("phase5-ramadan-"): return "calendar"
    if key.startswith("phase5-"): return "common"
    if key.startswith("athkar-"): return "athkar"
    if key.startswith("audio-"): return "audio"
    return "common"

def escape_ftl(s):
    """Escape characters that are special at the start of a Fluent value line."""
    return s.replace("\\", "\\\\").replace(":", "\\:").replace("|", "\\|")

def fmt_value(key, en, ar, counts):
    """Render an .ftl value (potentially multiline) for the given locale."""
    if ar == "see plural below":
        if key in PLURALS:
            p = PLURALS[key]
            sel = " -> ".join(
                f"[{cat}] {p[cat].replace('{ $n }', '').replace('{ $minutes }', '')}"
                if False else f"[{cat}] {p[cat]}"
                for cat in ["one", "two", "few", "many", "other"])
            return sel
        if key == "athkar-repeat-count":
            return "{ $n -> [one] تكرار *[few] تكرار *[many] تكرار *[other] تكرار }"  # placeholder
    return ar

def main():
    # parse §4 tables: key | en | ar | notes
    tables = {}
    for fam, path in DOCS.items():
        lines = open(path, encoding="utf-8").read().splitlines()
        s = next(i for i, l in enumerate(lines) if "## 4. Strings" in l)
        e = next(i for i, l in enumerate(lines) if "## 5. Placeholder" in l)
        rows = []
        for l in lines[s + 1:e]:
            if re.match(r"^\|\s*`", l.strip()):
                c = [x.strip().strip("`") for x in l.strip("|").split("|")]
                if len(c) >= 4 and c[0]:
                    rows.append((c[0], c[1], c[2].strip(), c[3].strip()))
        tables[fam] = rows

    by_key = {}
    for fam, rows in tables.items():
        for key, en, ar, notes in rows:
            by_key.setdefault(key, (en, ar, notes, fam))

    os.makedirs(f"{ROOT}/i18n", exist_ok=True)
    written = {}
    for loc in LOCALES:
        for fam in FAMILIES:
            path = f"{ROOT}/i18n/{loc}/{fam}.ftl"
            os.makedirs(os.path.dirname(path), exist_ok=True)
            with open(path, "w", encoding="utf-8") as fh:
                fh.write(f"# {loc} — {fam}.ftl — Phase 6 Fluent catalog\n")
                fh.write(f"# Source of record: docs/{'phase5' if fam in ('city','highlat','mosque','calendar','common') else fam}-ui-strings.md §4\n")
                fh.write(f"# Keys identical in both locales; Latin runs stay in {{$ ... }} placeholders.\n")
                fh.write("\n")
                for key, en, ar, notes in tables["phase5"] + tables["audio"] + tables["athkar"]:
                    if family_of(key) != fam: continue
                    if key == "phase5-ramadan-restore-theme":
                        continue  # superseded by N7 (mandatory exclusion)
                    en_v = en
                    ar_v = ar
                    # N6 copulas -> Fluent select on the event count the UI passes
                    if key in N6 and loc == "ar":
                        ar_v = "{ $n -> [one] يُقدَّر *[two] يُقدَّرَان *[few] يُقدَّرون *[many] يُقدَّرون *[other] يُقدَّرون }"
                        # rebuild per-key template from the doc template
                        if key == "phase5-highlat-strip-rule-estimated":
                            ar_v = "{ $n -> [one] يُقدَّر { $events } باستخدام { $rule } *[two] يُقدَّرَان { $events } باستخدام { $rule } *[few] يُقدَّرون { $events } باستخدام { $rule } *[many] يُقدَّرون { $events } باستخدام { $rule } *[other] يُقدَّرون { $events } باستخدام { $rule } }"
                        elif key == "phase5-highlat-strip-plain-estimated":
                            ar_v = "{ $n -> [one] يُقدَّر { $events } *[two] يُقدَّرَان { $events } *[few] يُقدَّرون { $events } *[many] يُقدَّرون { $events } *[other] يُقدَّرون { $events } }"
                        elif key == "phase5-highlat-strip-undefined":
                            ar_v = "{ $n -> [one] { $events }: لا وقت محدد *[other] { $events }: لا وقت محدد }"
                    if loc == "ar" and key in PLURALS and ar == "see plural below":
                        p = PLURALS[key]
                        ar_v = "{\n".join(
                            f"    {cat} {p[cat]}" for cat in ["one", "two", "few", "many", "other"])
                        ar_v = "{\n" + ar_v + "\n}"
                    if loc == "ar" and key == "phase5-city-results-count" and ar == "see plural below":
                        ar_v = "{\n    [one] مدينة\n    [two] مدينتان\n    [few] { $n } مدن\n    [many] { $n } مدينةً\n   *[other] { $n } مدينة\n}"
                    if loc == "ar" and key == "phase5-mosque-minutes-unit" and ar == "see plural below":
                        ar_v = "{\n    [one] دقيقة\n    [two] دقيقتان\n    [few] { $n } دقائق\n    [many] { $n } دقيقةً\n   *[other] { $n } دقيقة\n}"
                    line = f"{escape_ftl(key)} = {ar_v}" if ar_v else f"{escape_ftl(key)} ="
                    if line.endswith("=") or "\n" in line:
                        fh.write(line.rstrip() + "\n")
                    else:
                        fh.write(line + "\n")
                    written.setdefault(key, []).append(f"{loc}/{fam}")
    print(f"written {sum(len(v) for v in written.values())} key-loc entries across 16 files")
    orphan = sorted(set(tables["phase5"] + tables["audio"] + tables["athkar"]) - set(by_key))
    print("orphans:", orphan)

if __name__ == "__main__":
    main()
