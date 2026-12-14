/* K4_MOD09.C -- Keen 4 module 9. Assembled from 12 byte-exact drafts (tools/assemble_mod9.py). */
#include "k4_m9.h"
extern word	WindowX, WindowW, WindowY, WindowH;	/* window pos, name-only link to word WindowX/Y/W/H */
/* STAGE5: real far-string bytes TBD (placeholder initializers) */
/* The 4 end-text far blocks live in FARSTR.OBJ as separate paragraph-aligned FAR_DATA segments
   (paragraphs 0x1fa6/1fac/1fb1/1fb3), so far-ptr refs resolve to paragraph:0 like the image; bcc
   would otherwise combine these into one segment (base:offset). See gen_farstr_obj.py. */
extern char far g_1fa6[];
extern char far g_1fac[];
extern char far g_1fb1[];
extern char far g_1fb3[];

#define FB(o) (grneeded[o] |= ca_levelbit)
/* ---- F_EE55 ---- */
void F_EE55(void)
{
	objtype *ob;
	unsigned y;
	unsigned j;
	int tile;
	unsigned far *ptr;
	register unsigned i;
	register unsigned x;

	mod4_1D90();
	memset(g_cbbd, 0, 0x4a);
	ptr = (unsigned far *)MK_FP(mapsegs[2], 0);
	for (y = 0; y < mapheight; y++) {
		for (x = 0; x < mapwidth; x++) {
			tile = *ptr;
			ptr++;
			if (!tile)
				continue;
			switch (tile) {
			case 1:
				mod7_000E(x, y, 1);
				mod8_000B();
				g_cbbd[1] = 1;
				FB(0xfd);
				break;
			case 2:
				mod7_000E(x, y, -1);
				mod8_000B();
				g_cbbd[1] = 1;
				FB(0xfd);
				break;
			case 3:
				mod8_0512(x, y);
				mod8_000B();
				g_cbbd[10] = 1;
				FB(0xfd);
				break;
			case 4:
				mod10_026F(x, y);
				g_cbbd[17] = 1;
				break;
			case 50:
				if (g_7aee < 3) break;
			case 49:
				if (g_7aee < 2) break;
			case 5:
				mod11_039D(x, y);
				g_cbbd[29] = 1;
				break;
			case 6:
				mod12_0DA7(x, y);
				g_cbbd[14] = 1;
				break;
			case 52:
				if (g_7aee < 3) break;
			case 51:
				if (g_7aee < 2) break;
			case 7:
				mod11_0008(x, y);
				g_cbbd[24] = 1;
				break;
			case 46:
				if (g_7aee < 3) break;
			case 45:
				if (g_7aee < 2) break;
			case 8:
				mod10_0B69(x, y);
				g_cbbd[23] = 1;
				break;
			case 9:
				mod11_01C4(x, y);
				g_cbbd[28] = 1;
				break;
			case 10:
				mod11_072E(x, y);
				g_cbbd[15] = 1;
				for (i = 0x15e; i <= 0x161; i++)
					FB(i);
				break;
			case 11:
				mod11_06B4(x, y);
				g_cbbd[15] = 1;
				for (i = 0x15e; i <= 0x161; i++)
					FB(i);
				break;
			case 12:
				mod11_08EC(x, y);
				g_cbbd[27] = 1;
				break;
			case 13:
				mod10_055F(x, y);
				g_cbbd[18] = 1;
				g_cbbd[36] = 1;
				break;
			case 48:
				if (g_7aee < 3) break;
			case 47:
				if (g_7aee < 2) break;
			case 14:
				mod11_0ACA(x, y);
				g_cbbd[25] = 1;
				break;
			case 88:
				if (g_7aee < 3) break;
			case 87:
				if (g_7aee < 2) break;
			case 15:
				mod12_0682(x, y);
				g_cbbd[20] = 1;
				break;
			case 16:
				mod12_0A99(x, y);
				g_cbbd[21] = 1;
				break;
			case 24:
				if (g_7aee < 3) break;
			case 23:
				if (g_7aee < 2) break;
			case 17:
				mod12_0B51(x, y);
				g_cbbd[33] = 1;
				break;
			case 18:
				mod12_0000(x, y);
				g_cbbd[16] = 1;
				break;
			case 19:
				mod12_0439(x, y);
				g_cbbd[19] = 1;
				break;
			case 74:
				if (g_7aee < 3) break;
			case 73:
				if (g_7aee < 2) break;
			case 20:
				mod10_0A90(x, y);
				g_cbbd[22] = 1;
				break;
			case 21:
				mod10_0447(x, y);
				g_cbbd[12] = 1;
				break;
			case 44:
				if (g_7aee < 3) break;
			case 43:
				if (g_7aee < 2) break;
			case 22:
				mod10_0302(x, y);
				g_cbbd[11] = 1;
				break;
			case 25:
				mod16_0AF3(x, y, 1);
				break;
			case 26:
				mod16_0AF3(x, y, 0);
				break;
			case 27: case 28: case 29: case 30:
				mod11_0CAC(x, y, tile - 27);
				g_cbbd[26] = 1;
				break;
			case 32:
				mod11_10FE(x, y);
				g_cbbd[26] = 1;
				break;
			case 33:
				mod10_0006(x, y);
				break;
			case 34:
				if (g_7ada < 5) {
					mod10_01A9(x, y, 11);
					g_cbbd[g_19d2] = 1;
				}
				break;
			case 35:
				mod12_0FC3(x, y);
				FB(0x1ae);
				break;
			case 42:
				F_FB50(x, y);
				mod8_000B();
				g_cbbd[32] = 1;
				for (i = 0xdb; i <= 0xe2; i++)
					FB(i);
				FB(0xfd);
				break;
			case 83: case 84: case 85: case 86:
				if (g_7aee < 3) break;
				mod12_0E2D(x, y, tile - 83);
				g_cbbd[31] = 1;
				break;
			case 79: case 80: case 81: case 82:
				if (g_7aee < 2) break;
				mod12_0E2D(x, y, tile - 79);
				g_cbbd[31] = 1;
				break;
			case 53: case 54: case 55: case 56:
				mod12_0E2D(x, y, tile - 53);
				g_cbbd[31] = 1;
				break;
			case 57: case 58: case 59: case 60: case 61: case 62:
			case 63: case 64: case 65: case 66: case 67: case 68:
				mod10_01A9(x, y, tile - 57);
				g_cbbd[g_194a[tile]] = 1;
				break;
			case 69: case 70: case 71: case 72:
				mod12_0CDE(x, y, tile - 69);
				g_cbbd[34] = 1;
				break;
			case 75:
				g_cbbd[35] = 1;
				break;
			case 78:
				if (g_7aee < 3) break;
			case 77:
				if (g_7aee < 2) break;
			case 76:
				mod10_05BB(x, y);
				g_cbbd[18] = 1;
				break;
			}
		}
	}
	for (ob = g_a858; ob; ob = ob->_48)
		if (ob->_00[1] != 2)
			ob->_00[1] = 0;
	for (i = 0; i < 37; i++) {
		if (g_cbbd[i]) {
			for (j = g_1860[i]; j <= g_18aa[i]; j++)
				FB(j);
		}
	}
}

