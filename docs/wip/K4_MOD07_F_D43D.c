/* F_D43D @0xD43D 168B -- BYTE-EXACT-MODULO-LINK (168/168, aligned, 0 non-reloc).
 * Idioms: fields 22/24/26/28 unsigned (jb/jbe, sub ax,0x10); || guard returning; local o2 = g_7af0 -> DI. */
#include <dos.h>
typedef struct { int p0[5]; int _a; int _c; int p0e[2]; int _12; int _14; int p16[2]; int _1a_; int p1c[3]; unsigned _22; unsigned _24; unsigned _26; unsigned _28; int p2a[6]; int _36; int p38; int _3a; } objtype;
extern objtype *g_7af0;
extern int g_c9a5,g_c9a3,g_7b60;
extern void F_6_0b49(objtype *ob);
void F_D43D(objtype *ob)
{
	objtype *o2 = g_7af0;
	if (ob->_26 < o2->_22 || ob->_22 > o2->_26) { g_7af0 = 0; return; }
	if (ob->_14 < 0) {
		g_7af0 = 0;
		if (o2->_14 < 0) {
			g_c9a5 = 0;
			g_c9a3 = o2->_14;
			F_6_0b49(ob);
		}
		return;
	}
	g_c9a5 = o2->_12;
	g_c9a3 = o2->_24 - ob->_28 - 0x10;
	F_6_0b49(ob);
	if (g_7b60) {
		ob->_a &= 0xff80;
		ob->_a |= o2->_a & 0x7f;
	} else {
		ob->_a |= o2->_a & 0x1f;
	}
	if (ob->_3a) { g_7af0 = 0; return; }
	ob->_36 = 0x19;
}
