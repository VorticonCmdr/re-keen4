#!/usr/bin/env python3
"""Assemble the 43 verified module-7 drafts into src/K4_MOD07.C."""
import re, os
WIP = "docs/wip"
OUT = "src/K4_MOD07.C"

# image order -> (addr, draftbase)
ORDER = """BD7E K4_MOD07_F_BD7E
BDC2 K4_MOD07_F_BDC2
BEA7 K4_MOD07_F_BEA7
BFA4 K4_MOD07_F_BFA4_BFBC
BFBC K4_MOD07_F_BFA4_BFBC
BFD5 K4_MOD07_F_BFD5
C105 K4_MOD07_F_C105
C1CC K4_MOD07_F_C1CC
C20A K4_MOD07_F_C20A
C252 K4_MOD07_F_C252
C39C K4_MOD07_F_C39C
C548 K4_MOD07_F_C548
C5B2 K4_MOD07_F_C5B2
C629 K4_MOD07_F_C629
C7A4 K4_MOD07_F_C7A4
C8CB K4_MOD07_F_C8CB
CA39 K4_MOD07_F_CA39
CA65 K4_MOD07_F_CA65
CB9D K4_MOD07_F_CB9D
CC43 K4_MOD07_F_CC43
CCF9 K4_MOD07_F_CCF9
CD8C K4_MOD07_F_CD8C
CE41 K4_MOD07_F_tiny_setters
CE50 K4_MOD07_F_CE50
CF05 K4_MOD07_F_CF05
D0BA K4_MOD07_F_tiny_setters
D0D9 K4_MOD07_F_tiny_setters
D104 K4_MOD07_F_tiny_setters
D10F K4_MOD07_F_tiny_setters
D129 K4_MOD07_F_tiny_setters
D159 K4_MOD07_F_D159
D219 K4_MOD07_F_D219
D3A2 K4_MOD07_F_D3A2
D43D K4_MOD07_F_D43D
D4E5 K4_MOD07_F_D4E5
D5AF K4_MOD07_F_D5AF
D659 K4_MOD07_F_D659
D7EB K4_MOD07_F_D7EB
D812 K4_MOD07_F_D812
D8CB K4_MOD07_F_D8CB
D9B0 K4_MOD07_F_D9B0
DCE9 K4_MOD07_F_DCE9
DDD9 K4_MOD07_F_DDD9"""

# cross-module canonical externs with REAL prototypes (far-ptr params matter;
# K&R empty-paren would push near pointers and mismatch the image).
XPROTOS = [
 "void far M1_0223(char *s);",
 "void far M4_1897(objtype *ob);",
 "void far M4_1E03(int a);",
 "void far M4_1E7D(objtype *ob);",
 "void far M4_1EE4(int a);",
 "void far M6_06A5(objtype *ob);",
 "void far M6_0B49(objtype *ob);",
 "void far M6_0D33(objtype *a, objtype *b);",
 "void far M6_0DA0(objtype *a, objtype *b, int c);",
 "void far M6_118C(objtype *ob, int a);",
 "void far M6_120A(objtype *ob, int s);",
 "int  far M6_1260(objtype *ob);",
 "void far M6_1296(objtype *ob);",
 "void far M6_1315(objtype *ob);",
 "void far M6_1394(objtype *ob);",
 "void far M6_13FE(objtype *ob, int a, int b);",
 "void far M6_158F(objtype *ob);",
 "void far M8_0C78(int a, int b, int c);",
 "void far M9_0647(void);",
 "void far M9_07DB(void);",
 "void far M10_0212(int a, int b);",
 "void far M14_08B6(void);",
 "void far M16_0D44(void);",
 "void far M16_0F13(void far *s, int a, int b, int c, int d, int e);",
 "void far M16_1629(void *p, int a, int b, int c, int d, int e);",
 "void far M18_09E5(int n);",
 "int  far M21_0038(void);",
]

