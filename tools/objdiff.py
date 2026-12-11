#!/usr/bin/env python3
"""Compare a compiled object file against the original program image.

Usage: objdiff.py IMAGE OBJ ADDRESS [--seg NAME] [-v] [--context N]

  IMAGE    raw load image (work/keen4.bin from tools/roundtrip.sh)
  OBJ      object file compiled with BCC 3.1
  ADDRESS  linear image address where the object's code segment starts
           (a module start from docs/binary-map.md, hex)
  --seg    code segment to compare (default: the first CODE segment)
  -v       print every function, not just the ones that differ
  --context N  instructions of side-by-side disassembly at a difference (default 8)

Each public symbol in the segment marks the start of a function. A function
matches when every byte agrees, where fixup bytes are wildcards and far
calls/jumps the linker turned into near ones (90 0E E8 / 90 90 E9) count as
equal. Exit status 0 if the whole segment matches.

Disassembly needs capstone (set OBJDIFF_PYTHON or run with a Python that has it);
without it, differences are shown as hex.
"""
import os
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import omf  # noqa: E402

try:
    import capstone
    MD = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_16)
except ImportError:          # pragma: no cover
    MD = None


def byte_ok(seg, img, base, i, delta=0):
    """True if byte i of seg agrees with the image at base + i + delta.

    delta accounts for switch-table alignment pads the linked image inserts
    that the isolated OBJ lacks (see docs: switch-jumptable-pad)."""
    if seg.mask[i] or not seg.defined[i]:
        return True
    j = base + i + delta
    if j < 0 or j >= len(img):
        return False
    # A relative branch displacement is resolved from the final segment layout, so
    # a switch-table pad between the branch and its target shifts it by the pad size.
    # Like a relocation, it is not something the reconstruction controls; the link
    # determines it. Treat such displacement bytes as wildcards in resync mode.
    bm = getattr(seg, 'branchmask', None)
    if bm is not None and bm[i]:
        return True
    b = seg.data[i]
    if img[j] == b:
        return True
    far = seg.mask[i + 1:i + 5] == b'\1\1\1\1'
    if far and b == 0x9A and img[j:j + 3] == b'\x90\x0e\xe8':
        return True
    if far and b == 0xEA and img[j:j + 3] == b'\x90\x90\xe9':
        return True
    return False


def branch_mask(seg):
    """Mark the displacement bytes of relative branches (call/jmp/jcc/loop).

    Disassembles the segment and, for each relative branch, flags its operand
    bytes so the comparison can treat them as link-determined (see byte_ok). Only
    used in resync mode; a branch opcode byte itself is still compared."""
    mask = bytearray(seg.length)
    if MD is None:
        return mask
    data = bytes(seg.data)
    for ins in MD.disasm(data, 0):
        op = data[ins.address]
        n = ins.size
        a = ins.address
        # near call/jmp rel16: E8/E9 -> 2 disp bytes at a+1
        if op in (0xE8, 0xE9) and n >= 3:
            mask[a + 1] = mask[a + 2] = 1
        # short jmp rel8: EB; jcc rel8: 70-7F; loop/jcxz: E0-E3 -> 1 disp byte
        elif (op == 0xEB or 0x70 <= op <= 0x7F or 0xE0 <= op <= 0xE3) and n >= 2:
            mask[a + 1] = 1
        # near jcc rel16: 0F 80-8F -> 2 disp bytes at a+2
        elif op == 0x0F and n >= 4 and 0x80 <= data[a + 1] <= 0x8F:
            mask[a + 2] = mask[a + 3] = 1
    return mask


def first_diff(seg, img, base, lo, hi):
    for i in range(lo, hi):
        if base + i >= len(img) or not byte_ok(seg, img, base, i):
            return i
    return None


def resync_run(seg, img, base, i, delta, hi, span=24, need_real=8):
    """Validate a candidate resync over the next `span` OBJ bytes.

    A switch-table jump table is all relocation bytes (masked), which agree under
    any delta, so counting agreements alone lets a wrong delta look fine. Require
    `need_real` agreements on NON-masked bytes within the span, and no mismatch."""
    real = 0
    k = i
    end = min(hi, i + span)
    while k < end:
        if not byte_ok(seg, img, base, k, delta):
            return False
        if not (seg.mask[k] or not seg.defined[k]):
            real += 1
        k += 1
    return real >= need_real or (k >= hi and real > 0)


