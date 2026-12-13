/*=========================================================================
 * K4_MOD06 ClipToWalls draft (@0xA385, 329B). LOGIC-COMPLETE.
 * Uses the cracked map-scan recipe (Borland `_seg` pointers; see F_A888 and
 * memory map-scan-farptr-blocker). Construction, direction split, wall checks,
 * floor read and F_05/F_2D snap all match the image. Two residual bcc codegen
 * nuances remain (do NOT re-investigate from scratch -- these are the known tail):
 *   1. The two floor bb2 reads int-promote in the image (mov al; mov ah,0;
 *      or ax,ax) with the FIRST value discarded (no store). A named temp makes
 *      bcc spill it; a plain `if(byteval)` byte-tests. Need the int read kept
 *      in-register, dead after the test -- not yet reproduced.
 *   2. Frame slot order: image has slope@[bp-8], index@[bp-0xa]; bc31 here keeps
 *      slope in a register and moves index up to [bp-8]. A register-pressure /
 *      extra-variable adjustment (id declares spare `unsigned tile,info,wall`)
 *      likely forces slope to spill.
 *
 * Moving down/up (ob->_0e): pick the leading tile row, reject if the wall tables
 * (0x2dde down / 0x1716 up) are set at the row-above or current tile; else read
 * the floor tile one row below, and if it is a slope floor (bb2==1) look up the
 * slope height (g_slope[(tile&7)<<4 + index]) and snap the object onto it with
 * F_05 (vertical) + F_2D (horizontal) when within reach.
 *=======================================================================*/
#include <dos.h>
typedef unsigned char byte;
typedef unsigned word;
typedef struct {
	word _00[7]; int _0e; word _10[8]; word _20; word _22; word _24; word _26; word _28;
	word _2a; word _2c; word _2e; word _30; word _32; word _34; int _36;
} objtype;
extern unsigned _seg *g_a86b;	/* map plane (id: mapsegs) */
extern byte     _seg *g_c923;	/* collision tables (id: tinf) */
extern word g_a866;		/* map width */
extern word g_rowoff[];		/* row byte-offset table (id: mapbwidthtable) */
extern int  g_slope[][16];		/* slope-height table @DGROUP 0x79c */
extern int  g_c985;
extern void F_05(objtype *ob, int d);	/* same-module 0x05 (vertical move) */
extern void F_2D(objtype *ob, int d);	/* same-module 0x2d (horizontal move) */

void ClipToWalls(objtype *ob)
{
	unsigned far *mapptr;
	int d;
	unsigned floortile;
	int slope, index, move;

	mapptr = (unsigned far *)g_a86b + (g_rowoff[ob->_32 - 1] >> 1);
	if (ob->_0e == 1)
	{
		index = 0;
		mapptr += ob->_30;
		move = ob->_26 - ob->_2a;
		if (g_c923[*(mapptr - g_a866) + 0x2dde]) return;
		if (g_c923[*mapptr + 0x2dde]) return;
	}
	else
	{
		index = 0xf;
		mapptr += ob->_2c;
		move = ob->_22 - ob->_2a;
		if (g_c923[*(mapptr - g_a866) + 0x1716]) return;
		if (g_c923[*mapptr + 0x1716]) return;
	}
	if (!!g_c923[*mapptr + 0xbb2]) return;
	mapptr += g_a866;
	if ((floortile = g_c923[*mapptr + 0xbb2]) != 1) return;
	slope = g_slope[floortile & 7][index];
	d = (ob->_32 << 8) + slope - 1 - ob->_28;
	if (d > 0) return;
	if (-g_c985 > d) return;
	ob->_36 = floortile;
	F_05(ob, d);
	F_2D(ob, move);
}
