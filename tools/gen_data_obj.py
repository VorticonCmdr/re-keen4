#!/usr/bin/env python3
"""Generate build/K4_DATA.OBJ -- the game-module (7-12) DGROUP initialized-data block.

The game actor modules keep their statetype/objtype tables and most near data in DGROUP
_DATA, but the reconstruction never wrote those tables as C, so modules 7-12 emit almost no
_DATA and that ~12.6 KB slice of DGROUP (0x90C..0x3A52) is missing -- which also mislocates
every later (engine) module's data. This tool emits ONE _DATA segment holding the exact
image bytes for that slice, linked right after module 6, so the slice is byte-exact and the
engine data downstream lands at its true offset.

Phase A (this version): LEDATA + DGROUP PUBDEFs, NO FIXUPP. Every non-reloc byte (incl.
pointer OFFSET words) is byte-exact; the far-pointer SEGMENT words carry their stored image
bytes but are not yet relocations, so tools/verify.py's reloc-set check is still pending
(Phase B adds a segment-only BASE fixup at each reloc slot). ddiff (which masks reloc slots)
should already report DIFFS=0 for the slice.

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


def main():
    img = open(IMG, 'rb').read()
    start, end = REGION
    data = img[DG_LINEAR + start: DG_LINEAR + end]
    syms = [(off, 'g_%x' % off) for off in SYM_OFFSETS]

    out = bytearray()
    out += rec(0x80, bytes([len('k4_data.c')]) + b'k4_data.c')          # THEADR
    # LNAMES: 1='' 2='_DATA' 3='DATA' 4='DGROUP'
    out += lnames(['', '_DATA', 'DATA', 'DGROUP'])
    # one SEGDEF: _DATA, word-aligned public (acbp 0x48), like the real modules' _DATA
    out += segdef(0x48, len(data), 2, 3, 1)
    # GRPDEF DGROUP (name idx 4) containing SEGDEF #1 (_DATA)
    out += grpdef(4, [1])
    # PUBDEFs: group 1 (DGROUP), seg 1 (_DATA); offset relative to segment start
    pubs = [('_' + nm, off - start) for off, nm in syms]
    for i in range(0, len(pubs), 40):
        out += pubdef(1, 1, pubs[i:i + 40])
    # LEDATA in <=1024 byte chunks
    for off in range(0, len(data), 1024):
        out += ledata(1, off, data[off:off + 1024])
    out += rec(0x8A, bytes([0]))                                        # MODEND

    open(OUT, 'wb').write(out)
    print('wrote %s  (_DATA %d bytes, %d publics)' % (OUT, len(data), len(pubs)))


if __name__ == '__main__':
    main()
