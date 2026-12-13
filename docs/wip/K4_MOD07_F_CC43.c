/* K4_MOD07 F_CC43 @0xCC43, 182B. STATUS=BYTE-EXACT-MODULO-LINK. Idioms: far-read SI/DI order (object=SI param, tile=DI local); F_CB9D defined in-file as stub so tail call is push cs/call (no nop); F_CD8C extern -> linker nop;push cs;call (stock fdiff misaligns on nop form, verified clean with nop-aware variant). Stub 'void F_CB9D(objtype*ob){}' is only for compile; real body in K4_MOD07_F_CB9D.c. */
#include "k4_m7.h"
extern void F_09E5(int n);
extern void F_CD8C(objtype *ob);
void F_CB9D(objtype *ob){}
void F_CC43(objtype *ob)
{
	unsigned far *mp;
	unsigned tile;
	switch (g_a852) {
	case -1:
		ob->_1c = (statetype *)0xf0e;
		ob->_10 = -1;
		return;
	case 1:
		ob->_1c = (statetype *)0xf68;
		ob->_10 = 1;
		F_CD8C(ob);
		return;
	}
	if (g_a850) {
		mp = (unsigned far *)MK_FP(g_a86b, (g_rowoff[(word)ob->_32 + 1] >> 1) + (word)ob->_34 << 1);
		tile = *mp;
		if (g_c923[tile + 0xbb2]) {
			ob->_16 = 0;
			ob->_18 = 0;
			ob->_06 = 1;
			g_cb3d = 0;
			ob->_1c = (statetype *)0x11a2;
			ob->_10 = 1;
			F_09E5(0x14);
			return;
		}
	}
	F_CB9D(ob);
}
