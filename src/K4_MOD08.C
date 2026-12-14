/* K4_MOD08.C -- Keen 4 module 8. Assembled from 22 drafts (tools/assemble_mod8.py). */
#include "k4_m8.h"
extern word	grsegs[];	/* ID_CA grsegs (k4_m8.h, no ID_HEADS) */
/* "99"/"SpawnShot: Bad dir!" literals relocated into the shared game-data block
   (K4_DATA.OBJ) at DGROUP 0x1846/0x1849/0x184c (Borland emits each literal once, in order) */
extern char g_1846[], g_1849[], g_184c[];

/* ---- F_DE5B ---- */
void F_DE5B(void)
{
	g_a856->_00[0] = 1;
	g_a856->_20 = 3;
	g_a856->_00[1] = 2;
	g_a856->_06 = 0;
	g_a856->_40 = -1;
	g_a856->_3e = -1;
	g_a856->_42[0] = -1;
	g_a856->_42[1] = -1;
	if (g_a5b1) {
		g_a856->_1c = 0x89c;
		return;
	}
	if (!g_3bd6) {
		mod6_118C(g_a856, 0x1456);
		return;
	}
	mod6_118C(g_a856, 0x1474);
	grneeded[0x81] |= ca_levelbit;
}

/* ---- F_DED0 ---- */
void F_DED0(word tile, word dest, word destseg, word width, word adv)
{
	word srcseg = (unsigned)grsegs[521];
	asm	mov	si,tile
	asm	shl	si,1
	asm	shl	si,1
	asm	shl	si,1
	asm	shl	si,1
	asm	shl	si,1
	asm	mov	ds,srcseg
	asm	mov	es,destseg
	asm	mov	cx,4
	asm	mov	bx,width
	asm	dec	bx
rowloop:
	asm	mov	di,dest
	asm	movsb
	asm	add	di,bx
	asm	movsb
	asm	add	di,bx
	asm	movsb
	asm	add	di,bx
	asm	movsb
	asm	add	di,bx
	asm	movsb
	asm	add	di,bx
	asm	movsb
	asm	add	di,bx
	asm	movsb
	asm	add	di,bx
	asm	movsb
	asm	mov	ax,adv
	asm	add	dest,ax
	asm	loop	rowloop
	asm	mov	ax,ss
	asm	mov	ds,ax
}

/* ---- F_DF23 ---- */
void F_DF23(void)
{
	void far * far *pp;
	word seg;

	pp = (void far * far *)MK_FP(spritetable, 0x912);
	seg = (unsigned)grsegs[253];
	mod13_0B90(seg, *(word far *)MK_FP(seg, 0), *(word far *)MK_FP(seg, 2), *pp, 2);
	mod13_0B90(seg, *(word far *)MK_FP(seg, 0), *(word far *)MK_FP(seg, 4), *pp, 4);
	mod13_0B90(seg, *(word far *)MK_FP(seg, 0), *(word far *)MK_FP(seg, 6), *pp, 6);
}

#define DED0_FP ((void (far *)(word, byte far *, int, int))F_DED0)

