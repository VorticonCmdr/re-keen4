/*=========================================================================
 * K4_MOD06 F_A4CF draft (@0xA4CF, 315B) -- ceiling clip (mirror of ClipToWalls).
 * LOGIC-COMPLETE via the map-scan _seg recipe (see F_A888, memory
 * map-scan-farptr-blocker). 317/315, aligned to the final tie-break only.
 *
 * INT-PROMOTE TECHNIQUE (new, now matches the image): reusing the SAME `tileval`
 * variable for both floor reads makes bc31 int-promote the byte (mov al; mov
 * ah,0) AND elide the dead store of the first (discarded) read -- exactly the
 * image. A plain `if(byteval)` byte-tests; a distinct temp spills. Reuse is key.
 *
 * Remaining residual (do NOT re-grind): the long-lived `tileval` lands in a
 * register here but in [bp-8] in the image, while `d` takes DI -- a bc31
 * register/stack tie-break between two overlapping live ranges. Everything else
 * (construction, up/down split, 0x2dde/0x1716 wall checks two rows down, 0x227a
 * ceiling read one row up, slope lookup, F_05 snap) matches.
 *
 * Moving up (ob->_0e): reject if the wall tables are set one/two rows below;
 * else read the ceiling tile one row up, and if it is a slope (0x227a nonzero)
 * snap the object down onto it (F_05) when within reach (g_c989 clamp).
 *=======================================================================*/
#include <dos.h>
typedef unsigned char byte;
typedef unsigned word;
typedef struct {
	word _00[7]; int _0e; word _10[10]; word _24; word _26; word _28; word _2a;
	word _2c; word _2e; word _30; word _32; word _34; word _36; word _38;
	int _3a;
} objtype;
extern unsigned _seg *g_a86b;	/* map plane (id: mapsegs) */
extern byte     _seg *g_c923;	/* collision tables (id: tinf) */
extern word g_a866;		/* map width */
extern word g_rowoff[];		/* row byte-offset table */
extern int  g_slope[];		/* slope-height table @DGROUP 0x79c */
extern int  g_c989;
extern void F_05(objtype *ob, int d);	/* same-module 0x05 (vertical move) */

void F_A4CF(objtype *ob)
{
	unsigned far *mapptr;
	int index;
	unsigned tileval;
	int slope, d;

	mapptr = (unsigned far *)g_a86b + (g_rowoff[ob->_2e + 1] >> 1);
	if (ob->_0e == 1)
	{
		index = 0;
		mapptr += ob->_30;
		if (g_c923[*(mapptr + g_a866) + 0x2dde]) return;
		if (g_c923[*(mapptr + 2 * g_a866) + 0x2dde]) return;
	}
	else
	{
		index = 0xf;
		mapptr += ob->_2c;
		if (g_c923[*(mapptr + g_a866) + 0x1716]) return;
		if (g_c923[*(mapptr + 2 * g_a866) + 0x1716]) return;
	}
	tileval = g_c923[*mapptr + 0x227a];
	if (tileval) return;
	mapptr -= g_a866;
	tileval = g_c923[*mapptr + 0x227a];
	if (tileval == 0) return;
	slope = g_slope[((tileval & 7) << 4) + index];
	d = ((ob->_2e + 1) << 8) - slope - ob->_24;
	if (d < 0) return;
	if (-g_c989 < d) return;
	ob->_3a = tileval;
	F_05(ob, d);
}
