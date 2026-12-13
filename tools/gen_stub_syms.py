#!/usr/bin/env python3
"""Generate STUBSYM.OBJ: PUBDEF-only definitions of the offset-encoded data stubs at their
exact DGROUP offsets, retiring the wrong-position dummies in K4_STUBS.C.

Each stub name encodes its DGROUP offset (cfg_7a96 -> 0x7a96, g_3bd6 -> 0x3BD6, arr5fd2 ->
0x5fd2, fdata_2a88 -> 0x2a88, pal_4eb4 -> 0x4eb4). The real data bytes already exist at that
DGROUP offset (in a module's _DATA, K4_DATA.OBJ, or the zero-filled _BSS); only a public symbol
at the exact offset is missing, so code references resolve to K4_STUBS.C dummies at the wrong
place and emit wrong addresses.

A PUBDEF with group index = DGROUP and segment index 0 defines a symbol at an offset relative to
the DGROUP frame, emitting NO bytes -- so the linked image is byte-identical, only the symbol
table gains the entry. This is the data analogue of tools/alias_inject.py (which does _TEXT).

Only emits symbols whose offset this tool is asked to place (ONLY_DATA below): start with the
byte-exact _DATA region (< 0x74e0); _BSS (>= 0x74e0) is added once the _BSS layout is pinned.
"""
import os, re, struct

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.dirname(HERE)
STUBS = os.path.join(ROOT, 'src', 'K4_STUBS.C')
BUILD = os.path.join(ROOT, 'build')
BSS_START = 0x74E0


def rec(t, body):
    r = bytearray([t]) + struct.pack('<H', len(body) + 1) + bytes(body)
    r.append((-sum(r)) & 0xFF)
    return bytes(r)


def lnames(names):
    b = bytearray()
    for n in names:
        e = n.encode('latin1'); b.append(len(e)); b += e
    return rec(0x96, b)


def grpdef(grpname_i, seg_indices):
    b = bytearray([grpname_i])
    for si in seg_indices:
        b += bytes([0xFF, si])
    return rec(0x9A, b)


def pubdef_group(group_i, pubs):
    # group index set, segment index 0 -> offsets are relative to the group (DGROUP) frame
    b = bytearray([group_i, 0])
    for nm, off in pubs:
        e = nm.encode('latin1'); b.append(len(e)); b += e
        b += struct.pack('<H', off); b.append(0)
    return rec(0x90, b)


def parse_offset_stubs():
    """Return [(c_name, dgroup_offset)] for every K4_STUBS.C stub whose name encodes an offset."""
    out = []
    for ln in open(STUBS):
        m = re.match(r'^(char|int|unsigned|void|long)\s+(\w+)(\[\d*\])?\s*;', ln)
        if not m:
            continue
        name = m.group(2)
        hm = re.search(r'_([0-9a-fA-F]{3,5})$', name) or re.match(r'^(?:arr|pal|fdata|g|cfg|in)([0-9a-fA-F]{3,5})$', name)
        # offset is the trailing hex group (after a '_' for cfg_/g_/fdata_, or inline for arrNNNN)
        hm2 = re.search(r'([0-9a-fA-F]{3,5})$', name)
        if not hm2:
            continue
        # require at least one hex letter OR a known offset-carrying prefix, to avoid false hits
        pref = re.match(r'^(arr|pal|fdata|cfg|g|in|m2|us|vw|sd|ca|mm|rf)_?', name)
        try:
            off = int(hm2.group(1), 16)
        except ValueError:
            continue
        if off < 0x100:   # too small to be a real DGROUP offset; skip (e.g. arrA/arrB handled elsewhere)
            continue
        if pref:
            out.append((name, off))
    return out


def main():
    stubs = parse_offset_stubs()
    data = [s for s in stubs if s[1] < BSS_START]
    bss = [s for s in stubs if s[1] >= BSS_START]
    # Phase 1: only the byte-exact _DATA region (names must be the exact ones referenced).
    emit = sorted(data, key=lambda s: s[1])
    out = bytearray()
    out += rec(0x80, bytes([len('STUBSYM.C')]) + b'STUBSYM.C')
    out += lnames(['', 'DGROUP'])
    out += grpdef(1, [])          # DGROUP group (no segments of our own)
    out += pubdef_group(1, [('_' + nm, off) for nm, off in emit])
    out += rec(0x8A, bytes([0]))  # MODEND
    open(os.path.join(BUILD, 'STUBSYM.OBJ'), 'wb').write(out)
    print('wrote build/STUBSYM.OBJ  %d _DATA public(s) (deferred %d _BSS):' % (len(emit), len(bss)))
    for nm, off in emit:
        print('  %-14s @ DGROUP 0x%04X' % (nm, off))


if __name__ == '__main__':
    main()
