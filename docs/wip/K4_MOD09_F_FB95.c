/* K4_MOD09 F_FB95: spawn a g_a85a debris object above ob with random state, play sound 0x24 */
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

extern objtype *g_a85a;
extern void far mod4_1E03(int);
extern void far mod6_118C(objtype *, int);
extern void far mod18_09E5(int);
extern int far mod21_0038(void);
void F_FB95(objtype *ob)
{
	ob->_42[1] = 0;
	mod4_1E03(1);
	if (ob->_0e == -1)
		g_a85a->y = ob->y;
	else
		g_a85a->y = ob->y + 0x180;
	g_a85a->x = ob->x;
	g_a85a->_00[0] = 1;
	g_a85a->_20 = 3;
	g_a85a->_00[1] = 3;
	g_a85a->_06 = 0;
	g_a85a->ymove = -24;
	g_a85a->xmove = 4;
	switch ((unsigned)(mod21_0038() / 64)) {
	case 0: mod6_118C(g_a85a, 0x1a64); break;
	case 1: mod6_118C(g_a85a, 0x1a82); break;
	case 2: mod6_118C(g_a85a, 0x1aa0); break;
	case 3: mod6_118C(g_a85a, 0x1abe); break;
	}
	mod18_09E5(0x24);
}
