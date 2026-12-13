/*=========================================================================
 * K4_MOD06 F_A9D5 draft -- apply clamped move + wall clip + reactions
 * (@0xA9D5, 657B).  BYTE-EXACT instruction-aligned in isolation under bc31;
 * residuals are link-time only (4 same-module calls F_2DA/F_55/F_19F/F_469 ->
 * near, and all global relocations).  This is the central move-clip the other
 * module-6 functions call (the "RemoveObj" label elsewhere is a nearby-string
 * artifact; this function MOVES+clips, it does not remove from a list).
 *
 * If on a solid state (statep->_08) and not already squished (_36!=0x19), derive
 * the vertical push g_c9a3 from |g_c9a5|+0x10 and mark wasclamped. Clamp the move
 * accumulators (g_c9a5 to [-239,239], g_c9a3 to [-239,255] -- SIGNED, so the
 * delta scratch globals g_c983..g_c98b are int, not word), apply to _0a/_0c,
 * rebuild hitbox (F_AE79 idioms), clear the clip flags (_36=_38=_3a=_3c=0). If
 * contact (_06): record rect deltas, F_2DA, and for the player (==g_a858,
 * g_c9a1==0) fire floor/ceiling reactions F_55 (_36==0 && dbottom>0) / F_19F
 * (_3a==0 && dleft<0), then F_469. If the move was clamped and nothing squished,
 * revert to a horizontal-only slide (restore y, x=oldx+g_c9a5) and rebuild the
 * hitbox again. Finally advance the _12/_14 trackers.
 *=======================================================================*/
#include <dos.h>
typedef unsigned char byte;
typedef unsigned word;
typedef struct { word _00[4]; int _08; } statetype;
typedef struct { word _pad[4]; int _08; int _0a; int _0c; int _0e; } spritetab;
typedef struct {
	word _00[2]; word _04; word _06; word _08; word _0a; word _0c; word _0e[2];
	int _12; int _14; word _16[3]; statetype *_1c; int _1e; word _20; word _22;
	word _24; word _26; word _28; word _2a; word _2c; word _2e; word _30; word _32;
	word _34; word _36; word _38; word _3a; word _3c;
} objtype;
extern int g_c9a3, g_c9a5;
extern word g_c9a1, g_c7d7;
extern objtype *g_a858;		/* player obj ptr */
extern int  g_c983,g_c985,g_c987,g_c989,g_c98b;		/* signed rect deltas */
extern word g_c98d,g_c98f,g_c991,g_c993,g_c995,g_c997,g_c999,g_c99b,g_c99d,g_c99f;
extern void F_2DA(objtype *ob);		/* same-module 0x2da */
extern void F_55(objtype *ob);		/* same-module 0x55  */
extern void F_19F(objtype *ob);		/* same-module 0x19f */
extern void F_469(objtype *ob);		/* same-module 0x469 */

void F_A9D5(objtype *ob)
{
	int oldx, oldy;
	spritetab far *bb;
	int wasclamped;

	oldx = ob->_0a;
	oldy = ob->_0c;
	wasclamped = 0;
	if (ob->_1c->_08 != 0)
	{
		if (ob->_36 == 0x19)
			g_c9a3 = 0x91;
		else
		{
			if (g_c9a5 > 0)
				g_c9a3 = g_c9a5 + 0x10;
			else
				g_c9a3 = -g_c9a5 + 0x10;
			wasclamped = 1;
		}
	}
	if (g_c9a5 > 0xef)
		g_c9a5 = 0xef;
	else if (g_c9a5 < -239)
		g_c9a5 = -239;
	if (g_c9a3 > 0xff)
		g_c9a3 = 0xff;
	else if (g_c9a3 < -239)
		g_c9a3 = -239;
	ob->_0a += g_c9a5;
	ob->_0c += g_c9a3;
	ob->_04 = 1;
	if (ob->_1e == 0)
		return;
	bb = (spritetab far *)MK_FP(g_c7d7, (int)((unsigned)ob->_1e - 0x7c) * 0x12);
	g_c99b = ob->_30;
	g_c99d = ob->_2e;
	g_c99f = ob->_2c;
	g_c999 = ob->_32;
	g_c997 = ob->_34;
	g_c991 = ob->_26;
	g_c993 = ob->_24;
	g_c995 = ob->_22;
	g_c98f = ob->_28;
	g_c98d = ob->_2a;
	ob->_22 = ob->_0a + bb->_08;
	ob->_26 = ob->_0a + bb->_0c;
	ob->_24 = ob->_0c + bb->_0a;
	ob->_28 = ob->_0c + bb->_0e;
	ob->_2a = ob->_22 + ((ob->_26 - ob->_22) >> 1);
	ob->_2c = ob->_22 >> 8;
	ob->_30 = ob->_26 >> 8;
	ob->_2e = ob->_24 >> 8;
	ob->_32 = ob->_28 >> 8;
	ob->_34 = ob->_2a >> 8;
	ob->_36 = ob->_38 = ob->_3a = ob->_3c = 0;
	if (ob->_06 != 0)
	{
		g_c98b = ob->_22 - g_c995;
		g_c987 = ob->_26 - g_c991;
		g_c989 = ob->_24 - g_c993;
		g_c985 = ob->_28 - g_c98f;
		g_c983 = ob->_2a - g_c98d;
		F_2DA(ob);
		if (ob == g_a858 && g_c9a1 == 0)
		{
			if (ob->_36 == 0 && g_c985 > 0)
				F_55(ob);
			if (ob->_3a == 0 && g_c989 < 0)
				F_19F(ob);
		}
		F_469(ob);
	}
	if (wasclamped != 0 && ob->_36 == 0)
	{
		ob->_0c = oldy;
		ob->_0a = oldx + g_c9a5;
		ob->_22 = ob->_0a + bb->_08;
		ob->_26 = ob->_0a + bb->_0c;
		ob->_24 = ob->_0c + bb->_0a;
		ob->_28 = ob->_0c + bb->_0e;
		ob->_2a = ob->_22 + ((ob->_26 - ob->_22) >> 1);
		ob->_2c = ob->_22 >> 8;
		ob->_30 = ob->_26 >> 8;
		ob->_2e = ob->_24 >> 8;
		ob->_32 = ob->_28 >> 8;
		ob->_34 = ob->_2a >> 8;
	}
	ob->_12 += ob->_0a - oldx;
	ob->_14 += ob->_0c - oldy;
}
