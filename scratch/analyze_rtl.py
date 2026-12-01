"""Analyzer: pair every if(!AppI18n.rtl) HorizontalLayout with its RTL twin and
compare depth-0 child order. Reports MIRRORED / NEEDS_FLIP / REVIEW + stale literals.
Run: python scratch/analyze_rtl.py
"""
import re
import sys

ROOT = r"C:\Users\XBY\Projects\tawadu"
text = open(f"{ROOT}/ui/main.slint", encoding="utf-8").read()
n = len(text)

def skip_string(i: int) -> int:
    q = text[i]
    j = i + 1
    while j < n:
        if text[j] == "\\":
            j += 2
            continue
        if text[j] == q:
            return j + 1
        j += 1
    return n

def brace_match(open_idx: int) -> int:
    d = 0
    i = open_idx
    while i < n:
        c = text[i]
        if c in ("\"", "'"):
            i = skip_string(i)
            continue
        if c == "/" and i + 1 < n and text[i + 1] == "/":
            nl = text.find("\n", i)
            i = nl if nl != -1 else n
            continue
        if c == "/" and i + 1 < n and text[i + 1] == "*":
            e2 = text.find("*/", i + 2)
            i = e2 + 2 if e2 != -1 else n
            continue
        if c == "{":
            d += 1
        elif c == "}":
            d -= 1
            if d == 0:
                return i
        i += 1
    raise ValueError(f"unbalanced brace at {open_idx}")

IFP = r"if\s*\((?:[^()]*|\((?:[^()]*|\([^()]*\))*\))*\)\s*:\s*"
FORP = r"for\s+[^:]+?\s*:\s*"
HEAD_RE = re.compile(rf"(?:{IFP}|{FORP})?(?:[A-Za-z_]\w*\s*:=\s*)?([A-Za-z_]\w*)\s*(\{{)")

def children(inner: str) -> list:
    """Depth-0 element children of a block body (between the outer braces)."""
    out = []
    m = len(inner)
    i = 0
    depth = 0
    s2 = None
    lc = bc = False
    while i < m:
        c = inner[i]
        if lc:
            if c == "\n":
                lc = False
            i += 1
            continue
        if bc:
            if c == "*" and i + 1 < m and inner[i + 1] == "/":
                bc = False
                i += 2
                continue
            i += 1
            continue
        if s2:
            i = skip_in(inner, i)
            continue
        if c == "/" and i + 1 < m and inner[i + 1] == "/":
            lc = True
            i += 2
            continue
        if c == "/" and i + 1 < m and inner[i + 1] == "*":
            bc = True
            i += 2
            continue
        if c in ("\"", "'"):
            s2 = c
            i += 1
            continue
        if c == "{":
            depth += 1
            i += 1
            continue
        if c == "}":
            depth -= 1
            i += 1
            continue
        if depth == 0 and not c.isspace():
            hm = HEAD_RE.match(inner[i:])
            if hm:
                tag = hm.group(1)
                bi = i + hm.end() - 1
                close = brace_match_in(inner, bi)
                span = inner[i:close + 1]
                out.append((tag, span))
                i = close + 1
                continue
        i += 1
    return out

def skip_in(inner: str, i: int) -> int:
    q = inner[i]
    j = i + 1
    mm = len(inner)
    while j < mm:
        if inner[j] == "\\":
            j += 2
            continue
        if inner[j] == q:
            return j + 1
        j += 1
    return mm

def brace_match_in(inner: str, open_idx: int) -> int:
    d = 0
    i = open_idx
    mm = len(inner)
    while i < mm:
        c = inner[i]
        if c in ("\"", "'"):
            i = skip_in(inner, i)
            continue
        if c == "{" :
            d += 1
        elif c == "}":
            d -= 1
            if d == 0:
                return i
        i += 1
    raise ValueError("unbalanced in children()")

def sig(tag: str, span: str) -> str:
    fs = re.search(r'"((?:[^"\\]|\\.)*)"', span)
    first = fs.group(1)[:28] if fs else ""
    return f"{tag}:'{first}'" if first else tag

AR = re.compile(r"[\u0600-\u06FF]")

