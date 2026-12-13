#!/usr/bin/env python3
"""Assemble the 39 module-6 functions into src/K4_MOD06.C + src/k4_m6.h.

Each draft was written against its own private objtype/statetype and its own
guess at global signedness.  Under one header every field/global has ONE type;
where a draft needed the other signedness the access is wrapped in a local
type-pun cast  (*(T *)&lvalue).  tools/assemble_mod6.py --nocast <spec> lets the
prune loop (see prune_mod6.py logic below) disable casts one at a time.

Usage: assemble_mod6.py [--off FUNC:KEY ...]   (KEY = cast key, see casts.txt)
"""
import re, sys, os, collections, json
WIP = "docs/wip"

# (link order) image addr -> (draft file, symbol in draft, final name)
ORDER = [
 ("A335", None, "MoveObjHoriz"), ("A35D", None, "MoveObjVert"),
 ("A385", "ClipToWalls", "ClipToWalls"), ("A4CF", "F_A4CF", "F_A4CF"),
 ("A60A", "F_A60A", "F_A60A"), ("A799", "F_A799", "F_A799"),
 ("A888", "F_A888", "F_A888"), ("A929", "F_A929", "F_A929"),
 ("A9D5", "F_A9D5", "F_A9D5"), ("AC66", "FullClipToWalls", "FullClipToWalls"),
 ("AE79", "F_AE79", "F_AE79"), ("AFCA", "F_AFCA", "F_AFCA"),
 ("B063", "F_B063", "F_B063"), ("B0D0", "F_B0D0", "F_B0D0"),
 ("B21E", "F_EEE", "F_B21E"), ("B3C7", "F_B3C7", "F_B3C7"),
 ("B4BC", "F_B4BC", "F_B4BC"), ("B53A", "F_B53A", "F_B53A"),
 ("B590", "F_B590_B9C5:F_B590", "F_B590"), ("B5C6", "F_B5C6", "F_B5C6"),
 ("B645", "F_B645", "F_B645"), ("B6C4", "F_B6C4", "F_B6C4"),
 ("B72E", "F_B72E", "F_B72E"), ("B7CF", "F_B847_B8BF:F_B7CF", "F_B7CF"),
 ("B847", "F_B847_B8BF:F_B847", "F_B847"), ("B8BF", "F_B847_B8BF:F_B8BF", "F_B8BF"),
 ("B946", "F_B946", "F_B946"), ("B9C5", "F_B590_B9C5:F_B9C5", "F_B9C5"),
 ("B9F9", "actions:A_B9F9", "F_B9F9"), ("BA15", "actions:A_BA15", "F_BA15"),
 ("BA31", "actions:A_BA31", "F_BA31"), ("BA4F", "actions:A_BA4F", "F_BA4F"),
 ("BA5E", "actions:A_BA5E", "F_BA5E"), ("BA82", "F_BA82", "F_BA82"),
 ("BA9E", "actions:F_BA9E", "F_BA9E"), ("BAC5", "F_BAC5", "F_BAC5"),
 ("BB77", "F_BB77", "F_BB77"), ("BC32", "F_BC32", "F_BC32"),
 ("BC43", "F_BC43", "F_BC43"),
]
# draft-local names -> final names
RENAME = {
 "RemoveObj": "F_A9D5", "F_05": "MoveObjHoriz", "F_2D": "MoveObjVert",
 "F_55": "ClipToWalls", "F_19F": "F_A4CF", "F_2DA": "F_A60A", "F_469": "F_A799",
 "F_558": "F_A888", "F_936": "FullClipToWalls", "F_EEE": "F_B21E",
 "F_120A": "F_B53A", "F_AC66": "FullClipToWalls",
 "F_0713E9": "mod7_13E9", "F_041E7D": "mod4_1E7D", "F_mod8_0D45": "mod8_0D45",
 "Quit": "mod1_0223",
 "A_B9F9": "F_B9F9", "A_BA15": "F_BA15", "A_BA31": "F_BA31",
 "A_BA4F": "F_BA4F", "A_BA5E": "F_BA5E",
}

