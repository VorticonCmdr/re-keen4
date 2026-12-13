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

Base flags confirmed: **`-c -mm -G -O -Z -f-`** (`-K` is OFF, so plain `char`
is signed; id code uses `byte`/`unsigned char` explicitly). `-Z` (suppress
redundant register reloads) is **on** — validated by byte-matching module 18's
`SDL_SetTimer0`/`SDL_SetIntsPerSec` against the Catacomb3D source. Port I/O
inlines to `out`/`in` only with `<dos.h>` included.

## objdiff --resync: verifying switch-heavy modules in isolation

`tools/objdiff.py --resync` makes per-OBJ verification trustworthy across the two
segment-layout artifacts the isolated OBJ cannot reproduce:
1. **switch jump-table alignment pads** — the linked image inserts a 0x00 pad to
   even-align a near-word jump table; resync steps across it (even when it hides
   inside the masked table) and keeps comparing under a +/-1 delta, accepted only
   when >=8 real (non-masked) bytes realign.
2. **relative-branch displacements** — a near/short branch's displacement is
   computed from the final layout, so a pad between the branch and its target
   shifts it; resync disassembles the segment and treats those operand bytes as
   link-determined (wildcards), while still comparing the opcode.

A module verified 100% under `--resync` is byte-exact modulo these two artifacts;
the definitive confirmation is the Stage 6 full link. Plain objdiff (and
`progress.py`) still show the shifts, so such a module stays out of `modules.txt`
until the link. `--resync` keeps a known-good module honest (ID_US_1 stays 26/26).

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
| 14 | ID_IN.C | **COMPLETE - 24/24 functions, 4066/4066 bytes (100%), enabled in modules.txt** |
| 15 | ID_MM.C | not started |
| 16 | ID_RF.C | not started |
| 17 | ID_RF_A.ASM | **MATCH** 1252/1252, 4/4 funcs |
| 13 | ID_CA.C | MATCH 100% - 7052/7052 bytes, 37/37 funcs |
| 16 | ID_RF.C | **33/33 funcs, 7428/7428 bytes under --resync.** Keen-4 deltas: MAXTICS=5; RF_PlaceSprite gates the sub-tile sprite shift on `compatability` (shift=0 when crippled); RFL_UpdateSprites' maskdraw case calls VW_InvMemToScreen(grsegs[grseg],sourceofs,dest,width,height) (empty in the siblings). Out of modules.txt pending Stage 6 link (plain objdiff shows the pad/branch shifts). |
| 22 | ID_VW.C | MATCH 100% - 4113/4113 bytes, 46/46 funcs |
| 14 | ID_IN.C | **COMPLETE 24/24 (4066 b), enabled.** Keen-4 additions over the sibling: (1) **INL_KeyService** ISR per-slot key-scan `if(in_scanflag) for(i<4){...}` matching CurCode to each player KbdDefs buttons; (2) joystick-as-key poller **INL_ClearJoyKeys / INL_PollJoyKeys / IN_SetJoyKeyScan** (SD user hook); (3) **IN_ReadCursor** inner slot loop `for(j<4){if(in_gate[j]==i+2)goto gotjoy;}`; (4) **IN_ReadControl** gamepad block `if(cfg_c6c5){buttons=INL_GetJoyButtons(2); for(i<4) in_joybtnstate[i]=buttons&(1<<in_joybtnmap[i]);}` (signed int i), un-cascaded 8 funcs; (5) **IN_Ack/IN_AckBack/IN_IsUserInput** guard `if(JoysPresent[i] || cfg_c6c5)`. INL_GetJoyButtons gamepad 4-button case; IN_GetJoyButtonsDB `TimeCount+2` debounce. **Stage-5 globals (masked, names TBD):** in_gate==Controls[] [-0x3371]; in_resA[-0x3387]/in_resB[-0x338f]; in_k0..3 = KbdDefs[0]/KbdDefs[1] button fields (KeyboardDef stride 10 @0x3bc2); in_scanflag[0xcc85]; cfg_c6c5[0xc6c5] gamepad; in_joybtnmap[-0x3379]/in_joybtnstate[-0x3943]; key-down array [-0x3937]; far name-tables 1FB6/1FBE/1FC6. |
| 15 | ID_MM.C | **MATCH** 3945/3945 bytes, 20/20 funcs (enabled in modules.txt) |
| 18 | ID_SD.C | **MATCH** 3024/3024 bytes, 17/17 funcs (enabled in modules.txt) |
| 19 | ID_US_1.C | **MATCH 26/26 (5465 bytes)**; from Catacomb 3-D ID_US_1.C. Keen 4 deltas: ConfigVersion=4, MaxScores=8, MaxGameName=33; USL_ReadConfig/WriteConfig/CheckSavedGames reconstructed; US_Setup zeroes 4 word globals + calls USL_CheckSavedGames; a Keen-4 static argv-scan helper added after US_CheckParm; US_UpdateTextScreen merges EGA+VGA detect into one row (w=7, hilight=grmode==EGAGR||VGAGR, no separate VGAGR row); US_FinishTextScreen has IN_ClearKeysDown + both in-loop and else USL_ScreenDraw + trailing IN_ClearKeysDown active (sibling comments all out). Enabled in modules.txt. |
| 20 | ID_US_2.C | **WIP, 4331/9141 bytes under --resync.** Matching: whole framework, all dialogs, USL_HandleError, USL_SetOptionsText, and the custom handlers through the joystick configure (score/jerky/SVGA/two-button toggles, USL_ConfigCustom, USL_CKSetKey, USL_KeySCustom, USL_KeyCustom, USL_ConfigJoystick, USL_Joy1/Joy2Custom). Keen-4 deltas: UserItem/UserItemGroup hotkey=word (UserItem 18 bytes, text@6, flags@2); BackColor=8/HiliteColor=2/NohiliteColor=10/MyLine=10; CP_MENUSCREENPIC=103, CP_MENUMASKPICM=121, CP_JOYSTICKPIC=102 (chunk immediates); USL_ShowLoadSave uses msg[MaxGameName+3]; USL_SetOptionsText sets optionsi[0..3].text (score/two-button/jerky/svga) + configi[2]/keybi[6] ui_Disabled toggles + keybi[6].text (gamepad); the four option customs toggle cfg_c64f/cfg_7a96/cfg_e76a/cfg_c651 and call USL_SetOptionsText; USL_KeySCustom resets joystick/gamepad on keyboard setup; USL_ConfigJoystick rejects a degenerate calibration (if minx!=maxx && miny!=maxy); Joy1/Joy2Custom refresh option text. Config-flag externs cfg_c64f/c651/c6c5/cc8f/7a96/e76a are Stage-5 names TBD. **6417/9859 bytes under --resync; the whole framework through USL_SaveCustom matches.** Done this stretch: USL_CJGamepad (gamepad button-config custom), and USL_LoadCustom/USL_SaveCustom with the Keen-4 `if (getenv("UID")) USL_CheckSavedGames();` prefix in uic_SetupCard (USL_CheckSavedGames un-static'd in ID_US_1.C for the cross-module far call - ID_US_1 stays 27/27). USL_DoSaveGame: US_LineInput maxchars = `MaxGameName - 1` (0x20; MaxGameName stays 33 for the 42-byte SaveGame). **USL_DrawPongScore matches byte-exact but is anchored 2 bytes early** by the LoadCustom+SaveCustom jump-table pads (switch-pad artifact; objdiff --resync can't realign a fresh public at +0; resolves at Stage 6 link). **Two functions still need real Keen-4 reconstruction (sibling diverges too far):** (1) **USL_PlayPong** (2764 b) - image frame `sub sp,0x42` (mine 0x36), uses `si` not `di`, and inits extra Pong locals (0x94, 0x4e, 0x3e at [bp-0x1a/-0x1c/-0x1e/-0x20]) mine lacks - Keen 4's Pong has its own paddle/ball coordinates + chunks (Stage 5). (2) **US_ControlPanel** (527 b) - image has no `sub sp`; calls a setup func with (0x5a, fardata 1FD5) returning a card index in si, `if(si==3){[0xc6b9]=1;si--}else [0xc6b9]=0`, compares si to [0xc6b7], far-calls mod18:073F(si) - a different control-panel main than the sibling. These converge with Stage 5 (Pong chunks/coords, card far-data at 1FD5/1FDC, menu globals). **US_ControlPanel arch confirmed:** Keen 4 replaced the sibling's inline menu loop with a data-driven **card runner** - US_ControlPanel is short and delegates to a generic handler at seg-offset 0x1ef6 (image 1CC96), which is **already matched inside the 6417-byte block**. It calls `runner((CardPtr far*)0x1fd5:0x005a)` -> si, `if(si==3){[0xc6b9]=1;si--}else{[0xc6b9]=0}`, then runs more cards (1FDC) and far-calls mod18:073F/07C4. So matching US_ControlPanel's code is blocked only on the **card far-data offset 0x5a** (whether objdiff masks it; if not, needs the Stage-5 card-table layout so the card lands at 0x5a). The generic runner itself is done. | 

Earlier this session - the joystick-button pair: **USL_CJButtons** (the "Make sure that the button switch is set for 4 buttons" help display; loop counters are int/signed) and **USL_CJGetButton** (polls IN_GetJoyButtonsDB in a while(1): backs out on cfg_a5c7, bit-scans to a button number, dedups against cj_buttonmap, records it; buttons/b are register, bit-scan init is `i = b = 0` chained so the zero is shared in ax). Key find: in this module `USL_DrawString`/`USL_MeasureString` are the FUNCTION POINTERS from ID_US.H, compiled as far-indirect calls through DGROUP `[0x43c0]`/`[0x43bc]`; px/py are at DGROUP 0x6020/0x6022. **Next real diff at +0x12c3**: the gamepad-config custom (UserCall handler) - `if (call==uic_SetupCard)`, then toggles cfg_c6c5: if already set, clear it and refresh; else run the 4-button assignment via `USL_CJGetButton(1,"POGO"); (2,"FIRE"); (3,"STATUS"); ...`, set cfg_c6c5=1, USL_CtlDialog, IN_Ack, USL_SetOptionsText. Remaining after it: USL_DrawFileIcon, USL_DoLoadGame/DoSaveGame (SaveGame struct + Games[], long math via CM.LIB F_LXMUL), USL_DrawPongScore, USL_PlayPong 2764 b, US_ControlPanel 527 b - converge with Stage 5 (menu-item far arrays in segments 1ff8/200b/201a, button-name tables cj_*, save layout, Pong chunks). Not enabled in modules.txt. |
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

## Stage 4 kickoff - game-module map (modules 0-12)

From `work/segmap.txt` + disasm. Columns: linear range, size, far-calls-OUT, exposed
entry points (targets), relocs. Game logic has **no source sibling** - Keen Dreams
`kd_*.c` is only a loose structural guide; reconstruct from the image.

| Mod | Range | Size | callsOut | targets | Role (from strings/calls) |
|----|-------|------|------|------|------|
| 0 | 00000-03D60 | 15712 | 314 | 55 | C0M startup + main region (handled with library startup; 6 relocs only at very top) |
| 1 | 03D60-04461 | 1793 | 68 | 5 | **MAIN**: demo save/record ("Save as demo #(0-9):"), EGA file combine, "/LAUNCH", "Demo loop exited???", story/ending text ("and an extra keen!"). First func = multi-line text measure via an indirect routine ptr `[0x43bc]` (char far*,word*w,word*h) - a stored measure fn pointer |
| 2 | 04461-061B6 | 7509 | 12 | 6 | few calls out; story/level text |
| 3 | 061B6-07159 | 4003 | 10 | 5 | "load game!", "meet your feet," (story) |
| 4 | 07159-096CC | 9587 | 79 | 8 | demo record menu, VBL/purge debug |
| 5 | 096CC-0A335 | 3177 | 5 | 2 | **most isolated** (2 targets, 5 callsOut) - good first target; warp/VBL/border debug menus |
| 6 | 0A335-0BD7E | 6729 | 169 | 18 | heavy caller, "Active Objects", "_FarWrite doesn't support 64K" |
| 7 | 0BD7E-0DE5B | 8413 | 21 | 4 | "clipping ON", "keys, 99 shots," (debug/HUD) |
| 8 | 0DE5B-0EE55 | 4090 | 30 | 8 | "free spots in objarray!", ending text |
| 9 | 0EE55-0FFD6 | 4481 | 6 | 6 | isolated; "bad level number", memory msgs |
| 10 | 0FFD6-10D58 | 3458 | 11 | 10 | warp menu, "obclass", demo record |
| 11 | 10D58-11F80 | 4648 | 9 | 9 | cheat toggles, "an extra keen!" |
| 12 | 11F80-12FC1 | 4161 | 11 | 9 | HUD ("9 shots,"), level(1-18) |

**Far data**: 1F210 (272 b table), then level-name strings from 1F320: "Episode Four",
"Secret of Shadowlands", "Border Village", "Slug Village", "The Perilous Pit", "Cave of the
Descendents", "Chasm of Chills", "Crystalus", "Hillville"... (Keen 4 map/level names).

**Module-ID caveat**: string refs resolve into a shared DGROUP string pool, so a module
"referencing" a string is noisy - use the **far-call-out graph** (which engine funcs it
calls) + **far-data refs** to pin roles, not raw string lists.

**Recommended start order**: Module 5 (most isolated: only 2 exposed funcs, 5 calls out) or
Module 1's self-contained text helpers (no game structs). Both avoid the game-object struct
layout, which is the Stage-4<->Stage-5 entanglement: struct-member offsets like `obj->x`
compile to real `[bx+N]` displacements that objdiff does NOT mask, so any function touching
game objects needs the exact Stage-5 struct layout first. Pure utility/text/menu funcs match
without it.

### K4_MOD01.C (module 1, MAIN) - IN PROGRESS: 2/8 functions

Proven the Stage-4 reconstruction loop works end-to-end (compile standalone, objdiff vs image
at 0x3D60). Matching byte-exact:
- **USL_MeasureMultiline(char*,word*w,word*h)** @3D60 (115 b): newline-split text measure via
  indirect routine ptr `(*MeasureRtn)(buf,&w,&h)` at masked `[0x43bc]`.
- **ShutdownId(void)** @3DD3 (40 b): US/SD/IN/RF/VW/CA/MM _Shutdown - exact kd_main.c order.

**Borland local-layout rule (applies to every game module):** scalar locals are allocated in
DECLARATION ORDER from the top of the frame (first-declared nearest bp, words even-aligned),
and arrays go at the bottom. Reorder C declarations to match the image's bp-offsets.

Remaining Module-1 funcs (prologues at 3DFB, 3F83, 407D, 409D, 411F, 4401):
- **@3DFB (392 b) = main init**: `for(si=1;si<_argc;si++) if(!US_CheckParm(_argv[si],ParmStrings)) cfg_7a96=1;`
  (_argc=[0x7236], _argv=[0x7238], ParmStrings=[0xaa]), then the startup sequence (MM_Startup,
  VW/RF/IN/SD_Startup, US calls, CA_Startup...) like kd_main.c InitGame, plus Keen-4 /LAUNCH +
  DEMO?.CK4 handling at the tail. Needs ParmStrings table + flags (Stage-5 names).
- @3F83, @407D, @409D, @411F, @4401: not yet decoded.

**Stage-4 workflow findings (this session):**
- **Intra-module calls**: a game func calling another func in the SAME module compiles to
  `push cs; call near rel16` (near call, far-return). So siblings must be defined in the same
  .C file, in image order - an `extern` prototype makes Borland emit a far `9a` call instead
  (confirmed: @407D LaunchTED = `ShutdownId(); execlp("TED5.EXE","TED5.EXE","/LAUNCH",NULL);`
  only emits the near call when ShutdownId is in-file). objdiff --resync masks the rel16, so
  position within the module doesn't have to be final to verify a function.
- **Reconstruct in image order** per module (functions are laid out in declaration order).
- **Module-1 init (@3DFB)** stores a table of 3 far function pointers into **module 3** (seg
  0x61b) at offsets 0x466/0xd3/0x1e0/0x66f/0x7ec/0x85d, and manipulates far-data seg 0x2A88 +
  ~15 DGROUP globals - so it needs module 3's functions + Stage-5 data. **Implication:** finish
  the isolated/leaf modules (e.g. module 5: 2 exposed funcs) or build the game data environment
  (K4_DEF.H types + globals) before module 1's init tail. Module 1's two leaf funcs
  (MeasureMultiline, ShutdownId) matched because they only call already-done engine modules.

### K4_MOD05.C (module 5, SCRIPT/DEMO TEXT INTERPRETER) - IN PROGRESS: 5/13 functions

Module 5 identified: a script interpreter that parses a text command stream via a global far
pointer `scan` [0xc933] and executes drawing/timing commands. Self-contained leaf (calls only
engine modules + CM.LIB atol/toupper). Matching byte-exact (286 b):
- **ScanToEOL** @96CC: `while(*scan++ != '\n');`
- **ScanNumber** @96DF: skip to a digit run, `atol` it (buf[80] - even-aligned).
- **ScanThree** @9745 / **ScanFour** @9763: read 3/4 numbers into scv0..3 ([0xc929..0xc92f]).
- **ScanPicCommand** @9788: draw pic at (scv3&~7,scv2), hold scv0 tics (`TimeCount=0;
  while(scv0>TimeCount)` - int>longword sign-extends via cdq then unsigned compare).

**NEXT: @97EA (658 b) = the main interpreter** - `toupper(c); switch(c-'B')` via near jump table
`jmp word cs:[bx+0x331]` with many letter-command cases (coords, color [0x6025], pics via
mod22:0C62/0DBC). A big switch-pad function. Then @9A7C, @9A9E, @9B52, @9D33, @9D61, @9E5C,
@A065 remain. VW far-call names in ScanPicCommand are placeholders (masked) pending Stage 6.

**Session tally (Stage 4):** 7 game-module functions byte-exact across 2 modules (K4_MOD01 2/8,
K4_MOD05 5/13); approach + layout rules proven. Neither module enabled in modules.txt yet.

**@97EA jump table (scanned, at seg-offset 0x331 = image 0x99F1):** `toupper(c); switch(c)` over
'B'..'T' (19 entries, default -> 0x99EA). Handlers: 'B'->0x981B, 'C'->0x986B, 'E'->0x985B,
'G'->0x98FF, 'L'->0x98BC, 'P'->0x985B (shares 'E'), 'T'->0x98F5; all others default. Tail
(0x9A1A+) is the `^P`/`^E` page end-marker detection (sets [0xc927]=1 on "^E"/"^P"). This is a
page/text-command formatter (color [0x6025], position [0x6020]/[0x6022], pics mod22:0C62/0DBC).
Reconstruct with each case decoded; expect a switch-pad align byte after the jump table.

**@97EA FULL DECODE** (code 0x97EA-0x99EF then jump table; a separate func starts @0x9A17).
`sub sp,0xa` (5 word locals v2/v4/v6/v8/va at [bp-2..-0xa]). Dispatch:
`scan++; c=toupper(*scan); switch(c)`. Case bodies in SOURCE order = image order:
- `case 'B'` @981B: scv2=ScanNumber(); scv3=ScanNumber(); v6=ScanNumber(); v8=ScanNumber();
  mod22_0DBC(scv3,scv2,v6,v8,4); ScanToEOL(); break;
- `case 'E': case 'P'` @985B: g_c927=1; scan--; break;  (end-of-page marker)
- `case 'C'` @986B: scan++; t=toupper(*scan); if(t>='0'&&t<='9') fontcolor=t+0xd0;
  else if(t>='A'&&t<='F') fontcolor=t+0xc9; fontcolor^=4; scan++; break;  (fontcolor=[0x6025])
- `case 'L'` @98BC: py=[0x6022]=ScanNumber(); g_c931=(py-10)/10; [0x6022]=g_c931*10+10;
  [0x6020]=ScanNumber(); while(*scan++!='\n'); break;  (INLINE eol loop, not a call)
- `case 'T'` @98F5: ScanPicCommand(); break;   (call 0xc8=09788)
- `case 'G'` @98FF: ScanThree(); mod22_0C62(scv3&0xfff8,scv2,scv1); then world-map grid place:
    es=[0xa5d4]; v6 = es:[(scv1<<2)-0x18] << 3;  v8 = es:[(scv1<<2)-0x16];
    va = scv3 + ((v6 - (v6<0))>>1);   // signed /2 via cdq;sub ax,dx;sar
    si = (va<=0xa0)? scv3-8 : scv3+v6+8;
    v4 = (scv2-10)/10; if(v4<0)v4=0;  di=(scv2+v8-10)/10; if(di>=0x12)di=0x11;
    for(v2=v4; v2<=di; v2++) if(va<=0xa0) arrB[v2]=si; else arrA[v2]=si;  // arrA=[-0x36a5],arrB=[-0x36c9]
    if (arrA[g_c931] > [0x6020]) [0x6020]=arrA[g_c931];
    break;
