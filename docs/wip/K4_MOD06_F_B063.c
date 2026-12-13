/*=========================================================================
 * K4_MOD06 F_B063 draft (object-vs-object vertical overlap / squish check).
 * Reconstructed independently from work/keen4.bin. Verified in isolation under
 * bc31 (-c -mm -G -O -Z -f-): BYTE-EXACT through the body; residual tail diffs
 * are only the same-module RemoveObj (@0xA9D5) call emitting lcall in isolation
 * (resolves to push cs;call near, 1-byte shorter, on in-order assembly).
 * Key idiom: the two guard checks MUST be one combined `||` condition, else
 * bc31 reloads dy before the 2nd compare (see memory guard-or-keeps-reg-live).
 * Confirmed objtype offsets: 0x14(int), 0x1c(near statep), 0x24/0x28(int),
 * 0x36/0x3a(int). statep[4] = state-struct word at +8.
 *=======================================================================*/
#include <dos.h>
typedef unsigned char byte;
typedef unsigned word;

typedef struct {
	word	_00[10];	/* 0x00..0x13 */
	int	_14;		/* 0x14 */
	word	_16[3];		/* 0x16..0x1b */
	word	*statep;	/* 0x1c near ptr to state struct */
	word	_1e[3];		/* 0x1e..0x23 */
	int	_24;		/* 0x24 */
	word	_26;		/* 0x26 */
	int	_28;		/* 0x28 */
	word	_2a[6];		/* 0x2a..0x35 */
	int	_36;		/* 0x36 */
	word	_38;		/* 0x38 */
	int	_3a;		/* 0x3a */
} objtype;

extern objtype	*g_a858;	/* 0xa858 player obj */
extern objtype	*g_7af0;	/* 0x7af0 */
extern int	g_c9a3;		/* 0xc9a3 */
extern void	RemoveObj(objtype *ob);	/* same-module 0xA9D5 */

/* @0B063 */
void F_B063(objtype *ob, objtype *hit)
{
	int	save;	/* [bp-2] */
	int	dx;	/* [bp-4] */
	int	dy;	/* [bp-6] */

	dx = ob->_14 - hit->_14;
	dy = ob->_28 - hit->_24;
	if (dy < 0 || dy > dx)
		return;
	if (ob == g_a858)
	{
		g_7af0 = hit;
		g_c9a3 = -dy;
		save = ob->statep[4];
		ob->statep[4] = 0;
		RemoveObj(ob);
		ob->statep[4] = save;
	}
	if (ob->_3a != 0)
		return;
	ob->_36 = 0x19;
}
