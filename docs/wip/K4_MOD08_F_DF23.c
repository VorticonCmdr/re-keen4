/* F_DF23 @0DF23 132B: three mod13_0B90 calls copying words 1,2,3 (offsets 2,4,6) of the g_7d69 segment block,
 * each paired with the far ptr stored at g_c7d7:0912, count 2/4/6. */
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

extern word g_c7d7, g_7d69;
extern void far mod13_0B90(word seg, word a, word b, void far *p, int n);

void F_DF23(void)
{
	void far * far *pp;
	word seg;

	pp = (void far * far *)MK_FP(g_c7d7, 0x912);
	seg = g_7d69;
	mod13_0B90(seg, *(word far *)MK_FP(seg, 0), *(word far *)MK_FP(seg, 2), *pp, 2);
	mod13_0B90(seg, *(word far *)MK_FP(seg, 0), *(word far *)MK_FP(seg, 4), *pp, 4);
	mod13_0B90(seg, *(word far *)MK_FP(seg, 0), *(word far *)MK_FP(seg, 6), *pp, 6);
}