/* ---- F_F497 ---- */
void F_F497(void)
{
	mod18_0AF1();
	mod4_2084();
	mod13_14AF();
	grneeded[0x72] |= ca_levelbit;
	grneeded[0x6f] |= ca_levelbit;
	grneeded[0x70] |= ca_levelbit;
	mod13_182D(0);
	mod22_0982();
	mod19_1046(0x1a, 8);
	mod22_0C62(WindowX, WindowY, 0x72);
	PrintY += 6;
	WindowW -= 0x30;
	WindowX += 0x30;
	mod19_0EB1(g_1bb5);
	if (mapon == 7)
		mod19_0EB1(g_19d4[0]);
	else
		mod19_0EB1(g_19d4[1]);
	mod22_0A84();
	mod18_09E5(0x2d);
	mod23_0AD7(0x3c);
	mod14_08B6();
	mod14_0EED();
	mod19_1046(0x1a, 8);
	mod22_0C62(WindowX + WindowW - 0x30, WindowY, 0x6f);
	WindowW -= 0x30;
	PrintY += 0xc;
	if (mapon == 7)
		mod19_0EB1(g_19d4[2]);
	else
		mod19_0EB1(g_19d4[3]);
	mod22_0A84();
	mod23_0AD7(0x1e);
	mod14_08B6();
	mod14_0EED();
	mod22_0C62(WindowX + WindowW, WindowY, 0x70);
	mod22_0A84();
	mod23_0AD7(0x1e);
	mod14_08B6();
	mod14_0EED();
	mod13_14CF();
	mod4_20B9(g_7aea);
	g_a856->_40 = -1;
	g_a856->_3e = -1;
	g_a856->_42[0] = -1;
	g_a856->_42[1] = -1;
}

