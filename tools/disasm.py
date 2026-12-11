#!/usr/bin/env python3
"""Annotated disassembly of a linear range of the Keen 4 load image (phase 5).

Usage:
  disasm.py START [END] [options]
  disasm.py --module N [options]

  START, END   linear image offsets (hex) into work/keen4.bin.
  --module N   disassemble code module N (1..23) using the map in
               docs/binary-map.md.

Options:
  --bin FILE   load image (default work/keen4.bin)
  --exe FILE   unpacked EXE for the relocation table (default work/KEEN4U.EXE)
  --hits FILE  CM.LIB hit list (default work/hits_bc31.txt)
  --raw        also show the raw bytes column (default on for <256 bytes)
  --no-text    do not resolve DGROUP string references

Each instruction line is annotated with:
  * [reloc]              a relocation site falls in this instruction
  * -> mod K:OFFF        a far call (9A) or far pointer into code module K
  * -> DGROUP            a far reference whose segment is DGROUP
  * -> fardata FRAME     a far reference into a far-data frame
  * CM.LIB NAME          a near/far call that lands on a known library routine
  * "string"            an immediate that points at a DGROUP string/table
  * entry                a push bp;mov bp,sp prologue (function start)
  * <- near call target  a 0E E8 / E8 intra-segment call reaches here
"""
import argparse
import os
import struct
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.dirname(HERE)
sys.path.insert(0, HERE)

try:
    import capstone
    MD = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_16)
    MD.detail = True
except ImportError:
    sys.exit("capstone required: run with the capstone venv python\n"
             "  /Users/valentin/projects/dosgames/Reachfor/compiler/venv/bin/python")

# Module starts (linear) from docs/binary-map.md, index 1..23, plus sentinels.
MODULE_STARTS = [
    0x00000, 0x03D60, 0x04461, 0x061B6, 0x07159, 0x096CC, 0x0A335, 0x0BD7E,
    0x0DE5B, 0x0EE55, 0x0FFD6, 0x10D58, 0x11F80, 0x12FC1, 0x14B4D, 0x15B2F,
    0x16A98, 0x1879D, 0x18C82, 0x19852, 0x1ADAB, 0x1D52E, 0x1D573, 0x1E584,
    0x1F210,
]


def load_relocs(exe_path):
    exe = open(exe_path, 'rb').read()
    nrel = struct.unpack_from('<H', exe, 6)[0]
    hdr = struct.unpack_from('<H', exe, 8)[0] * 16
    rtab = struct.unpack_from('<H', exe, 0x18)[0]
    sites = set()
    for i in range(nrel):
        o, s = struct.unpack_from('<HH', exe, rtab + 4 * i)
        sites.add(s * 16 + o)
    return exe[hdr:], sites


def load_hits(path):
    """linear offset in module 0 -> library routine name."""
    hits = {}
    if not os.path.exists(path):
        return hits
    for line in open(path):
        parts = line.split()
        if len(parts) >= 3:
            try:
                off = int(parts[0], 16)
            except ValueError:
                continue
            hits[off] = parts[2]
    return hits


def frame_of(linear):
    """Which code module a linear address belongs to (0..23), or None."""
    for i in range(len(MODULE_STARTS) - 1):
        if MODULE_STARTS[i] <= linear < MODULE_STARTS[i + 1]:
            return i
    return None


