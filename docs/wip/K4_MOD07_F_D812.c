/* F_D812 @0xD812 185B -- BYTE-EXACT-MODULO-LINK (aligned, 0 non-reloc). Idioms: else-if chain falling into a shared unconditional tail call F_1629; backward near stub F_13E9; g_c9a5=g_a5ce*-8 imul. */
#include <dos.h>
typedef unsigned word;
typedef struct {
	word p0[5]; word _0a; word _0c; word _0e; word pf[3]; word _16; word _18; word p1a[2]; word _1e; word _20; word p22[10]; word _36; word p38[3]; word _3e; word p40[3]; word _46;
} objtype;
extern int g_a5ce, g_c9a5, g_c9a3, g_cb3d;
extern void far F_9E5(int);
extern void far F_120A(objtype *, int);
extern void far F_6A5(objtype *);
extern void far F_1629(void *, int, int, int, int, int);
void F_13E9(void) {}
void F_D812(objtype *ob)
{
	if (ob->_36 == 0) {
		F_9E5(0x14);
		ob->_16 = ob->_0e << 3;
		ob->_18 = 0;
		F_120A(ob, 0x11a2);
		g_cb3d = 0;
	} else if ((ob->_36 & 0xfff8) == 8) {
		F_13E9();
	} else if (ob->_36 == 0x29) {
		g_c9a5 = g_a5ce << 3;
		g_c9a3 = 0;
		ob->_3e = 0;
		F_6A5(ob);
	} else if (ob->_36 == 0x31) {
		g_c9a5 = g_a5ce * -8;
		g_c9a3 = 0;
		ob->_3e = 0;
		F_6A5(ob);
	}
	F_1629((char *)ob + 0x46, ob->_0a, ob->_0c, ob->_1e, 0, ob->_20);
}
