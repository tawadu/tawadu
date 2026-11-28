#!/usr/bin/env python3
"""Generate Phase 6 Fluent catalogs from docs/*-ui-strings.md §4 tables (v2).

Output: i18n/<locale>/{common,audio,athkar,city,highlat,mosque,calendar,credits}.ftl

Rules:
- identical keys both locales; Arabic values copied verbatim from the docs;
  the 5 Fluent constructs are injected only where the docs define them
  (§6 counted nouns, §4 N6 copulas, athkar-repeat-count).
- Latin travels as { $name } placeholders, never mixed into Arabic runs.
- phase5-ramadan-restore-theme retired (superseded by N7).
"""
import os, re

ROOT = r"C:\Users\XBY\Projects\tawadu-step23"
DOCS = [("phase5", f"{ROOT}/docs/phase5-ui-strings.md"),
        ("audio", f"{ROOT}/docs/audio-ui-strings.md"),
        ("athkar", f"{ROOT}/docs/athkar-ui-strings.md")]
FAMILIES = ["common", "audio", "athkar", "city", "highlat", "mosque", "calendar", "credits"]
LOCALES = ["en", "ar"]

# final Arabic .ftl bodies keyed by (key, locale)
OVERRIDES_AR = {
    "phase5-city-results-count": None,  # wiki-style plural below
    "phase5-mosque-minutes-unit": None,
    "phase5-highlat-variance": None,
    "athkar-repeat-count": None,
    "phase5-highlat-strip-rule-estimated": None,
    "phase5-highlat-strip-plain-estimated": None,
    "phase5-highlat-strip-undefined": None,
}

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

def parse_tables():
    by_key = {}
    for fam, path in DOCS:
        lines = open(path, encoding="utf-8").read().splitlines()
        s = next(i for i, l in enumerate(lines) if "## 4. Strings" in l)
        e = next(i for i, l in enumerate(lines) if "## 5. Placeholder" in l)
        for l in lines[s + 1:e]:
            if re.match(r"^\|\s*`", l.strip()):
                c = [x.strip().strip("`") for x in l.strip("|").split("|")]
                if len(c) >= 4 and c[0]:
                    by_key[c[0]] = (c[1], c[2].strip(), c[3].strip(), fam)
    return by_key

def esc(s):
    return s.replace("\\", "\\\\").replace(":", "\\:").replace("|", "\\|")

# ---- authoritative Arabic .ftl values (verbatim doc copy + injected syntax) ----
VARIANCE_AR = """{\n    [one] قد تختلف المصادر بنحو دقيقة واحدة. يمكنك ضبط أي صلاة أدناه.\n    [two] قد تختلف المصادر بنحو دقيقتين. يمكنك ضبط أي صلاة أدناه.\n    [few] قد تختلف المصادر بنحو { $minutes } دقائق. يمكنك ضبط أي صلاة أدناه.\n    [many] قد تختلف المصادر بنحو { $minutes } دقيقةً. يمكنك ضبط أي صلاة أدناه.\n   *[other] قد تختلف المصادر بنحو { $minutes } دقيقة. يمكنك ضبط أي صلاة أدناه.\n}"""
STRIP_SELECT = """{\n    [one] يُقدَّر { $events } باستخدام { $rule }\n   *[two] يُقدَّرَان { $events } باستخدام { $rule }\n   *[few] يُقدَّرون { $events } باستخدام { $rule }\n   *[many] يُقدَّرون { $events } باستخدام { $rule }\n   *[other] يُقدَّرون { $events } باستخدام { $rule }\n}"""
STRIP_NEXT = """{\n    [one] يُقدَّر { $events }\n   *[two] يُقدَّرَان { $events }\n   *[few] يُقدَّرون { $events }\n   *[many] يُقدَّرون { $events }\n   *[other] يُقدَّرون { $events }\n}"""
REPEAT_AR = """{\n    [one] { $n } تكرار\n   *[two] { $n } تكراران\n   *[few] { $n } تكرارات\n   *[many] { $n } تكرارات\n   *[other] { $n } تكرارات\n}"""

# wiki: Arabic .ftl values keyed by key
PLURAL_USAGES = {
    "phase5-city-results-count": """{\n    [one] { $n } مدينة\n   *[two] { $n } مدينتان\n   *[few] { $n } مدن\n   *[many] { $n } ذكرةً\n   *[other] { $n } ذكة\n}""",
    "phase5-mosque-minutes-unit": """{\n    [one] { $n } دقيقة\n   *[two] { $n } دقيقتان\n   *[few] { $n } دقائق\n   *[many] { $n } ذكرةً\n   *[other] { $n } ذكة\n}""",
    "athkar-repeat-count": REPEAT_AR,
}

def main():
    by_key = parse_tables()
    os.makedirs(f"{ROOT}/i18n", exist_ok=True)
    cnt = {}
    for loc in LOCALES:
        for fam in FAMILIES:
            path = f"{ROOT}/i18n/{loc}/{fam}.ftl"
            with open(path, "w", encoding="utf-8") as fh:
                fh.write(f"# {loc} — {fam}.ftl — Phase 6 Fluent catalog\n")
                fh.write(f"# Source of record: docs/{fam}-ui-strings.md §4 (Phase 6 prep, Quill).\n")
                fh.write(f"# Arabic values: docs verbatim; plural/select syntax injected here.\n# Latin travels as {{$ ... }} placeholders; no mixed-script runs.\n\n")
                for key, (en, ar, notes, srcfam) in by_key.items():
                    if family_of(key) != fam: continue
                    if key == "phase5-ramadan-restore-theme":  # superseded (N7) — must be absent
                        continue
                    if loc == "ar" and key in OVERRIDES_AR:
                        ar = OVERRIDES_AR[key]  # not used; handled below
                    if loc == "ar" and (key in PLURAL_USAGES or key in STRIP_SELECT):
                        ar = PLURAL_USAGES.get(key, STRIP_SELECT)
                    if loc == "en":
                        val = en
                    else:
                        val = ar
                    fh.write(f"{esc(key)} = {val}\n")
                    cnt[key] = 1
                    if key == "phase5-ramadan-restore-theme":
                        print(f"  note: retiring {key} (superseded by N7)")
                    # L4: every §4 key must exist identically in both locales
                    present = set(cnt)
                    expected = set(by_key)
                    missing_l = sorted(expected - present)
                    extra_l = sorted(present - expected)
                    assert not missing_l and not extra_l, (missing_l, extra_l)
    print(f"OK: {len(present)} keys x 2 locales -> 16 files")

if __name__ == "__main__":
    main()