def module_base(n):
    """Paragraph base (frame*16) of module n's segment."""
    # Each module's frame is the paragraph containing its start.
    return (MODULE_STARTS[n] // 16) * 16


def printable_run(img, off, maxlen=48):
    out = []
    for i in range(maxlen):
        if off + i >= len(img):
            break
        c = img[off + i]
        if c == 0:
            break
        if 32 <= c < 127:
            out.append(chr(c))
        else:
            return None if i == 0 else ''.join(out)
    return ''.join(out) if out else None


def main(argv):
    ap = argparse.ArgumentParser(add_help=True, usage=__doc__)
    ap.add_argument('start', nargs='?')
    ap.add_argument('end', nargs='?')
    ap.add_argument('--module', type=int)
    ap.add_argument('--bin', default=os.path.join(ROOT, 'work', 'keen4.bin'))
    ap.add_argument('--exe', default=os.path.join(ROOT, 'work', 'KEEN4U.EXE'))
    ap.add_argument('--hits', default=os.path.join(ROOT, 'work', 'hits_bc31.txt'))
    ap.add_argument('--no-text', action='store_true')
    args = ap.parse_args(argv[1:])

    img = open(args.bin, 'rb').read()
    _, sites = load_relocs(args.exe)
    hits = load_hits(args.hits)
    dgroup = struct.unpack_from('<H', img, 1)[0]  # mov dx, DGROUP in C0M
    dgroup_lin = dgroup * 16

    if args.module is not None:
        n = args.module
        lo = MODULE_STARTS[n]
        hi = MODULE_STARTS[n + 1]
        seg_base = module_base(n)
    elif args.start is not None:
        lo = int(args.start, 16)
        hi = int(args.end, 16) if args.end else lo + 256
        m = frame_of(lo)
        seg_base = module_base(m) if m is not None else (lo // 16) * 16
    else:
        sys.exit(__doc__)

    # Precompute intra-segment near-call targets in [lo,hi) for "<-" marks.
    call_targets = set()
    i = lo
    while i < hi - 1:
        if img[i] == 0xE8:  # near call rel16
            rel = struct.unpack_from('<h', img, i + 1)[0]
            tgt = i + 3 + rel
            if lo <= tgt < hi:
                call_targets.add(tgt)
        i += 1

    code = img[lo:hi]
    seg_off0 = lo - seg_base
    print(f"; module region {lo:05X}-{hi:05X}  seg base {seg_base:05X}  "
          f"DGROUP {dgroup:04X}")
    for ins in MD.disasm(code, seg_off0):
        linear = seg_base + ins.address
        if linear >= hi:
            break
        notes = []
        # relocation site inside this instruction?
        for b in range(linear, linear + ins.size):
            if b in sites:
                notes.append('[reloc]')
                # far call 9A: target seg at b, off at b-2
                if img[b - 3] == 0x9A:
                    toff = struct.unpack_from('<H', img, b - 2)[0]
                    tseg = struct.unpack_from('<H', img, b)[0]
                    tlin = tseg * 16 + toff
                    tm = frame_of(tlin)
                    if tm == 0 and tlin in hits:
                        notes.append(f'-> CM.LIB {hits[tlin]}')
                    elif tm is not None:
                        notes.append(f'-> mod {tm}:{toff:04X}')
                    elif tseg == dgroup:
                        notes.append('-> DGROUP')
                    else:
                        notes.append(f'-> seg {tseg:04X}')
                else:
                    tseg = struct.unpack_from('<H', img, b)[0]
                    if tseg == dgroup:
                        notes.append('-> DGROUP')
                    elif frame_of(tseg * 16) is not None:
                        notes.append(f'-> mod {frame_of(tseg * 16)}')
                    else:
                        notes.append(f'-> fardata {tseg:04X}')
                break
        # near call into module 0 library? E8 rel to outside segment won't
        # happen; far calls handled above. Direct near call target within seg:
        if ins.id == capstone.x86.X86_INS_CALL and ins.bytes[0] == 0xE8:
            rel = struct.unpack_from('<h', ins.bytes, 1)[0]
            tgt_off = ins.address + ins.size + rel
            tgt_lin = seg_base + tgt_off
            if frame_of(tgt_lin) == 0 and tgt_lin in hits:
                notes.append(f'CM.LIB {hits[tgt_lin]}')
        # DGROUP string / table immediate?
        if not args.no_text:
            for op in ins.operands:
                if op.type == capstone.x86.X86_OP_IMM:
                    v = op.imm & 0xFFFF
                    tgt = dgroup_lin + v
                    if 0 <= v < (len(img) - dgroup_lin):
                        s = printable_run(img, tgt)
                        if s and len(s) >= 3:
                            notes.append(f'"{s}"')
        mark = 'entry ' if (ins.bytes[:1] == b'\x55' and
                             img[linear + 1:linear + 3] == b'\x8b\xec') else ''
        here = '<- ' if linear in call_targets else ''
        note = '   ; ' + '  '.join(notes) if notes else ''
        print(f"{linear:05X}  {ins.bytes.hex():<14} {here}{mark}"
              f"{ins.mnemonic} {ins.op_str}{note}")


if __name__ == '__main__':
    main(sys.argv)