/* ---- F_F62B ---- */
void F_F62B(void)
{
	char buf[200];

	mod18_0AF1();
	mod13_14AF();
	grneeded[0x6e] |= ca_levelbit;
	grneeded[0x6f] |= ca_levelbit;
	grneeded[0x71] |= ca_levelbit;
	mod13_182D(0);
	mod22_0982();
	mod4_20B9(-1);
	mod19_1046(0x1a, 8);
	mod22_0C62(WindowX, WindowY, 0x6e);
	PrintY += 6;
	WindowW -= 0x30;
	WindowX += 0x30;
	_fstrcpy(buf, g_1fa6);
	mod19_0EB1(buf);
	mod22_0A84();
	mod23_0AD7(0x3c);
	mod14_08B6();
	mod14_0EED();
	mod19_1046(0x1a, 8);
	mod22_0C62(WindowX, WindowY, 0x6e);
	PrintY += 6;
	WindowW -= 0x30;
	WindowX += 0x30;
	_fstrcpy(buf, g_1fac);
	mod19_0EB1(buf);
	mod22_0A84();
	mod23_0AD7(0x3c);
	mod14_08B6();
	mod14_0EED();
	mod19_1046(0x1a, 8);
	mod22_0C62(WindowX + WindowW - 0x30, WindowY, 0x6f);
	WindowW -= 0x30;
	PrintY += 0xc;
	_fstrcpy(buf, g_1fb1);
	mod19_0EB1(buf);
	mod22_0A84();
	mod23_0AD7(0x3c);
	mod14_08B6();
	mod14_0EED();
	mod19_1046(0x1a, 8);
	mod22_0C62(WindowX, WindowY, 0x6e);
	PrintY += 6;
	WindowW -= 0x30;
	WindowX += 0x30;
	_fstrcpy(buf, g_1fb3);
	mod19_0EB1(buf);
	mod22_0A84();
	mod23_0AD7(0x3c);
	mod14_08B6();
	mod14_0EED();
	mod19_1046(0x1a, 8);
	mod22_0C62(WindowX + WindowW - 0x30, WindowY, 0x6f);
	mod22_0C62(WindowX + WindowW - 0x28, WindowY + 0x18, 0x71);
	mod22_0A84();
	mod23_0AD7(0x1e);
	mod14_08B6();
	mod14_0EED();
	mod4_2084();
	mod13_14CF();
	mod4_20B9(g_7aea);
}

/* ---- F_F8B8 ---- */
void F_F8B8(void)
{
	mod18_0AF1();
	mod13_14AF();
	mod13_10F9(0x6f);
	mod19_1046(0x1a, 8);
	mod22_0C62(WindowX + WindowW - 0x30, WindowY, 0x6f);
	WindowW -= 0x30;
	PrintY += 0xc;
	mod19_0EB1(g_1bcd);
	mod22_0A84();
	mod23_0AD7(0x1e);
	mod14_08B6();
	mod14_0EED();
	mod13_14CF();
}

