/* K4_MOD08 F_E855 @0E855..0E8B3 (extra, not in start list): spawn effect obj at (x<<8)+0x60,(y<<8)-0x1e0, random frame/16 */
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
extern void far mod4_1E03(int);
extern int far mod21_0038(void);
extern void far mod6_118C(objtype *, int);
void F_E855(int tx, int ty)
{
	mod4_1E03(0);
	g_a85a->_06 = 0;
	g_a85a->_20 = 3;
	g_a85a->_00[0] = 0x22;
	g_a85a->_00[1] = 1;
	g_a85a->y = (tx << 8) + 0x60;
	g_a85a->x = (ty << 8) - 0x1e0;
	g_a85a->_1a = mod21_0038() / 16;
	mod6_118C(g_a85a, 0x15ee);
}
