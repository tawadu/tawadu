# Phase 6B: bind i18n + RTL into ui/main.slint.
# String-replacement surgery: every `old` must occur exactly `n` times (default 1).
# Run: python scratch/transform_main_slint.py  (from repo root)
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
SLINT = ROOT / "ui" / "main.slint"
text = SLINT.read_text(encoding="utf-8")

edits = []  # (old, new, count)

def add(old, new, n=1):
    edits.append((old, new, n))


def anchor_block(fragment, n_lines, back=0):
    """Exact file text: n_lines starting `back` lines above the line containing fragment.
    Keeps old-strings byte-identical to the file (incl. Arabic)."""
    idx = text.find(fragment)
    assert idx >= 0, f"anchor not found: {fragment!r}"
    lines = text.splitlines()
    li = text.count("\n", 0, idx)
    start = li - back
    assert start >= 0, f"back too large for {fragment!r}"
    return "\n".join(lines[start:start + n_lines]) + "\n"

# ---------------------------------------------------------------------------
# AppI18n global: static keys -> EN defaults (honest fallback; Rust overrides
# at startup and on language change). Defaults come straight from locales/en.
# ---------------------------------------------------------------------------
STATIC_KEYS = {
    "common": ["phase5-cancel"],
    "audio": [
        "audio-events-heading", "audio-playback-heading", "audio-import-pack",
        "audio-pack-duration", "audio-value-unavailable", "audio-voice-default",
        "audio-event-athan", "audio-event-iqamah", "audio-event-athkar",
        "audio-event-chime", "audio-voice-empty-title", "audio-voice-empty-body",
        "audio-volume", "audio-trim", "audio-trim-none", "audio-preview",
        "audio-stop", "audio-empty-title", "audio-empty-body", "audio-empty-action",
    ],
    "calendar": [
        "phase5-cal-title", "phase5-cal-today", "phase5-cal-primary-gregorian",
        "phase5-cal-primary-hijri", "phase5-ramadan-banner-title",
        "phase5-ramadan-mode", "phase5-ramadan-mode-desc",
        "phase5-ramadan-turn-on", "phase5-ramadan-turn-off",
        "phase5-ramadan-ended", "phase5-ramadan-confirm-on-title",
        "phase5-ramadan-confirm-off-title", "phase5-ramadan-confirm-off-body",
    ],
    "city": [
        "phase5-city-picker-title", "phase5-city-picker-back",
        "phase5-city-search-placeholder", "phase5-city-recent-heading",
        "phase5-city-use-location", "phase5-city-use-location-privacy",
        "phase5-city-use-location-unavailable",
        "phase5-city-use-location-confirm-title",
        "phase5-city-use-location-confirm-action", "phase5-city-manual-title",
        "phase5-city-manual-lat", "phase5-city-manual-lon",
        "phase5-city-manual-timezone", "phase5-city-manual-name",
        "phase5-city-manual-apply", "phase5-city-tz-search-placeholder",
    ],
    "credits": [
        "credits-title", "credits-intro", "credits-packs-heading",
        "credits-fonts-heading", "credits-libraries-heading",
        "credits-reciter-label", "credits-source-label",
        "credits-license-label", "credits-empty",
    ],
    "highlat": [
        "phase5-highlat-next-none", "phase5-highlat-estimated",
        "phase5-highlat-none-caption", "phase5-highlat-change-rule",
        "phase5-highlat-why-rules", "phase5-highlat-how-computed",
        "phase5-highlat-heading", "phase5-highlat-selector-caption",
        "phase5-highlat-finetune",
    ],
    "mosque": [
        "phase5-mosque-heading", "phase5-mosque-add", "phase5-mosque-name",
        "phase5-mosque-name-ar", "phase5-mosque-name-required",
        "phase5-mosque-offsets-heading", "phase5-mosque-offset-fajr",
        "phase5-mosque-offset-dhuhr", "phase5-mosque-offset-asr",
        "phase5-mosque-offset-maghrib", "phase5-mosque-offset-isha",
        "phase5-mosque-no-offsets", "phase5-mosque-active-badge",
        "phase5-mosque-empty-title", "phase5-mosque-empty-body",
        "phase5-mosque-remove", "phase5-mosque-remove-title",
        "phase5-mosque-remove-active-note", "phase5-mosque-done",
    ],
    "athkar": ["athkar-reset"],
}

