# ID_US_2.C definitive per-function audit (lead, this session)

Method: build an all-public copy (`sed 's/^static //'`), fdiff every function at its
TRUE image start (push-bp starts are absolute/reliable; register-prologue functions
found by retf-scan). bc31 flags `-c -mm -G -O -Z -f-`. Module base 0x1ADAB.

## BYTE-EXACT (verified, ~44/54)
- 0–17 (SetupStack..HandleError): all byte-exact. ConfirmComm(11) carries a 1-byte
  switch jump-table pad (nr=6, treat as byte-exact-modulo-link).
- 19–31 (CKSetKey, KeySCustom[jumptab], KeyCustom, CJDraw, CJGet, ConfigJoystick,
  Joy1/Joy2Custom, CJButtons, CJGetButton, CJGamepad, DrawFileIcon, DoLoadGame).
- 34–47 (SaveCustom, DrawPongScore, PongCustom[1B pad], ClearFlags, FindPushedItem,
  SelectItem, PushItem, NextItem, PrevItem, SetupCard, DownLevel, UpLevel,
  DoItem[1B pad]).
- 36 USL_PlayPong: FIXED byte-exact this session (commit 852bf07), 1151/1151.

## GENUINELY WRONG — need Keen-4 reconstruction (Catacomb sibling diverges)
| idx | func | image range | diff |
|----|------|-------------|------|
| 18 | USL_ConfigCustom | 1B7B0..1B834 (132) | src=164B; src does a struct `rep movsw` copy, image measures a far-string name (0x4c07) via `[0x43bc]` and positions it. 57+ nr. |
| 33 | USL_DoSaveGame | 1C474..1C64A (470) | 168 nr. Register prologue (no push bp). Keen-4 SaveGame layout. |
| 48 | USL_SetControlValues | 1D003..1D0F3 (240) | src OBJ 191; ~57 nr. |
| 49 | USL_SetUpCtlPanel | 1D0F3..1D1C4 (209) | to reconstruct. |
| 50 | USL_HandleComm | 1D1C4..1D279 (switch, many retf) | to reconstruct. |
| 51 | USL_GetControlValues | within 1D1C4..1D279 region | register prologue. |
| 52 | USL_TearDownCtlPanel | 1D279..1D320 (167) | to reconstruct. |
| 53 | US_ControlPanel | 1D320..1D52E (526) | 71 nr. src is the sibling inline-menu loop; Keen-4 version differs in 71 bytes (same overall shape: IN_ClearKeysDown guard, SetUpCtlPanel/DrawCtlPanel, flash/switch loop cases 0x48/0x50/0x1c/1/0x3b). |

## TO CONFIRM
- 32 USL_LoadCustom [1C325..1C474]: total=0 but OBJ 347 vs image 335 (12B). Likely a
  switch jump-table size artifact; confirm the extra bytes are the reloc-flagged table.

## Boundaries note
Register-prologue functions (no `push bp`): DoSaveGame@1C474, plus one in the
HandleComm/GetControlValues block (retf cluster 1D1D8..1D20E = a switch jump-table).
The push-bp heuristic finds 52 of 54 starts.