# per-function source patches (draft -> unified header)
PATCH = {
 "F_B9C5": [("void F_B9C5(objtype *ob, int a, int b)", "void F_B9C5(objtype *ob, int a, statetype *b)")],
 "F_BC43": [("F_B53A(o, ((int *)o->_1c)[14])", "F_B53A(o, (statetype *)((int *)o->_1c)[14])")],
}
# canonical objtype: offset -> (canonical expr, type)
CANON_OB = {}
def _co(off, expr, ty): CANON_OB[off] = (expr, ty)
for off, expr, ty in [
 (0x00, "_00[0]", "word"), (0x02, "_00[1]", "word"), (0x04, "_04", "int"),
 (0x06, "_06", "word"), (0x08, "_08", "int"), (0x0a, "y", "int"), (0x0c, "x", "int"),
 (0x0e, "_0e", "int"), (0x10, "_10", "word"), (0x12, "_12", "int"),
 (0x14, "_14", "word"), (0x16, "xmove", "int"), (0x18, "ymove", "int"),
 (0x1a, "_1a", "word"), (0x1c, "_1c", "ptr"), (0x1e, "_1e", "int"),
 (0x20, "_20", "int"),
 (0x22, "_22[0]", "word"), (0x24, "_22[1]", "word"), (0x26, "_22[2]", "word"),
 (0x28, "_22[3]", "word"), (0x2a, "_22[4]", "word"), (0x2c, "_22[5]", "word"),
 (0x2e, "_22[6]", "word"), (0x30, "_30[0]", "word"), (0x32, "_30[1]", "word"),
 (0x34, "_30[2]", "word"), (0x36, "_36", "int"), (0x38, "_38", "int"),
 (0x3a, "_3a", "word"), (0x3c, "_3c", "int"), (0x3e, "_3e", "int"),
 (0x40, "_40", "int"), (0x42, "_42[0]", "word"), (0x44, "_42[1]", "word"),
 (0x46, "_46", "ptr")]:
    _co(off, expr, ty)
CANON_ST = {
 0x00: ("_00", "int"), 0x02: ("_02", "int"), 0x04: ("_04", "word"),
 0x06: ("_06", "int"), 0x08: ("_08", "int"), 0x0a: ("_0a", "int"),
 0x0c: ("_0c", "int"), 0x0e: ("_0e", "int"), 0x10: ("_10", "fn"),
 0x1c: ("_1c", "ptr")}

def strip_comments(s):
    return re.sub(r'/\*.*?\*/', '', s, flags=re.S)

def parse_struct(src, name):
    """return {fieldname: (offset, type)} and {offset: type} for typedef ... name;"""
    m = re.search(r'typedef struct(?:\s+\w+)?\s*\{([^{}]*)\}\s*%s\s*;' % name, src, re.S)
    if not m: return None
    body = strip_comments(m.group(1))
    off = 0; names = {}; byoff = {}
    for d in body.split(';'):
        d = d.strip()
        if not d: continue
        mm = re.match(r'void\s*\(\s*far\s*\*\s*(\w+)\s*\)\s*\(.*\)$', d)
        if mm:
            names[mm.group(1)] = (off, "fn"); byoff[off] = "fn"; off += 4; continue
        mm = re.match(r'(word|int|(?:struct\s+)?\w+\s*\*)\s*(\w+)(?:\[(\d+)\])?$', d)
        if not mm: raise SystemExit("cannot parse field: %r in %s" % (d, name))
        t, n, c = mm.groups()
        t = re.sub(r'\s+', '', t)
        ty = "ptr" if '*' in t else t
        cnt = int(c) if c else 1
        if not c: names[n] = (off, ty)
        for i in range(cnt):
            byoff[off] = ty; off += 2
    return names, byoff

def split_funcs(src):
    """-> {name: text}"""
    lines = src.split("\n")
    starts = [i for i, l in enumerate(lines) if re.match(r'^(?:int|void)\s+\w+\(', l)]
    out = {}
    for k, i in enumerate(starts):
        j = starts[k + 1] if k + 1 < len(starts) else len(lines)
        chunk = lines[i:j]
        while chunk and chunk[-1].strip() != "}": chunk.pop()
        name = re.match(r'^(?:int|void)\s+(\w+)\(', lines[i]).group(1)
        out[name] = "\n".join(chunk)
    return out

