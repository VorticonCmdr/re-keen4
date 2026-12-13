# Stage 5 — DGROUP & far-data reconstruction

Working notes for turning the image's data into byte-exact linkable source.
Complements the static overview in [binary-map.md](binary-map.md); this file is
the *actionable* layer (what C/data each module must declare, and in what order).

## Addressing

| View | Value |
|------|-------|
| DGROUP frame | `2F35` (paragraph) |
| DGROUP linear base | `0x2F350` |
| DGROUP offset → linear | `0x2F350 + off` |
| BSS begins | DGROUP offset `0x74E0` (linear `0x36830`) |
| BSS end / stack | `0xE8C8` / `SS:SP = 3DC2:0080` |

So a near-data reference `[0x00AA]` in the code is DGROUP offset `0x00AA`,
linear `0x2F3FA`. Everything below `0x74E0` is **initialized** data that must be
emitted byte-for-byte by the source; `0x74E0`+ is zeroed BSS.

**Code references to DGROUP offsets are relocation-masked** by objdiff (the
compiler emits a fixup for every near-data symbol), so matching a module's *code*
never requires the data offsets to be right. Stage 5 is about the *bytes of the
data segment itself*, which the linker lays down from each module's declarations.

## Layout rule (confirmed)

Initialized data appears **per module, in link order, and within a module in
source-declaration order** (strings/const tables interleaved as declared). BSS
globals, by contrast, come out in **reverse** declaration order (noted in
binary-map.md). Evidence: the block at `0x00AA`+ is exactly module 1's data —
its `ParmStrings` table, then its string literals and const tables, in the order
module 1's functions use them (`@3DFB`, the EGA-combine routine, `@407D`, `@4401`).

## DGROUP head: `0x0000`–`0x00AA` — C0 `_DATA` (runtime, not ours)

Matches Borland C++ 3.1's `C0M.OBJ` `_DATA` byte-for-byte:

| Off | Bytes / text |
|-----|--------------|
| `0000` | `00 00 00 00` null-pointer guard |
| `0004` | `"Borland C++ - Copyright 1991 Borland Intl.\0"` |
| `002F` | `"Null pointer assignment\r\n\0"` |
| `0048` | `"Divide error\r\n\0"` |
| `0056` | `"Abnormal program termination\r\n\0"` |
| `0074`–`009A` | runtime scratch (zero in image) |
| `009A` | `c8 e8 c8 e8` — heap pointers (`= _BSSEND 0xE8C8`, twice) |
| `009E`–`00AA` | zero |

## DGROUP `0x00AA`+ — module 1 (`K4_MOD01`) initialized data

### `ParmStrings` table @ `0x00AA`
Array of near `char*` the parm-scan in `@3DFB` passes to `US_CheckParm`:

```
00AA: 00b6 00bb            -> { &"JERK", &"" }     (US_CheckParm table, ""-terminated)
00AE: 0100 0105 010c 0111  -> { &"easy", &"normal", &"hard", &"" }  (a SECOND table)
```

Strings that back them, in order (this is the source-declaration order):

| Off | String | Used by |
|-----|--------|---------|
| `00B6` | `"JERK"` | `@3DFB` parm-scan (sets flag `[0x7A96]` when an arg is **not** matched) |
| `00BB` | `""` | table terminator |
| `00BC` | `"TED5.EXE"` | (early copy) |
| `00C5` | `"TED5.EXE"` | |
| `00CE` | `"/LAUNCH"` | |
| `00D6` | `"windows"` ×2 | |
| `00E6` | `"TED5.EXE"`, `"TED5.EXE"`, `"/LAUNCH"` | `@407D` `execlp()` → run TED5 |
| `0100` | `"easy"`,`"normal"`,`"hard"` | difficulty table @ `0x00AE` |
| `0112` | `"EGAGRAPH.CK4"`, `"Combining EGA1.CK4 and EGA2.CK4 into EGAGRAPH.CK4..."` | EGA-combine routine |
| `0151` | `"EGA1.CK4"`,`"EGAGRAPH.CK4"`,`"Can't rename EGA1.CK4!"`,`"EGAGRAPH.CK4"`,`"Can't open EGAGRAPH.CK4!"`,`"EGA2.CK4"`,`"Can't find EGA2.CK4!"`,`"EGA2.CK4"` | EGA-combine |
| `01CE` | `"DEMO"`, `"JOYPAD"` | `@4401` parm checks → flags `[0x7AF4]`,`[0x7A9A]` |
| `01DA` | `"Demo loop exited???"` | `@4401` `Quit()` |

### Const tables @ `0x01EF`–`0x0243` (module 1)
| Off | Bytes | Likely role |
|-----|-------|-------------|
| `01EF` | `01 02 03 04 10 06 07 1f×8 00` | 15-byte map/colour table |
| `0200` | `0068 0069 006a 006b` | 4-word lookup |
| `0209` | `18 18 07 01 01 01 01 11×4 13×4` | EGA plane/colour table (A) |
| `021A` | `…13 13 13 18` | EGA plane/colour table (B) |
| `022A` | `ff 7f 3f 1f 0f 07 03 01` | left-edge pixel masks |
| `0233` | `80 c0 e0 f0 f8 fc fe` + `01 02 04 08 10 20 40 80` | right-edge + bit masks |

### More module-1 strings
`0244 "DEMO?.CK4"`, `024E "Game Over!"`, `0259/0279 "Not enough memory\nto load game!"` (×2),
`0299 "DEMO"`, `029E "  Record a demo from level(0-21):"`, `02C0 "  Save as demo #(0-9):"`,
`02D7 "EndDemoRecord:  Cannot write demo file!"`, `02FF "You didn't make it past"`,
`0317 "Try Again"`, `0321 "Exit to Shadowlands"`, …

## Far data `0x1F210`–`0x2F350` — strategy

Mapped in binary-map.md. Reconstruction split:

* **C-source tables** (hand-written `far` data in the game modules):
  level-name pointers (`1F520`+), entry/dialogue texts, the scan-code→ASCII
  tables (`1FB60`,`1FBE0`), the small far-pointer structure tables (`1FD10`–
  `20320`). These come out of the module that declares them.