def parse_en_ftl():
    vals = {}
    for ftl in sorted((ROOT / "locales" / "en").glob("*.ftl")):
        ls = ftl.read_text(encoding="utf-8").splitlines()
        i = 0
        while i < len(ls):
            m = re.match(r"^([a-z0-9-]+)\s*=\s*(.*)$", ls[i])
            if m:
                body = [m.group(2).strip()]
                i += 1
                while i < len(ls) and ls[i][:1] in (" ", "\t") and ls[i].strip():
                    body.append(ls[i].strip())
                    i += 1
                vals[m.group(1)] = " ".join(body)
            else:
                i += 1
    return vals

en = parse_en_ftl()
missing = [k for fam in STATIC_KEYS.values() for k in fam if k not in en]
if missing:
    sys.exit(f"keys missing from locales/en: {missing}")

lines = [
    "",
    "// Localized copy: Rust pushes every string through the Fluent bundle at",
    "// startup and on language change (apply_i18n). Defaults are the English",
    "// catalog values, so a missing key degrades to English — never to a raw",
    "// key id. `rtl` mirrors the layout: Arabic reads right-to-left.",
    "export global AppI18n {",
    "    in property <bool> rtl: false;",
]
for fam, keys in STATIC_KEYS.items():
    lines.append(f"    // {fam}")
    for k in keys:
        v = en[k].replace('"', '\\"')
        lines.append(f'    in property <string> {k}: "{v}";')
# Composed strings (Rust composes from keys + data; defaults are EN fallback).
lines.append("    // composed by Rust from keys + data")
lines.append('    in property <string> s-city-results-cap: "Showing the closest 50 matches";')
lines.append(f'    in property <string> s-city-results-cap: "{en["phase5-city-results-cap"].replace("{{$n}}", "50")}";')
lines.append(f'    in property <string> s-credits-code-sentence: "{en["credits-code-license"].replace("{{$license}}", "MIT")}";')
lines.append("}")
APP_I18N = "\n".join(lines)

anchor = ""
for k in ["phase5-cancel", "audio-events-heading", "credits-title", "athkar-reset"]:
    assert f'    in property <string> {k}:' in APP_I18N

# ---------------------------------------------------------------------------
# Insert AppI18n after the Palette global.
# ---------------------------------------------------------------------------
add(
    "    in property <length> radius-small: 10px;\n}\n",
    "    in property <length> radius-small: 10px;\n}\n" + APP_I18N + "\n",
)

# ---------------------------------------------------------------------------
# Section: drop title-ar (single locale-driven title from now on).
# ---------------------------------------------------------------------------
add(
    "component Section inherits VerticalLayout {\n"
    "    in property <string> title;\n"
    '    in property <string> title-ar: "";\n',
    "component Section inherits VerticalLayout {\n"
    "    in property <string> title;\n",
)
add(
    "    if (title-ar != \"\") : Text {\n"
    "        text: title-ar;\n"
    "        font-size: 11px;\n"
    "        color: Palette.ink-muted;\n"
    "        horizontal-alignment: right;\n"
    "    }\n"
    "}\n"
    "\n"
    "// A labelled row of mutually exclusive pills.",
    "}\n"
    "\n"
    "// A labelled row of mutually exclusive pills.",
)

# ---------------------------------------------------------------------------
# Segmented: label at the far edge (mirrors in RTL).
# ---------------------------------------------------------------------------
add(
    "    Text {\n"
    "        text: label;\n"
    "        font-size: 12px;\n"
    "        color: Palette.ink-muted;\n"
    "        width: 92px;\n"
    "        vertical-alignment: center;\n"
    "    }\n"
    "    for option in options : Rectangle {\n",
    "    if (!AppI18n.rtl) : Text {\n"
    "        text: label;\n"
    "        font-size: 12px;\n"
    "        color: Palette.ink-muted;\n"
    "        width: 92px;\n"
    "        vertical-alignment: center;\n"
    "    }\n"
    "    for option in options : Rectangle {\n",
)
add(
    "        TouchArea {\n"
    "            clicked => { picked(option.value); }\n"
    "        }\n"
    "    }\n"
    "}\n"
    "\n"
    "// A labelled on/off row.",
    "        TouchArea {\n"
    "            clicked => { picked(option.value); }\n"
    "        }\n"
    "    }\n"
    "    if (AppI18n.rtl) : Text {\n"
    "        text: label;\n"
    "        font-size: 12px;\n"
    "        color: Palette.ink-muted;\n"
    "        width: 92px;\n"
    "        vertical-alignment: center;\n"
    "    }\n"
    "}\n"
    "\n"
    "// A labelled on/off row.",
)

