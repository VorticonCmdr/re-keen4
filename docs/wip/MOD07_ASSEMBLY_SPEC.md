# K4_MOD07 assembly spec — merge 43 verified drafts into src/K4_MOD07.C

All 43 functions are individually BYTE-EXACT (byte-accurate fdiff) against
`#include "k4_m7.h"`, except the 3 jump-table functions (F_D219, F_D3A2, F_D659)
whose only diffs are the data jump-table words (resolve at final link). Goal:
one compilable `src/K4_MOD07.C` that reproduces image 0xBD7E..0xDE5B.

## Module base
Module 7 _TEXT starts at linear 0xBD70. A near-call `call 0xNNN` targets linear
`0xBD70+0xNNN`.

## Function image order (43) — section headers use these real names
BD7E BDC2 BEA7 BFA4 BFBC BFD5 C105 C1CC C20A C252 C39C C548 C5B2 C629 C7A4 C8CB
CA39 CA65 CB9D CC43 CCF9 CD8C CE41 CE50 CF05 D0BA D0D9 D104 D10F D129 D159 D219
D3A2 D43D D4E5 D5AF D659 D7EB D812 D8CB D9B0 DCE9 DDD9

## Same-module near-call targets (rename every stub/alias to the real name)
0x52→F_BDC2  0x137→F_BEA7  0x265→F_BFD5  0x62c→F_C39C  0xe2d→F_CB9D
0x101c→F_CD8C  0x13e9→F_D159  0x1775→F_D4E5  0x183f→F_D5AF
Generic stub aliases already matched to targets by disasm:
- F_C20A `Callee` → F_BFD5 ;  F_C548 `Callee` → F_BEA7
- F_52→F_BDC2  F_137→F_BEA7  F_265→F_BFD5  F_62c→F_C39C  F_13E9→F_D159
All same-module callees are defined in the merged file, so remove every stub
`{...}` body and let the real definition serve. Put a forward prototype for all
43 at the top (so forward calls like F_C8CB→F_CD8C resolve).

## Cross-module far-call targets (one K&R `extern ... far NAME();` each)
Canonical name = `M<mod>_<OFF>`. Map every draft alias to these by the call's
resolved target (NOT by the draft's guessed name):
mod1:0223=M1_0223  mod4:1897=M4_1897  mod4:1E03=M4_1E03  mod4:1E7D=M4_1E7D
mod4:1EE4=M4_1EE4  mod6:06A5=M6_06A5  mod6:0B49=M6_0B49  mod6:0D33=M6_0D33
mod6:0DA0=M6_0DA0  mod6:118C=M6_118C  mod6:120A=M6_120A  mod6:1260=M6_1260
mod6:1296=M6_1296  mod6:1315=M6_1315  mod6:1394=M6_1394  mod6:13FE=M6_13FE
mod6:158F=M6_158F  mod8:0C78=M8_0C78  mod9:0647=M9_0647  mod9:07DB=M9_07DB
mod10:0212=M10_0212  mod14:08B6=M14_08B6  mod16:0D44=M16_0D44
mod16:0F13=M16_0F13  mod16:1629=M16_1629  mod18:09E5=M18_09E5  mod21:0038=M21_0038
Known draft aliases: Snd/F_09e5/F_09E5/F_9E5/F_18_09e5/F_18_9e5/SD_9E5→M18_09E5;
F_0F13/F_16_0f13/F_16_f13→M16_0F13; F_1629/F_16_1629→M16_1629;
Ext1/F_120a/F_120A/F_6_120a→M6_120A; Ext2→M4_1897; F_B4BC→M6_118C;
F_6_118c→M6_118C; F_6_1315/F_1315→M6_1315; F_6_1260→M6_1260; F_1296→M6_1296;
F_C78→M8_0C78; F_1394→M6_1394; F_13fe→M6_13FE; F_158f→M6_158F.
Use K&R (empty-paren) prototypes `extern void far M6_118C();` so each call site's
own argument expressions drive the push bytes (this preserved per-draft exactness
regardless of the draft's guessed parameter list). Medium model makes an
undecorated extern FAR, matching the image's `lcall`.

## Extra data globals not in k4_m7.h (collect from drafts; declare once)
g_13dc, g_140c, g_13f4, g_13d4, g_7ae2 (F_D219/F_D4E5 tables), g_98c, g_98e,
g_11a2 (F_D8CB), and the F_C252 `other`-typed g_7af0 (keep its local `other`
typedef or cast). g_13be and g_13d0 are indexed as arrays via `(&g)[i]` — keep
those body forms, or declare as `[]` in k4_m7.h (do NOT change types already
relied upon). g_1424 is passed as `&g_1424`.

## Verify
Compile whole file: `tools/dos.sh -d src "bcc -c -mm -G -O -Z -f- -IC:\WORK\TC\BC31\INCLUDE -I..\SRC -o..\BUILD\K4MOD07.OBJ K4MOD07.C > O.TXT"`
(use an 8.3 OBJ name like K4MOD07.OBJ — long names silently fail under DOS).
Then diff every function with `tools/fdiff.py build/K4MOD07.OBJ F_<ADDR> 0xSTART 0xEND`.
Target: all 43 BYTE-EXACT-MODULO-LINK except D219/D3A2/D659 (jump-table only).
The byte-accurate fdiff is authoritative — do not trust a normalized compare.
