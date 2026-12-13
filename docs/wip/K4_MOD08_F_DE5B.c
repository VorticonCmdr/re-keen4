/* F_DE5B @0DE5B 117B: init the global object (g_a856) as a state-1 object; if g_a5b1 set _1c=0x89c,
 * else call mod6_118C(ob,0x1456 or 0x1474 by g_3bd6) and OR g_7b6e into far byte 2A88:0081. */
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

extern objtype *g_a856;
extern int g_a5b1, g_3bd6;
extern byte g_7b6e;
extern void far mod6_118C(objtype *ob, int a);

void F_DE5B(void)
{
	g_a856->_00[0] = 1;
	g_a856->_20 = 3;
	g_a856->_00[1] = 2;
	g_a856->_06 = 0;
	g_a856->_40 = -1;
	g_a856->_3e = -1;
	g_a856->_42[0] = -1;
	g_a856->_42[1] = -1;
	if (g_a5b1) {
		g_a856->_1c = 0x89c;
		return;
	}
	if (!g_3bd6) {
		mod6_118C(g_a856, 0x1456);
		return;
	}
	mod6_118C(g_a856, 0x1474);
	*(byte far *)MK_FP(0x2a88, 0x81) |= g_7b6e;
}
