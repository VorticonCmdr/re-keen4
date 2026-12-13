/* K4_MOD07 F_CB9D @0xCB9D, 166B. STATUS=BYTE-EXACT-MODULO-LINK. Idioms: switch(g_a852) -1/0/1; long copy g_cb39=g_a5ca. NOTE: fdiff flags 1 non-reloc (mov [2],ax vs [0xcb3b],ax) = harness regex quirk, a pure reloc (hi word of long). */
#include <dos.h>
typedef unsigned word;
typedef struct { word p0[3]; word _06; word p8[3]; word _0e; word _10; word p12[2]; word _16; word _18; word p1a[1]; word _1c; } objtype;
extern int g_a850, g_a852, g_c643, g_c641, g_c64b, g_c649, g_cb3d;
extern int g_tab13d0[];
extern long g_a5ca;
extern long g_cb39;
extern void F_09E5(int n);
void F_CB9D(objtype *ob)
{
	if (g_a850)
		ob->_0e = g_a850;
	if (g_c643 && !g_c641) {
		g_c641 = 1;
		switch (g_a852) {
		case -1: ob->_1c = 0x101c; break;
		case 0: ob->_1c = 0xfe0; break;
		case 1: ob->_1c = 0x1058; break;
		}
	}
	if (g_c64b && !g_c649) {
		g_c649 = 1;
		F_09E5(2);
		ob->_16 = g_tab13d0[g_a850];
		ob->_18 = -0x14;
		ob->_06 = 1;
		g_cb3d = 10;
		ob->_1c = 0x1166;
		ob->_10 = 1;
		g_cb39 = g_a5ca;
	}
}
