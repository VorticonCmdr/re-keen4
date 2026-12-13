/*=========================================================================
 * K4_MOD06 F_A60A draft (@0xA60A, 399B) -- two-loop floor+ceiling edge clip
 * (ClipToEnds equivalent). LOGIC-COMPLETE via the map-scan _seg recipe.
 * 402/399, aligned algorithm; residuals are bc31 codegen-polish only:
 *   - reloc folding: image folds the `-1`/`+1` and the g_rowoff/g_slope base
 *     into the memory displacement ([bx-0x365b], [bx+0x79c]); bc31 here adds the
 *     base into bx first, leaving a bare [bx-2]/[bx].
 *   - slope index: image emits (tile&7)<<5 + index<<1 (cl=5); bc31 here does
 *     <<4 then combines with index before the word-scale (cl=4).
 *   - the known tileval/d register-vs-stack tie-break (see memory).
 * Algorithm (both scans) matches: abs()-clamped limits, per-row tile reads,
 * slope lookup, F_05 snap. First loop (floor, 0xbb2) scans down from g_c999-1
 * to ob->_32 and returns on the first hit; second loop (ceiling, 0x227a) scans
 * up from g_c99d+1 past ob->_2e, snapping each hit within the g_c9a3+/-0x100 band.
 *=======================================================================*/
#include <dos.h>
#include <stdlib.h>
typedef unsigned char byte;
typedef unsigned word;
typedef struct {
	word _00[7]; int _0e; word _10[7]; word _24; word _262; word _28;
	word _2a; word _2c; word _2e; word _30; word _32; word _34; int _36;
	word _383; int _3a;
} objtype;
extern unsigned _seg *g_a86b;
extern byte     _seg *g_c923;
extern word g_a866;
extern word g_rowoff[];
extern int  g_slope[];
extern int  g_c983, g_c985, g_c989, g_c999, g_c99d, g_c9a3;
extern void F_05(objtype *ob, int d);

void F_A60A(objtype *ob)
{
	unsigned far *mapptr;
	unsigned tileval;
	int counter, slope, temp, limit, index, d;

	index = (ob->_2a & 0xf0) >> 4;
	limit = -abs(g_c983) - g_c985 - 0x10;
	mapptr = (unsigned far *)g_a86b + (g_rowoff[g_c999 - 1] >> 1) + ob->_34;
	for (counter = g_c999 - 1; ob->_32 >= counter; counter++, mapptr += g_a866)
	{
		tileval = g_c923[*mapptr + 0xbb2];
		if (tileval == 0) continue;
		slope = g_slope[((tileval & 7) << 4) + index];
		d = ((counter + 1) << 8) + slope - 1 - ob->_28;
		if (d >= 0) continue;
		if (d < limit) continue;
		ob->_36 = tileval;
		F_05(ob, d);
		return;
	}
	limit = abs(g_c983) - g_c989 + 0x10;
	mapptr = (unsigned far *)g_a86b + (g_rowoff[g_c99d + 1] >> 1) + ob->_34;
	for (counter = g_c99d + 1; ob->_2e > counter; counter--, mapptr -= g_a866)
	{
		tileval = g_c923[*mapptr + 0x227a];
		if (tileval == 0) continue;
		slope = g_slope[((tileval & 7) << 4) + index];
		d = ((counter + 1) << 8) - slope - ob->_24;
		if (d <= 0) continue;
		if (d > limit) continue;
		temp = g_c9a3 + d;
		if (temp >= 0x100) continue;
		if (temp <= 0xff00) continue;
		ob->_3a = tileval;
		F_05(ob, d);
	}
}
