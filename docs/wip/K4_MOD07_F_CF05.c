/* F_CF05 @0xCF05 437B -- BYTE-EXACT-MODULO-LINK (aligned, 0 non-reloc). Idioms: flat if-chain on ob->_1c with nested _0e==1 else; far call F_C78(x,y,n) args reverse-pushed. */
#include <dos.h>
typedef unsigned word;
typedef struct {
	word p0[5]; word _0a; word _0c; word _0e; word pf[6]; word _1c;
} objtype;
extern void far F_C78(int,int,int);
void F_CF05(objtype *ob)
{
	if (ob->_1c == 0xd6a) {
		if (ob->_0e == 1) F_C78(ob->_0a+0x100, ob->_0c+0x40, 2);
		else F_C78(ob->_0a-0x80, ob->_0c+0x40, 6);
	}
	if (ob->_1c == 0x11fc) {
		if (ob->_0e == 1) F_C78(ob->_0a+0x100, ob->_0c+0x20, 2);
		else F_C78(ob->_0a, ob->_0c+0x20, 6);
	}
	if (ob->_1c == 0x12b0) F_C78(ob->_0a+0x80, ob->_0c+0x120, 4);
	if (ob->_1c == 0x1256) F_C78(ob->_0a+0x50, ob->_0c-0xa0, 0);
	if (ob->_1c == 0xda6) F_C78(ob->_0a+0x50, ob->_0c-0xa0, 0);
	if (ob->_1c == 0xfe0) {
		if (ob->_0e == 1) F_C78(ob->_0a+0x100, ob->_0c+0x40, 2);
		else F_C78(ob->_0a-0x80, ob->_0c+0x40, 6);
	}
	if (ob->_1c == 0x101c) {
		if (ob->_0e == 1) F_C78(ob->_0a+0x60, ob->_0c+0x40, 0);
		else F_C78(ob->_0a+0xc0, ob->_0c+0x40, 0);
	}
	if (ob->_1c == 0x1058) {
		if (ob->_0e == 1) F_C78(ob->_0a+0x60, ob->_0c+0x180, 4);
		else F_C78(ob->_0a+0xc0, ob->_0c+0x180, 4);
	}
}
