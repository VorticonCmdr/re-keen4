/* K4_MOD07 F_CCF9 (@0xCCF9, 147B) -- BYTE-EXACT-MODULO-LINK (0 non-reloc diffs).
 * Idioms: (unsigned far *)MK_FP(g_a86b, (rowoff>>1)<<1) + col in one statement; inverted guard (!=1 early return first); switch on g_a852; forward/backward same-module calls (Callee1 defined before, Callee2 after). */
#include "k4_m7.h"
extern void Callee2(objtype *ob);
void Callee1(objtype *ob) { ob->_1c = 1; }
extern void Callee2(objtype *ob);
void F_CCF9(objtype *ob)
{
	unsigned far *mp;
	mp = (unsigned far *)MK_FP(g_a86b, ((g_rowoff[ob->_2e] >> 1) << 1)) + ob->_34;
	if ((g_c923[*mp + 0x44a6] & 0x7f) != 1) {
		g_c9a3 = 0;
		ob->_1c = (statetype *)0xef0;
		Callee1(ob);
		return;
	}
	switch (g_a852) {
	case 0: ob->_1c = (statetype *)0xef0; ob->_10 = 0; break;
	case 1: ob->_1c = (statetype *)0xf68; ob->_10 = 1; break;
	}
	Callee2(ob);
	Callee1(ob);
}
void Callee2(objtype *ob) { ob->_1c = 2; }
