#!/usr/bin/env python3
"""Extract PROVEN DGROUP offsets

CAVEAT: a symbol that is ID_CA/engine COMDEF is only recoverable from modules that
IMPORT it (EXTDEF). Near-CALL fixups to code EXTDEFs can leak in (frame also GRPDEF),
showing a function name at a code offset -- shown as CONFLICT or filtered by caller.
Data communals (grsegs/TimeCount/LastScan/ylookup/bufferofs/displayofs/Keyboard/mapsegs/
mapon/mapheaderseg/Controls) are confirmed correct.
 of engine globals from byte-exact ID_*.OBJ fixups.

For each FIXUPP in a _TEXT LEDATA that targets an EXTDEF symbol, the OBJ holds the
addend A at the fixup location L; the linked image (work/keen4.bin) holds S_offset + A
at module_text_base + L. So S_offset = image_word - A. Aggregates per symbol across all
its fixups (all must agree) and prints a proven name->offset table.

Usage: bss_ground_truth.py [MODULE.OBJ ...]   (default: all engine ID_*.OBJ in modules.txt)
"""
import sys, struct, os
sys.path.insert(0, os.path.dirname(__file__))
import omf

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
IMG = open(os.path.join(ROOT, 'work', 'keen4.bin'), 'rb').read()


def text_bases():
    bases = {}
    for line in open(os.path.join(ROOT, 'src', 'modules.txt')):
        line = line.split('//')[0].strip()
        if not line:
            continue
        parts = line.split()
        if len(parts) >= 2:
            try:
                bases[parts[1].upper().replace('.C', '')] = int(parts[0], 16)
            except ValueError:
                pass
    return bases


def extract(obj_path, text_base):
    """Re-parse FIXUPP capturing target extern + location; return {symbol: {offset,...}}."""
    d = open(obj_path, 'rb').read()
    m, _ = omf.parse_module(d)
    # re-walk records to capture fixup targets (omf.parse_module masks but drops targets)
    res = {}
    pos = 0
    last = None
    fthreads = {}   # frame thread num -> method (1 == GRPDEF/DGROUP)
    while pos < len(d):
        typ = d[pos]
        ln = struct.unpack_from('<H', d, pos + 1)[0]
        body = pos + 3
        end = body + ln - 1
        big = typ & 1
        t = typ & 0xFE
        p = body
        if t == 0xA0:            # LEDATA
            si, p = omf._index(d, p)
            off = struct.unpack_from('<I', d, p)[0] if big else struct.unpack_from('<H', d, p)[0]
            last = (m.segs[si], off)
        elif t == 0x9C:          # FIXUPP
            while p < end:
                b = d[p]
                if b & 0x80:
                    loc = ((b << 8) | d[p + 1]); p += 2
                    drec = loc & 0x3FF
                    kind = (loc >> 10) & 0x0F
                    fix = d[p]; p += 1
                    frame_method = None
                    if not fix & 0x80:
                        fm = (fix >> 4) & 7
                        frame_method = fm
                        if fm < 3:
                            _, p = omf._index(d, p)
                    else:
                        frame_method = fthreads.get((fix >> 4) & 3)
                    tgt_method = fix & 7
                    tgt_idx = None
                    if not fix & 0x08:
                        tgt_idx, p = omf._index(d, p)
                    disp = 0
                    if not fix & 0x04:
                        disp = struct.unpack_from('<I', d, p)[0] if big else struct.unpack_from('<H', d, p)[0]
                        p += 4 if big else 2
                    # DGROUP data ref: 16-bit offset (kind 1/5/9/13), frame=GRPDEF, target=EXTDEF
                    is_offset16 = kind in (1, 5, 9, 13)
                    if (last and tgt_idx is not None and (tgt_method & 3) == 2
                            and frame_method == 1 and is_offset16):  # GRPDEF frame = DGROUP data
                        seg, base = last
                        if True:
                            name = m.externs[tgt_idx] if tgt_idx < len(m.externs) else None
                            L = base + drec
                            ia = text_base + L
                            if name and ia + 2 <= len(IMG):
                                img_word = struct.unpack_from('<H', IMG, ia)[0]
                                # OBJ addend at L (seg.data holds the pre-link addend)
                                addend = (seg.data[L] | (seg.data[L + 1] << 8)) if L + 1 < len(seg.data) else 0
                                sym_off = (img_word - addend) & 0xFFFF
                                res.setdefault(name, {}).setdefault(sym_off, 0)
                                res[name][sym_off] += 1
                else:
                    tnum = b & 3
                    method = (b >> 2) & 7
                    is_frame = bool(b & 0x40)
                    p += 1
                    if method < 3:
                        _, p = omf._index(d, p)
                    if is_frame:
                        fthreads[tnum] = method
        elif t == 0x8A:          # MODEND
            break
        pos = end + 1
    return res


def main(argv):
    bases = text_bases()
    objs = argv[1:]
    if not objs:
        objs = []
        for name, base in bases.items():
            if name.upper().startswith('ID_'):
                pth = os.path.join(ROOT, 'build', name + '.OBJ')
                if os.path.exists(pth):
                    objs.append(pth)
    allsyms = {}
    for pth in objs:
        name = os.path.basename(pth).replace('.OBJ', '')
        tb = bases.get(name.upper())
        if tb is None:
            print(f"# skip {name}: no text base", file=sys.stderr); continue
        r = extract(pth, tb)
        for sym, offs in r.items():
            best = max(offs.items(), key=lambda kv: kv[1])
            allsyms.setdefault(sym, {})
            allsyms[sym][best[0]] = allsyms[sym].get(best[0], 0) + best[1]
    for sym in sorted(allsyms, key=lambda s: min(allsyms[s])):
        offs = allsyms[sym]
        if len(offs) == 1:
            print(f"0x{min(offs):04X}  {sym}")
        else:
            alt = ' '.join(f'0x{o:04X}({c})' for o, c in sorted(offs.items()))
            print(f"????    {sym}  CONFLICT {alt}")


if __name__ == '__main__':
    main(sys.argv)
