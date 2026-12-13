/*=========================================================================
 * K4_MOD06 F_B5C6 draft -- gravity/vertical-velocity integrator (@0xB5C6).
 * Reconstructed independently from work/keen4.bin. BYTE-EXACT (127/127) in
 * isolation under bc31 (-c -mm -G -O -Z -f-). Called by A_B9F9.
 * Idioms applied: for-loop over (lasttimecount-tics .. lasttimecount) as a
 * signed long; the accel/return branch guard is INVERTED (early-return is the
 * if-body, accel falls through) so bc31 routes jge/jl forward to accel exactly
 * as the image (see switch-guard-break-fallthrough). _18 is signed int.
 * Globals: g_a5ca = lasttimecount (long), g_a5ce = tics (word), g_c9a3 (int).
 *=======================================================================*/
#include <dos.h>
typedef unsigned char byte;
typedef unsigned word;

typedef struct {
	word	_00[12];	/* 0x00..0x17 */
	int	_18;		/* 0x18 vertical velocity */
} objtype;

extern long	g_a5ca;		/* lasttimecount */
extern word	g_a5ce;		/* tics */
extern int	g_c9a3;

void F_B5C6(objtype *ob)
{
	long	i;

	for (i = g_a5ca - g_a5ce; i < g_a5ca; i++)
	{
		if (i & 1)
		{
			if (ob->_18 < 0 && ob->_18 >= -4)
			{
				g_c9a3 += ob->_18;
				ob->_18 = 0;
				return;
			}
			ob->_18 += 4;
			if (ob->_18 > 0x46)
				ob->_18 = 0x46;
		}
		g_c9a3 += ob->_18;
	}
}
