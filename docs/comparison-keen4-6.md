# Comparison with the community Keen 4–6 reconstruction

This note compares this repository with K1n9_Duk3's "Reconstructed Commander
Keen 4-6 Source Code" as published at <https://github.com/sparky4/keen4-6>
(commit `287b78e`).

## How the comparison was made

This project was reconstructed without consulting any community Keen 4–6
source. That rule held up to commit `f0e9caa`, where `tools/build.sh` reports
`RESULT: MATCH` and a packed file identical to `game/KEEN4.EXE`.

The comparison was made afterwards, on 2026-12-14. The other repository was
cloned outside this tree and read; nothing from it was copied into `src/`.
Any later work that draws on it should say so in its commit message.

Variable names, and the fact that the other repository also covers Keen 5,
Keen 6 and the CGA releases, are left out of the comparison.

## Summary

The code is essentially the same program in both. The other repository is
complete source: it can be read, changed and rebuilt. This one proves the
bytes, but still carries the game's data as binary extracted from the original
executable, and its source refers to that data by numeric address.

## Where the two agree

| Topic | This repository | Community reconstruction |
|---|---|---|
| Release | `game/KEEN4.EXE`, 106,178 bytes, CRC32 `0A05442E` | Lists the same size and CRC as "Keen 4 EGA version 1.4 (GT)" |
| Compiler | Borland C++ 3.1, its own libraries | Borland C++ 3.1 and its libraries for the GT release |
| Packer | LZEXE 0.91 | LZEXE 0.91 |
| Game modules | `K4_MOD01` … `K4_MOD12` | `CK_MAIN`, `CK_DEMO`, `CK_GAME`, `CK_PLAY`, `CK_TEXT`, `CK_STATE`, `CK_KEEN`, `CK_KEEN2`, `K4_SPEC`, `K4_ACT1`, `K4_ACT2`, `K4_ACT3` |

Their Apogee and FormGen builds of version 1.4 use Borland C++ 3.0 with the
2.0 libraries. This repository only targets the GT release.

The two functions that resisted matching longest here ended up in the same
shape as theirs:

- **`RenderMaskedRow` (theirs: `ScalePointScan` in `CK_DEMO.C`).** Both use an
  endless loop with two `goto` exits for the left-clip scan, and both end with
  `if (x > 7) { …; return; } return;`. Both also use the same inline-assembly
  `stosb` / `rep stosb` flush.
- **`F_EDD7` (theirs: `DoorOpen` in `CK_KEEN2.C`).** In both, the map pointer
  and the tile buffer have the same signedness. Theirs are both `Uint16`; ours
  are both `int`. A mixed pair is what made the compiler produce different
  code here for so long.

## Where this repository differs

### Game data is not source

Their state tables, strings and level names are ordinary C, for example:

```c
statetype s_keenstand = {KEENSTANDLSPR, KEENSTANDRSPR, stepthink, false, true,
    4, 0, 32, KeenPauseThink, KeenContact, KeenStandReact, &s_keenstand};
```

Here the tables for modules 7–12 were never written. Three tools copy bytes out
of `work/keen4.bin` and wrap them as object files:

| Tool | What it extracts |
|---|---|
| `tools/gen_data_obj.py` | About 12.6 KB of initialised data for modules 7–12 (state tables and other near data), with segment fixups taken from the original relocation table |
| `tools/gen_farstr_obj.py` | The story text, level names and level-entry texts |
| `tools/gen_far_obj.py` | The title screen, the audio, graphics and map headers, and the two Huffman dictionaries |

The last group is extracted from the original executable in the other
repository too (with a patch script and `MAKEOBJ`). The first two are the real
gap.

### Pointers into that data are bare numbers

They write:

```c
ob->state = &s_keenpole;
```

This repository writes:

```c
o->f1c = (objtype *)0x1ece;
mod6_118C(g_a856, 0x1456);
```

These work only because the extracted block lands at the right address. The
source cannot be changed in any way that moves data without breaking them.
Modules 7–12 contain roughly 145 such constants.

### Cross-module calls are patched at link time

Modules here call each other through placeholder names such as `mod16_0F13`
and `rf_0D63`. `tools/alias_inject.py` adds matching public names to the
object files before the link. In the other repository the functions have real
names and simply link.

### Some meanings are wrong although the bytes are right

Field and variable names here were guessed from usage. At least one guess is
wrong: in `F_EDD7`, our `ob->x` (offset `0x0c`) is the y coordinate, since
their `DoorOpen` indexes `mapbwidthtable[ob->y]` at the same place. More such
swaps are likely. Structure fields are still mostly offset names (`_3e`,
`f1c`), where theirs are `temp1`, `state` and so on.

### Engine base

They based the engine modules on the Catacomb 3-D source, and the text viewer
on Wolfenstein 3-D. This repository used the Keen Dreams source as the
starting point for the engine modules.

### Build and verification

| | This repository | Community reconstruction |
|---|---|---|
| Build | `tools/build.sh`, headless DOSBox, command-line `bcc` and `tlink` | Borland IDE project files opened in DOSBox |
| Checking | Every byte and relocation target of the load image compared with the original, then the packed file compared with `game/KEEN4.EXE` | Expected size and CRC of the packed file listed in the readme |

## What closing the gap would take

1. Write the state tables and strings of modules 7–12 as C, and drop
   `gen_data_obj.py` and `gen_farstr_obj.py`.
2. Replace the numeric data addresses in the game modules with symbols.
3. Give cross-module functions real names and drop `alias_inject.py`.
4. Review field and variable names for meaning, starting with the object
   coordinates.

The build's byte-for-byte check stays valid throughout, so each step can be
verified as it is made.
