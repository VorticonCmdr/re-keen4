/* F_C1CC @0xC1CC 62B -- BYTE-EXACT-MODULO-LINK (62/62, aligned, 0 non-reloc). External far call 14:08B6. */
#include "k4_m7.h"
extern void far F_14_8B6(void);
void F_C1CC(objtype *ob)
{
	if (g_7af4) g_7af2 = 8;
	F_14_8B6();
	if (g_a854 == 8 && !g_c64b && g_c647) {
		ob->_3e = ob->_40 = 0;
		ob->_1c = (statetype *)0xba8;
	}
}
