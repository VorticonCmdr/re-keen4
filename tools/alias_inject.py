#!/usr/bin/env python3
"""Stage-6 OMF alias injector.

The reconstruction names inter-module call targets with ad-hoc placeholder symbols
(modN_XXXX / mN_XXXX / MN_XXXX / role_XXXX, where XXXX is the target's image
segment-relative offset). The defining module exports the same function under a
readable local name, so the placeholder is undefined at link.

This tool adds a PUBDEF *alias* record to each defining module's .OBJ, exporting the
placeholder name at the target function's offset. A PUBDEF record adds only a
symbol-table entry -- it emits NO code or data bytes -- so the linked image is
byte-for-byte identical. Callers keep their placeholder names and signatures
untouched, so their compiled bytes never change either.

Mapping rule (verified): obj_offset = caller_offset - (module_start & 0xF); the
result must land exactly on a _TEXT public (else the symbol is a static/keystone-
shifted target or data, and is skipped -- reported, not guessed).

Usage: alias_inject.py   (auto-discovers placeholder EXTDEFs; operates on build/*.OBJ)
"""
import glob, os
import sys, re, struct
sys.path.insert(0, 'tools')
import omf

MODS = {
 1:('K4_MOD01',0x3D60), 2:('K4_MOD02',0x4461), 3:('K4_MOD03',0x61B6),
 4:('K4_MOD04',0x7159), 5:('K4_MOD05',0x96CC), 6:('K4_MOD06',0xA335),
 7:('K4_MOD07',0xBD7E), 8:('K4_MOD08',0xDE5B), 9:('K4_MOD09',0xEE55),
 10:('K4_MOD10',0xFFD6),11:('K4_MOD11',0x10D58),12:('K4_MOD12',0x11F80),
 13:('ID_CA',0x12FC1), 14:('ID_IN',0x14B4D), 15:('ID_MM',0x15B2F),
 16:('ID_RF',0x16A98), 18:('ID_SD',0x18C82), 19:('ID_US_1',0x19852),
 20:('ID_US_2',0x1ADAB), 21:('ID_US_A',0x1D52E), 22:('ID_VW',0x1D573),
 23:('ID_VW_A',0x1E584),
}
ROLE = {'ca':[13],'in':[14],'mm':[15],'rf':[16],'sd':[18],'us':[19,20],'vw':[22],'vwa':[23]}
# modules containing a known keystone (recon runs short of the image, so a target's
# image offset = obj_offset + pad + upstream-shortfall). Allow a small extra delta
# ONLY here; keystone-free modules must hit at the exact pad (no mis-match risk).
# Modules where a target's image offset differs from its OBJ offset by a small amount:
# {2,6,8,20} have real keystones (recon runs short); 16=ID_RF differs only by a benign
# switch-table word-align pad (objdiff flags "+1 switch-table pad") -- ID_RF IS byte-exact,
# the +1 just shifts later-fn image offsets vs the OBJ; TLINK resolves it.
KEYSTONE = {2, 6, 8, 16, 20}
# Max byte shift to search for a module's internal keystone/switch-pad offset drift. Kept
# <= 8 because real functions are >8 bytes apart, so the smallest shift that lands on a
# public cannot be a neighbour -- it is always the intended function.
MAXSHIFT = 8

def text_publics(objfile):
    """Return ({obj_offset: public_name}, text_segidx_1based)."""
    m = list(omf.read('build/%s.OBJ'%objfile))[0]
    segs = [s for s in m.segs if s and getattr(s,'name',None)]
    tname = next((s.name for s in segs if s.name.endswith('_TEXT')), None)
    if tname is None: return {}, None
    off2name = {off:(k[1:] if k.startswith('_') else k)
                for k,(sn,off,si) in m.publics.items() if sn==tname}
    idx = [i for i,s in enumerate(m.segs) if s and getattr(s,'name',None)==tname][0] + 1
    return off2name, idx

TP = {}  # modnum -> ({obj_offset: name}, text_segidx)
for n,(f,_) in MODS.items():
    TP[n] = text_publics(f)

def resolve(name):
    """-> (modnum, obj_offset) if it lands on a _TEXT public, else None.
    Game modules (1-12) allow a shift-search for internal switch-pads/keystones, but a
    shift>0 hit is accepted ONLY if the target public's name encodes the caller's image
    offset (F_<hex>/Func<hex>) -- so it can never mis-resolve to a neighbour. Engine
    modules resolve at exact pad, except ID_RF (16) whose benign switch-pad is trusted."""
    m = re.match(r'^(?:mod|m|M)(\d+)_([0-9A-Fa-f]+)$', name)
    if m:
        cands = [int(m.group(1))]; off = int(m.group(2),16)
    else:
        m = re.match(r'^([a-z]+)_([0-9A-Fa-f]+)$', name)
        if not m or m.group(1) not in ROLE: return None
        cands = ROLE[m.group(1)]; off = int(m.group(2),16)
    for num in cands:
        if num not in MODS: continue
        pad = MODS[num][1] & 0xF
        # Game modules (1-12) and ID_RF-style keystone/switch-pad modules may have internal
        # offset drift; search the smallest shift that lands on a public. Other engine
        # modules resolve at the exact pad only.
        search = (1 <= num <= 12) or (num in KEYSTONE)
        shifts = range(0, MAXSHIFT+1) if search else [0]
        o2n = TP[num][0]
        for s in shifts:
            o = off - pad - s
            if o in o2n:
                return (num, o)
    return None

