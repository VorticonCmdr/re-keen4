/* K4_MOD07 F_C252 (@0xC252, 330B) -- BYTE-EXACT-MODULO-LINK (0 non-reloc diffs).
 * Idioms: map ptr built as (unsigned far *)g_a86b + (rowoff>>1) + col with g_a86b an `unsigned _seg *` (seg-first, keeps tile in DI/ob in SI);
 * tile read into a separate local; chain assigns g_c9a5=g_c9a3=0 / ob->_16=ob->_18=0 give the image store order; `v += g->field` with int field;
 * success-positive guard with inline early return, final fall-through block. Snd/other stubs are placeholders. */
#include <dos.h>
typedef unsigned char byte;
typedef unsigned word;
typedef struct { word p0[6]; word _0c; word p0e[5]; word _16; word _18; word p1a[1]; word _1c; word p1e[4]; word _26; word _28; word p2a[3]; word _32; word _34; word _36; } objtype;
typedef struct { word p0[10]; int _14; } other;
extern unsigned _seg *g_a86b; extern byte _seg *g_c923; extern word g_rowoff[];
extern int g_c64b, g_c649, g_c647, g_c645, g_a852, g_a850, g_c9a3, g_c9a5;
extern int g_a866; extern unsigned g_a5ce; extern other *g_7af0;
extern void Snd(int n);
void F_C252(objtype *ob)
{
	unsigned far *mp;
	int row; int v;
	unsigned tile;
	if (g_c64b != 0 && g_c649 == 0 && (ob->_36 & 7) == 1) {
		g_c649 = 1;
		row = ob->_32;
		mp = (unsigned far *)MK_FP(FP_SEG(g_a86b), 0) + (g_rowoff[row] >> 1) + ob->_34;
		tile = *mp;
		if (g_c923[tile + 0x2dde] != 0 || g_c923[tile + 0x1716] != 0 || g_c923[tile + 0x227a] != 0)
			return;
		mp += g_a866;
		tile = *mp;
		if (g_c923[tile + 0x2dde] != 0 || g_c923[tile + 0x1716] != 0 || g_c923[tile + 0x227a] != 0)
			return;
		v = (g_a5ce < 4 ? 4 : g_a5ce) << 4;
		if (g_7af0 != 0)
			v += g_7af0->_14;
		ob->_28 += v;
		g_7af0 = 0;
		ob->_0c += v;
		g_c9a5 = g_c9a3 = 0;
		ob->_1c = 0x11a2;
		ob->_16 = ob->_18 = 0;
		Snd(0x14);
		return;
	}
	if (g_a852 == 1 && g_a850 == 0 && (g_c64b == 0 || g_c649 != 0)
		&& (g_c647 == 0 || g_c645 != 0))
		return;
	ob->_1c = 0xc98;
}
