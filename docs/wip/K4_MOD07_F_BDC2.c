/*=========================================================================
 * K4_MOD07 F_BDC2 draft (@0xBDC2, 229B) -- timed map-tile trigger check.
 * BYTE-EXACT modulo link resolution (229/229, aligned, 0 non-reloc diffs;
 * all 38 flagged bytes are DGROUP relocations confirmed via the OMF mask).
 *
 * Returns 1 and arms the object if enough time has elapsed AND the tile under
 * it (offset by facing g_a852 / column) carries collision class 1 in the
 * INTILE table (g_c923[*map + 0x44a6] & 0x7f == 1); else returns 0.
 *
 * THREE reusable techniques, all confirmed here:
 *  1. long TimeCount compare: g_a5ca (TimeCount) vs g_cb39 (threshold), both
 *     `long`; bc31 emits the hi/lo cmp+sbb sequence. `g_a5ca - g_cb39 < 0x13`.
 *  2. FAR-POINTER-TO-LOCAL construction must be INDEX-FIRST: a stored (not
 *     immediately-dereferenced) map pointer needs
 *       MK_FP(g_a86b, (rowoff >> 1) << 1)
 *     which emits offset-into-AX-first then seg-into-DX, matching the image.
 *     The seg-first form `(unsigned far *)g_a86b + (rowoff>>1)` (correct for an
 *     immediate deref, as in F_A888) here emits a stray `xor dx,dx`/wrong reg.
 *     See memory far-read-load-order.
 *  3. COLLISION CHECK must be written success-positive:
 *       if ((tile & 0x7f) == 1) { <arm>; return 1; } return 0;
 *     so bc31 falls through to success and routes both return-0 sites to one
 *     shared epilogue at the end (image: `jne <end>`); the negated
 *     `if (... != 1) return 0;` inverts the branch and splits the epilogue.
 *=======================================================================*/
#include "k4_m7.h"
int F_BDC2(objtype *ob)
{
	unsigned far *mapptr;

	if (g_a5ca < g_cb39)
		g_cb39 = 0;
	else if (g_a5ca - g_cb39 < 0x13)
		return 0;

	if (g_a852 == -1)
		mapptr = (unsigned far *)MK_FP(g_a86b, (g_rowoff[(ob->_24 + 0x60) >> 8] >> 1) << 1);
	else
		mapptr = (unsigned far *)MK_FP(g_a86b, (g_rowoff[(unsigned)ob->_32 + 1] >> 1) << 1);
	mapptr += ob->_34;

	if ((g_c923[*mapptr + 0x44a6] & 0x7f) == 1) {
		ob->_0a = ((ob->_34 - 1) << 8) + 0x80;
		g_c9a5 = 0;
		g_c9a3 = g_a852 << 5;
		ob->_06 = 0;
		ob->_1c = (statetype *)0xef0;
		return 1;
	}
	return 0;
}
