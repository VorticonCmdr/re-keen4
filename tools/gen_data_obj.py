#!/usr/bin/env python3
"""Generate build/K4_DATA.OBJ -- the game-module (7-12) DGROUP initialized-data block.

The game actor modules keep their statetype/objtype tables and most near data in DGROUP
_DATA, but the reconstruction never wrote those tables as C, so modules 7-12 emit almost no
_DATA and that ~12.6 KB slice of DGROUP (0x90C..0x3A52) is missing -- which also mislocates
every later (engine) module's data. This tool emits ONE _DATA segment holding the exact
image bytes for that slice, linked right after module 6, so the slice is byte-exact and the
engine data downstream lands at its true offset.

Phase A: LEDATA + DGROUP PUBDEFs. Every non-reloc byte (incl. pointer OFFSET words) is
byte-exact; the far-pointer SEGMENT words carry their stored image bytes.

Phase B (this version): base (segment) FIXUPPs at each far-pointer SEGMENT word in the slice
so TLINK emits the matching MZ relocation. The slice holds 847 far pointers -- actor
state-table think/react code pointers (into K4_MOD06..12 _TEXT) and gametext pointers (into
the ck4_lvlname*/ck4_entrytext* far-string segments). The original EXE's relocation table
(work/KEEN4U.EXE) lists exactly which slots are relocated; keen4.bin holds each slot's stored
SEGMENT word, which identifies the target segment (FRAME_SYM below -- frozen because code and
far-string layout is byte-exact). Each fixup is LOC=base(2), M=1 (segment-relative),
frame=F5 (frame = target's segment), target=T2 (an external public in that segment, no target
displacement) so the written segment word equals the target segment's load paragraph and TLINK
records the reloc. The offset word (the preceding 2 bytes, already byte-exact in the LEDATA)
is left untouched. Set GEN_DATA_FIXUPS=0 to fall back to Phase A (no fixups).

The 4 near string literals modules 7/8 do emit (mod7 ""@0x1424, mod8 "99"@0x1846/0x1849,
"SpawnShot: Bad dir!"@0x184c) must be externed in those sources so they do not double-define;
this tool's PUBDEFs then supply them.
"""
import os
import struct
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.dirname(HERE)

IMG = os.path.join(ROOT, 'work', 'keen4.bin')
REF = os.path.join(ROOT, 'work', 'KEEN4U.EXE')
OUT = os.path.join(ROOT, 'build', 'K4_DATA.OBJ')
DG_LINEAR = 0x2F350
REGION = (0x90C, 0x3A52)          # [start, end) DGROUP offsets owned by game modules 7-12

# Named near-data symbols that fall in the slice (undefined refs from the game modules, plus
# the 4 string literals externed out of modules 7/8). Each symbol's name encodes its DGROUP
# offset: g_<hex>. Keep sorted; used to emit DGROUP PUBDEFs so TLINK resolves those refs.
SYM_OFFSETS = [
    0x98C, 0x98E, 0x11A2, 0x13BE, 0x13D0, 0x13D4, 0x13DC, 0x13F4, 0x140C, 0x1424,
    0x1446, 0x15BE, 0x15CE, 0x15D6, 0x15E6, 0x1846, 0x1849, 0x184C, 0x1860, 0x18AA,
    0x18F4, 0x194A, 0x1958, 0x19D2, 0x19D4, 0x19DC, 0x1BB5, 0x1BCD, 0x1BDB, 0x1D43,
    0x1DA7, 0x1F28, 0x1FA0, 0x2A88,
]

