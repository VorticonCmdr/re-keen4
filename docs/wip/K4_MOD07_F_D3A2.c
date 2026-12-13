/* F_D3A2 @0xD3A2 155B -- BYTE-EXACT-MODULO-LINK except the known 1-byte switch jump-table align pad
 * (mine 154B vs image 155B; code 0..0x81 identical, table entries identical). Link-verify at Stage 6.
 * Idioms: switch cases 9,10,0xe share F_D159() (same-module call -> push cs;call near); chain assign
 * g_cb3d = ob->_16 = ob->_18 = 0 (right-to-left store order). */
#include <dos.h>
typedef struct { int _0; int p2[2]; int _6; int pa[0xa]; int _16; int _18; int p1a[3]; int _20; } objtype;
extern int g_cb3d;
extern void F_6_120a(objtype *ob, int a);
extern void F_6_0d33(objtype *a, objtype *b);
extern void F_6_0da0(objtype *a, objtype *b, int c);
void F_D159(void){}
void F_D3A2(objtype *ob, objtype *o2)
{
	switch (o2->_0) {
	case 0x14:
		ob->_6 = 1;
		F_6_120a(ob, 0x11a2);
		g_cb3d = ob->_16 = ob->_18 = 0;
		F_6_0d33(ob, o2);
		return;
	case 9: case 10: case 0xe:
		F_D159();
		return;
	case 0xf:
		ob->_20 = 1;
		ob->_6 = 1;
		F_6_120a(ob, 0x11a2);
		g_cb3d = ob->_16 = ob->_18 = 0;
		F_6_0da0(ob, o2, 0);
		return;
	}
}
