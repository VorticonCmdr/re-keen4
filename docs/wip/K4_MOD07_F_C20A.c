/* K4_MOD07 F_C20A (@0xC20A, 72B) -- BYTE-EXACT-MODULO-LINK (0 non-reloc diffs).
 * Early-out unless wall flags set; else set state 0x98c and call handler. Idiom: guard written as success-positive && chain returning void.
 * (Callee/Ext stubs are same-module/extern placeholders for the real callees.) */
#include "k4_m7.h"
void Callee(objtype *ob) { ob->_1c = (statetype *)1; }
void F_C20A(objtype *ob)
{
	if (g_a852 == -1 && g_a850 == 0 && (g_c64b == 0 || g_c649 != 0)
		&& (g_c647 == 0 || g_c645 != 0) && g_c643 == 0)
		return;
	ob->_1c = (statetype *)0x98c;
	Callee(ob);
}
