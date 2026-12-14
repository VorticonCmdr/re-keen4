/* K4_MOD07.C -- Keen 4 module 7 (object physics/think). Assembled from
 * 43 individually byte-exact drafts; see docs/wip/MOD07_ASSEMBLY_SPEC.md. */
#include "k4_m7.h"
typedef struct { word p0[10]; int _14; } other;   /* g_7af0 target */
extern int g_13dc[], g_140c[], g_13f4[], g_13d4[], g_7ae2[];
extern int g_98c, g_98e, g_11a2;
int nopanflag;		/* 0x7B60 tentative def; MOD01 refs via ID_VW.H extern -> placed high in MOD01 region */

/* cross-module callees (real prototypes; far-ptr params required) */
extern void far M1_0223(char *s);
extern void far M4_1897(objtype *ob);
extern void far M4_1E03(int a);
extern void far M4_1E7D(objtype *ob);
extern void far M4_1EE4(int a);
extern void far M6_06A5(objtype *ob);
extern void far M6_0B49(objtype *ob);
extern void far M6_0D33(objtype *a, objtype *b);
extern void far M6_0DA0(objtype *a, objtype *b, int c);
extern void far M6_118C(objtype *ob, int a);
extern void far M6_120A(objtype *ob, int s);
extern int  far M6_1260(objtype *ob);
extern void far M6_1296(objtype *ob);
extern void far M6_1315(objtype *ob);
extern void far M6_1394(objtype *ob);
extern void far M6_13FE(objtype *ob, int a, int b);
extern void far M6_158F(objtype *ob);
extern void far M8_0C78(int a, int b, int c);
extern void far M9_0647(void);
extern void far M9_07DB(void);
extern void far M10_0212(int a, int b);
extern void far M14_08B6(void);
extern void far M16_0D44(void);
extern void far M16_0F13(void far *s, int a, int b, int c, int d, int e);
extern void far M16_1629(void *p, int a, int b, int c, int d, int e);
extern void far M18_09E5(int n);
extern int  far M21_0038(void);

/* same-module forward prototypes */
void F_BD7E(int a, int b, int c);
int F_BDC2(objtype *ob);
int F_BEA7(objtype *ob);
void F_BFA4(objtype *ob);
void F_BFBC(objtype *ob);
void F_BFD5(objtype *ob);
void F_C105(objtype *ob);
void F_C1CC(objtype *ob);
void F_C20A(objtype *ob);
void F_C252(objtype *ob);
void F_C39C(objtype *ob);
void F_C548(objtype *ob);
void F_C5B2(objtype *ob);
void F_C629(objtype *ob);
void F_C7A4(objtype *ob);
void F_C8CB(objtype *ob);
void F_CA39(objtype *ob);
void F_CA65(objtype *ob);
void F_CB9D(objtype *ob);
void F_CC43(objtype *ob);
void F_CCF9(objtype *ob);
void F_CD8C(objtype *ob);
void F_CE41(objtype *ob);
void F_CE50(objtype *ob);
void F_CF05(objtype *ob);
void F_D0BA(objtype *ob);
void F_D0D9(objtype *ob);
void F_D104(objtype *ob);
void F_D10F(objtype *ob);
void F_D129(objtype *ob);
void F_D159(void);
void F_D219(objtype *ob, objtype *o2);
void F_D3A2(objtype *ob, objtype *o2);
void F_D43D(objtype *ob);
void F_D4E5(int x, int y, unsigned t);
void F_D5AF(int x, int y);
void F_D659(objtype *ob);
void F_D7EB(objtype *ob);
void F_D812(objtype *ob);
void F_D8CB(objtype *ob);
void F_D9B0(objtype *ob);
void F_DCE9(objtype *ob);
void F_DDD9(objtype *ob);

/* ---- F_BD7E (@0xBD7E) ---- */
void F_BD7E(int a, int b, int c)
{
	g_a858->_00 = 2;
	g_a858->_02 = 2;
	g_a858->_20 = 1;
	g_a858->_0a = a << 8;
	g_a858->_0c = (b << 8) + 0xff0f;
	g_a858->_0e = c;
	g_a858->_10 = 1;
	M6_118C(g_a858, 0x98c);
}

/* ---- F_BDC2 (@0xBDC2) ---- */
int F_BDC2(objtype *ob)
{
	unsigned far *mapptr;

	if (lasttimecount < g_cb39)
		g_cb39 = 0;
	else if (lasttimecount - g_cb39 < 0x13)
		return 0;

	if (g_a852 == -1)
		mapptr = (unsigned far *)MK_FP(mapsegs[1], (mapbwidthtable[(ob->_24 + 0x60) >> 8] >> 1) << 1);
	else
		mapptr = (unsigned far *)MK_FP(mapsegs[1], (mapbwidthtable[(unsigned)ob->_32 + 1] >> 1) << 1);
	mapptr += ob->_34;

	if ((tinf[*mapptr + 0x44a6] & 0x7f) == 1) {
		ob->_0a = ((ob->_34 - 1) << 8) + 0x80;
		g_c9a5 = 0;
		g_c9a3 = g_a852 << 5;
		ob->_06 = 0;
		ob->_1c = (statetype *)0xef0;
		return 1;
	}
	return 0;
}

