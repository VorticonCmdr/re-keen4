/*=========================================================================
 * K4_MOD06 movement integrators -- both BYTE-EXACT in isolation under bc31.
 *   F_B847 @0xB847 (120B) -- vertical accel + clamp-to-+/-limit (like F_B72E
 *     without sign tracking). args (ob, int accel, int limit); accel->di,
 *     limit->cx auto-allocated. g_c9a3 accumulator, _18 yvel.
 *   F_B8BF @0xB8BF (135B) -- horizontal friction: step = -sign(_16) each odd
 *     tic, snap to 0 on sign-flip. _16 xvel, g_c9a5 accumulator.
 *=======================================================================*/
#include <dos.h>
typedef unsigned char byte;
typedef unsigned word;
typedef struct { word _00[11]; int _16; int _18; } objtype;
extern long g_a5ca; extern word g_a5ce; extern int g_c9a3, g_c9a5;

void F_B847(objtype *ob, int accel, int limit)
{
	long i;
	for (i = g_a5ca - g_a5ce; i < g_a5ca; i++)
	{
		if (i & 1)
		{
			ob->_18 += accel;
			if (ob->_18 > limit)
				ob->_18 = limit;
			else if (ob->_18 < -limit)
				ob->_18 = -limit;
		}
		g_c9a3 += ob->_18;
	}
}

void F_B8BF(objtype *ob)
{
	int sign;
	int step;
	long i;

	sign = ob->_16 & 0x8000;
	if (ob->_16 > 0)
		step = -1;
	else if (ob->_16 < 0)
		step = 1;
	else
		step = 0;
	for (i = g_a5ca - g_a5ce; i < g_a5ca; i++)
	{
		if (i & 1)
		{
			ob->_16 += step;
			if ((ob->_16 & 0x8000) != sign)
				ob->_16 = 0;
		}
		g_c9a5 += ob->_16;
	}
}

/*-------------------------------------------------------------------------
 * @0B7CF F_B7CF -- horizontal accel+clamp (twin of F_B847, uses _16/g_c9a5).
 * BYTE-EXACT (120/120) in isolation.
 *-----------------------------------------------------------------------*/
/* struct: { word _00[11]; int _16; }  globals g_a5ca,g_a5ce,g_c9a5 */
void F_B7CF(objtype *ob, int accel, int limit)
{
	long i;
	for (i = g_a5ca - g_a5ce; i < g_a5ca; i++)
	{
		if (i & 1)
		{
			ob->_16 += accel;
			if (ob->_16 > limit)
				ob->_16 = limit;
			else if (ob->_16 < -limit)
				ob->_16 = -limit;
		}
		g_c9a5 += ob->_16;
	}
}
