# K4_MOD06 assembly spec

Module 6 base = linear **0xA335**, end 0xBD7E (next module = K4_MOD07 @0xBD70... note
MOD07 starts 0xBD70; MOD06 last fn ends 0xBD7E — the module boundary is 0xBD7E per the
function table). 39 functions. All drafted and **byte-exact-modulo-link except F_B0D0**
(the dup-epilogue keystone, 2 bytes short — see [[dup-epilogue-tailmerge-blocker]]).

## Function → draft map (LINK ORDER — concatenate bodies in this exact order)

| # | image | defining draft file | symbol in draft | status |
|---|-------|--------------------|-----------------|--------|
| 1 | A335 | src/K4_MOD06.C (already) | MoveObjHoriz | exact |
| 2 | A35D | src/K4_MOD06.C (already) | MoveObjVert | exact |
| 3 | A385 | K4_MOD06_ClipToWalls.c | ClipToWalls | exact (clip family) |
| 4 | A4CF | K4_MOD06_F_A4CF.c | F_A4CF | exact (clip family) |
| 5 | A60A | K4_MOD06_F_A60A.c | F_A60A | exact (clip family) |
| 6 | A799 | K4_MOD06_F_A799.c | F_A799 | exact |
| 7 | A888 | K4_MOD06_F_A888.c | F_A888 | exact |
| 8 | A929 | K4_MOD06_F_A929.c | F_A929 | exact |
| 9 | A9D5 | K4_MOD06_F_A9D5.c | F_A9D5 | exact |
| 10 | AC66 | K4_MOD06_FullClipToWalls.c | FullClipToWalls | exact |
| 11 | AE79 | K4_MOD06_F_AE79.c | F_AE79 | exact |
| 12 | AFCA | K4_MOD06_F_AFCA.c | F_AFCA | exact |
| 13 | B063 | K4_MOD06_F_B063.c | F_B063 | exact |
| 14 | B0D0 | K4_MOD06_F_B0D0.c | F_B0D0 | **KEYSTONE −2B** |
| 15 | B21E | K4_MOD06_F_EEE.c | F_EEE | exact |
| 16 | B3C7 | K4_MOD06_F_B3C7.c | F_B3C7 | exact |
| 17 | B4BC | K4_MOD06_F_B4BC.c | F_B4BC | exact |
| 18 | B53A | K4_MOD06_F_B53A.c | F_B53A | exact |
| 19 | B590 | K4_MOD06_F_B590_B9C5.c | F_B590 | exact |
| 20 | B5C6 | K4_MOD06_F_B5C6.c | F_B5C6 | exact |
| 21 | B645 | K4_MOD06_F_B645.c | F_B645 | exact |
| 22 | B6C4 | K4_MOD06_F_B6C4.c | F_B6C4 | exact |
| 23 | B72E | K4_MOD06_F_B72E.c | F_B72E | exact |
| 24 | B7CF | K4_MOD06_F_B847_B8BF.c | F_B7CF | exact |
| 25 | B847 | K4_MOD06_F_B847_B8BF.c | F_B847 | exact |
| 26 | B8BF | K4_MOD06_F_B847_B8BF.c | F_B8BF | exact |
| 27 | B946 | K4_MOD06_F_B946.c | F_B946 | exact |
| 28 | B9C5 | K4_MOD06_F_B590_B9C5.c | F_B9C5 | exact |
| 29 | B9F9 | K4_MOD06_actions.c | A_B9F9 | exact |
| 30 | BA15 | K4_MOD06_actions.c | A_BA15 | exact |
| 31 | BA31 | K4_MOD06_actions.c | A_BA31 | exact |
| 32 | BA4F | K4_MOD06_actions.c | A_BA4F | exact |
| 33 | BA5E | K4_MOD06_actions.c | A_BA5E | exact |
| 34 | BA82 | K4_MOD06_F_BA82.c | F_BA82 | exact |
| 35 | BA9E | K4_MOD06_actions.c | F_BA9E | exact |
| 36 | BAC5 | K4_MOD06_F_BAC5.c | F_BAC5 | exact |
| 37 | BB77 | K4_MOD06_F_BB77.c | F_BB77 | exact |
| 38 | BC32 | K4_MOD06_F_BC32.c | F_BC32 | exact |
| 39 | BC43 | K4_MOD06_F_BC43.c | F_BC43 | exact (switch jump-table) |

## Name reconciliation
- actions.c names its functions `A_B9F9..A_BA5E` and `F_BA9E`; every other draft uses
  `F_<ADDR>`. The assembler must normalize **all** definitions and intra-module calls to a
  single scheme (`F_<ADDR>`), rewriting `A_<ADDR>` → `F_<ADDR>`.
- A function placed before its callee needs a forward prototype. Emit one `extern`-free
  prototype block for all 39 at the top (after the header), like assemble_mod7.py.
- Same-module near calls already use `F_<ADDR>` in the drafts; the near call at image
  0x120a (seen from BAC5/BB77/BC43) resolves to **0xB53A = F_B53A**.

## Global signedness conflicts to resolve (drafts disagree — pick ONE true type, cast locally elsewhere)
The real C source has ONE type per global; drafts guessed per-function to land byte-exact.
When unified under one header, functions that guessed the other signedness will need a
local cast. Conflicts seen across drafts:
- **g_a5ce** ("tics"): declared `int` / `unsigned` / `word`. Lean `word` (unsigned) — it is
  a tic delta zero-extended in F_B6C4 (`sbb ax,0`). Functions needing signed compare cast.
- **g_c983..g_c99f** (state/anim word array region): `int` in some, `word` in others.
- **g_c9a3 / g_c9a5**: `int` vs `word`.
- Clean (no conflict): `byte _seg *g_c923` (tinf), `unsigned _seg *g_a86b` (mapsegs),
  `long g_a5ca` (lasttimecount pair), `word g_a866` (mapwidth), `objtype *g_7af0`,
  `objtype *g_a858`, `int g_slope[][16]`.

## Engine / cross-module prototypes (far)
```
extern void far RF_PlaceSprite(void **user, unsigned gx, unsigned gy, int chunk, int prio, int z);
extern void far mod16_1629(void *user, int, int, int, int, int);
extern int  far mod21_0038(void);          /* random */
extern void far mod1_0223(char *s);         /* Quit */
extern void far mod7_13E9(void);            /* image 0xD159 */
```

## Assembly procedure (mirror tools/assemble_mod7.py)
1. Write `src/k4_m6.h`: the canonical objtype (from actions.c), statetype if referenced,
   all globals with the RESOLVED single type each, the engine prototypes, and the 39
   forward prototypes.
2. Concatenate the 39 function BODIES in link order (strip each draft's own
   `#include`/typedef/struct/extern preamble; keep only the function). Normalize A_→F_.
3. `#include "k4_m6.h"` at top.
4. Compile K4_MOD06.C; run tools/progress.py + per-symbol fdiff over all 39.
5. Add local `(int)`/`(unsigned)` casts ONLY where a signedness-unified global broke a
   function that a draft had with the other type; re-verify until all 39 match (except the
   F_B0D0 keystone, which stays −2B until that blocker is cracked).

## Enable status
K4_MOD06 CANNOT be enabled at strict 100% until the F_B0D0 keystone is solved (its −2B
cascades the tail at link, same as RenderMaskedRow blocks K4_MOD02). Assembling still
validates the header + signedness resolution and banks the module at 38/39 byte-exact.
