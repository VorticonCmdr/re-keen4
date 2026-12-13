/* F_C1CC @0xC1CC 62B -- BYTE-EXACT-MODULO-LINK (62/62, aligned, 0 non-reloc). External far call 14:08B6. */
#include <dos.h>
typedef unsigned word;
typedef struct {
	int p0[0xe]; int _1c; int p1e[0x10]; int _3e; int _40;
} objtype;
extern int g_a854,g_c64b,g_c647,g_7af4,g_7af2;
extern void far F_14_8B6(void);
void F_C1CC(objtype *ob)
{
	if (g_7af4) g_7af2 = 8;
	F_14_8B6();
	if (g_a854 == 8 && !g_c64b && g_c647) {
		ob->_40 = ob->_3e = 0;
		ob->_1c = 0xba8;
	}
}
