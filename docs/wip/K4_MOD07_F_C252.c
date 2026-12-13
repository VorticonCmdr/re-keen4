/* K4_MOD07 F_C252 (@0xC252, 330B) -- BYTE-EXACT-MODULO-LINK (0 non-reloc diffs).
 * Idioms: map ptr built as (unsigned far *)g_a86b + (rowoff>>1) + col with g_a86b an `unsigned _seg *` (seg-first, keeps tile in DI/ob in SI);
 * tile read into a separate local; chain assigns g_c9a5=g_c9a3=0 / ob->_16=ob->_18=0 give the image store order; `v += g->field` with int field;
 * success-positive guard with inline early return, final fall-through block. Snd/other stubs are placeholders. */
#include "k4_m7.h"
typedef struct { word p0[10]; int _14; } other;
extern void Snd(int n);
void F_C252(objtype *ob)
{
	unsigned far *mp;
	int row; int v;
	unsigned tile;
	if (g_c64b != 0 && g_c649 == 0 && (ob->_36 & 7) == 1) {
		g_c649 = 1;
		row = ob->_32;
		mp = (unsigned far *)(unsigned _seg *)g_a86b + (g_rowoff[row] >> 1) + ob->_34;
		tile = *mp;
		if (g_c923[tile + 0x2dde] != 0 || g_c923[tile + 0x1716] != 0 || g_c923[tile + 0x227a] != 0)
			return;
		mp += g_a866;
		tile = *mp;
		if (g_c923[tile + 0x2dde] != 0 || g_c923[tile + 0x1716] != 0 || g_c923[tile + 0x227a] != 0)
			return;
		v = ((unsigned)g_a5ce < 4 ? 4 : (unsigned)g_a5ce) << 4;
		if (g_7af0 != 0)
			v += ((other *)g_7af0)->_14;
		ob->_28 += v;
		g_7af0 = 0;
		ob->_0c += v;
		g_c9a5 = g_c9a3 = 0;
		ob->_1c = (statetype *)0x11a2;
		ob->_16 = ob->_18 = 0;
		Snd(0x14);
		return;
	}
	if (g_a852 == 1 && g_a850 == 0 && (g_c64b == 0 || g_c649 != 0)
		&& (g_c647 == 0 || g_c645 != 0))
		return;
	ob->_1c = (statetype *)0xc98;
}
