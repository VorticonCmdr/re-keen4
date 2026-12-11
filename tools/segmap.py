#!/usr/bin/env python3
"""Map the segments of an unpacked MZ executable (Borland C++, medium model).

Usage: segmap.py UNPACKED.EXE

Uses the relocation table: every relocated word holds a segment value. Values
below DGROUP are code or far data frames, DGROUP itself comes from the
startup code (mov dx,DGROUP at offset 0). For each code frame the module start
is estimated: TLINK gives a segment the frame of the paragraph it starts in,
so the start lies in the frame's first 16 bytes, right after the previous
module's last byte. A 'push bp; mov bp,sp' prologue there marks it. Frames
without one (assembly modules) start after the last retf in those 16 bytes
and are flagged with '?'.
"""
import collections
import struct
import sys


def load(path):
    exe = open(path, 'rb').read()
    nrel = struct.unpack_from('<H', exe, 6)[0]
    hdr = struct.unpack_from('<H', exe, 8)[0] * 16
    rtab = struct.unpack_from('<H', exe, 0x18)[0]
    img = exe[hdr:]
    rel = [struct.unpack_from('<HH', exe, rtab + 4 * i) for i in range(nrel)]
    return img, sorted(s * 16 + o for o, s in rel)


def analyse(img, sites):
    dgroup = struct.unpack_from('<H', img, 1)[0]      # mov dx, DGROUP
    refs = collections.Counter()
    farcalls = collections.Counter()
    targets = collections.defaultdict(set)
    for a in sites:
        v = struct.unpack_from('<H', img, a)[0]
        refs[v] += 1
        if a >= 3 and img[a - 3] == 0x9A:
            farcalls[v] += 1
            targets[v].add(struct.unpack_from('<H', img, a - 2)[0])
    frames = sorted(v for v in refs if v < dgroup) + [dgroup]
    inside = collections.Counter()
    j = 0
    for a in sites:
        while j + 1 < len(frames) and a >= frames[j + 1] * 16:
            j += 1
        inside[frames[j]] += 1
    rows = []
    for i, f in enumerate(frames[:-1]):
        base = f * 16
        end = frames[i + 1] * 16
        is_code = farcalls[f] > 0 or f == 0
        start, sure = base, True
        if is_code and f != 0:
            cands = [o for o in range(16) if img[base + o:base + o + 3] == b'\x55\x8b\xec']
            if cands:
                start = base + cands[0]
            else:
                # no prologue: start right after the previous module's last retf
                rets = [o for o in range(16) if img[base + o] == 0xCB]
                start = base + rets[-1] + 1 if rets else base
                sure = False
        rows.append(dict(frame=f, base=base, start=start, sure=sure, end=end,
                         code=is_code, refs=refs[f], farcalls=farcalls[f],
                         targets=len(targets[f]), relocs=inside[f]))
    # module end = next code module start (for code frames)
    code = [r for r in rows if r['code']]
    for a, b in zip(code, code[1:]):
        a['mend'] = b['start']
    if code:
        nxt = [r for r in rows if not r['code']]
        code[-1]['mend'] = nxt[0]['base'] if nxt else dgroup * 16
    return dgroup, rows


def text_preview(img, a, n=24):
    s = img[a:a + n]
    return ''.join(chr(c) if 32 <= c < 127 else '.' for c in s)


def main(argv):
    if len(argv) != 2:
        sys.exit(__doc__)
    img, sites = load(argv[1])
    dgroup, rows = analyse(img, sites)
    print(f'image {len(img)} bytes, {len(sites)} relocations, DGROUP {dgroup:04X} '
          f'(linear {dgroup * 16:05X}, {len(img) - dgroup * 16} bytes)')
    print()
    print('code modules:')
    print(' #  frame  start  end     size   far calls in  targets  relocs')
    n = 0
    for r in rows:
        if not r['code']:
            continue
        size = r['mend'] - r['start']
        print(f"{n:2}  {r['frame']:04X}   {r['start']:05X}{' ' if r['sure'] else '?'}"
              f" {r['mend']:05X}  {size:6}  {r['farcalls']:12}  {r['targets']:7}  {r['relocs']:6}")
        n += 1
    print()
    print('far data:')
    print('frame  start  size   refs  relocs  preview')
    for r in rows:
        if r['code']:
            continue
        size = r['end'] - r['base']
        print(f"{r['frame']:04X}   {r['base']:05X} {size:6}  {r['refs']:4}  {r['relocs']:6}  "
              f"{text_preview(img, r['base'])}")


if __name__ == '__main__':
    main(sys.argv)
