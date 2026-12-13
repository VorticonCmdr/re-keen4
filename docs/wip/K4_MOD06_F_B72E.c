/*=========================================================================
 * K4_MOD06 F_B72E draft -- horizontal-velocity accel integrator (@0xB72E).
 * BYTE-EXACT (161/161) in isolation under bc31, first try (gravity-loop
 * skeleton + sign-change direction + clamp-to-+/-limit all from known idioms).
 * args: (ob, int accel[bp+8], int limit[bp+0xa]). _e=facing dir(int),
 * _16=xvel(int). On sign flip sets _e = sign?-1:1. Globals: g_a5ca(long
 * lasttimecount), g_a5ce(word tics), g_c9a5(int x move accumulator).
 *=======================================================================*/
#include <dos.h>
typedef unsigned char byte;
typedef unsigned word;
typedef struct { word _00[7]; int _e; word _10[3]; int _16; } objtype;
extern long g_a5ca; extern word g_a5ce; extern int g_c9a5;

void F_B72E(objtype *ob, int accel, int limit)
{
	int sign;
	long i;

	sign = ob->_16 & 0x8000;
	for (i = g_a5ca - g_a5ce; i < g_a5ca; i++)
	{
		if (i & 1)
		{
			ob->_16 += accel;
			if ((ob->_16 & 0x8000) != sign)
			{
				sign = ob->_16 & 0x8000;
				ob->_e = sign ? -1 : 1;
			}
			if (ob->_16 > limit)
				ob->_16 = limit;
			else if (ob->_16 < -limit)
				ob->_16 = -limit;
		}
		g_c9a5 += ob->_16;
	}
}
