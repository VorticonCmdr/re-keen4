# K4_MOD07 adaptation brief (consolidation step)

Goal: rewrite each already-reconstructed module-7 function to use the ONE
canonical header `src/k4_m7.h` (shared objtype/statetype/globals), so all 43
functions can later be merged into a single `src/K4_MOD07.C`. Each function must
STAY byte-exact after adaptation.

## What to change in each draft (docs/wip/K4_MOD07_F_<ADDR>.c)
1. Replace the file's own `#include`, `typedef ... objtype;`, `typedef ...
   statetype/st/acttype;`, and all `extern` global declarations with a single
   `#include "k4_m7.h"`.
2. Rename every object/state field reference to the canonical name in k4_m7.h:
   the canonical field at object byte offset N is `_NN` (two lowercase hex
   digits), e.g. a draft's `->_6` or `->p...`-computed 0x06 becomes `->_06`;
   `->_1a_` → `->_1a`. `ob->_1c` is `statetype *` (so `ob->_1c->_0c` works);
   state constants stay `(statetype *)0xNNNN`.
3. `g_a86b`/`g_a86d`/`g_a86f` are `unsigned` in the header. If your function used
   `(unsigned far *)g_a86b + idx` (the `_seg *` seg-first form), rewrite it as
   `((unsigned far *)MK_FP(g_a86b,0))[ idx ]` (seg-first) or keep index-first
   `(unsigned far *)MK_FP(g_a86b,(rowoff>>1)<<1) + col` — whichever your function
   already used; just make the single `unsigned` type work, and re-verify.
4. KEEP any cross-module callee `extern ... far F_...(...)` and same-module call
   STUBS your function needs (those stay in the per-function file for now; the
   final merge replaces stubs with the real in-module functions).
5. Do NOT edit k4_m7.h. If a field needs a different type than the header
   declares (e.g. you need `_24` signed but header has it unsigned), cast IN THE
   BODY (`(int)ob->_24`) and NOTE it in your report so the lead can reconcile.

## Verify + save
Compile and diff with the existing harness, e.g.
`tools/cdiff.sh <UNIQUEBASE> F_<ADDR> 0x<START> 0x<END>` (copy the adapted file to
`src/<UNIQUEBASE>.C` first; it must `#include "k4_m7.h"` — that resolves because
cdiff compiles from src/). Require `STATUS=BYTE-EXACT-MODULO-LINK` (jump-table
functions F_D219/F_D3A2/F_D659 stay logic-complete — that's expected).
Overwrite the draft `docs/wip/K4_MOD07_F_<ADDR>.c` with the adapted version
(keeping its top comment). Clean up src/ scratch. Do NOT commit.

Report per function: name, final STATUS, and any field-type cast you had to add
in the body (field, type) so the lead can reconcile the header.
