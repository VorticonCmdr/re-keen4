/* K4_MOD07 F_C5B2 (@0xC5B2, 119B) -- BYTE-EXACT-MODULO-LINK (0 non-reloc diffs).
 * Map tile -> position. Far ptr stored: single-statement MK_FP(seg,idx-first)+col (NOT separate +=). Action struct ptr deref for push arg.
 * (Callee/Ext stubs are same-module/extern placeholders for the real callees.) */
#include <dos.h>
typedef unsigned word;
typedef struct { word p0[14]; word _1c; } objtype;
typedef struct { word p0[14]; word _1c; } acttype;
typedef struct { word _00[3]; word _06; word p8; word _0a; word _0c; word pe[7]; acttype *_1c; word p1e; word _20; word p22[5]; word _2c; word p2e; word _30; word _32; } objtype2;
extern unsigned g_a86d;
extern word g_rowoff[];
extern void Ext1(objtype2 *ob, word a);
extern void Ext2(objtype2 *ob);
void F_C5B2(objtype2 *ob)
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
