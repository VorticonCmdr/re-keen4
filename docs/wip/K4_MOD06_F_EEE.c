/*=========================================================================
 * K4_MOD06 F_EEE draft (@0xB21E, seg-offset 0xEEE, 425B) -- state-timer /
 * motion interpolator. BYTE-EXACT instruction-aligned in isolation under bc31;
 * residuals are link-time only (g_c9a5/g_c9a3 relocations; the state think
 * calls are indirect `lcall [di+0x10]`, so no same-module call fixups). This is
 * the F_EEE that F_B3C7's state loop calls.
 *
 * st = ob->_1c (current state). If state type _04==2 (think-only), tick down
 * ob->_08 or fire the think fn, return 0. Else advance the state timer by n:
 * if the state has time left (st->_0a > ob->_1a+n, or _0a==0 = infinite),
 * accumulate partial motion (types 1/4 scale speed*n into g_c9a5/g_c9a3 per the
 * ob->_0e/_10 direction flags), run the think fn for types 3/4, return 0.
 * Otherwise the state completed: accumulate the remaining motion (d1 ticks;
 * types 1/4 scale, else a single ±speed step), run the think fn, advance
 * ob->_1c to st->_1c (or return 0 if it was cleared), and return the leftover
 * ticks d2.
 *
 * KEY: the ob->_08 think-countdown is `if(ob->_08 != 0) ob->_08--; else
 * (*st->_10)(ob);` -- the image's `je` routes to the CALL, so the dec must be
 * the fall-through (then) branch, not the call.
 *=======================================================================*/
#include <dos.h>
typedef unsigned char byte;
typedef unsigned word;
typedef struct statetype {
	word _00; word _02; word _04; word _06; word _08;
	int _0a; int _0c; int _0e; void (far *_10)(); word _14[4];
	struct statetype *_1c;
} statetype;
typedef struct {
	word _00[4]; word _08; word _0a[2]; word _0e; word _10; word _12[4];
	word _1a; statetype *_1c;
} objtype;
extern int g_c9a3, g_c9a5;

int F_EEE(objtype *ob, int n)
{
	int newt, d1, d2;
	statetype *st;

	st = ob->_1c;
	if (st->_04 == 2)
	{
		if (st->_10 != 0)
		{
			if (ob->_08 != 0)
				ob->_08--;
			else
				(*st->_10)(ob);
		}
		return 0;
	}
	newt = ob->_1a + n;
	if (st->_0a > newt || st->_0a == 0)
	{
		ob->_1a = newt;
		if (st->_04 == 1 || st->_04 == 4)
		{
			if (ob->_0e != 0)
				g_c9a5 += (ob->_0e == 1) ? (st->_0c * n) : (-n * st->_0c);
			if (ob->_10 != 0)
				g_c9a3 += (ob->_10 == 1) ? (st->_0e * n) : (-n * st->_0e);
		}
		if (st->_04 == 4 || st->_04 == 3)
		{
			if (st->_10 != 0)
			{
				if (ob->_08 != 0)
					ob->_08--;
				else
					(*st->_10)(ob);
			}
		}
		return 0;
	}
	d1 = st->_0a - ob->_1a;
	d2 = newt - st->_0a;
	ob->_1a = 0;
	if (st->_04 == 1 || st->_04 == 4)
	{
		if (ob->_0e != 0)
			g_c9a5 += (ob->_0e == 1) ? (st->_0c * d1) : (-d1 * st->_0c);
		if (ob->_10 != 0)
			g_c9a3 += (ob->_10 == 1) ? (st->_0e * d1) : (-d1 * st->_0e);
	}
	else
	{
		if (ob->_0e != 0)
			g_c9a5 += (ob->_0e == 1) ? st->_0c : -st->_0c;
		if (ob->_10 != 0)
			g_c9a3 += (ob->_10 == 1) ? st->_0e : -st->_0e;
	}
	if (st->_10 != 0)
	{
		if (ob->_08 != 0)
			ob->_08--;
		else
			(*st->_10)(ob);
	}
	if (ob->_1c == st)
		ob->_1c = st->_1c;
	else if (ob->_1c == 0)
		return 0;
	return d2;
}