# Phase B: map each far-pointer SEGMENT word (stored in keen4.bin at the reloc slot) to a
# representative PUBLIC symbol in that segment. Frozen -- derived once from a byte-exact build's
# KEEN4.MAP (tools/_gen_frame_sym helper); valid because code + far-string layout never changes.
# frame paragraph -> external public name (with leading '_' as the OBJ emits it).
FRAME_SYM = {
    0x0A33: '_MoveObjHoriz',   # K4_MOD06_TEXT
    0x0BD7: '_F_BD7E',         # K4_MOD07_TEXT
    0x0DE5: '_F_DE5B',         # K4_MOD08_TEXT
    0x0EE5: '_F_EE55',         # K4_MOD09_TEXT
    0x0FFD: '_Func0FFD6',      # K4_MOD10_TEXT
    0x10D5: '_Func10D58',      # K4_MOD11_TEXT
    0x11F8: '_Func11F80',      # K4_MOD12_TEXT
    0x1F52: '_ck4_lvlname0', 0x1F53: '_ck4_lvlname1', 0x1F54: '_ck4_lvlname2',
    0x1F55: '_ck4_lvlname3', 0x1F57: '_ck4_lvlname4', 0x1F59: '_ck4_lvlname5',
    0x1F5A: '_ck4_lvlname6', 0x1F5B: '_ck4_lvlname7', 0x1F5C: '_ck4_lvlname8',
    0x1F5D: '_ck4_lvlname9', 0x1F5E: '_ck4_lvlname10', 0x1F5F: '_ck4_lvlname11',
    0x1F61: '_ck4_lvlname12', 0x1F63: '_ck4_lvlname13', 0x1F66: '_ck4_lvlname14',
    0x1F68: '_ck4_lvlname15', 0x1F69: '_ck4_lvlname16', 0x1F6A: '_ck4_lvlname17',
    0x1F6B: '_ck4_lvlname18',
    0x1F6D: '_ck4_entrytext0', 0x1F6F: '_ck4_entrytext1', 0x1F72: '_ck4_entrytext2',
    0x1F74: '_ck4_entrytext3', 0x1F77: '_ck4_entrytext4', 0x1F7B: '_ck4_entrytext5',
    0x1F7E: '_ck4_entrytext6', 0x1F81: '_ck4_entrytext7', 0x1F83: '_ck4_entrytext8',
    0x1F86: '_ck4_entrytext9', 0x1F88: '_ck4_entrytext10', 0x1F8B: '_ck4_entrytext11',
    0x1F8E: '_ck4_entrytext12', 0x1F91: '_ck4_entrytext13', 0x1F95: '_ck4_entrytext14',
    0x1F99: '_ck4_entrytext15', 0x1F9C: '_ck4_entrytext16', 0x1F9F: '_ck4_entrytext17',
    0x1FA2: '_ck4_entrytext18',
}


def rec(t, body):
    r = bytearray([t]) + struct.pack('<H', len(body) + 1) + bytes(body)
    r.append((-sum(r)) & 0xFF)
    return bytes(r)


def lnames(names):
    b = bytearray()
    for n in names:
        e = n.encode('latin1')
        b.append(len(e))
        b += e
    return rec(0x96, b)


def segdef(acbp, length, segname_i, class_i, ovl_i):
    return rec(0x98, bytes([acbp]) + struct.pack('<H', length) + bytes([segname_i, class_i, ovl_i]))


def grpdef(grpname_i, seg_indices):
    b = bytearray([grpname_i])
    for si in seg_indices:
        b += bytes([0xFF, si])        # 0xFF = "segment index" group component
    return rec(0x9A, b)


def extdef(names):
    b = bytearray()
    for n in names:
        e = n.encode('latin1')
        b.append(len(e)); b += e
        b.append(0)                   # type index
    return rec(0x8C, b)


def pubdef(group_i, seg_i, pubs):
    b = bytearray([group_i, seg_i])
    for nm, off in pubs:
        e = nm.encode('latin1')
        b.append(len(e)); b += e
        b += struct.pack('<H', off)
        b.append(0)                   # type index
    return rec(0x90, b)


def ledata(seg_i, off, data):
    return rec(0xA0, bytes([seg_i]) + struct.pack('<H', off) + bytes(data))


def omf_index(v):
    return bytes([v]) if v < 0x80 else bytes([0x80 | (v >> 8), v & 0xFF])


def fixupp(fixups):
    """fixups: list of (data_record_offset, external_index). Emit base (segment) fixups,
    M=1 (segment-relative), frame=F5 (frame=target), target=T2 (external, no displacement)."""
    b = bytearray()
    for off, ext in fixups:
        # LOCAT: byte0 = 1 M LLLL oo  (1=fixup, M=1 seg-rel, LLLL=2 base, oo=hi 2 bits of off)
        b.append(0x80 | (1 << 6) | (2 << 2) | ((off >> 8) & 0x03))
        b.append(off & 0xFF)
        b.append(0x56)                # FIXDAT: F=0 frame=5(F5) T=0 P=1 targt=2(ext)
        b += omf_index(ext)           # target external index (no target displacement, P=1)
    return rec(0x9C, b)


