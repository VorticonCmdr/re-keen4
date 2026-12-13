/* K4_MOD07 F_CC43 @0xCC43, 182B. STATUS=BYTE-EXACT-MODULO-LINK. Idioms: far-read SI/DI order (object=SI param, tile=DI local); F_CB9D defined in-file as stub so tail call is push cs/call (no nop); F_CD8C extern -> linker nop;push cs;call (stock fdiff misaligns on nop form, verified clean with nop-aware variant). Stub 'void F_CB9D(objtype*ob){}' is only for compile; real body in K4_MOD07_F_CB9D.c. */
#include <dos.h>
typedef unsigned char byte;
typedef unsigned word;
typedef struct { word p0[3]; word _06; word p8[3]; word _0e; word _10; word p12[2]; word _16; word _18; word p1a[1]; word _1c; word p1e[10]; word _32; word _34; } objtype;
extern int g_a850, g_a852, g_cb3d;
extern unsigned g_a86b;
extern byte _seg *g_c923;
extern word g_rowoff[];
extern void F_09E5(int n);
extern void F_CD8C(objtype *ob);
void F_CB9D(objtype *ob){}
void F_CC43(objtype *ob)
{
	unsigned far *mp;
	unsigned tile;
	switch (g_a852) {
	case -1:
		ob->_1c = 0xf0e;
		ob->_10 = -1;
		return;
	case 1:
		ob->_1c = 0xf68;
		ob->_10 = 1;
		F_CD8C(ob);
		return;
	}
	if (g_a850) {
		mp = (unsigned far *)MK_FP(g_a86b, (g_rowoff[ob->_32 + 1] >> 1) + ob->_34 << 1);
		tile = *mp;
		if (g_c923[tile + 0xbb2]) {
			ob->_16 = 0;
			ob->_18 = 0;
			ob->_06 = 1;
			g_cb3d = 0;
			ob->_1c = 0x11a2;
			ob->_10 = 1;
			F_09E5(0x14);
			return;
		}
	}
	F_CB9D(ob);
}
