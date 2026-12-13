/* F_DFA7 @0DFA7 873B: HUD/scorebox refresh for an object (score box). If g_3bd6 delegates to F_E310. Otherwise, when the
 * three displayed values (long score g_7ad4:g_7ad2, word g_7ada, int g_7aec) differ from those cached in the object
 * (_3e/_40, _42, _44), redraws them as tile-digits via F_DED0 into the segment g_7d69 header-addressed area, then
 * F_DF23; also repositions the object (y/x from g_c7d5/g_c7d3) and calls mod16_1629 when anything changed. */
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

extern int g_a5b1, g_3bd6, g_c64f;
extern word g_7d69;
extern long g_7ad2;
extern int g_7ada, g_7aec;
extern int g_c7d5, g_c7d3;
extern void far F_DED0(word tile, byte far *dest, int width, int adv);
extern void far F_DF23(void);
extern void far F_E310(objtype *ob);
extern char * far mod0_30A0(long v, char *buf, int radix);
extern int far strlen(char *s);
extern char * far strcpy(char *d, char *s);
extern void far mod16_1629(void *user, int a, int b, int c, int d, int e);

void F_DFA7(objtype *obj)
{
	register objtype *ob = obj;
	register word i;
	char buf[10];
	char *cur;
	word seg;
	byte far *p;
	word len;
	int width, adv;
	word v;
	int changed;

	if (g_a5b1)
		return;
	if (g_3bd6) {
		F_E310(ob);
		return;
	}
	if (!g_c64f)
		return;
	changed = 0;
	if ((g_7ad2 >> 16) != ob->_3e || ob->_40 != (int)g_7ad2) {
		seg = g_7d69;
		width = *(int far *)MK_FP(seg, 0x10);
		adv = *(int far *)MK_FP(seg, 8);
		p = (byte far *)MK_FP(g_7d69, 0) + *(int far *)MK_FP(seg, 0) + adv + width * 4;
		mod0_30A0(g_7ad2, buf, 10);
		len = strlen(buf);
		for (i = 9; i > len; i--)
			F_DED0(0x29, ++p, width, adv);
		cur = buf;
		while (*cur) {
			F_DED0(*cur++ - 6, ++p, width, adv);
		}
		F_DF23();
		ob->_04 = 1;
		ob->_3e = g_7ad2 >> 16;
		ob->_40 = g_7ad2;
		changed = 1;
	}
	v = g_7ada;
	if (ob->_42[0] != v) {
		seg = g_7d69;
		width = *(int far *)MK_FP(seg, 0x10);
		adv = *(int far *)MK_FP(seg, 8);
		p = (byte far *)MK_FP(g_7d69, 0) + *(int far *)MK_FP(seg, 0) + adv + width * 20 + 7;
		if (v > 99)
			strcpy(buf, "99");
		else
			mod0_30A0((long)v, buf, 10);
		len = strlen(buf);
		for (i = 2; i > len; i--)
			F_DED0(0x29, ++p, width, adv);
		cur = buf;
		while (*cur) {
			F_DED0(*cur++ - 6, ++p, width, adv);
		}
		F_DF23();
		ob->_04 = 1;
		ob->_42[0] = v;
		changed = 1;
	}
	if (ob->_42[1] != g_7aec) {
		seg = g_7d69;
		width = *(int far *)MK_FP(seg, 0x10);
		adv = *(int far *)MK_FP(seg, 8);
		p = (byte far *)MK_FP(g_7d69, 0) + *(int far *)MK_FP(seg, 0) + adv + width * 20 + 2;
		if (g_7aec > 99)
			strcpy(buf, "99");
		else
			mod0_30A0((long)g_7aec, buf, 10);
		len = strlen(buf);
		for (i = 2; i > len; i--)
			F_DED0(0x29, ++p, width, adv);
		cur = buf;
		while (*cur) {
			F_DED0(*cur++ - 6, ++p, width, adv);
		}
		F_DF23();
		ob->_04 = 1;
		ob->_42[1] = g_7aec;
		changed = 1;
	}
	if (ob->y != g_c7d5 || ob->x != g_c7d3) {
		ob->y = g_c7d5;
		ob->x = g_c7d3;
		changed = 1;
	}
	if (changed)
		mod16_1629(&ob->_46, ob->y + 0x40, ob->x + 0x40, 0xfd, 0, 3);
}
