/* F_CE50 @0xCE50 181B -- BYTE-EXACT-MODULO-LINK (aligned, 0 non-reloc). Idioms: if/else with || on a852==-1 / _0e==a850; far map read inline; byte tinf &0x80 via byte _seg*; early return leaves dead retf. */
typedef unsigned word;
typedef unsigned char byte;
#include <dos.h>
typedef struct {
	int p0[3]; int _6; int p1[4]; int _0e; int pf[4]; int _1c; int pb; int _20; int p2[5]; word _2c; word _2e; word _30;
} objtype;
extern int g_a850,g_a852,g_c9a3;
extern unsigned _seg *g_a86b;
extern byte _seg *g_c923;
extern word g_rowoff[];
void F_CE50(objtype *ob)
{
	word tile;
	if (g_a852 == -1 || ob->_0e == g_a850) {
		ob->_1c = 0x1328;
		if (ob->_0e == 1)
			tile = *((unsigned far *)MK_FP(g_a86b, (g_rowoff[ob->_2e - 1] >> 1) << 1) + ob->_30);
		else
			tile = *((unsigned far *)MK_FP(g_a86b, (g_rowoff[ob->_2e - 1] >> 1) << 1) + ob->_2c);
		if (ob->_0e == 1) g_c9a3 = 0xff00; else g_c9a3 = 0xff80;
		if (!(g_c923[tile + 0x44a6] & 0x80)) {
			ob->_20 = 3;
			return;
		}
	} else {
		if (g_a852 == 1 || (g_a850 && ob->_0e != g_a850)) {
			ob->_1c = 0x11a2;
			ob->_6 = 1;
		}
	}
}