def ref_relocs():
    exe = open(REF, 'rb').read()
    h = struct.unpack_from('<14H', exe, 0)
    return set(s * 16 + o for o, s in
               (struct.unpack_from('<HH', exe, h[12] + 4 * i) for i in range(h[3])))


def main():
    img = open(IMG, 'rb').read()
    start, end = REGION
    data = bytearray(img[DG_LINEAR + start: DG_LINEAR + end])
    syms = [(off, 'g_%x' % off) for off in SYM_OFFSETS]

    do_fix = os.environ.get('GEN_DATA_FIXUPS', '1') == '1' and os.path.exists(REF)

    # Phase B: collect the reloc slots that fall in this slice, with target external index.
    ext_names = []          # ordered unique external names -> index = position+1
    ext_idx = {}
    slot_fix = []           # (slice_offset, external_index)
    if do_fix:
        relocs = ref_relocs()
        for r in sorted(relocs):
            off = r - DG_LINEAR
            if not (start <= off < end):
                continue
            seg = struct.unpack_from('<H', img, r)[0]   # stored far-ptr SEGMENT word
            name = FRAME_SYM.get(seg)
            if name is None:
                sys.stderr.write('gen_data_obj: no FRAME_SYM for seg %04X at %05X\n' % (seg, r))
                continue
            if name not in ext_idx:
                ext_idx[name] = len(ext_names) + 1
                ext_names.append(name)
            slot = off - start
            slot_fix.append((slot, ext_idx[name]))          # offset relative to _DATA start
            data[slot] = 0; data[slot + 1] = 0              # zero the segment word; the base
                                                            # fixup adds the frame paragraph in

    # Chunk the LEDATA so no fixup's 2-byte segment word straddles a chunk boundary.
    CHUNK = 1024
    bounds = [0]
    fixset = set(o for o, _ in slot_fix)
    while bounds[-1] < len(data):
        nb = min(bounds[-1] + CHUNK, len(data))
        # if a reloc word starts at nb-1 it would straddle; pull the boundary back by 1
        while nb - 1 in fixset and nb - 1 > bounds[-1]:
            nb -= 1
        bounds.append(nb)

    out = bytearray()
    out += rec(0x80, bytes([len('k4_data.c')]) + b'k4_data.c')          # THEADR
    # LNAMES: 1='' 2='_DATA' 3='DATA' 4='DGROUP'
    out += lnames(['', '_DATA', 'DATA', 'DGROUP'])
    # one SEGDEF: _DATA, word-aligned public (acbp 0x48), like the real modules' _DATA
    out += segdef(0x48, len(data), 2, 3, 1)
    # GRPDEF DGROUP (name idx 4) containing SEGDEF #1 (_DATA)
    out += grpdef(4, [1])
    # EXTDEF: the representative publics the fixups target (indices 1..N, in ext_names order)
    if ext_names:
        for i in range(0, len(ext_names), 50):
            out += extdef(ext_names[i:i + 50])
    # PUBDEFs: group 1 (DGROUP), seg 1 (_DATA); offset relative to segment start
    pubs = [('_' + nm, off - start) for off, nm in syms]
    for i in range(0, len(pubs), 40):
        out += pubdef(1, 1, pubs[i:i + 40])
    # LEDATA chunks, each immediately followed by the FIXUPP that targets it
    for ci in range(len(bounds) - 1):
        lo, hi = bounds[ci], bounds[ci + 1]
        out += ledata(1, lo, data[lo:hi])
        chunk_fix = [(o - lo, ext) for o, ext in slot_fix if lo <= o < hi]
        # one FIXUPP record can hold many fixups; split to keep the record body modest
        for i in range(0, len(chunk_fix), 120):
            out += fixupp(chunk_fix[i:i + 120])
    out += rec(0x8A, bytes([0]))                                        # MODEND

    open(OUT, 'wb').write(out)
    print('wrote %s  (_DATA %d bytes, %d publics, %d fixups -> %d externals)'
          % (OUT, len(data), len(pubs), len(slot_fix), len(ext_names)))


if __name__ == '__main__':
    main()
