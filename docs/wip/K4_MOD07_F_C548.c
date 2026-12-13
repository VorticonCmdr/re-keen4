/* K4_MOD07 F_C548 (@0xC548, 106B) -- BYTE-EXACT-MODULO-LINK (0 non-reloc diffs).
 * Step g_c9a5 toward dy=ob->3e-ob->0a by g_a5ce<<4; g_x=g_x+expr (load-to-reg) form; same-module callee emits push cs/call near.
 * (Callee/Ext stubs are same-module/extern placeholders for the real callees.) */
#include <dos.h>
typedef unsigned word;
typedef struct { word p0[5]; word _0a; word pc[8]; word _1c; word p1e[0x10]; word _3e; } objtype;
extern int g_a5ce, g_c9a5;
int Callee(objtype *ob) { return ob->_1c; }
void F_C548(objtype *ob)
{
	int dy;
	dy = ob->_3e - ob->_0a;
	if (dy < 0) {
		g_c9a5 = g_c9a5 - (g_a5ce << 4);
		if (g_c9a5 > dy)
			return;
	} else if (dy > 0) {
		g_c9a5 = g_c9a5 + (g_a5ce << 4);
		if (g_c9a5 < dy)
			return;
	}
	g_c9a5 = dy;
	ob->_3e = 0;
	if (!Callee(ob))
		ob->_1c = 0x98c;
}
