# Matching progress (phases 5–7)

Live status of the per-module reconstruction in `src/`. Run
`python3 tools/progress.py` for byte counts of the built modules.

## Reference-variant finding

Every assembly module matched so far follows the **Catacomb 3-D** variant of the
shared `ID_*` engine, not Keen Dreams, except where Keen 4 has its own tweaks:

- `ID_US_A.ASM` (21): FARDATA `rndindex`+`rndtable` with `LastRnd dw ?` leading
  the code segment (Catacomb3D layout). Its far data is the 272-byte block at
  `1F210`.
- `ID_RF_A.ASM` (17): EGA, no tilecache (Catacomb3D `@@singletile`). Keen 4
  constants: `SCREENWIDTH = 64`, `INTILE = 044A6h`, `UPDATESIZE = 0135h`.
- `ID_VW_A.ASM` (23): wrapper + `INCLUDE ID_VW_AE.ASM`. Keen 4 uses its own
  **optimized mask macros** (`lodsb/lodsw`, `or al,[bx+si-1]`) where both
  siblings use `mov al,[es:di]; and al,[si]; or al,[bx+si]`.

Graphics-chunk indices (`STARTTILE8/16/16M`, `STARTFONT/M`) fold into DGROUP
fixups, so they are wildcards for objdiff; their real values (from the Keen 4
GFXE_CK4 enum) only matter for the final link — marked `TODO(stage5)` in source.

## Segment alignment

TASM `MODEL MEDIUM` code segments are **word-aligned**. When the previous
module ends on an odd address TLINK inserts one pad byte:
- module 17 ends up at `1879E` (pad byte at `1879D`); objdiff/progress base is
  `1879E`, not the `1879D` in binary-map.md.

## Module status

| # | File | Status |
|---|------|--------|
| 1–12 | game logic (TBD) | not started (Stage 4) |
| 13 | ID_CA.C | not started |
| 14 | ID_IN.C | not started |
| 15 | ID_MM.C | not started |
| 16 | ID_RF.C | not started |
| 17 | ID_RF_A.ASM | **MATCH** 1252/1252, 4/4 funcs |
| 18 | ID_SD.C | not started |
| 19 | ID_US_1.C | not started |
| 20 | ID_US_2.C | not started |
| 21 | ID_US_A.ASM | **MATCH** 69/69, 3/3 funcs |
| 22 | ID_VW.C | not started |
| 23 | ID_VW_A.ASM | partial: 4/10 publics (VW_Plot, VW_Vlin, VW_DrawTile8, VW_MaskBlock = 1097 bytes). Tail (from `1E9CD`) diverges from both siblings; reconstructing from the image. |

### Module 23 public entry points (from far-call targets)

`1E584 1E5D3 1E633 1E699` (matched) then `1E9CD 1EA19 1EA63 1EB23 1EB5E 1ED5E
1EF3D 1F057 1F09E` (to reconstruct; private NEAR helpers sit between some of
these). The function at `1E9CD` takes `source:DWORD,dest,wide,height`, sets
GC data-rotate to OR mode, and does `lodsb; not al; xchg es:[di],al` per byte —
not the sibling `VW_ScreenToScreen`.