def parse_externs(src):
    """-> {name: (basetype, declarator-suffix)}  for data externs only"""
    res = {}
    for l in strip_comments(src).split("\n"):
        l = l.strip()
        for stmt in [s.strip() for s in l.split(';') if s.strip()]:
            if not stmt.startswith("extern"): continue
            rest = stmt[len("extern"):].strip()
            if '(' in rest: continue
            pieces = [p.strip() for p in rest.split(',')]
            m = re.match(r'^(.*?)(\w+)\s*(\[.*\])?$', pieces[0])
            base, nm, arr = m.group(1).strip(), m.group(2), m.group(3) or ""
            res[nm] = (base, arr)
            for p in pieces[1:]:
                m2 = re.match(r'^(\**)\s*(\w+)\s*(\[.*\])?$', p)
                res[m2.group(2)] = ((base + " " + m2.group(1)).strip(), m2.group(3) or "")
    return res

def normint(b):
    b = re.sub(r'\s+', ' ', b).strip()
    return {"unsigned": "word", "unsigned int": "word"}.get(b, b)

FIELD_RE = re.compile(r'\b(\w+)->(\w+)(?:->(\w+))?')

def main():
    off_set = set(sys.argv[sys.argv.index("--off") + 1:]) if "--off" in sys.argv else set()
    # ---- load drafts
    cache = {}
    def load(base):
        if base not in cache:
            src = open("%s/K4_MOD06_%s.c" % (WIP, base)).read()
            cache[base] = dict(src=src, funcs=split_funcs(src), ext=parse_externs(src),
                               ob=parse_struct(src, "objtype"), st=parse_struct(src, "statetype"))
        return cache[base]

    funcs = []     # (addr, final name, text, filebase)
    for addr, spec, final in ORDER:
        if spec is None: continue
        if ":" in spec: base, sym = spec.split(":")
        else: base, sym = spec, spec
        d = load(base)
        if sym not in d["funcs"]:
            raise SystemExit("missing %s in %s" % (sym, base))
        funcs.append([addr, final, d["funcs"][sym], base, sym])

    # ---- global type survey
    gtypes = collections.defaultdict(lambda: collections.defaultdict(list))   # g -> type -> [func]
    for addr, final, text, base, sym in funcs:
        ext = cache[base]["ext"]
        for g in set(re.findall(r'\bg_\w+', text)):
            if g not in ext: continue
            b, arr = ext[g]
            gtypes[g][normint(b) + arr].append(final)
    gdecl = {}
    conflicts = {}
    for g, tv in gtypes.items():
        if len(tv) == 1:
            gdecl[g] = list(tv)[0]
        else:
            conflicts[g] = {t: sorted(set(f)) for t, f in tv.items()}
            # majority by function count; tie -> int
            best = sorted(tv.items(), key=lambda kv: (-len(set(kv[1])), kv[0] != "int"))[0][0]
            gdecl[g] = best
    # globals declared but unreferenced in any function body are dropped.

    # ---- transform function bodies
    casts = []    # (func, key, typ, expr)
    def conv_ob(b, f, d, final, canon_file, obn):
        if canon_file: return "%s->%s" % (b, f)
        if f not in obn and f == "_1c": return "%s->_1c" % b
        if f not in obn: raise SystemExit("%s: field %s not in draft objtype" % (final, f))
        off, dty = obn[f]
        expr, cty = CANON_OB[off]
        e = "%s->%s" % (b, expr)
        if dty != cty and dty in ("int", "word") and cty in ("int", "word"):
            return wrap(e, dty, final, "ob." + expr)
        if dty != cty and dty != cty:
            pass
        return e
    def conv_st(b, f, d, final):
        stn = d["st"][0] if d["st"] else {}
        if f not in stn: raise SystemExit("%s: statetype field %s unknown" % (final, f))
        off, dty = stn[f]
        nm, cty = CANON_ST[off]
        e = "%s->%s" % (b, nm)
        if dty != cty and dty in ("int", "word") and cty in ("int", "word"):
            return wrap(e, dty, final, "st." + nm)
        return e
    def wrap(expr, ty, final, key):
        casts.append((final, key, ty, expr))
        return "\x01%s|%s|%s|%s\x02" % (final, key, ty, expr)

    out_funcs = []
    for addr, final, text, base, sym in funcs:
        d = cache[base]
        canon_file = d["ob"] is not None and "_46" in d["ob"][0]
        obn = d["ob"][0] if d["ob"] else {}
        stn = d["st"][0] if d["st"] else {}
        # renames (whole word)
        def ren(m):
            return RENAME.get(m.group(0), m.group(0))
        text = re.sub(r'\b\w+\b', ren, text)
        for a_, b_ in PATCH.get(final, []):
            if a_ not in text: raise SystemExit("patch miss %s: %s" % (final, a_))
            text = text.replace(a_, b_)
        text = text.replace("ob->statep[4]", "((word *)ob->_1c)[4]")
        # struct field access
        def fld(m):
            b, f1, f2 = m.group(1), m.group(2), m.group(3)
            res = []
            # first hop: objtype field unless base is statetype var
            basestr = b
            if b == "st":
                s, tail = ("st", f1)
                first = None
            else:
                s, tail = ("ob", f1)
            if b in ("bb",):
                return m.group(0)
            if b == "st":
                return conv_st(b, f1, d, final) + ("->" + f2 if f2 else "")
            c1 = conv_ob(b, f1, d, final, canon_file, obn)
            if f2:
                if f1 != "_1c": raise SystemExit("unexpected chain %s" % m.group(0))
                c2 = conv_st(b + "->_1c", f2, d, final)
                return c2
            return c1
        text = FIELD_RE.sub(fld, text)
        # globals needing a cast
        ext = d["ext"]
        def gl(m):
            g = m.group(0)
            if g not in gdecl or g not in ext: return g
            b, arr = ext[g]
            dt = normint(b) + arr
            if dt == gdecl[g] or arr: return g
            if dt not in ("int", "word"): return g
            return wrap(g, dt, final, g)
        text = re.sub(r'\bg_[0-9a-f]{4}\b', gl, text)
        out_funcs.append((addr, final, text))

    # need conv/wrap defined before use: re-run (closure order) -- simple two-pass
    return out_funcs, casts, gdecl, conflicts, cache, off_set

