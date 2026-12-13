# DGROUP _BSS / _COMDEF_ engine-vs-game split (0x74E0..0xE8C8)

Derived by scanning `work/keen4.bin` for each offset-encoded K4_STUBS.C stub's 2-byte
little-endian DGROUP offset in code (M = memory operand `a1/a3/8b/c7 06..`, x = `[bx+disp16]`,
i = address-of immediate), mapping each hit to a module by _TEXT start address. 243 distinct
offsets >= 0x74E0. Full table: scratchpad `out2.txt` (ephemeral) — key results captured here.

## TLINK 5.1 _COMDEF_ allocation rule (THE constraint — verified against the -Fc map)
TLINK 5.1 allocates `_COMDEF_` in **pass-1 symbol-table insertion order**: whichever .OBJ in link
order first emits an EXTDEF or COMDEF for a symbol claims its `_COMDEF_` slot. That is WHY engine
communals that K4_MOD01..12 `extern` (TimeCount 0xA5BF, LastScan 0xA5C7, ylookup 0xA5D6, bufferofs
0xA836, Keyboard 0xC6C9) interleave inside 0x7A96..0xC7DD right where the first game module mentions
them, while private engine communals never touched by game code sit at the tail in pure engine link
order (ID_CA 0xCC0D -> ID_IN 0xCC81 -> ID_MM 0xCCEA -> ID_RF 0xE76A -> ID_US 0xE880 -> ID_VW
0xE894..0xE8C4).

