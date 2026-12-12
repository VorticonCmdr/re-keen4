# Execution plan: phases 5–7 (byte-exact matching and build)

Actionable guide for implementing the C and x86 assembly sources in `src/` and linking them with Borland C++ 3.1 so that the output matches `KEEN4.EXE` byte for byte.

## Objective and current state

Phases 0–4 are complete:

- **Reference targets:** `work/KEEN4U.EXE` (unpacked runnable MZ executable, 264,864 bytes) and `work/keen4.bin` (253,088-byte load image, 2,929 relocations, `CS:IP 0000:0000`, `SS:SP 3DC2:0080`, `minalloc 0x0000`, `maxalloc 0xFFFF`).
- **Pinned toolchain:** Borland C++ 3.1 (`BCC.EXE`, `TASM.EXE`, `TLINK.EXE` 5.1) installed under `work/tc/bc31`, Medium memory model (`C0M.OBJ` + 107 modules of `CM.LIB` in `_TEXT` `00000`–`03D60`). See [toolchain.md](toolchain.md).
- **Binary layout:** All 23 game code modules, far data blocks (`1F210`–`2F350`), and DGROUP (`2F350`–`3DCA0`) are mapped in [binary-map.md](binary-map.md).
- **Compiler options baseline:** `-c -mm -G -O -K -f-` (see [compiler-options.md](compiler-options.md)).
- **Tooling:** `tools/dos.sh`, `tools/objdiff.py`, `tools/build.sh`, `tools/progress.py`, and `tools/verify.py` are in place and validated (see [workflow.md](workflow.md)).

**Success criterion:** `python3 tools/verify.py build/KEEN4.EXE` exits `0` with `RESULT: MATCH`:

1. Load image identical byte for byte to `work/KEEN4U.EXE` (253,088 bytes).
2. Matching `CS:IP`, `SS:SP`, `minalloc`, `maxalloc`, and relocation target set (2,929 entries).
3. Packing `build/KEEN4.EXE` with `tools/lzexe91.py` produces `game/KEEN4.EXE` (SHA-256 `2e4617f10ffe33d82479ac4704a5eec4453cfdf0afe4d8ab0e3f75f63a756c43`).

## Reference policy

This is an independent source reconstruction. Use only:

- The binary artifacts (`work/KEEN4U.EXE`, `work/keen4.bin`, `work/hits_bc31.txt`, `work/segmap.txt`).
- Borland C++ 3.1 tools, headers, and runtime source (`work/tc/bc31`).
- Official id Software source releases cloned in `work/ref/`:
  - `work/ref/keen/` (*Keen Dreams*, closest `ID_*` sibling)
  - `work/ref/Catacomb3D/` (*Catacomb 3-D*, `ID_US_1.C` / `ID_US_2.C` split and `ID_*` modules)
  - `work/ref/wolf3d/` (*Wolfenstein 3D*, later `ID_*` engine evolution)

Do not consult community Keen 4–6 reconstructions.

## Environment and commands

```sh
# Regenerate work/KEEN4U.EXE and work/keen4.bin if missing
tools/roundtrip.sh

# Run DOS commands in headless DOSBox (repo root = C:, BC 3.1 on PATH)
tools/dos.sh -d src "bcc -c -mm -G -O -K -f- -IC:\WORK\TC\BC31\INCLUDE MYMOD.C > OUT.TXT"
tools/dos.sh -d src "tasm /MX /ZI /O MYMOD.ASM, ..\BUILD\MYMOD.OBJ > OUT.TXT"

# Real-mode DOS runner (faster for real-mode tools, not DPMI tools like BCC/TLINK 5.1)
/Users/valentin/projects/dosgames/Reachfor/compiler/bin/emu2

# Function-by-function object diff against work/keen4.bin (use capstone Python)
/Users/valentin/projects/dosgames/Reachfor/compiler/venv/bin/python tools/objdiff.py work/keen4.bin build/MYMOD.OBJ <HEX_ADDR> -v

# Full build, progress report, and verification
tools/build.sh
python3 tools/progress.py
python3 tools/verify.py build/KEEN4.EXE
```

### Practical notes on `tools/build.sh` and `src/`

