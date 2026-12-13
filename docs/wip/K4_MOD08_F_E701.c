/* K4_MOD08 F_E701 @0E701..0E855: tile-class (0xb/0xc/0xd/0xe) reaction; picks direction from tables, sets state (jump table switch 0..6) */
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

extern unsigned g_a86b;
extern byte _seg *g_c923;
extern word g_rowoff[];
extern int g_7ade, g_c9a5, g_c9a3;
extern int g_15e6[], g_1446[];
extern void far mod18_09E5(int);
extern void far mod9_0A68(void);
extern void far mod16_0D44(void);
extern void far mod6_06A5(objtype *);
extern void far mod6_120A(objtype *, int);

void F_E701(objtype *ob)
{
	word tx, ty;
	word tile;

	if (ob->_42[0] == 0) {
		tx = ob->_30[2];
		ty = (ob->_22[1] + ((ob->_22[3] - ob->_22[1]) >> 1)) >> 8;
		tile = g_c923[*((unsigned far *)MK_FP(g_a86b, (g_rowoff[ty] >> 1) << 1) + tx) + 0x44a6];
		if (tile == 0xb || tile == 0xd || tile == 0xe || tile == 0xc) {
			if (g_7ade == 0) {
				mod18_09E5(0xe);
				mod9_0A68();
				mod16_0D44();
				g_c9a5 = -ob->_12;
				g_c9a3 = -ob->_14;
				ob->_0e = ob->_10 = 0;
				mod6_06A5(ob);
				return;
			}
			ob->_3e = g_15e6[tile - 0xb];
			if (ob->_1c == 0x14ce)
				ob->_3e = g_1446[ob->_3e];
			switch ((unsigned)ob->_3e) {
			case 0:
				ob->_0e = 0;
				ob->_10 = -1;
				break;
			case 2:
				ob->_0e = 1;
				ob->_10 = 0;
				break;
			case 4:
				ob->_0e = 0;
				ob->_10 = 1;
				break;
			case 6:
				ob->_0e = -1;
				ob->_10 = 0;
				break;
			}
			ob->_40 = 0;
			ob->_42[0] = 0x12;
			if (ob->_1c == 0x14ce)
				mod6_120A(ob, 0x15a0);
			else
				mod6_120A(ob, 0x14ce);
		}
	}
}
