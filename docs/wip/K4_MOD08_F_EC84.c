/* K4_MOD08 F_EC84: fall-edge snap / move: tracks tile class 0x11 below, steps by state speed, then respawn call */
#include <dos.h>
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

extern unsigned g_a86b;
extern byte _seg *g_c923;
extern word g_rowoff[];
extern int g_c9a3, g_a5ce;
extern void F_EB95(objtype *);
extern void far mod16_1629(void *, int, int, int, int, int);
void F_EC84(objtype *ob)
{
	word tile;

	if (ob->_36 == 1 && ob->_22[5] != ob->_30[0]) {
		tile = *((unsigned far *)MK_FP(g_a86b, (g_rowoff[ob->_22[6] - 1] >> 1) << 1) + ob->_30[0]);
		if (g_c923[tile + 0xbb2] == 0x11) {
			ob->_36 = 0x11;
			ob->y += 0x100 - (ob->y & 0xff);
		}
	} else if (ob->_36 == 0x11 && ob->_22[5] != ob->_30[0])
		ob->y &= 0xff00;
	if (ob->_3a == 1 && ob->_22[5] != ob->_30[0]) {
		tile = *((unsigned far *)MK_FP(g_a86b, (g_rowoff[ob->_30[1] + 1] >> 1) << 1) + ob->_30[0]);
		if (g_c923[tile + 0x227a] == 0x11) {
			ob->_3a = 0x11;
			ob->y += 0x100 - (ob->y & 0xff);
		}
	} else if (ob->_3a == 0x11 && ob->_22[5] != ob->_30[0])
		ob->y &= 0xff00;
	if (ob->_36 == 0x11 || ob->_3a == 0x11) {
		g_c9a3 = ((statetype *)ob->_1c)->_0e * g_a5ce * ob->_10;
		ob->x += g_c9a3;
		ob->_22[1] += g_c9a3;
		ob->_22[3] += g_c9a3;
		ob->_22[6] = ob->_22[1] >> 8;
		ob->_30[1] = ob->_22[3] >> 8;
	} else if (ob->_36 != 0 || ob->_3a != 0 || ob->_38 != 0 || ob->_3c != 0)
		F_EB95(ob);
	mod16_1629(&ob->_46, ob->y, ob->x, ob->_1e, 0, ob->_20);
}
