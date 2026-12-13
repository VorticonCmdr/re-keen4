#!/usr/bin/env python3
"""Generate build/K4_BSS.OBJ -- the game modules' uninitialized DGROUP _BSS globals.

WIP / NOT YET WIRED. The flat 0x74E0..0xCC00 class-BSS SEGDEF below is a first cut and is NOT
the final design. The image _BSS is TWO layers (confirmed):
  * static _BSS  0x74E0..0x7A96 : arr74e0 + g_74e4..g_74ee (~16 B), then ID_CA..ID_VW + CM.LIB
    static _BSS at 0x74F0..0x7A96. These are ordinary class-BSS, linked BEFORE ID_CA.
  * communal _COMDEF_ 0x7A96..0xE8C8 : COMMUNAL globals (emitted by -Fc). Must be split --
    engine communals (referenced by ID_CA..ID_VW code) alias to the real ID_* symbols; only the
    ~9.6 KB of true game globals belong in K4_MOD01..12 / K4_BSS, emitted as COMDEFs in the right
    order so they tile to 0xE8C8 once global -Fc is on. A flat explicit-offset SEGDEF is wrong
    for the communal layer. Needs: (1) ID_US_2 _DATA finished (locks _BSS start at 0x74E0);
    (2) the engine-vs-game communal split; (3) global -Fc.


The game actor modules (and a few engine refs) share a large block of zero-initialized near
globals in DGROUP _BSS (0x74E0..~0xCBBD). The reconstruction never declared them, so every
reference fell to a 1-byte char dummy in K4_STUBS.C at the WRONG DGROUP offset, emitting wrong
addresses in code. Each stub name encodes its exact DGROUP offset (g_<hex>, arr<hex>, ...).

This emits ONE class-BSS SEGDEF (no LEDATA -- _BSS is zero-filled at load) in GRPDEF DGROUP,
with a PUBDEF for each stub at offset = <hex> - 0x74E0 (relative to the _BSS segment, which the
linker combines onto the end of DGROUP _DATA). So every game _BSS reference resolves to its true
DGROUP offset -- byte-exact code addresses -- with no file bytes added.

Mechanism verified by gen_data_obj.py (same SEGDEF+PUBDEF pattern). A group-relative PUBDEF with
segment index 0 does NOT work (TLINK leaves it undefined) -- a real SEGDEF frame is required.

Engine communal globals (cfg_*/in_* at >= 0xCC00) are NOT emitted here: with -Fc they come from
the engine modules' _COMDEF_ (bucket 2, aliased separately). This covers the game range only.
"""
import os, re, struct

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.dirname(HERE)
STUBS = os.path.join(ROOT, 'src', 'K4_STUBS.C')
OUT = os.path.join(ROOT, 'build', 'K4_BSS.OBJ')

BSS_BASE = 0x74E0      # DGROUP offset where _BSS begins (== end of _DATA in the image)
GAME_END = 0xCC00      # engine _COMDEF_ region starts here; emit only game globals below it


def rec(t, body):
    r = bytearray([t]) + struct.pack('<H', len(body) + 1) + bytes(body)
    r.append((-sum(r)) & 0xFF)
    return bytes(r)


def lnames(names):
    b = bytearray()
    for n in names:
        e = n.encode('latin1'); b.append(len(e)); b += e
    return rec(0x96, b)


def segdef(acbp, length, segname_i, class_i, ovl_i):
    return rec(0x98, bytes([acbp]) + struct.pack('<H', length) + bytes([segname_i, class_i, ovl_i]))


def grpdef(grpname_i, seg_indices):
    b = bytearray([grpname_i])
    for si in seg_indices:
        b += bytes([0xFF, si])
    return rec(0x9A, b)


def pubdef(group_i, seg_i, pubs):
    b = bytearray([group_i, seg_i])
    for nm, off in pubs:
        e = nm.encode('latin1'); b.append(len(e)); b += e
        b += struct.pack('<H', off); b.append(0)
    return rec(0x90, b)


def parse_game_bss():
    """[(c_name, dgroup_offset)] for offset-encoded K4_STUBS.C stubs in [BSS_BASE, GAME_END)."""
    out = []
    for ln in open(STUBS):
        m = re.match(r'^(char|int|unsigned|void|long)\s+(\w+)(\[\d*\])?\s*;', ln)
        if not m:
            continue
        name = m.group(2)
        hm = re.search(r'([0-9a-fA-F]{3,5})$', name)
        if not hm:
            continue
        try:
            off = int(hm.group(1), 16)
        except ValueError:
            continue
        if BSS_BASE <= off < GAME_END:
            out.append((name, off))
    out.sort(key=lambda t: t[1])
    return out


def main():
    syms = parse_game_bss()
    assert syms, "no game _BSS stubs found"
    last = syms[-1][1]
    length = (last - BSS_BASE) + 2       # span to the last symbol (+2 pad; _BSS size is refined later)

    out = bytearray()
    out += rec(0x80, bytes([len('k4_bss.c')]) + b'k4_bss.c')          # THEADR
    out += lnames(['', '_BSS', 'BSS', 'DGROUP'])                      # 1='' 2=_BSS 3=BSS 4=DGROUP
    out += segdef(0x48, length, 2, 3, 1)                             # _BSS, class BSS, word-align public
    out += grpdef(4, [1])                                            # DGROUP contains seg 1
    pubs = [('_' + nm, off - BSS_BASE) for nm, off in syms]
    for i in range(0, len(pubs), 40):
        out += pubdef(1, 1, pubs[i:i + 40])
    out += rec(0x8A, bytes([0]))                                      # MODEND (no LEDATA: BSS)
    open(OUT, 'wb').write(out)
    print('wrote %s  (_BSS length 0x%X, %d publics, 0x%04X..0x%04X)'
          % (OUT, length, len(pubs), syms[0][1], last))


if __name__ == '__main__':
    main()