heads = []  # (start, is_ltr, tag, close)
for m in re.finditer(r"if\s*\(", text):
    s = m.start()
    # find matching close paren (string-aware)
    i = m.end() - 1
    d = 0
    j = i
    while j < n:
        c = text[j]
        if c in ("\"", "'"):
            j = skip_string(j)
            continue
        if c == "(":
            d += 1
        elif c == ")":
            d -= 1
            if d == 0:
                break
        j += 1
    cond = text[i + 1:j]
    if "AppI18n.rtl" not in cond:
        continue
    k = j + 1
    while k < n and text[k].isspace():
        k += 1
    if text[k:k + 1] != ":":
        continue
    k += 1
    while k < n and text[k].isspace():
        k += 1
    tm = re.match(r"([A-Za-z_]\w*)\s*\{", text[k:])
    if not tm:
        continue
    tag = tm.group(1)
    ob = k + tm.end() - 1
    close = brace_match(ob)
    is_ltr = "!AppI18n.rtl" in cond
    heads.append((s, is_ltr, tag, close, cond))

heads.sort()
print(f"total AppI18n.rtl conditional heads: {len(heads)}")
from collections import Counter
print(Counter((h[1], h[2]) for h in heads))

def line_of(pos: int) -> int:
    return text.count("\n", 0, pos) + 1

# pair LTR heads with the next RTL head (same tag) starting within 400 chars of LTR close
pairs = []
unpaired_ltr = []
used = set()
for s, is_ltr, tag, close, cond in heads:
    if is_ltr:
        found = None
        for s2, l2, t2, c2, cond2 in heads:
            if (not l2) and t2 == tag and s2 > close and s2 - close < 400 and s2 not in used:
                found = s2
                break
        if found is None:
            unpaired_ltr.append((line_of(s), tag, cond))
        else:
            used.add(found)
            pairs.append((s, close, found))

unpaired_rtl = [line_of(s) for (s, l, t, c, cd) in heads if (not l) and s not in used]
print(f"paired: {len(pairs)} | unpaired LTR: {len(unpaired_ltr)} {unpaired_ltr}")
print(f"unpaired RTL heads (lines): {unpaired_rtl}")

mirrored = needs = review = 0
reports = []
for ltr_s, ltr_c, rtl_s in pairs:
    ltr_inner = text[ltr_s + 1:ltr_c]
    # inner content starts after the opening brace of the LTR block
    ltr_ob = text.index("{", ltr_s + 10)
    rtl_ob = text.index("{", rtl_s + 10)
    ltr_close = ltr_c
    rtl_close = brace_match(rtl_ob)
    lch = children(text[ltr_ob + 1:ltr_close])
    rch = children(text[rtl_ob + 1:rtl_close])
    ls = [sig(t, sp) for t, sp in lch]
    rs = [sig(t, sp) for t, sp in rch]
    if rs == ls[::-1]:
        verdict = "MIRRORED"
        mirrored += 1
    elif rs == ls:
        verdict = "NEEDS_FLIP"
        needs += 1
    else:
        verdict = "REVIEW"
        review += 1
    reports.append((line_of(ltr_s), line_of(rtl_s), verdict, ls, rs))

print(f"\nMIRRORED: {mirrored} | NEEDS_FLIP: {needs} | REVIEW: {review}\n")
for lln, rln, v, ls, rs in reports:
    mark = "" if v == "MIRRORED" else "  <<<"
    print(f"LTR L{lln} / RTL L{rln}: {v}{mark}")
    if v != "MIRRORED":
        print(f"   LTR: {ls}")
        print(f"   RTL: {rs}")
        print(f"   rev(LTR): {ls[::-1]}")

# stale literal audit: Arabic literals inside LTR blocks, ASCII-word literals in RTL blocks
CHROME_OK = {"Back", "Auto", "Primary"}
print("\n--- stale literals ---")
for ltr_s, ltr_c, rtl_s in pairs:
    ltr_ob = text.index("{", ltr_s + 10)
    rtl_ob = text.index("{", rtl_s + 10)
    rtl_close = brace_match(rtl_ob)
    ltr_body = text[ltr_ob:ltr_c + 1]
    rtl_body = text[rtl_ob:rtl_close + 1]
    for sm in re.finditer(r'"((?:[^"\\]|\\.)*)"', ltr_body):
        if AR.search(sm.group(1)):
            print(f"  AR-in-LTR  L{line_of(ltr_s)}: {sm.group(1)!r}")
    for sm in re.finditer(r'"((?:[^"\\]|\\.)*)"', rtl_body):
        v = sm.group(1)
        if AR.search(v):
            continue
        if re.fullmatch(r"[A-Za-z][A-Za-z ]{2,}", v) and v not in CHROME_OK:
            print(f"  EN-in-RTL  L{line_of(rtl_s)}: {v!r}")
