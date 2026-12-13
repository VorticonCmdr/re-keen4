/*=========================================================================
 * K4_MOD07 F_BFA4 (@0xBFA4, 24B) + F_BFBC (@0xBFBC, 25B) -- a near-identical
 * pair of SD-sound triggers. BOTH BYTE-EXACT (24/24, 25/25, aligned, 0 diffs).
 *
 * Each calls the ID_SD routine at mod18:09E5 with a constant (0 vs 1), then
 * has a DEAD `ob++`. Because `ob` is a register variable (SI), bc31 keeps the
 * increment (add si,0x4c = sizeof(objtype)) even though SI is immediately
 * restored by the epilogue pop -- a faithfully-reproduced dead store, same
 * class as the reproduce-shipped-bugs rule. objtype must be exactly 0x4c bytes
 * for the increment to emit `add si,0x4c`. F_BFBC is 1 byte longer only because
 * `mov ax,1` (constant 1) is 3 bytes vs `xor ax,ax` (constant 0) at 2.
 *=======================================================================*/
#include <dos.h>
typedef unsigned char byte;
typedef unsigned word;
typedef struct { word f[38]; } objtype;	/* 0x4c bytes */
extern void far SD_9E5(int n);			/* ID_SD routine @ mod18:09E5 */

void F_BFA4(objtype *ob) { SD_9E5(0); ob++; }
void F_BFBC(objtype *ob) { SD_9E5(1); ob++; }