/* ---- F_F934 ---- */
void F_F934(void)
{
	mod18_0AF1();
	mod13_14AF();
	grneeded[0x6f] |= ca_levelbit;
	grneeded[0x70] |= ca_levelbit;
	mod13_182D(0);
	mod19_1046(0x1a, 8);
	mod22_0C62(WindowX + WindowW - 0x30, WindowY, 0x6f);
	WindowW -= 0x30;
	PrintY += 0xc;
	mod19_0EB1(g_1bdb);
	mod22_0A84();
	mod23_0AD7(0x1e);
	mod14_08B6();
	mod14_0EED();
	mod22_0C62(WindowX + WindowW, WindowY, 0x70);
	mod22_0A84();
	mod23_0AD7(0x1e);
	mod14_08B6();
	mod14_0EED();
	mod13_14CF();
}

/* ---- F_F9F7 ---- */
void F_F9F7(void)
{
	mod18_0AF1();
	mod13_14AF();
	grneeded[0x6e] |= ca_levelbit;
	grneeded[0x6f] |= ca_levelbit;
	grneeded[0x70] |= ca_levelbit;
	mod13_182D(0);
	mod4_20B9(-1);
	mod22_0982();
	mod19_1046(0x1a, 8);
	mod22_0C62(WindowX, WindowY, 0x6e);
	PrintY += 6;
	WindowW -= 0x30;
	WindowX += 0x30;
	if (mapon == 0x11)
		mod19_0EB1(g_1d43);
	else
		mod19_0EB1(g_1da7);
	mod22_0A84();
	mod23_0AD7(0x3c);
	mod14_08B6();
	mod14_0EED();
	mod19_1046(0x1a, 8);
	mod22_0C62(WindowX + WindowW - 0x30, WindowY, 0x6f);
	WindowW -= 0x30;
	PrintY += 0xc;
	mod19_0EB1(g_19dc[g_7ae0]);
	mod22_0A84();
	mod23_0AD7(0x1e);
	mod14_08B6();
	mod14_0EED();
	mod22_0C62(WindowX + WindowW, WindowY, 0x70);
	mod22_0A84();
	mod23_0AD7(0x1e);
	mod14_08B6();
	mod14_0EED();
	g_7ae0++;
	mod13_14CF();
	mod4_2084();
}

/* ---- F_FB50 ---- */
void F_FB50(int a, int b)
{
	g_a858->_00[0] = 2;
	g_a858->_00[1] = 2;
	g_a858->_20 = 1;
	g_a858->y = a << 8;
	g_a858->x = b << 8;
	g_a858->_0e = 1;
	g_a858->_10 = 1;
	g_a858->_06 = 2;
	mod6_118C(g_a858, 0x19ec);
}

/* ---- F_FB95 ---- */
void F_FB95(objtype *ob)
{
	ob->_42[1] = 0;
	mod4_1E03(1);
	if (ob->_0e == -1)
		g_a85a->y = ob->y;
	else
		g_a85a->y = ob->y + 0x180;
	g_a85a->x = ob->x;
	g_a85a->_00[0] = 1;
	g_a85a->_20 = 3;
	g_a85a->_00[1] = 3;
	g_a85a->_06 = 0;
	g_a85a->ymove = -24;
	g_a85a->xmove = 4;
	switch ((unsigned)(mod21_0038() / 64)) {
	case 0: mod6_118C(g_a85a, 0x1a64); break;
	case 1: mod6_118C(g_a85a, 0x1a82); break;
	case 2: mod6_118C(g_a85a, 0x1aa0); break;
	case 3: mod6_118C(g_a85a, 0x1abe); break;
	}
	mod18_09E5(0x24);
}

