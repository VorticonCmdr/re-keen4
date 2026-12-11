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
  siblings use `mov al,[es:di]; and al,[si]; or al,[bx+si]`. It also inserts two
  routines absent from the siblings: `VW_InvMemToScreen` (far source, NOT + OR
  data-rotate) at `1E9CD`, and a private `WaitVBLSync` (NEAR, explicit `retf`;
  called `push cs; call near`) that `VW_SetScreen` uses. Keen 4's `VW_SetScreen`
  is a short custom version; it has no masked-font routines (`NUMFONTM=0`).
  TASM optimizes `lea di,Results` to `mov di,offset Results` (so the VideoID
  MASM section matches as-is).

Graphics-chunk indices (`STARTTILE8/16/16M`, `STARTFONT/M`) fold into DGROUP
fixups, so they are wildcards for objdiff; their real values (from the Keen 4
GFXE_CK4 enum) only matter for the final link — marked `TODO(stage5)` in source.

## C compiler flags (Stage 3)

Base flags confirmed: **`-c -mm -G -O -K -Z -f-`**. `-Z` (suppress redundant
register reloads) is **on** — validated by byte-matching module 18's
`SDL_SetTimer0`/`SDL_SetIntsPerSec` against the Catacomb3D source. Port I/O
inlines to `out`/`in` only with `<dos.h>` included.

## Engine C modules are Galaxy-era (Stage 3 caveat)

Keen 4 (Dec 1991) uses the **Galaxy** generation of the `ID_*` engine. The two
usable C siblings are *older* (Catacomb 3-D) or a *different* later branch
(Wolfenstein 3-D), so a sibling port matches only the functions Galaxy left
unchanged; the rest need per-function reconstruction against the image. For
`ID_SD.C` this is clear: Keen 4 has 13 public + ~24 static functions, drops
`SDL_InitDelay`/`SDL_Delay` and the SoundBlaster/SoundSource paths, and reorders.
The shared header environment is in place: `ID_TYPES.H`, `ID_SD.H`,
`ID_HEADS.H`. `src/ID_SD.C` is a sibling-derived scaffold (compiles with the
confirmed flags; `SDL_SetTimer0/SetIntsPerSec/TimingService/PCPlaySound` match).
It is **not** yet in `modules.txt` pending full reconstruction.