/* ---- F_DFA7 ---- */
void F_DFA7(objtype *obj)
{
	register objtype *ob = obj;
	register word i;
	char buf[10];
	char *cur;
	word seg;
	byte far *p;
	word len;
	int width, adv;
	word v;
	int changed;

	if (g_a5b1)
		return;
	if (g_3bd6) {
		F_E310(ob);
		return;
	}
	if (!showscorebox)
		return;
	changed = 0;
	if ((g_7ad2 >> 16) != ob->_3e || ob->_40 != (int)g_7ad2) {
		seg = (unsigned)grsegs[253];
		width = *(int far *)MK_FP(seg, 0x10);
		adv = *(int far *)MK_FP(seg, 8);
		p = (byte far *)MK_FP((unsigned)grsegs[253], 0) + *(int far *)MK_FP(seg, 0) + adv + width * 4;
		ltoa(g_7ad2, buf, 10);
		len = strlen(buf);
		for (i = 9; i > len; i--)
			DED0_FP(0x29, ++p, width, adv);
		cur = buf;
		while (*cur) {
			DED0_FP(*cur++ - 6, ++p, width, adv);
		}
		F_DF23();
		ob->_04 = 1;
		ob->_3e = g_7ad2 >> 16;
		ob->_40 = g_7ad2;
		changed = 1;
	}
	v = g_7ada;
	if (ob->_42[0] != v) {
		seg = (unsigned)grsegs[253];
		width = *(int far *)MK_FP(seg, 0x10);
		adv = *(int far *)MK_FP(seg, 8);
		p = (byte far *)MK_FP((unsigned)grsegs[253], 0) + *(int far *)MK_FP(seg, 0) + adv + width * 20 + 7;
		if (v > 99)
			strcpy(buf, g_1846);
		else
			ltoa((long)v, buf, 10);
		len = strlen(buf);
		for (i = 2; i > len; i--)
			DED0_FP(0x29, ++p, width, adv);
		cur = buf;
		while (*cur) {
			DED0_FP(*cur++ - 6, ++p, width, adv);
		}
		F_DF23();
		ob->_04 = 1;
		ob->_42[0] = v;
		changed = 1;
	}
	if (ob->_42[1] != g_7aec) {
		seg = (unsigned)grsegs[253];
		width = *(int far *)MK_FP(seg, 0x10);
		adv = *(int far *)MK_FP(seg, 8);
		p = (byte far *)MK_FP((unsigned)grsegs[253], 0) + *(int far *)MK_FP(seg, 0) + adv + width * 20 + 2;
		if (g_7aec > 99)
			strcpy(buf, g_1849);
		else
			ltoa((long)g_7aec, buf, 10);
		len = strlen(buf);
		for (i = 2; i > len; i--)
			DED0_FP(0x29, ++p, width, adv);
		cur = buf;
		while (*cur) {
			DED0_FP(*cur++ - 6, ++p, width, adv);
		}
		F_DF23();
		ob->_04 = 1;
		ob->_42[1] = g_7aec;
		changed = 1;
	}
	if (ob->y != originxglobal || ob->x != originyglobal) {
		ob->y = originxglobal;
		ob->x = originyglobal;
		changed = 1;
	}
	if (changed)
		mod16_1629(&ob->_46, ob->y + 0x40, ob->x + 0x40, 0xfd, 0, 3);
}

/* ---- F_E310 ---- */
void F_E310(objtype *ob)
{
	if (ob->y != originxglobal || ob->x != originyglobal) {
		ob->y = originxglobal;
		ob->x = originyglobal;
		mod16_1629(&ob->_46, (word)(ob->y + 0xa00) - 0x200, ob->x + 0x80, 0x81, 0, 3);
	}
}

/* ---- F_E362 ---- */
void F_E362(int px, int py)
{
	if (g_7af2 == 7) {
		g_a858->_06 = 0;
		g_a858->_00[0] = 2;
		g_a858->y = g_7a9c;
		g_a858->x = g_7a9e;
		g_a858->_00[1] = 2;
		g_a858->_20 = 3;
		g_a858->_0e = 0;
		g_a858->_10 = 0;
		if (g_7a9c < 0x1400u) {
			g_a858->_3e = 0x118;
			g_a858->xmove = (0x1e00u - g_a858->y) / 0x118u + 1;
			g_a858->ymove = (0x3700u - g_a858->x) / 0x118u + 1;
		} else {
			g_a858->_3e = 0x8c;
			g_a858->xmove = (0x1000 - g_a858->y) / 0x8c + 1;
			g_a858->ymove = (0x2f00 - g_a858->x) / 0x8c + 1;
		}
		mod6_118C(g_a858, 0x1492);
	} else {
		g_a858->_00[0] = 2;
		if (g_7a9c == 0) {
			g_a858->y = px << 8;
			g_a858->x = py << 8;
		} else {
			g_a858->y = g_7a9c;
			g_a858->x = g_7a9e;
		}
		g_a858->_00[1] = 2;
		g_a858->_20 = 1;
		g_a858->_0e = 0;
		g_a858->_10 = 0;
		g_a858->_3e = 6;
		g_a858->_40 = 3;
		g_a858->_42[0] = 0;
		g_a858->_1e = 0x100;
		mod6_118C(g_a858, 0x14ec);
	}
}

/* ---- F_E486 ---- */
void F_E486(objtype *ob)
{
	word y;
	word t;
	word x;
	for (y = ob->_22[6]; ob->_30[1] >= y; y++) {
		for (x = ob->_22[5]; ob->_30[0] >= x; x++) {
			t = ((word far *)MK_FP(mapsegs[2], (mapbwidthtable[y] >> 1) << 1))[x];
			if (t > 0xc000 && t <= 0xc012) {
				g_7a9c = ob->y;
				g_7a9e = ob->x;
				g_7aea = t - 0xc000;
				g_7af2 = 2;
				mod18_09E5(12);
			}
		}
	}
}

