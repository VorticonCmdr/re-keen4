#!/usr/bin/env python3
"""Check a rebuilt KEEN4.EXE against the original (phase 7).

Usage: verify.py BUILT.EXE [--ref work/KEEN4U.EXE] [--packed game/KEEN4.EXE]

Steps:
  1. Compare the load image with the unpacked reference, byte for byte.
     Differences are listed as ranges, with the module they fall in.
  2. Compare the header values that survive LZEXE: entry point, stack,
     min/max allocation, and the set of relocations (as linear addresses;
     LZEXE sorts them, so the original order cannot be checked).
  3. Pack the build with tools/lzexe91.py and compare with the shipped file.

Exit status 0 only if all three agree.
"""
import hashlib
import os
import struct
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import lzexe91  # noqa: E402

ROOT = os.path.dirname(HERE)

# Module starts from docs/binary-map.md (linear image addresses).
MODULES = [
    (0x00000, 'module 0 (_TEXT: startup + runtime)'),
    (0x03D60, 'module 1'), (0x04461, 'module 2'), (0x061B6, 'module 3'),
    (0x07159, 'module 4'), (0x096CC, 'module 5'), (0x0A335, 'module 6'),
    (0x0BD7E, 'module 7'), (0x0DE5B, 'module 8'), (0x0EE55, 'module 9'),
    (0x0FFD6, 'module 10'), (0x10D58, 'module 11'), (0x11F80, 'module 12'),
    (0x12FC1, 'module 13 (cache)'), (0x14B4D, 'module 14 (input)'),
    (0x15B2F, 'module 15 (memory)'), (0x16A98, 'module 16 (refresh)'),
    (0x1879D, 'module 17 (refresh asm)'), (0x18C82, 'module 18 (sound)'),
    (0x19852, 'module 19 (user 1)'), (0x1ADAB, 'module 20 (user 2)'),
    (0x1D52E, 'module 21 (user asm)'), (0x1D573, 'module 22 (video)'),
    (0x1E584, 'module 23 (video asm)'), (0x1F210, 'far data'),
    (0x2F350, 'DGROUP initialized data'), (0x36830, 'DGROUP BSS'),
    (0x3DC20, 'stack'),
]


def where(addr):
    name = MODULES[0][1]
    for start, n in MODULES:
        if addr >= start:
            name = n
    return name


def parse(exe):
    h = struct.unpack_from('<14H', exe, 0)
    hdr = h[4] * 16
    size = (h[2] - 1) * 512 + (h[1] or 512)
    rel = sorted(s * 16 + o for o, s in
                 (struct.unpack_from('<HH', exe, h[12] + 4 * i) for i in range(h[3])))
    return dict(h=h, image=exe[hdr:size], relocs=rel, cs_ip=(h[11], h[10]),
                ss_sp=(h[7], h[8]), minalloc=h[5], maxalloc=h[6])


def ranges(a, b):
    out = []
    n = max(len(a), len(b))
    i = 0
    while i < n:
        if i < len(a) and i < len(b) and a[i] == b[i]:
            i += 1
            continue
        j = i
        while j < n and not (j < len(a) and j < len(b) and a[j] == b[j]):
            j += 1
        out.append((i, j))
        i = j
    return out


def main(argv):
    args = argv[1:]
    ref = os.path.join(ROOT, 'work', 'KEEN4U.EXE')
    packed = os.path.join(ROOT, 'game', 'KEEN4.EXE')
    if '--ref' in args:
        k = args.index('--ref')
        ref = args[k + 1]
        del args[k:k + 2]
    if '--packed' in args:
        k = args.index('--packed')
        packed = args[k + 1]
        del args[k:k + 2]
    if len(args) != 1:
        sys.exit(__doc__)
    built_raw = open(args[0], 'rb').read()
    built = parse(built_raw)
    want = parse(open(ref, 'rb').read())
    ok = True

    # 1. image
    diffs = ranges(built['image'], want['image'])
    if not diffs:
        print(f"image:    identical ({len(want['image'])} bytes)")
    else:
        ok = False
        total = sum(b - a for a, b in diffs)
        print(f"image:    {len(diffs)} differing ranges, {total} bytes "
              f"(built {len(built['image'])}, original {len(want['image'])} bytes)")
        per = {}
        for a, b in diffs:
            per.setdefault(where(a), []).append((a, b))
        for name, rs in per.items():
            show = ', '.join(f'{a:05X}-{b:05X}' for a, b in rs[:6])
            more = f' (+{len(rs) - 6} more)' if len(rs) > 6 else ''
            print(f'          {name}: {sum(b - a for a, b in rs)} bytes in {len(rs)} ranges: {show}{more}')

    # 2. header values
    for key, fmt in (('cs_ip', 'CS:IP'), ('ss_sp', 'SS:SP')):
        b, w = built[key], want[key]
        good = b == w
        ok &= good
        print(f'{fmt + ":":9} {b[0]:04X}:{b[1]:04X}' + ('' if good else f'  (original {w[0]:04X}:{w[1]:04X})'))
    for key in ('minalloc', 'maxalloc'):
        good = built[key] == want[key]
        ok &= good
        print(f'{key + ":":9} {built[key]:#06x}' + ('' if good else f"  (original {want[key]:#06x})"))
    rb, rw = set(built['relocs']), set(want['relocs'])
    if rb == rw:
        print(f'relocs:   same {len(rw)} targets')
    else:
        ok = False
        print(f'relocs:   {len(rb - rw)} extra, {len(rw - rb)} missing')
        for r in sorted(rb ^ rw)[:8]:
            print(f"          {'extra  ' if r in rb else 'missing'} {r:05X}  {where(r)}")

    # 3. packed file
    try:
        repacked = lzexe91.pack(built_raw)
    except ValueError as e:
        repacked = b''
        print(f'packed:   cannot pack: {e}')
    shipped = open(packed, 'rb').read()
    if repacked == shipped:
        print(f'packed:   identical to {os.path.relpath(packed)} '
              f'(SHA-256 {hashlib.sha256(shipped).hexdigest()[:16]}...)')
    else:
        ok = False
        print(f'packed:   differs from {os.path.relpath(packed)}')

    print('RESULT:   ' + ('MATCH' if ok else 'DIFFERENT'))
    sys.exit(0 if ok else 1)


if __name__ == '__main__':
    main(sys.argv)
