# K4_MOD02 completion spec — append the 12 remaining functions to src/K4_MOD02.C

src/K4_MOD02.C currently holds the first 10 functions (0x4461..0x516B, incl.
DissolveScreen) under `#include "ID_HEADS.H"` + its own `extern` block. objdiff
measures 8/10 matching (the 2 misses are the hard RenderMaskedRow dup-epilogue
keystone and one scaler-adjacent function). The 12 remaining functions exist as
byte-exact(-ish) standalone drafts in docs/wip/K4_MOD02_<NAME>.c and must be
adapted to this file's environment and appended IN IMAGE ORDER.

## Remaining functions, image ranges, draft
| addr  | end   | name               | notes |
|-------|-------|--------------------|-------|
| 542C  | 57CB  | SetupGameLevel     | |
| 57CB  | 5839  | MakeAndMaskTable   | byte-exact |
| 5839  | 5A53  | BuildCompScalers   | compiled-scaler emitter; may stay logic-complete |
| 5A53  | 5AD3  | RemapStringToTiles | byte-exact |
| 5AD3  | 5BBE  | BuildStoryPage     | byte-exact |
| 5BBE  | 5D01  | ScalerDriver       | indirect scaler invoker; may stay logic-complete |
| 5D01  | 5E13  | PlayEndSequence    | |
| 5E13  | 5E7A  | Func5E13           | |
| 5E7A  | 5F59  | LoadLevelChunk     | |
| 5F59  | 6044  | DrawHighScores     | byte-exact |
| 6044  | 6195  | InsertHighScore    | |
| 6195  | 61B6  | LoadWorldMap       | |

## Environment / naming conventions (match the existing file)
- Cross-module far calls use `mod<N>_<off>` names, e.g. `mod13_10F9`, `mod23_07DE`.
  Declare each as `extern <ret> mod<N>_<OFF>(args);` (medium model => far).
  Reuse the ones already declared at the top of K4_MOD02.C.
- mod 0 targets (0:0613 long-divide, 0:06E2 long-shift, 0:3086) are the Borland
  runtime helpers the compiler EMITS for long arithmetic — NOT explicit calls,
  declare nothing; write the C long-math and bcc emits them.
- Globals: `g_<addr>` with the right type; many already declared. Add any missing
  as `extern`. Do not duplicate.
- Structs: use ID_HEADS.H's objtype/statetype (NOT a private copy). pictype is
  already defined locally.

## Cross-module targets used by the 12 funcs (for the extern block)
mod3:0063 mod3:0593 mod4:2084 mod4:20B9 mod4:21B8 mod5:09A5
mod13:10F9 mod13:14FC mod13:1575 mod14:08B6 mod14:0D8F mod14:0DAF mod14:0EED
mod14:0F51 mod14:0FA0 mod15:071B mod15:0990 mod15:0A5B mod15:0ADE
mod16:0132 mod16:131B mod16:1C51 mod19:0CED mod19:0EB1 mod19:11DB mod20:2580
mod22:0152 mod22:02DD mod22:030D mod22:035C mod22:0576 mod22:0641 mod22:0982
mod22:0AA4 mod23:0499 mod23:07DE

## Verify
Build the whole file (`bcc -c -mm -G -O -Z -f- -IC:\WORK\TC\BC31\INCLUDE -I..\SRC
-o..\BUILD\K4_MOD02.OBJ K4_MOD02.C`, 8.3 OBJ name) then
`tools/progress.py` (objdiff --resync) — objdiff byte-compares, so its match count
is authoritative. Also spot-check each new function with the byte-accurate
tools/fdiff.py against its image range.