/* ---- F_E507 ---- */
void F_E507(objtype *ob)
{
	if (g_a854 != 8) {
		ob->_1c = 0x15a0;
		ob->_40 = 0;
		F_E548(ob);
	}
	if (g_c64b != 0 || g_c647 != 0 || g_c643 != 0)
		F_E486(ob);
}

/* ---- F_E548 ---- */
void F_E548(objtype *ob)
{
	if (ob->_42[0] != 0) {
		ob->_42[0] -= 4;
		if ((int)ob->_42[0] < 0)
			ob->_42[0] = 0;
	} else {
		ob->_0e = g_a850;
		ob->_10 = g_a852;
		if (g_c647 != 0 || g_c643 != 0 || g_c64b != 0)
			F_E486(ob);
		if (g_a854 == 8) {
			ob->_1c = 0x14ec;
			ob->_1e = g_15be[ob->_3e] + 3;
			return;
		}
		ob->_3e = g_a854;
	}
	if (++ob->_40 == 4)
		ob->_40 = 0;
	ob->_1e = g_15be[ob->_3e] + g_15ce[ob->_40];
	if (ob->_40 == 1) {
		mod18_09E5(0);
		return;
	}
	if (ob->_40 == 3)
		mod18_09E5(1);
}

/* ---- F_E603 ---- */
void F_E603(objtype *ob)
{
	ob->_3e = ob->_3e - tics;
	g_c9a5 = ob->xmove * tics;
	g_c9a3 = ob->ymove * tics;
	if (ob->_3e <= 0) {
		g_c9a5 -= ob->xmove * -ob->_3e;
		g_c9a3 -= ob->ymove * -ob->_3e;
		ob->_20 = 1;
		ob->_3e = 6;
		ob->_40 = 3;
		ob->_42[0] = 0;
		g_a858->_0e = 0;
		g_a858->_10 = 0;
		ob->_1c = 0x14ec;
		ob->_1e = 0x100;
		ob->_06 = 1;
	}
}

/* ---- F_E67E ---- */
void F_E67E(objtype *ob)
{
	if (ob->_42[0] != 0) {
		ob->_42[0] -= 6;
		if ((int)ob->_42[0] < 0)
			ob->_42[0] = 0;
	} else {
		ob->_0e = g_a850;
		ob->_10 = g_a852;
		if (g_a850 != 0 || g_a852 != 0)
			ob->_3e = g_a854;
	}
	ob->_1e = g_15d6[ob->_3e] + ob->_40;
	if (++ob->_40 == 2)
		ob->_40 = 0;
	if (ob->_40 == 0) {
		mod18_09E5(0x1a);
		return;
	}
	mod18_09E5(0x1b);
}

/* ---- F_E701 ---- */
void F_E701(objtype *ob)
{
	word tx, ty;
	word tile;

	if (ob->_42[0] == 0) {
		tx = ob->_30[2];
		ty = (ob->_22[1] + ((ob->_22[3] - ob->_22[1]) >> 1)) >> 8;
		tile = tinf[*((unsigned far *)MK_FP(mapsegs[1], (mapbwidthtable[ty] >> 1) << 1) + tx) + 0x44a6];
		if (tile == 0xb || tile == 0xd || tile == 0xe || tile == 0xc) {
			if (g_7ade == 0) {
				mod18_09E5(0xe);
				mod9_0A68();
				mod16_0D44();
				g_c9a5 = -ob->_12;
				g_c9a3 = -ob->_14;
				ob->_0e = ob->_10 = 0;
				mod6_06A5(ob);
				return;
			}
			ob->_3e = g_15e6[tile - 0xb];
			if (ob->_1c == 0x14ce)
				ob->_3e = g_1446[ob->_3e];
			switch ((unsigned)ob->_3e) {
			case 0:
				ob->_0e = 0;
				ob->_10 = -1;
				break;
			case 2:
				ob->_0e = 1;
				ob->_10 = 0;
				break;
			case 4:
				ob->_0e = 0;
				ob->_10 = 1;
				break;
			case 6:
				ob->_0e = -1;
				ob->_10 = 0;
				break;
			}
			ob->_40 = 0;
			ob->_42[0] = 0x12;
			if (ob->_1c == 0x14ce)
				mod6_120A(ob, 0x15a0);
			else
				mod6_120A(ob, 0x14ce);
		}
	}
}

