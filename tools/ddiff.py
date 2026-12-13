#!/usr/bin/env python3
"""ddiff.py <OBJ> <dgroup_off_hex> [segname] -- byte-compare an OBJ data segment
against the image DGROUP region, masking relocation (pointer) slots as wildcards.

DGROUP linear base in the load image work/keen4.bin is 0x2F350, so a module's
initialized data at DGROUP offset OFF is compared against keen4.bin[0x2F350+OFF].
Relocation slots (mask bit0 set = a fixup the linker fills in) are skipped, since
their pre-link bytes are a placeholder. Prints DIFFS=<n> and the first mismatches.
"""
import sys, os
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import omf

DGROUP_LINEAR = 0x2F350

def main(argv):
    if len(argv) < 3:
        print("usage: ddiff.py <OBJ> <dgroup_off_hex> [segname=_DATA]"); return 2
    objpath = argv[1]
    off = int(argv[2], 16)
    want = argv[3] if len(argv) > 3 else '_DATA'
    img = open('work/keen4.bin', 'rb').read()
    mods = omf.read(objpath)
    seg = None
    for m in mods:
        for s in m.segs:
            if s and s.name == want and s.data:
                seg = s; break
        if seg: break
    if seg is None:
        print("no segment %s with data in %s" % (want, objpath)); return 2
    base = DGROUP_LINEAR + off
    n = len(seg.data)
    diffs = []
    for i in range(n):
        if seg.mask and i < len(seg.mask) and (seg.mask[i] & 1):
            continue  # relocation slot: wildcard
        mine = seg.data[i]
        imgb = img[base + i]
        if mine != imgb:
            diffs.append((i, mine, imgb))
    print("seg=%s len=%d dgroup_off=0x%X img=0x%X  non-reloc-DIFFS=%d"
          % (seg.name, n, off, base, len(diffs)))
    for i, a, b in diffs[:24]:
        print("  +0x%04X  mine=%02x img=%02x" % (i, a, b))
    if len(diffs) > 24:
        print("  ... (%d more)" % (len(diffs) - 24))
    print("DIFFS=%d" % len(diffs))
    return 0 if not diffs else 1

if __name__ == '__main__':
    sys.exit(main(sys.argv))
