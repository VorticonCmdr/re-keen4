/*=========================================================================
 * K4_MOD06 F_B946 draft -- vertical friction (@0xB946). BYTE-EXACT (127/127)
 * in isolation under bc31. Twin of F_B8BF (horizontal friction) but 8 bytes
 * shorter: the 'sign' local is UNINITIALIZED here (shipped bug -- F_B8BF sets
 * sign=_16&0x8000, this one forgot). Reproduced faithfully, not fixed.
 * See memory reproduce-shipped-bugs. _18 yvel, g_c9a3 accumulator.
 *=======================================================================*/
#include <dos.h>
typedef unsigned char byte;
typedef unsigned word;
typedef struct { word _00[12]; int _18; } objtype;
extern long g_a5ca; extern word g_a5ce; extern int g_c9a3;

void F_B946(objtype *ob)
{
	int sign;	/* intentionally uninitialized -- matches shipped code */
	int step;
	long i;

	if (ob->_18 > 0)
		step = -1;
	else if (ob->_18 < 0)
		step = 1;
	else
		step = 0;
	for (i = g_a5ca - g_a5ce; i < g_a5ca; i++)
	{
		if (i & 1)
		{
			ob->_18 += step;
			if ((ob->_18 & 0x8000) != sign)
				ob->_18 = 0;
		}
		g_c9a3 += ob->_18;
	}
}
