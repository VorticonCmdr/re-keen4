/* K4_MOD07 F_CA65 @0xCA65, 312B. STATUS=BYTE-EXACT-MODULO-LINK. Idioms: g_c9a5 = g_c9a5 + expr (global accumulate via reg); ob->_16 = g_c9a5 = 0 (store order); unsigned g_a5ce compare (ja); signed _16 (jle/jge); ob->_1c is a state pointer (st*), st->_1c next; switch with early returns. */
#include <dos.h>
typedef unsigned word;
typedef struct st { word p0[14]; struct st *_1c; } st;
typedef struct { word p0[7]; word _0e; word p10[3]; int _16; word _18; word p1a[1]; st *_1c; word p1e[14]; word _3a; } objtype;
extern int g_a850, g_a852, g_c643, g_c641, g_c64b, g_c647, g_c645, g_cb3d, g_c9a5, g_7aee;
extern unsigned g_a5ce;
extern void F_1394(objtype *ob);
extern void F_1296(objtype *ob);
extern void F_1315(objtype *ob);
extern void F_13fe(objtype *ob, int a, int b);
void F_CA65(objtype *ob)
{
	if (g_cb3d) {
		if (!g_c64b && g_cb3d <= 9)
			F_1394(ob);
		else
			F_1296(ob);
		if (g_cb3d <= g_a5ce)
			g_cb3d = 0;
		else
			g_cb3d = g_cb3d - g_a5ce;
		if (!g_cb3d && ob->_1c->_1c)
			ob->_1c = ob->_1c->_1c;
	} else {
		if (g_7aee == 1)
			F_1315(ob);
		else
			F_1296(ob);
	}
	if (g_a850) {
		if (!ob->_16)
			ob->_0e = g_a850;
		F_13fe(ob, g_a850, 0x18);
	} else {
		g_c9a5 = g_c9a5 + ob->_16 * g_a5ce;
		if (ob->_16 > 0)
			ob->_0e = 1;
		else if (ob->_16 < 0)
			ob->_0e = -1;
	}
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
		ob->_1c = (st *)0x11a2;
	}
}
