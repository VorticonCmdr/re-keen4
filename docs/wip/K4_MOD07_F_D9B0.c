/* F_D9B0 @0xD9B0 825B -- BYTE-EXACT-MODULO-LINK (aligned, 0 non-reloc). Idioms: unsigned cast flips add->sub ((unsigned)x - const); mapptr = MK_FP(seg,(rowoff>>1)<<1) + col single expr; && chain of byte-table tests; shared-zero stores; backward stub F_13E9; all paths fall to the common F_1629 tail call. */
typedef unsigned word;
typedef unsigned char byte;
#include <dos.h>
typedef struct {
	int _00,_02,_04,_06,_08,_0a,_0c,_0e,_10,_12,_14,_16,_18,_1a,_1c,_1e,_20,_22,_24,_26,_28,_2a,_2c,_2e,_30,_32,_34,_36,_38,_3a,_3c,_3e,_40,_42,_44;
	int p46[2];
} objtype;
extern int g_a850,g_c6ad,g_cb3d,g_a866;
extern unsigned _seg *g_a86b;
extern byte _seg *g_c923;
extern word g_rowoff[];
extern void far F_9E5(int);
extern void far F_120A(objtype *ob,int st);
extern void far F_1629(int *,int,int,int,int,int);
void F_13E9(void){}
void F_D9B0(objtype *ob)
{
	unsigned far *mapptr;
	unsigned a, b, c;
	int tile;

	if ((ob->_38 && ob->_0e == -1) || (ob->_3c && ob->_0e == 1))
		ob->_16 = 0;
	if (ob->_3a) {
		if (ob->_3a == 0x11) {
			ob->_0c -= 0x20;
			ob->_24 -= 0x20;
			ob->_16 = 0;
			ob->_0a = (unsigned)(ob->_34 << 8) - 0x20;
		} else if (!g_c6ad) {
			F_9E5(0xf);
			if (ob->_3a > 1) {
				ob->_18 += 0x10;
				if (ob->_18 < 0) ob->_18 = 0;
			} else
				ob->_18 = 0;
			g_cb3d = 0;
		}
	}
	if (ob->_36) {
		ob->_14 = 0;
		if ((ob->_36 & 0xfff8) == 8) {
			F_13E9();
		} else if (ob->_36 == 0x19 && g_cb3d) {
		} else {
			ob->_3e = ob->_40 = 0;
			if (ob->_1c == 0x11de)
				F_120A(ob, 0xd6a);
			else if (ob->_1c == 0x1238)
				F_120A(ob, 0xda6);
			else if (g_a850)
				F_120A(ob, 0x1094);
			else
				F_120A(ob, 0x98c);
			F_9E5(3);
		}
	} else if (ob->_14 > 0) {
		a = ob->_24 - ob->_14;
		b = (((unsigned)ob->_24 - 0x40) & 0xff00) + 0x40;
		c = (b >> 8) - 1;
		if (a < b && ob->_24 >= b) {
			if (g_a850 == -1) {
				mapptr = (unsigned far *)MK_FP(g_a86b, (g_rowoff[c] >> 1) << 1) + ob->_2c;
				if (ob->_38) mapptr--;
				tile = *mapptr;
				if (!g_c923[tile + 0x1716] && !g_c923[tile + 0x2dde] && !g_c923[tile + 0xbb2] && !g_c923[tile + 0x227a]
					&& g_c923[mapptr[g_a866] + 0x1716] && g_c923[mapptr[g_a866] + 0xbb2]) {
					ob->_0e = -1;
					ob->_06 = 0;
					ob->_0a = (ob->_0a & 0xff00) + 0x80;
					ob->_0c = b - 0x40;
					ob->_18 = ob->_14 = 0;
					F_120A(ob, 0x12ec);
				}
			} else if (g_a850 == 1) {
				mapptr = (unsigned far *)MK_FP(g_a86b, (g_rowoff[c] >> 1) << 1) + ob->_30;
				if (ob->_3c) mapptr++;
				tile = *mapptr;
				if (!g_c923[tile + 0x1716] && !g_c923[tile + 0x2dde] && !g_c923[tile + 0xbb2] && !g_c923[tile + 0x227a]
					&& g_c923[mapptr[g_a866] + 0x2dde] && g_c923[mapptr[g_a866] + 0xbb2]) {
					ob->_0e = 1;
					ob->_06 = 0;
					ob->_0a = (ob->_0a & 0xff00) + 0x100;
					ob->_0c = b - 0x40;
					ob->_18 = ob->_14 = 0;
					F_120A(ob, 0x12ec);
				}
			}
		}
	}
	F_1629(ob->p46, ob->_0a, ob->_0c, ob->_1e, 0, ob->_20);
}
