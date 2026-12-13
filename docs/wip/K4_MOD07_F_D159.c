/* F_D159 @0xD159 192B -- BYTE-EXACT-MODULO-LINK (192/192, aligned, 0 non-reloc).
 * Idioms: combined && guard; global object ptr accessed directly (g_a858->f) so it stays in BX. */
#include <dos.h>
typedef struct { int p0[3]; int _6; int pa[0xc]; int _16; int _18; int p1a[1]; int _1c; int p1e[1]; int _20; } objtype;
extern int g_c653,g_c6ab,g_cb37,g_a85c,g_a86f;
extern objtype *g_a858;
extern int F_21_38(void);
extern void F_6_120a(objtype *ob, int a);
extern void F_18_9e5(int a);
void F_D159(void)
{
	if (g_c653 == 0 && g_c6ab == 0 && g_a858->_1c != 0xcd4) {
		g_cb37 = 0;
		g_c653 = 0x1e;
		g_a85c = 1;
		g_a858->_6 = 0;
		g_a858->_20 = 3;
		if (g_a86f == 0x11) {
			if (F_21_38() < 0x80) F_6_120a(g_a858, 0xd2e);
			else F_6_120a(g_a858, 0xd4c);
		} else {
			if (F_21_38() < 0x80) F_6_120a(g_a858, 0xcf2);
			else F_6_120a(g_a858, 0xd10);
		}
		F_18_9e5(0x17);
		g_a858->_18 = -40;
		g_a858->_16 = 0x10;
	}
}