/* ---- F_BEA7 (@0xBEA7) ---- */
int F_BEA7(objtype *ob)
{
	int tile, tile2, target;

	tile = tinf[*((unsigned far *)MK_FP(mapsegs[1], (mapbwidthtable[ob->_2e] >> 1) << 1) + ob->_34) + 0x44a6];
	if (tile == 5 || tile == 6 || tile == 0xf) {
		target = ((unsigned)ob->_34 << 8) - 0x40;
		if (ob->_0a != target) {
			ob->_3e = target;
			ob->_1c = (statetype *)0xe3c;
		} else
			ob->_1c = (statetype *)0xde2;
		g_c63f = 1;
		return 1;
	}
	if (tile == 2 || tile == 0x20) {
		target = (ob->_34 << 8) + 0x60;
		tile2 = tinf[*((unsigned far *)MK_FP(mapsegs[1], (mapbwidthtable[ob->_2e] >> 1) << 1) + ob->_34 - 1) + 0x44a6];
		if (tile2 == 2 || tile2 == 0x20)
			target -= 0x100;
		if (ob->_0a != target) {
			ob->_3e = target;
			ob->_1c = (statetype *)0xe3c;
		} else {
			g_c653 = 0x6e;
			ob->_1c = (statetype *)0xe5a;
			ob->_20 = 0;
		}
		g_c63f = 1;
		return 1;
	}
	return 0;
}

/* ---- F_BFA4 (@0xBFA4) ---- */
void F_BFA4(objtype *ob) { M18_09E5(0); ob++; }

/* ---- F_BFBC (@0xBFBC) ---- */
void F_BFBC(objtype *ob) { M18_09E5(1); ob++; }

/* ---- F_BFD5 (@0xBFD5) ---- */
void F_BFD5(objtype *ob)
{
	if (g_a850) {
		ob->_1c = (statetype *)0x1094;
		F_C39C(ob);
		g_c9a5 = ob->_0e * ob->_1c->_0c * tics / 4;
		return;
	}
	if (g_c643 && !g_c641) {
		g_c641 = 1;
		if (g_a852 == -1) ob->_1c = (statetype *)0xda6; else ob->_1c = (statetype *)0xd6a;
		return;
	}
	if (g_c64b && !g_c649) {
		g_c649 = 1;
		M18_09E5(2);
		ob->_16 = 0; ob->_18 = -0x28; g_c9a3 = 0; g_cb3d = 0x12;
		ob->_1c = (statetype *)0x1166;
		return;
	}
	if (g_c647 && !g_c645) {
		g_c645 = 1;
		M18_09E5(2);
		ob->_1c = (statetype *)0x110c; ob->_16 = 0; ob->_18 = -0x30; g_c9a3 = 0; g_cb3d = 0x18;
		return;
	}
	switch (g_a852) {
	case -1:
		if (!F_BDC2(ob)) {
			if (g_c63f || !F_BEA7(ob)) ob->_1c = (statetype *)0xc02;
		}
		break;
	case 1:
		if (!F_BDC2(ob)) ob->_1c = (statetype *)0xc3e;
		break;
	}
}

/* ---- F_C105 (@0xC105) ---- */
void F_C105(objtype *ob)
{
	if (g_a854 == 8 && !g_c64b && !g_c647 && g_c643) {
		ob->_3e = ob->_40 = 0;
		ob->_1c = (statetype *)0x98c;
		F_BFD5(ob);
		return;
	}
	if ((ob->_36 & 0xfff8) != 0x18)
		ob->_3e = ob->_3e + tics;
	switch (ob->_40) {
	case 0:
		if (ob->_3e > 200) { ob->_40++; ob->_1c = (statetype *)0x9aa; ob->_3e = 0; }
		break;
	case 1:
		if (ob->_3e > 300) {
			ob->_40++; ob->_3e = 0;
			if (g_cb37 == 1) { g_cb37 = 2; ob->_1c = (statetype *)0xa7c; }
			else ob->_1c = (statetype *)0x9c8;
		}
		break;
	case 2:
		if (ob->_3e > 700) { ob->_40++; ob->_1c = (statetype *)0xad6; ob->_3e = 0; }
		break;
	}
}

/* ---- F_C1CC (@0xC1CC) ---- */
void F_C1CC(objtype *ob)
{
	if (g_7af4) g_7af2 = 8;
	M14_08B6();
	if (g_a854 == 8 && !g_c64b && g_c647) {
		ob->_3e = ob->_40 = 0;
		ob->_1c = (statetype *)0xba8;
	}
}

/* ---- F_C20A (@0xC20A) ---- */
void F_C20A(objtype *ob)
{
	if (g_a852 == -1 && g_a850 == 0 && (g_c64b == 0 || g_c649 != 0)
		&& (g_c647 == 0 || g_c645 != 0) && g_c643 == 0)
		return;
	ob->_1c = (statetype *)0x98c;
	F_BFD5(ob);
}

