# K4_MOD07 consolidation plan

All 43 module-7 functions are reconstructed as standalone drafts in
`docs/wip/K4_MOD07_F_*.c` (40 byte-exact-modulo-link; 3 jump-table
logic-complete: F_D219, F_D3A2, F_D659). Each draft was tuned in isolation with
its OWN `objtype`, `statetype` and `extern`s. Consolidation = merge them into one
`src/K4_MOD07.C` (image order) that keeps every function byte-exact, then enable
it in `src/modules.txt` and link.

## Function order (image order, 43 functions)
BD7E BDC2 BEA7 BFA4 BFBC BFD5 C105 C1CC C20A C252 C39C C548 C5B2 C629 C7A4 C8CB
CA39 CA65 CB9D CC43 CCF9 CD8C CE41 CE50 CF05 D0BA D0D9 D104 D10F D129 D159 D219
D3A2 D43D D4E5 D5AF D659 D7EB D812 D8CB D9B0 DCE9 DDD9

## Type reconciliation (the hard part)
Drafts disagree; the unified file needs ONE declaration each. Resolve as:

- **g_a86b / g_a86d / g_a86f (map-plane segments)**: declare `extern unsigned
  g_a86b;` (the segment word). Express the two needed far-read shapes both via
  MK_FP so the single `unsigned` type serves all:
  - index-first (most reads):  `*(unsigned far *)MK_FP(g_a86b,(rowoff>>1)<<1)` and
    `(unsigned far *)MK_FP(g_a86b,(rowoff>>1)<<1) + col`
  - seg-first (the few that used `(far*)g_a86b + idx`): rewrite as
    `((unsigned far *)MK_FP(g_a86b,0))[ (rowoff>>1) + col ]` and RE-VERIFY those
    functions still match (F_C252, F_C7A4 used the seg-first `_seg *` form).
- **g_c923**: `extern byte _seg *g_c923;` (collision tables / id `tinf`).
- **g_rowoff**: `extern word g_rowoff[];`  (row byte-offset table @0xc9a7).
- **longs**: `extern long g_a5ca, g_cb39, g_cb3d;` (TimeCount, thresholds).
- **signed ints**: g_c9a3, g_c9a5 (move accumulators), g_a852 (facing, ==-1),
  g_a850. Most other g_* are `int`.
- **objtype**: build one struct, `word`/`int` per offset. Field signedness must
  satisfy every user — known constraints from the drafts/agents:
  - `_0e` int (compared ==-1), `_14` int (>0), `_16`/`_18` int (signed),
    `_22/_24/_26/_28` UNSIGNED (F_D43D needs jb/jbe + `sub ax,0x10`),
    `_1c` is `statetype *` (near ptr; assigned constants like `(st*)0x1238`),
    offset 0x46 is accessed as `(char*)ob+0x46` (the F_1629 arg `ob->p46`).
  - Where two functions need opposite signedness of one field, prefer the form
    the MAJORITY/most-constrained use needs and re-verify the other; a genuine
    clash means one function's "trick" cast must move into that function body.
- **statetype `st`**: `typedef struct { int _00,_02,_04,_06,_08,_0a,_0c; ... }
  statetype;` -- only `_0c` (used as `ob->_1c->_0c`) is confirmed; widen as the
  link needs. States are near pointers into DGROUP (Stage-5 data).

## Same-module calls
In the drafts these are extern-far stubs (so they compile as `push cs; call`).
In the merged file the real callees exist, so bc31 emits the in-module form
directly (near `call`, or `push cs; call near`), and the standalone drafts that
measured 1 byte long (F_D8CB 230->229, F_DCE9 241->240) become exact.

## Jump-table pads (F_D219, F_D3A2, F_D659)
Each is 1 byte short standalone because bc31 word-aligns the jump table with a
pad whose presence depends on the table's absolute offset. At the function's
real module offset the pad appears (or not) to match. VERIFY at module assembly
/ Stage-6 link; do not hand-insert pads.

## Execution
1. Write `src/K4_MOD07.C`: unified header (one objtype, one statetype, all
   externs) + all 43 bodies in image order (strip per-draft headers/externs/
   stubs).
2. Compile; disassemble the module OBJ and diff the whole 0xBD7E..0xDE5B range
   against work/keen4.bin (extend fdiff to a whole-segment mode, or diff per
   function with a script over all 43).
3. Fix per-function field-type clashes until the whole module is 0 non-reloc.
4. Enable `BD7E   K4_MOD07.C` in `src/modules.txt`; run tools/progress.py and a
   Stage-6 TLINK to confirm placement + jump-table pads.