# ---------------------------------------------------------------------------
# Toggle: label mirrors; knob flips.
# ---------------------------------------------------------------------------
add(
    "        Text {\n"
    "            text: label;\n"
    "            font-size: 13px;\n"
    "            color: Palette.ink;\n"
    "            height: 20px;\n"
    "            vertical-alignment: center;\n"
    "        }\n"
    "        Rectangle { }\n",
    "        if (!AppI18n.rtl) : Text {\n"
    "            text: label;\n"
    "            font-size: 13px;\n"
    "            color: Palette.ink;\n"
    "            height: 20px;\n"
    "            vertical-alignment: center;\n"
    "        }\n"
    "        Rectangle { }\n",
)
add(
    "            Rectangle {\n"
    "                x: on ? 18px : 2px;\n"
    "                y: 2px;\n"
    "                width: 16px;\n"
    "                height: 16px;\n"
    "                background: Palette.accent-ink;\n"
    "                border-radius: 8px;\n"
    "            }\n"
    "        }\n"
    "    }\n"
    "    TouchArea {\n"
    "        clicked => { toggled(!on); }\n"
    "    }\n"
    "}",
    "            Rectangle {\n"
    "                x: on ? (AppI18n.rtl ? 2px : 18px) : (AppI18n.rtl ? 18px : 2px);\n"
    "                y: 2px;\n"
    "                width: 16px;\n"
    "                height: 16px;\n"
    "                background: Palette.accent-ink;\n"
    "                border-radius: 8px;\n"
    "            }\n"
    "        }\n"
    "        if (AppI18n.rtl) : Text {\n"
    "            text: label;\n"
    "            font-size: 13px;\n"
    "            color: Palette.ink;\n"
    "            height: 20px;\n"
    "            vertical-alignment: center;\n"
    "        }\n"
    "    }\n"
    "    TouchArea {\n"
    "        clicked => { toggled(!on); }\n"
    "    }\n"
    "}",
)

# ---------------------------------------------------------------------------
# Stepper: drop *-ar props; − / + swap in RTL; label at far edge.
# ---------------------------------------------------------------------------
add(
    "    in property <string> label;\n"
    '    in property <string> label-ar: "";\n'
    "    in property <int> value;\n",
    "    in property <string> label;\n"
    "    in property <int> value;\n",
)
add(
    '    in property <string> zero-label: "";\n'
    '    in property <string> zero-label-ar: "";\n',
    '    in property <string> zero-label: "";\n',
)

stepper_label = (
    "    if (!AppI18n.rtl) : Text {\n"
    "        text: label;\n"
    "        font-size: 13px;\n"
    "        color: Palette.ink;\n"
    "        width: 84px;\n"
    "        vertical-alignment: center;\n"
    "    }\n"
)
stepper_minus = (
    "    Rectangle {\n"
    "        width: 28px;\n"
    "        height: 28px;\n"
    "        background: Palette.surface;\n"
    "        border-color: Palette.border;\n"
    "        border-width: 1px;\n"
    "        border-radius: Palette.radius-small;\n"
    "        Text {\n"
    '            text: "\u2212";\n'
    "            font-size: 16px;\n"
    "            color: Palette.ink;\n"
    "            width: parent.width;\n"
    "            height: parent.height;\n"
    "            horizontal-alignment: center;\n"
    "            vertical-alignment: center;\n"
    "        }\n"
    "        TouchArea {\n"
    "            clicked => { changed(Math.max(min-value, value - step)); }\n"
    "        }\n"
    "    }\n"
)
stepper_zero = (
    "    if (value == 0 && zero-label != \"\") : Text {\n"
    "        text: zero-label;\n"
    "        font-size: 13px;\n"
    "        font-weight: 600;\n"
    "        color: Palette.ink;\n"
    "        width: 64px;\n"
    "        horizontal-alignment: center;\n"
    "        vertical-alignment: center;\n"
    "    }\n"
)
stepper_value = (
    "    if (!(value == 0 && zero-label != \"\")) : Text {\n"
    "        text: value;\n"
    "        font-size: 15px;\n"
    "        font-weight: 600;\n"
    "        color: Palette.ink;\n"
    "        width: 46px;\n"
    "        horizontal-alignment: center;\n"
    "        vertical-alignment: center;\n"
    "    }\n"
)
stepper_plus = (
    "    Rectangle {\n"
    "        width: 28px;\n"
    "        height: 28px;\n"
    "        background: Palette.surface;\n"
    "        border-color: Palette.border;\n"
    "        border-width: 1px;\n"
    "        border-radius: Palette.radius-small;\n"
    "        Text {\n"
    '            text: "+";\n'
    "            font-size: 16px;\n"
    "            color: Palette.ink;\n"
    "            width: parent.width;\n"
    "            height: parent.height;\n"
    "            horizontal-alignment: center;\n"
    "            vertical-alignment: center;\n"
    "        }\n"
    "        TouchArea {\n"
    "            clicked => { changed(Math.min(max-value, value + step)); }\n"
    "        }\n"
    "    }\n"
)
def wrap_if(cond, block):
    """Wrap a multi-line element block in `if (cond) :` keeping the element."""
    b = block.rstrip("\n")
    first, *rest = b.split("\n", 1)
    out = [f"    if ({cond}) : {first.strip()}"]
    if rest:
        out.append(rest[0])
    return "\n".join(out) + "\n"