- **DOS 8.3 filenames:** Keep all file and include names in `src/` strictly DOS 8.3 (e.g., `ID_RF_A.ASM`, `ID_VW_AE.ASM`, `K4_ACT1.C`).
- **`tools/build.sh --no-verify` bug:** Line 33 runs `set --` to accumulate DOSBox commands, which overwrites `$1` before line 57 checks `[ "$1" = "--no-verify" ]`. Save the argument before the loop (e.g., `NO_VERIFY=$1`) if `--no-verify` is needed during incremental linking.
- **Static data objects:** `tools/build.sh` currently compiles `.C` and assembles `.ASM` entries listed in `src/modules.txt`. To link extracted static binary blobs (`AUDIOHED`, `EGAHEAD`, `MAPHEAD`, Huffman dictionaries), either wrap them in `.ASM` files (using `incbin` or `db` in the appropriate far/data segment) or extend `tools/build.sh` to accept prebuilt `.OBJ` entries.

## Module inventory

From [binary-map.md](binary-map.md), the 23 code modules follow `_TEXT` (`00000`–`03D60`, 15,712 bytes, `C0M.OBJ` + `CM.LIB`). Frames are paragraph values; starts are linear offsets into `work/keen4.bin` (`?` indicates no `push bp; mov bp,sp` prologue).

### Code modules (`03D60`–`1F210`, 111,792 bytes)

| # | Frame | Start | End | Size | Role | Likely sibling / notes |
|---:|-------|-------|-------|------:|------|------------------------|
| 1 | `03D6` | `03D60` | `04461` | 1,793 | Game logic | 68 far calls in, 99 relocs |
| 2 | `0446` | `04461` | `061B6` | 7,509 | Game logic | Touches EGA `3C4h`/`3CEh`, `int 10h`/`0Ah` |
| 3 | `061B` | `061B6` | `07159` | 4,003 | Game logic | 148 relocs |
| 4 | `0715` | `07159` | `096CC` | 9,587 | Game logic | 79 far calls in, 310 relocs |
| 5 | `096C` | `096CC` | `0A335` | 3,177 | Game logic | Touches EGA `3C4h`/`3CEh`, `int 10h`/`0Ah` |
| 6 | `0A33` | `0A335` | `0BD7E` | 6,729 | Game logic | 169 far calls in, 18 targets |
| 7 | `0BD7` | `0BD7E` | `0DE5B` | 8,413 | Game logic | 21 far calls in, 111 relocs |
| 8 | `0DE5` | `0DE5B` | `0EE55` | 4,090 | Game logic | 30 far calls in |
| 9 | `0EE5` | `0EE55` | `0FFD6` | 4,481 | Game logic | 201 relocs |
| 10 | `0FFD` | `0FFD6` | `10D58` | 3,458 | Game logic | 11 far calls in, 90 relocs |
| 11 | `10D5` | `10D58` | `11F80` | 4,648 | Game logic | 9 far calls in, 93 relocs |
| 12 | `11F8` | `11F80` | `12FC1` | 4,161 | Game logic | 11 far calls in, 82 relocs |
| 13 | `12FC` | `12FC1` | `14B4D` | 7,052 | Resource cache (`CA_*`) | `ID_CA.C` (`CA_FarRead`, `CA_CacheMap`, `CAL_CacheSprite`) |
| 14 | `14B4` | `14B4D?` | `15B2F` | 4,066 | Input (`IN_*`) | `ID_IN.C` (starts with `INL_KeyService` interrupt handler) |
| 15 | `15B2` | `15B2F` | `16A98` | 3,945 | Memory manager (`MM_*`) | `ID_MM.C` (`MM_GetPtr`, `MM_SetPurge`, `MML_UseSpace`) |
| 16 | `16A9` | `16A98` | `1879D` | 7,429 | Screen refresh (`RF_*`) | `ID_RF.C` (`RF_NewMap`, `RF_PlaceSprite`, `RFL_AnimateTiles`) |
| 17 | `1879` | `1879D?` | `18C82` | 1,253 | Screen refresh asm | `ID_RF_A.ASM` (EGA `3C4h`/`3CEh`; 3 zero alignment bytes) |
| 18 | `18C8` | `18C82` | `19852` | 3,024 | Sound (`SD_*`) | `ID_SD.C` (`SD_PlaySound`, `SDL_ALPlaySound`) |
| 19 | `1985` | `19852` | `1ADAB` | 5,465 | User interface 1 (`US_*`) | `ID_US_1.C` (`US_CPrintLine`) |
| 20 | `1ADA` | `1ADAB` | `1D52E` | 10,115 | User interface 2 (`USL_*`) | `ID_US_2.C` (`USL_ConfirmComm`, `USL_HandleComm`) |
| 21 | `1D52` | `1D52E?` | `1D573` | 69 | User interface asm | `ID_US_A.ASM` (`int 21h`) |
| 22 | `1D57` | `1D573` | `1E584` | 4,113 | Video (`VW_*`) | `ID_VW.C` (302 far calls in, EGA/VGA ports) |
| 23 | `1E58` | `1E584` | `1F210` | 3,212 | Video asm | `ID_VW_AE.ASM` (EGA/CRTC/MDA ports `3B4h`–`3DAh`) |

