/* K4_MOD07 F_CA39 @0xCA39, 44B. STATUS=BYTE-EXACT-MODULO-LINK. Idioms: plain stores/imul by 6; sound call F_09E5(7) is an extern far fn (mod 18:09E5). */
#include <dos.h>
typedef unsigned word;
typedef struct { word p0[12]; word _18; word p1a[1]; word _1c; } objtype;
extern int g_c9a3, g_cb3d;
extern void F_09E5(int n);
void F_CA39(objtype *ob)
{
	ob->_18 = -0x30;
	g_c9a3 = ob->_18 * 6;
	g_cb3d = 0x18;
	F_09E5(7);
}
