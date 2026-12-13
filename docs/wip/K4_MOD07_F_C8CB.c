/* K4_MOD07 F_C8CB @0xC8CB, 366B. STATUS=BYTE-EXACT-MODULO-LINK. Idioms: unsigned g_a5ce compare; g_cb3d = g_cb3d - g_a5ce (load to reg); ob->_16 = g_c9a5 = 0 store order; ob->_1c state ptr (st*); F_BDC2 same-module near call (stub defined in file for compile only, real body in K4_MOD07_F_BDC2.c). */
#include <dos.h>
typedef unsigned word;
typedef struct st { word p0[14]; struct st *_1c; } st;
typedef struct { word p0[7]; word _0e; word p10[3]; int _16; int _18; word p1a[1]; st *_1c; word p1e[14]; word _3a; } objtype;
extern int g_a850, g_a852, g_c643, g_c641, g_c64b, g_c647, g_c645, g_cb3d, g_c9a5, g_7aee, g_c6ad, g_c649, g_c9a3;
extern unsigned g_a5ce;
extern void F_158f(objtype *ob);
extern void F_1296(objtype *ob);
extern void F_1315(objtype *ob);
extern void F_13fe(objtype *ob, int a, int b);
void F_BDC2(objtype *ob){}
void F_C8CB(objtype *ob)
{
	if (g_c6ad && g_c64b) {
		ob->_18 = -0x28;
		g_cb3d = 0x12;
		g_c649 = 1;
	}
	if (g_cb3d) {
		if (g_cb3d <= g_a5ce) {
			g_c9a3 = ob->_18 * g_cb3d;
			g_cb3d = 0;
		} else {
			g_c9a3 = ob->_18 * g_a5ce;
			if (!g_c6ad)
				g_cb3d = g_cb3d - g_a5ce;
		}
		if (!g_c64b)
			g_cb3d = 0;
		if (!g_cb3d && ob->_1c->_1c)
			ob->_1c = ob->_1c->_1c;
	} else {
		if (g_7aee == 1)
			F_1315(ob);
		else
			F_1296(ob);
		if (ob->_18 > 0 && ob->_1c != (st *)0x11a2 && ob->_1c != (st *)0x11c0)
			ob->_1c = ob->_1c->_1c;
	}
	if (g_a850) {
		ob->_0e = g_a850;
		F_13fe(ob, g_a850 << 1, 0x18);
	} else
		F_158f(ob);
	if (ob->_3a == 0x11)
		ob->_16 = g_c9a5 = 0;
	if (g_c643 && !g_c641) {
		g_c641 = 1;
		switch (g_a852) {
		case -1: ob->_1c = (st *)0x1238; return;
		case 0: ob->_1c = (st *)0x11de; return;
		case 1: ob->_1c = (st *)0x1292; return;
		}
	}
	if (g_c647 && !g_c645) {
		g_c645 = 1;
		ob->_1c = (st *)0x112a;
		g_cb3d = 0;
		return;
	}
	if (g_a852 == -1)
		F_BDC2(ob);
}
