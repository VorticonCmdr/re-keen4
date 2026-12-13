/* F_D43D @0xD43D 168B -- BYTE-EXACT-MODULO-LINK (168/168, aligned, 0 non-reloc).
 * Idioms: fields 22/24/26/28 unsigned (jb/jbe, sub ax,0x10); || guard returning; local o2 = g_7af0 -> DI. */
#include "k4_m7.h"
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
		ob->_0a &= 0xff80;
		ob->_0a |= o2->_0a & 0x7f;
	} else {
		ob->_0a |= o2->_0a & 0x1f;
	}
	if (ob->_3a) { g_7af0 = 0; return; }
	ob->_36 = 0x19;
}
