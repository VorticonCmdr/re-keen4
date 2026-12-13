# Stage 6 — the link (first TLINK + symbol-unification worklist)

## Milestone (2026-12-13): first full TLINK runs
`tools/build.sh --no-verify` now compiles ALL 23 modules (0 errors) and attempts
the link. build.sh had two bugs, both fixed:
- `--no-verify` never worked: `set --` rebuilt `$@` into the compile-command list
  before `[ "$1" = "--no-verify" ]`, so `$1` was the first bcc command. Now the flag
  is captured (and `shift`ed) before `set --`, into `$NOVERIFY`.
- no `.OBJ` pass-through: added a `*.OBJ` case so a prebuilt binary-asset object listed
  in modules.txt is copied to build/ and added to the link, not compiled.

## Correction accepted: the 19 keystone bytes will NOT be link-absorbed
BCC 3.1 Medium code segments are BYTE-aligned, and RenderMaskedRow (mod2) + F_B0D0
(mod6) sit mid-module (shifting 14 / 25 downstream functions); F_EDD7 (mod8) likewise.
6+6+7 = 19 bytes WILL break `verify.py RESULT: MATCH`. They are FROZEN for now (solve
last), but they are not absorbed — the plan still needs them.

## The link barrier: 603 undefined symbols (worklist)
The link fails only on undefined symbols (no other errors). Categorized:

| category | count | resolution |
|----------|------:|------------|
| inter-module fn refs `modN_XXXX`/`mN_XXXX`/`MN_XXXX` | 211 | symbol unification |
| engine-role fn refs `ca_`/`vw_`/`us_`/`sd_`/`rf_`/`mm_`/`in_07` | 36 | symbol unification |
| data `g_XXXX` (DGROUP/BSS) | 264 | define (Stage 5) |
| named data (`cfg_`/`in_`/`cj_`/`arr`/`pal`/`scv`/`str`/...) | 65 | define (Stage 5) |
| named data objects (`g_objarray`/`g_highscores`/...) | 13 | define (Stage 5) |
| resource headers `audiohead`/`audiodict`/`maphead`/`EGAhead`/`EGAdict` | 5 | extract from keen4.bin, wrap as OMF .OBJ |
| CM.LIB fns `ATOL`/`CPUTS`/`STRCPY`/`LTOA`/`FSTRCPY`/... | 8 | map to real CM.LIB export names |

### Symbol unification (the 247 function refs)
Callers reference inter-module functions by `modN_<objoffset>` (and the inconsistent
variants `mN_`, `MN_`, and engine-role `ca_`/`vw_`/... prefixes). The module numbering
is the ORIGINAL id module number: mod1-12 = K4_MOD01-12; mod13=ID_CA, mod14=ID_RF,
mod15=ID_MM, mod16=ID_VW, mod18=ID_SD, mod19=ID_US, mod21=ID_IN, etc. (confirm each via
disasm.py's `mod N:offset` resolver + segmap). The offset is SEGMENT-relative (para base),
e.g. `mod2_0FCC` = module 2 seg-base 0x4460 + 0xFCC = image 0x542C = SetupGameLevel.

The defining module exports that function under a LOCAL name (SetupGameLevel, FuncXXXX,
F_BXXX), NOT the `modN_offset` name the caller uses -> undefined at link. Fix options:
1. **OMF alias PUBDEFs (preferred, no source churn):** post-process each OBJ to add a
   PUBDEF for every `<prefix>N_<off>` alias at its offset. Parse each undefined fn symbol
   to (target module, offset), map to the module's OBJ, inject the alias PUBDEF. Automatable;
   needs an OMF PUBDEF writer (extend tools/omf.py).
2. Rename every defining function to a single canonical `modN_<off>` and update intra-module
   sibling calls. Mechanical but touches every file and every call site; the inconsistent
   caller prefixes (m2_ vs mod2_ vs M2_) must ALSO be normalized. More churn, more risk.

Recommend option 1: an OMF alias injector run in build.sh after compile, before link.

### CM.LIB fns (8)
ATOL/CPUTS/FSTRCPY/LTOA/LTOA1/STRCAT/STRCPY/STRLEN are declared as uppercase extern stubs
but CM.LIB exports them under its own names. Check CM.LIB's actual PUBDEFs (omf.py over
work/tc/bc31/LIB/CM.LIB) and rename the externs to match (likely `strcpy`/`strlen`/`ltoa`
near, or the far `F...` variants). Far-call convention must match the image.

