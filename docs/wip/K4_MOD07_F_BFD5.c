/* F_BFD5 @0xBFD5 304B -- BYTE-EXACT-MODULO-LINK (304/304, aligned, 0 non-reloc).
 * Idioms: switch(g_a852) with break cases (dead retf after if/else-return blocks kept natively);
 * int mul/mul/div via cwd+idiv; F_52/F_137 defined earlier in-module -> push cs;call near;
 * F_62c is FORWARD (defined after) -> far call that tlink turns into nop;push cs;call
 * (tools/fdiff.py only models 9a-vs-0e; 9a-vs-90(nop) shows as 1 diff, link artifact).
 * Stub bodies below stand in for the real same-module functions. */
typedef unsigned word;
#include <dos.h>
typedef struct { word p[6]; int _0c; } st;
typedef struct {
	int p0[7]; int _0e; int pf[3]; int _16; int _18; int pa; st *_1c; int p1e[0x10]; int _3e; int _40;
} objtype;
extern int g_a850,g_a852,g_a5ce,g_c9a5,g_c9a3,g_cb3d,g_c643,g_c641,g_c64b,g_c649,g_c647,g_c645,g_c63f;
extern void far F_9E5(int);
int F_52(objtype *ob){return 0;}
int F_137(objtype *ob){return 0;}
void F_62c(objtype *ob);
void F_BFD5(objtype *ob)
{
	if (g_a850) {
		ob->_1c = (st*)0x1094;
		F_62c(ob);
		g_c9a5 = ob->_0e * ob->_1c->_0c * g_a5ce / 4;
		return;
	}
	if (g_c643 && !g_c641) {
		g_c641 = 1;
		if (g_a852 == -1) ob->_1c = (st*)0xda6; else ob->_1c = (st*)0xd6a;
		return;
	}
	if (g_c64b && !g_c649) {
		g_c649 = 1;
		F_9E5(2);
		ob->_16 = 0; ob->_18 = -0x28; g_c9a3 = 0; g_cb3d = 0x12;
		ob->_1c = (st*)0x1166;
		return;
	}
	if (g_c647 && !g_c645) {
		g_c645 = 1;
		F_9E5(2);
		ob->_1c = (st*)0x110c; ob->_16 = 0; ob->_18 = -0x30; g_c9a3 = 0; g_cb3d = 0x18;
		return;
	}
	switch (g_a852) {
	case -1:
		if (!F_52(ob)) {
			if (g_c63f || !F_137(ob)) ob->_1c = (st*)0xc02;
		}
		break;
	case 1:
		if (!F_52(ob)) ob->_1c = (st*)0xc3e;
		break;
	}
}
void F_62c(objtype *ob){}
