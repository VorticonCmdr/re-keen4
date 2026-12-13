/* K4_MOD07 F_C20A (@0xC20A, 72B) -- BYTE-EXACT-MODULO-LINK (0 non-reloc diffs).
 * Early-out unless wall flags set; else set state 0x98c and call handler. Idiom: guard written as success-positive && chain returning void.
 * (Callee/Ext stubs are same-module/extern placeholders for the real callees.) */
#include <dos.h>
typedef unsigned word;
typedef struct { word p0[14]; word _1c; } objtype;
extern int g_a852, g_a850, g_c64b, g_c649, g_c647, g_c645, g_c643;
void Callee(objtype *ob) { ob->_1c = 1; }
void F_C20A(objtype *ob)
{
	if (g_a852 == -1 && g_a850 == 0 && (g_c64b == 0 || g_c649 != 0)
		&& (g_c647 == 0 || g_c645 != 0) && g_c643 == 0)
		return;
	ob->_1c = 0x98c;
	Callee(ob);
}
