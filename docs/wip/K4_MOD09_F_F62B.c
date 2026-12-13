/* K4_MOD09 F_F62B: four-page text dialog using far string literals copied to a local buffer */
#include <dos.h>
#include <string.h>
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


typedef struct {
	int	_00[7];		/* 0x00..0x0d */
	int	_0e;		/* 0x0e */
	int	_10, _12;	/* 0x10,0x12 */
	void	(far *think)(objtype *, objtype *);	/* 0x14 */
} statetype;

extern byte far g_2a88[];
extern byte g_7b6e;
extern int g_7aea, g_7ae0;
extern word g_a5b3, g_a5b5, g_a5b7;
extern int g_a860, g_a86f;
extern objtype *g_a856;
extern char *g_19d4[], *g_19dc[];
extern char g_1bb5[], g_1bcd[], g_1bdb[], g_1d43[], g_1da7[];
char far g_1fa6[] = "a";
char far g_1fac[] = "b";
char far g_1fb1[] = "c";
char far g_1fb3[] = "d";
extern void far mod18_0AF1(void), mod13_14AF(void), mod4_2084(void), mod22_0982(void), mod22_0A84(void);
extern void far mod14_08B6(void), mod14_0EED(void), mod13_14CF(void);
extern void far mod13_182D(int), mod13_10F9(int), mod4_20B9(int), mod18_09E5(int), mod23_0AD7(int);
extern void far mod19_1046(int, int), mod19_0EB1(char *), mod22_0C62(int, int, int);

void F_F62B(void)
{
	char buf[200];

	mod18_0AF1();
	mod13_14AF();
	g_2a88[0x6e] |= g_7b6e;
	g_2a88[0x6f] |= g_7b6e;
	g_2a88[0x71] |= g_7b6e;
	mod13_182D(0);
	mod22_0982();
	mod4_20B9(-1);
	mod19_1046(0x1a, 8);
	mod22_0C62(g_a5b5, g_a860, 0x6e);
	g_a5b7 += 6;
	g_a5b3 -= 0x30;
	g_a5b5 += 0x30;
	_fstrcpy(buf, g_1fa6);
	mod19_0EB1(buf);
	mod22_0A84();
	mod23_0AD7(0x3c);
	mod14_08B6();
	mod14_0EED();
	mod19_1046(0x1a, 8);
	mod22_0C62(g_a5b5, g_a860, 0x6e);
	g_a5b7 += 6;
	g_a5b3 -= 0x30;
	g_a5b5 += 0x30;
	_fstrcpy(buf, g_1fac);
	mod19_0EB1(buf);
	mod22_0A84();
	mod23_0AD7(0x3c);
	mod14_08B6();
	mod14_0EED();
	mod19_1046(0x1a, 8);
	mod22_0C62(g_a5b5 + g_a5b3 - 0x30, g_a860, 0x6f);
	g_a5b3 -= 0x30;
	g_a5b7 += 0xc;
	_fstrcpy(buf, g_1fb1);
	mod19_0EB1(buf);
	mod22_0A84();
	mod23_0AD7(0x3c);
	mod14_08B6();
	mod14_0EED();
	mod19_1046(0x1a, 8);
	mod22_0C62(g_a5b5, g_a860, 0x6e);
	g_a5b7 += 6;
	g_a5b3 -= 0x30;
	g_a5b5 += 0x30;
	_fstrcpy(buf, g_1fb3);
	mod19_0EB1(buf);
	mod22_0A84();
	mod23_0AD7(0x3c);
	mod14_08B6();
	mod14_0EED();
	mod19_1046(0x1a, 8);
	mod22_0C62(g_a5b5 + g_a5b3 - 0x30, g_a860, 0x6f);
	mod22_0C62(g_a5b5 + g_a5b3 - 0x28, g_a860 + 0x18, 0x71);
	mod22_0A84();
	mod23_0AD7(0x1e);
	mod14_08B6();
	mod14_0EED();
	mod4_2084();
	mod13_14CF();
	mod4_20B9(g_7aea);
}
