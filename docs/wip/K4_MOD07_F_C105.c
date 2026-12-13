/* F_C105 @0xC105 199B -- BYTE-EXACT-MODULO-LINK (199/199, aligned, 0 non-reloc).
 * Idioms: combined && guard w/ return; _3e = _3e + g_a5ce (load/add/store); switch(_40) break cases
 * (switch-break dead-return). F_BFD5 stub defined earlier -> push cs;call near. */
#include <dos.h>
typedef unsigned word;
typedef struct {
	int p0[0xe]; int _1c; int p1e[12]; int _36; int pa[3]; int _3e; int _40;
} objtype;
extern int g_a854,g_c64b,g_c647,g_c643,g_a5ce,g_cb37;
void F_BFD5(objtype *ob){}
void F_C105(objtype *ob)
{
	if (g_a854 == 8 && !g_c64b && !g_c647 && g_c643) {
		ob->_40 = ob->_3e = 0;
		ob->_1c = 0x98c;
		F_BFD5(ob);
		return;
	}
	if ((ob->_36 & 0xfff8) != 0x18)
		ob->_3e = ob->_3e + g_a5ce;
	switch (ob->_40) {
	case 0:
		if (ob->_3e > 200) { ob->_40++; ob->_1c = 0x9aa; ob->_3e = 0; }
		break;
	case 1:
		if (ob->_3e > 300) {
			ob->_40++; ob->_3e = 0;
			if (g_cb37 == 1) { g_cb37 = 2; ob->_1c = 0xa7c; }
			else ob->_1c = 0x9c8;
		}
		break;
	case 2:
		if (ob->_3e > 700) { ob->_40++; ob->_1c = 0xad6; ob->_3e = 0; }
		break;
	}
}
