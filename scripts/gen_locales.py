#!/usr/bin/env python3
"""Generate the Tawadu Fluent catalogs from the shipped bilingual string docs.

Binding contract: docs/phase6-fluent-plan.md (Phase 6 slice 1).

Sources (the only source of truth for copy):
  docs/audio-ui-strings.md   (§4 tables + §4.4 plural fence)
  docs/athkar-ui-strings.md  (§4 tables + §4.5 plural fence)
  docs/phase5-ui-strings.md  (§4 tables + §6 plural fences)

Output:
  locales/{en,ar}/{common,audio,athkar,city,highlat,mosque,calendar,credits,home}.ftl
  locales/manifest.json  (key inventory for the Rust parity tests)

Rules enforced here:
  * key names verbatim from the docs (no renames on migration);
  * the 5 counted-noun keys use the docs' own ```ftl blocks verbatim;
  * the 3 N6 copula keys ({is|are}/{has|have}) become select expressions on
    a $count variable (plan §3.3) in EN; AR keeps the doc's single string;
  * `phase5-ramadan-restore-theme` is RETIRED (superseded by the N7 confirm
    card) and is never migrated;
  * `{ $x }` is normalized to `{$x}`;
  * one script per locale: no Latin letters in AR values, no Arabic letters
    in EN values (placeholders excepted).

Regenerate after any doc change:  python3 scripts/gen_locales.py
"""

from __future__ import annotations

import json
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
DOCS = ROOT / "docs"
OUT = ROOT / "locales"

SOURCE_DOCS = {
    "audio-ui-strings.md": "audio",
    "athkar-ui-strings.md": "athkar",
    "phase5-ui-strings.md": "phase5",
}

MODULES = ["common", "audio", "athkar", "city", "highlat", "mosque", "calendar", "credits", "home"]

RETIRIED_KEYS = {
    "phase5-ramadan-restore-theme": "superseded by phase5-ramadan-confirm-off-body (N7)"
}

# The five counted-noun keys: values come from the docs' own ```ftl fences.
PLURAL_KEYS = {
    "audio-trim-seconds",
    "athkar-repeat-count",
    "phase5-city-results-count",
    "phase5-mosque-minutes-unit",
    "phase5-highlat-variance",
}

# N6 copula keys: the source tables carry `{is\|are}` / `{has\|have}` as
# Rust-composed choices. Per plan §3.3 they become select expressions on a
# $count-derived variable (EN); AR has no copula inflection and keeps the
# doc's single string.
SELECT_KEYS = {
    "phase5-highlat-strip-rule-estimated": {
        "en": [
            "{ $count ->",
            "        [one] { $events } is estimated using { $rule }.",
            "       *[other] { $events } are estimated using { $rule }.",
            "}",
        ],
        "ar": "يُقدَّر {$events} باستخدام {$rule}.",
    },
    "phase5-highlat-strip-plain-estimated": {
        "en": [
            "{ $count ->",
            "        [one] { $events } is estimated.",
            "       *[other] { $events } are estimated.",
            "}",
        ],
        "ar": "يُقدَّر {$events}.",
    },
    "phase5-highlat-strip-undefined": {
        "en": [
            "{ $count ->",
            "        [one] { $events } has no defined time.",
            "       *[other] { $events } have no defined time.",
            "}",
        ],
        "ar": "{$events}: لا وقت محدد.",
    },
}

PLACEHOLDER_RE = re.compile(r"\{ \$([A-Za-z0-9_-]+) \}")
PLACEHOLDER_TIGHT_RE = re.compile(r"\{\$([A-Za-z0-9_-]+)\}")


def module_for(key: str) -> str:
    """Plan §2: group by family; do not rename on migration."""
    if key.startswith("credits-"):
        return "credits"
    if key.startswith("audio-") or key.startswith("sound-"):
        return "audio"
    if key.startswith("athkar-"):
        return "athkar"
    if key.startswith("phase5-city-"):
        return "city"
    if key.startswith("phase5-highlat-"):
        return "highlat"
    if key.startswith("phase5-mosque-"):
        return "mosque"
    if key.startswith("phase5-home-"):
        return "home"
    if key.startswith("phase5-time-"):
        return "common"
    if key.startswith("phase5-settings-") or key.startswith("phase5-reminder-"):
            return "common"
    if key.startswith(("phase5-cal-", "phase5-ramadan-", "phase5-notify-")):
        return "calendar"
    if key == "phase5-cancel" or key.startswith("phase5-error-"):
        return "common"
    raise ValueError(f"no module mapping for key {key!r}")