**Consequences for the next unit (do exactly this):**
- **Bucket 2 (83 engine communals): RENAME the externs in K4_MOD01..12 to the real ID_* names.
  Do NOT OMF PUBDEF-alias them.** PUBDEF-injection would leave K4_MOD* emitting `EXTDEF _g_a5c7`
  instead of `EXTDEF _LastScan`, delaying _LastScan's symbol-table insertion until ID_IN.OBJ and
  moving it out of 0xA5C7 into the 0xCCxx tail. (Same careful type-preserving rename as
  MeasureRtn->USL_MeasureString: keep each decl's TYPE so codegen stays byte-exact.)
- Put the 7 K4_MOD02 static vars (arr74e0, g_74e4..g_74ee, 0x74E0..0x74EE) in K4_MOD02 as `static`.
- Declare the ~160 game globals in their owning K4_MOD01..12 modules (as COMDEFs under -Fc).
- Turn on global -Fc -> TLINK interleaves _COMDEF_ naturally toward 0xE8C8.

## The hard truth about the communal layer
Game globals (0x7A98..0xCBBD) and engine communals (0xA5xx, 0xA8xx, 0xC6xx, 0xC7xx, 0xCCxx,
0xE7xx, 0xE8xx) **interleave by offset**. In the image both are `_COMDEF_` (communal, emitted by
`-Fc`), tiled by the linker's COMDEF allocation order (module link order x per-module decl order).
So a flat explicit-offset class-BSS SEGDEF for the game globals is WRONG: it would reserve one
contiguous block and push the engine COMDEFs past 0xCBBD. To match exactly, BOTH layers must be
COMDEFs in the correct order. Practical plan:
1. Engine communals: declared in the engine modules (ID_*.C/.H) so `-Fc` emits them as COMDEFs;
   game modules just EXTERN the real names (rename stubs g_a5c7 -> LastScan etc., preserving the
   declared TYPE so codegen stays byte-exact, like the MeasureRtn->USL_MeasureString rename).
2. Game communals: emitted as COMDEFs (from real C decls in K4_MOD01..12 with -Fc, OR COMDEF
   records in K4_BSS.OBJ) in the right order.
3. Static _BSS (0x74E0..0x7A96): ordinary class-BSS, linked before ID_CA.
This is delicate; verify offsets with the MAP after each step. Needs ID_US_2 _DATA finished first
(locks _BSS base at 0x74E0) and global -Fc on. See [[fc-flag-and-stub-retirement]].

## Static _BSS (0x74E0..0x7A96) — K4_MOD02 file-static uninitialized vars (7 offsets)
`arr74e0` (indexed), `g_74e4` `g_74e6` `g_74e8` `g_74ea` `g_74ec` `g_74ee`. Referenced only by
K02 (the RT hits at 0xC8/0x147/0x16B are the c0 BSS-clear loop using 0x74E0 as BSS start, not
uses). `g_74e8` has one stray K07 hit — review. Boundary static/communal = 0x7A96.

## GAME-only communal globals (153 offsets, 0x7A98..0xCBBD) — zero engine hits -> K4_BSS / K4_MOD
Clusters (near-verbatim from the scan):
- 7a98 7a9a 7a9c 7a9e 7aa0 7ad2 7ad4 7ad6 7ad8 7ada 7adc 7ade 7ae0 7ae2 7aea 7aec 7aee 7af0 7af2 7af4 7af6 7b0a 7bcd 7bcf 7c55 7c57 7c5f 7c63 7c65 7d69
- a06d a06f a071 a073 a07d a0a1 a0a3 a0a5 a0a7 a0a9 a0ab a0ad a0af a0b1 a0b3 a0b5 a0b7 a0d7 a0d9 a0db a0dd(yscale) a0ed a0ef a0f1 a0f3 a0f5 a0f7 a0f9 a0fd a0ff(leftedge) a28f(scaler)  [K02 ScaleView/wall-scaler cluster]
- a5af a5b1 a838 a83c a840 a844 a846 a848 a84a a850 a852 a854 a856 a858 a85a a85c a873 a875 a877 a879 a87b a87d a87f a881 a883
- c637 c639 c63d c63f c641 c643 c645 c647 c649 c64b c653 c6a5 c6a7 c6ab c6ad c6af c6bf c6c1 c6c3 c6cf c6eb c6ed c6f1 c6f3 c6f7 c6fb c701 c703 c707 c709 c70d c711 c721 c725 c727 c729 c72b c72d c751
- c917 c925 c927 c931 c983 c985 c987 c989 c98b c98d c98f c991 c993 c995 c997 c999 c99b c99d c99f c9a1 c9a3 c9a5 cb37 cb39 cb3d cb41 cbbd
Array-base suspects (i/x only): 7aa0 7bcd 7bcf 7b0a(address-taken heavily) c917 cb41 cbbd 7c63 7c65.

## ENGINE communals — alias to real ID_* symbols (names inferred from engine disasm + KD structure)
Engine-only (10): in_cc81 in_cc83 (IN joystick/input-state, cleared back-to-back @0x15222);
cfg_cc87 cfg_cc8f (IN input-state table); cfg_c6cb (US2); cfg_e76a (RF scroll/refresh @0x16BF5);
cfg_e880 e882 e884 e886 (US window/print-position state).
Named (BOTH, engine-owned — strong evidence):
- 0xC6C9 = Keyboard[] (ISR @0x14BA6 `c7 87 c9 c6 ..` bx=scancode*2)
- 0xA5C7 = LastScan (byte; @0x14BB8 `a2 c7 a5`); 0x7503=CurCode 0x7502=LastCode in _DATA nearby
- 0xA862 = DemoOffset, 0xA5C3 = DemoSize, 0xA5C5 = DemoBuffer(seg), [0x3BD6]=DemoMode (_DATA)
- 0xA5BF:A5C1 = TimeCount (long; SD ISR @0x1929E `add [a5bf],1 / adc [a5c1],0`)
  0xA5CA:A5CC = lasttimecount, 0xA5CE = tics (RF @0x16D87..16D95)
- 0xA836 = bufferofs, 0xA834 = displayofs, 0xA832 = masterofs(?), 0xA82E = linewidth (VW/VWA/RF)
- 0xA5D6 = ylookup[] (indexed VWx:14 VWAx:4, @0x1D8EE `[bx-0x5a2a]`)
- 0xC7DB C7DD = origin/pan (RF-zeroed @0x16BEF/16BF2, read in VW); 0xC7CF C7D1 = originx/y(?) (RF clip)
- 0xC6B7 = SoundMode/MusicMode(?) (tested vs 1/2 in CA/MM/SD/US1/US2); 0xC6B1..C6BB = SD/US mode family
- 0xA86F = current-map/tileset index (CA sets 0xFFFF; RF `es=[bx-0x33cd]` @0x16C53)
- 0xA5D0 = VW video-mode result after int10h (@0x1D665 `mov [a5d0],dx`)
- 0xA5D2 A5D4; 0xA5B3..A5BD = US window/print state; 0xA095 A099 A09D = MM/US1 work vars; 0x7B6E
  = CA startup flag (byte, set 1 @0x1390F); 0x7B6F = CA graphics-chunk/segment table base (indexed)

## Flagged for manual review (weak/ambiguous engine evidence — may be game-owned)
7b5a 7b5c 7b5e 7b60 7b75 7f81 7f83 89a5(wide shared base) c705 c6bd c923 c9a7(shared array) 7a96.

## Step-2 execution log (engine-communal renames)

Done (byte-exact preserved, verified per module):
- **Video family** (MOD02/03/04/05): g_a82e->linewidth, g_a832->masterofs, g_a834->displayofs,
  g_a836->bufferofs, ylook_a5d6->ylookup (ID_VW.C globals). unsigned game externs are harmless
  same-type dups of ID_VW.H; int->unsigned safe for offset arithmetic; dropped MOD02 int ylookup[].
- **Input family** (MOD02/03/04): g_a5c7->LastScan, g_c6c9->Keyboard, g_a862->DemoOffset,
  g_a5c3->DemoSize (ID_IN.C globals). ScanCode=byte<->unsigned char; boolean=enum=int<->int[];
  word<->unsigned. Pruned game-local externs (ID_IN.H provides via ID_HEADS.H).

Deferred (NOT a safe mechanical rename -- need per-reference care):
- **Timing family**: g_a5bf/g_a5c1 (TimeCount), g_a5ca/g_a5cc (lasttimecount), g_a5ce (tics).
  TimeCount & lasttimecount are *longs* (ID_SD/ID_RF) but the game accesses g_a5bf/g_a5ca as
  *words* -- deliberate low-word views (e.g. `g_a5bf = g_a5ca`, `(g_a5bf>>4)&1`). The current
  word stubs MATCH the image (MOD03 14/17), proving word access is correct. Renaming to the engine
  longs would turn 2-byte moves into 4-byte long codegen and REGRESS. These need a word-typed view
  of the long's low word (type pun), not a rename -- handle with the game-global/stub pass, placing
  a word symbol at the long's low-word offset, or keep as offset-placed stubs.
- **DemoBuffer** (g_a5c5): `byte _seg *DemoBuffer` vs the game's raw-segment unsigned use
  (`&g_a5c5`, `MK_FP(g_a5c5,0)`). Pointer-vs-unsigned codegen differs; needs separate verification.

## Step-2 COMPLETE: engine-communal families (all byte-exact, verified)

Renamed to real ID_* globals, type-preserving per module (EXTDEF name-only), with use-site casts for
conflicting ID_HEADS views. See [[extdef-name-only-communal-rename]].
- Video (ID_VW): linewidth, masterofs, displayofs, bufferofs, ylookup  [MOD02-05]
- Input (ID_IN): LastScan, Keyboard, DemoOffset, DemoSize             [MOD02-04]
- Timing/demo (ID_SD/ID_RF/ID_IN): TimeCount, lasttimecount, tics, DemoBuffer [MOD02/03/04/06/07/09/11]
- 16 dead stubs removed (306 -> 290). Links 252896, 0 undefined. All affected modules held baselines
  (incl. MOD11 41/41 full match, MOD07 restored 37/43 after the type-preserving fix).

## Step-3 plan: the COUPLED-CONVERGENCE phase (different verification model)

The remaining _BSS work is NOT incrementally objdiff-verifiable: near-data refs are reloc-masked, so
objdiff is byte-exact regardless of whether a symbol lands at its image offset. Correctness only shows
in the FINAL linked image (verify.py). So step 3 must be done as a convergence set, then diffed whole:

1. **grsegs folds** -- grsegs base = 0x7b6f CONFIRMED (20 canonical accesses in ID_CA: mov/push/cmp [bx+0x7b6f] with bx=chunk<<1, add ax,0x7b6f for &grsegs[k]; NOT 0x7b75). grsegs = void _seg *[4751], spans 0x7b6f..0xa08d. g_7b6f IS grsegs base: g_7b6f[si]=grsegs[si].
   grsegs SUB-ARRAY base with a VARIABLE index; split doc marks 0x7b5a-0x7b60 a "wide shared base".
   So the game holds grsegs sub-bases (g_7b5a, g_7b6f, g_7b75, g_7f81, ...) that are `&grsegs[K]`,
   indexed as `base[i]` = grsegs[K+i]. BLOCKER: grsegs base is unconfirmed. Hypothesis base=0x7b75
   (NUMCHUNKS=4751 -> 0x251E bytes -> 0x7b75..0xa093, fits the g_7b75..g_a07d range), but the sub-base
   stubs below 0x7b75 (7b5a/5c/5e/60/6e/6f) imply base <= 0x7b5a. MUST establish grsegs base rigorously
   (e.g. place grsegs under -Fc and read its linked offset, or find a &grsegs[known-const] immediate in
   the image) BEFORE folding -- a wrong base silently corrupts every fold (objdiff won't catch it).
2. **Keyboard[sc_*] folds** -- base 0xC6C9 (confirmed via input family). g_c6cf.. = Keyboard[(off-0xc6c9)/2].
3. **~115 true game globals + 7 K4_MOD02 statics** -- declare in owning modules (correct types/sizes),
   so they become COMDEFs under -Fc and insert in image order.
4. **Global -Fc** -- flips engine+game communals into _COMDEF_; converges to 0xE8C8. Then verify.py
   whole-image diff is the only real check.

Keystones (RenderMaskedRow -6, F_B0D0 -6, F_EDD7 -7) remain independent of all this.