* **Resource headers = binary includes** (NOT C source): `AUDIOHED` (`212D0`,
  656 b), `EGAHEAD` (`21560`, 14 256 b), `MAPHEAD` (`24D10`, 23 408 b). These
  are the shipped `*.CK4` header blobs; id's build turns them into OBJs (a
  BINOBJ-style step) and links them. Stage 6 must reproduce that OBJ-from-binary
  link so the bytes and the segment frames land exactly.
* **Huffman dictionaries** (`6686`,`6A86` in DGROUP, 1 KB each) — also binary,
  from the Huffman build.
* **Far BSS** `2A880` (`grneeded`, 4 752 b, 1/chunk) and `2BB10` (14 400 b):
  zero-filled `far` arrays; must land at their exact paragraph frames (the
  linker `/i` clue — trailing zero segments are written out, not min-alloc'd).
* **`0x20320` (4 016 b): still unidentified.** 4016 = 251×16 or 1004×4; sits
  between the far-pointer structure tables and AUDIOHED. Candidate: a per-tile
  or per-sprite attribute table. Open.

## Open questions → next steps

1. **Confirm `ParmStrings`/`US_CheckParm` semantics** (why `[0x7A96]` is set on a
   *non*-match): a DOSBox breakpoint at `@3DFB`'s `US_CheckParm` call, or stepping
   `mod19:05F3`, would settle it. Ghidra on the **unpacked** image (the current
   ckeen4 project has only the LZEXE-*packed* `KEEN4.EXE`, unanalyzed) would give
   data xrefs across the whole segment.
2. Reconstruct module-1 data by writing `K4_MOD01.C`'s declarations in the order
   above; the code (`@3DFB` etc.) and this data are produced by the same source.
3. Decide the BINOBJ link recipe for the three resource headers; prototype in a
   Stage-6 link test.
4. Identify the `0x20320` table.

## RESULT: module-1 `_DATA` matches (0xAA–0x1EE, 324 B, DIFFS=0)

Defining `ParmStrings` and `SkillStrings` as `static char *[]` tables, each
declared right before its using function (ParmStrings near the top before the
parm-scan; SkillStrings immediately before `DemoLoop`), reproduces the image's
string pool exactly.

**Layout rule (confirmed):** bcc groups initialized pointer ARRAYS at the start
of `_DATA` in *declaration* order (ParmStrings 0xAA, SkillStrings 0xAE — even
though SkillStrings is defined far below), then emits STRING LITERALS in
*reference/token* order (JERK/"" → launch strings → easy/normal/hard/"" →
EGAGRAPH…). Match by placing each `static` table just above its caller, per the
`work/ref/keen/*.c` sibling pattern.

Harness: `scratchpad/chkdata.py <OBJ> <dgroup_off>` extracts the OBJ `_DATA`
segment, masks relocation (pointer) slots, and compares against
`keen4.bin[0x2F350+off]`. Next: the const tables at `0x1EF`–`0x243` and the
string block from `0x244` (both land as more module-1 globals are declared).

## Correction: main-init far writes are grneeded marking (not DGROUP tables)

`@3DFB` does `es = 0x2A88; or byte es:[chunk], dl` for chunks 3, 0x209, 0x20a,
0x7a, 0x7b (the `[0x7b6e]` lock-flag bit).  es points at the **far** segment
`0x2A88`, confirming `2A880 = grneeded` (1 byte/graphics-chunk, Stage-5 far BSS).
These are NOT the DGROUP const tables at `0x1EF`–`0x243`; the offsets are chunk
numbers into grneeded.

So the DGROUP const tables (`0x1EF` colour/map, `0x200` word lookup, `0x209`/
`0x21A` EGA plane tables, `0x22A`/`0x233` pixel masks) are **not referenced by
any direct `[off]` load in the visible module-1 code (0x3D60–0x4461)** — they are
reached via a stored near pointer or by a module-1 function not yet
reconstructed.  Placing them byte-exact in `_DATA` is therefore gated on
identifying that accessor (Stage-4/Stage-5 entanglement): a plain `static` array
only lands in `_DATA` when referenced, and its position follows token order.
Next: trace which near pointer global is initialized to `0x1EF`/`0x209` (grep the
image for `mov word [ptr], 0x1ef` / `0x209`), which names the accessor.

## Scope survey (enabled-module `_DATA`)

progress.py measures the **code** segment only; it says nothing about DGROUP
data.  Current initialized `_DATA` defined per enabled module:

| module | _DATA B | status |
|--------|--------:|--------|
| K4_MOD01 | 324 | **matched** (0xAA–0x1ED, DIFFS=0) |
| K4_MOD02 | 0 | const tables (0x1EF–0x243) + strings undefined |
| K4_MOD03 | 10 | partial |
| K4_MOD04 | 129 | partial |
| K4_MOD05 | 123 | partial |
| K4_MOD10/11/12 | 0 | undefined |
| ID_CA/IN/MM/RF/SD/US_1/VW | 367/847/349/676/143/918/285 | present, unverified vs image |
| ID_VW_A.ASM | 5818 | present (far tables in the asm wrapper) |

Total defined ≈ **9,991 B** of the ~29,750 B initialized DGROUP region
(`0xAA`–`0x74E0`).  So ~20 KB of DGROUP data is still unreconstructed, and only
module 1's is verified byte-exact.  Each module's data is reconstructed the same
way (static tables just above their callers; strings follow in reference order)
and verified with `chkdata.py <OBJ> <cumulative_dgroup_off>`.

CAVEAT: progress.py uses objdiff `--resync`, which realigns streams and so can
report a function as matching even when instructions are **reordered** (e.g.
K4_MOD01 Quit's `screen=g_a06d` placement).  Strict byte-exactness — the real
`RESULT: MATCH` requirement — must be confirmed at the Stage-6 link, or with a
strict per-function byte compare.

## Module-2 DGROUP data map (0x1EE–0x24D+)

Module 2 (`K4_MOD02.C`, code 0x4461–0x61B6) currently emits **0 bytes** of
`_DATA` — every table/string is an extern.  Image layout of its const-table
block, then strings:

| off | table | bytes | accessor |
|----:|-------|-------|----------|
| 0x1EE | colour/remap[16] | `00 01 02 03 04 10 06 07 1f×8` | not a disp16 ref — ptr/asm |
| 0x200 | `chunkTable`[4] (word) | `0068 0069 006a 006b` | ExpandSprite `[reg+0x200]` @0x44ca |
| 0x209 | planeA[15] | `18 18 07 01 01 01 01 11×4 13×4` | not disp16 — EGA plane (BlitHud/Scale inline asm?) |
| 0x21a | planeB[15] | `18 18 07 01 01 01 01 11×4 13 13 13 18` | ditto |
| 0x22a | `g_22a` OR-mask[8] | `ff 7f 3f 1f 0f 07 03 01` | CompileMask `mask\|=g_22a[si]` @0x4b7e/0x4df1 |
| 0x232 | `g_232` AND-mask[8] | `00 80 c0 e0 f0 f8 fc fe` | CompileMask `mask&=g_232[si]` @0x4bbc/0x4e2e |
| 0x23a | bitmask[8] | `01 02 04 08 10 20 40 80` | not disp16 — ptr/asm |

Then strings from 0x244 in reference order: `DEMO?.CK4`, `Game Over!`,
`Not enough memory\nto load game!` (×2), `DEMO`, `  Record a demo from
level(0-21):`, `  Save as demo #(0-9):`, `EndDemoRecord:  Cannot write demo
file!`, `You didn't make it past`, `Try Again`, `Exit to Shadowlands`,
`Insufficient memory\nto load level!`, `GameLoop: Insufficient…`.

To reconstruct: declare all seven tables as `static` arrays at the TOP of
K4_MOD02.C in this order (they precede every string at 0x244), with word-align
pads between them as the image shows (00-fill at 0x1FE, 0x208, 0x218, 0x229,
0x242).  **Blocker:** colour/planeA/planeB/bitmask have no disp16 refs, so the
code must name them for bcc to emit them (unreferenced statics are stripped under
-O).  Next: disassemble BlitHudSprite/ScaleSprite inline-asm (0x458A/0x472A) to
find how the EGA plane tables and bitmask are addressed, then wire the names in.

### Module-2 hidden-table accessors (update)
- colour (0x1EE): `mov dx, 0x1ee` @0x5d94 — address taken as a near pointer.
- bitmask (0x23a): `mov ax, [0x23a]` @0x5175 — moffs word load (first entry / base).
- planeA (0x209) / planeB (0x21a): **no raw ref in module-2 code** — reached via a
  computed base pointer (likely `ptr = &planeA; ptr[row*0x11 + col]` or inline
  asm with a running register). Needs a data-flow trace from the sprite-plane
  code (BlitHudSprite/ScaleSprite) to name them. This is the remaining obstacle
  to defining module-2's const block byte-exact.

### Correction: 0x208/0x219 are EGA palette tables, not "plane tables"
Reconstructing module-2 fn @0x4E8E showed `mov dx,0x219; mov ax,0x1002; int 0x10`
— BIOS set-all-palette-registers with ES:DX -> a **17-byte** palette+overscan
table. So:
- 0x208 palette1[17]: `00 18 18 07 01 01 01 01 11 11 11 11 13 13 13 13 00`
- 0x219 palette2[17]: `00 18 18 07 01 01 01 01 11 11 11 11 13 13 13 18 00`
  (differ only in colour 15: 0x13 vs 0x18 — a highlight/flash variant)
Referenced by ADDRESS (es:dx) in the INT 10h call, not indexed — which is why
no disp16 ref exists. These + the mask/bitmask tables are reached by module-2
functions that are **not yet written** (@0x4E8E palette-fade, and others through
0x61B6). So module-2 DATA stays blocked on writing module-2 CODE.

## Stage-5 progress + corrections (this session)

**Tooling:** `tools/ddiff.py <OBJ> <dgroup_off_hex> [seg]` now exists (committed) —
byte-compares an OBJ data segment vs image DGROUP (base 0x2F350), masking reloc
slots. The `_TEXT`-counterpart of fdiff. (The old scratchpad chkdata.py is gone.)

**Verified byte-exact (DIFFS=0):**
- K4_MOD01 `_DATA` @0xAA, 324 B (0xAA..0x1ED).
- K4_MOD02 `_DATA` @0x1EE, 84 B (0x1EE..0x241) — the 7 const tables (pal_1ee[18]
  incl the 0x1FF word-align zero, chunkTable[4]w, pal_208[17], palette2[17],
  g_22a[8], g_232[8], g_23a[4]w). Defined file-scope in DGROUP order; code stays
  byte-exact. **Module 2 DGROUP data is COMPLETE.**
- K4_MOD03 `_DATA` @0x244, 10 B ("DEMO?.CK4\0") — matches, but INCOMPLETE.

**CORRECTION to the earlier "module-2 string pool" note:** the strings at 0x244
(DEMO?.CK4, Game Over!, Record a demo, Try Again, Exit to Shadowlands, ...) are
**K4_MOD03's data, not module 2's**. Module 2 emits only its 84-byte const block.
The 2 bytes at 0x242-0x243 are inter-module link padding (module 3's data word-
aligns to 0x244).

**The recurring string-pool task:** a module's string literals land in `_DATA` in
reference (token) order ONLY when the code contains them as INLINE literals. Many
reconstructed modules currently reference strings via `extern char g_xxxx[]`
(e.g. K4_MOD03 has its strings only in `//` comments + externs), so they don't
emit. Reconstructing each module's string pool = replace the extern refs with the
inline literals at their use sites, in order, then `ddiff` extends the match. Code
bytes are unaffected (a literal and a near-ptr extern both compile to a reloc-
masked disp16 push).

**Remaining Stage-5 roadmap (per module, cumulative offset):** const tables (define
file-scope) + string pool (inline literals) for modules 3-12 and the ID_* engine
modules (several already have _DATA present but UNVERIFIED vs image); then the
resource-header binary includes (AUDIOHED 0x212D0 / EGAHEAD 0x21560 / MAPHEAD
0x24D10 via a BINOBJ step) and the far-BSS frames (grneeded 0x2A880, 0x2BB10).
Verify each with `ddiff <OBJ> <cumulative_off>`; the exact inter-module offsets
firm up at the Stage-6 link.

## Stage-5 progress update 2 (modules 3-6 data)

DGROUP near-data verified byte-exact (ddiff, cumulative from 0xAA):
| module | range | bytes | content |
|--------|-------|------:|---------|
| MOD01 | 0xAA..0x1ED | 324 | ParmStrings/skill/strings (done earlier) |
| MOD02 | 0x1EE..0x241 | 84 | 7 const tables (palettes/masks/chunkTable) |
| MOD03 | 0x244..0x393 | 336 | 13-string pool (inlined) |
| MOD04 | 0x394..0x715 | 898 | g_394 byte var + song table g_396[20] + 58 strings |
| MOD05 | 0x716..0x79A | 133 | artchunks[5] + 5 strings |
| MOD06 | 0x79C..0x89B | 256 | **g_slope[8][16]** (slope Y-offset lookup) -- PARTIAL |

**Method confirmed across modules:** define const/data ARRAYS file-scope in DGROUP
order (they group first), then string literals land in reference order after. Each
string extern `g_XXX[]` = the literal at DGROUP 0xXXX; inline it at its use site and
delete the extern. A non-pointer array must be DEFINED (not extern) or the linker has
an unresolved symbol AND the following strings land early.

**FALSE ALARM resolved:** defining g_slope appeared to "regress" mod6 to 13/39 via
objdiff --resync, but that 13/39 is the pre-existing F_B0D0 keystone DESYNC (resync
cannot measure past the 6B-short fn). Per-symbol fdiff confirms the g_slope-using
functions (ClipToWalls, F_A4CF/A60A/A799) stay non-reloc=0. Defining a DGROUP array
does NOT change reloc-masked code. Always verify mod2/mod6/ID_US_2 data edits with
per-symbol fdiff, never whole-module --resync.

**MOD06 remaining:** a `statetype` struct @0x89C (30 words: sparse + {0x1902,0x0A33}x3
far-ptr pairs) defined in mod6, extern'd by mod8 (`g_a856->_1c=0x89c` @K4_MOD08.C:16,
used as `((statetype*)p->_1c)->think/_0e`). Must be defined (as the 2nd mod6 array,
after g_slope) for mod6's 2 inline strings ("FullClipToWalls: Bad obclass" @0x8D8,
"Object with bad state!" @0x8F5) to land correctly and to resolve mod8's extern. The
{0x1902,0x0A33} pairs are likely think/contact/react far function pointers (relocs) --
needs the statetype field layout + which fns, so defer to focused work.