### Data regions (`1F210`–`3DCA0`)

- **Far data (`1F210`–`2F350`, 65,856 bytes):** Static text/tables (`1F210`–`20320`), unidentified table (`20320`, 4,016 B), `AUDIOHED` (`212D0`, 656 B), `EGAHEAD` (`21560`, 14,256 B), `MAPHEAD` (`24D10`, 23,408 B), and two zero-filled far BSS arrays (`2A880` 4,752 B, `2BB10` 14,400 B).
- **DGROUP (`2F350`–`3DCA0`, frame `2F35`, 59,728 bytes):** `C0M` `_DATA` (`0000`–`00AA`), module initialized data and strings (`00AA`–`74E0`, including Huffman dictionaries at `6686` and `6A86`, 1,024 bytes each), BSS (`74E0`–`E8C8`, 29,672 bytes), and `_BSSEND` + 128-byte stack (`E8C8`–`E950`, `SS:SP = 3DC2:0080`).

## Execution stages

### Stage 1: Disassembly tooling and static scaffolding

1. Write a helper script in `tools/` (using Capstone at `/Users/valentin/projects/dosgames/Reachfor/compiler/venv/bin/python`) that disassembles a specified linear range of `work/keen4.bin`, annotating:
   - Relocation sites from `work/KEEN4U.EXE` (marking far call targets to module/offset and segment references to DGROUP or far data frames).
   - Known `CM.LIB` calls using addresses in `work/hits_bc31.txt`.
   - Near DGROUP data/string references (`mov reg, imm` / `push imm` matching printable strings or tables in `2F350`–`36830`).
   - Internal function entry points (`push bp; mov bp,sp` and intra-module `push cs; call near` `0E E8` targets).
2. Extract static binary assets from `work/keen4.bin` into `src/` (or generate `.ASM`/`.OBJ` wrappers) for `AUDIOHED` (`212D0`), `EGAHEAD` (`21560`), `MAPHEAD` (`24D10`), and the two Huffman dictionaries (`2F350 + 6686`, `2F350 + 6A86`).
3. Create `src/` and initialize `src/modules.txt` with the 23 modules in link order (`03D60` through `1E584`).

### Stage 2: Assembly modules (3 modules, 4,534 bytes)

Start here to lock down `TASM_OPTS` and segment/group conventions:

1. **Module 21 (`1D52E`, 69 bytes, `ID_US_A.ASM`):** Smallest module in the image. Use `work/ref/keen/id_us_a.asm` and `work/ref/Catacomb3D/ID_US_A.ASM` as structural guides. Verify segment name/class/alignment, `TASM` flags (`/MX /ZI /O` vs. `/MX /O`), and byte-exact match via `tools/objdiff.py`.
2. **Module 17 (`1879D`, 1,253 bytes, `ID_RF_A.ASM`):** Compare against `work/ref/keen/id_rf_a.asm` and `work/ref/Catacomb3D/ID_RF_A.ASM`. Check the 3 zero padding bytes at the end (`18C7F`–`18C81`) to confirm whether `ID_RF_A.ASM` uses `PARA` or `DWORD` segment alignment or explicit padding.
3. **Module 23 (`1E584`, 3,212 bytes, `ID_VW_AE.ASM`):** Compare against `work/ref/keen/id_vw_ae.asm` and `work/ref/Catacomb3D/ID_VW_AE.ASM` (EGA-specific video assembly).

### Stage 3: `ID_*` engine C modules (8 modules, 45,155 bytes)

Match in order of increasing size and complexity, using `work/ref/keen/` and `work/ref/Catacomb3D/` as baselines for types, headers, and function decomposition:

1. **Smallest engine modules first (to settle remaining BCC flags):**
   - Module 18 (`18C82`, 3,024 B) — `ID_SD.C`
   - Module 15 (`15B2F`, 3,945 B) — `ID_MM.C`
   - Module 14 (`14B4D`, 4,066 B) — `ID_IN.C` (note leading interrupt service routine without standard stack frame)
   - Module 22 (`1D573`, 4,113 B) — `ID_VW.C`
   During these first modules, resolve the open compiler flags in [compiler-options.md](compiler-options.md): `-Z` (register reload suppression), `-r` (register variables), `-K` (unsigned char vs. explicit `unsigned char`), `-k-` (for `ID_IN` ISR or `#pragma` / `-k` overrides), and `-O*` sub-flags.
