#!/usr/bin/env python3
"""Find library modules from an OMF .LIB inside a raw program image.

Usage: libmatch.py IMAGE LIB [LIB...] [-v]

For each module, its code segment (_TEXT or *_TEXT) is searched in the image.
Bytes that fixups will change are wildcards. A module counts as found when
every other byte matches. Prints a summary per library and, with -v, each hit.
"""
import sys
import os
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import omf


def literal(seg, i):
    """True if byte i is fixed: not a fixup, defined, and not the opcode of a
    far call the linker may rewrite."""
    if seg.mask[i] or not seg.defined[i]:
        return False
    if seg.data[i] in (0x9A, 0xEA) and seg.mask[i + 1:i + 5] == b'\1\1\1\1':
        return False
    return True


def anchor(seg):
    """Longest run of literal bytes, as (offset, bytes)."""
    best = (0, 0)
    i = 0
    n = seg.length
    while i < n:
        if not literal(seg, i):
            i += 1
            continue
        j = i
        while j < n and literal(seg, j):
            j += 1
        if j - i > best[1]:
            best = (i, j - i)
        i = j
    return best[0], bytes(seg.data[best[0]:best[0] + best[1]])


def matches(img, seg, start):
    """True if seg matches img at start. Fixup bytes are wildcards. A far call
    (9A + 4 fixup bytes) may appear as 'nop; push cs; call near' (90 0E E8 + 2)
    and a far jump (EA) as 'nop; nop; jmp near' (90 90 E9 + 2): the linker's
    far-to-near optimization for targets in the same segment."""
    for i in range(seg.length):
        if seg.mask[i] or not seg.defined[i]:
            continue
        b = seg.data[i]
        if img[start + i] == b:
            continue
        far = i + 4 < seg.length and seg.mask[i + 1:i + 5] == b'\1\1\1\1'
        if far and b == 0x9A and img[start + i:start + i + 3] == b'\x90\x0e\xe8':
            continue                       # call far -> nop; push cs; call near
        if far and b == 0xEA and img[start + i:start + i + 3] == b'\x90\x90\xe9':
            continue                       # jmp far -> nop; nop; jmp near
        return False
    return True


def find(img, seg, min_anchor=4):
    off, a = anchor(seg)
    if len(a) < min_anchor:
        return None, 'short'
    hits = []
    p = img.find(a)
    while p >= 0:
        start = p - off
        if start >= 0 and start + seg.length <= len(img):
            if matches(img, seg, start):
                hits.append(start)
        p = img.find(a, p + 1)
    return hits, None


def code_segs(m):
    return [s for s in m.segs[1:] if s.cls.upper() == 'CODE' and s.length > 0]


def main(argv):
    verbose = '-v' in argv
    args = [a for a in argv[1:] if a != '-v']
    if len(args) < 2:
        sys.exit(__doc__)
    img = open(args[0], 'rb').read()
    for lib in args[1:]:
        found = tested = short = 0
        hits_all = []
        for m in omf.read(lib):
            for s in code_segs(m):
                hits, why = find(img, s)
                if why:
                    short += 1
                    continue
                tested += 1
                if hits:
                    found += 1
                    hits_all.append((hits[0], m.name, s.length, len(hits)))
        print(f'{lib}: {found} of {tested} code segments found '
              f'({short} too short to test), {sum(h[2] for h in hits_all)} bytes')
        if verbose:
            for at, name, ln, n in sorted(hits_all):
                print(f'  {at:05X}  {ln:5}  {name}' + (f'  ({n} places)' if n > 1 else ''))


if __name__ == '__main__':
    main(sys.argv)