**Next modules:** MOD07 data starts after mod6's data (~0x90C, after the 2 strings).
Then MOD08-12, then the ID_* engine modules (their _DATA is present but UNVERIFIED vs
image -- ddiff each at its cumulative offset once upstream modules are complete), then
resource-header binary includes (AUDIOHED/EGAHEAD/MAPHEAD) + far-BSS frames.

## Module 6 data COMPLETE (2026-12-13): statetype pair @0x89C/0x8BA
Defined the two statetypes that sit between g_slope and module 6's strings:
- g_state89c (0x89C, 30B): all zero except _04=0x0002.
- g_state8ba (0x8BA, 30B): _04=0x0002; think/_10 = far &F_BC32; contact+react /_14 =
  {F_BC32,F_BC32} (far). Changed statetype._14 from `word[4]` to `void(far *[2])()` so the
  initializer emits the far-pointer relocations the image has (ddiff masks them). struct
  stays 30B; _14 is only ever used on objtype in code, so no code change.
Module 6 _DATA now ddiff DIFFS=0 over 368B (0x79C..0x8EC: g_slope 256 + 2 statetypes 60 +
strings). Code unaffected (objdiff still matches all functions up to the F_B0D0 keystone).

## DGROUP data is reloc-dense (855 far pointers) -> use a reloc-driven data OBJ generator
Counted from work/KEEN4U.EXE's DOS relocation table (verify.py-style parse):
- code 0..1F210: 2030 relocs (far-call segments -- handled by code recon + alias_inject)
- far-data 1F210..2F350: 44 relocs
- DGROUP-data 2F350..36830: **855 relocs** (offsets 0x8CC..0x6F94)
- (reloc @0x8CC validates the table: it is module 6's g_state89c think-pointer, already
  reconstructed as real C -- so the table is accurate and directly usable.)

