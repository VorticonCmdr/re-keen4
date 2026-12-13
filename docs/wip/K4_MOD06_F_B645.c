/*=========================================================================
 * K4_MOD06 F_B645 draft -- gravity integrator variant (@0xB645). BYTE-EXACT
 * (127/127) in isolation under bc31. Identical to F_B5C6 but accel step = 3
 * and small-negative threshold = -3 (vs 4/-4). Called by A_BA15 (makes it
 * byte-exact on in-order assembly).
 *=======================================================================*/
#include <dos.h>
typedef unsigned char byte;
typedef unsigned word;
typedef struct { word _00[12]; int _18; } objtype;
extern long g_a5ca; extern word g_a5ce; extern int g_c9a3;

void F_B645(objtype *ob)
{
	long i;
	for (i = g_a5ca - g_a5ce; i < g_a5ca; i++)
	{
		if (i & 1)
		{
			if (ob->_18 < 0 && ob->_18 >= -3)
			{
				g_c9a3 += ob->_18;
				ob->_18 = 0;
				return;
			}
			ob->_18 += 3;
			if (ob->_18 > 0x46)
				ob->_18 = 0x46;
		}
		g_c9a3 += ob->_18;
	}
}