/* ---- F_C252 (@0xC252) ---- */
void F_C252(objtype *ob)
{
	unsigned far *mp;
	int row; int v;
	unsigned tile;
	if (g_c64b != 0 && g_c649 == 0 && (ob->_36 & 7) == 1) {
		g_c649 = 1;
		row = ob->_32;
		mp = (unsigned far *)(unsigned _seg *)mapsegs[1] + (mapbwidthtable[row] >> 1) + ob->_34;
		tile = *mp;
		if (tinf[tile + 0x2dde] != 0 || tinf[tile + 0x1716] != 0 || tinf[tile + 0x227a] != 0)
			return;
		mp += mapwidth;
		tile = *mp;
		if (tinf[tile + 0x2dde] != 0 || tinf[tile + 0x1716] != 0 || tinf[tile + 0x227a] != 0)
			return;
		v = ((unsigned)tics < 4 ? 4 : (unsigned)tics) << 4;
		if (g_7af0 != 0)
			v += ((other *)g_7af0)->_14;
		ob->_28 += v;
		g_7af0 = 0;
		ob->_0c += v;
		g_c9a5 = g_c9a3 = 0;
		ob->_1c = (statetype *)0x11a2;
		ob->_16 = ob->_18 = 0;
		M18_09E5(0x14);
		return;
	}
	if (g_a852 == 1 && g_a850 == 0 && (g_c64b == 0 || g_c649 != 0)
		&& (g_c647 == 0 || g_c645 != 0))
		return;
	ob->_1c = (statetype *)0xc98;
}

/* ---- F_C39C (@0xC39C) ---- */
void F_C39C(objtype *ob)
{
	int tmp;
	if (!g_a850) {
		ob->_1c = (statetype *)0x98c;
		F_BFD5(ob);
		return;
	}
	ob->_0e = g_a850;
	switch (g_a852) {
	case -1:
		if (!(F_BDC2(ob) || g_c63f || F_BEA7(ob))) break;
		return;
	case 1:
		if (!F_BDC2(ob)) break;
		return;
	}
	if (g_c643 && !g_c641) {
		g_c641 = 1;
		if (g_a852 == -1) ob->_1c = (statetype *)0xda6; else ob->_1c = (statetype *)0xd6a;
		return;
	}
	if (g_c64b && !g_c649) {
		g_c649 = 1;
		M18_09E5(2);
		ob->_16 = ob->_0e << 4; ob->_18 = -0x28; g_c9a5 = g_c9a3 = 0; g_cb3d = 0x12;
		ob->_1c = (statetype *)0x1166;
	}
	if (g_c647 && !g_c645) {
		g_c645 = 1;
		ob->_1c = (statetype *)0x110c;
		M18_09E5(2);
		ob->_16 = ob->_0e << 4; ob->_18 = -0x30; g_c9a5 = 0; g_cb3d = 0x18;
		return;
	}
	tmp = ((int *)&g_13be)[ob->_36 & 7] * tics;
	g_c9a5 += tmp;
	if (ob->_1c == (statetype *)0x1094 && !ob->_42) {
		M18_09E5(0);
		ob->_42 = 1;
		return;
	}
	if (ob->_1c == (statetype *)0x10d0 && !ob->_42) {
		M18_09E5(1);
		ob->_42 = 1;
		return;
	}
	if (ob->_1c == (statetype *)0x10b2 || ob->_1c == (statetype *)0x10ee) ob->_42 = 0;
}

/* ---- F_C548 (@0xC548) ---- */
void F_C548(objtype *ob)
{
	int dy;
	dy = ob->_3e - ob->_0a;
	if (dy < 0) {
		g_c9a5 = g_c9a5 - (tics << 4);
		if (g_c9a5 > dy)
			return;
	} else if (dy > 0) {
		g_c9a5 = g_c9a5 + (tics << 4);
		if (g_c9a5 < dy)
			return;
	}
	g_c9a5 = dy;
	ob->_3e = 0;
	if (!F_BEA7(ob))
		ob->_1c = (statetype *)0x98c;
}

/* ---- F_C5B2 (@0xC5B2) ---- */
void F_C5B2(objtype *ob)
{
	unsigned far *mapptr;
	word tile;
	mapptr = (unsigned far *)MK_FP(mapsegs[2], (mapbwidthtable[ob->_32] >> 1) << 1) + ob->_2c;
	tile = *mapptr;
	ob->_0c = ((tile & 0xff) << 8) - 0x100 + 0xf;
	ob->_0a = (tile >> 8) << 8;
	ob->_20 = 1;
	ob->_06 = 0;
	M6_120A(ob, ob->_1c->_1c);
	ob->_06 = 1;
	M4_1897(ob);
}

/* ---- F_C629 (@0xC629) ---- */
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
	idx = (mapbwidthtable[ob->_2e] >> 1) + ob->_34;
	tile = *(unsigned far *)MK_FP(mapsegs[1], idx << 1);
	v = tile + (char)tinf[tile + 0x3942];
	info = *(unsigned far *)MK_FP(mapsegs[2], idx << 1);
	hi = info >> 8;
	lo = info & 0xff;
	x = tinf[tile + 0x44a6];
	M16_0F13(&v, 1, ob->_34, ob->_2e, 1, 1);
	M18_09E5(0x15);
	if (x == 0xf) {
		for (di = lo; di < lo + 2; di++) {
			mp = (unsigned far *)MK_FP(mapsegs[1], mapbwidthtable[di] >> 1 << 1) + hi - (di != lo);
			for (si = hi - (di != lo); si < mapwidth; si++) {
				tile2 = *mp++;
				c = tinf[tile2 + 0x3942];
				if (!c) break;
				tile2 += c;
				M16_0F13(&tile2, 1, si, di, 1, 1);
			}
		}
	} else {
		mp = (unsigned far *)MK_FP(mapsegs[2], mapbwidthtable[lo] >> 1 << 1) + hi;
		tile2 = *mp;
		*mp = tile2 ^ 0x1f;
	}
}

