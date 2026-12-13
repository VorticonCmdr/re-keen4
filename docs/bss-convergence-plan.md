# DGROUP _BSS / _COMDEF_ convergence plan (the final 9408-byte unit)

Status 2026-12-14: mechanism VALIDATED with data; execution is the next dedicated unit.
The build is 243680 bytes vs image 253088 -> **9408-byte shortfall = the unfilled DGROUP
BSS** (SS:SP 3B76 vs 3DC2 = 588 para = 9408). Closing this + the 3 residual code bytes
(F_EDD7 1B, RenderMaskedRow +0x85 2B) is all that stands between the build and RESULT: MATCH.

## The mechanism (confirmed from build.sh + modules.txt + OMF)
Link order (modules.txt): FARSTR, K4_MOD01..06, K4_DATA, K4_MOD07..12, ID_CA(-Fc),
ID_IN, ID_MM(-Fc), ID_RF, ID_RF_A, ID_SD, ID_US_1, ID_US_2, ID_US_A, ID_VW, ID_VW_A,
FARDAT20/AUDIO/EGA/MAP OBJs, **K4_STUBS.C (LAST)**.

Under **global -Fc**, every uninitialized global becomes an OMF COMDEF. TLINK allocates
_COMDEF_ (after static _BSS) in **first-seen order** across the link: a symbol's slot is
claimed by the FIRST module (in link order) to emit an EXTDEF or COMDEF for it, and its
size = the max COMDEF size seen for it. Because the game modules (MOD01..12) come first
and reference engine communals (TimeCount, Keyboard, grsegs...), those engine communals
are claimed EARLY and **interleave** with game globals in 0x7A98..0xC7DD. This interleave
is deterministic given faithful source references -- which we have (byte-exact code).

## Why the current build is 9408 short
-Fc is ON only for ID_CA + ID_MM. All ~186 game/BSS stubs live in K4_STUBS.C (LAST module)
as `char g_XXXX[1]` -- 1 byte each, clustered at the END of _BSS. So the region is both
mis-placed AND ~9408 bytes too small (real sizes not expressed).

## Execution procedure (next unit -- iterative, needs whole-image verify + KEEN4.MAP)
1. **Build the authoritative combined BSS map** (game + engine, offset+size). Game stub
   offsets come from their g_XXXX / cfg_XXXX / in_XXXX names (186 stubs, 0x74E4..0xE886).
   Engine communal offsets+sizes come from the engine modules' COMDEFs (ID_CA/ID_MM under
   -Fc already) + ground-truth (tools/bss_ground_truth.py; NOTE its CONFLICT rows are code
   EXTDEFs leaking at data offsets -- filter them). A game stub's TRUE size = gap to the
   NEXT symbol in the COMBINED sorted list (NOT the next game stub -- gaps that span an
   engine communal like grsegs@0x7B6F (0x251E) or audiosegs@~0xA883 are the engine's, not
   the stub's). Naive game-only gap sizing WRONGLY attributes 9511 B to the stub at 0x7B6E,
   1448 B to g_74ee (that gap is engine static _BSS 0x74F0..0x7A96), etc.
2. **Remove the ~83 engine-communal stubs** from K4_STUBS.C and rename their references in
   the game modules to the real ID_* names (DONE so far: video linewidth/masterofs/
   displayofs/bufferofs/ylookup, input LastScan/Keyboard/DemoOffset/DemoSize, timing
   TimeCount/lasttimecount/tics/DemoBuffer, grsegs[*], Keyboard[sc_*], MusicMode/SoundMode/
   Paused/AdLibPresent, PrintX/PrintY, panadjust, oldshooting, SoundBlasterPresent).
   Remaining engine renames: Controls/in_gate (0xCC8F), showscorebox/g_c64f, KbdDefs
   fields, mapsegs/mapon/mapheaderseg, audiosegs, and the rest in docs/bss-communal-split.md.
   Each rename MUST preserve the referencing module's declared type (OMF EXTDEF is name-only;
   a blanket type regressed MOD07 37->5 -- see memory extdef-name-only-communal-rename).
3. **Size the ~115 remaining game-global stubs** correctly (gap-to-next from step 1) and the
   7 K4_MOD02 statics (arr74e0 int[2]@0x74E0, g_74e4/e6/e8/ea/ec int, g_74ee unsigned) which
   must be `static` in K4_MOD02 (static _BSS layer 0x74E0..).
4. **Flip global -Fc** (remove the per-ID_CA/ID_MM -Fc, add -Fc to BCC_OPTS). Verified
   code-equivalent (objdiff unchanged) but it REGRESSES until the game BSS is filled -- so
   it lands WITH steps 2-3, never before (see memory fc-flag-and-stub-retirement).
5. **Iterate**: link, compare every symbol's KEEN4.MAP offset to the ground-truth table;
   fix sizing/ordering until _BSS+_COMDEF_ tiles exactly to 0xE8C8 and SS:SP = 3DC2.
   This is reloc-masked -- objdiff can't see it; only verify.py + KEEN4.MAP show it.

## Verification targets
- verify.py "built" size -> 253088 (currently 243680).
- SS:SP 3DC2 (currently 3B76).
- _BSS starts 0x74E0 (already correct), _COMDEF_ ends 0xE8C8.
- Every ground-truth engine offset matches its KEEN4.MAP address.