/* ---- F_E855 ---- */
void F_E855(int tx, int ty)
{
	mod4_1E03(0);
	g_a85a->_06 = 0;
	g_a85a->_20 = 3;
	g_a85a->_00[0] = 0x22;
	g_a85a->_00[1] = 1;
	g_a85a->y = (tx << 8) + 0x60;
	g_a85a->x = (ty << 8) - 0x1e0;
	g_a85a->_1a = mod21_0038() / 16;
	mod6_118C(g_a85a, 0x15ee);
}

/* ---- F_E8B3 ---- */
void F_E8B3(int tx, int ty)
{
	long dy, dx;
	int i;

	mod4_1E03(0);
	g_a85a->_06 = 0;
	g_a85a->_20 = 3;
	g_a85a->_00[0] = 0x22;
	g_a85a->_00[1] = 2;
	g_a85a->y = g_7a9c - 0x100;
	g_a85a->x = g_7a9e - 0x100;
	g_a85a->_3e = (tx << 8) + 0x60;
	g_a85a->_40 = (ty << 8) - 0x260;
	dy = (long)g_a85a->_3e - (unsigned)g_a85a->y;
	dx = (long)g_a85a->_40 - (unsigned)g_a85a->x;
	for (i = 0; i < 0x1e; i++) {
		g_cb41[i].y = g_a85a->y + (int)(dy * (i < 0x18 ? i : 0x18) / 0x18);
		g_cb41[i].x = g_a85a->x + (int)(dx * i / 0x1e);
		if (i < 10)
			g_cb41[i].x -= i * 0x30;
		else if (i < 0xf)
			g_cb41[i].x -= (i << 4) + 0x140;
		else if (i < 0x14)
			g_cb41[i].x -= ((0x14 - i) << 4) + 0x1e0;
		else
			g_cb41[i].x -= (0x1d - i) * 0x30;
	}
	mod6_118C(g_a85a, 0x1666);
}

/* ---- F_EA1A ---- */
void F_EA1A(objtype *ob)
{
	if (screenfaded == 0) {
		mod18_0ACB();
		mod18_09E5(0x2b);
		ob->_1c = ((objtype *)ob->_1c)->_1c;
	}
}

/* ---- F_EA45 ---- */
void F_EA45(objtype *ob)
{
	ob->_42[0] = ob->_42[0] + tics;
	if ((int)ob->_42[0] > 0x3a)
		ob->_42[0] = 0x3a;
	ob->y = g_cb41[(int)ob->_42[0] / 2].y;
	ob->x = g_cb41[(int)ob->_42[0] / 2].x;
	ob->_04 = 1;
	if (ob->_3e == 0)
		mod18_09E5(0x2b);
}

/* ---- F_EAA3 ---- */
void F_EAA3(objtype *ob)
{
	ob->y = ob->_3e;
	ob->x = ob->_40 + 0x80;
	mod18_09E5(0x2c);
}

/* ---- F_EAC8 ---- */
void F_EAC8(int y, int x, word dir)
{
	if (g_7ada == 0) {
		mod18_09E5(0x15);
		return;
	}
	g_7ada--;
	mod4_1E03(1);
	g_a85a->y = y;
	g_a85a->x = x;
	g_a85a->_20 = 0;
	g_a85a->_00[0] = 3;
	g_a85a->_00[1] = 2;
	mod18_09E5(4);
	switch (dir) {
	case 0:
		g_a85a->_0e = 0;
		g_a85a->_10 = -1;
		break;
	case 2:
		g_a85a->_0e = 1;
		g_a85a->_10 = 0;
		break;
	case 4:
		g_a85a->_0e = 0;
		g_a85a->_10 = 1;
		break;
	case 6:
		g_a85a->_0e = -1;
		g_a85a->_10 = 0;
		break;
	default:
		mod1_0223(g_184c);
	}
	mod6_118C(g_a85a, 0x1738);
}

/* ---- F_EB95 ---- */
void F_EB95(objtype *ob)
{
	ob->_00[0] = 1;
	mod6_120A(ob, 0x17b0);
	mod18_09E5(0x19);
}

