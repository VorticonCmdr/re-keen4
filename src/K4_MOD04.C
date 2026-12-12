// K4_MOD04.C - Keen 4 game module 4 (DEBUG keys: object list, warp, border,
// VBL, etc.).  Reconstructed from the image (no source sibling). Stage 4.
#include "ID_HEADS.H"
#pragma hdrstop

//===========================================================================
// Object record (only the fields this module touches are named).
typedef struct obj {
	int		f0;		/* 0x00 */
	int		f2;		/* 0x02 obclass */
	char		pad4[0x44];	/* 0x04 */
	struct obj	*next;		/* 0x48 */
	int		f4a;		/* 0x4a */
} obj;					/* size 0x4c */

extern obj	*g_a858;			// object list head @0xa858
extern unsigned	g_a5b7;				// window var @0xa5b7
extern char	g_3be[], g_3cf[];		// debug strings

extern void	mod22_0982(void);		// mod22:0982
extern void	mod22_0A84(void);		// mod22:0A84 VW_UpdateScreen
extern void	mod19_1046(int a, int b);	// mod19:1046 US_CenterWindow
extern void	mod19_0CED(char *s);		// mod19:0CED US_CPrint
extern void	mod19_0EB1(char *s);		// mod19:0EB1 US_Print
extern void	mod19_0D66(unsigned long n);	// mod19:0D66 US_PrintUnsigned
extern void	mod14_0EED(void);		// mod14:0EED IN_Ack

extern char	g_3e2[], g_3ef[], g_3fc[], g_408[], g_416[], g_424[];	// mem strings
extern long	g_a095, g_a099, g_a09d;		// MM near-heap segment sizes
extern long	mod15_0E88(void);		// mod15:0E88 MM_UsedMemory
extern long	mod15_0EEF(void);		// mod15:0EEF MM_FreeMemory
extern void	mod15_0D46(void);		// mod15:0D46

// ---- SpriteTest (@072B7) support ----------------------------------------
typedef struct {			// sprite-table entry @ g_c7d7:0xf748, 0x12 bytes
	int	f0, f2, f4, f6, f8, fa, fc, fe, f10;
} sprtab;

extern unsigned	g_a5b9;				// window var @0xa5b9
extern unsigned	g_c7d7;				// sprite-table segment @0xc7d7
extern unsigned	g_7b6f[];			// per-sprite grseg table @0x7b6f
extern char	g_427[], g_433[], g_43f[], g_47f[], g_481[], g_483[],
		g_485[], g_487[], g_489[], g_48b[], g_48d[], g_48f[],
		g_491[], g_493[], g_499[], g_49b[], g_4a2[];
extern void	mod19_0D8E(unsigned long n);	// mod19:0D8E US_PrintUnsigned (hex)
extern void	mod22_0DBC(int a, int b, int c, int d, int e);	// mod22:0DBC VWB_Bar
extern void	mod22_0E4C(int a, int b, int c);			// mod22:0E4C draw sprite
extern unsigned char mod14_0E2D(void);		// mod14:0E2D IN_UserInput (scancode)

//===========================================================================
// @07159 DebugObjects - count active/inactive objects and show the tally.
//===========================================================================
void Func7159(void)
{
	unsigned	total;		/* [bp-2] */
	register unsigned di;		/* active count -> DI */
	register obj	*si;		/* list walk -> SI */

	di = total = 0;
	si = g_a858;
	while (si != 0)
	{
		if (si->f2 != 0)
			di++;
		else
			total++;
		si = si->next;
	}
	mod22_0982();
	mod19_1046(0x12, 4);
	g_a5b7 += 7;
	mod19_0CED(g_3be);
	mod19_0D66(di);
	mod19_0CED(g_3cf);
	mod19_0D66(total);
	mod22_0A84();
	mod14_0EED();
}

//===========================================================================
// @071DD DebugMemory - show Total/Used/Free near-heap memory in KB.
//===========================================================================
void Func71DD(void)
{
	mod22_0982();
	mod19_1046(0x10, 7);
	mod19_0EB1(g_3e2);
	mod19_0EB1(g_3ef);
	mod19_0CED(g_3fc);
	mod19_0D66((g_a09d + g_a095 + g_a099) / 0x400);
	mod19_0CED(g_408);
	mod19_0D66(mod15_0E88() / 0x400);
	mod19_0CED(g_416);
	mod19_0D66(mod15_0EEF() / 0x400);
	mod19_0CED(g_424);
	mod22_0A84();
	mod14_0EED();
	mod15_0D46();
}

