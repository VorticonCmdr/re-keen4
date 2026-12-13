#!/usr/bin/env python3
"""Generate FARSTR.OBJ: the game far strings (story + level names + entry texts), one
paragraph-aligned FAR_DATA segment per string, extracted byte-exact from work/keen4.bin.

Why one-segment-per-string (not plain C `char far x[]` arrays): bcc combines a module's far
arrays into ONE segment, and TLINK does NOT normalize far-pointer offsets (proven: a combined
table links to SEG:0000 SEG:0010 SEG:0020, not SEG:0 (SEG+1):0 ...). The image stores every
g_18f4/g_1958 table entry as paragraph:0000 (offset 0, segment incrementing), which requires
each string to be its OWN paragraph-aligned segment (base = its paragraph, offset 0). This OBJ
produces exactly that; the g_18f4/g_1958 tables then reference these publics and TLINK resolves
each to its_segment:0 -> byte-exact. See memory far-ptr-no-normalize.

Layout (far linear region base 0x1F210):
  story block @ far 0x110 (paragraph 0x1F32)  -- read by K4_MOD02 BuildStoryPage
  19 level names @ far 0x310.. (paras 0x1F52..0x1F6B) -- g_18f4[] table
  19 entry texts @ far 0x4C0.. (paras 0x1F6D..0x1FA2) -- g_1958[] table
The per-string spans are auto-derived by scanning null-terminated strings on paragraph
boundaries, so the segment lengths (incl. the image's zero padding) are exact.

Linked FIRST (right after C0M.OBJ) so its FAR_DATA segments are the first named-far segments,
landing the story block at far 0x110 and the rest contiguously up to 0x850 (K4_MOD09 end-text).
"""
import os
import struct

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.dirname(HERE)
IMG = os.path.join(ROOT, 'work', 'keen4.bin')
BUILD = os.path.join(ROOT, 'build')
FAR = 0x1F210          # far region linear base
START = 0x110          # story block (relative to FAR)
END = 0x950            # through the 4 K4_MOD09 end-text blocks (0x850..0x950)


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


def derive_layout(img):
    """Return [(symbol, far_off, span)] for story + level names + entry texts."""
    items = []
    pos = START
    idx_story_done = False
    nlevel = 0
    nentry = 0
    while pos < END:
        # null terminator of the string starting at pos
        end = img.index(b'\x00', FAR + pos) - FAR
        # next string begins at the next paragraph boundary with a nonzero byte
        nxt = ((end // 16) + 1) * 16
        while nxt < END and img[FAR + nxt] == 0:
            nxt += 16
        span = nxt - pos
        para = 0x1F21 + (pos >> 4)
        if pos >= 0x850:
            # the 4 K4_MOD09 end-text blocks: name by paragraph (g_1fa6/g_1fac/g_1fb1/g_1fb3)
            # so K4_MOD09 code can extern them; each its own paragraph segment.
            sym = '_g_%04x' % para
        elif not idx_story_done:
            sym = '_ck4_story'
            idx_story_done = True
        elif pos < 0x4C0:
            sym = '_ck4_lvlname%d' % nlevel
            nlevel += 1
        else:
            sym = '_ck4_entrytext%d' % nentry
            nentry += 1
        items.append((sym, pos, span))
        pos = nxt
    return items


def emit(items, img):
    out = bytearray()
    out += rec(0x80, bytes([len('FARSTR.C')]) + b'FARSTR.C')              # THEADR
    # LNAMES: ['', 'FAR_DATA', <segname per string>...]
    segnames = [sym.lstrip('_').upper() + '_FS' for sym, _, _ in items]
    out += lnames([''] + ['FAR_DATA'] + segnames)                        # class at index 2
    # SEGDEF per string: paragraph-aligned public, unique name (index 3,4,...), class index 2
    for i, (sym, off, span) in enumerate(items):
        out += segdef(0x68, span, 3 + i, 2, 0)
    # PUBDEF per string: no group (0) -> frame = segment, symbol at offset 0
    for i, (sym, off, span) in enumerate(items):
        out += pubdef(0, 1 + i, [(sym, 0)])
    # LEDATA per string (byte-exact bytes incl. trailing zero padding)
    for i, (sym, off, span) in enumerate(items):
        data = img[FAR + off:FAR + off + span]
        for c in range(0, len(data), 1024):
            out += ledata(1 + i, c, data[c:c + 1024])
    out += rec(0x8A, bytes([0]))                                          # MODEND
    return bytes(out)


def main():
    img = open(IMG, 'rb').read()
    items = derive_layout(img)
    data = emit(items, img)
    open(os.path.join(BUILD, 'FARSTR.OBJ'), 'wb').write(data)
    total = sum(span for _, _, span in items)
    print('wrote build/FARSTR.OBJ  %d strings, %d bytes (far 0x%X..0x%X), %d OBJ bytes'
          % (len(items), total, START, START + total, len(data)))
    for sym, off, span in items:
        para = 0x1F21 + (off >> 4)
        print('  %-18s para 0x%04X far 0x%03X span 0x%02X: %r'
              % (sym, para, off, span, img[FAR + off:FAR + off + min(span, 24)].split(b'\x00')[0].decode('latin1')))


if __name__ == '__main__':
    main()
