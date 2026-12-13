/* K4_MOD09 F_FDF5: simple movement tick of ob using g_a850/g_a852 input */
#include <dos.h>
typedef unsigned char byte;
typedef unsigned word;

typedef unsigned char byte;
typedef unsigned word;

typedef struct objtype_s {
	word	_00[2];		/* 0x00..0x03 */
	int	_04;		/* 0x04 */
	word	_06;		/* 0x06 */
	int	_08;		/* 0x08 */
	int	y;		/* 0x0a */
	int	x;		/* 0x0c */
	int	_0e;		/* 0x0e state/dir */
	word	_10;		/* 0x10 */
	int	_12;		/* 0x12 */
	word	_14;		/* 0x14 */
	int	xmove;		/* 0x16 */
	int	ymove;		/* 0x18 */
	word	_1a;		/* 0x1a */
	int	_1c;		/* 0x1c */
	int	_1e;		/* 0x1e */
	int	_20;		/* 0x20 */
	word	_22[7];		/* 0x22..0x2f */
	word	_30[3];		/* 0x30..0x35 */
	int	_36;		/* 0x36 */
	int	_38;		/* 0x38 */
	word	_3a;		/* 0x3a */
	int	_3c;		/* 0x3c */
	int	_3e;		/* 0x3e */
	int	_40;		/* 0x40 */
	word	_42[2];		/* 0x42..0x45 */
	void	*_46;		/* 0x46 */
	struct objtype_s *_48;	/* 0x48 next object (added; sizeof 0x4a) */
} objtype;


typedef struct {
	int	_00[7];		/* 0x00..0x0d */
	int	_0e;		/* 0x0e */
	int	_10, _12;	/* 0x10,0x12 */
	void	(far *think)(objtype *, objtype *);	/* 0x14 */
} statetype;

extern unsigned g_a5ce;
extern int g_a850, g_a852, g_c64b, g_c649, g_c9a5, g_c9a3;
extern void F_FB95(objtype *);
void F_FDF5(objtype *ob)
{
	ob->_42[1] = ob->_42[1] + g_a5ce;
	if ((int)ob->_42[1] > 0x3c)
		F_FB95(ob);
	if (g_c64b && !g_c649) {
		g_c649 = 1;
		ob->xmove = g_a850 * 18;
		if (g_a852)
			ob->ymove = g_a852 * 18;
		if (ob->_1c == 0x1a28)
			ob->_1c = 0x1a46;
		else
			ob->_1c = 0x1a28;
	}
	g_c9a5 = g_c9a5 + ob->xmove * g_a5ce;
	g_c9a3 = g_c9a3 + ob->ymove * g_a5ce;
	if (g_c9a5 > 0)
		ob->_0e = 1;
	else if (g_c9a5 < 0)
		ob->_0e = -1;
	g_c9a3 = g_c9a3 + (g_a5ce << 2);
}
