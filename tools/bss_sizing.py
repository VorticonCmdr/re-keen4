#!/usr/bin/env python3
"""Compute each game-global BSS stub's TRUE size for the -Fc convergence.

A game stub's true size = the gap to the NEXT symbol in the COMBINED sorted
offset list (game stubs + known engine communal offsets). Using game-only gaps
over-counts wherever an engine communal (emitted by an engine module under -Fc)
sits between two game stubs -- e.g. grsegs@0x7B6F, mapheight@0xA864.

Engine offsets come from docs/engine-bss-ground-truth.md (the confirmed-correct
data communals) plus the ones already renamed in the game modules (whose real
names + offsets are known). Extend ENGINE_OFFSETS as more are confirmed.

Output: sorted table of game stubs with offset, computed size, and a flag for
arrays (size > 2) that need an explicit `char g_XXXX[size];` in K4_STUBS.C.
"""
import re, os, glob

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))

# Confirmed engine communal offsets (real symbols emitted by engine modules under
# -Fc; NOT game stubs). Keep in sync with docs/engine-bss-ground-truth.md.
ENGINE_OFFSETS = {
    0x7B5C: 'tedlevelnum', 0x7B5E: 'tedlevel', 0x7B6E: 'ca_levelbit', 0x7B6F: 'grsegs',
    0xA08D: 'mminfo', 0xA5B7: 'PrintY', 0xA5B9: 'PrintX', 0xA5BF: 'TimeCount',
    0xA5C7: 'LastScan', 0xA5CA: 'lasttimecount', 0xA5CE: 'tics',
    0xA5D2: 'fontnumber', 0xA5D6: 'ylookup', 0xA832: 'panadjust',
    0xA834: 'displayofs', 0xA836: 'bufferofs', 0xA864: 'mapheight',
    0xA866: 'mapwidth', 0xA869: 'mapsegs', 0xA86F: 'mapon',
    0xC64F: 'showscorebox', 0xC651: 'oldshooting', 0xC6B5: 'MusicMode',
    0xC6B7: 'SoundMode', 0xC6B9: 'SoundBlasterPresent', 0xC6BB: 'AdLibPresent',
    0xC6C7: 'Paused', 0xC6C9: 'Keyboard', 0xC923: 'tinf',
    0xC7DB: 'pansy', 0xC7DD: 'pansx', 0xC7DF: 'audiosegs',
    0xC9A7: 'mapbwidthtable', 0xCC33: 'mapheaderseg', 0xCC8F: 'Controls',
    0xE76A: 'compatability', 0xE880: 'USL_LoadGame', 0xE884: 'USL_SaveGame',
}

BSS_END = 0xE8C8   # _COMDEF_ end (DGROUP top)


def game_stubs():
    stubs = {}
    for line in open(os.path.join(ROOT, 'src', 'K4_STUBS.C')):
        m = re.match(r'\s*(?:char|int|unsigned|word|long|boolean)\s+(\w+)(?:\[(\d+)\])?\s*;', line)
        if not m:
            continue
        n = m.group(1)
        om = re.search(r'_([0-9a-fA-F]{4,5})$', n)
        if om:
            o = int(om.group(1), 16)
            if o >= 0x74E0:
                stubs[o] = (n, int(m.group(2)) if m.group(2) else 1)
    return stubs


def main():
    stubs = game_stubs()
    all_off = sorted(set(stubs) | set(ENGINE_OFFSETS) | {BSS_END})
    nxt = {all_off[i]: all_off[i + 1] for i in range(len(all_off) - 1)}
    arrays = []
    total = 0
    for o in sorted(stubs):
        name, cur = stubs[o]
        size = nxt[o] - o
        total += size
        if size > 2:
            arrays.append((o, name, size))
    print(f"game BSS stubs: {len(stubs)}  engine offsets known: {len(ENGINE_OFFSETS)}")
    print(f"sum of game-stub sizes: {total} = 0x{total:X}")
    print(f"\narray stubs (size>2) needing explicit sizing ({len(arrays)}):")
    for o, n, s in arrays:
        print(f"  0x{o:04X} {n:14s} -> char {n}[{s}];")


if __name__ == '__main__':
    main()