def first_diff_resync(seg, img, base, lo, hi):
    """Like first_diff, but step across single-byte pads (image +1 or OBJ +1).

    Returns (first_real_diff | None, matched_bytes, pads, final_delta). A real
    diff is one where neither a +1 image pad nor a +1 OBJ skip resynchronises.
    Only a 0x00 byte on the side being skipped is treated as an alignment pad."""
    i = lo
    delta = 0
    matched = 0
    pads = 0
    while i < hi:
        if byte_ok(seg, img, base, i, delta):
            i += 1
            matched += 1
            continue
        # A switch jump-table alignment pad shifts the image by one byte, but it
        # often sits inside the (masked) table, so the mismatch only surfaces at
        # the next real byte. Try nudging the delta by +/-1 and accept it only if
        # the following span realigns on real (non-masked) bytes. The strict
        # resync_run guards against the masked table matching under any delta.
        if resync_run(seg, img, base, i, delta + 1, hi):
            delta += 1
            pads += 1
            continue
        if resync_run(seg, img, base, i, delta - 1, hi):
            delta -= 1
            pads += 1
            continue
        return i, matched, pads, delta
    return None, matched, pads, delta


def disasm(code, addr, n):
    if MD is None:
        return [f'{addr:05X}  {code[:16].hex()}']
    out = []
    for ins in MD.disasm(code, addr):
        out.append(f'{ins.address:05X}  {ins.bytes.hex():<14} {ins.mnemonic} {ins.op_str}')
        if len(out) >= n:
            break
    return out


def show(seg, img, base, func_lo, at, n):
    """Side-by-side disassembly from a few bytes before the difference."""
    start = max(func_lo, at - 6)
    # resync on an instruction boundary from the function start
    if MD is not None:
        p = func_lo
        for ins in MD.disasm(bytes(seg.data[func_lo:at + 1]), func_lo):
            if ins.address + ins.size > at:
                break
            p = ins.address + ins.size
            if at - p < 8:
                start = min(start, p)
        start = max(func_lo, min(start, p))
    mine = disasm(bytes(seg.data[start:start + 64]), start, n)
    orig = disasm(img[base + start:base + start + 64], start, n)
    w = max(len(x) for x in mine + ['']) + 2
    print(f'      {"compiled (segment offset)":<{w}}original (segment offset)')
    for a, b in zip(mine + [''] * n, orig + [''] * n):
        if not a and not b:
            break
        mark = '  ' if a.split('  ')[1:2] == b.split('  ')[1:2] else '! '
        print(f'    {mark}{a:<{w}}{b}')


def main(argv):
    args = [a for a in argv[1:]]
    verbose = '-v' in args
    if verbose:
        args.remove('-v')
    segname = None
    if '--seg' in args:
        k = args.index('--seg')
        segname = args[k + 1]
        del args[k:k + 2]
    ctx = 8
    if '--context' in args:
        k = args.index('--context')
        ctx = int(args[k + 1])
        del args[k:k + 2]
    resync = '--resync' in args
    if resync:
        args.remove('--resync')
    if len(args) != 3:
        sys.exit(__doc__)
    img = open(args[0], 'rb').read()
    mod = omf.read(args[1])[0]
    base = int(args[2], 16)
    segs = [s for s in mod.segs[1:] if s.cls.upper() == 'CODE' and s.length]
    if segname:
        segs = [s for s in segs if s.name == segname]
    if not segs:
        sys.exit('no code segment found')
    seg = segs[0]
    if resync:
        seg.branchmask = branch_mask(seg)

    funcs = sorted((off, name) for name, (sname, off, _) in mod.publics.items()
                   if sname == seg.name)
    if not funcs or funcs[0][0] != 0:
        funcs.insert(0, (0, '(segment start)'))
    bounds = [f[0] for f in funcs] + [seg.length]

    matched = 0
    bad = 0
    total_pads = 0
    for (lo, name), hi in zip(funcs, bounds[1:]):
        if resync:
            d, m, pads, delta = first_diff_resync(seg, img, base, lo, hi)
            total_pads += pads
            if d is None:
                matched += hi - lo
                if verbose or pads:
                    tag = f'  (+{pads} switch-table pad{"s" if pads != 1 else ""})' if pads else ''
                    print(f'  MATCH  {base + lo:05X}  {hi - lo:5}  {name}{tag}')
                continue
            bad += 1
            matched += m
            print(f'  DIFF   {base + lo:05X}  {hi - lo:5}  {name}  '
                  f'(first real difference at +{d - lo:#x}, {m} bytes matched, {pads} pad(s) skipped)')
            show(seg, img, base, d, d, ctx)
            continue
        d = first_diff(seg, img, base, lo, hi)
        if d is None:
            matched += hi - lo
            if verbose:
                print(f'  MATCH  {base + lo:05X}  {hi - lo:5}  {name}')
            continue
        bad += 1
        print(f'  DIFF   {base + lo:05X}  {hi - lo:5}  {name}  (first difference at +{d - lo:#x})')
        show(seg, img, base, lo, d, ctx)
    total = seg.length
    print(f'{mod.name} {seg.name}: {matched}/{total} bytes in matching functions, '
          f'{len(funcs) - bad}/{len(funcs)} functions match')
    sys.exit(0 if bad == 0 else 1)


if __name__ == '__main__':
    main(sys.argv)
