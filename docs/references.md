# Reference material (phase 3)

Only official source releases are used (see the independence decision in the
[plan](reconstruction-plan.md)). They are cloned into `work/ref/`, which git ignores:

| Game | Repository | Revision | Engine generation |
|------|------------|----------|-------------------|
| Keen Dreams (1991) | `github.com/keendreams/keen` | 4348b47 (2014-11-12) | closest sibling: same `ID_*` module set (CA, IN, MM, RF, SD, US, VW) |
| Catacomb 3-D (1991) | `github.com/FlatRockSoft/Catacomb3D` | aa97f49 (2014-06-05) | same ID_ modules, 3-D renderer |
| Wolfenstein 3D (1992) | `github.com/id-Software/wolf3d` | 0516778 (2012-02-06) | later evolution (ID_VL, ID_VH, ID_PM) |

These official id Software source releases provide engine structure, naming,
build settings, and a reference baseline for the shared `ID_*` engine modules.

## Build settings in the project files

The `.PRJ` files are Borland IDE projects. BC 3.1's `PRJ2MAK.EXE` (runs under emu2)
turns them into makefiles that list every option:

```sh
emu2 work/tc/bc31/BIN/prj2mak.exe KDREAMS.PRJ KDREAMS.MAK KDREAMS.CFG
```

| Project | Compiler options | TLINK | TASM |
|---------|------------------|-------|------|
| Keen Dreams (BC 2.0 paths) | `-mm -a -f- -K -v -G -O -Z -k- -d -vi-` | `/v/x/c` | `/MX /ZI /O` |
| Catacomb 3-D (BC 2.0 paths) | `-mm -a -ff- -v -G -O -Z -d -vi- -Fc` | `/v/x/c/P-` | `/MX /ZI /O` |
| Wolfenstein 3D (BC 3.0 paths) | `-mm -3 -a -ff- -v -G -O -Og -Oe -Om -Ov -Ol -Ob -Op -Oi -Z -d -vi- -Fc` | `/v/s/c/P-` | `/MX /ZI /O` |

All three use the medium model, speed optimization (`-G`), jump optimization (`-O`),
no register reloads (`-Z`), merged strings (`-d`), word alignment (`-a`) and debug
information (`-v`, TLINK `/v`). The released projects are development settings: the
shipped Keen 4 has no debug information in the EXE. Wolf3D also assembles its own
`C0.ASM` and `H_LDIV.ASM`. Keen 4 does not: its startup and `H_LDIV` are BC 3.1's own.

How Keen 4 compares is in [compiler-options](compiler-options.md). It differs from
its siblings on several points.

## Structure

The Keen Dreams and Catacomb 3-D projects list the game modules first, then the
`ID_*` engine modules alphabetically. Keen 4's link order shows the same pattern:
12 game modules, then the engine modules in alphabetical order of their prefixes
([binary-map](binary-map.md#module-roles)).
