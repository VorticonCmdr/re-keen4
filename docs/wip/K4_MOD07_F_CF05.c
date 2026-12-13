/* F_CF05 @0xCF05 437B -- BYTE-EXACT-MODULO-LINK (aligned, 0 non-reloc). Idioms: flat if-chain on ob->_1c with nested _0e==1 else; far call F_C78(x,y,n) args reverse-pushed. */
#include "k4_m7.h"
extern void far F_C78(int,int,int);
void F_CF05(objtype *ob)
{
	if (ob->_1c == (statetype *)0xd6a) {
		if (ob->_0e == 1) F_C78((word)ob->_0a+0x100, (word)ob->_0c+0x40, 2);
		else F_C78((word)ob->_0a-0x80, (word)ob->_0c+0x40, 6);
	}
	if (ob->_1c == (statetype *)0x11fc) {
		if (ob->_0e == 1) F_C78((word)ob->_0a+0x100, (word)ob->_0c+0x20, 2);
		else F_C78(ob->_0a, (word)ob->_0c+0x20, 6);
	}
	if (ob->_1c == (statetype *)0x12b0) F_C78((word)ob->_0a+0x80, (word)ob->_0c+0x120, 4);
	if (ob->_1c == (statetype *)0x1256) F_C78((word)ob->_0a+0x50, (word)ob->_0c-0xa0, 0);
	if (ob->_1c == (statetype *)0xda6) F_C78((word)ob->_0a+0x50, (word)ob->_0c-0xa0, 0);
	if (ob->_1c == (statetype *)0xfe0) {
		if (ob->_0e == 1) F_C78((word)ob->_0a+0x100, (word)ob->_0c+0x40, 2);
		else F_C78((word)ob->_0a-0x80, (word)ob->_0c+0x40, 6);
	}
	if (ob->_1c == (statetype *)0x101c) {
		if (ob->_0e == 1) F_C78((word)ob->_0a+0x60, (word)ob->_0c+0x40, 0);
		else F_C78((word)ob->_0a+0xc0, (word)ob->_0c+0x40, 0);
	}
	if (ob->_1c == (statetype *)0x1058) {
		if (ob->_0e == 1) F_C78((word)ob->_0a+0x60, (word)ob->_0c+0x180, 4);
		else F_C78((word)ob->_0a+0xc0, (word)ob->_0c+0x180, 4);
	}
}
