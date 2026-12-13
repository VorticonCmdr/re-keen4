/*=========================================================================
 * K4_MOD07 F_BD7E draft (@0xBD7E, 68B) -- player/object spawn+init.
 * BYTE-EXACT (68/68, 0 non-relocation diffs) under bc31. First module-7
 * function; establishes the module-7 beachhead with the proven recipes.
 *
 * IDIOM: access the global object pointer DIRECTLY (g_a858->field), do NOT
 * cache it in a local `objtype *ob`. A local pointer gets promoted to SI
 * (callee-saved -> forces push si/pop si, +2 bytes); the direct global access
 * lets bc31 hold it in BX (scratch), matching the image. The global's last use
 * is the trailing call argument, so BX need not survive the call.
 *
 * Initializes the player object (g_a858): class/state = 2, flag _20 = 1, pixel
 * position _0a = x<<8, _0c = (y<<8) - 0xf1, facing _0e = dir, _10 = 1, then
 * calls the module-6 state-setter F_B4BC(ob, 0x98c) to install its state.
 *=======================================================================*/
#include <dos.h>
typedef unsigned char byte;
typedef unsigned word;
typedef struct {
	word _00; word _02; word _04[3]; word _0a; word _0c; word _0e; word _10;
	word _12[7]; word _20;
} objtype;
extern objtype *g_a858;			/* player object pointer */
extern void far F_B4BC(objtype *ob, int s);	/* cross-module mod6:118C state-setter */

void F_BD7E(int a, int b, int c)
{
	g_a858->_00 = 2;
	g_a858->_02 = 2;
	g_a858->_20 = 1;
	g_a858->_0a = a << 8;
	g_a858->_0c = (b << 8) + 0xff0f;
	g_a858->_0e = c;
	g_a858->_10 = 1;
	F_B4BC(g_a858, 0x98c);
}