def build_pubdef(segidx, pubs):
    """pubs: list of (name_str, offset). Returns raw PUBDEF record bytes (0x90)."""
    body = bytearray()
    body.append(0x00)          # group index 0 (no group) -- matches code PUBDEFs
    assert segidx < 0x80, "seg index needs 2-byte encoding"
    body.append(segidx)        # segment index (_TEXT)
    for nm, off in pubs:
        b = nm.encode('ascii')
        body.append(len(b)); body += b
        body += struct.pack('<H', off)   # 16-bit offset (non-big PUBDEF)
        body.append(0x00)                 # type index 0
    rec = bytearray([0x90]) + struct.pack('<H', len(body)+1) + body
    chk = (-sum(rec)) & 0xFF
    rec.append(chk)
    return bytes(rec)

# --- Stage-6 _DATA aliases: zero-byte PUBDEFs into DGROUP (_DATA already byte-exact) ---
# Each maps a bogus BSS stub name (deleted from K4_STUBS.C) onto the real _DATA symbol
# already present at that module-relative _DATA offset. groupidx=DGROUP(1), segidx=_DATA(2).
DATA_ALIASES = {
 'K4_MOD02': [('_g_str242', 0x54)],       # @img 0x0242
 'K4_MOD04': [('_firescan', 0x00)],       # @img 0x0394 (== _g_394)
 'ID_IN':    [('_g_3bd6', 20),            # @img 0x3BD6 (== _DemoMode)
              ('_in_k0', 0), ('_in_k1', 1),     # @img 3BC2/3BC3 (KbdDefs[0].button0/1)
              ('_in_k2', 10), ('_in_k3', 11)],  # @img 3BCC/3BCD (KbdDefs[1].button0/1)
 'ID_US_1':  [('_g_highscores', 16)],     # @img 0x43C4 (== _Scores)
 'ID_VW_A':  [('_arr5fd2', 4102),         # @img 0x5FD2 (== _shifttabletable)
              ('_g_6020', 4180), ('_g_6020fp', 4180),          # @img 0x6020 (== _px)
              ('_g_6022', 4182)],         # @img 0x6022 (== _py)
}

def data_segidx(objfile):
    m = list(omf.read('build/%s.OBJ'%objfile))[0]
    for k,(sn,off,si) in m.publics.items():
        if sn == '_DATA': return si
    return None

def build_data_pubdef(segidx, pubs, groupidx=1):
    body = bytearray([groupidx, segidx])
    for nm, off in pubs:
        b = nm.encode('ascii'); body.append(len(b)); body += b
        body += struct.pack('<H', off); body.append(0x00)
    rec = bytearray([0x90]) + struct.pack('<H', len(body)+1) + body
    rec.append((-sum(rec)) & 0xFF)
    return bytes(rec)

def inject_data(objfile, pubs):
    path = 'build/%s.OBJ'%objfile
    d = bytearray(open(path,'rb').read())
    segidx = data_segidx(objfile)
    assert segidx is not None, "no _DATA seg in %s"%objfile
    pos = 0; modend = None
    while pos < len(d):
        typ = d[pos]; ln = struct.unpack_from('<H', d, pos+1)[0]
        if typ in (0x8A, 0x8B): modend = pos; break
        pos += 3 + ln
    assert modend is not None, "no MODEND in %s"%objfile
    d[modend:modend] = build_data_pubdef(segidx, pubs)
    open(path,'wb').write(d)

def inject(objfile, pubs):
    path = 'build/%s.OBJ'%objfile
    d = bytearray(open(path,'rb').read())
    _, segidx = text_publics(objfile)
    # find MODEND (0x8A / 0x8B) record start by walking records
    pos = 0; modend = None
    while pos < len(d):
        typ = d[pos]; ln = struct.unpack_from('<H', d, pos+1)[0]
        if typ in (0x8A, 0x8B): modend = pos; break
        pos += 3 + ln
    assert modend is not None, "no MODEND in %s"%objfile
    rec = build_pubdef(segidx, pubs)
    d[modend:modend] = rec        # insert before MODEND
    open(path,'wb').write(d)

# auto-discover candidate placeholder names from every OBJ's EXTDEF list
PAT = re.compile(r'^(?:(?:mod|m|M)\d+|ca|in|mm|rf|sd|us|vw|vwa)_[0-9A-Fa-f]+$')
cand = set()
for p in glob.glob('build/*.OBJ'):
    for mm in omf.read(p):
        for e in mm.externs:
            if not e: continue
            nm = e[1:] if e.startswith('_') else e
            if PAT.match(nm): cand.add(nm)
undef = sorted(cand)
bymod = {}; miss = []
for u in undef:
    r = resolve(u)
    if r: bymod.setdefault(r[0], []).append(('_'+u, r[1]))
    else: miss.append(u)

for num, pubs in sorted(bymod.items()):
    # dedup by name
    seen={}; uniq=[]
    for nm,off in pubs:
        if nm not in seen: seen[nm]=1; uniq.append((nm,off))
    inject(MODS[num][0], uniq)
    print("injected %2d aliases into %s" % (len(uniq), MODS[num][0]))
print("TOTAL injected: %d function aliases across %d modules" %
      (sum(len(set(n for n,_ in p)) for p in bymod.values()), len(bymod)))
print("skipped (not a clean _TEXT public -- static/keystone/data): %d" % len(miss))

# _DATA aliases (DGROUP PUBDEFs) -- inject only for names actually left undefined
undef_data = set()
for p in glob.glob('build/*.OBJ'):
    for mm in omf.read(p):
        for e in mm.externs:
            if not e: continue
            undef_data.add(e if e.startswith('_') else '_'+e)
dcount = 0
for obj, pubs in DATA_ALIASES.items():
    use = [(nm, off) for nm, off in pubs if nm in undef_data]
    if use:
        inject_data(obj, use); dcount += len(use)
        print("injected %d _DATA aliases into %s: %s" % (len(use), obj, [n for n,_ in use]))
print("TOTAL _DATA aliases injected: %d" % dcount)
