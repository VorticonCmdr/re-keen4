/* F_C7A4 @0xC7A4 295B -- BYTE-EXACT-MODULO-LINK (aligned, 0 non-reloc). Idioms: _seg plane globals indexed directly; far ptr built seg-first in single expr MK_FP(seg,rowoff>>1<<1)+c; while-loop advancing far ptr by row width; dead non-fatal Quit call kept; extern far calls to other modules. */
typedef unsigned word;
#include <dos.h>
typedef struct { int _0,_2,_4,_6,_8,_a,_c,p[0x10],_3e; } gt;
typedef struct {
	int p0[0x19]; word _32; word _34;
} objtype;
extern unsigned _seg *g_a86b;
extern unsigned _seg *g_a86d;
extern word g_a866, g_a864;
extern word g_rowoff[];
extern gt *g_a85a;
extern void far F_16_f13(word far *, int, word, word, int, int);
extern void far F_9E5(int);
extern void far F_4_1e03(int);
extern void far F_1_223(char *);
extern void far F_6_118c(gt *, void *);
void F_C7A4(objtype *ob)
{
	word a;
	word b;
	word c;
	word d;
	word idx;
	word far *ptr;
	word val;
	int i;
	idx = (g_rowoff[ob->_32] >> 1) + ob->_34;
	a = g_a86b[idx] + 0x12;
	b = g_a86d[idx];
	c = b >> 8;
	d = b & 0xff;
	F_16_f13(&a, 1, ob->_34, ob->_32, 1, 1);
	F_9E5(0x12);
	F_4_1e03(0);
	g_a85a->_a = c;
	g_a85a->_c = d;
	if (c > g_a866 || c < 2 || d > g_a864 || d < 2)
		F_1_223((char *)0x1426);
	ptr = (word far *)MK_FP(g_a86b, ((g_rowoff[d] >> 1) << 1)) + c;
	val = *ptr;
	i = 1;
	ptr += g_a866;
	while (*ptr == val) {
		i++;
		ptr += g_a866;
	}
	g_a85a->_3e = i;
	g_a85a->_2 = 2;
	g_a85a->_6 = 0;
	g_a85a->_0 = 1;
	F_6_118c(g_a85a, (void *)0x17ec);
}