/* ---- F_C7A4 (@0xC7A4) ---- */
void F_C7A4(objtype *ob)
{
	word a;
	word b;
	word c;
	word d;
	word idx;
	word far *ptr;
	word val;
	int i;
	idx = (mapbwidthtable[ob->_32] >> 1) + ob->_34;
	a = ((unsigned _seg *)mapsegs[1])[idx] + 0x12;
	b = ((unsigned _seg *)mapsegs[2])[idx];
	c = b >> 8;
	d = b & 0xff;
	M16_0F13(&a, 1, ob->_34, ob->_32, 1, 1);
	M18_09E5(0x12);
	M4_1E03(0);
	g_a85a->_0a = c;
	g_a85a->_0c = d;
	if (c > mapwidth || c < 2 || d > mapheight || d < 2)
		M1_0223((char *)0x1426);
	ptr = (word far *)MK_FP(mapsegs[1], ((mapbwidthtable[d] >> 1) << 1)) + c;
	val = *ptr;
	i = 1;
	ptr += mapwidth;
	while (*ptr == val) {
		i++;
		ptr += mapwidth;
	}
	g_a85a->_3e = i;
	g_a85a->_02 = 2;
	g_a85a->_06 = 0;
	g_a85a->_00 = 1;
	M6_118C(g_a85a, 0x17ec);
}

/* ---- F_C8CB (@0xC8CB) ---- */
void F_C8CB(objtype *ob)
{
	if (g_c6ad && g_c64b) {
		ob->_18 = -0x28;
		g_cb3d = 0x12;
		g_c649 = 1;
	}
	if (g_cb3d) {
		if (g_cb3d <= (unsigned)tics) {
			g_c9a3 = ob->_18 * g_cb3d;
			g_cb3d = 0;
		} else {
			g_c9a3 = ob->_18 * tics;
			if (!g_c6ad)
				g_cb3d = g_cb3d - tics;
		}
		if (!g_c64b)
			g_cb3d = 0;
		if (!g_cb3d && ob->_1c->_1c)
			ob->_1c = (statetype *)ob->_1c->_1c;
	} else {
		if (g_7aee == 1)
			M6_1315(ob);
		else
			M6_1296(ob);
		if (ob->_18 > 0 && ob->_1c != (statetype *)0x11a2 && ob->_1c != (statetype *)0x11c0)
			ob->_1c = (statetype *)ob->_1c->_1c;
	}
	if (g_a850) {
		ob->_0e = g_a850;
		M6_13FE(ob, g_a850 << 1, 0x18);
	} else
		M6_158F(ob);
	if (ob->_3a == 0x11)
		ob->_16 = g_c9a5 = 0;
	if (g_c643 && !g_c641) {
		g_c641 = 1;
		switch (g_a852) {
		case -1: ob->_1c = (statetype *)0x1238; return;
		case 0: ob->_1c = (statetype *)0x11de; return;
		case 1: ob->_1c = (statetype *)0x1292; return;
		}
	}
	if (g_c647 && !g_c645) {
		g_c645 = 1;
		ob->_1c = (statetype *)0x112a;
		g_cb3d = 0;
		return;
	}
	if (g_a852 == -1)
		F_BDC2(ob);
}

/* ---- F_CA39 (@0xCA39) ---- */
void F_CA39(objtype *ob)
{
	ob->_18 = -0x30;
	g_c9a3 = ob->_18 * 6;
	g_cb3d = 0x18;
	M18_09E5(7);
}

/* ---- F_CA65 (@0xCA65) ---- */
void F_CA65(objtype *ob)
{
	if (g_cb3d) {
		if (!g_c64b && g_cb3d <= 9)
			M6_1394(ob);
		else
			M6_1296(ob);
		if (g_cb3d <= (unsigned)tics)
			g_cb3d = 0;
		else
			g_cb3d = g_cb3d - tics;
		if (!g_cb3d && ob->_1c->_1c)
			ob->_1c = (statetype *)ob->_1c->_1c;
	} else {
		if (g_7aee == 1)
			M6_1315(ob);
		else
			M6_1296(ob);
	}
	if (g_a850) {
		if (!ob->_16)
			ob->_0e = g_a850;
		M6_13FE(ob, g_a850, 0x18);
	} else {
		g_c9a5 = g_c9a5 + ob->_16 * tics;
		if (ob->_16 > 0)
			ob->_0e = 1;
		else if (ob->_16 < 0)
			ob->_0e = -1;
	}
	if (ob->_3a == 0x11)
		ob->_16 = g_c9a5 = 0;
	if (g_c643 && !g_c641) {
		g_c641 = 1;
		switch (g_a852) {
		case -1: ob->_1c = (statetype *)0x1238; return;
		case 0: ob->_1c = (statetype *)0x11de; return;
		case 1: ob->_1c = (statetype *)0x1292; return;
		}
	}
	if (g_c647 && !g_c645) {
		g_c645 = 1;
		ob->_1c = (statetype *)0x11a2;
	}
}