### Why per-module hand-written C is impractical here
Game modules 7-12 initialized data is dominated by statetype/objtype tables whose
think/contact/react fields are FAR pointers into each module's own _TEXT (e.g. module 7
@0x990: seg 0x0BD7 = K4_MOD07_TEXT, offsets 0x0395/0x14A9/0x1AA2...). 855 such pointers
across the game modules, each needing its target function named, is a huge manual effort.
Module 7 alone: int direction tables (0x90C-0x98C, scalar, easy) THEN a long statetype table.

### Recommended: tools/gen_data_obj.py (reloc-table-driven, mechanical, byte-exact)
Emit ONE K4_DATA.OBJ covering game-module DGROUP data (0x90C up to the engine _DATA start),
linked at list position 7 (modules 7-12 contribute empty _DATA, so it lands exactly at 0x90C):
1. LEDATA = the exact image bytes for the region (so every NON-reloc byte, incl. pointer
   OFFSET words, is byte-exact by construction -- ddiff checks offsets, masks segments).
2. At each of the region's reloc slots (from the DOS table), emit a segment-only BASE FIXUPP
   (OMF loc type 5) so the slot becomes a relocation (matches verify.py's reloc-target set)
   while the image's offset word is preserved. Frame/target = the slot's target segment,
   referenced by an EXTDEF to any public in it (code segs have F_* publics; map seg->module
   via segmap). A segment-only fixup needs only the target segment, not the exact symbol.
3. PUBDEF (DGROUP group index, per the near-data rule) every undefined g_/cfg_/in_ data
   symbol at its (offset - region_base) in the LEDATA segment. Drop those from K4_STUBS.C.
This is byte-exact by construction and avoids naming 855 pointer targets. Engine-module
(13-23) _DATA must then be verified/positioned the same way (ddiff), plus _BSS and the
far-data + resource headers (AUDIOHED/EGAHEAD/MAPHEAD as prebuilt .OBJ). Then drop K4_STUBS.C.

## Per-module _DATA/_BSS census (from build/*.OBJ) -- what is actually missing
Game 1-6 (hand-reconstructed, ddiff=0): 324/84/336/898/133/368 B.
Game 7-12 (STUBBED, the real gap): 1/26/8/~0 B -- their data is in K4_STUBS.
Engine 13-23 (PRESENT but UNVERIFIED vs image): ID_MM 14749, ID_VW_A 5818, ID_CA 5118,
ID_US_2 3077, ID_IN 1267, ID_US_1 918, ID_RF 676, ID_VW 285, ID_US_A 258, ID_SD 143 B
(+BSS: ID_CA 9956, ID_RF 7276, ID_MM 94 ...). Engine _DATA totals ~32 KB.

CAUTION: ~32 KB of engine _DATA is suspiciously large (ID_MM's 14.7 KB especially) and the
sum exceeds a plausible _DATA span (BSS starts ~0x74E0). So the engine _DATA is NOT yet
confirmed byte-exact or correctly positioned -- it must be ddiff'd region by region once the
game 7-12 gap is filled and the layout settles. Do not assume engine data is done.

Also: the game/engine DGROUP boundary is NOT cleanly derivable from reloc target segments
(DGROUP data cross-references far-data and many code segments), so the data generator should
cover a region bounded by verified ddiff, not by a guessed module boundary.

## DONE: game-module (7-12) DGROUP data block is byte-exact (tools/gen_data_obj.py)
tools/gen_data_obj.py emits build/K4_DATA.OBJ = the exact image bytes for DGROUP 0x90C..0x3A52
(12614 B) as one word-aligned _DATA segment + DGROUP PUBDEFs for the 34 named data symbols in
range. Linked right after module 6 (src/modules.txt), it fills the game-module data gap.
VERIFIED: `ddiff build/K4_DATA.OBJ 0x90C` -> non-reloc-DIFFS=0, DIFFS=0.

The 4 near string literals modules 7/8 emitted were externed so they don't double-define:
mod7 (char far*)"" -> (char far*)&g_1424 (g_1424 already existed as int@0x1424 in k4_m7.h --
the "" and g_1424 are the same object); mod8 "99"/"99"/"SpawnShot: Bad dir!" -> g_1846/g_1849/
g_184c. Edited functions stay byte-exact (objdiff: F_D4E5, F_D5AF MATCH; mod8 no mismatches).
build.sh runs gen_data_obj before the link (GEN_DATA=1) and K4_STUBS lost those 34 symbols.

The full 23-module set now LINKS with the game data byte-exact: undefined=0, build/KEEN4.EXE
= 206256 B (DGROUP 45.9KB, under the 64K limit once K4_STUBS BSS arrays were shrunk [64]->[1]).

### Remaining DGROUP work (now the dominant barrier), in order
1. _BSS reconstruction: 244 undefined BSS symbols (offsets >=0x74E0, up to ~0xE886). These are
   uninitialized globals -- reserve the exact bytes in reverse decl order per module. Until
   done, BSS is stubbed at wrong positions so verify.py still shows the whole DGROUP shifted.
2. Engine (13-23) _DATA: re-verify each is byte-exact AND lands at its true offset now that the
   game gap is filled (ID_CA data matched the image @0x3A52, ID_VW_A @0x4FCC -- good signs).
3. far data (0x1F210..0x2F350): 38 KB differing -- resource headers AUDIOHED/EGAHEAD/MAPHEAD
   (prebuilt .OBJ via BINOBJ) + the 4016 B table @0x20320 + the far strings/tables.
4. Phase B of gen_data_obj: add a segment-only BASE FIXUPP at each reloc slot in 0x90C..0x3A52
   so the reloc-target set matches (tools/verify.py step 2); Phase A left those slots un-relocated.
5. The 14 hard fn refs (m2_/us_ statics, mod0_) + the 3 code keystones; then drop K4_STUBS.

## Verification caveat + remaining-size findings (IMPORTANT for next session)
The linked EXE is still SHORTER than the image (197040 vs 253088) because far data and BSS are
incomplete, so the whole load image is SHIFTED. Comparing the built EXE to the image at fixed
linear offsets is therefore meaningless (it shows the game-data slice as "differing" and the
content at a shifted address) -- do NOT use verify.py's byte ranges to judge a single piece
until the build is the correct total size. The AUTHORITATIVE per-piece check is ddiff on the
OBJ (compares the segment's bytes to the image at the right DGROUP offset, link-layout
independent): K4_DATA is confirmed DIFFS=0 that way.

To make the build the right size (and verify.py meaningful), two more generated blobs are
needed, each like gen_data_obj.py:
- **far data (0x1F210..0x2F350, 64 KB, ~25 KB non-zero):** resource headers AUDIOHED@0x212D0,
  EGAHEAD@0x21560, MAPHEAD@0x24D10 (0xABCD magic) + the table @0x20320. Extract image bytes into
  a FAR_DATA-class segment OBJ + PUBDEFs; 44 relocs here need BASE fixups too.
- **_BSS (0x74E0..~0xE8D0, ~29 KB):** 244 undefined g_<hex> symbols. NOTE their nature: engine
  modules already define their BSS with descriptive names (barstep, vscrolledge, UMBbase...),
  so many undefined g_<hex> are the SAME globals referenced by game code under offset-names --
  i.e. a DATA-ALIAS problem (extend alias_inject to data: g_<off> -> the symbol at that DGROUP
  offset), not storage to reserve. Genuine game BSS (no engine equivalent) needs reserving.
  BSS symbol offsets are baked into code as near refs, so each must land at its exact offset.

Then Phase B fixups (game + far reloc slots) + the 3 keystones -> drop K4_STUBS -> MATCH.

## Complete remaining-symbol taxonomy (all 362 undefined classified)
CORRECTION: the engine _DATA is NOT oversized. ID_MM's 14.4KB is a FAR segment (ID_MM5_DATA,
class FAR_DATA), not near _DATA. Far data is PER-MODULE segments of class FAR_DATA
(ID_MM5_DATA 14400, ID_CA5_DATA 4751, ID_US_2's ID_US_2N_DATA, K4_MOD09N_DATA, ...), each
placed in the far region 0x1F210..0x2F350 in link order -- same combine model as DGROUP but a
separate address space. So the near _DATA half is in good shape (game slice byte-exact via
K4_DATA, engine near _DATA small + already defined).

Undefined breakdown (362):
- 34 game-7-12 near DATA  -> DONE (K4_DATA.OBJ, ddiff=0).
- 244 g_<hex> BSS (>=0x74E0) -> data-alias/layout problem (see caveat above).
- 80 named/other, which split into:
  * Resource-header binaries (far): audiohead@0x212D0, EGAhead@0x21560, maphead@0x24D10,
    audiodict, EGAdict (the two ~1KB Huffman dicts). Self-contained binary blobs to wrap as
    FAR_DATA OBJs (BINOBJ-style) -- no C, extract exact bytes from the image.
  * Far tables: fardata_2032 (the 4016B table @0x20320), fdata_2a88, thinktable, arttext,
    introscn, tedlevel/tedlevelnum, dstsegs, scv0..3, scaler_a28f, pal_4eb4, ylook_a5d6,
    yscale_a0dd, leftedge_a0ff, widths, heights, arr*/arrA/arrB.
  * BSS globals (descriptive): g_highscores, g_objarray, g_objfreelist, g_lastobj,
    g_dummyobj, g_tc/g_ltc/g_time/g_lasttimecount, g_memstat, g_rowoff, g_str242,
    g_measure43bc, in_* (joy/keys/scanflag/gate/res), cj_button*, numpages, pagenum, scan,
    showscorebox, nopanflag, oldshooting, vblsyncflag, str/str2, MeasureRtn, GetNewObj, etc.
    Many pair with a g_<hex> alias at the same offset (the 244) -- unify them.
  * fn refs: m2_00d3/01e0/0466/066f/07ec/085d (6 title/demo think statics in K4_MOD02),
    mod0_057D/2d1b/30A0/310A/3172/3caa (6 startup/runtime), GetNewObj/MeasureRtn/TEDDeath.
  * 3 keystones separate (RenderMaskedRow, F_B0D0, F_EDD7).

The far-data resource headers are the most self-contained next step (binary extraction, like
K4_DATA but FAR_DATA class); BSS + descriptive/g_<hex> unification is the larger coupled piece.

## Far-region layout (partial map, groundwork for reconstruction)
Located defined FAR_DATA segments in the image by distinctive-content matching:
  far 0x00000  ID_US_A FAR_DATA    258   (start of far region)
  far 0x00950  ID_IN5_DATA         128
  far 0x009D0  ID_IN6_DATA         128
  far 0x00AD0  ID_IN8_DATA          36
The large module far segments (ID_MM5_DATA 14400, ID_CA5_DATA 4751) are mostly ZEROS
(far-BSS-like buffers) so they have no distinctive window to locate -- they occupy space but
carry little content. The real undefined content is the resource headers (audiohead@0x212D0=
far 0x20C0, EGAhead@0x21560=far 0x2350, maphead@0x24D10=far 0x5B00) + audiodict/EGAdict +
tables (fardata_2032 etc.). Far layout is per-module FAR_DATA in link order, same model as
DGROUP: a gap-filling blob (like gen_data_obj) plus the modules' own far segments positioned
by link order. Reconstructing it is a coherent multi-step effort (map every segment's order,
wrap the resource-header binaries, verify by far-offset ddiff) -- the next coherent unit after
this session.

## Resource-header extents (determined from image structure)
- AUDIOHEAD @0x212D0: 164 ascending 32-bit chunk offsets = 656 B, ends 0x21560.
- EGAHEAD   @0x21560: 4752 ascending 24-bit (3-byte) chunk offsets = 14256 B, ends 0x24D10.
- MAPHEAD   @0x24D10: 0xABCD RLEW magic + 32-bit map offsets (~402 B).
- audiodict / EGAdict (256-node x 4-byte Huffman tables, ~1024 B each) + introscn/arttext/
  tedlevel and the other far tables: extents still to pin (before 0x212D0 and after MAPHEAD).
These are binary blobs to wrap as FAR_DATA OBJs with exact image bytes. Positioning is by
link order within the far region (coupled, same as DGROUP) -- the whole far region must be
reconstructed as one coherent unit for it to be byte-exact and correctly placed.

## KEY FINDING: module far segments are mostly ZERO buffers (far-region strategy simplified)
Located every content-bearing far segment; result:
  CONTENT: ID_US_A FAR_DATA @far 0x0 (258), ID_IN5 @0x950 (128), ID_IN6 @0x9D0 (128),
           ID_IN8 @0xAD0 (36)   -- ~550 bytes total
  ZERO (uninitialized buffers, can't/needn't locate by content):
           ID_MM5_DATA 14400, ID_CA5_DATA 4751, ID_IN7 128, all 11 ID_US_2 segs (~1292),
           K4_MOD09 4x2  -- ~20.6KB of ZEROS
So of the 65,856-byte far region, the module segments contribute ~550 B content + ~20.6 KB zeros;
the remaining ~44 KB is the UNDEFINED real content (resource headers + far tables + Huffman dicts).
IMPLICATION: the zero buffers' exact bytes are trivially matched (zeros); their positions only
matter for the far-offset that code references resolve to. The hard work is the ~44 KB of content.

### Refined far layout (by far offset = linear - 0x1F210)
  0x0000  ID_US_A FAR_DATA (258)
  0x0950  ID_IN5/6/7/8 (4x ~128)            [0xAF4 end]
  0x1110  fardata_2032 (4016=0xFB0)         -> ends exactly at 0x20C0  [UNDEFINED content]
  0x20C0  AUDIOHEAD (656)                   -> 0x2350                  [UNDEFINED]
  0x2350  EGAHEAD (14256)                   -> 0x5B00                  [UNDEFINED]
  0x5B00  MAPHEAD (~0xABCD magic + offsets) [UNDEFINED]
  then:   dicts (audiodict/EGAdict ~1KB each), ID_MM/ID_CA/ID_US_2 zero buffers, more tables
Gaps still to pin: 0x102-0x950, 0xAF4-0x1110, and everything after MAPHEAD.

## CRITICAL: image far-segment ORDER != modules.txt link order (far-region blocker)
Verified ID_IN far data is a contiguous block @image 0x1FB60-0x1FD04 (far 0x950-0xAF4): ID_IN5
@0x1FB60 (128, 66 nonzero all match), ID_IN6 @0x1FBE0, ID_IN7 @0x1FC60, ID_IN8 @0x1FCE0 (36, 35
nonzero match) -- 0x80 stride, unambiguous.
But my build's TLINK map orders FAR_DATA as: c0 _FARDATA, ID_US_A FAR_DATA (0x102), K4_MOD09 (4x2),
ID_CA5_DATA (0x128F=4751), ID_IN5.. -- i.e. ID_CA's 4751-byte buffer sits BEFORE ID_IN, putting
ID_IN at far 0x13E0. The image has ID_IN at far 0x950, so ID_CA's buffer is NOT before ID_IN in
the image. => the ORIGINAL far-segment order differs from my modules.txt link order.
NOTE near _DATA (DGROUP) DID match link order (gen_data_obj byte-exact), so FAR_DATA uses a
different ordering than near data. The gap 0x102-0x950 (~0x84E=2126 B) in the image is too small
for ID_CA (4751), so ID_CA/ID_MM/ID_US_2 zero buffers come LATER in the image than my link places
them.
BLOCKER: matching the far region requires reproducing the original FAR_DATA segment order (not
just filling the ~44 KB of undefined content). Next: determine TLINK's FAR_DATA ordering rule /
the original link or segment-declaration order that yields US_A, [small], ID_IN @0x950, ...,
fardata_2032 @0x1110, AUDIOHEAD @0x20C0, EGAHEAD, MAPHEAD, then the big zero buffers.

### Refinement on the far-order blocker
Confirmed ID_CA5_DATA has NO LEDATA in my OBJ (raw scan: only _DATA seg carries LEDATA; the far
buffer is length-only = uninitialized). Yet my TLINK places it EARLY (1F350, module order). The
image places the big zero buffers (ID_CA/ID_MM/ID_US_2) LATE. So the difference is a linker
PLACEMENT behavior: the original build appends uninitialized far buffers AFTER the initialized far
data, whereas my TLINK keeps them in module-encounter order within class FAR_DATA.
HYPOTHESIS to test next: the original uninitialized far buffers are in a class that sorts after
"FAR_DATA" (e.g. a FAR_BSS-like class), or a TLINK option/order controls it. Initialized far
content (ID_US_A, ID_IN5/6/8, fardata_2032, AUDIOHEAD/EGAHEAD/MAPHEAD) packs first (far 0x0..),
uninitialized buffers follow. Reproducing this ordering is the prerequisite before a far blob can
be positioned byte-exact.

### RESOLVED (understanding): far order = init-far-first, uninit-far-BSS-last
Known initialized far content sums to 19606 B (ID_US_A 258 + ID_IN5/6/7/8 420 + fardata_2032 4016
+ AUDIOHEAD 656 + EGAHEAD 14256); with dicts + MAPHEAD that fills ~0x0-0x6000. The uninitialized
buffers (ID_MM 14400 + ID_CA 4751 + ID_US_2 ~1292 + more = ~22.5 KB) fill 0x6000-ish to the 64 KB
end. So TLINK in the ORIGINAL groups ALL initialized FAR_DATA first, then the uninitialized far
buffers (far-BSS) last. Sibling (Keen Dreams) declares these identically (`mmblocktype far
mmblocks[MAXBLOCKS]`), so it is NOT a declaration difference.
My build INTERLEAVES the uninitialized buffers by module order (map: US_A, MOD09, ID_CA, ID_IN,
ID_MM, ID_US_2) -- ID_CA/ID_MM (uninit) land before ID_IN (init). FIX DIRECTION (needs experimental
TLINK iteration): force the uninitialized far buffers into a class/group that sorts AFTER FAR_DATA
(a FAR_BSS-like class), or find the TLINK option that appends uninitialized far segments. Once the
order matches, generate the ~44 KB initialized-far content blob (fardata_2032 + AUDIOHEAD/EGAHEAD/
MAPHEAD + dicts) and the far region can be made byte-exact.

### Ruled out: TLINK /i is NOT the far-order cause
Built with and without /i: far-segment ORDER is unchanged (still _FARDATA, FAR_DATA(US_A),
K4_MOD09, ID_CA5 (4751), ID_IN5.., ID_MM5, ID_US_2* -- module order, ID_CA before ID_IN). Without
/i the trailing uninit segments are dropped from the EXE file (185716 vs 206192 bytes) but the
load-image addresses/order are the same. So the init-first/uninit-last separation seen in the
image is NOT produced by my TLINK via module order + /i. Remaining hypotheses: (a) the original
uninit far buffers are in a distinct class (FAR_BSS-like) that c0's segment template orders after
FAR_DATA; (b) a different link/segment arrangement. Next practical path: the "whole far region as
one generated blob" approach (extract 65856 image bytes, define every far symbol at its offset via
far-pointer relocations, make module far buffers extern) -- sidesteps TLINK's ordering entirely.

### Far region is interleaved content (not a clean init/uninit split)
MAPHEAD @far 0x5B00 (linear 0x24D10): magic 0xABCD + 100 32-bit map offsets (~20 used), ends
~0x5C92. AFTER it, content + scattered zero-runs continue to ~0xAED8+ (tileinfo/MAPDICT and more
tables). So the far region is NOT "init content 0x0-0x6000 then zero buffers": real content runs
well past the headers, interleaved with zero regions (zero-runs at far 0x5B51,0x5D69,0x5FCC,0x6279,
0x64DC,0x9441,0x9657,0xAAD8,0xAC56...). bcc emits ONE far segment per module (verified: a test with
init+uninit far arrays combined into one <MOD>5_DATA segment), so ID_CA5/ID_MM5 are per-module
far units. REALISTIC far-region path: reconstruct the original LINK ORDER (resource-header OBJs
+ per-module far segments interspersed) from the full far layout, OR extract the whole 64 KB as one
blob mapping every far symbol's offset from the image's far-pointer relocations. Both are large
focused efforts; the content is richer/more interleaved than first modeled.

### DECISIVE: far pointers are per-segment <paragraph>:0000 -> single-blob approach RULED OUT
Histogram of far-data segment immediates in code (67 distinct paragraphs, see far-segment-map.txt):
EVERY far reference is to a paragraph base with offset 0 (e.g. fardata_2032 @far 0x1110 -> seg
0x2032 = 0x1F21+0x111:0000; hot seg 0x2A88 @far 0xB670 = 0x1F21+0xB67:0000, 33 refs). So each far
symbol/array is PARAGRAPH-ALIGNED and loaded as seg:0. A single combined far blob would make bcc
emit blob_base:large_offset (different bytes than the image's own_paragraph:0000) -> code mismatch.
CONCLUSION: the far region must be reproduced as separately-paragraphed FAR_DATA segments at their
exact bases, i.e. reproduce the original far-segment ORDER + SIZES so each lands on its image
paragraph. far-segment-map.txt is the paragraph list (order + gaps => sizes) to drive that. This
also means the per-module far segments + resource-header OBJs must be link-ordered to hit these
paragraphs -- the core remaining Stage-5 task, now fully specified by the map.

### DGROUP _DATA chain realigned; engine _DATA verification underway
After the mod2 +2 fix, the DGROUP _DATA chain is byte-exact and correctly placed through id_in:
- c0, mod1, mod2 (86B), mod3..mod6, k4_data (12614B), id_ca (367B @0x3A52), id_in (847B @0x3BC2):
  all ddiff DIFFS=0.
- Verify.py now RUNS (RESULT: DIFFERENT, as expected while far/BSS absent).
Remaining engine _DATA (ddiff vs image at MAP offsets): id_mm (+1 shift -> 338/349, 1-byte gap in
id_in tail or inter-module pad, + ~11 far-ptr initializer diffs), id_rf (650), id_sd (133),
id_us_1 (477), id_us_2 (1697), id_vw (274). Method: same as mod2/mod3 -- shift-scan to find each
small missing/extra _DATA item (odd-length string or trailing 0 word), add it, cascade realigns the
rest. Each engine module's _DATA is independent once aligned. This is the near-data half of Stage 5
(the far half is the paragraph-segment layout in far-segment-map.txt).

### VALIDATED: -Fc converts grneeded/mmblocks to FAR_BSS COMDEFs (user directive 3)
Tested `bcc ... -Fc` on ID_CA.C: the ID_CA5_DATA FAR_DATA segment (4751B grneeded) DISAPPEARS and
becomes an OMF COMDEF -> TLINK groups COMDEFs into FAR_BSS after all FAR_DATA (so grneeded lands at
0x2A880, mmblocks at 0x2BB10, per the MZ-relocation far map). Safety check: _DATA byte-identical;
_TEXT differs only at ~10 grneeded far-reference fixup sites (encoding differs COMDEF vs FAR_DATA
seg, but TLINK resolves both to the same paragraph); objdiff output identical normal vs -Fc at
every base -> code-equivalent. PLAN (directive 3): add -Fc to ID_CA.C + ID_MM.C per-file compile
opts in modules.txt; create the 5 binary-asset OBJs (adict/ahead/edict/ehead/mhead) + the 0x20320
BSAVE-screen far table; link them right after ID_VW_A.OBJ (standard cat3d.mak order). That places
AUDIOHEAD/EGAHEAD/MAPHEAD at end of FAR_DATA and audiodict/EGAdict at end of DGROUP _DATA, and the
whole 64KB far region falls into place with no link-order hacks.

### Next unit: story/level/entry far strings (0x110-0x850, ~0x740B) -- closes the ~0x890 far shift
Dumped content (far offsets): story block @0x110 ("Episode Four"..."importance...."), level names
@0x310-0x4C0 ("Shadowlands"..."Bean-with-Bacon Megarocket"), per-level entry texts @0x4C0-0x850
("Keen enters the Shadowlands"...). Structure:
- BuildStoryPage (K4_MOD02) reads the story block via a LITERAL MK_FP(0x1f32,0) (matched byte-exact;
  the paragraph 0x1F32 in the MZ reloc table is from a far-ptr TABLE entry, not this code). So the
  story block is just far DATA that must exist at paragraph 0x1f32 (far 0x110).
- Level names reached via g_18f4[] (far-ptr table, DGROUP @0x18f4): g_18f4[worldnum] -> level-name
  far string. Entry texts via g_1958[] (@0x1958). Each name/entry is at its own paragraph (MZ reloc
  0x1F52,0x1F53,... single-ref), i.e. the g_18f4/g_1958 pointer entries ARE the relocated segs.
PLAN: emit the 0x110-0x850 region as a far-data blob landing right after ID_US_A far (0x0-0x110)
so it occupies 0x110-0x850 (story block at paragraph 0x1f32); then set g_18f4/g_1958 pointer-table
entries (DGROUP) to the level-name/entry paragraphs (Phase-B relocations). This + the already-done
K4_MOD09 end-text closes the ~0x890 shift and snaps grneeded/mmblocks to 0x2A880/0x2BB10.
