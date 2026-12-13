/* F_D8CB @0xD8CB 229B -- BYTE-EXACT-MODULO-LINK (non-reloc=0). Note: F_1629 call is AFTER the if-chain (all branches jump to it).
 * Idioms: (a||b) guard; near call F_D159 same module. */
#include <dos.h>
typedef struct { int p0[5]; int _a; int _c; int _e; int p10[3]; int _16; int _18; int _1a; int _1c; int _1e; int _20; int p22[0xa]; int _36; int _38; int p3a[1]; int _3c; int p3e[4]; char p46[2]; } objtype;
extern int g_cb3d, g_c9a5, g_c9a3, g_a5ce, g_98c, g_98e, g_11a2;
extern void F_D159(void);
extern void F_18_09e5(int);
extern void F_6_120a(objtype *, int *);
extern void F_6_06a5(objtype *);
extern void F_16_1629(char *, int, int, int, int, int);
void F_D8CB(objtype *ob)
{
	if (ob->_36 == 0) {
		F_18_09e5(0x14);
		ob->_16 = ob->_e << 3;
		ob->_18 = 0;
		F_6_120a(ob, &g_11a2);
		g_cb3d = 0;
	} else if ((ob->_36 & 0xfff8) == 8) {
		F_D159();
	} else if (ob->_36 == 0x29) {
		g_c9a5 = g_a5ce << 3;
		g_c9a3 = 0;
		F_6_06a5(ob);
	} else if (ob->_36 == 0x31) {
		g_c9a5 = g_a5ce * -8;
		g_c9a3 = 0;
		F_6_06a5(ob);
	} else if ((ob->_38 && ob->_e == -1) || (ob->_3c && ob->_e == 1)) {
		ob->_1a = 0;
		ob->_1c = 0x98c;
		ob->_1e = ob->_e == 1 ? g_98e : g_98c;
	}
	F_16_1629(ob->p46, ob->_a, ob->_c, ob->_1e, 0, ob->_20);
}
