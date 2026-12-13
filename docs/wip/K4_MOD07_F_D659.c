/* K4_MOD07 F_D659 @0xD659..0xD7EB (402B incl. 52B jump table; range end 0xD812 also holds separate F_D7EB, see K4_MOD07_F_D7EB.c). STATUS=LOGIC-COMPLETE: all code byte-identical; only diffs are the switch jump-table words (harness disassembles table as code; verified manually: table entries equal image entries once the 3 same-module calls (1 byte each shorter in image) are accounted for). Idioms: if(cb37==1) cb37=0 is unbraced (loop unconditional); MK_FP(...)+col single statement; signed int y/di (add 0xffc0), word info (unfolded sub 7); y++, mapptr+=stride in for-incr; if/else with return in then to get double jmp. */
#include <dos.h>
typedef unsigned word;
typedef unsigned char byte;
typedef struct { word p0[5]; word _0a; word p0c[8]; word _1c; word p1e[7]; word _2c; word _2e; word _30; word _32; word p34[1]; word _36; word p38[3]; word _3e; } objtype;
extern int g_cb37, g_a866, g_7ae2[];
extern word g_rowoff[];
extern unsigned _seg *g_a86b;
extern byte _seg *g_c923;
extern void F_D159(void);
extern void F_D5AF(int a, int b);
extern void F_D4E5(int a, int b, int c);
extern void F_120a(objtype *ob, int s);
void F_D659(objtype *ob)
{
	int y;
	unsigned far *mapptr;
	int stride;
	word info;
	int t;
	int di;
	if (g_cb37 == 1)
		g_cb37 = 0;
	{
		mapptr = (unsigned far *)MK_FP(g_a86b, (g_rowoff[ob->_2e] >> 1) << 1) + ob->_2c;
		stride = g_a866 - (ob->_30 - ob->_2c + 1);
		for (y = ob->_2e; ob->_32 >= y; y++, mapptr += stride) {
			for (di = ob->_2c; ob->_30 >= di; di++, mapptr++) {
				if (info = g_c923[*mapptr + 0x44a6] & 0x7f) {
					switch (info) {
					case 3: F_D159(); break;
					case 4: F_D5AF(di, y); break;
					case 7: case 8: case 9: case 10:
						if (ob->_32 != y) return;
						if (!ob->_36) return;
						if (ob->_1c == 0xe1e) return;
						if (!g_7ae2[info - 7]) return;
						t = (di << 8) - 0x40;
						if (ob->_0a != t) {
							ob->_3e = t;
							ob->_1c = 0xe3c;
							return;
						} else {
							g_7ae2[info - 7]--;
							F_120a(ob, 0xe1e);
						}
						break;
					case 16:
						if (!g_cb37) g_cb37 = 1;
						break;
					case 21: case 22: case 23: case 24: case 25: case 26: case 27: case 28:
						F_D4E5(di, y, info - 21 + 4);
						break;
					}
				}
			}
		}
	}
}