def split_row(line: str) -> list[str]:
    """Split a markdown table row on unescaped pipes."""
    inner = line.strip()[1:-1].replace(r"\|", "\x01")
    parts = [p.strip().replace("\x01", "|") for p in inner.split("|")]
    return parts


def parse_section4_rows(lines: list[str]) -> list[tuple[str, str, str]]:
    """Table rows inside `## 4. Strings` … `## 5.` → (key, en, ar)."""
    try:
        start = next(i for i, l in enumerate(lines) if re.match(r"^## 4\. Strings", l))
        end = next(
            i for i in range(start + 1, len(lines)) if re.match(r"^## 5\.", lines[i])
        )
    except StopIteration:
        raise ValueError("could not locate §4/§5 boundaries")
    rows: list[tuple[str, str, str]] = []
    for line in lines[start:end]:
        if not re.match(r"^\|\s*`[a-z][a-z0-9._-]*`\s*\|", line):
            continue
        cells = split_row(line)
        if len(cells) < 3:
            raise ValueError(f"malformed row: {line!r}")
        key = cells[0].strip("`")
        rows.append((key, cells[1], cells[2]))
    return rows


def parse_ftl_fences(text: str) -> dict[tuple[str, str], list[str]]:
    """All ```ftl blocks → {(locale, key): [value lines]}.

    Locale is tracked via the `# English — …` / `# Arabic — …` comment lines
    the docs use; a non-indented `key =` starts a new entry.
    """
    blocks: dict[tuple[str, str], list[str]] = {}
    for fence in re.findall(r"```ftl\n(.*?)```", text, re.S):
        locale: str | None = None
        cur: tuple[str, str] | None = None
        for line in fence.splitlines():
            stripped = line.rstrip()
            if not stripped.strip():
                continue
            if stripped.lstrip().startswith("#"):
                if stripped.lstrip().startswith("# English"):
                    locale = "en"
                elif stripped.lstrip().startswith("# Arabic"):
                    locale = "ar"
                else:
                    raise ValueError(f"unrecognized fence comment: {stripped!r}")
                continue
            if locale is None:
                raise ValueError(f"fence content before a locale comment: {stripped!r}")
            if not stripped[0].isspace():
                m = re.match(r"^([A-Za-z][A-Za-z0-9-]*)\s*=\s*(.*)$", stripped)
                if not m:
                    raise ValueError(f"unparsed fence line: {stripped!r}")
                cur = (locale, m.group(1))
                blocks[cur] = [m.group(2)] if m.group(2) else []
            elif cur is not None:
                blocks[cur].append(stripped)
    return blocks


def normalize(value: str) -> str:
    """`{ $x }` → `{$x}` (plan §3.1)."""
    return PLACEHOLDER_RE.sub(r"{$\1}", value)


def has_latin(s: str) -> bool:
    return bool(re.search(r"[A-Za-z]", s))


def has_arabic(s: str) -> bool:
    return bool(re.search(r"[\u0600-\u06FF]", s))


def strip_placeholders(s: str) -> str:
    s = PLACEHOLDER_RE.sub("", s)
    return PLACEHOLDER_TIGHT_RE.sub("", s)


def fluent_text_lines(value_lines: list[str]) -> list[str]:
    """Rendered text of each variant/line, Fluent syntax markers stripped.

    Structural lines (`{ $x ->`, closing `}`) are skipped; `[cat] text` and
    `*[cat] text` lines contribute `text`; anything else is a plain value.
    """
    texts: list[str] = []
    for line in value_lines:
        s = line.strip()
        if not s or s == "}" or s.endswith("->"):
            continue
        m = re.match(r"^(?:\*\s*)?\[[a-z]+\]\s+(.*)$", s)
        texts.append(m.group(1) if m else s)
    return texts


def check_one_script(key: str, en_lines: list[str], ar_lines: list[str]) -> None:
    for text in fluent_text_lines(ar_lines):
        if has_latin(strip_placeholders(text)):
            raise ValueError(f"{key}: AR value contains Latin letters: {text!r}")
    for text in fluent_text_lines(en_lines):
        if has_arabic(strip_placeholders(text)):
            raise ValueError(f"{key}: EN value contains Arabic letters: {text!r}")


def render_entry(locale: str, key: str, value_lines: list[str]) -> str:
    lines = [l for l in value_lines if l.strip()]
    if len(lines) == 1:
        return f"{key} = {lines[0].strip()}\n"
    body = [f"{key} ="]
    for line in lines:
        body.append(line if line[0].isspace() else f"    {line}")
    return "".join(b + "\n" for b in body)


