#include <dos.h>
typedef unsigned char byte; typedef unsigned word;
typedef struct {
	word p0[3]; word _06; word p8[3]; word _0e; word p10[3]; word _16;
	word p18[4]; word _20;
} objtype;
extern int g_c9a5, g_c9a3, g_a5ce, g_7af2;
extern void far F_6_1315(objtype *ob);
extern int far F_6_1260(objtype *ob);
void F_CE41(objtype *ob) { ob->_06 = 1; }
void F_D0BA(objtype *ob) { if (ob->_0e == 1) g_c9a5 = 0x80; else g_c9a3 = 0xff80; }
void F_D0D9(objtype *ob) { if (ob->_0e == 1) { g_c9a5 = 0x80; g_c9a3 = 0xff80; } else { g_c9a5 = 0xff80; g_c9a3 = 0xff80; } }
void F_D104(objtype *ob) { g_c9a3 = 0xff80; }
void F_D10F(objtype *ob) { ob->_06 = 1; ob->_20 = 1; g_c9a3 = 0x80; }
void F_D129(objtype *ob) {
	F_6_1315(ob);
	g_c9a5 = ob->_16 * g_a5ce;
	if (F_6_1260(ob) == 0)
		g_7af2 = 1;
}
