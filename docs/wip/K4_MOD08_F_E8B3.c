/* K4_MOD08 F_E8B3 @0E8B3: spawn 30-point arc path table g_cb41 from start pos to target (tx,ty) tile, then mod6_118C */
#include <dos.h>
typedef unsigned char byte;
typedef unsigned word;

typedef struct {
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
} objtype;

extern objtype *g_a85a;
extern unsigned g_7a9c, g_7a9e;
struct pt { int y, x; };
extern struct pt g_cb41[];
extern void far mod4_1E03(int);
extern void far mod6_118C(objtype *, int);
void F_E8B3(int tx, int ty)
{
	long dy, dx;
	int i;

	mod4_1E03(0);
	g_a85a->_06 = 0;
	g_a85a->_20 = 3;
	g_a85a->_00[0] = 0x22;
	g_a85a->_00[1] = 2;
	g_a85a->y = g_7a9c - 0x100;
	g_a85a->x = g_7a9e - 0x100;
	g_a85a->_3e = (tx << 8) + 0x60;
	g_a85a->_40 = (ty << 8) - 0x260;
	dy = (long)g_a85a->_3e - (unsigned)g_a85a->y;
	dx = (long)g_a85a->_40 - (unsigned)g_a85a->x;
	for (i = 0; i < 0x1e; i++) {
		g_cb41[i].y = g_a85a->y + (int)(dy * (i < 0x18 ? i : 0x18) / 0x18);
		g_cb41[i].x = g_a85a->x + (int)(dx * i / 0x1e);
		if (i < 10)
			g_cb41[i].x -= i * 0x30;
		else if (i < 0xf)
			g_cb41[i].x -= (i << 4) + 0x140;
		else if (i < 0x14)
			g_cb41[i].x -= ((0x14 - i) << 4) + 0x1e0;
		else
			g_cb41[i].x -= (0x1d - i) * 0x30;
	}
	mod6_118C(g_a85a, 0x1666);
}