stepper_label_ltr = (
    "    if (!AppI18n.rtl) : Text {\n"
    "        text: label;\n"
    "        font-size: 13px;\n"
    "        color: Palette.ink;\n"
    "        width: 84px;\n"
    "        vertical-alignment: center;\n"
    "    }\n"
)
stepper_label_rtl = stepper_label_ltr.replace("if (!AppI18n.rtl)", "if (AppI18n.rtl)")

stepper_old_body = (
    "    Text {\n"
    "        text: label;\n"
    "        font-size: 13px;\n"
    "        color: Palette.ink;\n"
    "        width: 84px;\n"
    "        vertical-alignment: center;\n"
    "    }\n"
    "    if (label-ar != \"\") : Text {\n"
    "        text: label-ar;\n"
    "        font-size: 13px;\n"
    "        color: Palette.ink-muted;\n"
    "        vertical-alignment: center;\n"
    "    }\n"
    + stepper_minus
    + stepper_zero
    + stepper_value
    + "    if (value == 0 && zero-label-ar != \"\") : Text {\n"
    "        text: zero-label-ar;\n"
    "        font-size: 13px;\n"
    "        color: Palette.ink-muted;\n"
    "        vertical-alignment: center;\n"
    "    }\n"
    + stepper_plus
)
# LTR physical: [label][minus][zero][value][plus]
# RTL physical: [plus][minus][zero][value][label]  (mirrored)
stepper_new_body = (
    stepper_label_ltr
    + wrap_if("AppI18n.rtl", stepper_plus)
    + wrap_if("!AppI18n.rtl", stepper_minus)
    + stepper_zero
    + stepper_value
    + wrap_if("!AppI18n.rtl", stepper_plus)
    + wrap_if("AppI18n.rtl", stepper_minus)
    + stepper_label_rtl
)
add(stepper_old_body, stepper_new_body)

# ---------------------------------------------------------------------------
# PackCard: single-script labels, catalogue values.
# ---------------------------------------------------------------------------
add(
    '            RowText { text: "Duration"; font-size: 11px; color: Palette.ink-muted; }\n'
    '            RowText { text: "\u0627\u0644\u0645\u062f\u0629"; font-size: 11px; color: Palette.ink-muted; }\n',
    '            RowText { text: AppI18n.audio_pack_duration; font-size: 11px; color: Palette.ink-muted; }\n',
)
add(
    anchor_block('text: "Not available"; font-size: 11px', 2),
    '            if (pack.duration == "") : RowText { text: AppI18n.audio_value_unavailable; font-size: 11px; color: Palette.ink-muted; }\n',
)

add(
    '                label: previewing ? "Stop" : "Preview";\n',
    '                label: previewing ? AppI18n.audio_stop : AppI18n.audio_preview;\n',
)
add(
    "                Action {\n"
    '                    label: "Cancel";\n'
    "                    primary: false;\n"
    "                    triggered => { confirming-remove = false; }\n"
    "                }\n",
    "                Action {\n"
    "                    label: AppI18n.phase5_cancel;\n"
    "                    primary: false;\n"
    "                    triggered => { confirming-remove = false; }\n"
    "                }\n",
)

# ---------------------------------------------------------------------------
# VoiceRow: empty state + default chip, single-script.
# ---------------------------------------------------------------------------
add(
    anchor_block('if (!event.has-voice) : VerticalLayout {', 7),
    "            if (!event.has-voice) : VerticalLayout {\n"
    "                spacing: 2px;\n"
    "                Text { text: AppI18n.audio_voice_empty_title; font-size: 12px; font-weight: 600; color: Palette.ink; }\n"
    "                Text { text: AppI18n.audio_voice_empty_body; font-size: 11px; color: Palette.ink-muted; }\n"
    "            }\n",
)

