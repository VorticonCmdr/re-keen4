/* K4_MOD08 F_E486: scan tile rect (ob+0x2c..0x32) of plane for values 0xC001..0xC012; set globals, call mod18_09E5(12) */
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

extern word g_a86d;		/* segment of plane */
extern word g_c9a7[];		/* row offset table */
extern int g_7a9c, g_7a9e, g_7aea, g_7af2;
extern void far mod18_09E5(int a);
void F_E486(objtype *ob)
{
	word y;
	word t;
	word x;
	for (y = ob->_22[6]; ob->_30[1] >= y; y++) {
		for (x = ob->_22[5]; ob->_30[0] >= x; x++) {
			t = ((word far *)MK_FP(g_a86d, (g_c9a7[y] >> 1) << 1))[x];
			if (t > 0xc000 && t <= 0xc012) {
				g_7a9c = ob->y;
				g_7a9e = ob->x;
				g_7aea = t - 0xc000;
				g_7af2 = 2;
				mod18_09E5(12);
			}
		}
	}
}