/* ---- F_CB9D (@0xCB9D) ---- */
void F_CB9D(objtype *ob)
{
	if (g_a850)
		ob->_0e = g_a850;
	if (g_c643 && !g_c641) {
		g_c641 = 1;
		switch (g_a852) {
		case -1: ob->_1c = (statetype *)0x101c; break;
		case 0: ob->_1c = (statetype *)0xfe0; break;
		case 1: ob->_1c = (statetype *)0x1058; break;
		}
	}
	if (g_c64b && !g_c649) {
		g_c649 = 1;
		M18_09E5(2);
		ob->_16 = (&g_13d0)[g_a850];
		ob->_18 = -0x14;
		ob->_06 = 1;
		g_cb3d = 10;
		ob->_1c = (statetype *)0x1166;
		ob->_10 = 1;
		g_cb39 = lasttimecount;
	}
}

/* ---- F_CC43 (@0xCC43) ---- */
void F_CC43(objtype *ob)
{
	unsigned far *mp;
	unsigned tile;
	switch (g_a852) {
	case -1:
		ob->_1c = (statetype *)0xf0e;
		ob->_10 = -1;
		return;
	case 1:
		ob->_1c = (statetype *)0xf68;
		ob->_10 = 1;
		F_CD8C(ob);
		return;
	}
	if (g_a850) {
		mp = (unsigned far *)MK_FP(mapsegs[1], (mapbwidthtable[(word)ob->_32 + 1] >> 1) + (word)ob->_34 << 1);
		tile = *mp;
		if (tinf[tile + 0xbb2]) {
			ob->_16 = 0;
			ob->_18 = 0;
			ob->_06 = 1;
			g_cb3d = 0;
			ob->_1c = (statetype *)0x11a2;
			ob->_10 = 1;
			M18_09E5(0x14);
			return;
		}
	}
	F_CB9D(ob);
}

/* ---- F_CCF9 (@0xCCF9) ---- */
void F_CCF9(objtype *ob)
{
	unsigned far *mp;
	mp = (unsigned far *)MK_FP(mapsegs[1], ((mapbwidthtable[ob->_2e] >> 1) << 1)) + ob->_34;
	if ((tinf[*mp + 0x44a6] & 0x7f) != 1) {
		g_c9a3 = 0;
		ob->_1c = (statetype *)0xef0;
		F_CB9D(ob);
		return;
	}
	switch (g_a852) {
	case 0: ob->_1c = (statetype *)0xef0; ob->_10 = 0; break;
	case 1: ob->_1c = (statetype *)0xf68; ob->_10 = 1; break;
	}
	F_CD8C(ob);
	F_CB9D(ob);
}

/* ---- F_CD8C (@0xCD8C) ---- */
void F_CD8C(objtype *ob)
{
	unsigned far *mp;
	unsigned row;
	row = (ob->_28 - 0x40) >> 8;
	mp = (unsigned far *)MK_FP(mapsegs[1], ((mapbwidthtable[row] >> 1) << 1)) + ob->_34;
	if ((tinf[*mp + 0x44a6] & 0x7f) != 1) {
		M18_09E5(0x14);
		ob->_1c = (statetype *)0x11a2;
		g_cb3d = 0;
		ob->_16 = (&g_13d0)[g_a850];
		ob->_18 = 0;
		ob->_06 = 1;
		ob->_32--;
		return;
	}
	switch (g_a852) {
	case -1: ob->_1c = (statetype *)0xf0e; ob->_10 = -1; break;
	case 0: ob->_1c = (statetype *)0xef0; ob->_10 = 0; break;
	}
	F_CB9D(ob);
}

/* ---- F_CE41 (@0xCE41) ---- */
void F_CE41(objtype *ob) { ob->_06 = 1; }

/* ---- F_CE50 (@0xCE50) ---- */
void F_CE50(objtype *ob)
{
	word tile;
	if (g_a852 == -1 || ob->_0e == g_a850) {
		ob->_1c = (statetype *)0x1328;
		if (ob->_0e == 1)
			tile = *((unsigned far *)MK_FP(mapsegs[1], (mapbwidthtable[(word)ob->_2e - 1] >> 1) << 1) + (word)ob->_30);
		else
			tile = *((unsigned far *)MK_FP(mapsegs[1], (mapbwidthtable[(word)ob->_2e - 1] >> 1) << 1) + (word)ob->_2c);
		if (ob->_0e == 1) g_c9a3 = 0xff00; else g_c9a3 = 0xff80;
		if (!(tinf[tile + 0x44a6] & 0x80)) {
			ob->_20 = 3;
			return;
		}
	} else {
		if (g_a852 == 1 || (g_a850 && ob->_0e != g_a850)) {
			ob->_1c = (statetype *)0x11a2;
			ob->_06 = 1;
		}
	}
}

