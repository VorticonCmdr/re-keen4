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
| 14 | ID_IN.C | not started |
| 15 | ID_MM.C | not started |
| 16 | ID_RF.C | not started |
| 17 | ID_RF_A.ASM | **MATCH** 1252/1252, 4/4 funcs |
| 13 | ID_CA.C | MATCH 100% - 7052/7052 bytes, 37/37 funcs |
| 16 | ID_RF.C | **33/33 funcs, 7428/7428 bytes under --resync.** Keen-4 deltas: MAXTICS=5; RF_PlaceSprite gates the sub-tile sprite shift on `compatability` (shift=0 when crippled); RFL_UpdateSprites' maskdraw case calls VW_InvMemToScreen(grsegs[grseg],sourceofs,dest,width,height) (empty in the siblings). Out of modules.txt pending Stage 6 link (plain objdiff shows the pad/branch shifts). |
| 22 | ID_VW.C | MATCH 100% - 4113/4113 bytes, 46/46 funcs |
| 14 | ID_IN.C | **1751/3756 bytes, 4/23 functions match under --resync.** DONE: **INL_KeyService** (ISR) - the Keen-4 per-slot key-scan loop reconstructed: after `Keyboard[k]=true`, `if(in_scanflag[0xcc85]) for(i=0;i<4;i++)` with `if(in_gate[i]==0){CurCode==in_k0->in_resA[i]=1; else if ==in_k1->in_resB[i]=1} else if(in_gate[i]==0){in_k2/in_k3...}` (the dead else-if is what Borland emits; `i` is a **function-scope** `register int` -> si; arrays in_gate=[-0x3371], in_resA=[-0x3387], in_resB=[-0x338f], keys in_k0..3=[0x3bc2/c3/cc/cd], all masked DGROUP fixups, Stage-5 names TBD). **INL_GetJoyButtons**: Keen-4 adds the gamepad case `if(joy==2){>>4;&0xf;^0xf}` else sibling 2-button. **IN_GetJoyButtonsDB**: `lasttime=TimeCount+2; while(TimeCount<=lasttime);` fixed-delay debounce. IN_GetJoyAbs/IN_SetupJoy/IN_ReadCursor match. **NEXT - Keen 4 ADDED new functions mine lacks** (the per-slot key-state system): (a) a ~47-byte clear func at 1521D `{pushf;cli; flag_cc83=0; flag_cc81=0; for(i=0;i<4;i++){in_resB[i]=0;in_resA[i]=0;} popf}`; (b) a gate-process func at 1524D reading `in_gate[si]` and branching on ==2/==3 (adjusting by -2). **DONE - the Keen-4 "joystick buttons act as configured keys" background poller** (3 new funcs added between INL_StartJoy and IN_Startup): **INL_ClearJoyKeys** `{pushf;cli; cc83=0;cc81=0; for(i<4) in_resA[i]=in_resB[i]=0 (chained zero -> shared ax, index in dx); popf}`; **INL_PollJoyKeys** (SD user hook) `for(i<4){j=in_gate[i]; if(j==2||j==3){b=INL_GetJoyButtons(j-2); if(b&1)in_resA[i]=1; if(b&2)in_resB[i]=1;}}`; **IN_SetJoyKeyScan(on)** `{if(on){in_scanflag=0; INL_ClearJoyKeys();} in_scanflag=on; SD_SetUserHook(in_scanflag? INL_PollJoyKeys : 0);}` (SD_SetUserHook = mod18:09D3; poll runs only as the SD hook, no near caller). This un-cascaded IN_Startup..IN_ClearKeysDown. **IN_ReadCursor** also reconstructed - Keen 4 reads a joystick for the cursor only when a slot maps to it: inner `for(j<4){if(in_gate[j]==i+2) goto gotjoy;} continue; gotjoy: read+adjust` (the nested i/j loops put i->di, j->si and reload info as bx). Now **11/24 functions, 2503/3984 bytes**. **NEXT big target: IN_ReadControl (813 b)** - a Keen-4 rewrite: switches on ControlType `[0x3bd6]` (==2 keyboard, ==3 joystick via mod1:0223), a near **jump table** `jmp word cs:[bx+0xd2c]` over directions, each case testing a per-direction key-down array `[bx-0x3937]` (a new slot array, distinct from in_resA 0x3387 / in_resB 0x338f), then INL_GetJoyDelta(mod?:29A) + gamepad `[0xc6c5]`. info ([bp+8]) is NOT cached in di - it can't be: the Keen-4 body's loops consume di/si, so info stays on the stack. The full body decoded: demo-playback path (same as sibling: DemoBuffer[DemoOffset+1] -> my/mx/buttons, --count, DemoOffset+=2); else-if demo_PlayDone -> Quit; else `switch(Controls[player])` via `jmp word cs:[bx*2+0xd2c]` (<=4) - keyboard case computes `def = &KbdDefs[type]` with **stride 10 (0xa) at base 0x3bc2**; joystick/mouse cases; then a gamepad block `if(cfg_c6c5){ b=INL_GetJoyButtons(2); for(di<4){ cl=[bx-0x3379]; [bx-0x3943]=b & (1<<cl); } }`; realdelta -> mx/my = sign(dx)/sign(dy). **KEY UNIFICATION (Stage 5): `in_gate[] == Controls[]`** (per-player control type; gate 0/1=keyboard, 2/3=joystick), and the ISR's `in_k0..in_k3` ([0x3bc2],[0x3bc3],[0x3bcc],[0x3bcd]) are **KbdDefs[0] and KbdDefs[1] button fields** (0x3bcc-0x3bc2 = 10 = KeyboardDef stride). So the ISR per-slot loop matches CurCode against each player's KbdDefs buttons. **Then:** IN_GetScanName/Ack/AckBack/IsUserInput/UserInput + demo tail (several shift-only once ReadControl is sized); far name-tables + the [bx-0x3379]/[bx-0x3943]/[bx-0x3937] slot arrays (Stage 5). |
| 15 | ID_MM.C | **MATCH** 3945/3945 bytes, 20/20 funcs (enabled in modules.txt) |
| 18 | ID_SD.C | **MATCH** 3024/3024 bytes, 17/17 funcs (enabled in modules.txt) |
| 19 | ID_US_1.C | **MATCH 26/26 (5465 bytes)**; from Catacomb 3-D ID_US_1.C. Keen 4 deltas: ConfigVersion=4, MaxScores=8, MaxGameName=33; USL_ReadConfig/WriteConfig/CheckSavedGames reconstructed; US_Setup zeroes 4 word globals + calls USL_CheckSavedGames; a Keen-4 static argv-scan helper added after US_CheckParm; US_UpdateTextScreen merges EGA+VGA detect into one row (w=7, hilight=grmode==EGAGR||VGAGR, no separate VGAGR row); US_FinishTextScreen has IN_ClearKeysDown + both in-loop and else USL_ScreenDraw + trailing IN_ClearKeysDown active (sibling comments all out). Enabled in modules.txt. |
| 20 | ID_US_2.C | **WIP, 4331/9141 bytes under --resync.** Matching: whole framework, all dialogs, USL_HandleError, USL_SetOptionsText, and the custom handlers through the joystick configure (score/jerky/SVGA/two-button toggles, USL_ConfigCustom, USL_CKSetKey, USL_KeySCustom, USL_KeyCustom, USL_ConfigJoystick, USL_Joy1/Joy2Custom). Keen-4 deltas: UserItem/UserItemGroup hotkey=word (UserItem 18 bytes, text@6, flags@2); BackColor=8/HiliteColor=2/NohiliteColor=10/MyLine=10; CP_MENUSCREENPIC=103, CP_MENUMASKPICM=121, CP_JOYSTICKPIC=102 (chunk immediates); USL_ShowLoadSave uses msg[MaxGameName+3]; USL_SetOptionsText sets optionsi[0..3].text (score/two-button/jerky/svga) + configi[2]/keybi[6] ui_Disabled toggles + keybi[6].text (gamepad); the four option customs toggle cfg_c64f/cfg_7a96/cfg_e76a/cfg_c651 and call USL_SetOptionsText; USL_KeySCustom resets joystick/gamepad on keyboard setup; USL_ConfigJoystick rejects a degenerate calibration (if minx!=maxx && miny!=maxy); Joy1/Joy2Custom refresh option text. Config-flag externs cfg_c64f/c651/c6c5/cc8f/7a96/e76a are Stage-5 names TBD. **6417/9859 bytes under --resync; the whole framework through USL_SaveCustom matches.** Done this stretch: USL_CJGamepad (gamepad button-config custom), and USL_LoadCustom/USL_SaveCustom with the Keen-4 `if (getenv("UID")) USL_CheckSavedGames();` prefix in uic_SetupCard (USL_CheckSavedGames un-static'd in ID_US_1.C for the cross-module far call - ID_US_1 stays 27/27). USL_DoSaveGame: US_LineInput maxchars = `MaxGameName - 1` (0x20; MaxGameName stays 33 for the 42-byte SaveGame). **USL_DrawPongScore matches byte-exact but is anchored 2 bytes early** by the LoadCustom+SaveCustom jump-table pads (switch-pad artifact; objdiff --resync can't realign a fresh public at +0; resolves at Stage 6 link). **Two functions still need real Keen-4 reconstruction (sibling diverges too far):** (1) **USL_PlayPong** (2764 b) - image frame `sub sp,0x42` (mine 0x36), uses `si` not `di`, and inits extra Pong locals (0x94, 0x4e, 0x3e at [bp-0x1a/-0x1c/-0x1e/-0x20]) mine lacks - Keen 4's Pong has its own paddle/ball coordinates + chunks (Stage 5). (2) **US_ControlPanel** (527 b) - image has no `sub sp`; calls a setup func with (0x5a, fardata 1FD5) returning a card index in si, `if(si==3){[0xc6b9]=1;si--}else [0xc6b9]=0`, compares si to [0xc6b7], far-calls mod18:073F(si) - a different control-panel main than the sibling. These converge with Stage 5 (Pong chunks/coords, card far-data at 1FD5/1FDC, menu globals). 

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