- default @99EA: break;
Globals: fontcolor[0x6025], px[0x6020], py[0x6022], g_c927(done), g_c931(row), arrA[-0x36a5],
arrB[-0x36c9], es-seg [0xa5d4]. mod22_0DBC/0C62 = VW draw (far, masked). This is a world-map
page/text-command formatter. All-or-nothing (jump table needs every case) - write all cases.

## SESSION: K4_MOD05 sibling found + 12/15 functions matched (1935 b)

**MAJOR: the structural sibling for module 5 is Wolf3D `work/ref/wolf3d/WOLFSRC/WL_TEXT.C`**
(id's "PageLayout" text/help presenter, shared source lineage with Keen 4 module 5).
Official id source = allowed. This made the structured functions near-mechanical.

Name map (my name @addr = sibling name):
- ScanToEOL @96CC = RipToEOL ; ScanNumber @96DF = ParseNumber
- ScanThree @9745 = ParsePicCommand (3 nums) ; ScanFour @9763 = ParseTimedCommand (4 nums)
- ScanPicCommand @9788 = TimedPicCommand ; ScanCommand @97EA = HandleCommand
- NextLine @9A17 = NewLine ; ScanChar @9A7C = HandleCtrls ; HandleWord @9A9E = HandleWord
- PageLayout @9B52 ; BackPage @9D33 ; CacheLayoutGraphics @9D61  (all match sibling)

Global map (all masked, names Stage-5): scv0..3 [0xc929/b/d/f] = picdelay/picnum/picy/picx;
scan [0xc933] = text (far); g_c927 [0xc927] = layoutdone; g_c931 [0xc931] = rowon;
arrA [-0x36a5] = leftmargin[]; arrB [-0x36c9] = rightmargin[]; px/py/fontcolor [0x6020/22/25];
pagenum [0xc981]; numpages [0xc97f]; str [0x7b0a]; str2 [0x7af6]. vw_0C62=VWB_DrawPic,
vw_0DBC=VWB_Bar, vw_077A=VW_MeasurePropString, vw_0E05=VWB_DrawPropString.
CA_MarkGrChunk macro (grneeded[]|=ca_levelbit) + CA_CacheMarks already in ID_CA.H.

**Codegen rule confirmed:** real string literals and extern far-data refs emit OBJ
relocations, which objdiff masks - so NO magic-offset casts are needed; write clean C.
Also: `unsigned` locals (not int) were required for HandleWord's wrap test ordering.

**REMAINING 3 functions (Keen-specific, NO clean sibling - next session):**
- @9E5C (~0x208 b): interactive 4-item menu selector. VWB_Bar/DrawPic window + cursor
  pic 0x2d at (0x30, sel*0x18+0x30); input loop via mod14:08B6/09CC/0907; keys
  0x48/0x50/1/0x1c (up/down/esc/enter) + joystick (si, 0x28 thresholds); clamps [0xc925]
  (selection) to 0..3; returns selection / -1 / 0xffff.
- @0A065 (~0x18b b + jump table @0A1D9): page-nav driver. 10-entry switch `jmp cs:[bx*2+0xb19]`
  on scancode-0x48; saves/restores screen globals [0xa5d2/a834/a836]; EGA `out 3c4,0f02`;
  loads article via far table [bx+0x7b6f]; calls @0A1F0 (near) + BackPage; mod13/15/16/23.
- @0A1F0 (~0x145 b): text/victory sequencer. Caches 0x30/0x2f/0x1287; article ptr [0xa07d];
  mod4:20B9/2084 (level), sprite-cache loops (mod14:0F51 + mod23:0AD7, count 0x46), mod15:0990.
These 3 are heavily Stage-5-entangled (menu-item + article far tables, screen globals) and
interactive/hardware - decode is mapped above; reconstruct next session.

## SESSION cont.: K4_MOD05 now 13/15 (2456/3177 b, 80%) - HelpMenu @9E5C matched

Matched this session: ScanCommand, NextLine, ScanChar, HandleWord, PageLayout, BackPage,
CacheLayoutGraphics, HelpMenu (8 functions). Module 5 went 5/15 -> 13/15.
HelpMenu @9E5C codegen rules: last-declared struct gets the lowest bp offset (declare cu
before ci so ci lands at [bp-0x1c]); switch on a ScanCode is UNSIGNED (ja/jbe); clamp is
else-if; switch case bodies lay out in source order.

**LAST 2 FUNCTIONS (decoded, next session):** inline `asm` IS supported (ID_VW.C uses it).

@0A065 (~430 b) = combined Help/Story driver (loose sibling: Wolf ShowArticle+HelpScreens):
  - save [0xa5d2],[0xa834](g_a834),[0xa836](g_a836); [0xa5d2]=0
  - EGA map-mask: asm cli / mov dx,0x3c4 / mov ax,0xf02 / out dx,ax / asm sti
  - mod13:14AF(), mod13:1601(), vw_030D(4), mod16:0132(); [0xa836]=0; [0xa834]=0x8000;
    mod23:07DE(0x8000,0)  [push 0; push [0xa834]]
  - OUTER loop @0A0C4: di=HelpMenu(); vw_030D(4);
      if (di==-1) { mod13:14CF(); IN_ClearKeysDown(); restore a836/a834/a5d2; vw_030D(4);
                    mod16:0132(); return; }
      di = table1[di]  ([bx*2+0x716]); CA_CacheGrChunk(di) [mod13:10F9];
      text = MK_FP(table2[di] ([bx*2+0x7b6f]), 0);  [sets [0xc935]=seg,[0xc933]=0]
      CacheLayoutGraphics(); si=1(newpage);
    PAGE loop @0A137: if(si){si=0; PageLayout(1); mod23:07DE(0,[0xa836]); swap [0xa834]<->[0xa836];}
      LastScan=0; while(!LastScan); 
      bx=LastScan-0x48; if(bx<=9) switch via jmp cs:[bx*2+0xb19]:
        0x48/49/4b -> BACK @0A18D: if(pagenum>1){BackPage();BackPage();si=1;}
        0x4d/50/51 -> FWD  @0A1A3: if(pagenum<numpages) si=1;
        0x4a/4c/4e/4f -> DEFAULT @0A1B1
      @0A1B1: if(LastScan==1/*esc*/) { mod15:0990(&table2[di]); IN_ClearKeysDown(); goto OUTER; }
              else goto PAGE loop.
  Locals [bp-2]=save_a834,[bp-4]=save_a836,[bp-6]=save_a5d2,[bp-8]=swap temp. si/di register.

@0A1F0 (~325 b) = text/victory sequencer (no clean sibling):
  sub sp,2; push si. vw_030D(4); mod16:0132(); mod13:14AF(); mod13:1601();
  CA_CacheGrChunk(0x30); CA_CacheGrChunk(0x2f); CA_CacheGrChunk(0x1287);
  text = [0xa07d] (far seg); [0xc933]=0; CacheLayoutGraphics(); mod4:20B9(7);
  then a 2nd pass: xor ax; PageLayout(0); mod23:07DE(0,[0xa836]); VWB_DrawPic(0x12a,0xb8,0x2f);
  sprite-cache loops: si=0..0x46 { mod14:0F51(); if(ax) break; mod23:0AD7(1); } (x2 blocks);
  if(pagenum<numpages) loop; mod4:2084(); mod15:0990(&[0xa07d]); mod15:0990(&[0x7bcd]);
  mod15:0990(&[0x7bcf]); mod13:14CF(); IN_ClearKeysDown(); vw_030D(4); mod16:0132();
  mod13:1544(). Needs externs: table article ptr [0xa07d], [0x7bcd],[0x7bcf]; helper sigs
  derivable from matched mod13/15/16/23/4. EGA/inline-asm reproducible via `asm`.

## MILESTONE: K4_MOD05.C COMPLETE - 15/15 functions, 3176 bytes, ENABLED

First game-logic module fully matched. Enabled in src/modules.txt; progress.py
now reports 10 modules at 100% (35368 bytes).

Last 2 functions matched:
- HelpScreens @0A065 (392 b): combined help/story driver. Key insight: the inner
  page-nav loop is a do-while(LastScan!=1) whose >128-byte body forces Borland to
  invert the back-jump to `je exit; jmp top` (a short conditional can't reach the
  far top). A for(;;)+break gives the wrong branch shape; a for(;;)+continue leaves
  a dead trailing back-edge. do-while is exact.
- EndText @0A1ED (328 b): end-of-game story pages with a 2-frame sprite animation
  (pics 0x2f/0x30 at 0x12a,0xb8), outer while(pagenum<numpages), inner for(;;) that
  only exits via `goto` to the while-test when mod14:0F51 (input poll) returns
  nonzero. The dead [bp-2] store is reproduced with an assignment-expression:
  `scan = (char far *)MK_FP(segm = g_a07d, 0)` keeps the value in ax (no reload).

progress.py now runs objdiff with --resync so switch-table pad shifts (which make
every function after the first switch report falsely shifted) don't under-report;
relocation masking is always on, so the measure stays link-accurate.

Remaining Stage-4 externs to resolve at Stage 5 (names TBD, far targets masked):
  artchunks[0x716], arttext[0x7b6f], g_a07d[0xa07d], g_7bcd, g_7bcf, g_a5d2[0xa5d2];
  helpers mod4:20B9/2084, mod13:14AF/1601/14CF/1544, mod14:0F51, mod16:0132,
  mod23:07DE/0AD7, mod15:0990.

## K4_MOD01.C: COMPLETE - 9/9 functions, 1792 bytes (Stage 4), ENABLED

Module 1 (MAIN) has 9 functions (not 10: @0424B's `je` past its own retf made
the EGA-combine one function). All byte-exact, in image order:
  @3D60 USL_MeasureMultiline, @3DD3 ShutdownId, @3DFB InitGame, @3F83 Quit,
  @407D RunTED, @409D MemError, @411F DemoLoop, @0424B CombineEGA, @04401 main.
K4_MOD01 is the 2nd fully-matched game module (after K4_MOD05).
Total now 11 modules at 100% (37,160 bytes).

Key reconstructions:
- @411F DemoLoop: attract state machine. Parm scan uses `if ((parm=US_CheckParm
  (argv[si],SkillStrings))==0xffff) continue; g_474a=parm+1; break;` - assignment-
  in-condition for the register compare (cmp ax,0xffff), +1 outside the if for
  the [bp-2] reload. switch(di++) 7-case jump table -> mod2 screen fns; case 6
  resets di=0. [0x7af2]-state inner while loop. di=0 before g_7af2=0.
- @0424B CombineEGA: if EGAGRAPH.CK4 missing, rename EGA1->it + append EGA2 in
  0x7d00-byte chunks (mod13 far read/write), delete EGA2. All open() checks use
  `if ((h=open(..))==0xffff)` for the register (ax/si/di) compare; dst/src are
  register (si/di, declared dst-first). `while(remaining){if(remaining>0x7d00L)..}`.
- @04401 main: CombineEGA; DEMO/JOYPAD parm checks; InitGame; MemError;
  if(g_7b5a||g_7b5e) g_7a98=1; DemoLoop; Quit.

NOTE: module 1 references mod2 screen fns (0x446 seg): 0FCC,18A1,19B3,1A1A(int),
1D35, and mod3 (0x61b): 0063,0D8F. Module 2 is the intro/screen/story module
(0x4461-0x61B6, ~7.5 KB) - the natural next Stage-4 target.

Codegen facts confirmed this session (reusable):
- Assignment-in-condition `if ((v=f())==K)` forces a REGISTER compare (cmp ax,K);
  a plain `v=f(); if(v==K)` gives a MEMORY compare (cmp [bp-x],K). Put a later use
  of v OUTSIDE the if to force a reload (separate basic block) rather than ax reuse.
- A far func-ptr table `tbl[i]=mod2fn` stores segment (high word) first; direct
  assignment matches - no struct needed.
- `if (expr >= CONST) return;` (early-return) gives Borland's `jl;jne` long-
  compare branch order; `if (expr < CONST){}` gives `jg;jl` (different bytes).
- An unfoldable always-false guard (`mov ax,0; or ax,ax; je`) is reproducible
  with `if (FP_OFF(far_array))` - the far array's offset is 0 and Borland can't
  fold a link-time offset. (Inline asm is NOT usable: it disables register-var
  allocation for the whole function.)

## K4_MOD02.C progress: 2/22 functions (Stage 4)

Module 2 = intro/screen/story + HUD/sprite blitting (0x4461-0x61B6, 22 funcs).
Matched byte-exact:
- @4461 CheckDemoState (90 b): attract-loop exit-state dispatcher. g_a5c7 is
  `char` so `if (g_a5c7==0)` -> direct `cmp byte [mem],0`.
- @44BB ExpandSprite (207 b): cache chunkTable[i], read pic dims from the _seg
  pic-table @0xa5d4, MM_GetPtr a word buffer, expand bytes->doubled words, free.
  unsigned `a-K` -> `sub`; signed -> `add -K`. _seg ptr indexing (offset before
  seg-load). `tbl[i]=local=expr` stores local first. size `count*2` 16-bit widened.

NEXT (the gate for the rest of the module):
- @0458A (~416 b) EGA HUD/sprite blitter - HARD, has THREE inline `asm` blocks:
  * C setup: plane=x&7; base=g_a0a3+(x>>3)+(0x14-g_a0b5/2); call @0472A(arg6)->y;
    top=y+g_a0b1 clamped [0,0xc8]; ht=arr74e0[arr74e4]; count=ht-top;
    dest=base+ylook_a5d6[top]; g_a0a7=g_a0b1; srcskip and g_a0a5=srcskip+g_a0af.
  * asm #1 @045B7: cli; mov dx,0x3c4; mov ax,0x0c02; out dx,ax; sti  (SC_MAPMASK=0x0c)
  * asm #2 @0460E: es=[0xa830]; bx=[0xa82e]-2*[0xa0b3]; di=dest; dx=count;
    si=[0xa0b3]; xor ax,ax; L: mov cx,si; rep stosw; add di,bx; dec dx; jne L
  * asm #3 @046BF..0471F: the plane blit. push bp; bp=[0xa0ab]; es=[0xa830];
    ds=[0xa0b7]; ah=4; ss:[0xa0a9]=ah; (plane loop) dx=0x3c4; al=2; out dx,ax;
    dx=ss:[0xa0a7]; di=ss:[0x74ee]; cx=ss:[0xa0b5]; (row loop) si=[bx]; bx+=2;
    or ax,[bp+si]; stosb; al=ah; loop; stosb; es:[di]=0; di+=ss:[0xa0ad]; dec dx;
    jne rowloop; bx=ss:[0xa0a5]; ah=ss:[0xa0a9]<<1; cmp 0x10; jne planeloop;
    pop bp; ds=ss.  Uses g_a0a3/a5/a7/a9(byte)/ab/ad/af/b1/b3/b5/b7, g_a82e/a830,
    g_74ee, g_74e4, arr74e0[], arr5fd2[] (@0x5fd2, plane*2), ylook @0xa5d6.
  Inline asm disables register-var allocation for the whole function, so the C
  parts use only [bp-x] stack locals (confirmed in the image).
- Then @0472A (~276 b) and 17 more functions.

### @0458A update: 220/418 bytes; blocked on one multiply (WIP in tree)

The inline-asm TRANSCRIPTION TECHNIQUE works (asm#1 map-mask and asm#2 rep-stosw
clear match byte-exact). Reusable technique:
- Per-line `asm <instr>` (NOT a `asm { }` block - the block form rejects labels).
- Loop targets are C labels (`L1:` on its own line); `asm jne L1` jumps to them.
- Globals after `mov ds,..` use an explicit SS override: `asm mov dx,ss:[g_x]`
  produces the 0x36 prefix; `mov ss:[g_x],ah` -> `36 88 26 <off>`.
- `asm mov word ptr es:[di],0`, `asm rep stosw`, `asm loop L4`, `asm or ax,[bp+si]`
  all assemble to the expected bytes.
- Param order: a far func's first param is [bp+6], second [bp+8]. BlitHudSprite
  is (int arg6, unsigned x) - x is the SECOND param.
- `(unsigned)g_a0b5 >> 1` gives `shr` (signed int >>1 gives `sar`).

BLOCKER (documented for next attempt): `srcskip = -y * (g_a0b5 * 2)`. The image
compiles this as `mov ax,[bp-6]; neg ax; mov dx,[0xa0b5]; shl dx,1; imul dx`
(-y in ax FIRST, g_a0b5*2 in dx). Borland here instead evaluates the shl-doubling
into ax first (Sethi-Ullman tie-break: a `*2`/`<<1` subexpr has weight 1 = -y's
weight, and Borland evaluates the shl one first). Only a weight-2 right operand
(`g_a0b5 + g_a0b5`) makes -y go first - but that emits `add dx,[g_a0b5]`, not
`shl`. No pure-C expression tried yields BOTH -y-first AND shl. Tried: `*2`,
`<<1`, `2*g_a0b5`, operand swap, `(int)`/`(short)` casts, `+0`, volatile.
Likely needs a different original construct (macro/var layout) or acceptance.
BlitHudSprite is committed as WIP (module 2 stays disabled; does not affect the
11 enabled modules at 100%).

### @0458A RESOLVED: 3/3, 415 bytes byte-exact

asm#3 (the plane blit) was transcribed correctly - the ONLY blocker was the
srcskip multiply. Solved by writing that one multiply as inline asm (the
function is already asm-heavy, so register allocation is already off):
    asm mov ax,[y]; asm neg ax; asm mov dx,[g_a0b5]; asm shl dx,1;
    asm imul dx; asm mov [srcskip],ax
This emits the exact image bytes (-y in ax, g_a0b5*2 in dx). A pure-C form that
yields both -y-first AND shl was not found; the asm is a pragmatic byte-exact
match (likely C in the original, but Borland's SU ordering won't reproduce it).
K4_MOD02 now 3/22. Next: @0472A (ScaleSprite, ~276 b).

### @0483E decoded (next): the view-render loop (~690 b, 0x483E-0x4AF0)

Largest function in module 2. Mixed C + inline-asm (asm present -> all C locals
are [bp-x], no register vars). KEY: `mod0:0613` is Borland's signed long-divide
helper F_LDIV (the disasm labels it "mod 0:0613" only because it is linked at
segment 0). Call form: push divisor-long first (deeper), compute product in
dx:ax, push dx:ax (dividend, on top), lcall F_LDIV, result low word in ax. So
the source idiom is `(int)((long)a * b / c)` -> F_LXMUL then F_LDIV.

STRUCTURE:
- Prologue sub sp,0x26 (locals [bp-2]..[bp-0x26] = 18 words), push si,di.
- EGA GC setup via inline asm: cli; outw(0x3ce,0x0005); sti; cli;
  outw(0x3ce,0x0004); sti;  (GC mode=0, read-map=0) then more GC/SC writes
  inside the loop (0x3c4 SC map-mask 0x0202 per plane).
- es=[0xa0f1]; g_a0d7 = es:[2] + 0xc8;  es=[0xa0f3]; [bp-0x10]=0x78 - es:[2];
  [bp-0xe]=0x140; [bp-0x12]=[bp-0x10]-0x140; [bp-0xa]=abs([bp-0x12]) (cdq;xor;sub).
- g_74e4=0; g_a0a3=0.
- Change-check: if (g_a5c1==g_a5cc && g_a5bf==g_a5ca) early-exit path (je 0x447);
  else g_a5cc=g_a5c1; g_a5ca=g_a5bf.
- for ([bp-8]=0; [bp-8] <= [bp-0xa]; [bp-8] += g_a5ce) { ... } (cond at 0x674=
  0x4AD4, checked first via jmp; `ja` exits).
  Body:
  * [bp-2] = (long)g_a0d7 * ([bp-0xa]-[bp-8]) / [bp-0xa];      (F_LXMUL+F_LDIV)
  * push cs; call @04461-relative near (0x12a target = 0x458A? verify) ...
    actually call 0x12a is a same-module near call - resolve target at transcribe.
  * [bp-4] = [bp-0xe] + ((long)[bp-0x12]*[bp-8]/[bp-0xa]); [bp-4]+=([bp-2]&7);
  * [bp-6] = ((([bp-4]+0x800)/8)+0xff00)  (idiv 8, signed); 
  * [bp-0x14]=([bp-4]+0x800)&7; [bp-0x16]=yscale_a0dd[[bp-0x14]];  ([bx-0x5f23])
  * [bp-0x18]=0; [bp-0xc]=g_a0a3 + [bp-2]/8 (idiv 8).
  * Clip: if ([bp-6] <= 0) ... (jle 0x53b); else compute [bp-0x1a]=([bp-6]+1-sgn)>>1
    (sar), test [bp-6]&1, dec [bp-0xc] etc. Three clip cases around 0x52b/0x55f/
    0x581 producing [bp-0x1a],[bp-0x1c],[bp-0x1e] (top-skip, middle, bottom-skip
    counts) and [bp-0x20],[bp-0x22] (src/dst strides), using g_a0db.
  * asm blit: cli; outw(0x3c4,0x0202); sti; di=[bp-0xc]; es=[0xa830];
    si=[bp-0x18]; g_a0d9=si; ds=[bp-0x16]; dx=0xc8; plane loop L(0x5bf):
      xor ax,ax; cx=[bp-0x1a]; rep stosw; cx=[bp-0x1c]; rep movsw; xor ax,ax;
      cx=[bp-0x1e]; rep stosw; test dx,1; jne -> si=ss:[g_a0d9] else si+=[bp-0x20];
      g_a0d9=si; di+=[bp-0x22]; dec dx; jne L. then ds=ss.
  * [bp-2]&7 push; (idiv 8)+g_a0a3 push; lcall mod23:07DE (VW blit/draw).
  * g_74e4 ^= 1; if(g_74e4) g_a0a3=0x7c; else g_a0a3=0;
  * [bp-0x24]=g_a5c1; [bp-0x26]=g_a5bf; g_a5ce=[bp-0x26]-g_a5ca;
    if (g_a5ce >= 2) { g_a5cc=[bp-0x24]; g_a5ca=dx; lcall mod14:0F51; if(ax){
      if(g_a5c7!=0x3b) g_a5c7=0x39; } if(g_a5c7!=0) break-to-0x68b }
  * loop increment [bp-8]+=g_a5ce; cond.
- Epilogue: g_a0a1 = [bp-2]/8 (idiv 8); pop di,si; mov sp,bp; pop bp; retf.

Locals: [bp-2]=xfrac, [bp-4]=, [bp-6]=height?, [bp-8]=loop i, [bp-0xa]=limit,
[bp-0xc]=destoff, [bp-0xe]=0x140, [bp-0x10],[bp-0x12], [bp-0x14]=yfrac idx,
[bp-0x16]=yscale seg, [bp-0x18]=srcoff, [bp-0x1a..0x1e]=plane counts,
[bp-0x20],[bp-0x22]=strides, [bp-0x24],[bp-0x26]=temp.
New globals: g_a0d7,g_a0d9,g_a0db,g_a0a1,g_a0f1,g_a0f3,g_a5bf,g_a5c1,g_a5ca,
g_a5cc,g_a5ce; yscale_a0dd[] (@0xa0dd, [bx-0x5f23]). F_LDIV extern; mod23_07DE,
mod14_0F51. The near `call 0x12a` target must be resolved (same-module func).

Big single-pass transcription next (all-or-nothing per objdiff). Module 2: 4/22.

### @0483E RESOLVED: DrawView 691 b byte-exact (5/22), 5 iterations

Transcribed from the decode in one session. Fixes/idioms learned:
- TimeCount is a `long` (g_a5bf:g_a5c1 = low:high at 0xa5bf; lasttimecount a long
  at 0xa5ca). `g_ltc = g_tc` compiles to batched loads (mov ax,[hi]; mov dx,[lo])
  then stores - that batching is the long-copy tell. `while (g_tc == g_ltc);`
  gives the high-word-first long compare. The frame-wait low-word delta is
  `(unsigned)y - (unsigned)g_ltc` with `long y` the whole-long snapshot local.
- `a = b = 0;` chained assignment reuses ax (xor ax,ax; two stores) vs two
  immediate stores for separate `a=0; b=0;`.
- `K - var` as `neg+add`: write `-var + K` (unary minus) to get
  `mov ax,[var]; neg ax; add ax,K` instead of `mov ax,K; sub ax,[var]`.
- A statement after an inner if/else that the image DUPLICATES into both branches
  must be written inside each branch (not at the merge) to match.
- MK_FP(seg,const) deref `*(int far*)MK_FP(g,2)` -> mov es,[g]; mov ax,es:[2]
  (matched first try). `abs(x)` inlines to cwd;xor;sub (matched first try).
- long fixed-point `(int)((long)a * (x) / c)` emits F_LXMUL then F_LDIV
  (the mod0:0613 helper), divisor pushed first.

K4_MOD02: 5/22 functions, 1679 bytes. Module still disabled (17 funcs to go).

### @04AF1 decoded (next): EGA mask-stream builder (~220 b, 0x4AF1-0x4BCC)

Two-phase run-length mask compiler. No inline asm -> si/di are register vars; dx
is a persistent mask accumulator across the loop (watch how C maps dx - it is NOT
a Borland register-var slot, so the accumulator may need specific structure).
Args: word far *src [bp+6], byte far *dest [bp+0xa].
Loop (re-entry 0x69f=0x4AFF, si/dx persist; si&=7 each phase):
  di = *src++;
  if (di==-1) { *dest++ = (byte)dx; *dest = 0; return; }
  si += di;
  if (si > 7) { *dest++ = (byte)dx; dx = 0; n = (si>>3)-1; while(n--) *dest++=0;
                si &= 7; }
  di = *src++;                               // 0x6f9=0x4B59 (second read)
  if (di==-1) { *dest++ = (byte)dx; *dest = 0; return; }
  dx |= ortable[si];                         // byte tbl @DGROUP 0x22a, [si+0x22a]
  si += di;
  if (si > 7) { *dest++ = (byte)dx; dx = 0xff; n = (si>>3)-1;
                while(n--) *dest++=0xff; si &= 7; }
  dx &= andtable[si];                        // byte tbl @DGROUP 0x232, [si+0x232]
  // loop
Two 8-byte DGROUP tables at 0x22a (OR masks) and 0x232 (AND masks) -> Stage 5.

K4_MOD02: 5/22 functions done (1679 b). 17 to go. Module still disabled.

### @04BCD next: scaled-offset-table precompiler (~257 b, 0x4BCD-0x4CCE)

Allocates 0x7530 bytes via MM_GetPtr (mod15:071B) into g_a0ef, then a
for([bp-0xa]=0; [bp-0xa]<0xc8; [bp-0xa]++) loop (200 scanlines) that builds a
per-row table of accumulated offsets. Two inner passes read word-lists through
far pointers constructed from the g_a0f3 / g_a0f1 segment+offset tables
(es:[bx+4]), accumulating a running offset si, writing words to the g_a0ef
output via a far pointer [bp-8], terminated by -1 (writes 0xffff). EGA GC port
writes outw(0x3ce,0x0104) and outw(0x3ce,4) select planes between passes.
Needs full trace of the far-ptr table construction next turn.

@04CCF after it: 4-arg far-ptr function (args [bp+6],[bp+0xa],[bp+0xc],[bp+0xe]),
a0000-segment screen writes, sorted-offset merge with -1 sentinels.

K4_MOD02: 6/22 (1899 b). 16 to go. Module still disabled.

### @04BCD RESOLVED: BuildScaleTables 258 b byte-exact (7/22), 3 iterations

Idioms learned:
- Far-pointer locals: a `far *` occupies 4 bytes (offset at the LOWER [bp] addr,
  segment at the higher). Declaration order still top-of-frame first, so the
  first-declared far ptr gets [bp-4]/[bp-2], the second [bp-8]/[bp-6]. (Had to
  declare src before dest.)
- `_disable(); outport(port,val); _enable();` INTRINSICS emit cli / mov dx,port;
  mov ax,val; out dx,ax / sti WITHOUT disabling register-var allocation - use
  these (not inline asm) when the function needs si/di as register vars.
- `si = si + di` (explicit) emits `mov ax,si; add ax,di; mov si,ax`; `si += di`
  emits the in-place `add si,di`. The image used the explicit form here.
- MK_FP(seg,const)[idx] and ((far*)MK_FP(s,4))[row]=FP_OFF(p) matched as written.

K4_MOD02: 7/22 (2157 b). 15 to go. Module still disabled.

### @04CCF next: sprite-to-screen mask renderer (large, 0x4CCF-?)

4 args: [bp+6]=word far* run-list, [bp+0xa]=row index, [bp+0xc]=signed x/offset,
[bp+0xe]=far-ptr offset table. Builds a0000-segment screen address from
g_a0a3+g_a0a1+ylook_a5d6[row] ([bx-0x5a2a]); negates [bp+0xc] when <0 for a skip
count ([bp-6]); then OR/AND mask passes like CompileMask but writing to screen
via stosb/rep stosb, reusing the g_22a table (0x22a) and 0x232. Locals
[bp-2..bp-0xe] (8 words). Full trace needed next turn; it is the on-screen twin
of @04AF1 CompileMask.

K4_MOD02: 7/22 (2157 b). 15 to go.

### @04CCF fully decoded (next): masked-sprite row renderer (~450 b, 0x4CCF-0x4E8D)

On-screen twin of CompileMask: writes plane-mask bytes to 0xa000 with clipping.
Args: word far *list [bp+6], unsigned row [bp+0xa], int xc [bp+0xc],
word far *offt [bp+0xe]. Locals (sub sp,0x10, decl order = dest first):
  byte far *dest  [bp-4]/[bp-2]   (seg 0xa000)
  int prev        [bp-6]
  int rbound      [bp-8]          = 0x140 - xc
  int delta       [bp-0xa]
  int mask        [bp-0xc]
  int bitacc      [bp-0xe]
  int n           [bp-0x10]
  register int si ; di = stosb ptr ; dx = short-lived scratch (pos = offt[si], NO slot)
Setup: bitacc=0; mask=0; rbound=0x140-xc;
  dest = MK_FP(0xa000, g_a0a3 + g_a0a1 + ylook_a5d6[row]);
  if (xc < 0) { prev=-xc; mask=0; bitacc=0; goto skip; }
  else { mask=0; bitacc = xc&7; FP_OFF(dest) += xc>>3; prev=0; list++; goto or_read; }
skip (04D18): paired-read clip-skip --
  si=*list++; dx=offt[si]; if(dx > prev) goto and_phase;    // odd read -> AND
  si=*list++; dx=offt[si]; if(dx <= prev) goto skip;        // loop
  goto or_phase;                                            // even read -> OR
or_read (04D76=0x916): si=*list++; dx=offt[si];
or_phase (04D8C=0x92c): delta=dx-prev; prev=dx; bitacc+=delta;
  if (bitacc > 7) { *dest++ = mask; mask=0; n=(bitacc>>3)-1; while(n--) *dest++=0;
                    bitacc&=7; }
  if (dx > rbound) return;                                  // 04DC0 jle continue else exit
  si=*list++; if (si==-1) goto term;                        // 04DC8
  dx=offt[si];
and_phase (04DE3=0x983): delta=dx-prev; prev=dx; mask |= g_22a[bitacc]; bitacc+=delta;
  if (bitacc > 7) { *dest++ = mask; mask=0xff; n=(bitacc>>3)-1; while(n--) *dest++=0xff;
                    bitacc&=7; }
  if (dx > rbound) return;                                  // 04E26 jg exit
  mask &= g_232[bitacc]; goto or_read;
term (04E3A=0x9da): delta = 0x140 - prev; bitacc += delta;  // note: uses 0x140, not prev-relative
  if (bitacc > 7) { *dest++ = mask; mask=0; n=(bitacc>>3)-1; while(n--) *dest++=0;
                    bitacc&=7; }
  return;
Two retf (04E82 term path, 04E88 the `return` early-exits). Goto-structured in C
(dual-entry clip-skip). dx-scratch may need care (short live range, no slot).

@04E8E after: graphics-init/layout fn (int 0x10 mode 0x1002, MM_GetPtr 0x1388,
push cs;call CacheLayoutGraphics-area).

K4_MOD02: 7/22 (2157 b). 15 to go.

### @04CCF WIP finding: in-loop fills are INLINE ASM

Transcribed the full goto structure (compiles, but not matching). The blocker is
register allocation: the image keeps ALL persistent locals (bitacc, mask, prev,
rbound, delta, n) in MEMORY with sub sp,0x10, using SI/DX/DI only as short-lived
scratch. Pure C (even with volatile) lets -O promote bitacc/mask into registers
(sub sp,0xe).
ROOT CAUSE: the two in-loop fills share ONE `les di,[bp-4]` across the mask-byte
`stosb` AND the zero/0xff `rep stosb` (04DA0, 04E06). That shared-di stosb+rep
pattern is inline asm; inline asm disables register-var allocation, which is
exactly why the image's layout is all-memory. The terminator fill (04E4C) is C
(`les bx; es:[bx]=0; inc [bp-4]` manual while-loop) - NOT asm.
FIX NEXT TURN: write the two in-loop fills as inline asm (les di,dest; mov al,
mask; stosb; mov cx,bitacc; shr cx,1 x3; dec cx; xor al,al/mov al,0xff;
mov mask,al; rep stosb; and bitacc,7; mov FP_OFF(dest),di). Keep si/dx as
compiler scratch (do NOT name them as locals, or inline them) so they do not
take memory slots; keep the terminator fill as the C while-loop. Target frame
sub sp,0x10 (8 words: dest[2],prev,rbound,delta,mask,bitacc,n).

K4_MOD02: 7/22 byte-exact (2157 b); @04CCF WIP in tree (module disabled).

## Idiom (t): a `long` arg loads its low word into dx while ax is reused for zeros
In `f(long a, int b)` with `a=0x118L, b=0`, Borland emits
`xor ax,ax; push ax; mov dx,0x118; push ax; push dx` — ax=0 is reused for BOTH
the int b and the long's high word, and the long's non-zero low word (0x118) is
pre-loaded into dx between the two pushes. Three plain int args `f(0x118,0,0)`
instead give `push ax; push ax; mov ax,0x118; push ax` (ax-late). So a dx-early
non-zero constant among reused-ax zeros is the tell of a `long` argument (or a
long/int arg boundary). When a call's arg types are ambiguous, read the CALLEE's
prologue: `mod14:0FA0` reads [bp+6]/[bp+8] as a long (low/high) via sbb and
[bp+0xa] as the int, which fixed the K4_MOD03 @06243 signature as (long,int).

## K4_MOD03.C (base 0x61B6) status
MATCHED (4/4 committed, 474 b): @061B6 grseg-range flag loop, @06213 gamestate
init, @06243 Game Over sequence, @06283 SaveTheGame (272 b, Carmack compress).
Key mod-3 externs found: gamestate @0x7a9c (0x56 b); g_a864/g_a866 map dims;
g_a869[3] plane sizes; g_a858 object-list head (link @0x48); g_7b6e (char),
g_a868 (char) display scale; g_a871 out-of-memory flag; g_a5b7 (window var).
mod13:0132 = far write (int,farptr,long); mod13:00E6 = far read (same sig);
mod13:051E = Carmack compress (0xabcd tag); mod15:071B=MM_GetPtr,
mod15:0990=MM_FreePtr, mod15:0F6D=MM_SetLock(?), mod0:07AB=huge-ptr normalize.

### NEXT TARGET @06390 (large, ~0x130 b, decoded; the 0640E retf is an OOM
early-return, control continues to 0640F — ONE function, not two):
  read gamestate via mod13_00E6(handle, (far)g_7a9c, 0x56L); if 0 return 0;
  g_7b6e >>= 1; g_a868--; Func6743(0);   // far call same-seg (push cs;call near)
  if (g_a871) { g_a871=0; mod19_1046(0x14,8); g_a5b7+=0x14;
                mod19_0EB1(str@0x259); mod22_0A84(); mod14_0EED(); return 0; }
  g_7b6e <<= 1; g_a868++;                       // 0640F grow path
  bp_a = g_a866*g_a864*2; mod15_0F6D(1); MM_GetPtr(&bp_c,(ulong)bp_a);
  mod15_0F6D(0);
  if (g_a871) { ...same OOM block, str@0x279... return 0; }
  // 0648C: si=0; then a loop at 0648C+ (decompress/read planes) -- NOT yet decoded
