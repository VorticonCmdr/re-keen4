/* K4_MOD08 F_E603: damage/knockback tick: _3e-=tics, move delta; when expired apply overshoot, reset state */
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

extern int g_a5ce, g_c9a5, g_c9a3;
extern objtype *g_a858;
void F_E603(objtype *ob)
{
	ob->_3e = ob->_3e - g_a5ce;
	g_c9a5 = ob->xmove * g_a5ce;
	g_c9a3 = ob->ymove * g_a5ce;
	if (ob->_3e <= 0) {
		g_c9a5 -= ob->xmove * -ob->_3e;
		g_c9a3 -= ob->ymove * -ob->_3e;
		ob->_20 = 1;
		ob->_3e = 6;
		ob->_40 = 3;
		ob->_42[0] = 0;
		g_a858->_0e = 0;
		g_a858->_10 = 0;
		ob->_1c = 0x14ec;
		ob->_1e = 0x100;
		ob->_06 = 1;
	}
}