//===========================================================================
// @072B7 SpriteTest - interactive sprite/chunk viewer (debug).
//===========================================================================
void Func72B7(void)
{
	int		winx2, winx, saved_si, savex, winx3;	/* [bp-2..-0xa] */
	sprtab far	*sprptr;		/* [bp-0xe] */
	unsigned	grseg;			/* [bp-0x10] */
	unsigned	size;			/* [bp-0x12] */
	unsigned	sc;			/* [bp-0x14] */
	long		accum;			/* [bp-0x18] */
	register int	si;
	register int	di;

	mod22_0982();
	mod19_1046(0x1e, 0x11);
	accum = 0;
	mod19_0EB1(g_427);
	mod19_0EB1(g_433);
	winx = g_a5b7;
	winx2 = (g_a5b9 + 0x38) & 0xfff8;
	winx3 = winx2 + 0x28;
	mod19_0CED(g_43f);
	savex = g_a5b7;
	si = 0x7c;
	di = 0;

	while (1)
	{
	if (si >= 0x209)
		si = 0x208;
	else if (si < 0x7c)
		si = 0x7c;
	sprptr = (sprtab far *)MK_FP(g_c7d7, si * 0x12 + 0xf748);
	grseg = g_7b6f[si];
	mod22_0DBC(winx2, winx, 0x28, savex - winx, 0xf);
	g_a5b9 = winx2;
	g_a5b7 = winx;
	mod19_0D66((long)si);
	mod19_0CED(g_47f);
	g_a5b9 = winx2; mod19_0D66((long)sprptr->f0);  mod19_0CED(g_481);
	g_a5b9 = winx2; mod19_0D66((long)sprptr->f2);  mod19_0CED(g_483);
	g_a5b9 = winx2; mod19_0D8E((long)sprptr->f4);  mod19_0CED(g_485);
	g_a5b9 = winx2; mod19_0D8E((long)sprptr->f6);  mod19_0CED(g_487);
	g_a5b9 = winx2; mod19_0D8E((long)sprptr->f8);  mod19_0CED(g_489);
	g_a5b9 = winx2; mod19_0D8E((long)sprptr->fa);  mod19_0CED(g_48b);
	g_a5b9 = winx2; mod19_0D8E((long)sprptr->fc);  mod19_0CED(g_48d);
	g_a5b9 = winx2; mod19_0D8E((long)sprptr->fe);  mod19_0CED(g_48f);
	g_a5b9 = winx2; mod19_0D8E((long)sprptr->f10); mod19_0CED(g_491);
	g_a5b9 = winx2;
	if (grseg == 0)
		mod19_0CED(g_493);
	else
	{
		size = ((int far *)MK_FP(grseg, 0))[3]
			+ ((int far *)MK_FP(grseg, 0))[7] * 5;
		size = (size + 0xf) & 0xfff0;
		accum += size;
		mod19_0D66(size);
		mod19_0CED(g_499);
	}
	saved_si = si;
	do
	{
	mod22_0DBC(winx3, winx, 0x6e, savex - winx, 0xf);
	if (grseg != 0)
	{
		g_a5b9 = winx3;
		g_a5b7 = winx;
		mod19_0CED(g_49b);
		mod19_0D66((long)di);
		mod19_0CED(g_4a2);
		mod22_0E4C(winx3 + di * 2 + 0x10, g_a5b7, si);
	}
	mod22_0A84();
	sc = mod14_0E2D();
	switch (sc)
	{
	case 0x48:
		si++;
		break;
	case 0x50:
		si--;
		break;
	case 0x49:
		si += 0xa;
		if (si >= 0x209)
			si = 0x208;
		break;
	case 0x51:
		si -= 0xa;
		if (si < 0x7c)
			si = 0x7c;
		break;
	case 0x4b:
		if (--di == -1)
			di = 3;
		break;
	case 0x4d:
		if (++di == 4)
			di = 0;
		break;
	case 1:
		return;
	}
	}
	while (si == saved_si);
	}
}
