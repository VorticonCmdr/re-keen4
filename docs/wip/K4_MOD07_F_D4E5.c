/* F_D4E5 @0xD4E5 202B -- BYTE-EXACT-MODULO-LINK (202/202, 0 non-reloc).
 * Idioms: g_a85a->field accessed directly (BX scratch); unsigned t for jae; chained assign 1e=40. */
#include "k4_m7.h"
extern int g_13dc[], g_140c[], g_13f4[], g_13d4[], g_7ae2[];
extern void F_16_0f13(void far *, int, int, int, int, int);
extern void F_18_09e5(int);
extern void F_4_1ee4(int);
extern void F_4_1e03(int);
extern void F_6_118c(objtype *, int *);
void F_D4E5(int x, int y, unsigned t)
{
	F_16_0f13(&g_1424, 1, x, y, 1, 1);
	F_18_09e5(g_13dc[t]);
	F_4_1ee4(g_13f4[t]);
	if (t < 4) g_7ae2[t]++;
	else if (t == 10) g_7aec++;
	else if (t == 11) g_7ada += g_13d4[g_7aee];
	F_4_1e03(1);
	g_a85a->_00 = 1;
	g_a85a->_20 = 3;
	g_a85a->_0a = x << 8;
	g_a85a->_0c = y << 8;
	g_a85a->_10 = -1;
	g_a85a->_40 = g_a85a->_1e = g_140c[t];
	F_6_118c(g_a85a, &g_1f28);
	g_a85a->_06 = 0;
}