# global cross-module alias -> canonical (word-boundary replace in bodies)
GSUB = {
 "SD_9E5":"M18_09E5","F_09e5":"M18_09E5","F_09E5":"M18_09E5","F_9E5":"M18_09E5",
 "F_18_09e5":"M18_09E5","F_18_9e5":"M18_09E5","Snd":"M18_09E5",
 "F_0F13":"M16_0F13","F_16_0f13":"M16_0F13","F_16_f13":"M16_0F13",
 "F_1629":"M16_1629","F_16_1629":"M16_1629",
 "F_120a":"M6_120A","F_120A":"M6_120A","F_6_120a":"M6_120A","F_6_120A":"M6_120A",
 "F_B4BC":"M6_118C","F_6_118c":"M6_118C","F_6_118C":"M6_118C",
 "F_6_1315":"M6_1315","F_1315":"M6_1315","F_6_1260":"M6_1260","F_1296":"M6_1296",
 "F_C78":"M8_0C78","F_1394":"M6_1394","F_13fe":"M6_13FE","F_158f":"M6_158F",
 "F_4_1e03":"M4_1E03","F_4_1e7d":"M4_1E7D","F_4_1ee4":"M4_1EE4",
 "F_6_06a5":"M6_06A5","F_6A5":"M6_06A5","F_6_0b49":"M6_0B49","F_6_0d33":"M6_0D33",
 "F_6_0da0":"M6_0DA0","F_1_223":"M1_0223","F_14_8B6":"M14_08B6",
 "F_9_0647":"M9_0647","F_9_07db":"M9_07DB","F_10_0212":"M10_0212",
 "F_16_0d44":"M16_0D44","F_21_38":"M21_0038",
 # same-module stub aliases -> real
 "F_52":"F_BDC2","F_137":"F_BEA7","F_265":"F_BFD5","F_62c":"F_C39C","F_13E9":"F_D159",
}
# per-draft (ambiguous) substitutions, applied to that draft's bodies only
PERDRAFT = {
 "C20A":{"Callee":"F_BFD5"},
 "C548":{"Callee":"F_BEA7"},
 "C5B2":{"Ext1":"M6_120A","Ext2":"M4_1897"},
 "CCF9":{"Callee1":"F_CB9D","Callee2":"F_CD8C"},
 "CD8C":{"Callee1":"F_CB9D"},
}

def wb_sub(text, mapping):
    # longest-first to avoid prefix clashes
    for k in sorted(mapping, key=len, reverse=True):
        text = re.sub(r'\b'+re.escape(k)+r'\b', mapping[k], text)
    return text

TYPES = r'(?:void|int|unsigned|word|char|long|byte|statetype|objtype)'
def extract_func(src, fname):
    """Return the full text of definition of fname (handles one-liners)."""
    pat = re.compile(r'^(%s[\w \t\*]*\b%s\s*\()' % (TYPES, re.escape(fname)), re.M)
    m = pat.search(src)
    if not m:
        raise SystemExit("NO DEF for %s" % fname)
    start = m.start()
    # find end: scan braces from first '{' after the signature ')'
    i = src.index('{', m.end()-1)
    depth = 0; j = i
    while j < len(src):
        c = src[j]
        if c == '{': depth += 1
        elif c == '}':
            depth -= 1
            if depth == 0:
                j += 1; break
        j += 1
    return src[start:j]

def sig_of(functext):
    # prototype = signature line up to the first ')'
    head = functext[:functext.index('{')]
    head = head.strip()
    return head.rstrip() + ';'

rows = [r.split() for r in ORDER.splitlines()]
cache = {}
bodies = []
protos = []
for addr, base in rows:
    path = os.path.join(WIP, base + ".c")
    if path not in cache:
        cache[path] = open(path).read()
    src = cache[path]
    ft = extract_func(src, "F_"+addr)
    # substitutions
    draft_map = dict(GSUB)
    key = base.replace("K4_MOD07_F_","")
    if key in PERDRAFT:
        # per-draft first (ambiguous names), then global
        ft = wb_sub(ft, PERDRAFT[key])
    ft = wb_sub(ft, GSUB)
    # M6_120A takes an int; its two &global callers must cast to match the image
    # (push of the 16-bit offset is identical to an int value).
    ft = ft.replace(", &g_11a2)", ", (int)&g_11a2)").replace(", &g_1f28)", ", (int)&g_1f28)")
    # M6_118C 2nd param is int; C7A4 wrote the offset as (void*) — same push bytes
    ft = ft.replace("(void *)0x17ec", "0x17ec")
    protos.append(sig_of(ft))
    bodies.append("/* ---- F_%s (@0x%s) ---- */\n%s" % (addr, addr, ft))

header = []
header.append('/* K4_MOD07.C -- Keen 4 module 7 (object physics/think). Assembled from')
header.append(' * 43 individually byte-exact drafts; see docs/wip/MOD07_ASSEMBLY_SPEC.md. */')
header.append('#include "k4_m7.h"')
header.append('')
header.append('typedef struct { word p0[10]; int _14; } other;   /* g_7af0 target */')
header.append('extern int g_13dc[], g_140c[], g_13f4[], g_13d4[], g_7ae2[];')
header.append('extern int g_98c, g_98e, g_11a2;')
header.append('')
header.append('/* cross-module callees (real prototypes; far-ptr params required) */')
for x in XPROTOS:
    header.append('extern ' + x)
header.append('')
header.append('/* same-module forward prototypes */')
for p in protos:
    header.append(p)
header.append('')

open(OUT,"w").write("\n".join(header) + "\n" + "\n\n".join(bodies) + "\n")
print("wrote %s  (%d functions, %d bytes)" % (OUT, len(bodies), os.path.getsize(OUT)))
