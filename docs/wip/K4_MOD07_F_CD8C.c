/* K4_MOD07 F_CD8C (@0xCD8C, 181B) -- BYTE-EXACT-MODULO-LINK (0 non-reloc diffs).
 * Idioms: row=(ob->_28-0x40)>>8 unsigned local; far map ptr as in F_CCF9; guard !=1 -> sound+state block with early return; switch on g_a852 (-1/0). */
#include "k4_m7.h"
extern void Snd(int n);
void Callee1(objtype *ob) { ob->_1c = 1; }
void F_CD8C(objtype *ob)
{
	unsigned far *mp;
	unsigned row;
	row = (ob->_28 - 0x40) >> 8;
	mp = (unsigned far *)MK_FP(g_a86b, ((g_rowoff[row] >> 1) << 1)) + ob->_34;
	if ((g_c923[*mp + 0x44a6] & 0x7f) != 1) {
		Snd(0x14);
		ob->_1c = (statetype *)0x11a2;
		g_cb3d = 0;
		ob->_16 = (&g_13d0)[g_a850];
		ob->_18 = 0;
		ob->_06 = 1;
		ob->_32--;
		return;
	}
	switch (g_a852) {
	case -1: ob->_1c = (statetype *)0xf0e; ob->_10 = -1; break;
	case 0: ob->_1c = (statetype *)0xef0; ob->_10 = 0; break;
	}
	Callee1(ob);
}
