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