### Data (342) + resource headers (5)
Define per Stage 5 (docs/stage5-data.md). For a FIRST BOOTING link (per guidance, don't
wait for byte-exact _DATA), the BSS `g_XXXX` can be plain tentative definitions in a shared
stub module; initialized tables + resource headers must be real for correct behavior.
Resource headers: extract keen4.bin far data (AUDIOHED@212D0, EGAHEAD@21560, MAPHEAD@24D10
per binary-map.md) and wrap as OMF .OBJ data segments; also the ~4016 B far table @0x20320.

## Next steps (user-directed sequence)
1. [done] fix build.sh, first TLINK, worklist.
2. OMF alias injector -> resolve the 247 fn refs.
3. CM.LIB name mapping -> resolve the 8.
4. Define/stub the 342 data symbols (+5 resource headers) -> first GREEN link + DOSBox boot.
5. Then match _DATA/_BSS/far tables byte-exact in link order (ddiff), audit objdiff.py.
6. Keystones (19 bytes) LAST.

## CRITICAL injector finding (2026-12-13): caller offsets have a per-module DELTA
Caller symbols encode an offset that is NOT the OBJ public offset. Module 2 example:
| caller name | OBJ public | OBJ offset | delta |
|-------------|-----------|-----------:|------:|
| mod2_0FCC | _SetupGameLevel | 0x0FC4 | +8 |
| mod2_18A1 | _PlayEndSequence | 0x1899 | +8 |
| mod2_19B3 | _Func5E13 | 0x19AB | +8 |
| mod2_1A1A | _LoadLevelChunk | 0x1A12 | +8 |
| mod2_1BE4 | _InsertHighScore | 0x1BDC | +8 |
| mod2_1D35 | _LoadWorldMap | 0x1D2D | +8 |

