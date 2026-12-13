/*=========================================================================
 * K4_MOD07 F_BEA7 draft (@0xBEA7, 253B) -- tile-interaction dispatcher.
 * BYTE-EXACT modulo link resolution (253/253, aligned, 0 non-reloc diffs;
 * 9 flagged bytes are g_a86b/g_c923/g_c63f/g_c653 relocations).
 *
 * Reads the INTILE class of the tile under the object (g_c923[*map+0x44a6]).
 * Classes 5/6/0xf -> snap to a -0x40 target; classes 2/0x20 -> read the tile
 * to the LEFT too, snap to a +0x60 target (minus 0x100 if that neighbor is
 * also 2/0x20); else return 0. On a snap, either park at a de2/e5a state (when
 * already aligned) or walk toward the target with an e3c state and arm g_c63f.
 *
 * Techniques (all now confirmed reusable across module 7):
 *  - IMMEDIATE-deref far read (not stored): inline the whole expression
 *      g_c923[*((unsigned far *)MK_FP(g_a86b,(rowoff>>1)<<1) + ob->_34) + 0x44a6]
 *    (a named `unsigned far *` local would spill to [bp] -- image derefs live).
 *    The `- 1` on the left-neighbor read rides as pointer arithmetic (es:[bx-2]).
 *  - TWO reads -> TWO distinct locals (tile, tile2) so both spill to memory
 *    ([bp-2],[bp-4]) and `target` keeps the DX register; reusing one variable
 *    collapses to one local and swaps which value lives in DX.
 *  - INVERT the equality: write `if (ob->_0a != target) {walk} else {park}`,
 *    not `== {park} else {walk}`, so bc31 makes the walk body fall through and
 *    `je` to the park body -- matching the image's branch layout.
 *=======================================================================*/
#include <dos.h>
typedef unsigned char byte;
typedef unsigned word;
typedef struct {
	word p0[5]; word _0a; word pc[8]; word _1c; word p1e[1]; word _20;
	word p22[6]; word _2e; word p30[2]; word _34; word p36[4]; word _3e;
} objtype;
extern unsigned     g_a86b;		/* map-plane segment */
extern byte     _seg *g_c923;		/* collision tables (id: tinf) */
extern word g_rowoff[];			/* row byte-offset table */
extern int  g_c63f, g_c653;		/* interaction flags/state */

int F_BEA7(objtype *ob)
{
	int tile, tile2, target;

	tile = g_c923[*((unsigned far *)MK_FP(g_a86b, (g_rowoff[ob->_2e] >> 1) << 1) + ob->_34) + 0x44a6];
	if (tile == 5 || tile == 6 || tile == 0xf) {
		target = (ob->_34 << 8) - 0x40;
		if (ob->_0a != target) {
			ob->_3e = target;
			ob->_1c = 0xe3c;
		} else
			ob->_1c = 0xde2;
		g_c63f = 1;
		return 1;
	}
	if (tile == 2 || tile == 0x20) {
		target = (ob->_34 << 8) + 0x60;
		tile2 = g_c923[*((unsigned far *)MK_FP(g_a86b, (g_rowoff[ob->_2e] >> 1) << 1) + ob->_34 - 1) + 0x44a6];
		if (tile2 == 2 || tile2 == 0x20)
			target -= 0x100;
		if (ob->_0a != target) {
			ob->_3e = target;
			ob->_1c = 0xe3c;
		} else {
			g_c653 = 0x6e;
			ob->_1c = 0xe5a;
			ob->_20 = 0;
		}
		g_c63f = 1;
		return 1;
	}
	return 0;
}
