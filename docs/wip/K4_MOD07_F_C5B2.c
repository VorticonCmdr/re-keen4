/* K4_MOD07 F_C5B2 (@0xC5B2, 119B) -- BYTE-EXACT-MODULO-LINK (0 non-reloc diffs).
 * Map tile -> position. Far ptr stored: single-statement MK_FP(seg,idx-first)+col (NOT separate +=). Action struct ptr deref for push arg.
 * (Callee/Ext stubs are same-module/extern placeholders for the real callees.) */
#include "k4_m7.h"
extern void Ext1(objtype *ob, word a);
extern void Ext2(objtype *ob);
void F_C5B2(objtype *ob)
{
	unsigned far *mapptr;
	word tile;
	mapptr = (unsigned far *)MK_FP(g_a86d, (g_rowoff[ob->_32] >> 1) << 1) + ob->_2c;
	tile = *mapptr;
	ob->_0c = ((tile & 0xff) << 8) - 0x100 + 0xf;
	ob->_0a = (tile >> 8) << 8;
	ob->_20 = 1;
	ob->_06 = 0;
	Ext1(ob, ob->_1c->_1c);
	ob->_06 = 1;
	Ext2(ob);
}
