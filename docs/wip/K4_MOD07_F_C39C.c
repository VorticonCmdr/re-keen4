/* F_C39C @0xC39C 428B -- BYTE-EXACT-MODULO-LINK (aligned, 0 non-reloc). Idioms: switch guard-break fall-through (if(!(g1||g2||g3))break;return;); shared-zero g_c9a5=g_c9a3=0; backward same-module stubs F_52/F_137/F_265. */
typedef unsigned word;
#include <dos.h>
typedef struct {
	int p0[7]; int _0e; int pf[3]; int _16; int _18; int pa; int _1c; int p1e[12]; int _36; int p3[5]; int _42;
} objtype;
extern int g_a850,g_a852,g_a5ce,g_c9a5,g_c9a3,g_cb3d,g_c643,g_c641,g_c64b,g_c649,g_c647,g_c645,g_c63f;
extern int g_13be[];
extern void far F_9E5(int);
int F_52(objtype *ob){return 0;}
int F_137(objtype *ob){return 0;}
void F_265(objtype *ob){}
void F_C39C(objtype *ob)
{
	int tmp;
	if (!g_a850) {
		ob->_1c = 0x98c;
		F_265(ob);
		return;
	}
	ob->_0e = g_a850;
	switch (g_a852) {
	case -1:
		if (!(F_52(ob) || g_c63f || F_137(ob))) break;
		return;
	case 1:
		if (!F_52(ob)) break;
		return;
	}
	if (g_c643 && !g_c641) {
		g_c641 = 1;
		if (g_a852 == -1) ob->_1c = 0xda6; else ob->_1c = 0xd6a;
		return;
	}
	if (g_c64b && !g_c649) {
		g_c649 = 1;
		F_9E5(2);
		ob->_16 = ob->_0e << 4; ob->_18 = -0x28; g_c9a5 = g_c9a3 = 0; g_cb3d = 0x12;
		ob->_1c = 0x1166;
	}
	if (g_c647 && !g_c645) {
		g_c645 = 1;
		ob->_1c = 0x110c;
		F_9E5(2);
		ob->_16 = ob->_0e << 4; ob->_18 = -0x30; g_c9a5 = 0; g_cb3d = 0x18;
		return;
	}
	tmp = g_13be[ob->_36 & 7] * g_a5ce;
	g_c9a5 += tmp;
	if (ob->_1c == 0x1094 && !ob->_42) {
		F_9E5(0);
		ob->_42 = 1;
		return;
	}
	if (ob->_1c == 0x10d0 && !ob->_42) {
		F_9E5(1);
		ob->_42 = 1;
		return;
	}
	if (ob->_1c == 0x10b2 || ob->_1c == 0x10ee) ob->_42 = 0;
}