/* ---- F_CF05 (@0xCF05) ---- */
void F_CF05(objtype *ob)
{
	if (ob->_1c == (statetype *)0xd6a) {
		if (ob->_0e == 1) M8_0C78((word)ob->_0a+0x100, (word)ob->_0c+0x40, 2);
		else M8_0C78((word)ob->_0a-0x80, (word)ob->_0c+0x40, 6);
	}
	if (ob->_1c == (statetype *)0x11fc) {
		if (ob->_0e == 1) M8_0C78((word)ob->_0a+0x100, (word)ob->_0c+0x20, 2);
		else M8_0C78(ob->_0a, (word)ob->_0c+0x20, 6);
	}
	if (ob->_1c == (statetype *)0x12b0) M8_0C78((word)ob->_0a+0x80, (word)ob->_0c+0x120, 4);
	if (ob->_1c == (statetype *)0x1256) M8_0C78((word)ob->_0a+0x50, (word)ob->_0c-0xa0, 0);
	if (ob->_1c == (statetype *)0xda6) M8_0C78((word)ob->_0a+0x50, (word)ob->_0c-0xa0, 0);
	if (ob->_1c == (statetype *)0xfe0) {
		if (ob->_0e == 1) M8_0C78((word)ob->_0a+0x100, (word)ob->_0c+0x40, 2);
		else M8_0C78((word)ob->_0a-0x80, (word)ob->_0c+0x40, 6);
	}
	if (ob->_1c == (statetype *)0x101c) {
		if (ob->_0e == 1) M8_0C78((word)ob->_0a+0x60, (word)ob->_0c+0x40, 0);
		else M8_0C78((word)ob->_0a+0xc0, (word)ob->_0c+0x40, 0);
	}
	if (ob->_1c == (statetype *)0x1058) {
		if (ob->_0e == 1) M8_0C78((word)ob->_0a+0x60, (word)ob->_0c+0x180, 4);
		else M8_0C78((word)ob->_0a+0xc0, (word)ob->_0c+0x180, 4);
	}
}

/* ---- F_D0BA (@0xD0BA) ---- */
void F_D0BA(objtype *ob)
{
	if (ob->_0e == 1) g_c9a5 = 0x80;
	else g_c9a3 = 0xff80;
}

/* ---- F_D0D9 (@0xD0D9) ---- */
void F_D0D9(objtype *ob)
{
	if (ob->_0e == 1) { g_c9a5 = 0x80; g_c9a3 = 0xff80; }
	else { g_c9a5 = 0xff80; g_c9a3 = 0xff80; }
}

/* ---- F_D104 (@0xD104) ---- */
void F_D104(objtype *ob) { g_c9a3 = 0xff80; }

/* ---- F_D10F (@0xD10F) ---- */
void F_D10F(objtype *ob) { ob->_06 = 1; ob->_20 = 1; g_c9a3 = 0x80; }

/* ---- F_D129 (@0xD129) ---- */
void F_D129(objtype *ob)
{
	M6_1315(ob);
	g_c9a5 = ob->_16 * tics;
	if (M6_1260(ob) == 0)
		g_7af2 = 1;
}

/* ---- F_D159 (@0xD159) ---- */
void F_D159(void)
{
	if (g_c653 == 0 && g_c6ab == 0 && g_a858->_1c != (statetype *)0xcd4) {
		g_cb37 = 0;
		g_c653 = 0x1e;
		g_a85c = 1;
		g_a858->_06 = 0;
		g_a858->_20 = 3;
		if (mapon == 0x11) {
			if (M21_0038() < 0x80) M6_120A(g_a858, 0xd2e);
			else M6_120A(g_a858, 0xd4c);
		} else {
			if (M21_0038() < 0x80) M6_120A(g_a858, 0xcf2);
			else M6_120A(g_a858, 0xd10);
		}
		M18_09E5(0x17);
		g_a858->_18 = -40;
		g_a858->_16 = 0x10;
	}
}

/* ---- F_D219 (@0xD219) ---- */
void F_D219(objtype *ob, objtype *o2)
{
	switch (o2->_00) {
	case 4:
		switch (o2->_3e) {
		case 0: case 1: case 2: case 3: case 4: case 5:
		case 6: case 7: case 8: case 9: case 10: case 11:
			M18_09E5(g_13dc[o2->_3e]);
			o2->_00 = 1;
			o2->_20 = 3;
			o2->_1e = g_140c[o2->_3e];
			M4_1EE4(g_13f4[o2->_3e]);
			if (o2->_3e < 4) g_7ae2[o2->_3e]++;
			else if (o2->_3e == 10) g_7aec++;
			else if (o2->_3e == 11) g_7ada += g_13d4[g_7aee];
			M6_120A(o2, (int)&g_1f28);
		}
		break;
	case 6:
		if (ob->_36 == 0) break;
		if (mapon == 0xe) {
			M9_07DB();
			M16_0D44();
			M4_1E7D(o2);
		} else {
			M18_09E5(0x1f);
			g_7af2 = 3;
		}
		break;
	case 0x21:
		if (o2->_44 == 0xf) {
	case 0x14:
			if (g_7af0 == 0) { M6_0D33(ob, o2); break; }
			break;
		}
		break;
	case 0xf:
		M6_0DA0(ob, o2, 0);
		break;
	case 0x18:
		M9_0647();
		M4_1E7D(o2);
		M16_0D44();
		break;
	case 0x11:
		g_7af2 = 7;
		break;
	}
}

/* ---- F_D3A2 (@0xD3A2) ---- */
void F_D3A2(objtype *ob, objtype *o2)
{
	switch (o2->_00) {
	case 0x14:
		ob->_06 = 1;
		M6_120A(ob, 0x11a2);
		g_cb3d = ob->_16 = ob->_18 = 0;
		M6_0D33(ob, o2);
		return;
	case 9: case 10: case 0xe:
		F_D159();
		return;
	case 0xf:
		ob->_20 = 1;
		ob->_06 = 1;
		M6_120A(ob, 0x11a2);
		g_cb3d = ob->_16 = ob->_18 = 0;
		M6_0DA0(ob, o2, 0);
		return;
	}
}