add(
    '                    RowText { text: "Default"; font-size: 11px; color: Palette.ink; }\n'
    '                    RowText { text: "\u0627\u0644\u0627\u0641\u062a\u0631\u0627\u0636\u064a"; font-size: 11px; color: Palette.ink-muted; }\n',
    '                    RowText { text: AppI18n.audio_voice_default; font-size: 11px; color: Palette.ink; }\n',
)

# ---------------------------------------------------------------------------
# RamadanConfirm: catalogue copy.
# ---------------------------------------------------------------------------
add(
    '            text: kind == 1 ? "Turn on Ramadan mode?" : "Turn off Ramadan mode?";\n',
    "            text: kind == 1 ? AppI18n.phase5_ramadan_confirm_on_title : AppI18n.phase5_ramadan_confirm_off_title;\n",
)
add(
    "        Text {\n"
    "            text: kind == 1\n"
    '                ? "Suggests the Ramadan theme, turns the Fajr pre-alert into a suhur reminder and the Maghrib pre-alert into an iftar reminder, and marks Ramadan days in the calendar. Nothing else changes."\n'
    '                : "Restore the previous theme? The suhur and iftar reminder names and the calendar marks stop.";',
    "        Text {\n"
    "            text: kind == 1\n"
    '                ? "Suggests the Ramadan theme, turns the Fajr pre-alert into a suhur reminder and the Maghrib pre-alert into an iftar reminder, and marks Ramadan days in the calendar. Nothing else changes."\n'
    "                : AppI18n.phase5_ramadan_confirm_off_body;",
)
add(
    '                label: kind == 1 ? "Turn on Ramadan mode" : "Turn off Ramadan mode";\n',
    "                label: kind == 1 ? AppI18n.phase5_ramadan_turn_on : AppI18n.phase5_ramadan_turn_off;\n",
)
add(
    '            Action { label: "Cancel"; primary: false; triggered => { cancel(); } }\n',
    "            Action { label: AppI18n.phase5_cancel; primary: false; triggered => { cancel(); } }\n",
)

# ============================================================================
# ---------------------------------------------------------------------------
# Page-level explicit edits (part 2).
# ---------------------------------------------------------------------------

# City picker: results-cap line (composed in Rust with {$count}).
add(
    '                    text: "Showing the first 50 — keep typing to narrow the search.";\n',
    "                    text: AppI18n.s_city_results_cap;\n",
)

# High-lat: fine-tune action label (chrome "Hide fine-tune" stays literal).
add(
    '                    label: fine_tune_open ? "Hide fine-tune" : (fine_tune_summary == "" ? "Fine-tune times" : "Fine-tune times · " + fine_tune_summary);\n',
    "                    label: fine_tune_open ? \"Hide fine-tune\" : (fine_tune_summary == \"\" ? AppI18n.phase5_highlat_finetune : AppI18n.phase5_highlat_finetune + \" · \" + fine_tune_summary);\n",
)

# City picker: attribution — label from the catalog, credit stays literal.
_old_attr = anchor_block('text: "City data: GeoNames', 5)
_attr_lines = _old_attr.rstrip("\n").split("\n")
assert 'City data: GeoNames' in _attr_lines[0], _attr_lines
_attr_lines[0] = '                    text: AppI18n.phase5_city_attribution_label + " GeoNames (CC BY 4.0) \u00b7 geonames.org";'
add(_old_attr, "\n".join(_attr_lines) + "\n")


# City picker: drop the always-visible AR title block (locale-driven title).
_old_city_title = anchor_block('text: "City picker";', 14, back=1)
_ct_lines = _old_city_title.rstrip("\n").split("\n")
assert len(_ct_lines) == 14, _ct_lines
add(_old_city_title, "\n".join(_ct_lines[:7]) + "\n")


# Credits: the EN sentence runs + AR sentence runs become one bound Text
# (Rust pushes tr("credits-code-license", {license}) for the active locale).
add(
    "                HorizontalLayout {\n"
    "                    spacing: 0px;\n"
    '                    Text { text: "Tawadu is released under the "; font-size: 12px; color: Palette.ink; }\n'
    "                    Text { text: code_license; font-size: 12px; font-weight: 600; color: Palette.ink; }\n"
    '                    Text { text: " licence."; font-size: 12px; color: Palette.ink; }\n'
    "                }\n"
    "                // RTL reading order via reversed runs (see audio strip).\n"
    "                HorizontalLayout {\n"
    "                    spacing: 0px;\n"
    '                    Text { text: "."; font-size: 12px; color: Palette.ink; }\n'
    "                    Text { text: code_license; font-size: 12px; font-weight: 600; color: Palette.ink; }\n"
    '                    Text { text: "يُصدر تطبيق تواضع وفق ترخيص "; font-size: 12px; color: Palette.ink; }\n'
    "                }\n",
    "                Text {\n"
    "                    text: AppI18n.s_credits_code_sentence;\n"
    "                    font-size: 12px;\n"
    "                    color: Palette.ink;\n"
    "                    wrap: word-wrap;\n"
    "                }\n",
)
# ============================================================================