Method per C module: start from the closest sibling function, compile, objdiff
against the image at the module base, and reshape the C (declaration order,
loop form, register hints, trimming Galaxy-absent code) until each function
matches. Game modules 1–12 have no sibling and are reconstructed from the image.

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
| 13 | ID_CA.C | MATCH 100% - 7052/7052 bytes, 37/37 funcs |
| 16 | ID_RF.C | content complete; 18/33 objdiff-exact, rest blocked only by RFL_NewRow switch-table 1-byte align pad (Stage 6 link) |
| 22 | ID_VW.C | MATCH 100% - 4113/4113 bytes, 46/46 funcs |
| 14 | ID_IN.C | WIP scaffold; compiles; 0/23 (cascaded). INL_KeyService is Keen-4-custom, 453 bytes (14B4D..iret@14D11): ISR prologue sets ds=DGROUP; standard scancode read/ack(ports 60/61); e0->special, e1->Paused; then a **Keen-4 per-player key-scan loop** (14BD4..14C46) — `for(si=0;si<4;si++)` gated by `[0xcc85]`, matching CurCode against 4 config keys `[0x3bc2],[0x3bc3],[0x3bcc],[0x3bcd]` and setting `[bx-0x3387]`/`[bx-0x338f]` arrays; special->SpecialNames; else capslock(0x3a) toggle + shift/ascii/caps via FAR name tables (fardata 1FB6/1FBE/1FC6 = ASCIINames/ShiftNames/SpecialNames); INL_KeyHook; EOI. Then static INL_GetMouseDelta(int33 ax=0xB)@14D12, INL_GetMouseButtons(int33 ax=3)@14D2A (both grouped into objdiff "(segment start)" region with the ISR). Blocked on: reconstructing the ISR C to the exact instruction stream, and the far name-table layout (Stage 5). |
| 15 | ID_MM.C | **MATCH** 3945/3945 bytes, 20/20 funcs (enabled in modules.txt) |
| 18 | ID_SD.C | **MATCH** 3024/3024 bytes, 17/17 funcs (enabled in modules.txt) |
| 19 | ID_US_1.C | WIP 6/26 (1521 bytes); from Catacomb 3-D ID_US_1.C (USL_HardError..US_LineInput). MATCH: USL_HardError, USL_GiveSaveName, US_SetLoadSaveHooks + the 3 config statics (USL_ReadConfig/WriteConfig/CheckSavedGames), US_Startup, US_Setup, US_Shutdown, US_CheckParm. Derived: ConfigVersion=4, MaxScores=8, MaxGameName=33 (sizeof SaveGame=0x2a). US_Setup zeroes 4 consecutive word globals then calls USL_CheckSavedGames. **Next blocker**: a Keen-4-specific static function at image 19EF9 (between US_CheckParm and the text-screen functions) that the Catacomb 3-D sibling lacks - it scans `_argv[si]` (ptr at [0x7238]) from si=1 calling US_CheckParm(_argv[si],strings) and returns on the first match. Must be identified/reconstructed (and the text-screen functions US_TextScreen/UpdateTextScreen/FinishTextScreen adapted) to finish US_1. Earlier WIP note (read format) retained below.<br>OLD: USL_HardError + USL_GiveSaveName match (Keen 4: `*t = ax + 'A'`, no `& 0xff`). Cascade blocker is **USL_ReadConfig**: frame is `sub sp,0xe` (+2 vs sibling) and Keen 4 reads config into LOCAL temps, not straight into globals. Image format (configname `open(...,0x8001)`): read sig[4]; read version[2]; strcmp(sig,EXTENSION); read Scores (0x200=512 bytes → with 64-byte HighScore that means **MaxScores=8**, vs Catacomb's 7); then three 2-byte reads into `[bp-a]`,`[bp-c]`,`[bp-e]` (sd/sm/ctl locals). mod0:0x3771 = _read, 0x3172 = open, CM.LIB STRCMP@0x3acb CLOSE@0x2d1b. **Full Keen 4 read sequence** (file=si): sig[4]@bp-6; version[2]@bp-8; strcmp; Scores[0x200]@0x43c4; sd[2]@bp-a; sm[2]@bp-c; ctl[2]@bp-e; KbdDefs[0][0xa]@0x3bc2; showscorebox[2]@0xc64f; compatability[2]@0xe76a; oldshooting[2]@0xc6b9; **[2]@bp-2 (Keen-4 local, cmp vs [0xc6bb])**; [2]@0x7a96; [2]@0xc651; **[1]@0x394**; [2]@0xc6c5; **[8]@0xcc87**; close. Apply: `SD_Default(gotit && ([bp-2]==[0xc6bb]), sd, sm)` (mod18:0x907) then `IN_Default(gotit, ctl)` (mod14:0x834). vs the sibling which stops after firescan. Reconstruction needs names for the 6 extra Keen-4 config globals (0x7a96/0xc651/0x394/0xc6c5/0xcc87/0xc6bb); their addresses are DGROUP fixups (wildcarded) so only the read sizes/order and local-vs-global targets must match. |
| 20 | ID_US_2.C | not started (from Catacomb 3-D ID_US_2.C when US_1 lands) |
| 21 | ID_US_A.ASM | **MATCH** 69/69, 3/3 funcs |
| 22 | ID_VW.C | not started |
| 23 | ID_VW_A.ASM | **MATCH** 3206/3206, 13/13 funcs (+6 TLINK para-align pad bytes before far data) |

**Stage 2 (assembly modules) complete.** Total matched: 4527/4527 bytes.

### Module 23 function layout

`VW_Plot VW_Vlin VW_DrawTile8 VW_MaskBlock VW_InvMemToScreen VW_ScreenToScreen
VW_MemToScreen VW_ScreenToMem VWL_UpdateScreenBlocks WaitVBLSync(priv)
VW_SetScreen VW_DrawPropString VW_WaitVBL VW_VideoID`. The far-data block at
`1F210` begins after 6 bytes of TLINK paragraph padding.

## Next target: ID_VW.C (22) + ID_RF.C (16), coupled

ID_VW.C (Catacomb-3D base) compiles except for refresh symbols that live in a
refresh header I have not built yet: SCREENXDIV/SCREENXMASK/STATUS_REGISTER_1
(ID_VW.H EGA block) and PORTTILESWIDE/PORTTILESHIGH/UPDATEWIDE/UPDATEHIGH +
globals updateptr/baseupdateptr/uwidthtable/blockstarts/updatemapofs (a
src/ID_RF.H I still need to create). Keen 4's viewport differs from Catacomb 3-D
(SCREENWIDTH=64, not 40/128), so these are Keen-4-specific and must be derived
from the image while matching ID_RF.C/ID_VW.C together. Build src/ID_RF.H first,
then match the two modules as a unit (same method as ID_CA: derive the viewport
constants from the functions that use them).

## US modules (19 ID_US_1, 20 ID_US_2): split boundary differs from Keen Dreams

Keen 4's US_1 is ~5465 bytes, US_2 ~10115 bytes (total ~15580). Keen Dreams ships
id_us.c (3707 lines) + id_us_s.c (187 lines) + id_us.h. The Keen Dreams split is
NOT at the same place as Keen 4's ID_US_1/ID_US_2 split, so the two Keen-4 files
must be reconstructed by re-splitting the Keen Dreams source (id_us.c + id_us_s.c)
at Keen 4's boundary. src/ID_US.H is in place and wired into ID_HEADS.H (verified
not to disturb the six matched modules). The first US_1 function (image 19852)
selects among string constants by sign of arg[bp+8] and a flag - identify it in
id_us.c to anchor the re-split.