Needs Func6743 forward-decl (same-segment far fn at seg-off 0x593) and the
0648C+ tail decoded before reconstructing.

## Idiom (u): while(1) with trailing dead jmp exit / jmp loop
`while(1){ ...; if(c){ S; continue; } break; }` compiles to
`je exit; S; jmp loop; <dead jmp exit>; <dead jmp loop>`: Borland threads the
break's je directly to the exit, orphaning the break's own `jmp exit` and the
while(1) back-edge after it. A clean `if(!c) break; S;` instead gives just
`je exit; S; jmp loop` with NO dead tail. So two dead jumps (one to exit, one
to loop top) after the body's loop-back are the tell of the continue/break form
(K4_MOD03 @06390 object-restore loop).

## K4_MOD03.C progress: 10/N functions, 1641 b (41% of module-3 code 0x61B6-0x7159)
MATCHED & committed: @061B6, @06213, @06243, @06283 (SaveTheGame),
@06390 (LoadTheGame 645b), @06616, @06634 (ScanInfoPlane), @066F1, @06711,
@06743 (SetupGameLevel). K4_MOD03 stays DISABLED in modules.txt until complete.

### NEXT TARGET @0681F (large, object-array setup; calls mod1:0000):
  di = arg; { long free = mod15_0EEF(); }  // [bp-6]=dx hi, [bp-8]=ax lo
  if (free >= 0x800) { g_a83a=0; g_a838=5; goto music; }   // 06844
  else { g_a83a=0; g_a838=0; for(si=0;si<6;si++){          // 06852 loop
      mod13_10F9(si+0x73);                                  // 06862
      *(byte far*)MK_FP(0x2a88,si+0x73) &= ~(byte)g_7b6e;   // fardata 0x2a88!
      if (g_7c55[si]) mod15_0A5B(&g_7c55[si], 3);           // 0688B
  } ... }
  Then "Too many..." error path (mod19_1046(0x1a,8), mod22_0C62), and
  06903: adjust g_a5b3/g_a5b5 by 0x30, call mod1:0000(di,&bp_2,&bp_4).
Note: references FAR DATA segment 0x2a88 (a plane/tile-attribute array) and
g_7c55[] (song/chunk purge table) - Stage-5 data.

### Idiom (v): unsigned near-data globals for direct memory ops
A near-data global written as `g += reg_expr` emits `add [mem],ax` only if the
global is declared `unsigned`; as signed `int` Borland emits load-add-store
(`mov dx,[mem]; add dx,ax; mov [mem],dx`). Likewise `g - imm` as an rvalue
arg emits `sub ax,imm` when g is unsigned, but `add ax,-imm` when signed int.
Window/coord globals (g_a5b5, g_a5b7) are unsigned. (A `+= const` to memory is
`add [mem],const` either way, so flipping to unsigned is safe for matched fns.)
Also confirmed: far-data symbol in its own segment (e.g. seg 0x2a88) declared
`extern unsigned char far fdata_2a88[];` gives relocated SEG load + disp16
index (`and es:[si+off],dl`), both reloc bytes masked by objdiff.

## K4_MOD03.C now 11/11, 2022 b (@0681F done). NEXT: @0699C (long dec loop).

### Idiom (w): unsigned globals and forward-branch sizing
`(unsigned long)g` where g is a signed int global emits `cwd` (sign-extend, +1
byte) vs an unsigned g's zero-extend (`push 0`). That extra byte can push a
forward conditional jump (an if-body skip) just past the rel8 limit (127),
making Borland emit the inverted long form (`jge X; jmp end`) instead of the
image's short `jl end`. Fix: declare the global unsigned. (g_a862 demo size.)
A whole-function size mismatch of a few bytes with an otherwise byte-identical
body is the tell: look for a sign/zero-extend or a shr/sar earlier.

## K4_MOD03.C 15/15 (2552 b). NEXT: @06BAE (demo playback setup).