/* ---- F_EBBC ---- */
void F_EBBC(objtype *ob)
{
	objtype *p;

	if (!(ob->_30[0] < originxtile || ob->_30[1] < originytile || ob->_22[5] > g_c6a7 || ob->_22[6] > g_c6a5))
		return;
	if (ob->_30[0] + 10 < originxtile || ob->_22[5] - 10 > g_c6a7 ||
	    ob->_30[1] + 6 < originytile || ob->_22[6] - 6 > g_c6a5) {
		mod4_1E7D(ob);
		return;
	}
	for (p = g_a858->_48; p; p = p->_48) {
		if (p->_00[1] == 0 && ob->_22[2] > p->_22[0] && ob->_22[0] < p->_22[2] &&
		    ob->_22[1] < p->_22[3] && ob->_22[3] > p->_22[1]) {
			if (((statetype *)p->_1c)->think) {
				((statetype *)p->_1c)->think(p, ob);
				p->_04 = 1;
				p->_00[1] = 1;
			}
			if (ob->_00[0] == 0)
				return;
		}
	}
}

/* ---- F_EC84 ---- */
void F_EC84(objtype *ob)
{
	word tile;

	if (ob->_36 == 1 && ob->_22[5] != ob->_30[0]) {
		tile = *((unsigned far *)MK_FP(mapsegs[1], (mapbwidthtable[ob->_22[6] - 1] >> 1) << 1) + ob->_30[0]);
		if (tinf[tile + 0xbb2] == 0x11) {
			ob->_36 = 0x11;
			ob->y += 0x100 - (ob->y & 0xff);
		}
	} else if (ob->_36 == 0x11 && ob->_22[5] != ob->_30[0])
		ob->y &= 0xff00;
	if (ob->_3a == 1 && ob->_22[5] != ob->_30[0]) {
		tile = *((unsigned far *)MK_FP(mapsegs[1], (mapbwidthtable[ob->_30[1] + 1] >> 1) << 1) + ob->_30[0]);
		if (tinf[tile + 0x227a] == 0x11) {
			ob->_3a = 0x11;
			ob->y += 0x100 - (ob->y & 0xff);
		}
	} else if (ob->_3a == 0x11 && ob->_22[5] != ob->_30[0])
		ob->y &= 0xff00;
	if (ob->_36 == 0x11 || ob->_3a == 0x11) {
		g_c9a3 = ((statetype *)ob->_1c)->_0e * tics * ob->_10;
		ob->x += g_c9a3;
		ob->_22[1] += g_c9a3;
		ob->_22[3] += g_c9a3;
		ob->_22[6] = ob->_22[1] >> 8;
		ob->_30[1] = ob->_22[3] >> 8;
	} else if (ob->_36 != 0 || ob->_3a != 0 || ob->_38 != 0 || ob->_3c != 0)
		F_EB95(ob);
	mod16_1629(&ob->_46, ob->y, ob->x, ob->_1e, 0, ob->_20);
}

/* ---- F_EDD7 ---- */
/*
 * Keystone (16 residual bytes @0EE07-0EE17, correct length 126B, no cascade).
 * `register int dummy` claims SI so `ob` enregisters to DI and the frame stays
 * sub sp,0x6a (ob=DI, i=[bp-2], ptr=[bp-6]); `volatile int i` + buf[i++] pins i
 * to the stack and emits inc[bp-2] before ptr+=mapwidth, matching the image's
 * statement order. The residual 16 bytes are the far-deref scratch register:
 * the image computes &buf[i] into BX first (LHS-first), forcing the deref to
 * `les si` (SI free); our build, with SI held by `dummy`, is forced to `les bx`
 * (RHS-first). Reaching `les si` needs ob in DI AND SI free simultaneously --
 * a circular bc31 register-allocation dependency (ob->DI requires an SI
 * occupant; les si requires SI empty) with no pure-C lever. Was 26B before the
 * buf[i++]/volatile reorder; 16B is the floor.
 */
void F_EDD7(objtype *ob)
{
	register int dummy;
	volatile int i;
	unsigned far *ptr;
	int buf[50];

	ptr = (unsigned far *)MK_FP(mapsegs[1], (mapbwidthtable[ob->x] >> 1) << 1) + ob->y;
	i = 0;
	while (i < ob->_3e + 2) {
		buf[i++] = *ptr + 1;
		ptr += mapwidth;
	}
	mod16_0F13(buf, 1, ob->y, ob->x, 1, ob->_3e + 2);
}