# ---------------------------------------------------------------------------
# Apply.
# ---------------------------------------------------------------------------
fail = []
for i, (old, new, n) in enumerate(edits):
    c = text.count(old)
    if c != n:
        first = old.split("\n")[0]
        loc = None
        if first:
            idx = text.find(first)
            if idx >= 0:
                loc = text.count("\n", 0, idx) + 1
        fail.append((i, n, c, old, loc, first, text.count(first)))
        continue
    text = text.replace(old, new, n)

if fail:
    sl = text.splitlines()
    for i, n, c, old, loc, first, c1 in fail:
        print(f"EDIT {i}: expected {n}, found {c}; first line {first!r} count={c1} at ~line {loc}")
        print("   FULL OLD:")
        for l in old.splitlines():
            print(f"   O|{l!r}")
        if loc:
            print(f"   ACTUAL FILE L{loc}-L{min(loc+8, len(sl))}:")
            for j in range(loc-1, min(loc+8, len(sl))):
                print(f"   A{j+1}|{sl[j]!r}")
    sys.exit(f"{len(fail)} edits failed")

# ============================================================================
# Mechanical passes (part 2) — run after explicit edits applied, before write.
# ============================================================================

# --- Pass A: EN mappable values -> AppI18n.<key> (longest value first) ------
def mappable(v):
    return (len(v) >= 3 and "{" not in v and "}" not in v
            and '"' not in v and "\n" not in v)

en_pairs = sorted(
    [(k, v) for k, v in en.items() if mappable(v) and f'"{v}"' in text],
    key=lambda kv: len(kv[1]), reverse=True,
)
bound = 0
for k, v in en_pairs:
    c = text.count(f'"{v}"')
    text = text.replace(f'"{v}"', f"AppI18n.{k}")
    bound += c
print(f"pass A: bound {bound} EN literal sites ({len(en_pairs)} keys)")

# --- Pass B: drop -ar: string arguments (props are locale-driven now) ------
text, n_b1 = re.subn(r';\s+[a-z][a-z0-9-]*-ar: "(?:[^"\\]|\\.)*"', "", text)
text, n_b2 = re.subn(r'^\s*[a-z][a-z0-9-]*-ar: "(?:[^"\\]|\\.)*";\s*\n', "", text, flags=re.M)
print(f"pass B: removed {n_b1} inline + {n_b2} standalone -ar args")

# --- Pass C: delete AR twin Text/RowText blocks (EN twin now bound) --------
def parse_ftl_locale(loc):
    vals = {}
    for ftl in sorted((ROOT / "locales" / loc).glob("*.ftl")):
        ls = ftl.read_text(encoding="utf-8").splitlines()
        i = 0
        while i < len(ls):
            m = re.match(r"^([a-z0-9-]+)\s*=\s*(.*)$", ls[i])
            if m:
                body = [m.group(2).strip()]
                i += 1
                while i < len(ls) and ls[i][:1] in (" ", "\t") and ls[i].strip():
                    body.append(ls[i].strip())
                    i += 1
                vals[m.group(1)] = " ".join(body)
            else:
                i += 1
    return vals

ar = parse_ftl_locale("ar")
ar_vals = sorted({v for k, v in ar.items() if mappable(v)}, key=len, reverse=True)
deleted_ar, skipped_ar = 0, []
for v in ar_vals:
    pat = re.compile(
        r'^[ \t]*(?:Text|RowText) \{[^{}]*?text:\s*"'
        + re.escape(v)
        + r'"[^{}]*?\}[ \t]*\n?',
        re.M,
    )
    def _sub(m):
        global deleted_ar
        before = text[: m.start()]
        if "AppI18n." not in before[-400:]:
            skipped_ar.append((v[:30], m.start()))
            return m.group(0)
        deleted_ar += 1
        return ""
    text = pat.sub(_sub, text)