### @06BAE scope (NEXT, large): 912 bytes (0x6BAE-0x6F3E), multi-return
Post-death retry menu. Confirmed single function spanning 0x6BAE..0x6F3E with
several mid-function retf exit points (0x6EC3, 0x6F00, 0x6F06) + final epilogue
0x6F39 (pop di; pop si; ...). Head (deterministic, ~0x70 bytes):
  bx=g_a86f<<2; FSTRCPY(g_7b0a, g_18f4[bx])     // far-ptr table @0x18f4
  mod1_0000(g_7b0a, &bp_8, &bp_a)               // measure level name
  mod0_310a(0x7ae2, 0, 8)                        // (args 0x7ae2,0,8)
  if (--g_7aec >= 0) { big menu } else goto 0xd89(late block)
  menu: US_CenterWindow(0x14,8); g_a5b7+=3; US_Print(0x2ff "You didn't make it
  past"); ...; US_Print(0x317 "Try Again"); US_Print(0x321 "Exit to
  Shadowlands"); mod14_08B6(); selection loop with VWB cursor via mod22_0F83
  (DrawPic?) / mod22_0FCC (Bar?), keyboard, time-based color g_a5bf/g_a5c1
  (mod0:0702 long shift), multiple exits. Strings: 0x2ff,0x317,0x321.
This is a big interactive menu (US_HandleMenu-style); all-or-nothing in objdiff,
so it needs a dedicated focused reconstruction pass. After it: @06EC4 is NOT a
separate fn (no prologue) - it's a branch target inside @06BAE.

## K4_MOD03.C 16/17 (3465 b, 87%). @06BAE DONE (912-b menu).
### @06F3F GameLoop (LAST fn, ~538 b, 0x6F3F-0x7158): state machine + switch
Head: if(g_7af2==6) goto L_6FC4; g_7aee=g_474a; g_474a=0; Func6743(1)[push cs;
call]; OOM handling (g_a871): print "Insufficient memory" (0x335), mod14_0EED,
retry Func6743(1), else mod1_0223(0x358 "GameLoop: Insufficient memory to load
world map!"). L_6FC4: g_a85c=0; mod18_0AF1(); mod4_21B8().
SWITCH at 0x7016: bx=g_7af2-1; if(bx<=0xc) jmp cs:[bx*2+0xf8f]; else default.
Jump table @0xf8f (linear 0x713F, 13 words, 26 b to module end 0x7159):
  0e7f 0eec 0e86 0f6a 0d9a 0e14 0eec 0f62 0f6a 0f6a 0f6a 0f6a 0eec
Cases (g_7af2 -> linear): 1->702F Func6BAE(); 2/7/13->709C; 3->7036 (mod18_09E5
(0xd), g_a844=g_a86f, g_7aa0[g_a86f]=1, mod9_0BA7, check g_7ae0==8); 4/9/10/11/12
->711A default; 5->6F4A (loops back into head!); 6->6FC4; 8->7112 (mod14_08B6;
return). Default 0x711A: if(g_7aec<0) goto 0x7124 (push cs;call 0x93; mod2_1BE4
(g_7ad2,g_7ad4,g_7ae0); return) else jmp 0xda6 (0x6F56, loop back to Func6743).
Multiple retf exits: 0x7099 (mod2_1BE4 play then return), 0x70DC, 0x7119, 0x713E.
Backward-jumping cases => this is a loop with the switch inside; likely needs
gotos to match. NOTE (memory switch-jumptable-pad): a switch adds a 1-byte align
pad; objdiff may under-report the trailing fn until Stage-6 link. This is the
single hardest fn in the module; after it, ENABLE K4_MOD03 (first full game
module). Cross-module calls: mod2_1BE4 (play level), mod4_21B8/21B8,
mod18_0AF1/09E5, mod9_0BA7, mod16_0132, mod5_0B2D, mod14_0EED/08B6.

### @06F3F full case decode (for focused reconstruction next):
Pre-switch (goto state machine, backward gotos): head does Func6743(1) retry +
OOM prints; L_6FC4(0xe14): g_a85c=0; mod18_0AF1; mod4_21B8; if(g_7af2!=6)
{memset(g_7ae2,0,8); } mod22_0982; if(g_7b5e){ if(g_7af2==6) goto L_6FC4;
if(g_7af2==1) goto reload(0x6F56); mod1_031D(); } g_a844=0xffff; switch.
Case 1(702F): Func6BAE(); break(0xf6a). Case 3(7036): if(g_a86f)mod18_09E5(0xd);
g_a844=g_a86f; g_7aa0[g_a86f]=1; mod9_0BA7(); if(g_7ae0!=8){g_7aea=0;break;}
Func61B6()[push cs;call]; mod16_0132; mod22_0982; mod5_0B2D;
mod2_1BE4(g_7ad2,g_7ad4,g_7ae0); return. Cases 2/7/13(709C): if(g_a86f==0) goto
0x70DF; mod18_09E5(0xd); g_7aea=0; g_a844=g_a86f; g_7aa0[g_a86f]=1;
if(g_7af4==0) break; if(g_a86f!=2) break; mod14_08B6(); return. 0x70DF block
(shared): si=g_a836; g_a836=g_a834; mod19_1046(0x1a,8); g_a5b7+=0x19;
mod19_0EB1(0x389 "One moment"); g_a836=si; break. Case 8(7112): mod14_08B6();
return. Default/break(0x711A=0xf6a): if(g_7aec<0) goto 0x7124 else goto
reload(0x6F56). 0x7124: Func6093()[push cs;call 0x93=0x6093?]; 
mod2_1BE4(g_7ad2,g_7ad4,g_7ae0); return. Needs gotos; jump table must emit
bytes: 0e7f 0eec 0e86 0f6a 0d9a 0e14 0eec 0f62 0f6a 0f6a 0f6a 0f6a 0eec.
New externs needed: g_474a,g_a85c,g_7b5e,g_a834,g_a836,g_7af4,g_7ad2,g_7ad4,
g_7ae0,g_335,g_358,g_389, mod18_0AF1/09E5, mod4_21B8, mod9_0BA7, mod16_0132,
mod5_0B2D, mod2_1BE4, mod1_031D, Func6093 (same-module @0x6093).

## K4_MOD03.C COMPLETE 17/17 (4003 b, 100%) — ENABLED. First full game module.
@06F3F GameLoop DONE. Keys to matching the state-machine switch:
- Register local: `register int si;` forced SI (prologue `push si`), not `sub sp,2`.
- `case 5: goto restart; case 6: goto L6FC4;` first in switch -> dead jmp
  trampolines right after the dispatch (0x702A/0x702D), table optimized to point
  directly at the labels (jump-to-jump leaves the trampolines dead).
- Dead implicit case-break artifact (idiom x): a case ending in an inner
  `if(c) stmt; else { ...; return; } break;` emits a dead `jmp <break>` before the
  next case (Borland jump-to-jump leaves it). Needed twice in case 2/7/13 (one
  after the if-block via `else{moment}`, one after moment via trailing break) and
  once in case 3.
- Out-of-line cold block: `if(g_7aec>=0) goto reload; <block; return>` emits
  `jl block; jmp reload; block:...` (matches) vs inline `if(<0){..}goto` which
  places the block first. Use the inverted-condition goto to push the taken block
  out of line before the trailing jump.
Total enabled: 12 modules, 41163 bytes, 100%.

## K4_MOD02.C RenderMaskedRow @04CCF WIP 132/442 b (module disabled)
Masked EGA sprite-row scaler. Discoveries this session:
- Inline-asm fast fills: the or_phase/and_phase byte+run flush is hand asm
  (les di,dest; mov al,mask; stosb; mov cx,bitacc; shr cx,1 x3; dec cx;
  xor al,al / mov al,0ffh; mov mask,al; rep stosb; and bitacc,7; mov dest,di).
  The term flush is plain C (*dest++=mask; while(n--) *dest++=0). Presence of any
  asm disables register-var alloc for most locals -> all-memory 0x10 frame.
- bitacc must be `word` (unsigned): `if(bitacc>7)` emits cmp+jbe, shr not sar.
- Zero prologue coalescing: `mask = bitacc = 0;` (chained) -> xor ax,ax + two
  stores, matching; two separate `=0` stmts give immediates (wrong here).
- REGISTER-ALLOC KEY: image keeps the list element in SI and offt value in DX.
  Borland has one reg-var slot (DI is reserved by the asm `les di`). Declaring
  BOTH `register int si; register int dx;` (si first) wins SI for si; dx can't get
  DI so it falls to DX scratch. Single `register int si` loses SI to the more-used
  dx (swap). This both-register trick is the fix.
- do-while for the xc<0 skip loop gives the non-inverted `jle skip` (a while(1)+
  continue inverts to `jg or_phase`).
REMAINING (long tail): Borland emits dead loop-back `jmp skip`/`jmp or_read`
(idiom u) that the do-while omits; recurs in the and_phase->or_read loop. Then
module 2 still has ~14 unwritten functions and needs Stage-5 data before enable.
Enabled set unchanged: 13 modules, 48591 b, 100%.

## K4_MOD04.C started (debug-keys module, 7159-96CC, ~24 fns). 2/24 done, enabled=no
@07159 DebugObjects (132 b) DONE: walk g_a858 list, count obclass!=0 vs ==0, show
  tally. Idiom: chained `di = total = 0` -> shared xor-ax zero init.
@071DD DebugMemory (218 b) DONE: Total/Used/Free near-heap KB = (g_a09d+g_a095+
  g_a099)/0x400, MM_UsedMemory()/0x400, MM_FreeMemory()/0x400 (F_LDIV helper).
NEXT @072B7 SpriteTest (901 b, interactive): window + "Sprite Test"/"Chunk:",
  clamp sprite idx si to [0x7c,0x208], di=shift 0..3; compute sprite far ptr
  (ax=si; imul; add 0xf748; seg [0xc7d7]); grseg g_7b6f[si]; VWB_DrawPic
  (mod22_0DBC); dump ~9 header fields es:[bx+0..0x10] via US_PrintSigned(0xd66)/
  mod19_0D8E with labels 0x47f..0x491; shift pos via mod22_0E4C; VW_UpdateScreen;
  IN_UserInput(mod14_0E2D) scancode switch: 0x48/0x49 (pgup/left?) si--, 0x4d si++,
  0x50/0x51 di-- (wrap 3)/di++ (wrap 0), 0x4b exit; loop back to clamp (jmp 0x1d5).
  Register si (sprite idx), di (shift). Big interactive fn -> focused pass.
Then @0763C and the rest of module 4's ~21 fns.
Enabled set unchanged: 13 modules, 48591 b, 100%.

@072B7 SpriteTest (901 b) DONE (3/24). Interactive sprite/chunk viewer.
  Keys: unsigned switch(scancode) -> cmp/ja (sc MUST be unsigned, not int).
  Two-entry redraw loop (full on chunk change, partial on shift change) =
    while(1){ clamp+full-dump; saved=si; do{ partial+input+switch } while(si==saved); }
  The do-while(si==saved) inverts to `jne L; jmp redraw; L: jmp top` - the exact
  image tail. A goto pair (`if(si!=saved)goto top; goto redraw;`) or nested for+
  break both emit an EXTRA jmp. Lesson: a two-target backward loop tail wants
  while(1)+inner do-while(continue-cond), not gotos.
  Also: far sprite-table ptr via MK_FP(g_c7d7, si*0x12+0xf748); grseg size calc
  (hdr[3]+hdr[7]*5+0xf)&0xfff0; dead `accum += size` store kept by -O (never read).

@0763C DebugVideo (291 b) DONE (4/24). EGA page dump + bioskey ESC-wait.
  - busy-wait on scancode: `while(!g_a5c7)` (word-promote mov al/mov ah,0/or ax,ax),
    NOT `==0` (which Borland folds to a byte cmp).
  - direction split written `if(di<0xce00){forward}else{reverse}` so the forward
    loop is the fall-through (image: jae reverse; forward; ...; reverse:).
  - two for-loops call mod23_0499(di+(si<<6), si*0x28, 0x28, 1); si<<6 => mov cl,6.
@0775F (98 b) WIP (26/98 match, semantics EXACT). void f(int a, int b):
  seg8=g_89a5[b]; seg6=g_89a5[a];
  for(i=0;i<0x40;i++){ si=i&0xf; save=seg8[i+0x10]; di=seg8[si];
    seg6[si]&=di; seg6[i+0x10]&=di; seg6[i+0x10]|=save; }
  BLOCKER: register permutation. Image: masked->SI, value->DI, seg6->CX,
  counter->DX (register kw honored for si/di). Borland -O here instead steals
  SI for the loop-invariant seg6 (seg6->SI, masked->DX). register keyword and
  decl order have NO effect (verified 6 variants + CSE). value->DI matches in
  both. Revisit (maybe a surrounding-context or pragma effect) before enabling.
Then @077C1, @0792A ... (~20 more fns in module 4).
Enabled set unchanged: 13 modules, 48591 b, 100%.

NEXT @077C1 (361 b): debug file-dump ("WORKING" window, mod22_0982/mod19_1046/
  mod19_0E13; mod22_0A84). Loop si=0x787..0x796 writes bytes via mod13_10F9.
  Then main loop over objects: es=[0xc923]; if g_89a5[si]!=0 skip; reads
  es:[si+0xbb2], es:[si+0x227a], es:[si+0x1716]; builds report lines via a
  sprintf-ish CM.LIB STRCPY + a NEAR `push cs; call Func775F(si, x+0x6b)`
  (intra-seg far-call to our own @0775F). Register-heavy; do after @0775F's
  allocator puzzle is cracked (same g_89a5 table + Func775F interplay).

## ES/BX scheduling finding (far-pointer var-index accesses) - KEY
Borland `-G` (speed, REQUIRED - its absence changes all fn sizes) schedules the
seg-load (mov es,..) vs index-compute (mov bx,..) for a variable-index far deref
`((T far*)MK_FP(seg,0))[idx]` CONTEXT-dependently:
 - Isolated single access: BX->ES (mov bx; shl; mov es; es:[bx]).
 - In a LOOP over a GLOBAL-segment far array (one access/iter): ES->BX
   (mov es,[glob]; es:[si+disp]) == what the image does for @077C1 etc.
 - @0775F's pattern (segment cached in a LOCAL [bp-2] / REGISTER cx, MULTIPLE
   accesses/iter with es toggled seg8<->seg6): mine=BX-first on the seg8 read &
   ES-first on the seg6 RMW; image is the exact opposite. This is the lone
   anomaly; constant-index far reads (SpriteTest grseg[3]) always match.
=> @077C1 (global seg [0xc923], loop) should MATCH; @0775F needs a different
   lever (revisit). Lesson: var-index far reads match best over a global seg
   in a loop; a local/register-cached seg with multiple accesses may not.

## @077C1 MATCHED (361 b) - validates the ES-first finding
Func77C1 (WallDebug tile-property scan, 361 b) reconstructed byte-exact on the
first compile. Confirms: var-index far reads over a GLOBAL segment (g_c923) in a
loop schedule ES-first == image (unlike @0775F's local/register-cached case).
Structure: US window + "WORKING"; cache loop chunks 0x787..0x796 (mod13_10F9);
main for(si=0;si<0xb64) over tiles, skip if g_89a5[si]==0, else read 4 wall-
property planes at far offsets 0xbb2/0x227a/0x1716/0x2dde (&7), call Func775F for
each nonzero (offsets +0x6b/+0x73/+0x72/+0x7a), and for planes 3&4 log a message
line (STRCPY/LTOA1 radix10/STRCAT/mod1_0223) when value>1. Notes: unsigned char
far* for the zero-extended byte reads; di>1 is signed (jle); string helpers are
non-inlined externs (NOT <string.h> intrinsics); data addrs are DGROUP fixups
(objdiff-masked). Module 4: 5/24 fully matched + @0775F 40/98.

## @0792A MATCHED (DebugKeys, 1156 b) - largest fn in module 4
Func792A (debug/cheat key dispatcher) reconstructed byte-exact. ~16 blocks, each
`if (Keyboard[sc] && DebugOk) { action; return 1; }`: border color, object list
(->Func7159), item-give variants, god mode, free items, jump cheat, memory
(->Func71DD), no-clip, video dump (->Func763C), slow motion, sprite test
(->Func72B7), extra-VBL count, warp-to-level, wall debug (->Func77C1), reset.
Lessons learned reconstructing it:
 - US_CenterWindow(width,height): the disassembler GROUPS the 2nd push's
   `mov ax,width` between the two pushes; always verify both args from bytes.
 - 3 text-input blocks do `g_a5b7 += 6` after CenterWindow (easy to miss).
 - US_LineInput idiom: image materializes `ok = !LineInput(...)` (neg;sbb;inc;
   store) then `if(!ok){ parse }`; MUST be `if(!ok){body} return 1;` (one shared
   tail return), NOT `if(ok) return 1;` (that emits an extra early return).
 - Range tests: `di>=0` -> `or di,di; jl`; `di>0` -> `or di,di; jle` (warp uses
   >0 i.e. jle, NOT >=1 which gives cmp di,1/jl). Match the exact cmp.
 - Forward same-segment call (free-items -> Func9034 @9034): image is
   `nop; push cs; call near`; OBJ emits `9a`+reloc; objdiff matches both. Needs
   Func9034 DEFINED in the file (stub for now) so the ref resolves same-segment.
Module 4: 6/24 fully matched + @0775F 40/98 + Func9034 stub (placeholder).

## @07E23 scope (ServiceDebugKeys, 717 b) - NEXT, fully decoded
Main debug/function-key service. Series of `if(flag){action}` blocks:
 - F-key gate [0xc7d9]/[0xc701]; pause [0xc6c7]: mod18_0B09; VW window "PAUSED"
   (g_60c); clear [0xc6c7]; mod18_0AFE; then wait on scancode [0xa5c7].
 - scancode branches: cmp byte[0xa5c7] vs 0x3b(F1),0x3c,0x41,0x43(=restore?),1.
 - save/restore: mod22_008E; mod18_0B09; CPUTS(g_613 "C:>"); IN wait; mod22_00AA(2);
   mod22_00E7([0xa5d0]); object g_a856->[0x3e,0x40,0x42,0x44]=0xffff (reset box).
 - panel toggles via mod18_073F/07C4 ([0xc6b7]/[0xc6bb]/else), mod13_0B0A.
 - backward calls (defined): Func792A (@0803F), Func7DAE (@0802D).
 - FORWARD same-seg calls (need in-file stubs): Func8833 (0x16e3), Func91D4
   (0x2084), Func9209 (0x20b9) -- emit `nop; push cs; call near`.
 - tail: if([0xc703]) mod14_08B6; mod1_0223(0); return (void).
Needs: obj struct for g_a856 (fields at 0x3e..0x46), new externs for the many
[0xc6xx]/[0xa5xx] flags & strings (g_60c,g_613), mod18_0AFE/0B09/073F/07C4,
mod22_008E/00AA, mod16_0132/0D44/183E, mod20_2580, mod5_09A5, mod13_0B0A, CPUTS.

## @07E23 MATCHED (ServiceDebugKeys, 711 b)
Main debug/function-key service. Two new idioms cracked:
 - Scroll-pair save `g_a5cc=g_a5c1; g_a5ca=g_a5bf;` is actually a LONG (dword)
   copy `g_a5ca = g_a5bf;` where g_a5bf/g_a5ca are longs (the a5c1/a5cc halves
   are the high words). Borland long-copy loads HIGH then LOW into ax/dx and
   stores HIGH then LOW -- matches the image's parallel load/store (2 separate
   int assigns compile serially and do NOT match).
 - The in-range scancode block and the 0x43 block are INDEPENDENT ifs (the
   first body falls through to the second check), NOT if/else-if (else-if adds
   a skip-jmp). Scancodes are mutually exclusive so both work logically.
Also: US_CenterWindow(8,3) for PAUSED; while(g_a5c7!=1) busy-wait is a byte cmp
(!=nonzero stays byte, unlike ==0 which word-promotes); 3 more forward stubs
(Func8833/91D4/9209). Module 4: 8/24 fully matched (3936/4011 b) + @0775F 40/98
+ 4 placeholder stubs.

## @080F0 MATCHED (number-to-tiles renderer, 127 b)
Renders a long as a right-justified row of digit tiles: LTOA(val,buf,10) (0x30a0,
long ltoa), STRLEN (0x3b1c), then two loops drawing mod22_0AA4(x,y,tile): pad
loop (si>len) draws blank tile p4; digit loop (si>0) draws p4+buf[len-si]-0x2f.
Signature (int p1,int p2,int p3,int p4,long val); locals `int len;[bp-2]` +
`char buf[0x14];[bp-0x16]` (scalar before array per frame rule). SI/DI tie-break:
mark ONLY the loop counter `register` (->SI); p1 auto-allocates to DI. Module 4:
9/24 fully matched (4063/4138 b).

## @0816F scope (score/status screen draw, 1274 b) - NEXT, partially decoded
Draws a tile-bordered dialog then the score/status readout. Patterns:
 - Box border: mod22_0AA4(x,y,tile) corners(0x36,0x38,0x3c,0x3e)+edges(0x37,0x3d
   top/bottom, 0x39,0x3b left/right) via two si loops; VWB_Bar(mod22_0DBC) fill.
 - Repeated readout block: set g_a5b7/a5b5/a5b3 (print x/width/color); sprintf
   (0x3d37, ds:g_7b0a) from a level-indexed long table [bx+0x18f4/0x18f6] where
   bx=g_7aea<<2; US_MeasureString (mod1:0000 -> &[bp-0xc],&[bp-0xa]) to center;
   US_Print(mod19_0EB1); VWB_Bar; Func80F0(x,y,ndigits,tilebase,longval) for the
   number (longs from g_7ad2/g_7ad4, g_7ad6/g_7ad8, etc.).
 - Backward call Func80F0 (@0833C, defined). New externs: SPRINTF(0x3d37),
   mod1_0000 (US_MeasureString), many strings (g_617,g_620,g_626,...), level
   tables g_18f4/g_18f6, score longs g_7ad2.. ; locals int[bp-0xc],[bp-0xa].
Module 4 unchanged at 9/24; this is the next target.

## @0816F MATCHED (score/status screen, 1274 b)
Reconstructed byte-exact. Lessons: Func80F0 arg order must be read exactly from
the pushes (block C (0x50,0x48), block D (0xb0,0x48), block I (0x80,0x80) - easy
to transpose); the g_7aee 3-way dispatch is a switch (loads var into AX once),
NOT if/else-if (repeated memory compares); FSTRCPY(g_7b0a, g_18f4[g_7aea]) where
g_18f4 is a char far* table (push ds for near dest -> far); US_MeasureString
(mod1:0000) centering `((0x14-mh)>>1)+0x28-2` with mh unsigned (shr); long score
args are direct (g_7ad2 long) or (long)int with cdq (g_7ada/g_7aec/g_7adc).
Module 4: 10/24 fully matched (5337/5412 b) + @0775F 40/98 + 4 stubs.

## @08669 MATCHED (scroll-edge refresh, 458 b)
Draws newly-exposed screen edges after a scroll via mod23_0499 (VW_ScreenToScreen,
4 args) + mod22_042E (3 args) + mod22_0A84 (update). Key idioms:
- `g_c7db - (0x10 - si)` must be written `-(0x10 - si) + g_c7db` to get the image's
  `neg ax; add ax,[c7db]` (keep result in AX) instead of `mov dx,[c7db]; sub dx,ax`.
- REASSOCIATION BOUNDARY: `g_a877 - 0xa8 + g_c7db` with BOTH globals `int` lets -O
  reassociate to `[a877]; add [c7db]; add -0xa8` (memory operands grouped, const last).
  Declaring g_c7db `unsigned` (int - const + unsigned) creates a type boundary that
  forces strict left-to-right `[a877]; add -0xa8; add [c7db]` — matching the image.
Module 4: 11/24 fully matched + @0775F 40/98 + 3 stubs.

## @08833 MATCHED (status-screen presenter, 438 b)
Sets up the window, saves/restores g_a836, three VW_ScreenToScreen copies,
calls Func816F, then two scroll animation loops (in: g_a877 0x10->0xa8;
out: g_a877->0). Key idioms:
- FUNCTION ORDER in the .C must match image address order, else objdiff
  --resync mis-anchors AND the final link won't match. Moved the Func9034
  stub to AFTER Func8833 (8833 < 9034 in the image).
- `g_a877 += (g_a5ce<<3)` emits `add [mem],ax`; the image uses load/add/store
  (`mov dx,[a877]; add dx,ax; mov [a877],dx`) -> write it as the explicit
  `g_a877 = g_a877 + (g_a5ce<<3)`.
- K&R NO-PROTOTYPE call: mod16_0C3B is called `(0x1519,0x715)` (two int pushes)
  in one place and with a long `0L` in another (`xor ax;xor dx;push ax;push dx`).
  Same function, different arg forms => declare `extern void mod16_0C3B();`
  (empty parens) and write the zero calls as `mod16_0C3B(0L)`. A long 0 fills
  both arg words with 0, so it works as (0,0). A real prototype can't do both.
- chained assign `g_a836 = g_a879 = X` stores a879 first then a836.
Module 4: 12/24 fully matched + @0775F 40/98 + 2 stubs (91D4, 9209).

## @089E7 MATCHED (scroll/clip-bound setup, 222 b)
Computes refresh window bounds from an object's position (obj offsets 0xa/0xc/
0x28 accessed via ((unsigned*)o)[5/6/0x14] since the struct uses pad8). Idioms:
- if/else BRANCH ORDER: the image tests `< const` with the zero-case as the
  TRUE/first branch (jae skips to the subtract). Write `if (x < K) v=0; else
  v=x-K;`, NOT `if (x >= K) v=x-K; else v=0;` (the latter emits jb, not jae).
  Same for the `if (g_a86f == 0) {..} else {..}` selector.
