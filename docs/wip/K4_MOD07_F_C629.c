/* K4_MOD07 F_C629 @0xC629, 379B. STATUS=BYTE-EXACT-MODULO-LINK. Idioms: index-first MK_FP(seg,idx<<1) immediate deref; MK_FP(seg,off)+hi-(di!=lo) pointer arithmetic (idiom 2); (char) cast for signed cwde read; di/si register order. F_0F13 takes 6 args (far ptr + 5 ints). */
#include <dos.h>
typedef unsigned char byte;
typedef unsigned word;
typedef struct { word p0[23]; word _2e; word p30[2]; word _34; } objtype;
extern unsigned g_a86b, g_a86d, g_a866;
extern byte _seg *g_c923;
extern word g_rowoff[];
extern void F_0F13(unsigned far *p, int a, int b, int c, int d, int e);
extern void F_09E5(int n);
void F_C629(objtype *ob)
{
	int x;
	unsigned tile;
	unsigned v;
	unsigned info;
	unsigned hi;
	unsigned lo;
	unsigned idx;
	unsigned far *mp;
	unsigned tile2;
	char c;
	unsigned di;
	unsigned si;
	idx = (g_rowoff[ob->_2e] >> 1) + ob->_34;
	tile = *(unsigned far *)MK_FP(g_a86b, idx << 1);
	v = tile + (char)g_c923[tile + 0x3942];
	info = *(unsigned far *)MK_FP(g_a86d, idx << 1);
	hi = info >> 8;
	lo = info & 0xff;
	x = g_c923[tile + 0x44a6];
	F_0F13(&v, 1, ob->_34, ob->_2e, 1, 1);
	F_09E5(0x15);
	if (x == 0xf) {
		for (di = lo; di < lo + 2; di++) {
			mp = (unsigned far *)MK_FP(g_a86b, g_rowoff[di] >> 1 << 1) + hi - (di != lo);
			for (si = hi - (di != lo); si < g_a866; si++) {
				tile2 = *mp++;
				c = g_c923[tile2 + 0x3942];
				if (!c) break;
				tile2 += c;
				F_0F13(&tile2, 1, si, di, 1, 1);
			}
		}
	} else {
		mp = (unsigned far *)MK_FP(g_a86d, g_rowoff[lo] >> 1 << 1) + hi;
		tile2 = *mp;
		*mp = tile2 ^ 0x1f;
	}
}
