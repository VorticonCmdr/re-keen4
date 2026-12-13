#!/usr/bin/env python3
"""Generate the 6 binary-asset OMF objects for the far region + the two Huffman dicts.

These are id's BINOBJ'd resource assets, extracted byte-exact from work/keen4.bin at their
image offsets and wrapped as OMF objects so TLINK places them in the standard cat3d.mak order
(right after ID_VW_A.OBJ):

  FAR_DATA (class FAR_DATA, paragraph-aligned, seg:0 referenced):
    FARDAT20.OBJ  _fardata_2032  linear 0x20320  0xFB0  (0x20320 BSAVE title screen)
    AUDIOHED.OBJ  _audiohead     linear 0x212D0  0x290  (AUDIOHEAD, 164 longs)
    EGAHEAD.OBJ   _EGAhead       linear 0x21560  0x37B0 (EGAHEAD, 4752 24-bit offsets)
    MAPHEAD.OBJ   _maphead       linear 0x24D10  0x5B70 (MAPHEAD magic+offsets + tileinfo,
                                                         fills exactly to grneeded@0x2A880)
  DGROUP _DATA (class DATA, word-aligned):
    AUDIODCT.OBJ  _audiodict     DGROUP 0x6686   0x400  (audio Huffman dictionary)
    EGADICT.OBJ   _EGAdict       DGROUP 0x6A86   0x400  (EGA Huffman dictionary)

Phase A: LEDATA + PUBDEF, NO FIXUPP (these assets contain no relocations -- they are pure
binary blobs -- so no fixups are needed; byte-exact as-is). The FAR_DATA assets land at their
exact paragraphs once the upstream module far data (ID_US_A + game far strings + ID_IN +
ID_US_2 far segments) totals 0x1110 bytes; until then they shift uniformly upstream.
"""
import os
import struct

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.dirname(HERE)
IMG = os.path.join(ROOT, 'work', 'keen4.bin')
BUILD = os.path.join(ROOT, 'build')
DG_LINEAR = 0x2F350

# name, out-file, symbol, linear-start, length, kind ('far' | 'data')
ASSETS = [
    ('fardat20.c', 'FARDAT20.OBJ', '_fardata_2032', 0x20320,          0xFB0,  'far'),
    ('audiohed.c', 'AUDIOHED.OBJ', '_audiohead',    0x212D0,          0x290,  'far'),
    ('egahead.c',  'EGAHEAD.OBJ',  '_EGAhead',      0x21560,          0x37B0, 'far'),
    ('maphead.c',  'MAPHEAD.OBJ',  '_maphead',      0x24D10,          0x5B70, 'far'),
    ('audiodct.c', 'AUDIODCT.OBJ', '_audiodict',    DG_LINEAR+0x6686, 0x400,  'data'),
    ('egadict.c',  'EGADICT.OBJ',  '_EGAdict',      DG_LINEAR+0x6A86, 0x400,  'data'),
]


def rec(t, body):
    r = bytearray([t]) + struct.pack('<H', len(body) + 1) + bytes(body)
    r.append((-sum(r)) & 0xFF)
    return bytes(r)


def lnames(names):
    b = bytearray()
    for n in names:
        e = n.encode('latin1')
        b.append(len(e)); b += e
    return rec(0x96, b)


def segdef(acbp, length, segname_i, class_i, ovl_i):
    return rec(0x98, bytes([acbp]) + struct.pack('<H', length) + bytes([segname_i, class_i, ovl_i]))


def grpdef(grpname_i, seg_indices):
    b = bytearray([grpname_i])
    for si in seg_indices:
        b += bytes([0xFF, si])
    return rec(0x9A, b)


def pubdef(group_i, seg_i, pubs):
    b = bytearray([group_i, seg_i])
    for nm, off in pubs:
        e = nm.encode('latin1')
        b.append(len(e)); b += e
        b += struct.pack('<H', off)
        b.append(0)
    return rec(0x90, b)


def ledata(seg_i, off, data):
    return rec(0xA0, bytes([seg_i]) + struct.pack('<H', off) + bytes(data))


def emit(theadr, sym, data, kind):
    out = bytearray()
    out += rec(0x80, bytes([len(theadr)]) + theadr.encode('latin1'))     # THEADR
    if kind == 'far':
        # FAR_DATA: own paragraph-aligned public segment with a UNIQUE name (NOT "FAR_DATA",
        # which would merge with c0/ID_US_A's FAR_DATA segment at 0x0 and get placed first).
        # A unique name makes TLINK keep it separate and order it by link position (after the
        # module far segments, since the asset OBJs link after ID_VW_A).
        segname = sym.lstrip('_').upper() + '_FData'
        out += lnames(['', segname, 'FAR_DATA'])
        out += segdef(0x68, len(data), 2, 3, 0)    # para(3<<5=0x60)|public(2<<2=0x08)=0x68
        out += pubdef(0, 1, [(sym, 0)])            # group 0 (no group) -> frame = segment
    else:
        # near _DATA in DGROUP
        out += lnames(['', '_DATA', 'DATA', 'DGROUP'])
        out += segdef(0x48, len(data), 2, 3, 1)    # word(2<<5=0x40)|public(0x08)=0x48
        out += grpdef(4, [1])
        out += pubdef(1, 1, [(sym, 0)])            # group 1 (DGROUP)
    for off in range(0, len(data), 1024):
        out += ledata(1, off, data[off:off + 1024])
    out += rec(0x8A, bytes([0]))                                          # MODEND
    return bytes(out)


def main():
    img = open(IMG, 'rb').read()
    for theadr, outfile, sym, start, length, kind in ASSETS:
        data = img[start:start + length]
        assert len(data) == length, '%s short: %d/%d' % (outfile, len(data), length)
        open(os.path.join(BUILD, outfile), 'wb').write(emit(theadr, sym, data, kind))
        print('wrote build/%-14s %-14s %s %6d bytes @0x%05X' % (outfile, sym, kind, length, start))


if __name__ == '__main__':
    main()