print(f"pass C: deleted {deleted_ar} AR twin blocks; skipped (no bound EN twin): {len(skipped_ar)}")
for v, pos in skipped_ar:
    print(f"   skipped AR value {v!r} at offset {pos}")

# --- Pass D: RTL mirroring of horizontal rows -------------------------------
# Slint 1.19 has no direction property: mirror by rendering each horizontal
# row twice — children in original order when !rtl, reversed when rtl.
# Rows inside Section/Segmented/Toggle/Stepper/PackCard/VoiceRow/
# RamadanConfirm are handled by their explicit component edits: skip them.

def component_spans(src):
    spans = []
    for m in re.finditer(r"^component\s+([A-Za-z0-9_]+)[^{]*\{", src, re.M):
        i = m.end() - 1
        depth = 0
        while i < len(src):
            if src[i] == "{":
                depth += 1
            elif src[i] == "}":
                depth -= 1
                if depth == 0:
                    break
            i += 1
        spans.append((m.group(1), m.start(), i))
    return spans

HANDLED = {"Section", "Segmented", "Toggle", "Stepper", "PackCard", "VoiceRow", "RamadanConfirm"}
FLIP = {"start": "end", "end": "start", "left": "right", "right": "left"}

def flip_alignments(chunk):
    def _f(m):
        return f"horizontal-alignment: {FLIP[m.group(1)]};"
    return re.sub(r"horizontal-alignment: (start|end|left|right);", _f, chunk)

def parse_row_items(body):
    """Split a row body into (props, comments, callbacks, elements)."""
    items = {"props": [], "comments": [], "callbacks": [], "elements": []}
    lines = body.split("\n")
    i = 0
    while i < len(lines):
        ln = lines[i]
        s = ln.strip()
        if not s:
            i += 1
            continue
        if s.startswith("//"):
            items["comments"].append(ln)
            i += 1
            continue
        if re.match(r"^[a-z][a-z0-9_-]*\s*\(", s) and "=>" in ln:
            j = i
            depth = ln.count("{") - ln.count("}")
            while depth > 0 and j + 1 < len(lines):
                j += 1
                depth += lines[j].count("{") - lines[j].count("}")
            items["callbacks"].append("\n".join(lines[i:j + 1]))
            i = j + 1
            continue
        if re.match(r"^[a-z][a-z0-9_-]*\s*:", s) and "{" not in ln and not s.startswith("for ") and not s.startswith("if "):
            j = i
            while not lines[j].rstrip().endswith(";") and j + 1 < len(lines):
                j += 1
            items["props"].append("\n".join(lines[i:j + 1]))
            i = j + 1
            continue
        # element (may be if/for/:-prefixed), collect until braces balance
        j = i
        depth = ln.count("{") - ln.count("}")
        while depth > 0 and j + 1 < len(lines):
            j += 1
            depth += lines[j].count("{") - lines[j].count("}")
        items["elements"].append("\n".join(lines[i:j + 1]))
        i = j + 1
    return items

def rename_ids(chunk):
    """Suffix element ids defined in chunk with -rtl (and their refs)."""
    ids = re.findall(r"\b([a-z][a-z0-9_-]*)\s*:=\s*[A-Z]", chunk)
    for ident in ids:
        chunk = re.sub(rf"\b{ident}\s*:=\s", f"{ident}-rtl := ", chunk)
        chunk = re.sub(rf"\b{ident}\.", f"{ident}-rtl.", chunk)
    return chunk

def in_handled(offset):
    for name, a, b in component_spans(text):
        if name in HANDLED and a <= offset <= b:
            return True
    return False

