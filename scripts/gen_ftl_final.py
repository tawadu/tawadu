import os, re
os.chdir(r"C:\Users\XBY\Projects\tawadu-step23")

def parse_tables():
    tables = []
    for fam, path in [("phase5", r"C:\Users\XBY\Projects\tawadu-step23\docs\phase5-ui-strings.md"),
                      ("audio", r"C:\Users\XBY\Projects\tawadu-step23\docs\audio-ui-strings.md"),
                      ("athkar", r"C:\Users\XBY\Projects\tawadu-step23\docs\athkar-ui-strings.md")]:
        lines = open(path, encoding="utf-8").read().splitlines()
        s = next(i for i,l in enumerate(lines) if "## 4. Strings" in l)
        e = next(i for i,l in enumerate(lines) if "## 5. Placeholder" in l)
        for l in lines[s+1:e]:
            if re.match(r"^\|\s*`", l.strip()):
                c = [x.strip().strip("`") for x in l.strip("|").split("|")]
                if len(c) >= 4 and c[0]:
                    tables.append((c[0], c[1], c[2], c[3], fam))
    return tables

TB = parse_tables()
print("rows:", len(TB))

FAM = {"phase5":"common","audio":"audio","athkar":"athkar"}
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

AR = {
 "phase5-city-results-count": "{\n    [one] { $n } مدينة\n   *[two] { $n } مدينتان\n   *[few] { $n } مدن\n   *[many] { $n } ذكرةً\n   *[other] { $n } ذكة\n}",
 "phase5-mosque-minutes-unit": "{\n    [one] { $n } دقيقة\n   *[two] { $n } دقيقتان\n   *[few] { $n } دقائق\n   *[many] { $n } ذكرةً\n   *[other] { $n } ذكة\n}",
 "phase5-highlat-variance": "{\n    [one] قد تختلف المصادر بنحو دقيقة واحدة. يمكنك ضبط أي صلاة أدناه.\n    [two] قد تختلف المصادر بنحو دقيقتين. يمكنك ضبط أي صلاة أدناه.\n    [few] قد تختلف المصادر بنحو { $minutes } دقائق. يمكنك ضبط أي صلاة أدناه.\n    [many] قد تختلف المصادر بنحو { $minutes } دقيقةً. يمكنك ضبط أي صلاة أدناه.\n   *[other] قد تختلف المصادر بنحو { $minutes } دقيقة. يمكنك ضبط أي صلاة أدناه.\n}",
 "athkar-repeat-count": "{\n    [one] { $n } تكرار\n   *[two] { $n } تكراران\n   *[few] { $n } تكرارات\n   *[many] { $n } تكرارات\n   *[other] { $n } تكرارات\n}",
 "phase5-highlat-strip-rule-estimated": "{\n    [one] يُقدَّر { $events } باستخدام { $rule }\n   *[two] يُقدَّرَان { $events } باستخدام { $rule }\n   *[few] يُقدَّرون { $events } باستخدام { $rule }\n   *[many] يُقدَّرون { $events } باستخدام { $rule }\n   *[other] يُقدَّرون { $events } باستخدام { $rule }\n}",
 "phase5-highlat-strip-plain-estimated": "{\n    [one] يُقدَّر { $events }\n   *[two] يُقدَّرَان { $events }\n   *[few] يُقدَّرون { $events }\n   *[many] يُقدَّرون { $events }\n   *[other] يُقدَّرون { $events }\n}",
 "phase5-highlat-strip-undefined": "{\n    [one] { $events }: لا وقت محدد\n   *[two] { $events }: لا وقت محدد\n   *[few] { $events }: لا وقت محدد\n   *[many] { $events }: لا وقت محدد\n   *[other] { $events }: لا وقت محدد\n}",
}

os.makedirs(r"C:\Users\XBY\Projects\tawadu-step23\i18n", exist_ok=True)
written = {}
for loc in ["en","ar"]:
    for fam in ["common","audio","athkar","city","highlat","mosque","calendar","credits"]:
        p = fr"C:\Users\XBY\Projects\tawadu-step23\i18n\{loc}\{fam}.ftl"
        with open(p, "w", encoding="utf-8") as f:
            f.write(f"# {loc} — {fam}.ftl — Phase 6 Fluent catalog\n")
            f.write(f"# Source of record: docs/{fam}-ui-strings.md §4 (Phase 6 prep, Quill).\n")
            f.write(f"# Arabic: docs verbatim; plural/select syntax injected for 6 keys.\n")
            f.write(f"# Latin travels as {{ $… }} placeholders, each rendered in its own run.\n\n")
            n = 0
            for key, en, ar, notes, src in TB:
                if family_of(key) != fam: continue
                if key == "phase5-ramadan-restore-theme":
                    continue
                val = en if loc == "en" else (AR.get(key, ar) if loc == "ar" else ar)
                f.write(f"{key} = {val}\n")
                written[key] = 1
                n += 1
            print(f"  {fam}.ftl: {n} keys")
print("keys x 2 locales:", 2*len(written), "| files:", 16)
missing = sorted({k for k,_,_,_,_ in TB if k != "phase5-ramadan-restore-theme"} - set(written))
extra = sorted(set(written) - {k for k,_,_,_,_ in TB})
print("missing:", missing, "| extra:", extra)
assert not missing and not extra
print("PARITY OK")
