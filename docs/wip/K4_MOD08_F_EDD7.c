/* STATUS: STALLED (i must be a stack slot [bp-2], ob in DI; mine enregisters i=DI, ob=SI). K4_MOD08 F_EDD7: copy (+1) a column of map words below ob into local buf, then call mod16_0F13(buf,...) */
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
extern word g_rowoff[];
extern word g_a866;
extern void far mod16_0F13(int far *, int, int, int, int, int);
/* STALL (sharpened by lead): mine 119B vs image 126B. Full decode is correct
 * (buf[i]=*ptr+1; ptr+=mapwidth; then mod16_0F13). The 7B gap is ONE register
 * tie-break: the image puts ob in DI and keeps i on the stack [bp-2] (frame
 * 0x6a), using SI purely as the `les si` far-deref scratch (reloaded each
 * iteration). bc31 here loads ob FIRST -> ob lands in SI (1st reg slot) -> DI is
 * free -> i enregisters in DI (frame 0x68), and the deref falls back to `les bx`.
 * The lever is ob->DI, which needs ob to be the 2nd register candidate with a
 * NAMED 1st candidate occupying SI -- but the only SI user here is the unnamed
 * deref scratch, so declaration-order tricks and &i (spills i but still ob->SI)
 * do not reproduce it. Mine is STRICTLY BETTER optimized; matching needs bc31 to
 * leave a free register unused. Treat as a known allocation residual (cf. the
 * dup-epilogue keystone) until a source lever is found. */
void F_EDD7(objtype *ob)
{
	int i;
	unsigned far *ptr;
	int buf[50];

	ptr = (unsigned far *)MK_FP(g_a86b, (g_rowoff[ob->x] >> 1) << 1) + ob->y;
	for (i = 0; i < ob->_3e + 2; i++) {
		buf[i] = *ptr + 1;
		ptr += g_a866;
	}
	mod16_0F13(buf, 1, ob->y, ob->x, 1, ob->_3e + 2);
}