2. **Remaining engine modules:**
   - Module 19 (`19852`, 5,465 B) — `ID_US_1.C`
   - Module 13 (`12FC1`, 7,052 B) — `ID_CA.C`
   - Module 16 (`16A98`, 7,429 B) — `ID_RF.C`
   - Module 20 (`1ADAB`, 10,115 B) — `ID_US_2.C`

### Stage 4: Game logic C modules (Modules 1–12, 62,103 bytes)

1. Identify the role and probable filename of each of Modules 1–12 before writing code by dumping their DGROUP string references, far-call adjacency graph, and `work/ref/keen/kd_*.c` module breakdown.
2. Match from smallest/most isolated to largest:
   - Module 1 (`03D60`, 1,793 B), Module 5 (`096CC`, 3,177 B), Module 10 (`0FFD6`, 3,458 B)
   - Module 3 (`061B6`, 4,003 B), Module 8 (`0DE5B`, 4,090 B), Module 12 (`11F80`, 4,161 B), Module 9 (`0EE55`, 4,481 B), Module 11 (`10D58`, 4,648 B)
   - Module 6 (`0A335`, 6,729 B), Module 2 (`04461`, 7,509 B), Module 7 (`0BD7E`, 8,413 B), Module 4 (`07159`, 9,587 B)

### Stage 5: Far data, DGROUP, and link layout

1. **Far data (`1F210`–`2F350`):** Reconstruct far text/level/dialog tables (`1F210`–`20320`), identify the 4,016-byte table at `20320`, link `AUDIOHED`/`EGAHEAD`/`MAPHEAD`, and verify the two far BSS arrays (`2A880`, `2BB10`) align at their exact paragraph frames.
2. **DGROUP (`2F350`–`3DCA0`):** Match initialized data (`00AA`–`74E0`) in module link order and source declaration order, and match BSS (`74E0`–`E8C8`), remembering that BCC emits uninitialized globals in **reverse** declaration order.
3. **Linker settings (`TLINK_OPTS`):** Verify `/c /i /x` (and test `/P` vs. `/P-` if code segment packing or far-to-near rewrites differ on any module), stack size (`128` bytes -> `SS:SP = 3DC2:0080`), and any trailing/alignment padding.

### Stage 6: Full verification

1. Run `tools/build.sh` and `python3 tools/progress.py`.
2. Confirm `python3 tools/verify.py build/KEEN4.EXE` outputs `RESULT: MATCH` (identical image, header values, 2,929 relocations, and packed SHA-256 matching `game/KEEN4.EXE`).
3. Smoke-test `build/KEEN4.EXE` (and its packed output) inside DOSBox with the game data files in `work/run/`.

## Per-function matching loop and BCC 3.1 notes

For each function inside a module:

1. Disassemble the function bytes from `work/keen4.bin`, noting prologue/epilogue, stack slots (`[bp-N]`), register variables (`si`, `di`), and call targets.
2. Implement the function in the module's `.C` or `.ASM` file in the exact order it appears in the image (including `static` functions, which have no `PUBDEF` symbol and are called via `0E E8`).
3. Compile with `tools/dos.sh` and inspect with `tools/objdiff.py work/keen4.bin build/<MOD>.OBJ <HEX_ADDR> -v`.
4. Iterate on source idioms (declaration order, `for` vs. `while`, `register` hints, signed vs. unsigned types, pointer vs. array indexing, `switch` shapes) until `objdiff.py` reports `MATCH` for every function in the module.

Key compiler and linker behaviors already verified in Phase 4:

- **Base flags:** `bcc -c -mm -G -O -K -f-` (`-G` emits `add sp,2` instead of `pop cx`; `-O` removes redundant `jmp $+2` before epilogues; `-a` is off; `-1` is off; `-N` is off; `-d` is likely off; `-k-` is likely off globally).
- **Intra-module vs. inter-module calls:** Calls within the same `.C` file compile as `0E E8` (`push cs; call near`); calls to other modules compile as `9A` (`call far`), which TLINK may rewrite to `90 0E E8` if placed in the same physical segment.
- **Data ordering:** Initialized globals stay in source order; uninitialized globals (BSS) are emitted in reverse declaration order.
- **Code alignment:** Code segments are byte-aligned regardless of `-a`.
- **TLINK `/i`:** Writes BSS and stack zeros into the load image and sets `minalloc = 0`, matching `work/KEEN4U.EXE`.