/* ---- F_D43D (@0xD43D) ---- */
void F_D43D(objtype *ob)
{
	objtype *o2 = g_7af0;
	if (ob->_26 < o2->_22 || ob->_22 > o2->_26) { g_7af0 = 0; return; }
	if (ob->_14 < 0) {
		g_7af0 = 0;
		if (o2->_14 < 0) {
			g_c9a5 = 0;
			g_c9a3 = o2->_14;
			M6_0B49(ob);
		}
		return;
	}
	g_c9a5 = o2->_12;
	g_c9a3 = o2->_24 - ob->_28 - 0x10;
	M6_0B49(ob);
	if (nopanflag) {
		ob->_0a &= 0xff80;
		ob->_0a |= o2->_0a & 0x7f;
	} else {
		ob->_0a |= o2->_0a & 0x1f;
	}
	if (ob->_3a) { g_7af0 = 0; return; }
	ob->_36 = 0x19;
}

/* ---- F_D4E5 (@0xD4E5) ---- */
void F_D4E5(int x, int y, unsigned t)
{
	M16_0F13(&g_1424, 1, x, y, 1, 1);
	M18_09E5(g_13dc[t]);
	M4_1EE4(g_13f4[t]);
	if (t < 4) g_7ae2[t]++;
	else if (t == 10) g_7aec++;
	else if (t == 11) g_7ada += g_13d4[g_7aee];
	M4_1E03(1);
	g_a85a->_00 = 1;
	g_a85a->_20 = 3;
	g_a85a->_0a = x << 8;
	g_a85a->_0c = y << 8;
	g_a85a->_10 = -1;
	g_a85a->_40 = g_a85a->_1e = g_140c[t];
	M6_118C(g_a85a, (int)&g_1f28);
	g_a85a->_06 = 0;
}

/* ---- F_D5AF (@0xD5AF) ---- */
void F_D5AF(int x, int y)
{
	M16_0F13((char far *)&g_1424, 1, x, y, 1, 1);
	M18_09E5(10);
	M10_0212(x, y);
	if (++g_7adc == 100) {
		g_7adc = 0;
		M18_09E5(0x11);
		g_7aec++;
		M4_1E03(1);
		g_a85a->_00 = 1;
		g_a85a->_20 = 3;
		g_a85a->_0a = x << 8;
		g_a85a->_0c = (y - 1) << 8;
		g_a85a->_10 = -1;
		g_a85a->_40 = g_a85a->_1e = 0xda;
		M6_118C(g_a85a, 0x1f28);
		g_a85a->_06 = 0;
	}
}

