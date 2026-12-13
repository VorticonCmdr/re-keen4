/* K4_MOD09 F_EE55 @0xEE55 size 0x642 (1602B incl. 0xB0 jump table @F3E7): ScanInfoPlane.
 * Single function (only one prologue/retf; the rest is the 88-entry case table).
 * Clears g_cbbd[37] "needed" flags, walks the info plane (g_a86d) y/x, switch(tile 1..88)
 * calls a per-object spawn routine, sets g_cbbd[n]=1, marks far chunk bytes; then resets
 * non-"2" states in the object list and ORs g_7b6e into the far chunk ranges of flagged entries. */
#include <dos.h>
typedef unsigned char byte;
typedef unsigned word;

typedef struct objtype_s {
	word	_00[2];		/* 0x00..0x03 */
	int	_04;		/* 0x04 */
	word	_06;		/* 0x06 */
	int	_08;		/* 0x08 */
	int	y;		/* 0x0a */
	int	x;		/* 0x0c */
	int	_0e;		/* 0x0e state/dir */
	word	_10;		/* 0x10 */
	int	_12;		/* 0x12 */
	word	_14;		/* 0x14 */
	int	xmove;		/* 0x16 */
	int	ymove;		/* 0x18 */
	word	_1a;		/* 0x1a */
	int	_1c;		/* 0x1c */
	int	_1e;		/* 0x1e */
	int	_20;		/* 0x20 */
	word	_22[7];		/* 0x22..0x2f */
	word	_30[3];		/* 0x30..0x35 */
	int	_36;		/* 0x36 */
	int	_38;		/* 0x38 */
	word	_3a;		/* 0x3a */
	int	_3c;		/* 0x3c */
	int	_3e;		/* 0x3e */
	int	_40;		/* 0x40 */
	word	_42[2];		/* 0x42..0x45 */
	void	*_46;		/* 0x46 */
	struct objtype_s *_48;	/* 0x48 next object (added; sizeof 0x4a) */
} objtype;

extern word g_a864, g_a866, g_a86d;
extern objtype *g_a858;
extern int g_7aee, g_7ada, g_19d2;
extern byte g_7b6e;
extern word g_194a[], g_1860[], g_18aa[];
extern int g_cbbd[];
extern void far mod4_1D90(void);
extern void far mod0_310A(void *, int, int);
extern void far mod7_000E(int, int, int);
extern void far mod8_000B(void);
extern void far mod8_0512(int, int);
extern void far mod10_0006(int, int);
extern void far mod10_01A9(int, int, int);
extern void far mod10_026F(int, int);
extern void far mod10_0302(int, int);
extern void far mod10_0447(int, int);
extern void far mod10_055F(int, int);
extern void far mod10_05BB(int, int);
extern void far mod10_0A90(int, int);
extern void far mod10_0B69(int, int);
extern void far mod11_0008(int, int);
extern void far mod11_01C4(int, int);
extern void far mod11_039D(int, int);
extern void far mod11_06B4(int, int);
extern void far mod11_072E(int, int);
extern void far mod11_08EC(int, int);
extern void far mod11_0ACA(int, int);
extern void far mod11_0CAC(int, int, int);
extern void far mod11_10FE(int, int);
extern void far mod12_0000(int, int);
extern void far mod12_0439(int, int);
extern void far mod12_0682(int, int);
extern void far mod12_0A99(int, int);
extern void far mod12_0B51(int, int);
extern void far mod12_0CDE(int, int, int);
extern void far mod12_0DA7(int, int);
extern void far mod12_0E2D(int, int, int);
extern void far mod12_0FC3(int, int);
extern void far mod16_0AF3(int, int, int);
extern void F_FB50(int, int);

extern byte far g_2a88[];	/* far data segment 2A88 (needed-chunk flags) */
#define FB(o) (g_2a88[o] |= g_7b6e)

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
	mod0_310A(g_cbbd, 0, 0x4a);
	ptr = (unsigned far *)MK_FP(g_a86d, 0);
	for (y = 0; y < g_a864; y++) {
		for (x = 0; x < g_a866; x++) {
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
