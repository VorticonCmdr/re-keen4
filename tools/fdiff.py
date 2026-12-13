#!/usr/bin/env python3
"""fdiff.py -- instruction-aligned byte-diff of one reconstructed function
against the shipped image (work/keen4.bin).

Usage:
    fdiff.py <OBJ> <FUNCNAME> <IMG_START_HEX> <IMG_END_HEX>

Prints:
    mylen / imglen / calls / aligned_end / total diffs / non-reloc diffs
    then each non-reloc diff (mine vs image).

A function is BYTE-EXACT MODULO LINK when aligned_end=True and non-reloc=0.
Relocation-only diffs (DGROUP globals shown as [0]/[2]/[4]/.. vs [0xNNNN], or a
disp-0 far index [reg] vs [reg-0xNNNN]) are resolved by the linker and are NOT
real mismatches.  A same-module far call (mine 9a.. vs image 0e push-cs+call)
is counted in `calls` and advanced past, also link-resolved.
"""
import sys, re, os
sys.path.insert(0, os.path.join(os.path.dirname(__file__)))
import omf, capstone

def main():
    objf, fn, a, b = sys.argv[1], sys.argv[2], int(sys.argv[3], 16), int(sys.argv[4], 16)
    img = open(os.path.join(os.path.dirname(__file__), '..', 'work', 'keen4.bin'), 'rb').read()
    mod = omf.read(objf)[0]
    t = [s for s in mod.segs if s and 'TEXT' in (s.name or '').upper()][0]
    data = bytes(t.data)
    tmask = bytes(t.mask) if t.mask else bytes(len(data))
    pubs = sorted((o, n[1:]) for n, (sn, o, _) in mod.publics.items() if sn == t.name)
    matches = [oo for oo, n in pubs if n == fn]
    if not matches:
        print("ERROR: public '%s' not found; publics=%s" % (fn, [n for _, n in pubs]))
        sys.exit(2)
    o = matches[0]
    nxt = [x for x, _ in pubs if x > o]
    myend = min(nxt) if nxt else len(data)
    mine = data[o:myend]
    imgf = img[a:b]
    md = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_16)
    mi = list(md.disasm(mine, 0))
    ii = list(md.disasm(imgf, 0))
    pi = pj = 0
    diffs = []
    ncall = 0
    norm = lambda ins: re.sub(r'0x[0-9a-f]+', 'N', ins.op_str)
    while pi < len(mi) and pj < len(ii):
        x, y = mi[pi], ii[pj]
        # same-module far call, backward/earlier callee: mine 9a.. vs image `push cs; call near`
        if x.bytes[0] == 0x9a and y.bytes[0] == 0x0e:
            ncall += 1; pi += 1; pj += 2; continue
        # same-module far call, forward/later callee: linker pads to `nop; push cs; call near`
        if x.bytes[0] == 0x9a and y.bytes[0] == 0x90 and pj + 2 < len(ii) \
                and ii[pj + 1].bytes[0] == 0x0e and 'call' in ii[pj + 2].mnemonic:
            ncall += 1; pi += 1; pj += 3; continue
        # Authoritative per-instruction check: compare the ACTUAL BYTES, with
        # relocated byte positions (OMF fixup mask set on mine) as wildcards.
        # This catches immediate-VALUE differences that a normalized op_str misses
        # (e.g. add si,0x54 vs add si,0x4c). Jumps are relative: compare mnemonic
        # only (a legit upstream length shift changes the displacement). Calls are
        # handled by the forms above; any call reaching here compares by mnemonic.
        lo = o + x.address
        xb, yb = x.bytes, y.bytes
        is_jump = x.mnemonic.startswith('j') or x.mnemonic in ('loop', 'loope', 'loopne')
        is_call = 'call' in x.mnemonic
        if x.mnemonic != y.mnemonic:
            real_byte_diff = True
        elif is_jump or is_call:
            real_byte_diff = False
        elif len(xb) != len(yb):
            real_byte_diff = True
        else:
            real_byte_diff = any(
                xb[k] != yb[k] and not (lo + k < len(tmask) and (tmask[lo + k] & 1))
                for k in range(len(xb)))
        if real_byte_diff:
            hi = lo + len(xb)
            has_reloc = any((k < len(tmask) and (tmask[k] & 1)) for k in range(lo, hi))
            diffs.append((x.address, y.address, f"{x.mnemonic} {x.op_str}", f"{y.mnemonic} {y.op_str}", has_reloc))
        pi += 1; pj += 1
    aligned = (pi == len(mi) and pj == len(ii))

    def isreloc(d):
        m, i = d[2], d[3]
        # Authoritative: mine's instruction has a fixup in the OMF mask.
        if d[4] and m.split()[0] == i.split()[0]:
            return True
        # Fallbacks (same-mnemonic operand reshapes the mask check may miss):
        # a DGROUP global: mine shows a small near displacement [0]/[2]/.. (its own
        # pre-link _DATA offset) where the image has the final [0xNNNN].
        mm = re.search(r'\[(\d+)\](?:,|$)', m)
        ii_ = re.search(r'\[0x[0-9a-f]{3,}\](?:,|$)', i)
        if mm and int(mm.group(1)) < 16 and ii_: return True
        if '[0]' in m and re.search(r'\[0x', i): return True
        # far index with a disp-0 (reloc'd near base) vs the linked [reg-0xNNNN]
        if re.search(r'\[\w+\]$', m) and re.search(r'\[\w+ [-+] 0x', i): return True
        return False
    real = [d for d in diffs if not isreloc(d)]
    print(f"mylen={len(mine)} imglen={len(imgf)} calls={ncall} aligned_end={aligned}")
    print(f"total={len(diffs)} non-reloc={len(real)}")
    status = "BYTE-EXACT-MODULO-LINK" if (aligned and not real) else "MISMATCH"
    print(f"STATUS={status}")
    for d in real[:40]:
        print("  mine@%#06x %-28s | img@%#06x %s" % (d[0], d[2], d[1], d[3]))

if __name__ == '__main__':
    main()