def main() -> int:
    all_rows: list[tuple[str, str, str, str]] = []  # (key, en, ar, source_doc)
    fences: dict[tuple[str, str], list[str]] = {}
    for fname, family in SOURCE_DOCS.items():
        text = (DOCS / fname).read_text(encoding="utf-8")
        lines = text.splitlines()
        for key, en, ar in parse_section4_rows(lines):
            all_rows.append((key, en, ar, family))
        fences.update(parse_ftl_fences(text))

    # ---- validate the inventory -------------------------------------------
    keys = [k for k, _, _, _ in all_rows]
    dupes = {k for k in keys if keys.count(k) > 1}
    if dupes:
        raise ValueError(f"duplicate keys in source docs: {sorted(dupes)}")

    missing_plural = PLURAL_KEYS - set(keys)
    if missing_plural:
        raise ValueError(f"plural keys missing from doc tables: {sorted(missing_plural)}")

    for key in PLURAL_KEYS:
        for loc in ("en", "ar"):
            if (loc, key) not in fences:
                raise ValueError(f"no ```ftl fence for {loc}/{key}")

    retired_present = set(RETIRIED_KEYS) & set(keys)
    if not retired_present:
        raise ValueError("retired key expected in doc tables (it must be skipped, not absent)")

    # ---- build (locale, module) → entries ---------------------------------
    out: dict[tuple[str, str], list[str]] = {
        (loc, mod): [] for loc in ("en", "ar") for mod in MODULES
    }
    for key, en, ar, _src in all_rows:
        if key in RETIRIED_KEYS:
            continue
        mod = module_for(key)
        if key in PLURAL_KEYS:
            en_val = [normalize(l) for l in fences[("en", key)]]
            ar_val = [normalize(l) for l in fences[("ar", key)]]
            check_one_script(key, en_val, ar_val)
        elif key in SELECT_KEYS:
            en_val = [normalize(l) for l in SELECT_KEYS[key]["en"]]
            ar_val = [normalize(SELECT_KEYS[key]["ar"])]
            check_one_script(key, en_val, ar_val)
        else:
            en_val = [normalize(en)]
            ar_val = [normalize(ar)]
            check_one_script(key, en_val, ar_val)
        out[("en", mod)].append(render_entry("en", key, en_val))
        out[("ar", mod)].append(render_entry("ar", key, ar_val))

    # ---- write the 16 files + manifest ------------------------------------
    OUT.mkdir(exist_ok=True)
    for loc in ("en", "ar"):
        (OUT / loc).mkdir(exist_ok=True)
    counts: dict[str, dict[str, int]] = {"en": {}, "ar": {}}
    total = 0
    for loc in ("en", "ar"):
        for mod in MODULES:
            entries = out[(loc, mod)]
            header = (
                f"# Tawadu — {loc} — {mod}\n"
                f"# Generated by scripts/gen_locales.py from the Phase 5/6 string docs.\n"
                f"# Do not edit by hand: fix the doc, then re-run the generator.\n"
            )
            (OUT / loc / f"{mod}.ftl").write_text(header + "".join(entries), encoding="utf-8")
            counts[loc][mod] = len(entries)
            total += len(entries)

    manifest = {
        "generated_by": "scripts/gen_locales.py",
        "sources": sorted(SOURCE_DOCS),
        "retired_keys": dict(RETIRIED_KEYS),
        "counts": {
            "total": total,
            "en": counts["en"],
            "ar": counts["ar"],
        },
        "keys": sorted(set(keys) - set(RETIRIED_KEYS)),
    }
    (OUT / "manifest.json").write_text(
        json.dumps(manifest, indent=2, ensure_ascii=False) + "\n", encoding="utf-8"
    )

    # ---- summary ------------------------------------------------------------
    print(f"total active keys : {total}")
    for loc in ("en", "ar"):
        print(f"  {loc}: " + "  ".join(f"{m}={counts[loc][m]}" for m in MODULES))
    print(f"retired (skipped) : {', '.join(sorted(RETIRIED_KEYS))}")
    print(f"plural keys       : {', '.join(sorted(PLURAL_KEYS))}")
    print(f"select keys       : {', '.join(sorted(SELECT_KEYS))}")
    if total % 2:
        raise ValueError("en/ar totals must match")
    return 0


if __name__ == "__main__":
    sys.exit(main())
