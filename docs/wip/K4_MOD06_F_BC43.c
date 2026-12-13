/* K4_MOD06 F_BC43 @0BC43 315B: clear moves on contact, chain next state, pick per-_44 sprite offsets, animate counter and spawn via mod16_1629 */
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


void F_BC43(objtype *ob)
{
	register objtype *o = ob;
	register int dx;
	int dy;

	if (o->_3c || o->_38)
		o->xmove = 0;
	if (o->_3a)
		o->ymove = 0;
	if (o->_36) {
		o->xmove = o->ymove = 0;
		if (((int *)o->_1c)[14])
			F_B53A(o, ((int *)o->_1c)[14]);
	}
	mod16_1629(&o->_46, o->y, o->x, o->_1e, 0, o->_20);
	dy = dx = 0;
	switch (o->_42[1]) {
	case 18: dx = -64; break;
	case 8: dy = 0x80; dx = -128; break;
	case 26: dy = 0x80; break;
	case 14: dy = 0x40; dx = -128; break;
	case 11: dy = 0x40; dx = -350; break;
	case 17: dx = -128; break;
	case 15: dy = -64; dx = -128; break;
	case 5: dx = -128; break;
	}
	o->_3e = o->_3e + g_a5ce;
	if (o->_3e > 10) {
		o->_3e -= 10;
		if (++o->_40 == 3)
			o->_40 = 0;
		mod16_1629(&o->_42, o->y + dy, o->x + dx, o->_40 + 0xa4, 0, 3);
	}
}
