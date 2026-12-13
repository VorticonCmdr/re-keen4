/*=========================================================================
 * K4_MOD06 F_AE79 draft -- apply accumulated movement + recompute hitbox
 * (@0xAE79, 337B).  BYTE-EXACT instruction-aligned in isolation under bc31;
 * residuals are link-time only (2 same-module calls F_2DA/F_469 -> near, and
 * the g_c9a3/g_c9a5/g_c7d7 + g_c983..g_c99f scratch-global relocations).
 * This is the helper F_B0D0 calls (and the movement integrators feed).
 *
 * Adds the move accumulators (g_c9a5->_0a, g_c9a3->_0c), sets _04=1. If no
 * shape (_1e==0) returns early. Else snapshots the current tile+global rect
 * into the c98d..c99f scratch block, rebuilds the hitbox from the sprite table
 * (g_c7d7 stride 0x12; same (int)((unsigned)_1e-0x7c)*0x12 idiom as F_A929),
 * and -- if _06 (contact) is set -- records the rect delta into c983..c98b and
 * calls F_2DA/F_469. Finally advances the _12/_14 trackers by the real move.
 *=======================================================================*/
#include <dos.h>
typedef unsigned char byte;
typedef unsigned word;
typedef struct { word _pad[4]; int _08; int _0a; int _0c; int _0e; } spritetab;
typedef struct {
	word _00[2]; word _04; word _06; word _08; word _0a; word _0c; word _0e[2];
	int _12; int _14; word _16[4]; int _1e; word _20; word _22; word _24; word _26;
	word _28; word _2a; word _2c; word _2e; word _30; word _32; word _34;
} objtype;
extern word g_c9a3, g_c9a5, g_c7d7;
extern word g_c983,g_c985,g_c987,g_c989,g_c98b,g_c98d,g_c98f,g_c991,g_c993,g_c995,g_c997,g_c999,g_c99b,g_c99d,g_c99f;
extern void F_2DA(objtype *ob);		/* same-module 0x2da */
extern void F_469(objtype *ob);		/* same-module 0x469 */

void F_AE79(objtype *ob)
{
	int oldx, oldy;
	spritetab far *bb;

	oldx = ob->_0a;
	oldy = ob->_0c;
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
	if (ob->_06 != 0)
	{
		g_c98b = ob->_22 - g_c995;
		g_c987 = ob->_26 - g_c991;
		g_c989 = ob->_24 - g_c993;
		g_c985 = ob->_28 - g_c98f;
		g_c983 = ob->_2a - g_c98d;
		F_2DA(ob);
		F_469(ob);
	}
	ob->_12 += ob->_0a - oldx;
	ob->_14 += ob->_0c - oldy;
}