def render(text, off_set, final):
    def r(m):
        f, key, ty, expr = m.group(1).split("|", 3)
        if "%s:%s" % (f, key) in off_set: return expr
        return "(*(%s *)&%s)" % (ty, expr)
    return re.sub(r'\x01(.*?)\x02', r, text)

OLD_FUNCS = '''void MoveObjHoriz(objtype *ob, int dx)
{
	ob->x += dx;
	ob->_22[1] += dx;
	ob->_22[3] += dx;
	ob->_22[6] = ob->_22[1] >> 8;
	ob->_30[1] = ob->_22[3] >> 8;
}'''
OLD_V = '''void MoveObjVert(objtype *ob, int dy)
{
	ob->y += dy;
	ob->_22[0] += dy;
	ob->_22[2] += dy;
	ob->_22[5] = ob->_22[0] >> 8;
	ob->_30[0] = ob->_22[2] >> 8;
}'''

def build():
    out_funcs, casts, gdecl, conflicts, cache, off_set = main()
    bodies = {}
    protos = {}
    for addr, final, text in out_funcs:
        bodies[final] = text
    bodies["MoveObjHoriz"] = OLD_FUNCS
    bodies["MoveObjVert"] = OLD_V
    # header
    H = ['/* k4_m6.h -- shared header for K4_MOD06.C (generated by tools/assemble_mod6.py) */',
         '#include <dos.h>', '#include <stdlib.h>', '',
         'typedef unsigned char byte;', 'typedef unsigned word;', '',
         'struct objtype_s;', '',
         'typedef struct statetype_s {',
         '\tint\t_00;\t\t/* 0x00 */', '\tint\t_02;\t\t/* 0x02 */',
         '\tword\t_04;\t\t/* 0x04 */', '\tint\t_06;\t\t/* 0x06 */',
         '\tint\t_08;\t\t/* 0x08 */', '\tint\t_0a;\t\t/* 0x0a */',
         '\tint\t_0c;\t\t/* 0x0c */', '\tint\t_0e;\t\t/* 0x0e */',
         '\tvoid\t(far *_10)();\t/* 0x10 think (far, 4 bytes) */',
         '\tword\t_14[4];\t/* 0x14..0x1b */',
         '\tstruct statetype_s *_1c;\t/* 0x1c next state */',
         '} statetype;', '',
         'typedef struct { word _pad[4]; int _08; int _0a; int _0c; int _0e; } spritetab;', '',
         'typedef struct objtype_s {',
         '\tword\t_00[2];\t\t/* 0x00..0x03 */', '\tint\t_04;\t\t/* 0x04 */',
         '\tword\t_06;\t\t/* 0x06 */', '\tint\t_08;\t\t/* 0x08 */',
         '\tint\ty;\t\t/* 0x0a */', '\tint\tx;\t\t/* 0x0c */',
         '\tint\t_0e;\t\t/* 0x0e state/dir */', '\tword\t_10;\t\t/* 0x10 */',
         '\tint\t_12;\t\t/* 0x12 */', '\tword\t_14;\t\t/* 0x14 */',
         '\tint\txmove;\t\t/* 0x16 */', '\tint\tymove;\t\t/* 0x18 */',
         '\tword\t_1a;\t\t/* 0x1a */', '\tstatetype *_1c;\t\t/* 0x1c (EAC8 had int) */',
         '\tint\t_1e;\t\t/* 0x1e */', '\tint\t_20;\t\t/* 0x20 */',
         '\tword\t_22[7];\t\t/* 0x22..0x2f */', '\tword\t_30[3];\t\t/* 0x30..0x35 */',
         '\tint\t_36;\t\t/* 0x36 */', '\tint\t_38;\t\t/* 0x38 */',
         '\tword\t_3a;\t\t/* 0x3a */', '\tint\t_3c;\t\t/* 0x3c */',
         '\tint\t_3e;\t\t/* 0x3e */', '\tint\t_40;\t\t/* 0x40 */',
         '\tword\t_42[2];\t\t/* 0x42..0x45 */', '\tvoid\t*_46;\t\t/* 0x46 */',
         '\tstruct objtype_s *_48;\t/* 0x48 next object (sizeof 0x4a) */',
         '} objtype;', '', '/* globals */']
    used = set()
    for _, t in bodies.items(): used |= set(re.findall(r'\bg_[0-9a-f]{4}\b', t))
    gl = ['g_slope', 'g_rowoff']
    decls = []
    for g in sorted(set(gdecl)):
        t = gdecl[g]
        m = re.match(r'^(.*?)(\[.*\])$', t)
        if m: decls.append("extern %s %s%s;" % (m.group(1), g, m.group(2)))
        else: decls.append("extern %s %s;" % (t, g))
    H += decls
    H += ['', '/* cross-module far prototypes */',
          'extern void far RF_PlaceSprite(void **user, unsigned gx, unsigned gy, unsigned chunk, int draw, int prio);',
          'extern void far mod16_1629(void *user, int, int, int, int, int);',
          'extern int  far mod21_0038(void);',
          'extern void far mod1_0223(char *s);',
          'extern void far mod7_13E9(void);',
          'extern void far mod4_1E7D(objtype *ob);',
          'extern void far mod8_0D45(int a);', '',
          '/* same-module forward prototypes */']
    for addr, spec, final in ORDER:
        t = bodies[final]
        sig = t.split("\n")[0].strip().rstrip("{ ").strip()
        H.append(sig + ";")
    H.append("")
    C = ['/* K4_MOD06.C -- Keen 4 module 6 (object movement / clipping, image 0xA335..0xBD7E).',
         ' * Assembled from 39 drafts by tools/assemble_mod6.py. */',
         '#include "k4_m6.h"', '']
    keys = collections.OrderedDict()
    for addr, spec, final in ORDER:
        C.append("/* ---- @%s %s ---- */" % (addr, final))
        C.append(bodies[final].rstrip())
        C.append("")
    return "\n".join(H), "\n".join(C) + "\n", casts, conflicts, off_set

if __name__ == "__main__":
    h, c, casts, conflicts, off_set = build()
    c = render(c, off_set, None)
    open("src/k4_m6.h", "w").write(h)
    open("src/K4_MOD06.C", "w").write(c)
    json.dump(casts, open("/private/tmp/claude-501/s/080450402762/scratchpad/casts.json", "w"))
    for g, v in sorted(conflicts.items()): print("CONFLICT", g, dict(v))
    print("casts:", len(casts), "done")