/* ---- F_FC69 ---- */
void F_FC69(objtype *ob)
{
	long i;
	int dx;
	int dy;
	int xneg;
	int yflag;

	xneg = ob->xmove < 0;
	yflag = ob->ymove < 4;
	ob->_42[1] = ob->_42[1] + tics;
	if ((int)ob->_42[1] > 0x3c)
		F_FB95(ob);
	if (g_c64b && !g_c649) {
		g_c649 = 1;
		if (g_a850)
			ob->xmove = g_a850 * 18;
		if (g_a852)
			ob->ymove = g_a852 * 18;
		ob->_1c = ((objtype *)ob->_1c)->_1c;
		if (g_a850)
			ob->_0e = g_a850;
	}
	for (i = lasttimecount - tics; i < lasttimecount; i++) {
		if (!(i & 7)) {
			if (ob->xmove > 12) dx = -3;
			else if (ob->xmove > 0) dx = -1;
			else if (ob->xmove > -12) dx = 1;
			else dx = 3;
			dx += g_a850;
			dx += g_a850;
			ob->xmove += dx;
			if (!g_a850 && (ob->xmove < 0) != xneg)
				ob->xmove = 0;
			if (ob->ymove > 12) dy = -3;
			else if (ob->ymove > 4) dy = -1;
			else if (ob->ymove > -12) dy = 1;
			else dy = 3;
			dy += g_a852;
			dy += g_a852;
			ob->ymove += dy;
			if (!g_a852 && ob->ymove > 4 && yflag)
				ob->ymove = 0;
		}
		g_c9a5 += ob->xmove;
		g_c9a3 += ob->ymove;
	}
}

/* ---- F_FDF5 ---- */
void F_FDF5(objtype *ob)
{
	ob->_42[1] = ob->_42[1] + tics;
	if ((int)ob->_42[1] > 0x3c)
		F_FB95(ob);
	if (g_c64b && !g_c649) {
		g_c649 = 1;
		ob->xmove = g_a850 * 18;
		if (g_a852)
			ob->ymove = g_a852 * 18;
		if (ob->_1c == 0x1a28)
			ob->_1c = 0x1a46;
		else
			ob->_1c = 0x1a28;
	}
	g_c9a5 = g_c9a5 + ob->xmove * tics;
	g_c9a3 = g_c9a3 + ob->ymove * tics;
	if (g_c9a5 > 0)
		ob->_0e = 1;
	else if (g_c9a5 < 0)
		ob->_0e = -1;
	g_c9a3 = g_c9a3 + (tics << 2);
}

/* ---- F_FEA8 ---- */
void F_FEA8(big *p, objtype *hit)
{
	switch (hit->_00[0]) {
	case 4:
		switch (hit->_3e) {
		case 0: case 1: case 2: case 3: case 4: case 5:
		case 6: case 7: case 8: case 9: case 10: case 11:
			mod18_09E5(g_13dc[hit->_3e]);
			hit->_00[0] = 1;
			hit->_20 = 3;
			hit->_1e = g_140c[hit->_3e];
			mod4_1EE4(g_13f4[hit->_3e]);
			if (hit->_3e < 4)
				g_7ae2[hit->_3e]++;
			else if (hit->_3e == 10)
				g_7aec++;
			else if (hit->_3e == 11)
				g_7ada += g_13d4[g_7aee];
			mod6_120A(hit, 0x1f28);
			break;
		}
		break;
	case 6:
		g_7af2 = 3;
		break;
	}
	p++;
}

/* ---- F_FF75 ---- */
void F_FF75(objtype *ob)
{
	if ((ob->_38 && ob->xmove < 0) || (ob->_3c && ob->xmove > 0))
		ob->xmove = 0;
	if ((ob->_36 && ob->ymove > 0) || (ob->_3a && ob->ymove < 0))
		ob->ymove = 0;
	mod16_1629(&ob->_46, ob->y, ob->x, ob->_1e, 0, ob->_20);
}