- UNSIGNED defeats constant-folding: `g_c7d1 + 0x15 - 1` with g_c7d1 SIGNED folds
  to `add 0x14`; with g_c7d1 UNSIGNED it stays `add 0x15; dec ax` (matches image).
  Unsigned also uses `sub ax,4` for `-4` where signed uses `add ax,0xfffc`.
  (The 0-clamps stay signed ints so `if(x<0)` isn't optimized away.)
Module 4: 13/24 fully matched + @0775F 40/98 + 2 stubs (91D4, 9209).

## @08AC5 MATCHED (scroll-to-object, 330 b)
Follows an object with the refresh window (H+V deltas, clamp +/-255), shares
@089E7's bounds tail. Idioms:
- SI/DI ASSIGNMENT: to get pointer->SI and the int delta->DI, declare the int
  register FIRST and a `register obj *p = o` SECOND (first register decl -> DI,
  second -> SI, per Func7159). Plain param auto->SI but the delta then spills to
  stack; marking the param register puts it in DI (wrong). The p=o copy still
  compiles to a single `mov si,[bp+6]`.
- The >= branch adds a sprite-width margin: `o->f26 + 0x10 - (base+0xc00)`.
- SIGNED clamp constant: `di <= 0xff00` compiles UNSIGNED (ja) because 0xff00 is
  int 65280 (unsigned); the image uses SIGNED jg, so write `di <= -256`
  (= 0xff00 as a signed int). The SET `di = 0xff01` is fine (truncates to -255).
- early `if (g_a85c != 0) return;` and `if (di==0 && tmp==0) return;` -> jmp epilogue.
Module 4: 14/24 fully matched + @0775F 40/98 + 2 stubs (91D4, 9209).

## @08C0F MATCHED (follow-object scroll, per-class, 545 b)
The module's hardest function: follows an object with per-obclass special cases
(obclass 0xc20/0xc7a oscillators, a 0x1328.. group, a general chase with signed
imul/sar), then the shared clamp+bounds tail. New idioms (all verified via
isolated tests):
- `int_lvalue -= (unsigned_expr)` emits load/sub/store; cast to `(int)(...)` to
  get the direct `sub [mem],reg`. (op= is the direct form; the type mismatch
  was defeating it.)
- `h = v = 0` chained-zero shares one `xor ax`+two stores; `v=0; h=0` emits a
  separate `xor di,di` + `mov [mem],0`.
- CSE RELOAD via goto: `if (f28==d8) goto L; if (f28<d8)...` reloads `o->f28` for
  each compare (separate basic blocks), matching the image; a nested
  `if (f28!=d8){ if(f28<d8).. }` lets Borland reuse ax. The Keen source used a goto.
- unsigned `f28 - 0x200` -> `sub ax,0x200`; int -> `add ax,0xfe00`.
- g_a5ce declared unsigned (forces jbe/jae in the oscillator deltas; imul low word
  is sign-agnostic so `d6*g_a5ce` still emits imul).
Module 4: 15/24 fully matched + @0775F 40/98 + 2 stubs (91D4, 9209).

## @08EE0 MATCHED (InitObjArray, 115 b)
Keen-4 variant of Keen Dreams InitObjArray (kd_play.c). Links the free list
(`objarray[i].prev = &objarray[i+1]; objarray[i].next = 0;` for i<100), then
`objfreelist = &objarray[0]`, zeroes lastobj + two extra Keen-4 globals
(g_c637, g_c639), and GetNewObj()s the player (g_a858) and score (g_a856) objs.
Keen 4 OMITS the `objarray[MAXACTORS-1].prev = NULL` post-loop fixup that KDREAMS
has. Confirmed obj layout: next@0x48, prev@0x4a; objarray base 0xa889, stride 0x4c.
Each loop iteration emits THREE `imul 0x4c` (no index CSE across the two stores).
Module 4: 16/24 fully matched (+ @0775F 40/98, + stubs 8F53, 91D4, 9209).

## @08F53 MATCHED (GetNewObj, 126 b)
Keen-4 variant of KDREAMS GetNewObj: pull from objfreelist (or &dummyobj@0xc655
when usedummy, returning 0xffff; else Quit via mod1_0223), memset(new,0,0x4c),
link at list tail, set new->f2=1 (active) & new->f6=1 (needtoclip), objectcount++
(g_c639), return 0. Returns int (callers ignore it). KEY: `new->prev = lastobj;`
is OUTSIDE the `if(lastobj)` (only `lastobj->next = new` is guarded) - matches
KDREAMS exactly ("new->next is already NULL from memset"); nesting both defeats
the shared bx=new the tail relies on. Module 4: 17/24 (+ @0775F 40/98, stubs 91D4,9209).

## @08FCD MATCHED (RemoveObj, 102 b, first try)
Keen-4 variant of KDREAMS RemoveObj: Quit if gone==player(g_a858); RF_RemoveSprite
(&gone->f46); Keen-4 extra `if(gone->f0==0x21) RF_RemoveSprite(&gone->f42)` (2nd
sprite); unlink (`if(gone==lastobj) lastobj=gone->prev; else { gone->next->prev=
gone->prev; gone->prev->next=gone->next; }` - Keen 4 moves the fwd-link fixup INTO
the else, unlike KDREAMS where it's unconditional); push onto objfreelist.
`register obj *gone` param -> SI directly. Module 4: 18/24 (+ @0775F, stubs 91D4,9209).

## @09034 MATCHED (GivePoints, 79 b)
`g_7ad2(score,long) += points(unsigned)` via add/adc zero-extend; `if(g_3bd6)
return;` then `if(score >= nextextra)` (SIGNED long compare: jl high, jne, jb low)
play sound mod18_09E5(0x11), g_7aec++ (lives), `g_7ad6 *= 2`.
KEY: the compound `long *= 2` emits the F_LXMUL helper (xor cx,cx; mov bx,2; lcall),
but `long = long * 2L` is optimized to inline `shl dx,1; rcl ax,1`. Use `*=` to
force the helper. Module 4: 19/24 (+ @0775F 40/98, stub 91D4, 9209).

## @091D4 MATCHED (StopMusic, 53 b) - verified by direct byte compare
Stops SC music (mod18_0B09) then frees the six cached song lumps:
`for(i=0;i<6;i++) if(g_c917[i]) mod15_0A5B(&g_c917[i], 3);`. Loop counter -> SI.
NOTE: objdiff --resync mis-anchors this (and @09209/@09308) to the wrong image
slot because @09089 (331 b) is still a gap in the OBJ; verified instead by masked
byte-compare at image 0x91D4 (0 real diffs). Reconstructing @09089 restores the
sequential alignment. Module 4: 20/24 bytes-correct (19 via resync + this).

## @09089 MATCHED (PollControlCommands, 329 b) + @091D4 verified
Reads IN_ReadControl (mod14_09CC(0,&g_a848)) then folds input into command-edge
state three ways: demo playback (copy g_c6bd/bf/c1 when g_c6c5 && !g_3bd6),
keyboard two-button mode (g_c651||g_3bd6: diagonal=c643, jump-charge timer g_a873
clamped at 8 then +=g_a5ce), and direct device (g_c643 = g_c6c9[g_394] angle LUT).
KEY idioms:
- consecutive zero-stores: chained `d=c=b=a=0` reuses `xor ax; mov[m],ax` and
  stores LEFT operand LAST (so write the chain REVERSED of desired store order);
  separate `a=0;b=0;` statements emit `mov[m],0` immediates instead.
- the three top-level branches must be a single if / else-if / else CHAIN: that
  emits the dead `pop bp; retf` Borland leaves between each returning block and
  the next (sequential ifs omit them, shifting every later function by 2 bytes).
- `if(a873<=8) add; else c647=1;` (fall-through = the add) not `if(>8)...else`.
Alignment restored: @091D4 now verifies via resync too. Module 4: 21/24
(only @0775F 40/98 + @09209 stub remain; @09308 not yet written).

## @09209 near-complete (StartMusic, 224/249 bytes) - 1 codegen artifact pending
Keen-4 StartMusic: Quit on bad level (>=0x14 && !=-1); SD stop (mod18_0B09);
song = (level==-1)?5:g_396[level]; early-return if song==-1 or g_c6b5!=1; cache
(mod15_0F6D lock / mod13_09A8(song+0x9c) / unlock); if g_a871==0 goto startit;
clear a871; if g_3bd6 return; else redraw title (mod19_1046(0x14,8); g_a5b7+=0x14;
US_Print; VW/IN calls; mod14_0FA0(0xd2L,0)) then (v=g_c7d9) mod22_016F if v;
startit: mod18_0B56(0, g_c917[song]).
KEY idioms found:
- SI/DI: copy the param into a 2nd register var (`register unsigned lv=level`)
  declared AFTER the other register (`register int song`) to get level->SI, song->DI.
- mod14_0FA0's 1st arg is a LONG (0xd2L): `xor ax;push ax;mov dx,0xd2;push ax;push dx`;
  passing three ints instead puts 0xd2 in AX. Long-first-arg scheduling.
- most early exits are `return` (shared epilogue), only a871==0 is `goto startit`.
PENDING: image has a 5-byte dead `pop di;pop si;mov sp,bp;pop bp;retf` between the
v!=0 return and startit that Borland optimizes away in our build regardless of
if/else/goto phrasing. Tail (mod18_0B56) verified byte-identical past it. Same
class as @0775F. Module 4: 21/24 full + @0775F 40/98 + @09209 224/249; @09308 TODO.

## @09209 FULLY MATCHED - dead-epilogue solved
The 5-byte dead `pop di;pop si;mov sp,bp;pop bp;retf` is produced by writing the
v-check as `if (v != 0) { mod22_016F(); return; } return;` - i.e. the v==0 exit as
an explicit `return;` AFTER the if-block (not `if (v==0) return;` before it).
Borland routes that trailing return to the shared epilogue but still emits a dead
copy of it before the goto-label `startit`. @09209 now 249/249. Module 4: 22/24
fully matched (only @0775F 40/98 ES/BX anomaly + @09308 unwritten remain).

## @09308 FULLY MATCHED (PlayLoop, 964 b) - module 4 now 23/24
The level play loop: start music, reset state, do{ poll; 3 object-list passes
(activate/cull, pairwise contact, think); scroll+draw+scorebox; debug keys }
while(g_7af2==0); stop music.  Object struct grown with named fields (f1c class
ptr near, f22-f28 bbox, f2c-f32 tile bounds, all unsigned) + objtype class rec
(contact @0x14, think @0x18 far func ptrs).  KEY idioms (all new / reconfirmed):
- CACHING THE OBJECT PTR IN BX: `if (o->f2 == 0) continue; <use o>` makes Borland
  RELOAD [c63d] into bx after the continue when the continue target is a FAR jump
  (the fall-through becomes a jump target).  Rewriting as `if (o->f2 != 0) { <use
  o> }` keeps bx cached across the whole block (body is fall-through, not a jump
  target).  Applied to all three passes.  This is the single most important idiom
  for object-list loops.
- COMPOUND && KEEPS BX: four bbox/bound comparisons written as one `if (a && b &&
  c && d)` share a single `mov bx,[c63d]`; written as four separate `if(..)continue`
  they each reload.  Used for the cull region test and the overlap test.
- `g_a5bf = g_a5ca = g_a5ce = 3` (two longs + one unsigned int, right-assoc chain):
  loads ax=3 once, xor dx for the long high words (unsigned widening), stores
  a5ce, then a5ca{hi,lo}, a5bf{hi,lo} - reproduces the CSE'd constant stores.
- UNSIGNED bound for `<=`: `o->f2c <= (unsigned)g_c6a7 + 1` gives `cmp [f2c],ax; ja`
  (field-left); an int bound gives the swapped `cmp ax,[f2c]; jb`.
- `(g_c653 -= g_a5ce) < 0` folds the subtraction result into `or ax,ax; jge`
  (no reload) vs a separate `if (g_c653 < 0)` which reloads.
- far func-ptr truth test `if (o->f1c->contact)` -> `mov ax,[bx+14]; or ax,[bx+16]; je`.
Module 4: 23/24; only @0775F (40/98 ES/BX anomaly) remains.

## @0775F progress (61/98) + pointer-vs-array ES/BX scheduling idiom
Discovered a general Borland far-deref scheduling rule:
- `*((T far *)MK_FP(seg,0) + idx)` (pointer-add deref) emits the ES load BEFORE
  computing the BX offset (ES-first).
- `((T far *)MK_FP(seg,0))[idx]` (array index) emits BX BEFORE ES (BX-first) when
  ES is loaded FRESH.
Using the pointer form for the `save = seg8[i+0x10]` read fixed @0775F's first
divergence (40 -> 61 bytes).  REMAINING: the `seg6[si] &= di` write is an ES-SWITCH
(es was seg8, must become seg6, which lives in CX).  The image computes BX (si*2)
BEFORE `mov es,cx` (register-sourced ES deferred); every C form tried (array,
pointer, explicit, far-ptr temp) emits `mov es,cx` first.  Likely a scheduler
micro-detail not expressible in C with these flags; left at 61/98.  Module 4: 23/24.

## K4_MOD02.C COMPLETE & ENABLED (8/8, 2598 b)
RenderMaskedRow @04CCE MATCHED - two idiom-(u) dead-backedge loops + a tail fix:
- The `if(xc<0)` scan loop needed `while(1){ do{...}while(dx<=prev); break; } goto or_phase;`
  The do-while gives the non-inverted `jle top; jmp or_phase`; the enclosing while(1)
  exited by a STRUCTURED `break` (not `goto`) keeps the dead `jmp top` back-edge that
  Borland would otherwise delete.  A `for(;;)`+`goto` exit collapses the back-edge; a
  bare `while(1){...;if(c)continue;goto}` inverts to `jg or_phase`.  Same shape fixed the
  recurring and_phase->or_read artifact, carrying +0x84 -> +0x1af in one go.
- Tail: the term `if(bitacc>7){...}` block needed a final `bitacc &= 7;` (address-taken via
  the asm block, so not elided); adding it also produced the trailing dead epilogue.
Enabled set now 11 modules, 51189 bytes, 100%.  Game modules done: 1,2,3,5.  Module 4 is
23/24 (only @0775F's ES-switch scheduling left).

## K4_MOD10.C STARTED (module 10: actor spawn/behavior, ~44 funcs, DISABLED WIP)
Beachhead: @0FFD6 MATCHED (46 b) - spawn helper: GetNewObj(0); new->f0=1; f2=2;
fa=x; fc=y; f1c=(objtype*)0x1dfc.  Confirms the module's shape (small obj-struct
routines; class ptrs are near DGROUP immediates like 0x1dfc/0x1ece, Stage-5 symbols).
@10004 (contact/think behavior, indirect-called) is WIP 4/90: phantom SI save
(SI push/pop never written, o in DI, g_a858 in BX) - register-reservation family
of @0775F, not reproducible from C.  Module 10 has several such; not a quick-complete
target.  Module stays disabled until all ~44 match.

## PHANTOM-SI SOLVED + K4_MOD10 16/16 (through @1033D)
@10004 MATCHED: the "phantom SI" (SI push/pop never written, param in DI, base in
BX) is simply `register obj *o` - a single register POINTER parameter lands in DI
(not SI), and Borland pairs the SI save even though SI is unused.  No dead/aliased
variable needed.  Object coords fa(0x0a)/fc(0x0c) are UNSIGNED (compares use jb/ja).
The screen test is an AND-chain of the ON-screen condition (f30>=fa && f2c<=fa+5 &&
f2e>=fc && f32<=fc+4) -> f1c=visible; else rf_0D63 - NOT an OR-chain to a returning
block (that inverts the branch/block layout).
Matched @102D2 (spawn 0x2012), @1033D (face-player + sound mod18:09E5).  Module 10:
16/16 funcs so far, 932 b; ~28 funcs remain.  Still DISABLED until all match.

## K4_MOD10.C COMPLETE & ENABLED (44/44, 3458 b)
All 44 actor spawn/behavior/contact functions matched.  Key reusable findings:
- A single `register obj *` parameter lands in DI (SI saved as the pair, unused)
  = the "phantom SI".  A plain param promoted across a call lands in SI.
- Object coords fa(0x0a)/fc(0x0c) UNSIGNED; most field compares are jb/ja.
- Face-player branch layout: write the test so the FALL-THROUGH matches the image
  (e.g. `if(a->fa > player->fa) fe=-1; else fe=1;`) or branches invert.
- Chain `fieldA = fieldB = 0` stores fieldB first (RHS-inward); pick the order to
  match the image's store sequence.
- Near class pointers (0x1dfc etc.) are DGROUP immediates (Stage-5 symbols); table
  g_1fa0[] indexed by anim id.  Many mod6:* helpers set think/contact behavior.
Enabled set now 12 modules, 54647 bytes, 100%.  Game modules done: 1,2,3,5,10.
Module 4 still 23/24 (@0775F); 6-9,11,12 unstarted; ID_US_2 pending.

## K4_MOD04.C COMPLETE & ENABLED (24/24, 9587 b) - ES-scheduling idiom
The lone holdout @0775F (plane-table merge) is now byte-exact.  The final nuance
was the order of `mov es,cx` vs the offset compute in a far RMW `seg6[si] &= di`:
- the image computes the BX offset FIRST, then loads ES from the register;
- `((int far*)MK_FP(seg,0))[idx]` and `*(... + idx)` both emit ES FIRST (no match);
- folding the index into MK_FP's OFFSET as a byte count forces offset-first:
      *(int far *)MK_FP(seg6, si << 1) &= di;    // -> mov bx,si; shl bx,1; mov es,cx; and
  This is the "ES-switch" idiom: when a far store must switch ES from a register
  AND the image evaluates the offset before the segment, put the (byte) offset in
  the MK_FP offset slot instead of indexing the cast pointer.
Enabled set now 13 modules, 64234 bytes, 100%.  Game modules done: 1,2,3,4,5,10.
Remaining: game 6-9,11,12; ID_US_2 (PlayPong, ControlPanel); Stage 5; Stage 6.

## K4_MOD12.C @11FEB done - far-read / loop idioms (from Keen Dreams sibling)
The big map-scan think @11FEB (433 b) matched.  Five reusable idioms:
1. TILE-INFO READ: write it as the sibling does - the constant goes in the
   INDEX, not MK_FP's offset:  tinf[NORTHWALL + *map]  i.e.
       ((unsigned char far *)MK_FP(g_c923, 0))[0x44a6 + *fp]
   This evaluates *fp first (ES=map seg), result in BX, then reloads ES to the
   tile-info seg and reads es:[bx+0x44a6].  Folding 0x44a6 into MK_FP instead
   makes Borland load the tile-info ES first -> push es/pop es around *fp (no
   match); a `tile=*fp` temp lands the value in DX + `mov bx,dx` (no match).
2. MK_FP INDEX OUTSIDE: `(T far *)MK_FP(seg, base) + idx` loads the segment
   BETWEEN the two halves of the offset calc (matches image); folding
   `+ idx*2` into MK_FP's offset computes the whole offset first (no match).
3. COMMA-OPERATOR INCREMENTS: `for (k=0; k<w; k++, fp++)` emits k++ THEN fp++
   at the loop bottom (image order); putting `fp++;` as the last body statement
   emits fp++ THEN k++.  Same for the outer `for (j..; j++, fp+=stride)`.
4. UNSIGNED loop counter -> jb (not jl) on the `k < width` test.
5. `if (++o->f3e == 2)` keeps the incremented value in AX for the compare;
   `o->f3e++; if (o->f3e == 2)` re-reads memory (no match).

## K4_MOD12 branch-layout & abs idioms (@12406 / @1246A)
- abs(x) inlines to `cwd; xor ax,dx; sub ax,dx` under -O (no call); use it directly.
- CROSS-GUARD bx REUSE: when a later `g_a858->fa` compare must reuse the bx=g_a858
  left by a preceding `abs(.. - g_a858->fa)`, keep them in the SAME block: nest the
  body inside `if (guard) { ... }` rather than using an early `if (guard) return;`
  (the early-return boundary makes Borland reload bx).
- OR-REVERT LAYOUT: to put the small "revert" arm FIRST (fall-through) and the big
  arm JUMPED-TO (matching `jg revert; je other; fall revert`), write it as
      if (A > k || x != y) { revert } else { body }
  not  if (A <= k && x == y) { body } else { revert }  (which lays body first).

## K4_MOD12 COMPLETE (38/38, enabled) + jump-table pad confirmed

Module 12 (0x11F80, 4161 bytes) reconstructed in full: 38 functions, all matching
via objdiff --resync.  Enabled in modules.txt; enabled total 68394 bytes @ 100%.

New idioms recorded this module:
- DECLARATION ORDER picks the DI register: with two locals where one lands in DI
  and one on the stack ([bp-2]), the FIRST-declared gets DI.  @127E0 needed
  `int dx; int dy;` (dx->DI) even though dy is computed first.
- SIGNED field-difference compare: `o->f3e - o->fc` is unsigned when a field is
  unsigned (emits jbe); cast `(int)(o->f3e - o->fc) > 0x20` to get jle. (@12B23)
- FALL-THROUGH if/else-if/else: when two guard arms must continue into shared
  code and only the final arm returns, write `if(a){..} else if(b){..} else
  {return;}` then the shared code -- NOT two early-return `if`s (@12922).
- Dead `a++;` on an obj* param in DI emits `add di,0x4c` (kept; "no effect" warn),
  the register-param analogue of the `o + 1;` DGROUP-read dead store. (@12F82)
- 4-way `switch` spawns (@12C5E/@12DAD/@12E58): dense case 0..3 -> `cmp bx,N;
  ja default; shl bx,1; jmp cs:[bx+table]`.  Cases with a shared tail use `break`;
  a final case that falls into the tail just omits its break.

### Jump-table alignment pad (verified, cross-cutting Stage-6 item)
objdiff --resync reports 38/38, but the shipped module is 4161 bytes and the bcc
OBJ is 4160: the image word-aligns the FIRST switch jump table (@12C5E) with a
1-byte `00` pad at 0xd6f so the table lands at even 0xd70; bcc with the matched
flags places it at odd 0xd6f with no pad.  Proven minimal: inserting one pad byte
at 0xd77 makes the whole module byte-exact (0 diffs, fixups masked).

- bcc 3.1 with `-c -mm -G -O -Z -f-` NEVER pads jump tables (tested dense 0..3 and
  sparse tables; -1/-2/-3, -a, -Ot, -k, -v all leave the table unaligned).  bcc -S
  emits `@1@Cnnn label word` after `endp` with no EVEN/ALIGN directive.
- The same 1-byte pad appears in modules 1 (@0x4ea) and 5 (@0x34a), which are
  already enabled -- so this is systematic, not a module-12 defect.  Only the
  FIRST switch table in a module takes the pad (it fixes parity for the rest).
- objdiff.py already models this: it wildcards relative-branch displacement bytes
  (a branch crossing the pad shifts by the pad size) and treats a masked jump
  table as matching under a +/-1 resync.  So per-function matching is sound; the
  pad is purely a whole-module layout/link detail to settle at Stage 6 (the
  original build's exact jump-table alignment mechanism is not yet identified --
  not reproducible from C or via bcc/bcc+TASM with the matched flags).

## K4_MOD11 (Stage 4) — progress + the multiply-reassociation wall

Reconstructed function-by-function in image order from 0x10D58. As of this
session: **50 functions byte-exact** (through @119FC), module at ~3389 B matched
of 4648. Module stays DISABLED (WIP) until complete.

New idioms confirmed this session (all in K4_MOD11.C):
- Re-face ternary ordered so the `+1` arm is the jumped-to one:
  `o->fe = (g_a858->fa < o->fa) ? 0xffff : 1;` (jae -> the `1` arm).
- `x = x + expr` routes the add through a register (`mov r,x; add r,e; mov x,r`)
  whereas `x += expr` does `add [x],e`. Used for @11307 ballistic arc.
- Pre-increment tested as a value loads to a register: `if (++o->f40 != 0xb)`
  gives `inc [m]; mov ax,[m]; cmp ax,0xb`, vs a separate `o->f40++;` then
  `if (o->f40 != 0xb)` which re-reads memory (`cmp [m],0xb`).
- Shared-zero: `o->fe = o->f16 = 0;` -> `xor ax,ax; mov [f16],ax; mov [fe],ax`
  (right operand stored first), vs two immediate stores.
- `(o->fe << 5) / 2` is emitted literally (shl 5; cwd; sub; sar 1) — NOT folded
  to `<< 4`.
- if/else-if/else-if arms can share a same-segment tail call (`push cs; call`).

### The multiply-reassociation wall (@11A96, the one unmatched func)

@11A96 (tile-collision clipper) is **516/530 bytes exact**; the only 14 diff
bytes are the two velocity setups:

    g_c9a5 = o->fe * 0xc * (int)g_a5ce;   // o->f10 for g_c9a3

The image emits constant-factor-first:  `mov dx,0xc; imul dx; imul [g_a5ce]`.
bcc -O ALWAYS reassociates `reg * const * mem` to multiply the **memory**
operand first: `imul [g_a5ce]; imul dx`.  Verified every operand ordering
(`fe*0xc*ce`, `0xc*fe*ce`, `ce*0xc*fe`, `ce*(fe*0xc)`, `fe*(0xc*ce)`) — all
reassociate mem-first.  The only way to get const-first is a temp
(`c = fe*0xc; g = c*ce;`) but under this function's register pressure the temp
spills (`sub sp,6` vs the image's `sub sp,4`), and `register int c` adds a dead
`mov si,ax`.  The two orderings are the same length (9 B), so everything after
realigns — hence 516/530.

This is the same register-scheduling quirk family as the phantom-SI reservation
(@11A96 pushes SI but never uses it).  It blocks exact bytes for this one
function with the current toolchain understanding; the C logic is verified
correct.  Left in readable `fe*0xc*g_a5ce` form with a NOTE comment.

Remaining in K4_MOD11: @11A96 (reassoc-blocked), @11CA8 (big multi-sprite draw
using a mod0 long-shift runtime helper `lcall 0:06E2` with cl=2 on the
[0xa5cc:0xa5ca] long), and the functions from ~0x11D2B to the module end
0x11F80.

### RESOLVED: the @11A96 multiply was an (int)-cast artifact, not a wall

The "reassociation wall" above was wrong.  Root cause: `o->fe * 0xc * (int)g_a5ce`
— the `(int)` cast on the unsigned global `g_a5ce` makes bcc -O reassociate the
product to multiply the memory operand first (`imul [g_a5ce]; imul dx`).  Dropping
the cast — `o->fe * 0xc * g_a5ce` (plain unsigned mul; same low-word result) —
yields the image's constant-first order (`mov dx,0xc; imul dx; imul [g_a5ce]`).
@11A96 then matches 530/530, and **K4_MOD11 is COMPLETE: 41/41 funcs, 4647/4647
bytes, now ENABLED**.  (The single-factor case `f40 * (int)g_a5ce` in @11307
still needs the cast to emit `imul`; the rule is specific to the two-factor
`*const*mem` chain.)  No phantom-SI quirk was involved.

**Enabled set now: 17 modules, 73,041 bytes, 100%** (game modules 1,2,3,4,5,10,
11,12 + ID_CA,IN,MM,RF,RF_A,SD,US_1,US_A,VW,VW_A — minus none; US_2 still out).

## Remaining game modules — difficulty survey (end of this session)

Enabled & 100%: game modules 1,2,3,4,5,10,11,12 (+ all ID_* engine modules).
17 modules total, 73,041 bytes, 100%.  Remaining:

- **K4_MOD06** (0xA335, 39 funcs) — STARTED (2/39: @0A335 MoveV, @0A35D MoveH).
  No fardata relocs, no asm blits.  BUT @0A385 and @0A4CF are the slope/collision
  core ("ClipToWalls"): ~330 B each, far-ptr tilemap locals
  `MK_FP(g_a86b,(g_c9a7[row]>>1)<<1)`, tile-property reads from the g_c923 info
  segment at table offsets 0x2dde / 0x1716 / 0x227a / 0xbb2 and the slope-height
  table [bx+0x79c], with symmetric fe==1 / fe==-1 halves.  Hardest cluster in the
  engine.  Module 6 holds all the mod6_* helpers other modules call (118C spawn,
  120A animate-draw, 1260, 1296, 1695, 13FE, 1517, 1701, 149F ...), so finishing
  it validates those extern signatures.
- **K4_MOD07** (0xBD7E, 42 funcs) — not started.  No fardata relocs / asm blits;
  behavior-heavy like mod11.  Likely the most tractable large module.
- **K4_MOD08** (0xDE5B, 17 funcs) — HARDER: fardata segment relocs (e.g. seg
  0x2A88) and a hand-unrolled `movsb` blit (@0DED0, ds/es juggling) that is almost
  certainly inline `asm`.  Partly Stage-5-entangled (far-data seg:off layout).
- **K4_MOD09** (0xEE55, 11 funcs) — 17 fardata relocs; Stage-5-entangled.
- **ID_US_2** (0x1ADAB) — USL_PlayPong (self-contained, large) + US_ControlPanel
  (Stage-5 card-table blocked).

Natural order: finish MOD06 (unblocks helper signatures) -> MOD07 -> then Stage 5
(DGROUP/far-data), which unblocks MOD08/MOD09 fardata refs and US_ControlPanel ->
MOD08/09, ID_US_2 -> Stage 6 (link + verify.py RESULT: MATCH + jump-table pads).

## K4_MOD07 (module 7, base 0xBD7E) — WIP

Done (3/42, in address order): @0BD7E (spawn player, 68 B), @0BDC2 (pole-grab
timer check, 229 B), @0BEA7 (tile-property react, 253 B). All byte-exact.

### @0BDC2 idioms (resolved, matched)
- Long-timer gate compiled from `if (g_time < g_cb39) g_cb39 = 0; else if
  (g_time - g_cb39 < 0x13) return 0;` — the if/else-if shape (reset block as
  fall-through, diff-check jumped-to) is what the image uses; a nested
  `if (g_time >= g_cb39){...}else{...}` gives the wrong branch polarity.
- `long x = 0;` writes HIGH word first then low ([cb3b] then [cb39]).
- Repeated far-map read: compute `fp = MK_FP(seg,(g_c9a7[row]>>1)<<1)` into a
  local, then `fp += o->f34; *fp` (the image advances the stored pointer in
  place via `add [bp-off],ax; les bx,[bp-off]; es:[bx]`), NOT `fp[o->f34]`.

### @0BEA7 (tile-property reaction, 253 B) — RESOLVED, matched
Reconstruction is structurally complete (logic verified: pole props 5/6/0xf
snap to `f34*256-0x40`; platform props 2/0x20 to `f34*256+0x60`, minus 0x100 if
the left neighbour is also solid; sets f3e/f1c state + g_c63f/g_c653) but two
instruction-selection details don't yet reproduce:
1. Inline `(o->f34<<8) - 0x40` emits `add ax,0xffc0` (add-negative); the image
   has `sub ax,0x40`. The split `d -= 0x40` emits `sub` but on the WRONG
   register (`mov dx,ax; sub dx,0x40` vs image `sub ax,0x40; mov dx,ax`), i.e.
   it commits `d` to its home register before the subtract. No C form tried so
   far yields inline-compute-in-ax + `sub ax` + `mov dx,ax`. (`+ 0x60` in the
   second case is fine — positive const uses `add` naturally.)
2. The SECOND inline far-map read `(g_c9a7[o->f2e]>>1)<<1` allocates the shr/shl
   temp to a different register (image keeps it in bx throughout; mine uses ax)
   because `dx` is live holding `d` at that point. Register-allocation driven;
   needs a structural tweak that frees the same register the image had free.

@0BEA7 was removed from the file to keep resync clean; it is the next target and
the gate on the rest of module 7 (functions must match in address order).
These two nuances (inline `-const` selection; repeat-read reg allocation under
pressure) are the kind to resolve with a focused scratch study, like the earlier
multiply-reassociation `(int)`-cast finding.

### K4_MOD07 continued
- @0BFA4/@0BFBC: tiny sound triggers `mod18_09E5(n); o++;` (dead o++). Matched.
- @0BFD5 (player master think, 304 B) — 877/897, semantically complete, 3 bytes
  short. New idioms resolved:
  * objtype field at 0xc named `t0c`; velocity `g_c9a5 = o->fe * o->f1c->t0c *
    (int)g_a5ce / 4` — the `(int)` cast on unsigned g_a5ce makes the /4 a signed
    `idiv` (image) instead of unsigned `shr` (see [[mul-reassoc-mem-first]],
    [[sub-vs-add-signedness]] — casts steer bcc instruction selection).
  * c63f gate is `if (c63f==0) if (Func0BEA7) return;` (skip, don't return).
  * a852 dispatch is `switch(g_a852){case -1: ... case 1: ...}` (loads once into
    ax; if/else-if would memory-compare twice).
  * REMAINING 3-byte gap: the image keeps a dead `pop si;pop bp;retf` at the
    switch-break boundary (between case -1 and case 1) that my `-O` build merges
    away. My bcc DOES emit this dead-return pattern (reproduced in matched
    K4_MOD12 @12406 from a nested `if(A){if(B)}else{if(C)}`), so it's producible
    — the switch form just isn't triggering it yet. Needs the exact trigger.

### K4_MOD07 7/42 — switch dead-return CRACKED
@0BFD5 and @0C105 now byte-exact (1102/1102 for the first 7 functions).
- Dead-return trigger found: `case K: if(cond){body} break;` makes bcc keep a
  dead break-target retf (reached from if-skip + body-end). Early-return cases
  (`if(x)return; body; break;`) merge. The shipped binary HAS the dead returns,
  so rewrite early-exit case logic as a single guarded assignment:
  @0BFD5 case -1 = `if (!Func0BDC2(o) && (g_c63f != 0 || !Func0BEA7(o)))
  o->f1c = 0xc02;` (same jne bytes as the early-return reading AND the dead
  return). New memory [[switch-break-dead-return]].
- Shared-zero `o->f3e = o->f40 = 0;` → xor + two stores (f40 first).
- Block order: the small C128 block is an early-return guard on the NEGATED
  condition (`if (a854!=8 || c64b!=0 || c647!=0 || c643!=0){...; return;}`),
  placing it before the large switch body, matching the image's short jne/je.

### K4_MOD07 9/42 + @0C252 WIP (343/366, logic-complete)
@0C1CC, @0C20A matched first-try (idioms paying off). @0C252 (level-entry warp:
verify 3 tile columns walkable via the far-map property tables at 0x2dde/0x1716/
0x227a, then drop the player in) is logic-complete but 9 bytes in hits a
register-allocation mismatch: the image keeps o in SI and the tile in DI (read
via `les`), and spills o->f32 to a stack temp [bp-6] (sub sp,8); my build puts o
in DI and the tile on the stack (no f32 spill). `register` on the tile flips it
toward di but drops the f32 spill (sub sp,6). The far-ptr build matches as
`(unsigned far *)MK_FP(g_a86b,0) + (g_c9a7[o->f32]>>1) + o->f34` (xor dx; two
dx+=). Clamp ternary `(g_a5ce >= 4 ? g_a5ce : 4) << 4` and `g_7af0->f14` struct
access are in place. Remaining: a single si<->di register swap.  A `register obj *p = o;` copy
(reconstruction aid) reproduces the image's eager `mov si,[bp+6]` AND the
`sub sp,8` frame (fp + auto f32-spill + t) -- but bcc assigns the pointer to
DI and the tile to SI, the opposite of the image (o->SI, tile->DI).  Tried:
register/plain on both, declaration order either way, register-qualified param
-- bcc keeps the first-DEFINED register var (the eager p=o) in DI regardless, so
the swap can't be inverted without losing the eager load.  Likely a bcc
allocation-order quirk tied to the es:-override indexing (tile read via
`les bx,[bp-4]; mov di,es:[bx]`); revisit with a fresh scratch isolation.

### K4_MOD07 @0C39C reconstructed (logic verified, epilogue-inlining blocker)
@0C39C (0xC39C-0xC547, 428 B) is the player master controller: a850==0 -> BFD5;
a852 switch (case -1 BDC2/c63f/BEA7 guards, case 1 BDC2 guard); then the
c643/c641 level-transition edge, the c64b/c649 and c647/c645 keygem/switch event
blocks (mod18_09E5(2), f16=fe<<4, f18, cb3d), a per-direction speed table
`lv = g_13be[o->f36 & 7] * (int)g_a5ce; g_c9a5 += lv;` (signed imul via the
(int) cast), and the f1c==0x1094/0x10d0 walk/jump sound triggers + 0x10b2/0x10ee
reset.  Added extern int g_13be[] (DGROUP @0x13be).

VERIFIED: first 93 bytes (0x5d) byte-exact -- entire prologue (o->SI naturally,
sub sp,2 for lv), a850 path, and the full a852 switch dispatch match.

BLOCKER (same class as @0C252): bcc EPILOGUE INLINING.  The image routes every
switch-guard return to the shared END epilogue (0xC543) via `jmp` and keeps a
dead break-target epilogue (switch-break-dead-return); our build INLINES the
last guard's epilogue instead (je break; pop si;mov sp,bp;pop bp;retf) and omits
the dead copy.  Tried: separate early-returns, ||-combined short-circuit guard,
explicit `goto done` to an end label -- bcc collapses all three to the same
inline epilogue.  The first two guards DO jmp to END; only the last-before-break
inlines, so it is a branch-inversion/epilogue-placement heuristic, not phrasing.
Also: @0C252 (23 B short) shifts @0C39C so objdiff --resync can't anchor it;
clean per-function measurement needs @0C252's size fixed first.  Both the si/di
swap (@0C252) and this epilogue inlining are bcc internal-allocation heuristics
to crack with a focused scratch isolation next session.

### K4_MOD07 @0C39C SOLVED - byte-exact (epilogue heuristic cracked)
The epilogue-inlining blocker is CRACKED.  Writing the switch guard cases as
`if (!(g1 || g2 || g3)) break; return;` (break as the FALL-THROUGH, returns as
jump-targets) makes bcc route every guard-return to the shared END epilogue and
keep the dead break-target epilogue -- exactly the image.  Plus shared-zero
`g_c9a5 = g_c9a3 = 0;` (c9a3 stored first).  @0C39C now 0 hard-diffs (428 B
byte-exact once linked).  See memory [[switch-guard-break-fallthrough]].
Note: objdiff --resync still can't anchor @0C39C until @0C252 (23 B short) is
fixed; verified via direct masked byte comparison instead.

### K4_MOD07 @0C548 byte-exact; @0C5B2 reconstructed (far-read si/di swap)
@0C548 (106 B) matched FIRST TRY: velocity-clamp of g_c9a5 toward o->f3e-o->fa
by g_a5ce<<4, if(di<0)/else if(di>0) arms, then f3e=0/BEA7/sprite.  Here o->SI
and `int di`->DI naturally (plain arithmetic, no far read).

@0C5B2 (118 B, tile-info loader: fc/fa from the map info word, f20/f6 flags,
mod6_120A(o,o->f1c->t1c), mod4_1897(o)) is LOGIC-COMPLETE but hits the SAME far-
read si/di swap as @0C252: reading `di = *((far*)MK_FP(seg,0)+idx)` makes bcc put
o->DI and the far-result->SI with an extra f32 spill (sub sp,6 vs image's 4);
the image has o->SI, far-result->DI, no spill.  CONFIRMED the swap is caused by
the far-map `les; mov di,es:[bx]` read, NOT present in plain-arithmetic funcs
(@0C548 clean).  This blocks @0C252 AND @0C5B2 and will recur in tile-reading
game code -- the next focused scratch-isolation target (like the epilogue crack
this session).  Added extern mod4_1897.

### K4_MOD07 @0C629 reconstructed (logic/layout verified; codegen-detail WIP)
@0C629 (379 B) draw-object-cell: idx=(g_c9a7[o->f2e]>>1)+o->f34; tile=map[idx];
chunk=tile+(signed)tileprop[tile+0x3942]; info=info_map[idx]; hi=info>>8;
lo=info&0xff; prop2=(uchar)tileprop[tile+0x44a6]; mod16_0F13(&chunk,1,o->f34,
o->f2e,1,1); mod18_09E5(0x15); if(prop2==0xf){ for(di=lo;di<lo+2;di++){ fp=...
col base; for(si=hi-(di!=lo);si<g_a866;si++){ inner=*fp++; pb=(signed)tileprop
[inner+0x3942]; if(pb==0)break; inner+=pb; mod16_0F13(&inner,1,di,si,1,1);} } }
else { fp=info_map base; *fp ^= 0x1f; }.
VERIFIED: prologue + sub sp,0x16 (11 locals, exact frame via declaration order)
+ idx computation match through +0x1e.  Remaining (177 byte-diffs): (1) far-read
load order -- image does `bx=idx; shl; es=seg; es:[bx]` (index-first) vs our
`es=seg; bx=idx` (seg-first) for ((far*)MK_FP(seg,0))[idx]; (2) the inner-loop
far-ptr-with-conditional push/pop codegen (`-(di!=lo?1:0)` on the pointer).
Both are bcc evaluation-order/scheduling details to iterate.  Logic is complete.

### K4_MOD07 @0C629 progress: 177 -> 96 hard-diffs (far-read load-order crack)
CRACKED the far-read load-order idiom (saved to memory far-read-load-order):
- Simple map read: `*(unsigned far *)MK_FP(g_a86b, idx << 1)` gives the image's
  index-first order (`bx=idx; shl; es=seg; es:[bx]`), vs `MK_FP(seg,0)[idx]` which
  is segment-first.  Applied to the tile & info reads.
- Loop far-pointer: `MK_FP(g_a86b, (g_c9a7[di]>>1)<<1) + hi - cond` materializes the
  segment between the g_c9a7 term and the hi term, and the `- cond` becomes a far-ptr
  word subtract -- matches the image's push/pop/adjust sequence.
- Fixed the inner mod16_0F13 call arg order: image passes (si, di) not (di, si).
Prologue, sub sp,0x16, idx reads, and loop fp computation now all byte-exact through
+0xfc (186 bytes).

REMAINING (96 diffs, all from +0xfd onward, two post-`les` bcc-scheduling anomalies
that resist every C-level lever tried -- same class as the far-read si/di swap):
(1) The inner `*fp++` read uses `les bx,[bp-0x12]` (loads es=map seg); the following
    property read from g_c923 is INDEX-first in the image (`bx=inner; es=g_c923`) but
    bcc here reloads es FIRST (`es=g_c923; bx=inner`).  The same C form
    `MK_FP(g_c923,0)[inner+0x3942]` is index-first at the top of the function (chunk
    read, matched) but segment-first after the les.  No lever flips it post-les.
(2) The char zero-test `if ((pb = (signed char)...) == 0)`: image emits `cbw; or ax,ax;
    je` (promotes to int, 1 byte longer); bcc here emits `or al,al; je`.  Scratch-tested
    char/int/assign-test/separate/int-cast/loop-context forms -- bcc never emits the
    redundant cbw for a char==0 test under these flags.  This 1-byte difference cascades
    the rest.  Logic fully verified; blocked on bcc codegen scheduling.

### K4_MOD07 @0D219 (393 B) full decode (two-level switch, next target)
Two params: a=[bp+6]->DI, b=[bp+8]->SI.  Outer switch(b->f0) binary-search
(pivot 0x11): cases 4,6,0xf,0x11,0x14,0x18,0x21, default returns.
- case 0x11: g_7af2 = 7;
- case 4: switch(b->f3e){case 0..11: (dense jump table @cs:0x161a, all->one body)
    mod18_09E5(g_13dc[f3e]); b->f0=1; b->f20=3; b->f1e=g_140c[f3e];
    mod4_1EE4(g_13f4[f3e]);
    if(f3e>=4){ if(f3e==0xa) g_7aec++; else if(f3e==0xb) g_7ada+=g_13d4[g_7aee]; }
    else g_7ae2[f3e]++;
    mod6_120A(b, 0x1f28); }
- case 6: if(a->f36==0) break; if(g_a86f==0xe){mod9_07DB();mod16_0D44();
    mod4_1E7D(b);} else {mod18_09E5(0x1f); g_7af2=3;}
- case 0xf: mod6_0DA0(a, b, 0);
- case 0x14: if(g_7af0==0) mod6_0D33(a, b);          (shares tail with 0x21)
- case 0x21: if(b->f44!=0xf) break; FALL THROUGH into case 0x14's body.
- case 0x18: mod9_0647(); mod4_1E7D(b); mod16_0D44();
Jump table at linear 0xD38A (12 words, all 0x1507->0xD277).  New externs:
g_13dc[],g_140c[],g_13f4[],g_7ae2[],g_13d4[],g_7ada,g_7aec,g_7af0,mod4_1EE4,
mod9_07DB,mod6_0D33,mod6_0DA0,mod9_0647.

### K4_MOD07 @0D659 (349 B code + 52 B table) full decode (tile-scan dispatcher)
One param si=[bp+6]; register di=column.  Locals: [bp-2]=row, [bp-6]:[bp-4]=far
map ptr, [bp-8]=row stride, [bp-0xa]=prop, [bp-0xc]=tmp.
  if (g_cb37 == 1) g_cb37 = 0;
  fp = (unsigned far*)MK_FP(g_a86b, ((g_c9a7[si->f2e]>>1)<<1) + si->f2c*2);
  stride = g_a866 - (si->f30 - si->f2c + 1);          // [bp-8]
  for (row = si->f2e; row <= si->f32; row++) {         // [bp-2]; outer cond @D7A6
    for (di = si->f2c; di <= si->f30; di++, fp++) {    // inner; fp+=2 bytes/col
      tile = *fp;                                       // les bx,[bp-6]; es:[bx]
      prop = ((unsigned char far*)MK_FP(g_c923,0))[tile + 0x44a6] & 0x7f;  // POST-LES CROSS-SEG (blocker!)
      if (prop == 0) continue;
      switch (prop) {   // jump table @D7B7, cases 3..0x1c (prop-3), holes->default
      case 3:  Func0D159(); break;
      case 4:  Func0D5AF(di, row); break;              // call cs:0x183f=@0D5AF
      case 7: case 8: case 9: case 0xa:
        if (si->f32 != row) return;
        if (si->f36 == 0) return;
        if (si->f1c != (objtype*)0xe1e) return;
        if (g_7ae2[prop-7] == 0) return;
        tmp = (di<<8) - 0x40;                           // di<<8 + 0xffc0
        if (si->fa == tmp) { g_7ae2[prop-7]--; mod6_120A(si,0xe1e); break; }
        si->f3e = tmp; si->f1c = (objtype*)0xe3c; return;
      case 0x10: if (g_cb37 == 0) g_cb37 = 1; break;
      case 0x15:..case 0x1c: Func0D4E5(di, row, prop-0x11); break;  // call cs:0x1775=@0D4E5
      /* default (5,6,0xb-0xf,0x11-0x14): no-op */ }
    }
    fp += stride;                                       // [bp-6] += stride*2
  }
Row advance: [bp-6] += [bp-8]<<1.  Blocker: the prop read is the post-les cross-
segment es-reload (a86b map ptr -> es=c923) that resisted all C forms in @0C629;
expect a WIP checkpoint on the es-reload order + the cbw/&0x7f promotion.

### K4_MOD07 @0D9B0 (825 B) full decode (council-member movement think)
One param si; locals [bp-2]:[bp-4]=far ptr, [bp-6], [bp-8], [bp-0xa].  Draw tail
at 0xDCC6 = mod16_1629(&si->f46, si->fa, si->fc, si->f1e, 0, si->f20).
  // facing/pose setup
  if (!(si->f38==0 || (si->fe!=-1 && si->f3c!=0 && si->fe==1))) ... (goto web: f16=0 at D9D3)
    - if f38==0 -> D9D3(f16=0); if fe==-1 -> D9D8; if f3c==0||fe!=1 -> D9D8; else f16=0
  if (si->f3a != 0) {
    if (si->f3a == 0x11) { si->fc-=0x20; si->f24-=0x20; si->f16=0;
                           si->fa=(si->f34<<8)-0x20; }           // goto D9D8-join DA37
    else if (g_c6ad == 0) { mod18_09E5(0xf);
       if (si->f3a > 1) { si->f18+=0x10; if(si->f18<0) si->f18=0; } else si->f18=0;
       g_cb3d=0; } }
  if (si->f36 == 0) goto MOVE;                                    // DAD0
  // f36!=0 dispatch (like @0D812/@0D8CB):
  si->f14=0;
  if ((si->f36&0xfff8)==8) { Func0D159(); goto draw; }
  if (si->f36==0x19 && g_cb3d!=0) goto draw;
  si->f40=0; si->f3e=0;
  if (si->f1c==(objtype*)0x11de) mod6_120A(si,0xd6a);
  else if (si->f1c==(objtype*)0x1238) mod6_120A(si,0xda6);
  else if (g_a850!=0) mod6_120A(si,0x1094); else mod6_120A(si,0x98c);
  mod18_09E5(3); goto draw;
MOVE: // DAD0 f36==0
  if (si->f14 <= 0) goto draw;
  [bp-6] = si->f24 - si->f14;
  [bp-8] = ((si->f24 - 0x40) & 0xff00) + 0x40;
  [bp-0xa] = ([bp-8] >> 8) - 1;
  if ([bp-6] >= [bp-8]) goto draw;
  if (si->f24 < [bp-8]) goto draw;
  if (g_a850 == -1) { LEFT block DB19 } else if (g_a850==1) { RIGHT block DBFF } else goto draw;
  LEFT (DB19): fp = MK_FP(g_a86b, (g_c9a7[[bp-0xa]]>>1<<1) + si->f2c*2);  // far-read-load-order
    if (si->f38 != 0) fp -= 1;      // [bp-4]-=2
    di = *fp;  // POST-LES, di used as index into g_c923 (x4 reads: off 0x1716,0x2dde,0xbb2,0x227a)
    if any of the 4 props (es=c923)[di+off] != 0 -> draw;
    // one row down (bx += g_a866):
    if ((c923)[*(fp_row)+0x1716] == 0) draw;  // must be nonzero
    if ((c923)[*(fp_row)+0xbb2]  == 0) draw;  // must be nonzero
    si->fe=-1; si->f6=0; si->fa=(si->fa&0xff00)+0x80; si->fc=[bp-8]-0x40;
    si->f14=0; si->f18=0; mod6_120A(si,0x12ec);
  RIGHT (DBFF, g_a850==1): mirror; fp uses si->f30*2; fp += 1 if f3c!=0;
    reads off 0x1716 (==0 proceed), 0x2dde/0xbb2/0x227a (!=0 -> draw), row-down 0x2dde/0xbb2 (==0 draw);
    si->fe=1; si->f6=0; si->fa=(si->fa&0xff00)+0x100; si->fc=[bp-8]-0x40;
    si->f14=0; si->f18=0; mod6_120A(si,0x12ec);  // then FALLS INTO draw (no jmp)
draw (DCC6): mod16_1629(...).
BLOCKER: ~10 post-les cross-segment reads (di=*fp; es=c923; es:[di+off]) -- same
family as @0C629; expect WIP on es-reload order unless the @0C7A4 index form holds.
Draw tail identical to @0D7EB/@0D812.

## K4_MOD07 remaining blockers (investigated exhaustively this session)
35/42 byte-exact + @0D3A2 (link-pad) = 36 effective.  The 6 WIP functions are
blocked on two systematic bcc codegen variances that resist C-level control:

**1. Far-char byte-test vs promote** (@0CE50 48, @0C629 89, @0C252 partial, and
@0D9B0 when written).  Image loads the far char to a register and promotes to
int before testing (`mov al; mov ah,0; test ax,imm` / `cbw; or ax,ax`); my bcc
byte-tests in memory (`test byte [mem],imm` / `cmp byte [mem],0` / `or al,al`).
- NOT a compiler version issue: whole-module tally is bc31 35/42, bc30 33/42,
  bc20 5/42 -> bc31 is confirmed the shipping compiler (keep it).
- The image has BOTH forms in one module (@0DDD9 `==1` byte-compares & matched;
  @0D9B0 truthiness promotes), so the promote IS producible by bc31, but no
  source form found yields it: ==0/!=0/&&/||/&0x80, (int) casts, named int/
  unsigned temps, register-var tile, >=0x80 -- all byte-optimize.  Unfound
  construct.  Do NOT re-run this search.

**2. Switch dead-code replication** (@0D219 20, @0D659 64).  Image emits extra
unreachable epilogue/jmp copies at a case exit; bcc emits one.  The guard-return
form (`if(!cond)return; body; break;`) gives the correct branch directions but
one jmp; the if-then-break/else-return form adds structure but flips the branch
(je<->jne).  Resisted every break/return arrangement tried.

**3. Also WIP:** @0D159 (bx-cache reload, 63) -- image keeps g_a858 cached in bx
across global stores; bcc reloads.

CRACKED this session (reusable): [[far-read-si-di-order]] (single-use tile:
object->SI/tile->DI via 1st/2nd register locals; fixed @0CC43, @0C5B2); es-order
via index-first MK_FP(seg, idx) (fixed @0C629's load order, improved 94->89).

### Third blocker: global-pointer bx-cache (@0D159, 63 diffs)
Image loads g_a858 into bx once (for `g_a858->f1c` guard) and reuses bx for the
later `g_a858->f6=0; g_a858->f20=3` stores, across intervening stores to OTHER
near globals (cb37, c653, a85c).  My bc31 reloads g_a858 after those stores
(conservative aliasing).  Caching in a local pointer makes it an SI register var
(push si, worse).  Not controllable in C.

NOTE on compiler identity: the shipping compiler is MORE aggressive than bc31
here (keeps the pointer in bx) but LESS aggressive on byte-promote (naive
load+promote for far-char tests), and differs on switch dead-code replication.
So it is not simply an older/newer bc -- it is a distinct optimizer build.
bc31 remains the closest available (K4_MOD07: bc31 35/43, bc30 33, bc20 5).
All three differences are optimizer-level and block full byte-exactness of ~8
K4_MOD07 functions (and the analogous ones in every game module), so Stage 6
RESULT: MATCH is unreachable with the available toolchain until the exact
shipping compiler build is sourced.

## TRUE coverage (corrected) — code is ~65% written, not "17 modules done"

progress.py reports "bytes in **matching functions**" — 100% there means every
*written* function matches, NOT that the module is complete. Measuring each
module's written `_TEXT` against its real image size (next module base, incl.
disabled modules as boundaries) gives the honest picture:

| module | img size | written | cov |
|--------|---------:|--------:|----:|
| K4_MOD01 | 1793 | 1792 | ~100% |
| **K4_MOD02** | 7509 | 2598 | **34%** (partial!) |
| K4_MOD03 | 4003 | 4003 | 100% |
| K4_MOD04 | 9587 | 9587 | 100% |
| K4_MOD05 | 3177 | 3176 | ~100% |
| K4_MOD10/11/12 | 3458/4648/4161 | ~same | ~100% |
| ID_CA/IN/MM/RF/SD/US_1/VW | — | — | ~100% each |
| ID_*_A.ASM | — | — | ~100% |

Enabled-module code is mostly complete EXCEPT **K4_MOD02 (34%)**. Entirely
unwritten (disabled): **K4_MOD06, K4_MOD07 (35/43 WIP), K4_MOD08, K4_MOD09,
ID_US_2**. Total code written **73,041 / 111,792 B = 65%**; unwritten ~38,750 B.

IMPLICATION for Stage 5: module-2's const tables (planeA/planeB etc.) are
referenced by module-2 code that is NOT YET WRITTEN (e.g. the planeA accessor
`mov dx,0x208` at image 0x5647, inside module-2's unwritten 66%). So finishing
module-2 DATA requires first writing module-2's remaining ~4900 B of CODE — the
two are entangled. Module-1 was matchable end-to-end because it is 100% written.

## Module-2 continuation plan (in-order bottleneck)

Functions must be written in image order so each lands at its offset (a wrong
size in any earlier fn shifts all later ones). Module-2's unwritten functions,
in order, from 0x4E8E:

| addr | size | role (from disasm) |
|------|-----:|------|
| 0x4E8E | 733 | palette-fade/scale setup: INT10h set-palette (0x219), EGA port I/O, MM_GetPtr, fixed-point coord table (F_LXMUL/div) — **large, next to write** |
| 0x516B | ~705 | (unanalyzed) |
| 0x542C | ~927 | uses OR/AND masks (0x22a/0x232 via CompileMask path) |
| 0x57CB | 110 | **DECODED**: build 0x4000-B EGA bit→plane LUT |
| 0x5839 | 538 | palette table alloc (MM_GetPtr a5af), mod22 calls |
| 0x5A53..0x6195 | ~2100 | 9 more fns |

**0x57CB decoded (ready to write when reached):**
```c
void Func57CB(void){
    int mask; byte far *ptr;          // [bp-2], [bp-6:bp-4]
    register int di, si;
    mod15_071B(&g_a0f5, 0x4000L);     // MM_GetPtr
    ptr = MK_FP(g_a0f5, 0);
    for (di = 1; di < 0x100; di <<= 1)
        for (mask = 1; mask < 0x100; mask <<= 1)
            for (si = 0; si < 0x100; si++)
                *ptr++ = (di & si) ? mask : 0;
}
```

**Bottleneck:** module-2 DATA (const tables + strings) and every downstream
module's DGROUP offset depend on module-2 CODE being fully written (its data
size sets where module-3 data begins). So module 2 must be completed front-to-
back before Stage-5 data can advance past module 1.  This, plus the compiler
blocker on byte-exactness, is why the remaining work is inherently multi-session.

### @0x4E8E reconstruction aid: adapt from DrawView (@0x483D, already matching)
@0x4E8E shares DrawView's core — the fixed-point column-scale loop, the two EGA
inline-asm blocks (3C4 map-mask / the rep-movsw row blit), and the tail
(`g_74e4 ^= 1; ... do{y=g_tc; g_a5ce=y-g_ltc;}while(<2); if(mod14_0F51())...;
if(g_a5c7)return;`). DrawView is the template; copy its asm/idioms verbatim.

@0x4E8E's DIFFERENCES (reconstruct these):
- Prologue sets EGA palette: `es=ds; dx=offset palette2(0x219); ax=0x1002; int 10h`.
  (references the 17-B palette table at DGROUP 0x219 — a data dependency.)
- `BuildScaleTables()` call early (push cs; call).
- `MM_GetPtr(&g_a0ed, 0x1388L)` — allocates its own coord buffer; fills it with a
  fixed-point ramp via `F_LXMUL`(CM.LIB 0:5B8) + long-div (mod0:0613).
- 18 word-locals incl. a 2-element `int scrn[2]` @[bp-0x20] indexed by g_74e4, and
  a `long` @[bp-0x24]. Note the double-store `[bp-0xa]=0x21` twice at 0x4EDE/0x4EE3.
- Body draws scaled rows via `mod22:0641` (not BlitHudSprite) and `mod23:07DE`.
- Epilogue frees both buffers: `MM_FreePtr(&g_a0ed); MM_FreePtr(&g_a0ef)` (mod15:0990).

So @0x4E8E is an ADAPTATION of DrawView (lower risk than from-scratch), but it
pulls in the palette data table — confirming the code/data entanglement. This is
the concrete starting point for the next module-2 work session.

## Findings from drafting module-2 @0x4E8E (ScaleViewUp)

1. **Approach validated**: a first-draft ScaleViewUp (adapting DrawView's EGA
   inline-asm + fixed-point idioms, palette2 as a masked extern) compiles and its
   **54-byte prefix is byte-exact** at the correct position (image 0x4E8E). Diffs
   begin at +0x36 (the BuildScaleTables/MM_GetPtr region) — the fixed-point and
   fill-loop bodies need iteration. Draft saved: `docs/wip/K4_MOD02_ScaleViewUp_draft.c`
   (WIP, ~599 diffs). Not added to K4_MOD02.C — it is enabled, and a WIP function
   would drop progress.py below 100%.

2. **RenderMaskedRow hits the dead-code-replication blocker** — and is already
   enabled. The image emits TWO consecutive identical epilogues at 0x4E82 and
   0x4E88 (`pop di;pop si;mov sp,bp;pop bp;retf` ×2); my bc31 emits one, so my
   RenderMaskedRow is ~6 bytes short. **progress.py `--resync` masked this** and
   counts it as matching. So the enabled "73,041 B / 100%" is `--resync`-optimistic:
   at least one enabled function (RenderMaskedRow) is NOT strictly byte-exact, and
   the dead-code blocker is therefore already present in the enabled set, not only
   in the disabled K4_MOD07. Strict `RESULT: MATCH` is further off than the
   `--resync` metric implies — consistent with the compiler-gap conclusion.

> **SUPERSEDED (see "CORRECTION: ScaleViewUp is byte-exact under bc31" at the end of
> this file).** The "7 compiler residuals" and the whole "compiler-gate" conclusion
> below were WRONG: every residual was a C-source idiom bug, and ScaleViewUp now
> matches byte-for-byte with the bc31 already in `work/tc/bc31`. The sections from here
> to "Strict vs --resync audit" are kept only as a record of the mistake.

### ScaleViewUp (@0x4E8E) iterated: 599 -> 7 diffs (compiler-gap residual)

Drove the draft from 599 raw byte-diffs to **7 residual instruction diffs** by
fixing logic/signedness/call-shape (all verified against the image), then hit the
same optimizer-encoding wall as K4_MOD07. The reconstruction is logic-complete;
the 7 residuals are byte-encoding differences bc31 cannot reproduce. Fixes applied
(now baked into `docs/wip/K4_MOD02_ScaleViewUp_draft.c`):
- `total`,`cur`,`facc`,`finc`,`viewh`,`e6`,`newpos` are **unsigned** (image uses
  `div`/`shr`/`jb`/`jbe`, not `idiv`/`sar`/`jl`/`jle`; `0x10000L/cur` zero-extends cur).
- `mod22_0641(0,0,0x140,e6,0)` and `mod22_0641(0,newpos,0x140,scrn[g_74e4]-newpos,0)`
  (arg order read from the two call sites); `mod23_07DE(g_a0a3+g_a0a1,0)`.
- tc block uses a `long tc` local with `g_a5cc=((unsigned*)&tc)[1]` (direct hi-word,
  no shift) and separate `g_a5ca`/`g_a5cc` words.
- Inner loop: `yoff=g_a0ef` must be *used* or bcc eliminates it and repacks the
  whole frame (shifting every local past [bp-0x14] by 2).

The 7 residuals, all optimizer-behavior (not logic):
1. `step=0x21` **double store** at +0x55 (image keeps a dead store; bc31 -O drops it).
2. Inner-loop **register allocation**: image holds a0ef seg in `dx` and pushes `dx`
   with a dead `[bp-0x14]` spill; bc31 pushes the memory local.
3. tc `g_a5ca` store: image reuses `dx` (holds tc_lo); bc31 reloads `[bp-0x12]`.

Not added to enabled K4_MOD02.C (would drop progress.py to 99%); draft banked for
when the exact compiler build is available. Reinforces: the wall is the 1991
compiler, reproducibly, even on a cleanly reconstructed from-scratch function.

### @0x57CB MakeAndMaskTable BYTE-EXACT (DIFFS=0) -- and the in-order chain

Reconstructed the triple-nested AND-mask table builder at 0x57CB byte-for-byte
(110/110 bytes, zero diffs). Two micro-fixes got it from 5 diffs to 0:
- `test di,si` operand order -> write `if (inner & outer)` (not `outer & inner`).
- image does `inc si` then `inc ptr` -> put `ptr++` in the for-increment
  (`for(inner=0; inner<0x100; inner++, ptr++)`), not the loop body.
Loop vars `unsigned` (image `jb`); `inner`->SI (1st reg var), `outer`->DI (2nd).
Banked: `docs/wip/K4_MOD02_MakeAndMaskTable.c`.

**This proves the compiler gap is complexity-specific**: bc31 reproduces simple
functions byte-exact; only functions with specific optimizer behaviors (dead-store
replication, register-allocation spills, redundant-load elimination) diverge.

**The in-order chain is the real MATCH gate.** objdiff/progress.py compares in
LINK ORDER from the module base. A byte-exact function still shows as NOT matching
if any preceding function is wrong-sized: MakeAndMaskTable (0x57CB) is byte-exact
against its image position, yet progress.py counts it 8/9 because ScaleViewUp
(0x4E8E) is 4 bytes short (its compiler-gap double-store etc.) and 0x516B/0x542C
are unwritten, so the cumulative offset is wrong. => A single missing dead-store
byte anywhere shifts every downstream function out of place. This is precisely why
`verify.py RESULT: MATCH` requires the exact 1991 Borland build: logic-correct C is
necessary but not sufficient; every function must also be byte-identical in size.

### Compiler-gate investigation: version + flag sweep (both ruled out)

Tested whether the residual gap is an available-compiler or flag issue, using
ScaleViewUp (7 residuals) as the probe:
- **Version**: built identical source with bc30 (Borland C++ 3.0) and bc31 (3.1).
  Result: *identical divergence* -- both emit 729 bytes (image 733) with the same
  residuals. bc30 is not better (1 diff worse). All of bc20/bc30/bc31 ship a C0
  whose banner says "Copyright 1991", so the year string does not disambiguate.
  (bc30p exists only as un-extracted install disks under work/tc/bc30p/disks.)
- **Flags**: swept -O/-O-/-O1/-O2/-Od/-Z-/-r-/-G- and combos. `-G -O -Z` (current)
  is the closest; -O1 (size) and others are equal or worse. No combination
  reproduces the double-store or the reg-alloc/load-elim residuals, and none hits
  the exact 733-byte size.

Conclusion (now evidence-backed, not assumed): the shipping toolchain is a Borland
build NOT among bc20/bc30/bc31 as configured here, or uses a setting these sweeps
did not cover. bc31 `-G -O -Z` remains the closest available. The ~7 ScaleViewUp
residuals and the K4_MOD07 gap are robust across every available version and flag,
so `verify.py RESULT: MATCH` stays gated on sourcing that exact build -- writing
more C or tuning flags cannot close it. MakeAndMaskTable shows simple functions
still reach byte-exact regardless, so reconstruction coverage remains worth growing.

### Strict vs --resync audit of the enabled set (honest metric)

Ran objdiff with and without --resync across all enabled modules:
- **strict (no resync): 61,029 B**   **--resync: 73,041 B**   (delta 12,012 B)

Interpretation (objdiff compares each public symbol at base+obj_offset):
- WITHOUT resync, one legitimate link-time align pad (TLINK word-aligns after each
  switch jump table -> +1 image byte not in the per-module OBJ) shifts every
  DOWNSTREAM function, cascading into false mismatches. So 61,029 under-counts.
- WITH resync, the pad delta is carried forward and realignment is accepted only on
  real (non-masked) bytes, so 73,041 is a sound prediction of POST-LINK matching.
- The 12,012 delta is therefore predominantly legitimate pad cascades (e.g. ID_RF
  4041, MOD05 2334 -- big because one early pad shifts many following functions),
  NOT broken code.

Caveats this makes explicit:
- 73,041 is a *prediction*; it is not yet the linked EXE. Stage-6 TLINK must
  actually insert those pads, then verify.py confirms.
- The genuine compiler-gap shortfalls (RenderMaskedRow's dead double-epilogue) are
  few and happen to be function-terminal in enabled modules, so they do not break
  the per-module resync metric -- but each one shifts the cumulative byte stream,
  so ANY of them defeats a whole-EXE `verify.py RESULT: MATCH`. This is the same
  gate, quantified: the enabled set is ~83% strict / 100% resync-predicted, and the
  residual is the compiler, not missing reconstruction.

### bc30p checked -- not a compiler (closes the version search)

work/tc/bc30p/disks is the Turbo C++ *for Windows* IDE update (TCWUPDAT.ZIP =
TCW.EXE/IMPLIBW/WINSIGHT, dated 1992-01-02) -- no command-line bcc.exe, so no new
code generator. Every compiler in the repo is now tested: bc20, bc30, bc31
(bc31 closest); none reproduces the optimizer residuals. The exact shipping
Borland build is not present in work/tc, and cannot be obtained from here.

### Module-2 reconstruction banking (this session)

Six module-2 functions reconstructed and banked under docs/wip/ (none enabled:
module 2 can't fully link byte-exact while ScaleViewUp carries a compiler residual):
| @image  | name               | size | result |
|---------|--------------------|------|--------|
| 0x4E8E  | ScaleViewUp        | 733  | logic-complete, 7 optimizer residuals |
| 0x57CB  | MakeAndMaskTable   | 110  | **BYTE-EXACT** |
| 0x5A53  | RemapStringToTiles | 128  | **BYTE-EXACT** |
| 0x5AD3  | BuildStoryPage     | 235  | **BYTE-EXACT** (co-compiled w/ 0x5A53) |
| 0x5D01  | PlayEndSequence    | 274  | logic-complete (near-call-coupled) |
| 0x5E13  | Func5E13           | 103  | logic-complete, reg-sched residual |

**Call-graph coupling (key to future assembly):** the later module-2 functions
call each other via `push cs; call near`. A function byte-matches only when its
near-call callees are co-compiled in image order (so the displacement resolves);
in isolation those become far `lcall` (+1 byte) with wrong displacements. Proven:
RemapStringToTiles+BuildStoryPage co-compiled = a byte-exact run 0x5A53-0x5BBD.
=> Final assembly strategy is to build byte-exact CONTIGUOUS RUNS between the few
compiler-residual functions, not isolated objects. Each run is ready to drop in
once the exact compiler lands (which also closes the residual functions).

Remaining module-2 functions to bank: 0x516B (dissolve/shuffle, 705), 0x542C (927),
0x5839 (538), 0x5BBE (indirect compiled-scaler call, 323), 0x5E7A (223),
0x5F59 (235), 0x6044 (337), 0x6195 (33). Then modules 6/7/8/9 and ID_US_2.

---

## CORRECTION: ScaleViewUp is byte-exact under bc31 — the "compiler gate" was a misdiagnosis

The earlier "7 compiler residuals / `RESULT: MATCH` gated on sourcing the exact 1991
compiler" conclusion was **wrong**. Prompted by a review pointing out that (a) the target
is **v1.4 (1993-07-19)**, not Dec-1991 v1.0, and (b) `docs/toolchain.md` already proves
**bc31** matches `C0M.OBJ` + **107/107** `CM.LIB` modules byte-for-byte, I re-audited
ScaleViewUp as pure source idioms. Under the **bc31 already in the repo**, fixing only the
C source took `0x4E8E ScaleViewUp` to **byte-exact: 733/733 bytes, 0 codegen diffs.**

The actual bugs (each previously misattributed to "optimizer behaviour the compiler can't
reproduce"):
1. **Double store** — `step = 0x21;` was genuinely assigned **twice** in the source.
2. **Inner-loop `dx` push / dead `[bp-0x14]` spill** — `[bp-0x16:bp-0x14]` is **one
   `byte far *src`**, not two `int`s (`yseg`/`yoff`). Splitting it broke the DX:AX codegen.
3. **`tc`/`a5ca` dx-reuse** — the draft wrote `((unsigned*)&tc)[1]`; taking `&tc` marks it
   address-taken and disables `-Z`. Real code: one `long g_lasttimecount` at 0xa5ca,
   `tics = (unsigned)tc - (unsigned)lasttimecount; lasttimecount = tc;` — no `&`.
4. **scrn init order** — `scrn[0] = scrn[1] = 0xc8;` (not `scrn[1] = scrn[0] = …`).
5. **Loop control flow** — the real shape is `if (i == total) break;` then the i-update
   **unguarded**, then `if (g_a5c7 != 0) return;` (the abort path returns **without** the
   `mod15_0990` cleanup; the normal exit falls through to it). The draft had wrapped the
   update in `if (i != total)` and used a single `goto done`.
6. **`unsigned i`** — the loop counter was `int`; making it `unsigned` fixed both the
   compare form (`jbe`/`ja`) and the accumulate `i += g_a5ce` → `add [bp-4],ax`
   (add-to-memory) instead of the load-to-reg form.

Residual strict bytes after the fix: **2**, both link-resolved, not codegen — `+0x36` is
the `&g_a0ed` DGROUP address (0 until linked) and `+0x1b5` is the near-call to
`RenderMaskedRow`, whose displacement is off by exactly 6 because `RenderMaskedRow` is
currently built 6 bytes short (its own suspected dead-double-epilogue idiom — next audit
target). Both vanish once the module links in order with correctly-sized neighbours.

ScaleViewUp is now integrated directly in `src/K4_MOD02.C` (no longer a wip draft). The
general method for every remaining "compiler-gap" function is in the rewritten
`docs/compiler-sourcing.md`: look for split long/far* objects, `&local` casts that kill
`-Z`, duplicated assignments, goto-vs-break epilogues, signed/unsigned counters, and wrong
control-flow shape — never blame the compiler.

---

## RenderMaskedRow epilogue — precisely characterized (still 6 B short), 2026-12-13

The body is **byte-identical** to the image through +0x1b2. The ONLY divergence: the image
keeps TWO identical 6-byte epilogues — A @0x1b3 (reached by the term-body fall-through, the
function's implicit end) and B @0x1b9 (shared target of all THREE explicit `return`s: the
or_phase guard +0xf6 `jmp`, the and_phase guard +0x15a `jg`, the term-skip +0x17b `jbe`).
bc31 (-O, mandatory for the body) **cross-jump-merges B into A**, so my build emits ONE
epilogue, the 3 return-jumps retarget 0x1b3, and the function is 441 B vs the image's 447.
Net diff = 3 jump-displacement bytes + the missing 6-byte epilogue B.

Minimal-repro bisection (scratchpad `ep.c`, all under the real flags `-G -O -Z -f-`):
- **1 guard return + inverted term** (`if(bitacc<=7) return;`) → **2 epilogues** (matches image).
- **2 guards, single phase, guards consecutive** (V1) → **2 epilogues**.
- **2 guards with the second *phase* between them** (V2/C, faithful to the real two-phase
  or_phase→and_phase loop) → **1 epilogue** (bc31 merges, matches my real build).

So the trigger is the **two-phase loop structure** (code between the two guard returns), which
the masked-sprite algorithm inherently requires — it cannot be removed without changing the
body bytes. The term block IS an early return in the image (the +0x17b `jbe` to B), so the
faithful `if(bitacc<=7) return;` form is kept in src (byte-identical to the old `if(>7){}`
wrap, but structurally correct for when the merge is eventually defeated).

bc31 3.1 exposes only aggregate `-Ox`; there is **no granular cross-jump toggle**, and the
body breaks without `-O`. This is NOT a simple source idiom and NOT a wrong compiler
(bc31 is proven exact, 107/107 CM.LIB). It is a genuine bc31 cross-jump heuristic that the
1993 build did not trigger for this source. Open question: the exact source structure (or a
`#pragma`/build nuance) that both yields the correct body AND suppresses the merge. This 6 B
cascade is the sole reason ScaleViewUp + DissolveScreen (both byte-exact in isolation) do not
resync-count, and the only gap between the enabled set and ~100%.

**Positive evidence (2026-12-13):** scanning the ~100 already-byte-exact functions, bc31
DOES emit un-merged twin `5f 5e 8b e5 5d cb` epilogues — e.g. `ScanCommand` (K4_MOD05,
byte-exact) has epilogue A @0x1fa (last case's fall-through end) AND B @0x200 (switch-break +
default target), un-merged, identical. The trigger there is a **`switch`**: bc31 keeps the
switch-end label's epilogue distinct from the final case's fall-through, whereas plain
`return`s in a goto-loop (RenderMaskedRow) get cross-jumped into one. So the behavior is
real and source-driven; the remaining question is whether RenderMaskedRow's original used a
control structure (switch / nested loop with its own end label) that preserves the split
without changing the byte-identical body. Not yet found; likely needs the Stage-6 link to
confirm whether the 6 B actually breaks the final image or is absorbed.

## The 32-byte code shortfall = the far-base shift (fully localized)

`gen_farstr_obj` placed the far strings correctly, but the whole far region sits 0x20 bytes early
(far base paragraph 0x1F1F vs image 0x1F21). Cause: the linked code is exactly 32 bytes shorter
than the image. Per-module _TEXT (obj length vs modules.txt base deltas):

  K4_MOD01 -1   K4_MOD02 -7   K4_MOD05 -1   K4_MOD06 -7   K4_MOD07 -1   K4_MOD08 -7
  K4_MOD09 -1   K4_MOD11 -1   K4_MOD12 -1   ID_RF -2      ID_US_2 -3            = -32

Two groups:
1. The three -7s are the known keystones: K4_MOD02 RenderMaskedRow, K4_MOD06 F_B0D0, K4_MOD08
   F_EDD7 (= -21). See memory dup-epilogue-tailmerge-blocker, id-edd7-register-frame-blocker.
2. The -1s (MOD01/05/07/09/11/12) are the switch-table pad artifact, now pinned precisely on
   K4_MOD01 _CombineEGA: the previous function's switch jump table sits at module offset 0x4DD
   (odd, abs 0x423D) in the image, preceded by a one-byte `00` pad at 0x4DC; bc31 here emits the
   table at 0x4DC (even) with NO pad, so _CombineEGA starts 1 byte early (0x4DA vs image 0x4DB)
   and the switch jmp operand is 0x4DC vs the image's 0x4DD. Everything before the table is
   byte-identical (reloc-masked), so it is a pure table-placement difference, not an earlier diff.
   bc31 word-aligns the table to even; the image's table is at ODD -> the image build aligned the
   table differently (or padded for a reason not yet reproduced). Trigger still unknown after the
   analysis; it recurs identically in 6 modules. objdiff reports each as MATCH (+1 switch-table pad).
   ID_RF -2 / ID_US_2 -3 are likely the same pad in >1 switch plus (ID_US_2) a small code gap.

Net: reaching RESULT: MATCH now requires closing these 32 code bytes (keystones + switch pads);
the far/DGROUP "diffs" in verify.py are overwhelmingly the 0x20 displacement they cause, not wrong
content. The far-string DATA itself is byte-exact.