All +8 (module 2's naming base is 8 bytes below its OBJ _TEXT offset-0). The delta is
per-module (reflects each module's naming base vs OBJ layout). A naive injector using
the name's hex offset would place every alias 8 bytes into the wrong spot.

**Robust injector design:**
1. Per target module, collect OBJ _TEXT publics (sorted offsets) + the _TEXT segment
   index and (code) group index from SEGDEF/GRPDEF.
2. Collect that module's caller offsets (from the undefined-symbol list, parsed by
   prefix->module + hex suffix). Sort them.
3. Match sorted caller offsets <-> sorted publics 1:1; verify a CONSISTENT delta
   (reject/flag if not constant -- means a caller targets a non-public or mid-fn offset).
4. For each caller name, emit a PUBDEF (rec 0x90): group idx, seg idx=_TEXT, then
   name=`_<callername>` (bcc's leading underscore), offset = matched public offset,
   type idx 0; recompute the record checksum; insert the record just before MODEND
   (0x8A/0x8B). Needs an OMF *writer* added to tools/omf.py (currently read-only).
5. Run the injector in build.sh after compile, before the TLINK.

Prefix->module map (to parse caller names): mod1..12 / m1..12 / M1..12 = K4_MOD01..12;
ca_=ID_CA, rf_=ID_RF, mm_=ID_MM, vw_/vwa_=ID_VW, sd_=ID_SD, us_=ID_US_1/2, in_=ID_IN.
(Engine module numbers for the modN_ form: 13=CA,14=RF,15=MM,16=VW,18=SD,19=US,21=IN;
confirm each against disasm.py's `mod N:offset` resolver before trusting it.)

Open sub-question: a few caller offsets may target functions that are STATIC (no PUBDEF)
in the defining module -- those need the defining module to also publish them, or the
injector to add a PUBDEF at the (delta-adjusted) offset even without a matching public.

## Complication (2026-12-13): caller conventions are ad-hoc, NOT a uniform delta
Module 2 is referenced by TWO inconsistent prefixes with DIFFERENT bases:
- `mod2_XXXX` (6 refs, high offsets): clean +8 delta to module-2 publics (the big fns).
- `m2_XXXX` (6 refs, low offsets 0x00d3/0x01e0/0x0466/0x066f/0x07ec/0x085d): do NOT map
  to module-2 publics with any consistent delta. These are passed as FUNCTION POINTERS
  (K4_MOD01.C:157 `us_0148(m2_01e0,m2_00d3,m2_0466)`; 159-161 `thinktable[n]=m2_0..`),
  i.e. title/demo object THINK callbacks -- almost certainly module-2 functions that are
  currently STATIC (no PUBDEF), so they can't be matched to the public list.

Implication: the alias injector cannot rely on one delta per module. The robust
unification must resolve EACH caller symbol to its real image target:
1. Find the symbol's use site(s) in the source -> the call/ref instruction's image addr.
2. Resolve the far-call/pointer target via disasm.py (`mod N:offset`) on work/keen4.bin.
3. That gives the true (module, image-offset); map image-offset -> the defining module's
   OBJ offset (accounting for its link placement), and inject the alias PUBDEF there --
   ADDING a PUBDEF for a static target if the defining module doesn't already export it.

So symbol unification is the LARGE task on the link path (not a quick tool): ~247 fn refs,
several naming conventions, some targeting static functions. Best tackled per defining
module (make its referenced functions public under the exact names callers use), verified
by the shrinking undefined-symbol count on re-link.

## BUILT (2026-12-13): tools/alias_inject.py -- OMF alias injector works
TASM 3.1 has no ALIAS directive and TLINK no alias option, and #define renaming collides
with the engine headers' real decls (ID_CA.H etc.) AND risks byte-exactness. The chosen
mechanism is an OMF PUBDEF injector: for each placeholder EXTDEF (auto-discovered from the
compiled OBJs), add a PUBDEF record to the DEFINING module's OBJ exporting that name at the
target function's offset. A PUBDEF adds only a symbol-table entry -- no code/data bytes --
so the linked image is byte-for-byte identical, and callers are never touched.

Mapping: obj_offset = caller_offset - (module_start & 0xF), required to land exactly on a
_TEXT public. Keystone modules {2,6,8,20} additionally search +0..12 for the upstream
shortfall. Wired into build.sh between compile and link (ALIAS_INJECT=1 default).

Result: link undefined 603 -> 404. 199 function aliases injected across 19 modules.
Byte-exactness confirmed unchanged (ID_CA 37/37, ID_VW 46/46, K4_MOD01 9/9 post-inject).

### Remaining undefined (404)
- ~278 data: 264 g_XXXX + 14 cfg_ (+ in_cc81/cc83 etc. are data, matched as fn-ref false
  positives but skipped). -> Stage 5.
- ~50 function refs still unresolved:
  - ASM modules not yet in the injector map: mod21 = ID_US_A.ASM, mod23 = ID_VW_A.ASM
    (vwa_*). Add with their OBJ + asm segment name (may not end _TEXT).
  - mod16 = ID_RF (11: M16_/mod16_0D44,0F13,12D4,131B,13C5,1629,183E,1C51): don't hit a
    public at exact pad -- likely STATIC targets in ID_RF, or an internal shift; investigate.
  - module 0 (mod0_057D,2d1b,30A0,310A,3172,3caa): startup/runtime (C0M.OBJ + CM.LIB) --
    targets live in the library, not a reconstructed module; special handling.
  - m2_* (6: think-table callbacks) + scattered mod5/7/9/11/12 refs: STATIC targets not
    exported by the defining module -> make them public (or inject at computed offset once
    the target function is located in the image).
- 8 CM.LIB fns (STRCPY/STRCAT/STRLEN/LTOA/ATOL/CPUTS/FSTRCPY): map externs to CM.LIB names.

## Update: injector extended (ASM modules + ID_RF), undefined 603 -> 383
Added ID_US_A (mod21, pad 0xE) and ID_VW_A (mod23, pad 4) to the injector map (their
segments end _TEXT so they resolve normally), and added module 16 (ID_RF) to the
keystone-search set: ID_RF has an INTERNAL 1-byte shortfall mid-module, so its early fns
(mod16_012D->RF_Shutdown) hit at pad=8 but its later fns (mod16_0D44->RF_ForceRefresh)
need pad=9. [Finding: ID_RF is not fully byte-exact -- a 1-byte gap sits between
RF_Shutdown and RF_ForceRefresh; verify/solve later, it will shift ID_RF in the image.]

Now 220 function aliases injected across 21 modules; all injected modules still 100%
byte-exact (ID_CA 37/37, ID_VW 46/46, K4_MOD04 24/24, K4_MOD10 44/44, K4_MOD12 38/38...).

### Remaining undefined (383): 27 fn refs + ~348 data/CM.LIB
27 function refs are STATIC targets (not exported by the defining module) or module-0:
- m2_00d3/01e0/0466/066f/07ec/085d: module-2 title/demo think-callback STATICS (keystone
  module, so the computed offset also needs the post-keystone shift).
- M9_/mod9_0A68/0AE4/0BA7, mod5_09A5/0B2D, mod7_16CD/18E9, mod11_10FE, mod12_0DA7/0E2D/0FC3,
  us_0244/06A9: STATIC functions in their modules. Resolve by un-static-ing them (adds a
  PUBDEF, byte-exact-safe) or injecting at caller_offset-pad (byte-exact modules only).
- mod0_057D/2d1b/30A0/310A/3172/3caa: module-0 startup/runtime -> targets live in C0M.OBJ
  or CM.LIB, not a reconstructed module; needs its own handling.
The rest (~348) are DGROUP/BSS/far data (g_/cfg_/in_ data) for Stage 5, plus 8 CM.LIB fns.

## FIRST LINK (2026-12-13): build/KEEN4.EXE is produced
With tools/alias_inject.py resolving the fn refs and a temporary src/K4_STUBS.C defining the
remaining ~348 data symbols + 14 hard fn refs, TLINK /c /i /x links cleanly: undefined=0,
build/KEEN4.EXE = 215632 bytes (image 253088). The whole pipeline (compile -> inject ->
TLINK) works end to end.

NOT byte-exact / not a clean diagnostic yet: the stub's data is tiny and lands in the stub's
own DGROUP slot, so DGROUP is ~47KB short and every segment shifts. verify.py compares raw
bytes (relocations included), so the shift makes even byte-exact code read as "differing"
(6120 ranges, 195798 B). The link mechanics are validated; byte-level truth needs real data.

### Path to RESULT: MATCH (now fully mechanical, no unknowns)
1. Reconstruct game modules 7-12 initialized _DATA from the image (per-module, ddiff=0),
   same method as modules 1-6. This fills DGROUP 0x8EC.. and pushes engine data to its real
   offset. Remove each module's symbols from K4_STUBS.C as they become real.
2. Verify/much-of engine modules' (13-23) _DATA against the image (ddiff); fix any diffs.
3. Reconstruct the _BSS region (per-module, reverse decl order) -- sizes/positions only.
4. Split out the m2_/us_ static think-callbacks in K4_MOD02/ID_US so they get real publics
   (drop their stubs); handle mod0_ startup refs.
5. Resource headers (AUDIOHED/EGAHEAD/MAPHEAD) + far data as prebuilt .OBJ (build.sh .OBJ
   pass-through is ready).
6. Solve the 3 real keystones (RenderMaskedRow, F_B0D0, F_EDD7) -- the only true codegen gaps.
7. Delete K4_STUBS.C; verify.py -> RESULT: MATCH.

## m2_* function refs are near think-function pointers (analysis)
InitGame (mod1 @0x3DFB) does: us_0148(0x1e0, 0xd3, 0x466)  [mov ax,imm; push ax -- NEAR
offsets, no segment] then thinktable[2]=0x66f, [1]=0x7ec, [0]=0x85d (mov word [0x7b6x],imm).
So m2_00d3/01e0/0466/066f/07ec/085d are NEAR function-pointer offsets (think callbacks),
called near within one code segment. They do NOT land on 55 8b ec prologues at mod2 base
(0x4460+off) nor mod1 base, so either (a) they use bp-less prologues under -O, or (b) they are
offsets in a different segment than assumed. RESOLUTION NEEDED: find which segment's functions
sit at 0xd3/0x1e0/0x466/0x66f/0x7ec/0x85d (disassemble candidates; think funcs take objtype far*
and may start without push bp), then alias m2_<off> to that function. thinktable itself is an
undefined far table (one of the 80 named) holding these near pointers.

## RESOLVED: m2_* were mis-named module-3 near pointers (fixed)
Brute-forcing the segment base showed all 6 offsets (0xd3/0x1e0/0x466/0x66f/0x7ec/0x85d) land
on function prologues at base 0x61B0 = module 3's frame paragraph (K4_MOD03_TEXT @image 0x61B6,
para 0x61B). They are module 3's already-public functions:
  m2_00d3->Func6283  m2_01e0->Func6390  m2_0466->Func6616
  m2_066f->Func681F  m2_07ec->Func699C  m2_085d->Func6A0D
FIX: K4_MOD01.C now references the real Func6xxx names (extern + us_0148 args + thinktable[]),
and the 6 K4_STUBS.C stubs are removed. Module 1 stays 9/9 byte-exact; the near-offset FIXUPPs
resolve against module 3's canonical frame (0x61B0), so e.g. Func6616@0x6616 -> near 0x466
byte-exact. In the current shifted build the resolved values are uniformly +8 (module 2's
keystone/alignment not yet exact) -- a layout artifact affecting ALL relocations, not this fix.
LESSON: near-offset cross-module refs are alignment-sensitive; they land exactly only once every
preceding module is byte-exact and correctly aligned. 6 of 14 hard fn refs now resolved;
remaining: us_0244/us_06A9 (ID_US statics) + mod0_* (startup/runtime).

## mod0_* function refs identified (5 CM.LIB routines + 1 mislabeled game fn)
From call-site signatures + image disasm:
  mod0_2d1b(h)              -> close   (CM.LIB)   K4_MOD03 demo-file close
  mod0_30A0(long,buf,radix) -> ltoa    (CM.LIB)   K4_MOD08 score-to-string
  mod0_310A(ptr,0,0x4a) far -> memset  (CM.LIB)   K4_MOD09 clear  [INTRINSIC - inlining risk]
  mod0_3172(name,flags,mode)-> open    (CM.LIB)   K4_MOD03 demo-file open
  mod0_3caa(h,buf,n)        -> write   (CM.LIB)   K4_MOD03 demo-file write
  mod0_057D(int)            -> startup/runtime segment (called `lcall 0,0x57D` -- segment 0 loads
                               at program base, i.e. C0/CM.LIB _TEXT). Body dispatches a far
                               fn-pointer table [bx+0x7960] with count [0x6e86] -- a runtime
                               routine (exit/driver-shutdown dispatch), NOT a game fn. Exact
                               CM.LIB/C0 name TBD; resolve like the other 5 (reference real name).
RESOLUTION PLAN: the 5 CM.LIB routines are NOT yet pulled into the link (source uses mod0_* stubs),
so aliasing needs them referenced by real name. Rename source refs to close/open/write/ltoa (no
inline) + handle memset's -O intrinsic (declare without <mem.h> prototype, or #pragma intrinsic-)
to keep the explicit far CALL the image uses. Verify each call-site push order matches the image.

## UPDATE: open/write/close resolved via real CM.LIB names (module 3 byte-exact)
mod0_3172/3caa/2d1b were the standard FAR-pointer CM.LIB io routines. K4_MOD03.C now uses the
real open/write/close (declared via <io.h> through ID_HEADS.H, `const void _FAR *` buffers) and
compiles to _open/_write/_close, pulled from CM.LIB -- module 3 stays 17/17 byte-exact, link clean.
KEY: io.h's _FAR buffers matched the image (image pushes FAR ptrs for these), confirming they are
genuine CM.LIB far routines.
BUT mod0_30A0 (long->string) and mod0_310A (memset-like) push NEAR buffers in the image (e.g.
`lea ax,[bp-0xa]; push ax` -- 1 word), so they are NOT the standard far ltoa/memset; renaming to
ltoa broke module 8 (21/22 -> 3/22, reverted). They + mod0_057D (startup fn-table dispatcher) stay
as mod0_* and need PUBDEF-alias resolution to the actual module-0 symbol, not a rename.
STATUS: 11 of 14 hard fn refs resolved (6 m2_->mod3, us_06A9, us_0244, open, write, close).
Remaining 3: mod0_30A0, mod0_310A, mod0_057D.

## Refinement: mod0_30A0/310A are NEAR-ptr thunks wrapping CM.LIB far routines
mod0_310A body: takes near ptr [bp+6], byte c [bp+8], n [bp+0xa], then `push ax(c); push n;
push si(ptr); push cs; call 0x30e4` (the real CM.LIB memset) -- i.e. a near->far thunk that
supplies the segment. mod0_30A0 is the analogous near long->string thunk. They are far-callable
(lcall 0,offset) module-0 helpers, NOT the standard far memset/ltoa, so they resolve by PUBDEF
alias to the actual module-0 symbol (name TBD -- likely a C0/startup near-model helper), not by
renaming to memset/ltoa. Inner CM.LIB targets: memset@0x30e4.
