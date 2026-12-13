/* K4_MOD08 F_E362: player spawn/respawn setup at level start (g_7af2==7 vs else) */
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

extern int g_7af2, g_7a9e;
extern word g_7a9c;
extern objtype *g_a858;
extern void far mod6_118C(objtype *ob, int st);
void F_E362(int px, int py)
{
	if (g_7af2 == 7) {
		g_a858->_06 = 0;
		g_a858->_00[0] = 2;
		g_a858->y = g_7a9c;
		g_a858->x = g_7a9e;
		g_a858->_00[1] = 2;
		g_a858->_20 = 3;
		g_a858->_0e = 0;
		g_a858->_10 = 0;
		if (g_7a9c < 0x1400u) {
			g_a858->_3e = 0x118;
			g_a858->xmove = (0x1e00u - g_a858->y) / 0x118u + 1;
			g_a858->ymove = (0x3700u - g_a858->x) / 0x118u + 1;
		} else {
			g_a858->_3e = 0x8c;
			g_a858->xmove = (0x1000 - g_a858->y) / 0x8c + 1;
			g_a858->ymove = (0x2f00 - g_a858->x) / 0x8c + 1;
		}
		mod6_118C(g_a858, 0x1492);
	} else {
		g_a858->_00[0] = 2;
		if (g_7a9c == 0) {
			g_a858->y = px << 8;
			g_a858->x = py << 8;
		} else {
			g_a858->y = g_7a9c;
			g_a858->x = g_7a9e;
		}
		g_a858->_00[1] = 2;
		g_a858->_20 = 1;
		g_a858->_0e = 0;
		g_a858->_10 = 0;
		g_a858->_3e = 6;
		g_a858->_40 = 3;
		g_a858->_42[0] = 0;
		g_a858->_1e = 0x100;
		mod6_118C(g_a858, 0x14ec);
	}
}
