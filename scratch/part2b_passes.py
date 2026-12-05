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
        + r'"[^{}]*?\}[ \t]*\n?'
    )
    def _sub(m):
        global deleted_ar
        before = text[: m.start()]
        if "AppI18n." not in before[-400:]:
            skipped_ar.append((v[:30], m.start()))
            return m.group(0)
        deleted_ar += 1
        return ""
    text = pat.sub(_sub, text, flags=re.M)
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
