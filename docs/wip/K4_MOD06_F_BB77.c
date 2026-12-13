/* K4_MOD06 F_BB77 @0BB77 187B: like F_BAC5 but ground case moves up 2*_12 and only when _36 is 0 or has bits above 7 */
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

extern int g_a5ce;
extern int mod21_0038(void);
extern void mod16_1629(void *p, int a, int b, int c, int d, int e);
extern void F_B53A(objtype *ob, int st);	/* same-module 0xB53A */


void F_BB77(objtype *ob)
{
	if (ob->_0e == 1 && ob->_3c) {
		ob->y -= ob->_12;
		ob->_0e = -1;
		ob->_08 = mod21_0038() >> 5;
		F_B53A(ob, ob->_1c);
	} else if (ob->_0e == -1 && ob->_38) {
		ob->y -= ob->_12;
		ob->_0e = 1;
		ob->_08 = mod21_0038() >> 5;
		F_B53A(ob, ob->_1c);
	} else if (ob->_36 == 0 || (ob->_36 & 0xfff8)) {
		ob->y -= ob->_12 << 1;
		ob->_0e = -ob->_0e;
		ob->_08 = mod21_0038() >> 5;
		F_B53A(ob, ob->_1c);
	}
	mod16_1629(&ob->_46, ob->y, ob->x, ob->_1e, 0, ob->_20);
}
