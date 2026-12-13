/*=========================================================================
 * K4_MOD06 FullClipToWalls draft (@0xAC66, 531B).  BYTE-EXACT
 * instruction-aligned in isolation under bc31; residuals are link-time only
 * (7 same-module calls F_558 x3/F_2D x3/F_05 -> near, the cross-module Quit
 * mod1:0223, globals, and the "FullClipToWalls: Bad obclass" string-literal
 * DGROUP offset). The name comes from that error string.
 *
 * Clamps the move accumulators to [-239,239], applies them, picks a coarse
 * collision box by obclass (switch 2/0x15/0x16/0x1b, else Quit), sets the box +
 * tile coords, clears clip flags, then F_558 (full-box clear test). If blocked,
 * resolves per-axis: undo X (F_2D -g_c9a5) and retest -- if that clears, flag
 * the X side (_3c/_38); else flag the Y side (_36/_3a), redo X, undo Y
 * (F_05 -g_c9a3), retest, and if still blocked undo X again and flag the X side.
 * Finally advances _12/_14 and rebuilds the sprite hitbox (F_AE79 idioms,
 * minus the >>8 tile coords which were set from the coarse box).
 *=======================================================================*/
#include <dos.h>
typedef unsigned char byte;
typedef unsigned word;
typedef struct { word _pad[4]; int _08; int _0a; int _0c; int _0e; } spritetab;
typedef struct {
	int _00; word _02; word _04; word _06; word _08; word _0a; word _0c;
	word _0e[2]; int _12; int _14; word _16[4]; int _1e; word _20; word _22;
	word _24; word _26; word _28; word _2a; word _2c; word _2e; word _30; word _32;
	word _34; word _36; word _38; word _3a; word _3c;
} objtype;
extern int g_c9a3, g_c9a5;
extern word g_c7d7;
extern void far Quit(char *msg);	/* cross-module mod1:0223 */
extern int  F_558(objtype *ob);		/* same-module 0x558 (full-box clear test) */
extern void F_2D(objtype *ob, int d);	/* same-module 0x2d  (move X by d)        */
extern void F_05(objtype *ob, int d);	/* same-module 0x05  (move Y by d)        */

void FullClipToWalls(objtype *ob)
{
	int oldx, oldy, w, h;
	spritetab far *bb;

	oldx = ob->_0a;
	oldy = ob->_0c;
	if (g_c9a5 > 0xef) g_c9a5 = 0xef;
	else if (g_c9a5 < -239) g_c9a5 = -239;
	if (g_c9a3 > 0xef) g_c9a3 = 0xef;
	else if (g_c9a3 < -239) g_c9a3 = -239;
	ob->_0a += g_c9a5;
	ob->_0c += g_c9a3;
	ob->_04 = 1;
	bb = (spritetab far *)MK_FP(g_c7d7, (int)((unsigned)ob->_1e - 0x7c) * 0x12);
	switch (ob->_00)
	{
	case 2:    w = 0x280; h = 0x180; break;
	case 0x1b: w = 0x400; h = 0x200; break;
	case 0x15: w = 0x580; h = 0x400; break;
	case 0x16: w = 0x100; h = 0x80;  break;
	default:   Quit("FullClipToWalls: Bad obclass");
	}
	ob->_26 = ob->_0a + w;
	ob->_22 = ob->_0a;
	ob->_24 = ob->_0c;
	ob->_28 = ob->_0c + h;
	ob->_2c = ob->_22 >> 8;
	ob->_30 = ob->_26 >> 8;
	ob->_2e = ob->_24 >> 8;
	ob->_32 = ob->_28 >> 8;
	ob->_36 = ob->_38 = ob->_3a = ob->_3c = 0;
	if (F_558(ob) == 0)
	{
		F_2D(ob, -g_c9a5);
		if (F_558(ob) != 0)
		{
			if (g_c9a5 > 0) ob->_3c = 1;
			else ob->_38 = 1;
		}
		else
		{
			if (g_c9a3 > 0) ob->_36 = 1;
			else ob->_3a = 1;
			F_2D(ob, g_c9a5);
			F_05(ob, -g_c9a3);
			if (F_558(ob) == 0)
			{
				F_2D(ob, -g_c9a5);
				if (g_c9a5 > 0) ob->_3c = 1;
				else ob->_38 = 1;
			}
		}
	}
	ob->_12 += ob->_0a - oldx;
	ob->_14 += ob->_0c - oldy;
	ob->_22 = ob->_0a + bb->_08;
	ob->_26 = ob->_0a + bb->_0c;
	ob->_24 = ob->_0c + bb->_0a;
	ob->_28 = ob->_0c + bb->_0e;
	ob->_2a = ob->_22 + ((ob->_26 - ob->_22) >> 1);
}
