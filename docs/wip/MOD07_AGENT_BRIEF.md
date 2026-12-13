# K4_MOD07 reconstruction brief (for a reconstruction subagent)

You are reconstructing **byte-exact** C source for functions in Keen 4's
`KEEN4.EXE`, compiled with Borland C++ 3.1. Work only from the binary image and
the tools below — this is an independent reconstruction; **do not** consult any
community Keen reconstruction.

## The one success criterion
For each assigned function, produce a C function that, compiled with the exact
flags, matches the shipped bytes. A function is **done** when the harness prints
`STATUS=BYTE-EXACT-MODULO-LINK` (i.e. `aligned_end=True` and `non-reloc=0`).
Relocation-only diffs (globals shown as `[0]`/`[2]` vs `[0xNNNN]`, or `[bx]` vs
`[bx-0xNNNN]`) are resolved by the linker and are **fine** — do not chase them.

## Tools (run from repo root `/Users/valentin/projects/dosgames/CKeen4`)
- **Disassemble the image:** `PY=/Users/valentin/projects/dosgames/Reachfor/compiler/venv/bin/python`
  then `$PY tools/disasm.py 0xSTART 0xEND` — annotated capstone over
  `work/keen4.bin`, resolves far-call targets to `mod N:OFFSET` and marks
  `[reloc]` sites. Module-7 segment base for jump-label math is **0xBD70**
  (a disasm label `0xNNN` = linear `0xNNN + 0xBD70`).
- **Compile + diff one function:** put your C in `src/<BASE>.C` (pick a UNIQUE
  base name, e.g. `M7_C105`, to avoid collisions with other agents), then
  `tools/cdiff.sh <BASE> <FUNCNAME> 0xIMGSTART 0xIMGEND`. It compiles with the
  exact flags and prints the diff. Clean up: `rm -f src/<BASE>.C build/<BASE>.OBJ`
  when done (but first copy your final C into the draft file, see Output).

## Conventions (critical for byte-exactness)
- **Compiler flags are fixed** (cdiff.sh applies them): `-c -mm -G -O -Z -f-`,
  medium model, plain `char` is signed. Never change them.
- **Name the function** exactly `F_<IMGSTART>` (hex, upper), e.g. `F_C105` for
  0xC105, so it is a public symbol the harness can find. Make it non-static.
- **Globals**: declare `extern` with name `g_<addr>` where `<addr>` is the image
  address the disasm shows, e.g. `[0xa852]` → `extern int g_a852;`. A global that
  is a map/collision SEGMENT pointer uses Borland's `_seg` type:
  `extern unsigned _seg *g_a86b;` (map plane) / `extern byte _seg *g_c923;`
  (collision tables, id's `tinf`). A `long` global (32-bit, e.g. TimeCount at
  0xa5ca) is `extern long g_a5ca;`. A word-array global (row-offset table at
  0xc9a7, shown as `[bx-0x3659]`) is `extern word g_rowoff[];`.
- **Struct**: declare one `typedef struct { ... } objtype;` with `word` fields
  and `word pad[N];` gaps so each used field lands at its image offset
  (`[si+0x2e]` → field at 0x2e). Borland lays locals/scalars in the frame in
  **declaration order** (first-declared at the lowest-numbered slot after any
  spilled params). A `far *` local takes two slots (offset low, seg high).
- `#include <dos.h>` is REQUIRED (for `MK_FP`, and so port I/O / far helpers
  inline instead of becoming calls).

## Idiom library (transferable lessons already proven on this codebase)
1. **Far map read, IMMEDIATE deref** (value used right away): inline the whole
   expression, do NOT store to a named `far *` local (it would spill):
   `g_c923[*((unsigned far *)MK_FP(g_a86b,(g_rowoff[idx]>>1)<<1) + col) + TABLE]`.
   A neighbor read rides as pointer arithmetic: `... + col - 1` → `es:[bx-2]`.
2. **Far pointer STORED then advanced** (used after an if/else): build with
   index-first `mapptr = (unsigned far *)MK_FP(g_a86b,(g_rowoff[idx]>>1)<<1);`
   then `mapptr += col;` as a separate statement.
3. **Two map reads → two DISTINCT locals** (`tile`, `tile2`) so each spills to
   its own `[bp-N]` and other values keep their registers.
4. **Invert equality to control branch layout**: write
   `if (a != b) { <else-body> } else { <then-body> }` when the image makes the
   not-equal body fall through and `je`s to the equal body (and vice-versa).
   Likewise write a guard as `if (cond) { body; return v; } return w;`
   (success-positive) so both exits share one epilogue, matching bc31.
5. **Access a global object pointer directly** (`g_a858->field`), not via a
   cached local, to keep it in BX scratch (a local promotes to SI → `push si`).
6. **Unsigned vs signed** flips compares: an index compared `< N` that the image
   tests with `jae`/`ja` must be `unsigned`; `jl`/`jge` means signed `int`.
7. **`long` compare / arithmetic**: declare the global `long`; bc31 emits the
   hi/lo `cmp`+`sbb` sequence and `imul`/`idiv`/`cdq` for long mul/div.
8. **Dead stores are faithful**: if the image has an obviously-dead op (e.g.
   `add si,0x4c` right before `pop si`), reproduce it (`ob++;` with a struct of
   that size) — bc31 keeps it because the variable is register-allocated. Do not
   "fix" shipped bugs or dead code.
9. **switch / guarded-return routing** (addresses with known hints below): a
   `switch` whose cases early-return vs break changes bc31's epilogue routing;
   invert guard-returns so the `break` path is fall-through.

## Output (per function)
When a function reaches `STATUS=BYTE-EXACT-MODULO-LINK`, save its final C to
`docs/wip/K4_MOD07_<FUNCNAME>.c` with a top comment stating the address, size,
status, and which idioms applied. If a function resists after honest effort,
save your best draft marked `LOGIC-COMPLETE` with the remaining non-reloc diffs
listed in the comment, and move on. Do NOT edit `src/modules.txt` or commit —
report back to the lead with, per function: name, address, size, final STATUS,
and the diff summary line.