ROW_RE = re.compile(
    r"^(\s*)((?:for\s+[^:]+:\s*)|(?:if\s*\(([^)]*)\)\s*:\s*)|(?:([a-z][a-z0-9_-]*)\s*:=\s*))?(Row|HorizontalLayout)\s*\{"
)
mirrored, skipped_rows = 0, []
pos = 0
while True:
    m = ROW_RE.search(text, pos)
    if not m:
        break
    if in_handled(m.start()):
        pos = m.end()
        continue
    indent, for_pre, if_cond, eid, rowname = m.group(1), m.group(2), m.group(3), m.group(4), m.group(5)
    open_brace = text.index("{", m.start() + len(m.group(0)) - 1)
    depth = 0
    j = open_brace
    while j < len(text):
        if text[j] == "{":
            depth += 1
        elif text[j] == "}":
            depth -= 1
            if depth == 0:
                break
        j += 1
    block = text[m.start():j + 1]
    body = text[open_brace + 1:j]
    items = parse_row_items(body)
    if len(items["elements"]) <= 1:
        skipped_rows.append((m.start(), "single child"))
        pos = j + 1
        continue
    # element id used elsewhere?
    if eid and len(re.findall(rf"\b{eid}\.", text)) > text.count(f"{eid}.", block):
        skipped_rows.append((m.start(), f"id {eid} referenced outside"))
        pos = j + 1
        continue
    elem_ltr = items["elements"]
    elem_rtl = [rename_ids(e) for e in reversed(items["elements"])]
    props_ltr = items["props"]
    props_rtl = [flip_alignments(p) for p in items["props"]]
    if for_pre:
        # for-prefixed: keep one row, mirror children via nested conditional rows
        spacing = next((p for p in items["props"] if p.strip().startswith("spacing:")), "")
        align_ltr = next((p for p in items["props"] if "horizontal-alignment" in p), "")
        other_props = [p for p in items["props"] if p.strip() != spacing.strip() and p not in (align_ltr,)]
        head = indent + for_pre + rowname + " {"
        tail = "\n" + indent + "}"
        mid = ""
        for p in other_props:
            mid += p + "\n"
        mid += f"{indent}    if (!AppI18n.rtl) : Row {{\n"
        if spacing:
            mid += spacing + "\n"
        if align_ltr:
            mid += align_ltr + "\n"
        mid += "".join(e + "\n" for e in elem_ltr)
        mid += f"{indent}    }}\n"
        mid += f"{indent}    if (AppI18n.rtl) : Row {{\n"
        if spacing:
            mid += spacing + "\n"
        mid += flip_alignments(align_ltr) + "\n" if align_ltr else ""
        mid += "".join(e + "\n" for e in elem_rtl)
        mid += f"{indent}    }}\n"
        text = text[:m.start()] + head + mid + tail + text[j + 1:]
        mirrored += 1
        pos = m.start() + len(head + mid + tail)
        continue
    # bare or if-prefixed: duplicate the row as an if pair
    ltr_head = indent + (f"if (!AppI18n.rtl)" + (f" && ({if_cond})" if if_cond else "") + " : " if not if_cond
                        else f"if ({if_cond} && !AppI18n.rtl) : ") + (f"{eid} := " if eid else "") + rowname + " {"
    rtl_head = indent + (f"if (AppI18n.rtl)" + (f" && ({if_cond})" if if_cond else "") + " : " if not if_cond
                      else f"if ({if_cond} && AppI18n.rtl) : ") + (f"{eid}-rtl := " if eid else "") + rowname + " {"
    ltr = ltr_head + "".join(p + "\n" for p in props_ltr) + "".join(c + "\n" for c in items["comments"]) \
        + "".join(c + "\n" for c in items["callbacks"]) + "".join(e + "\n" for e in elem_ltr) + "\n" + indent + "}"
    rtl = rtl_head + "".join(p + "\n" for p in props_rtl) + "".join(c + "\n" for c in items["comments"]) \
        + "".join(c + "\n" for c in items["callbacks"]) + "".join(e + "\n" for e in elem_rtl) + "\n" + indent + "}"
    text = text[:m.start()] + ltr + rtl + text[j + 1:]
    mirrored += 1
    pos = m.start() + len(ltr + rtl)

print(f"pass D: mirrored {mirrored} horizontal rows; skipped: {len(skipped_rows)}")
for off, why in skipped_rows:
    ln = text.count("\n", 0, off) + 1
    print(f"   skipped line ~{ln}: {why}")

# --- Pass E: residual report -------------------------------------------------
residual = []
for k, v in en.items():
    if mappable(v) and f'"{v}"' in text:
        residual.append(("EN", v[:50]))
for v in ar_vals:
    if f'"{v}"' in text:
        residual.append(("AR", v[:50]))
leftover_ar_args = re.findall(r'[a-z][a-z0-9-]*-ar: "[^"]*"', text)
print(f"pass E: residual boundable literals: {len(residual)}")
for tag, v in residual:
    print(f"   {tag}: {v!r}")
print(f"pass E: leftover -ar args: {len(leftover_ar_args)}")
print(f"pass E: AppI18n bindings in file: {text.count('AppI18n.')}")
print(f"pass E: rtl branches inserted: {text.count('!AppI18n.rtl')} + {text.count('AppI18n.rtl') - text.count('!AppI18n.rtl')}")

SLINT.write_text(text, encoding="utf-8")
print(f"applied {len(edits)} edits; new size {len(text)} chars")