/* ---- F_D659 (@0xD659) ---- */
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
		mapptr = (unsigned far *)MK_FP(mapsegs[1], (mapbwidthtable[ob->_2e] >> 1) << 1) + ob->_2c;
		stride = mapwidth - (ob->_30 - ob->_2c + 1);
		for (y = ob->_2e; (unsigned)ob->_32 >= y; y++, mapptr += stride) {
			for (di = ob->_2c; (unsigned)ob->_30 >= di; di++, mapptr++) {
				if (info = tinf[*mapptr + 0x44a6] & 0x7f) {
					switch (info) {
					case 3: F_D159(); break;
					case 4: F_D5AF(di, y); break;
					case 7: case 8: case 9: case 10:
						if (ob->_32 != y) return;
						if (!ob->_36) return;
						if (ob->_1c == (statetype *)0xe1e) return;
						if (!g_7ae2[info - 7]) return;
						t = (di << 8) - 0x40;
						if (ob->_0a != t) {
							ob->_3e = t;
							ob->_1c = (statetype *)0xe3c;
							return;
						} else {
							g_7ae2[info - 7]--;
							M6_120A(ob, 0xe1e);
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

/* ---- F_D7EB (@0xD7EB) ---- */
void F_D7EB(objtype *ob)
{
	M16_1629((char *)ob + 0x46, ob->_0a, ob->_0c, ob->_1e, 0, ob->_20);
}

/* ---- F_D812 (@0xD812) ---- */
void F_D812(objtype *ob)
{
	if (ob->_36 == 0) {
		M18_09E5(0x14);
		ob->_16 = ob->_0e << 3;
		ob->_18 = 0;
		M6_120A(ob, 0x11a2);
		g_cb3d = 0;
	} else if ((ob->_36 & 0xfff8) == 8) {
		F_D159();
	} else if (ob->_36 == 0x29) {
		g_c9a5 = tics << 3;
		g_c9a3 = 0;
		ob->_3e = 0;
		M6_06A5(ob);
	} else if (ob->_36 == 0x31) {
		g_c9a5 = tics * -8;
		g_c9a3 = 0;
		ob->_3e = 0;
		M6_06A5(ob);
	}
	M16_1629((char *)ob + 0x46, ob->_0a, ob->_0c, ob->_1e, 0, ob->_20);
}

/* ---- F_D8CB (@0xD8CB) ---- */
void F_D8CB(objtype *ob)
{
	if (ob->_36 == 0) {
		M18_09E5(0x14);
		ob->_16 = ob->_0e << 3;
		ob->_18 = 0;
		M6_120A(ob, (int)&g_11a2);
		g_cb3d = 0;
	} else if ((ob->_36 & 0xfff8) == 8) {
		F_D159();
	} else if (ob->_36 == 0x29) {
		g_c9a5 = tics << 3;
		g_c9a3 = 0;
		M6_06A5(ob);
	} else if (ob->_36 == 0x31) {
		g_c9a5 = tics * -8;
		g_c9a3 = 0;
		M6_06A5(ob);
	} else if ((ob->_38 && ob->_0e == -1) || (ob->_3c && ob->_0e == 1)) {
		ob->_1a = 0;
		ob->_1c = (statetype *)0x98c;
		ob->_1e = ob->_0e == 1 ? g_98e : g_98c;
	}
	M16_1629((char *)ob + 0x46, ob->_0a, ob->_0c, ob->_1e, 0, ob->_20);
}

/* ---- F_D9B0 (@0xD9B0) ---- */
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
			M18_09E5(0xf);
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
			F_D159();
		} else if (ob->_36 == 0x19 && g_cb3d) {
		} else {
			ob->_3e = ob->_40 = 0;
			if (ob->_1c == (statetype *)0x11de)
				M6_120A(ob, 0xd6a);
			else if (ob->_1c == (statetype *)0x1238)
				M6_120A(ob, 0xda6);
			else if (g_a850)
				M6_120A(ob, 0x1094);
			else
				M6_120A(ob, 0x98c);
			M18_09E5(3);
		}
	} else if (ob->_14 > 0) {
		a = ob->_24 - ob->_14;
		b = (((unsigned)ob->_24 - 0x40) & 0xff00) + 0x40;
		c = (b >> 8) - 1;
		if (a < b && ob->_24 >= b) {
			if (g_a850 == -1) {
				mapptr = (unsigned far *)MK_FP(mapsegs[1], (mapbwidthtable[c] >> 1) << 1) + ob->_2c;
				if (ob->_38) mapptr--;
				tile = *mapptr;
				if (!tinf[tile + 0x1716] && !tinf[tile + 0x2dde] && !tinf[tile + 0xbb2] && !tinf[tile + 0x227a]
					&& tinf[mapptr[mapwidth] + 0x1716] && tinf[mapptr[mapwidth] + 0xbb2]) {
					ob->_0e = -1;
					ob->_06 = 0;
					ob->_0a = (ob->_0a & 0xff00) + 0x80;
					ob->_0c = b - 0x40;
					ob->_18 = ob->_14 = 0;
					M6_120A(ob, 0x12ec);
				}
			} else if (g_a850 == 1) {
				mapptr = (unsigned far *)MK_FP(mapsegs[1], (mapbwidthtable[c] >> 1) << 1) + ob->_30;
				if (ob->_3c) mapptr++;
				tile = *mapptr;
				if (!tinf[tile + 0x1716] && !tinf[tile + 0x2dde] && !tinf[tile + 0xbb2] && !tinf[tile + 0x227a]
					&& tinf[mapptr[mapwidth] + 0x2dde] && tinf[mapptr[mapwidth] + 0xbb2]) {
					ob->_0e = 1;
					ob->_06 = 0;
					ob->_0a = (ob->_0a & 0xff00) + 0x100;
					ob->_0c = b - 0x40;
					ob->_18 = ob->_14 = 0;
					M6_120A(ob, 0x12ec);
				}
			}
		}
	}
	M16_1629((char *)ob + 0x46, ob->_0a, ob->_0c, ob->_1e, 0, ob->_20);
}

/* ---- F_DCE9 (@0xDCE9) ---- */
void F_DCE9(objtype *ob)
{
	if ((ob->_38 && ob->_0e == -1) || (ob->_3c && ob->_0e == 1))
		ob->_16 = 0;
	if (ob->_3a) {
		if (ob->_3a == 0x11) {
			ob->_0c -= 0x20;
			ob->_24 -= 0x20;
			ob->_16 = 0;
			ob->_0a = (unsigned)(ob->_34 << 8) - 0x20;
		} else if (!g_c6ad) {
			M18_09E5(0xf);
			if (ob->_3a > 1) {
				ob->_18 += 0x10;
				if (ob->_18 < 0)
					ob->_18 = 0;
			} else
				ob->_18 = 0;
			g_cb3d = 0;
		}
	}
	if (ob->_36) {
		ob->_14 = 0;
		if ((ob->_36 & 0xfff8) == 8)
			F_D159();
		else if (ob->_36 == 0x19) {
			if (!g_cb3d) {
				ob->_18 = -0x30;
				g_cb3d = 0x18;
				M18_09E5(7);
				M6_120A(ob, 0x112a);
			}
		}
	}
	M16_1629((char *)ob + 0x46, ob->_0a, ob->_0c, ob->_1e, 0, ob->_20);
}

/* ---- F_DDD9 (@0xDDD9) ---- */
void F_DDD9(objtype *ob)
{
	unsigned far *mapptr = (unsigned far *)MK_FP(mapsegs[1],(mapbwidthtable[ob->_32]>>1)<<1) + ob->_34;
	int d;
	if (tinf[*mapptr + 0xbb2] == 1) {
		d = (ob->_28 & 0xff) + 1;
		ob->_0c -= d;
		ob->_28 -= d;
		ob->_32--;
		ob->_06 = 1;
		M6_120A(ob, 0xc3e);
		M16_1629((char *)ob + 0x46, ob->_0a, ob->_0c, ob->_1e, 0, ob->_20);
	}
}
