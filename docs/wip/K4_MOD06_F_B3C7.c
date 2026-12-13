/*=========================================================================
 * K4_MOD06 F_B3C7 draft -- object think / state-advance driver (@0xB3C7, 245B).
 * BYTE-EXACT (instruction-aligned) in isolation under bc31; the only residuals
 * are link-time: 5 same-module call forms (F_EEE x3, F_936, RemoveObj -> near)
 * and the g_c9a3/g_c9a5/g_a5ce global relocations. Verified with an
 * instruction-aligned diff that resyncs across the 9a-vs-0e/e8 call boundary.
 *
 * Zeroes the move accumulators + _12/_14 (chained store shares xor ax,ax:
 * ob->_12 = ob->_14 = g_c9a5 = g_c9a3 = 0), saves the shape, then runs the
 * state timer loop via F_EEE (re-reading ob->_1c in case a think swapped the
 * state, resetting ob->_1a when it did). If the state chain ran out (st==0) it
 * tail-calls mod4:1E7D. Otherwise it sets the facing shape, clamps -1->0, and
 * if anything changed (moved, shape changed, or special think 0x19) dispatches:
 * contact think (_06==2) -> F_936, else RemoveObj.
 *
 * Frame: tc[bp-2], shape[bp-4] (declare tc first -> [bp-2]).
 *=======================================================================*/
#include <dos.h>
typedef unsigned char byte;
typedef unsigned word;
typedef struct { int _00; int _02; word _04; int _06; word _08; int _0a; } statetype;
typedef struct {
	word _00[3]; int _06; word _08; word _0a[2]; int _e; word _10; word _12;
	word _14; word _16[2]; word _1a; statetype *_1c; int _1e; word _20[11]; int _36;
} objtype;
extern word g_c9a3, g_c9a5, g_a5ce;
extern int  F_EEE(objtype *ob, int n);		/* same-module 0xEEE */
extern void F_936(objtype *ob);			/* same-module 0x936 */
extern void RemoveObj(objtype *ob);		/* same-module 0x6a5 */
extern void far F_041E7D(objtype *ob);		/* cross-module mod4:1E7D */

void F_B3C7(objtype *ob)
{
	int tc;
	int shape;
	statetype *st;

	ob->_12 = ob->_14 = g_c9a5 = g_c9a3 = 0;
	shape = ob->_1e;
	st = ob->_1c;
	tc = F_EEE(ob, g_a5ce);
	if (ob->_1c != st) { ob->_1a = 0; st = ob->_1c; }
	while (tc != 0)
	{
		if (st->_06 == 0 && st->_0a <= tc)
			tc = F_EEE(ob, st->_0a - 1);
		else
			tc = F_EEE(ob, tc);
		if (ob->_1c != st) { ob->_1a = 0; st = ob->_1c; }
	}
	if (st == 0) { F_041E7D(ob); return; }
	if (st->_02 != 0)
	{
		if (ob->_e > 0) ob->_1e = st->_02;
		else ob->_1e = st->_00;
	}
	if (ob->_1e == -1) ob->_1e = 0;
	if (g_c9a5 != 0 || g_c9a3 != 0 || ob->_1e != shape || ob->_36 == 0x19)
	{
		if (ob->_06 == 2) F_936(ob);
		else RemoveObj(ob);
	}
}
