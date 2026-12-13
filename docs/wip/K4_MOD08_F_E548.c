/* K4_MOD08 F_E548: animation tick: decay _42 by 4 or take input dir (g_a850/a852), animate _40 frames, sound via mod18_09E5 */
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

extern int g_a850, g_a852, g_a854, g_c647, g_c643, g_c64b;
extern int g_15be[], g_15ce[];
extern void far mod18_09E5(int a);
extern void F_E486(objtype *ob);
void F_E548(objtype *ob)
{
	if (ob->_42[0] != 0) {
		ob->_42[0] -= 4;
		if ((int)ob->_42[0] < 0)
			ob->_42[0] = 0;
	} else {
		ob->_0e = g_a850;
		ob->_10 = g_a852;
		if (g_c647 != 0 || g_c643 != 0 || g_c64b != 0)
			F_E486(ob);
		if (g_a854 == 8) {
			ob->_1c = 0x14ec;
			ob->_1e = g_15be[ob->_3e] + 3;
			return;
		}
		ob->_3e = g_a854;
	}
	if (++ob->_40 == 4)
		ob->_40 = 0;
	ob->_1e = g_15be[ob->_3e] + g_15ce[ob->_40];
	if (ob->_40 == 1) {
		mod18_09E5(0);
		return;
	}
	if (ob->_40 == 3)
		mod18_09E5(1);
}
