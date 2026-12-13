/*=========================================================================
 * K4_MOD06 F_B0D0 draft -- 4-direction object/object collision push-out
 * (@0xB0D0, 334B).  Byte-exact in isolation under bc31 EXCEPT:
 *   (a) link-time: 4 same-module calls (F_AE79 x3, RemoveObj) -> near, and the
 *       g_c9a3/g_c9a5/g_a858/g_7af0 global relocations;
 *   (b) ONE 6-byte dead/duplicate epilogue the image emits between the down
 *       block and the up block (bcc routes the `_3a!=0` return to the shared
 *       final epilogue via cross-jump and leaves a now-unreachable retf copy).
 *       This is the known duplicate-epilogue idiom -- same family as the
 *       unsolved RenderMaskedRow blocker [[switch-break-dead-return]]; not yet
 *       reproducible from source. Size accounts exactly:
 *       image(334) = mine(332) - 4 calls + 6 dead-epilogue bytes.
 *
 * Right/left push use the horizontal overlap (d1/d2) vs dx, set g_c9a5 and a
 * clip flag (_38/_3c), call F_AE79, fire the cross-module reaction mod7:13E9
 * (NO args) when flag && the opposite clip flag. Down/up push use the vertical
 * overlap (d3/d4) vs dy: down records the rider (g_7af0=hit) when ob is the
 * player, sets g_c9a3, F_AE79, and flags _36=0x19; up sets g_c9a3, RemoveObj,
 * flags _3a=0x19.
 *=======================================================================*/
#include <dos.h>
typedef unsigned char byte;
typedef unsigned word;
typedef struct {
	word _00[9]; int _12; int _14; word _16; word _18[4]; int _22; int _24;
	int _26; int _28; word _2a[5]; int _36; int _38; int _3a; int _3c;
} objtype;
extern word g_c9a3, g_c9a5;
extern objtype *g_a858;		/* player obj ptr */
extern objtype *g_7af0;		/* rider / platform link */
extern void F_AE79(objtype *ob);		/* same-module 0xAE79 */
extern void RemoveObj(objtype *ob);		/* same-module 0xA9D5 */
extern void far F_0713E9(void);			/* cross-module mod7:13E9, no args */

void F_B0D0(objtype *ob, objtype *hit, int flag)
{
	int dx, dy, d1, d2, d3, d4;

	dx = hit->_12 - ob->_12;
	g_c9a5 = g_c9a3 = 0;
	d1 = hit->_26 - ob->_22;
	d2 = ob->_26 - hit->_22;
	if (d1 > 0 && dx + 1 >= d1)
	{
		g_c9a5 = d1;
		ob->_16 = 0;
		F_AE79(ob);
		if (flag != 0 && ob->_3c != 0) F_0713E9();
		ob->_38 = 1;
		return;
	}
	if (d2 > 0 && -dx + 1 >= d2)
	{
		g_c9a5 = -d2;
		ob->_16 = 0;
		F_AE79(ob);
		if (flag != 0 && ob->_38 != 0) F_0713E9();
		ob->_3c = 1;
		return;
	}
	dy = ob->_14 - hit->_14;
	d3 = hit->_28 - ob->_24;
	d4 = ob->_28 - hit->_24;
	if (d4 >= 0 && d4 <= dy)
	{
		if (ob == g_a858) g_7af0 = hit;
		g_c9a3 = -d4;
		F_AE79(ob);
		if (flag != 0 && ob->_3a != 0) F_0713E9();
		if (ob->_3a != 0) return;
		ob->_36 = 0x19;
		return;
	}
	if (d3 >= 0 && d3 <= dy)
	{
		g_c9a3 = d3;
		RemoveObj(ob);
		if (flag != 0 && ob->_36 != 0) F_0713E9();
		ob->_3a = 0x19;
	}
}
