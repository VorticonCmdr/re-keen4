/* F_D5AF @0xD5AF 170B -- LOGIC-COMPLETE; sole diff is `mov ax,imm` of the DGROUP string offset 0x1424
 * (mine 0 + reloc, image 0x1424) which the harness does not whitelist (immediate reloc) -> link-resolved.
 * Idioms: if (++g_7adc == 100) pre-increment compare (inc mem; mov ax,mem; cmp); g_a85a->field direct (BX);
 * far string arg (char far *)"" . */
#include "k4_m7.h"
extern void F_16_0f13(char far *s, int a, int b, int c, int d, int e);
extern void F_18_9e5(int a);
extern void F_10_0212(int a, int b);
extern void F_4_1e03(int a);
extern void F_6_118c(objtype *ob, int a);
void F_D5AF(int x, int y)
{
	F_16_0f13((char far *)"", 1, x, y, 1, 1);
	F_18_9e5(10);
	F_10_0212(x, y);
	if (++g_7adc == 100) {
		g_7adc = 0;
		F_18_9e5(0x11);
		g_7aec++;
		F_4_1e03(1);
		g_a85a->_00 = 1;
		g_a85a->_20 = 3;
		g_a85a->_0a = x << 8;
		g_a85a->_0c = (y - 1) << 8;
		g_a85a->_10 = -1;
		g_a85a->_40 = g_a85a->_1e = 0xda;
		F_6_118c(g_a85a, 0x1f28);
		g_a85a->_06 = 0;
	}
}
