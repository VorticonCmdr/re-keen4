// K4_MOD04.C - Keen 4 game module 4 (DEBUG keys: object list, warp, border,
// VBL, etc.).  Reconstructed from the image (no source sibling). Stage 4.
#include "ID_HEADS.H"
#pragma hdrstop

//===========================================================================
// Object record (only the fields this module touches are named).
struct obj;

// Class definition record; obj->f1c points here (near ptr into DGROUP).
typedef struct objtype {
	char		cpad[0x14];		/* 0x00-0x13 */
	void		(far *contact)(struct obj *, struct obj *);	/* 0x14 */
	void		(far *think)(struct obj *);			/* 0x18 */
} objtype;

typedef struct obj {
	int		f0;		/* 0x00 */
	int		f2;		/* 0x02 obclass */
	int		f4;		/* 0x04 */
	int		f6;		/* 0x06 (no-clip flag) */
	char		pad8[0x14];	/* 0x08-0x1b */
	objtype		*f1c;		/* 0x1c class def (near ptr) */
	char		pad1e[4];	/* 0x1e-0x21 */
	unsigned	f22;		/* 0x22 */
	unsigned	f24;		/* 0x24 */
	unsigned	f26;		/* 0x26 */
	unsigned	f28;		/* 0x28 */
	char		pad2a[2];	/* 0x2a-0x2b */
	unsigned	f2c;		/* 0x2c */
	unsigned	f2e;		/* 0x2e */
	unsigned	f30;		/* 0x30 */
	unsigned	f32;		/* 0x32 */
	char		pad34[0x0a];	/* 0x34-0x3d */
	int		f3e;		/* 0x3e */
	int		f40;		/* 0x40 */
	int		f42;		/* 0x42 */
	int		f44;		/* 0x44 */
	int		f46;		/* 0x46 */
	struct obj	*next;		/* 0x48 */
	struct obj	*prev;		/* 0x4a */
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

// ---- DebugMemory-dump / page visualizer (@0763C) support ----------------
extern int	bioskey(int cmd);		// CM.LIB _bioskey
extern unsigned char g_a5c7;			// last scancode @0xa5c7
extern unsigned	g_a832, g_a834;			// EGA base offsets
extern void	mod14_08B6(void), mod14_0876(void);	// IN_ClearKeysDown / IN_Ack-ish
extern void	mod18_09E5(int page), mod18_0AF1(void), mod18_0993(void);
extern void	mod22_00E7(int x), mod22_02DD(int x), mod22_008E(void);
extern void	mod23_07DE(int a, int b);
extern void	mod23_0499(int a, int b, int c, int d);
extern void	mod19_05D6(void);
extern void	mod16_012D(void);
extern void	mod13_097F(void);
extern void	mod15_06EB(void);
extern void	mod0_057D(int a);

//===========================================================================
// @0763C DebugVideo - full-screen EGA page dump, wait ESC (debug).
//===========================================================================
void Func763C(void)
{
	register int	si;
	register unsigned di;

	mod14_08B6();
	while (!g_a5c7)
		;
	if (g_a5c7 != 0x1c)
	{
		mod14_08B6();
		return;
	}
	mod18_09E5(2);
	mod18_0AF1();
	di = g_a834 + g_a832;
	mod22_00E7(0xf);
	mod22_02DD(0x28);
	mod23_07DE(0, 0);
	if (di < 0xce00)
	{
		for (si = 0; si < 0xc8; si++)
			mod23_0499(di + (si << 6), si * 0x28, 0x28, 1);
	}
	else
	{
		for (si = 0xc7; si >= 0; si--)
			mod23_0499(di + (si << 6), si * 0x28, 0x28, 1);
	}
	mod14_0876();
	mod18_09E5(0x11);
	mod18_0AF1();
	mod19_05D6();
	mod18_0993();
	mod14_0876();
	mod16_012D();
	mod13_097F();
	mod15_06EB();
	while (((bioskey(0) >> 8) & 0xff) != 1)
		;
	mod22_008E();
	mod0_057D(0);
}

// ---- @0775F plane-table merge support -----------------------------------
extern unsigned	g_89a5[];			// table of segment values @0x89a5

//===========================================================================
// @0775F - merge two plane/mask tables (seg a into seg b area), debug.
// WIP: 40/98 b match.  Register alloc SOLVED by using NO register keyword
// (Borland -O auto: counter->DX, masked->SI, seg6->CX, value->DI == image).
// Remaining diff is pure ES-vs-BX scheduling in the far derefs: image loads
// ES first on the seg8 READ and BX first on the seg6 RMWs; this build does the
// opposite.  Not steerable via ptr-var or folded-offset forms (both tried).
//===========================================================================
void Func775F(int p6, int p8)
{
	unsigned	seg8, seg6;
	int		save, si, di, i;

	seg8 = g_89a5[p8];
	seg6 = g_89a5[p6];
	for (i = 0; i < 0x40; i++)
	{
		si = i & 0xf;
		/* pointer-add deref *(p+idx) schedules the ES load BEFORE the
		 * index (es-first); array index p[idx] schedules it after. The
		 * image loads ES before BX here, so the pointer form is used. */
		save = *((int far *)MK_FP(seg8, 0) + i + 0x10);
		di = ((int far *)MK_FP(seg8, 0))[si];
		((int far *)MK_FP(seg6, 0))[si] &= di;
		((int far *)MK_FP(seg6, 0))[i + 0x10] &= di;
		((int far *)MK_FP(seg6, 0))[i + 0x10] |= save;
	}
}
/* NOTE: @0775F is 61/98 bytes - remaining diff at the seg6[si] write is an
 * ES-switch scheduling nuance: the image computes the BX offset before the
 * `mov es,cx` (register-sourced ES emitted late); every C form tried emits
 * `mov es,cx` first.  Deferred. */

// ---- @077C1 WallDebug tile-property scan support ------------------------
extern unsigned	g_c923;				// map plane segment @0xc923
extern char	g_4a4[], g_4ac[], g_4cf[];	// "WORKING" + WallDebug fmt strings
extern char	g_7af6[], g_7b0a[];		// scratch number + message buffers
extern void	mod19_0E13(char *s);		// mod19:0E13 US_CPrint-ish
extern void	mod13_10F9(int chunk);		// mod13:10F9
extern void	mod1_0223(char *s);		// mod1:0223 debug log line
extern char	*STRCPY(char *d, char *s);	// CM.LIB strcpy (far call, not inlined)
extern char	*STRCAT(char *d, char *s);	// CM.LIB strcat
extern char	*LTOA1(int v, char *b, int r);	// CM.LIB itoa/ltoa

//===========================================================================
// @077C1 WallDebug - scan every tile, report & merge its wall-property planes.
// Four planes at far offsets 0xbb2/0x227a/0x1716/0x2dde in the map segment
// (g_c923); planes 3 & 4 also log a message line for values > 1.
//===========================================================================
void Func77C1(void)
{
	int	si;
	int	di;

	mod22_0982();
	mod19_1046(0x18, 3);
	mod19_0E13(g_4a4);
	mod22_0A84();
	for (si = 0x787; si < 0x797; si++)
		mod13_10F9(si);
	for (si = 0; si < 0xb64; si++)
	{
		if (g_89a5[si] == 0)
			continue;
		di = ((unsigned char far *)MK_FP(g_c923, 0))[si + 0xbb2] & 7;
		if (di != 0)
			Func775F(si, di + 0x6b);
		di = ((unsigned char far *)MK_FP(g_c923, 0))[si + 0x227a] & 7;
		if (di != 0)
			Func775F(si, di + 0x73);
		di = ((unsigned char far *)MK_FP(g_c923, 0))[si + 0x1716] & 7;
		if (di > 1)
		{
			STRCPY(g_7b0a, g_4ac);
			LTOA1(si, g_7af6, 10);
			STRCAT(g_7b0a, g_7af6);
			mod1_0223(g_7b0a);
		}
		if (di != 0)
			Func775F(si, di + 0x72);
		di = ((unsigned char far *)MK_FP(g_c923, 0))[si + 0x2dde] & 7;
		if (di > 1)
		{
			STRCPY(g_7b0a, g_4cf);
			LTOA1(si, g_7af6, 10);
			STRCAT(g_7b0a, g_7af6);
			mod1_0223(g_7b0a);
		}
		if (di != 0)
			Func775F(si, di + 0x7a);
	}
}

// ---- @0792A DebugKeys dispatcher support --------------------------------
extern int	g_c729, g_c725, g_c709, g_c6ed, g_c70d, g_c6f7, g_c711,
		g_c72d, g_c72b, g_c6fb, g_c707, g_c6f1, g_c727, g_c6eb,
		g_c6f3, g_c721, g_c6b3;			// key / debug-gate flags
extern int	g_c6ab, g_c6ad, g_c6af;			// god / jump / slow toggles
extern int	g_3bd6, g_7b5e, g_7af2, g_6020, g_6022;
extern int	g_a87b, g_7aea, g_7aec, g_7ada, g_7ade;
extern int	g_7ae2[];				// free-items count table
extern char	g_4f2[], g_508[], g_515[], g_521[], g_52d[], g_53b[],
		g_54a[], g_559[], g_569[], g_578[], g_588[], g_5a8[];
extern int	mod19_11DB(int x, int y, char *s, char *d, int e, int m, int w);
extern void	mod3_0862(void), mod3_08F6(void), mod1_031D(void), mod7_13E9(void);
extern long	ATOL(char *s);				// CM.LIB atol
void		Func9034(unsigned points);		// fwd (GivePoints, same seg)

//===========================================================================
// @0792A DebugKeys - debug/cheat key dispatcher (border, god, warp, ...).
//===========================================================================
int Func792A(void)
{
	int	ok;
	int	si;
	int	di;

	if (g_c729 && g_c6b3)			/* border color */
	{
		mod22_0982();
		mod19_1046(0x18, 3);
		g_a5b7 += 6;
		mod19_0CED(g_4f2);
		mod22_0A84();
		ok = !mod19_11DB(g_6020, g_6022, g_7b0a, 0, 1, 2, 0);
		if (!ok)
		{
			di = ATOL(g_7b0a);
			if (di >= 0 && di <= 15)
				mod22_00E7(di);
		}
		return 1;
	}
	if (g_c725 && g_c6b3)			/* object list */
	{
		Func7159();
		return 1;
	}
	if (g_c709 && g_c6b3)
	{
		if (g_3bd6 == 0)
			mod3_0862();
		else if (g_3bd6 == 1)
		{
			mod3_08F6();
			g_7af2 = 2;
		}
		return 1;
	}
	if (g_c6ed && g_c6b3)
	{
		if (g_7b5e)
			mod1_031D();
		g_7af2 = 2;
	}
	if (g_c70d && g_c6b3)			/* god mode */
	{
		mod22_0982();
		mod19_1046(0xc, 2);
		if (g_c6ab)
			mod19_0E13(g_508);
		else
			mod19_0E13(g_515);
		mod22_0A84();
		mod14_0EED();
		g_c6ab ^= 1;
		return 1;
	}
	if (g_c6f7)				/* free items */
	{
		mod22_0982();
		mod19_1046(0xc, 3);
		mod19_0E13(g_521);
		for (si = 0; si < 4; si++)
			g_7ae2[si] = 0x63;
		g_7ada = 0x63;
		g_7ade = 1;
		mod22_0A84();
		mod14_0EED();
		Func9034(0xbb8);
		return 1;
	}
	if (g_c711)				/* jump cheat */
	{
		g_c6ad ^= 1;
		mod22_0982();
		mod19_1046(0x12, 3);
		if (g_c6ad)
			mod19_0E13(g_52d);
		else
			mod19_0E13(g_53b);
		mod22_0A84();
		mod14_0EED();
		return 1;
	}
	if (g_c72d)				/* memory */
	{
		Func71DD();
		return 1;
	}
	if (g_c72b)				/* no clipping */
	{
		mod22_0982();
		mod19_1046(0x12, 3);
		if (g_a858->f6 != 0)
		{
			mod19_0E13(g_54a);
			g_a858->f6 = 0;
		}
		else
		{
			mod19_0E13(g_559);
			g_a858->f6 = 1;
		}
		mod22_0A84();
		mod14_0EED();
		return 1;
	}
	if (g_c6fb)				/* video page dump */
	{
		mod14_08B6();
		Func763C();
		return 1;
	}
	if (g_c707 && g_c6b3)			/* slow motion */
	{
		g_c6af ^= 1;
		mod22_0982();
		mod19_1046(0x12, 3);
		if (g_c6af)
			mod19_0E13(g_569);
		else
			mod19_0E13(g_578);
		mod22_0A84();
		mod14_0EED();
		return 1;
	}
	if (g_c6f1)				/* sprite test */
	{
		Func72B7();
		return 1;
	}
	if (g_c727)				/* extra VBLs */
	{
		mod22_0982();
		mod19_1046(0x1e, 3);
		g_a5b7 += 6;
		mod19_0CED(g_588);
		mod22_0A84();
		ok = !mod19_11DB(g_6020, g_6022, g_7b0a, 0, 1, 2, 0);
		if (!ok)
		{
			di = ATOL(g_7b0a);
			if (di >= 0 && di <= 8)
				g_a87b = di;
		}
		return 1;
	}
	if (g_c6eb && g_c6b3)			/* warp to level */
	{
		mod22_0982();
		mod19_1046(0x1a, 3);
		g_a5b7 += 6;
		mod19_0CED(g_5a8);
		mod22_0A84();
		ok = !mod19_11DB(g_6020, g_6022, g_7b0a, 0, 1, 2, 0);
		if (!ok)
		{
			di = ATOL(g_7b0a);
			if (di > 0 && di <= 18)
			{
				g_7aea = di;
				g_7af2 = 4;
			}
		}
		return 1;
	}
	if (g_c6f3)				/* wall debug */
	{
		Func77C1();
		return 1;
	}
	if (g_c721)
	{
		g_7aec = 0;
		mod7_13E9();
		return 0;
	}
	return 0;
}

// ---- @07DAE cheat-code detector support ---------------------------------
extern int	g_c6c9[];			// Keyboard[] scancode flags @0xc6c9
extern char	g_5c5[];			// "Cheat Option!"
extern void	mod16_0D44(void);		// mod16:0D44

//===========================================================================
// @07DAE - detect the cheat-code key combo; if held, grant the cheat option.
//===========================================================================
void Func7DAE(void)
{
	register int	si;

	for (si = 0x1e; si <= 0x2c; si++)
	{
		if (si == 0x30 || si == 0x1e || si == 0x14)
			continue;
		if (g_c6c9[si] != 0)
			return;
	}
	mod19_1046(0x14, 7);
	g_a5b7 += 2;
	mod19_0EB1(g_5c5);
	mod22_0A84();
	mod14_0EED();
	mod16_0D44();
	g_7ada = 0x63;
	g_7aec++;
	g_7ae2[0] = g_7ae2[1] = g_7ae2[2] = g_7ae2[3] = 1;
}

// ---- @07E23 ServiceDebugKeys support ------------------------------------
extern obj	*g_a856;				// secondary object ptr @0xa856
extern int	g_c7d9, g_c701, g_c6c5, g_c6c3, g_c6c7, g_c64f, g_7af4, g_474a,
		g_a5bd, g_c6b1, g_c705, g_7a98, g_c751, g_c703, g_c6b7, g_c6bb,
		g_c6b9;					// flags
extern int	g_a5d0;					// view/scroll state
extern long	g_a5bf, g_a5ca;				// scroll-pos pair (dword copy)
extern char	g_60c[], g_613[];			// "PAUSED", "C:>"
extern void	mod18_0B09(void), mod18_0AFE(void);
extern void	mod18_073F(int a), mod18_07C4(int a);
extern void	mod5_09A5(void), mod20_2580(void), mod16_0132(void);
extern void	mod16_183E(int *p), mod22_00AA(int a), mod13_0B0A(void);
extern int	CPUTS(char *s);				// CM.LIB cputs
void		Func8833(void);				// fwd (same seg)
void		Func91D4(void);				// fwd (same seg)
void		Func9209(unsigned level);		// fwd (StartMusic, same seg)

//===========================================================================
// @07E23 ServiceDebugKeys - main debug/function-key service dispatcher.
//===========================================================================
void Func7E23(void)
{
	if (g_c7d9)
		return;
	if (g_c701 || (g_c6c5 && g_c6c3))
	{
		Func8833();
		mod14_08B6();
		mod16_0D44();
		g_a5ca = g_a5bf;
	}
	if (g_c6c7)				/* paused */
	{
		mod18_0B09();
		mod22_0982();
		mod19_1046(8, 3);
		mod19_0E13(g_60c);
		mod22_0A84();
		mod14_0EED();
		mod16_0D44();
		g_c6c7 = 0;
		mod18_0AFE();
	}
	if (g_a5c7 == 0x3b)
	{
		Func91D4();
		mod5_09A5();
		Func9209(g_7aea);
		if (g_c64f)
		{
			g_a856->f40 = 0xffff;
			g_a856->f3e = 0xffff;
			g_a856->f42 = 0xffff;
			g_a856->f44 = 0xffff;
		}
		mod16_0D44();
	}
	if (!g_7af4)
	{
		if ((g_a5c7 >= 0x3c && g_a5c7 <= 0x41) || g_a5c7 == 1)
		{
			mod22_0982();
			Func91D4();
			mod20_2580();
			mod16_0132();
			Func9209(g_7aea);
			if (g_c64f == 0 && g_a856->f46 != 0)
				mod16_183E(&g_a856->f46);
			if (g_c64f)
			{
				g_a856->f40 = 0xffff;
				g_a856->f3e = 0xffff;
				g_a856->f42 = 0xffff;
				g_a856->f44 = 0xffff;
			}
			mod14_08B6();
			if (g_474a)
				g_7af2 = 5;
			else if (g_a5bd == 0)
				mod16_0D44();
			if (g_c6b1)
			{
				g_c6b1 = 0;
				g_7af2 = 8;
			}
			if (g_a5bd)
				g_7af2 = 6;
			g_a5ca = g_a5bf;
		}
		if (g_a5c7 == 0x43)
		{
			mod22_008E();
			mod18_0B09();
			CPUTS(g_613);
			mod14_08B6();
			while (g_a5c7 != 1)
				;
			mod22_00AA(2);
			mod22_00E7(g_a5d0);
			mod16_0D44();
			mod14_08B6();
			g_a5ca = g_a5bf;
			mod18_0AFE();
		}
	}
	if (g_c729 && g_c705 && g_c6f1)
		Func7DAE();
	if (g_7a98 && g_c751 && Func792A())
	{
		mod16_0D44();
		g_a5ca = g_a5bf;
	}
	if (g_7af4 && g_c703 && g_a5c7 == 0x1f)
	{
		if (g_c6b7)
		{
			mod18_073F(0);
			mod18_07C4(0);
		}
		else if (g_c6bb)
		{
			mod18_073F(2);
			g_c6b9 = 0;
			mod18_07C4(1);
		}
		else
		{
			mod18_073F(1);
			mod18_07C4(0);
		}
		mod13_0B0A();
	}
	if (g_c703 && g_a5c7 == 0x10)
	{
		mod14_08B6();
		mod1_0223(0);
	}
}

// ---- @080F0 number-to-tiles renderer support ----------------------------
extern char	*LTOA(long v, char *buf, int radix);	// CM.LIB ltoa
extern int	STRLEN(char *s);			// CM.LIB strlen
extern void	mod22_0AA4(int x, int y, int tile);	// mod22:0AA4 draw tile

//===========================================================================
// @080F0 - render a long value as a right-justified row of digit tiles.
//===========================================================================
void Func80F0(int p1, int p2, int p3, int p4, long val)
{
	int		len;		/* [bp-2] */
	char		buf[0x14];	/* [bp-0x16] */
	register int	si;
	int		di;

	di = p1;
	LTOA(val, buf, 10);
	len = STRLEN(buf);
	si = p3;
	while (si > len)
	{
		mod22_0AA4(di, p2, p4);
		si--;
		di += 8;
	}
	while (si > 0)
	{
		mod22_0AA4(di, p2, p4 + buf[len - si] - 0x2f);
		si--;
		di += 8;
	}
}

// ---- @0816F score/status screen support ---------------------------------
extern int	g_a5b5, g_a5b3;				// print window width / color
extern int	g_7ae0, g_7aee, g_7adc;			// counts / state
extern long	g_7ad2, g_7ad6;				// score longs
extern char far	*g_18f4[];				// level-name far-ptr table
extern char	g_617[], g_620[], g_626[], g_62c[], g_634[], g_63a[],
		g_63f[], g_646[], g_64b[], g_650[], g_655[], g_65b[],
		g_661[], g_669[];
extern void	FSTRCPY(char far *d, char far *s);	// CM.LIB _fstrcpy (0x3d37)
extern void	mod1_0000(char *s, unsigned *w, unsigned *h);	// US_MeasureString

//===========================================================================
// @0816F - draw the tile-bordered score/status screen.
//===========================================================================
void Func816F(void)
{
	int		acc;		/* [bp-2]  (dead accumulator) */
	int		boxX;		/* [bp-4]  */
	int		boxW;		/* [bp-6]  */
	int		boxH;		/* [bp-8]  */
	unsigned	mw;		/* [bp-0xa] */
	unsigned	mh;		/* [bp-0xc] */
	register int	si;
	register int	di;

	boxX = 0x40;
	di = 0x10;
	boxW = 0xb8;
	boxH = 0x90;
	mod22_0AA4(boxX, di, 0x36);
	mod22_0AA4(boxX, di + boxH, 0x3c);
	si = boxX + 8;
	while (si <= boxX + boxW - 8)
	{
		mod22_0AA4(si, di, 0x37);
		mod22_0AA4(si, di + boxH, 0x3d);
		si += 8;
	}
	mod22_0AA4(si, di, 0x38);
	mod22_0AA4(si, di + boxH, 0x3e);
	si = di + 8;
	while (si <= di + boxH - 8)
	{
		mod22_0AA4(boxX, si, 0x39);
		mod22_0AA4(boxX + boxW, si, 0x3b);
		si += 8;
	}
	mod22_0DBC(0x48, 0x18, 0xb0, 0x88, 7);
	g_a5b7 = 0x1c;
	g_a5b5 = 0x50;
	g_a5b3 = 0xa0;
	mod19_0EB1(g_617);
	mod22_0DBC(0x4f, 0x26, 0xa2, 0x14, 0xf);
	FSTRCPY(g_7b0a, g_18f4[g_7aea]);
	mod1_0000(g_7b0a, &mw, &mh);
	g_a5b7 = ((0x14 - mh) >> 1) + 0x28 - 2;
	mod19_0EB1(g_7b0a);
	g_a5b7 = 0x3d;
	g_a5b5 = 0x50;
	g_a5b3 = 0x40;
	mod19_0EB1(g_620);
	mod22_0DBC(0x4f, 0x47, 0x42, 0xa, 0);
	Func80F0(0x50, 0x48, 8, 0x29, g_7ad2);
	g_a5b7 = 0x3d;
	g_a5b5 = 0xb0;
	g_a5b3 = 0x40;
	mod19_0EB1(g_626);
	mod22_0DBC(0xaf, 0x47, 0x42, 0xa, 0);
	Func80F0(0xb0, 0x48, 8, 0x29, g_7ad6);
	g_a5b7 = 0x55;
	g_a5b5 = 0x50;
	g_a5b3 = 0x40;
	mod19_0EB1(g_62c);
	mod22_0DBC(0x4f, 0x5f, 0x42, 0xa, 0);
	si = 0;
	while (si < g_7ae0)
	{
		mod22_0AA4((si << 3) + 0x50, 0x60, 0x28);
		si++;
		acc += 8;
	}
	g_a5b7 = 0x55;
	g_a5b5 = 0xb0;
	g_a5b3 = 0x40;
	mod19_0EB1(g_634);
	mod22_0DBC(0xaf, 0x5f, 0x42, 0xa, 0xf);
	g_a5b7 = 0x60;
	g_a5b5 = 0xb0;
	g_a5b3 = 0x40;
	switch (g_7aee)
	{
	case 1:
		mod19_0EB1(g_63a);
		break;
	case 2:
		mod19_0EB1(g_63f);
		break;
	case 3:
		mod19_0EB1(g_646);
		break;
	}
	g_a5b9 = 0x50;
	g_a5b7 = 0x70;
	mod19_0CED(g_64b);
	mod22_0DBC(0x77, 0x6f, 0x22, 0xa, 0);
	si = 0;
	while (si < 4)
	{
		if (g_7ae2[si])
			mod22_0AA4((si << 3) + 0x78, 0x70, si + 0x24);
		si++;
	}
	g_a5b9 = 0xb0;
	g_a5b7 = 0x70;
	mod19_0CED(g_650);
	mod22_0DBC(0xd7, 0x6f, 0x1a, 0xa, 0);
	Func80F0(0xd8, 0x70, 3, 0x29, (long)g_7ada);
	g_a5b9 = 0x50;
	g_a5b7 = 0x80;
	mod19_0CED(g_655);
	mod22_0DBC(0x7f, 0x7f, 0x12, 0xa, 0);
	Func80F0(0x80, 0x80, 2, 0x29, (long)g_7aec);
	g_a5b9 = 0xb0;
	g_a5b7 = 0x80;
	mod19_0CED(g_65b);
	mod22_0DBC(0xe0, 0x7f, 0x10, 0xa, 0);
	Func80F0(0xe0, 0x80, 2, 0x29, (long)g_7adc);
	mod22_0DBC(0x4f, 0x8f, 0x42, 0xa, 0xf);
	g_a5b7 = 0x90;
	g_a5b5 = 0x50;
	g_a5b3 = 0x40;
	if (g_7ade)
		mod19_0EB1(g_661);
	else
		mod19_0EB1(g_669);
	si = 0;
	while (si < 0xa)
	{
		mod22_0AA4((si << 3) + 0xa0, 0x8c, si + 0x48);
		mod22_0AA4((si << 3) + 0xa0, 0x94, si + 0x52);
		si++;
	}
}

// ---- @08669 scroll-refresh support --------------------------------------
extern int	g_a877, g_a879, g_a875, g_a836, g_a5c8;	// scroll deltas / origins
extern unsigned	g_c7db, g_c7dd;				// pixel scroll offsets
extern void	mod22_042E(int a, int b, int c);	// mod22:042E

//===========================================================================
// @08669 - refresh the newly-scrolled screen edges (RF_Refresh-ish).
//===========================================================================
void Func8669(void)
{
	int		tmp;		/* [bp-2] */
	register int	si;
	register int	di;

	if (g_a877 > 0x98)
	{
		si = g_a877 - 0x98;
		di = g_a879 + g_a832 + 8;
		tmp = g_a836 + g_a832 + 8;
		mod23_0499(di, tmp, 0x18, si);
		mod22_042E((g_c7dd + 0x88) >> 3, -(0x10 - si) + g_c7db, 0x7b);
		di = g_a879 + g_a832 + 0x408;
		tmp = g_a836 + g_a832 + (si << 6) + 8;
		si = 0x98;
	}
	else
	{
		di = g_a879 + g_a832 + ((0x98 - g_a877) << 6) + 0x408;
		tmp = g_a836 + g_a832 + 8;
		si = g_a877;
	}
	if (si > 0)
		mod23_0499(di, tmp, 0x18, si);
	if (g_a875 != 0)
	{
		si = 0xa8 - g_a877;
		di = g_a5c8 + g_a832 + (g_a877 << 6) + 8;
		tmp = g_a836 + g_a832 + (g_a877 << 6) + 8;
		mod23_0499(di, tmp, 0x18, si);
		si = g_a877;
		di = g_a879 + g_a832 + 8 - 3;
		tmp = g_a836 + g_a832 + 8 - 3;
		if (si > 0)
			mod23_0499(di, tmp, 3, si);
	}
	else
	{
		si = g_a877 - 0x48;
		if (si > 0)
		{
			di = g_a879 + g_a832 + 8 - 3;
			tmp = g_a836 + g_a832 + 8 - 3;
			if (si > 0)
				mod23_0499(di, tmp, 3, si);
		}
	}
	if (g_a877 >= 0x48)
		mod22_042E((g_c7dd + 0x28) >> 3, (g_a877 - 0xa8) + g_c7db, 0x7a);
	mod22_0A84();
}

// ---- @08833 status-screen presenter support -----------------------------
extern int	g_a860, g_a85e, g_c705, g_c6cf, g_7a98;
extern unsigned	g_a5ce;					// unsigned: forces jbe/jae in @08C0F
extern char	g_66d[];
extern void	mod16_1C51(void);			// mod16:1C51 RF animate tick
extern void	mod16_06CF(void);			// mod16:06CF
extern int	mod16_12D4(void);			// mod16:12D4 (returns scroll y)
extern void	mod16_0C3B();				// mod16:0C3B RF_NewPosition (K&R, no prototype)

//===========================================================================
// @08833 - present the score/status screen with a scroll-in / scroll-out.
//===========================================================================
void Func8833(void)
{
	int	save836;	/* [bp-2] */

	g_a5b5 = 0;
	g_a5b3 = 0x140;
	g_a860 = 0;
	g_a85e = 0xc8;
	if (g_c705 != 0 && g_c6cf != 0)
	{
		mod19_1046(0x14, 2);
		g_a5b7 += 2;
		mod19_0CED(g_66d);
		mod22_0A84();
		mod14_0EED();
		g_7a98 = 1;
	}
	mod16_1C51();
	mod16_06CF();
	save836 = g_a836;
	g_a836 = g_a879 = mod16_12D4();
	mod23_0499(g_a834, g_a834, 0x2c, 0xe0);
	mod23_0499(g_a834, g_a5c8, 0x2c, 0xe0);
	mod23_0499(g_a834, g_a836, 0x2c, 0xa8);
	Func816F();
	g_a836 = save836;
	mod16_1C51();
	mod18_09E5(0x22);
	g_a877 = 0x10;
	g_a875 = 0;
	mod16_0C3B(0x1519, 0x715);
	while (1)
	{
		mod16_1C51();
		if (g_a877 == 0xa8)
			break;
		g_a877 = g_a877 + (g_a5ce << 3);
		if (g_a877 > 0xa8)
			g_a877 = 0xa8;
	}
	mod16_1C51();
	mod16_0C3B(0L);
	mod14_08B6();
	mod14_0EED();
	mod18_09E5(0x23);
	g_a877 -= 0x10;
	g_a875 = 1;
	mod16_0C3B(0x1519, 0x715);
	while (1)
	{
		mod16_1C51();
		if (g_a877 == 0)
			break;
		g_a877 = g_a877 - (g_a5ce << 3);
		if (g_a877 < 0)
			g_a877 = 0;
	}
	mod16_0C3B(0L);
	*(int *)((char *)g_a856 + 0xa) = 0;
}

// ---- @089E7 scroll-bound setup support -----------------------------------
extern int	g_c63b, g_a86f, g_a5b1;
extern unsigned	g_c7d1, g_c7cf;				// unsigned: +W-1 keeps add;dec (no fold)
extern int	g_c6a7, g_c6a5;
extern int	g_a883, g_a881, g_a87f, g_a87d;
extern void	mod16_131B(int a, int b);		// mod16:131B

//===========================================================================
// @089E7 - compute scroll/clip bounds from an object's position.
//===========================================================================
void Func89E7(obj *o)
{
	int	tmp;	/* [bp-2] */
	int	di;

	g_c63b = 0x8c;
	if (((unsigned *)o)[5] < 0x980)
		tmp = 0;
	else
		tmp = ((unsigned *)o)[5] - 0x980;
	if (g_a86f == 0)
	{
		if (((unsigned *)o)[6] < 0x500)
			di = 0;
		else
			di = ((unsigned *)o)[6] - 0x500;
	}
	else
	{
		if (((unsigned *)o)[0x14] < 0x8c0)
			di = 0;
		else
			di = ((unsigned *)o)[0x14] - 0x8c0;
	}
	if (g_a5b1 == 0)
		mod16_131B(tmp, di);
	g_c6a7 = g_c7d1 + 0x15 - 1;
	g_c6a5 = g_c7cf + 0xe - 1;
	g_a883 = g_c7d1 - 4;
	if (g_a883 < 0)
		g_a883 = 0;
	g_a881 = g_c6a7 + 4;
	if (g_a881 < 0)
		g_a881 = 0;
	g_a87f = g_c7cf - 4;
	if (g_a87f < 0)
		g_a87f = 0;
	g_a87d = g_c6a5 + 4;
	if (g_a87d < 0)
		g_a87d = 0;
}

// ---- @08AC5 scroll-to-object support -------------------------------------
extern int	g_a85c;
extern unsigned	g_c7d5, g_c7d3;				// scroll pixel origins
extern void	mod16_13C5(int a, int b);		// mod16:13C5 RF_Scroll

//===========================================================================
// @08AC5 - scroll the refresh window to follow an object (clamped +/-255).
//===========================================================================
void Func8AC5(obj *o)
{
	int		tmp;	/* [bp-2] */
	register int	di;	/* -> DI (first register declared) */
	register obj	*p = o;	/* -> SI (second register declared) */

	if (g_a85c != 0)
		return;
	if (((unsigned *)p)[0x11] < g_c7d5 + 0x900)
		di = ((unsigned *)p)[0x11] - (g_c7d5 + 0x900);
	else if (((unsigned *)p)[0x13] > g_c7d5 + 0xc00)
		di = ((unsigned *)p)[0x13] + 0x10 - (g_c7d5 + 0xc00);
	else
		di = 0;
	if (((unsigned *)p)[0x12] < g_c7d3 + 0x500)
		tmp = ((unsigned *)p)[0x12] - (g_c7d3 + 0x500);
	else if (((unsigned *)p)[0x14] > g_c7d3 + 0x700)
		tmp = ((unsigned *)p)[0x14] - (g_c7d3 + 0x700);
	else
		tmp = 0;
	if (di == 0 && tmp == 0)
		return;
	if (di >= 0x100)
		di = 0xff;
	else if (di <= -256)
		di = 0xff01;
	if (tmp >= 0x100)
		tmp = 0xff;
	else if (tmp <= -256)
		tmp = 0xff01;
	mod16_13C5(di, tmp);
	g_c6a7 = g_c7d1 + 0x15 - 1;
	g_c6a5 = g_c7cf + 0xe - 1;
	g_a883 = g_c7d1 - 4;
	if (g_a883 < 0)
		g_a883 = 0;
	g_a881 = g_c6a7 + 4;
	if (g_a881 < 0)
		g_a881 = 0;
	g_a87f = g_c7cf - 4;
	if (g_a87f < 0)
		g_a87f = 0;
	g_a87d = g_c6a5 + 4;
	if (g_a87d < 0)
		g_a87d = 0;
}

// ---- @08C0F follow-object scroll (per-class) support ---------------------
extern int	g_7af2, g_c6ab;
extern unsigned	g_c7cd, g_c7cb, g_c7c9;			// map clip bounds
extern void	mod7_13E9(void);			// mod7:13E9

//===========================================================================
// @08C0F - scroll to follow an object, with per-object-class special cases.
//===========================================================================
void Func8C0F(obj *o)
{
	int		h;	/* [bp-2] horizontal delta */
	int		d4;	/* [bp-4] */
	int		d6;	/* [bp-6] */
	int		d8;	/* [bp-8] */
	register int	v;	/* -> DI vertical delta */
	register obj	*p = o;	/* -> SI */

	if (g_a85c != 0)
		return;
	if (((unsigned *)p)[0x11] < g_c7cd || ((unsigned *)p)[0x13] > g_c7cb + 0x1400)
	{
		g_7af2 = 2;
		return;
	}
	if (((unsigned *)p)[0x14] > g_c7c9 + 0xd00)
	{
		((int *)p)[6] -= (int)(((unsigned *)p)[0x14] - (g_c7c9 + 0xd00));
		mod18_09E5(0x14);
		g_c6ab = 0;
		mod7_13E9();
		return;
	}
	h = v = 0;
	if (((unsigned *)p)[5] < g_c7d5 + 0x900)
		h = ((unsigned *)p)[5] - (g_c7d5 + 0x900);
	else if (((unsigned *)p)[5] > g_c7d5 + 0xc00)
		h = ((unsigned *)p)[5] - (g_c7d5 + 0xc00);
	if (((unsigned *)p)[0xe] == 0xc20)
	{
		if (g_c63b + g_a5ce > 0xa7)
			d4 = 0xa7 - g_c63b;
		else
			d4 = g_a5ce;
		g_c63b += d4;
		v = -d4 << 4;
	}
	else if (((unsigned *)p)[0xe] == 0xc7a)
	{
		if (g_c63b - g_a5ce < 0x21)
			d4 = g_c63b - 0x21;
		else
			d4 = g_a5ce;
		g_c63b -= d4;
		v = d4 << 4;
	}
	if (((int *)p)[0x1b] != 0 || p->f6 == 0 || ((unsigned *)p)[0xe] == 0x12ec)
	{
		if (!(((unsigned *)p)[0xe] == 0x1328 || ((unsigned *)p)[0xe] == 0x1346
		      || ((unsigned *)p)[0xe] == 0x1364 || ((unsigned *)p)[0xe] == 0x1382))
		{
			v += ((int *)p)[0xa];
			d8 = g_c7d3 + v + (g_c63b << 4);
			if (((unsigned *)p)[0x14] == d8)
				goto scrolled;
			if (((unsigned *)p)[0x14] < d8)
				d4 = d8 - ((unsigned *)p)[0x14];
			else
				d4 = ((unsigned *)p)[0x14] - d8;
			d6 = (d4 << 4) >> 7;
			if (d6 > 0x30)
				d6 = 0x30;
			d6 = d6 * g_a5ce;
			if (d6 < 0x10)
			{
				if (d4 < 0x10)
					d6 = d4;
				else
					d6 = 0x10;
			}
			if (((unsigned *)p)[0x14] < d8)
				v -= d6;
			else
				v += d6;
		}
	}
	else
	{
		g_c63b = 0x8c;
	}
scrolled:
	d4 = (((unsigned *)p)[0x14] - 0x200) - (g_c7d3 + v);
	if (d4 < 0)
		v += d4;
	d4 = (((unsigned *)p)[0x14] + 0x200) - (g_c7d3 + v + 0xc80);
	if (d4 > 0)
		v += d4;
	if (h == 0 && v == 0)
		return;
	if (h >= 0x100)
		h = 0xff;
	else if (h <= -256)
		h = 0xff01;
	if (v >= 0x100)
		v = 0xff;
	else if (v <= -256)
		v = 0xff01;
	mod16_13C5(h, v);
	g_c6a7 = g_c7d1 + 0x15 - 1;
	g_c6a5 = g_c7cf + 0xe - 1;
	g_a883 = g_c7d1 - 4;
	if (g_a883 < 0)
		g_a883 = 0;
	g_a881 = g_c6a7 + 4;
	if (g_a881 < 0)
		g_a881 = 0;
	g_a87f = g_c7cf - 4;
	if (g_a87f < 0)
		g_a87f = 0;
	g_a87d = g_c6a5 + 4;
	if (g_a87d < 0)
		g_a87d = 0;
}

// ---- @08EE0 InitObjArray support ----------------------------------------
extern obj	*g_objfreelist;			// @0xa885 objfreelist
extern obj	*g_lastobj;			// @0xa887 lastobj
extern obj	*g_a85a;			// @0xa85a new
extern obj	g_objarray[];			// @0xa889 object pool [100]
extern int	g_c637, g_c639;			// extra Keen-4 globals
extern obj	g_dummyobj;			// @0xc655 dummy object
int		Func8F53(int usedummy);		// fwd (GetNewObj, same seg)

//===========================================================================
// @08EE0 InitObjArray - clear the object list, link the free list, allocate
// the player and score objects.
//===========================================================================
void Func8EE0(void)
{
	int	i;

	for (i = 0; i < 0x64; i++)
	{
		g_objarray[i].prev = &g_objarray[i + 1];
		g_objarray[i].next = 0;
	}
	g_c637 = 0;
	g_objfreelist = &g_objarray[0];
	g_lastobj = 0;
	g_c639 = 0;
	Func8F53(0);
	g_a858 = g_a85a;
	Func8F53(0);
	g_a856 = g_a85a;
}

//===========================================================================
// @08F53 GetNewObj - take a free spot from the free list (or the dummy), clear
// it, link it at the tail of the live list, and mark it active.
//===========================================================================
int Func8F53(int usedummy)
{
	if (g_objfreelist == 0)
	{
		if (usedummy)
		{
			g_a85a = &g_dummyobj;
			return 0xffff;
		}
		mod1_0223("GetNewObj: No free spots in objarray!");
	}
	g_a85a = g_objfreelist;
	g_objfreelist = g_a85a->prev;
	memset(g_a85a, 0, 0x4c);
	if (g_lastobj != 0)
		g_lastobj->next = g_a85a;
	g_a85a->prev = g_lastobj;
	g_a85a->f2 = 1;
	g_a85a->f6 = 1;
	g_lastobj = g_a85a;
	g_c639++;
	return 0;
}

//===========================================================================
// @08FCD RemoveObj - erase the object's sprite(s), unlink it from the live
// list, and return it to the free list.
//===========================================================================
void Func8FCD(register obj *gone)
{
	if (gone == g_a858)
		mod1_0223("RemoveObj: Tried to remove the player!");
	mod16_183E(&gone->f46);
	if (gone->f0 == 0x21)
		mod16_183E(&gone->f42);
	if (gone == g_lastobj)
		g_lastobj = gone->prev;
	else
	{
		gone->next->prev = gone->prev;
		gone->prev->next = gone->next;
	}
	gone->prev = g_objfreelist;
	g_objfreelist = gone;
}

//===========================================================================
// @09034 GivePoints - add to the score; award a bonus (sound + extra life +
// double the next-bonus threshold) when the score passes it.
//===========================================================================
void Func9034(unsigned points)
{
	g_7ad2 += points;
	if (g_3bd6 != 0)
		return;
	if (g_7ad2 >= g_7ad6)
	{
		mod18_09E5(0x11);
		g_7aec++;
		g_7ad6 *= 2;
	}
}

// ---- @09089 PollKeyboardButtons support ----------------------------------
extern void	mod14_09CC(int player, void *info);	// mod14:09CC IN_ReadControl
extern int	g_a848, g_a84a, g_a852;		// ControlInfo @0xa848 (x,y,button0)
extern int	g_a873;				// jump/charge timer @0xa873
extern int	g_c63f, g_c641, g_c643, g_c645;	// command-edge state
extern int	g_c647, g_c649, g_c64b, g_c651;
extern int	g_c6bd, g_c6bf, g_c6c1;		// demo-playback recorded controls
extern unsigned char g_394;			// angle index @0x394

//===========================================================================
// @09089 - read the player's controls and fold them into the command-edge
// state (demo-playback copy, keyboard two-button mode, or direct device).
//===========================================================================
void Func9089(void)
{
	mod14_09CC(0, &g_a848);
	if (g_a852 != -1)
		g_c63f = 0;
	if (g_c6c5 != 0 && g_3bd6 == 0)
	{
		g_c64b = g_c6bd;
		g_c647 = g_c6bf;
		g_c643 = g_c6c1;
		if (g_c64b == 0)
			g_c649 = 0;
		if (g_c647 == 0)
			g_c645 = 0;
		if (g_c643 == 0)
			g_c641 = 0;
		return;
	}
	else if (g_c651 != 0 || g_3bd6 != 0)
	{
		if (g_a848 != 0 && g_a84a != 0)
		{
			g_c643 = 1;
			g_c64b = g_c647 = g_c649 = g_c645 = 0;
			return;
		}
		g_c643 = g_c641 = 0;
		if (g_a848 != 0)
			g_c64b = 1;
		else
			g_c64b = g_c649 = 0;
		if (g_a84a != 0)
		{
			if (g_a873 <= 8)
				g_a873 = g_a873 + g_a5ce;
			else
				g_c647 = 1;
			return;
		}
		else
		{
			if (g_a873 != 0)
				g_c647 = 1;
			else
				g_c647 = g_c645 = 0;
			g_a873 = 0;
			return;
		}
	}
	else
	{
		g_c64b = g_a848;
		g_c647 = g_a84a;
		g_c643 = g_c6c9[g_394];
		if (g_c64b == 0)
			g_c649 = 0;
		if (g_c647 == 0)
			g_c645 = 0;
		if (g_c643 == 0)
			g_c641 = 0;
	}
}

// ---- @091D4 StopMusic support -------------------------------------------
extern void	mod15_0A5B(int *p, int n);	// mod15:0A5B MM_SetLock/FreePtr
extern int	g_c917[];			// @0xc917 cached-song handles [6]

//===========================================================================
// @091D4 StopMusic - stop the SC music and release the six cached song lumps.
//===========================================================================
void Func91D4(void)
{
	register int	i;

	mod18_0B09();
	for (i = 0; i < 6; i++)
		if (g_c917[i] != 0)
			mod15_0A5B(&g_c917[i], 3);
}

// ---- @09209 StartMusic support ------------------------------------------
extern void	mod15_0F6D(int lock);		// mod15:0F6D SD_MusicOn/Off lock
extern void	mod13_09A8(int chunk);		// mod13:09A8 CA_CacheGrChunk
extern void	mod22_0152(void), mod22_016F(void);	// mod22:0152 / 016F
extern void	mod14_0FA0(long a, int b);	// mod14:0FA0
extern void	mod18_0B56(int a, int song);	// mod18:0B56 SD_StartMusic
extern int	g_c6b5, g_a871;			// music-on flag / reload-title flag
extern int	g_396[];			// per-level song table @0x396

//===========================================================================
// @09209 StartMusic - look up the level's song, cache it, and (if flagged)
// redraw the title, then start it playing.
//===========================================================================
void Func9209(unsigned level)
{
	int		v;	/* [bp-2] */
	register unsigned lv = level;	/* -> SI */
	register int	song;	/* -> DI */

	if (lv >= 0x14 && lv != (unsigned)-1)
		mod1_0223("StartMusic() - bad level number");
	mod18_0B09();
	if (lv == (unsigned)-1)
		song = 5;
	else
		song = g_396[lv];
	if (song == -1)
		return;
	if (g_c6b5 != 1)
		return;
	mod15_0F6D(0);
	mod13_09A8(song + 0x9c);
	mod15_0F6D(1);
	if (g_a871 == 0)
		goto startit;
	g_a871 = 0;
	if (g_3bd6 != 0)
		return;
	mod19_1046(0x14, 8);
	g_a5b7 += 0x14;
	mod19_0EB1("Insufficient memory");
	mod22_0A84();
	v = g_c7d9;
	if (v != 0)
		mod22_0152();
	mod14_08B6();
	mod14_0FA0(0xd2L, 0);
	if (v != 0)
	{
		mod22_016F();
		return;
	}
	return;
startit:
	mod18_0B56(0, g_c917[song]);
}

//===========================================================================
// @09308 PlayLoop - play one level.  Starts the level music, clears per-level
// state, then repeatedly: polls control commands, walks the object list three
// times (activate/cull, pairwise contact reactions, per-object think), scrolls
// and draws the frame plus the score box, and services debug/quit keys, until
// a transition flag (g_7af2) is raised.  Then it stops the music and returns.
//===========================================================================
extern obj	*g_c63d;			// current-object cursor @0xc63d
extern int	g_c653;				// countdown, clamped >=0 @0xc653
extern int	g_7af0;				// @0x7af0
extern unsigned	g_a864;				// bottom scroll bound @0xa864
extern void	mod21_0010(int a);		// mod21:0010
extern unsigned	mod21_0038(void);		// mod21:0038
extern void	mod6_1097(obj *o);		// mod6:1097
extern void	mod7_16CD(obj *o);		// mod7:16CD
extern void	mod7_18E9(obj *o);		// mod7:18E9
extern void	mod8_08B1(obj *o);		// mod8:08B1
extern void	mod8_0157(obj *o);		// mod8:0157
extern void	mod23_0AD7(int a);		// mod23:0AD7
extern int	mod14_0F51(void);		// mod14:0F51

void Func9308(void)
{
	register obj	*hit;	/* -> SI (collision partner) */

	Func9209(g_7aea);
	g_c641 = g_c645 = g_c63f = g_c649 = 0;
	g_c6b3 = 1;
	g_7af2 = 0;
	g_c653 = g_a85c = g_a873 = 0;
	Func89E7(g_a858);
	if (g_3bd6)
		mod21_0010(0);
	else
		mod21_0010(1);
	g_a5bf = g_a5ca = g_a5ce = 3;

	do
	{
		Func9089();

		/* pass 1: activate on-screen objects, scratch off-screen ones */
		for (g_c63d = g_a858; g_c63d; g_c63d = g_c63d->next)
		{
			if (g_c63d->f2 == 0
			    && g_c63d->f30 >= g_c7d1 - 1
			    && g_c63d->f2c <= (unsigned)g_c6a7 + 1
			    && g_c63d->f2e <= (unsigned)g_c6a5 + 1
			    && g_c63d->f32 >= g_c7cf - 1)
			{
				g_c63d->f4 = 1;
				g_c63d->f2 = 1;
			}
			if (g_c63d->f2 != 0)
			{
				if (g_c63d->f30 >= g_a883
				    && g_c63d->f2c <= g_a881
				    && g_c63d->f2e <= g_a87d
				    && g_c63d->f32 >= g_a87f)
					goto on;
				if (g_c63d->f2 == 3)
				{
					Func8FCD(g_c63d);
					continue;
				}
				if (g_c63d->f2 == 2)
					goto on;
				if (mod21_0038() < g_a5ce * 2)
					goto scratch;
				if (g_c7d9)
					goto scratch;
				if (g_a5bd == 0)
					goto on;
			scratch:
				mod16_183E(&g_c63d->f46);
				if (g_c63d->f0 == 0x21)
					mod16_183E(&g_c63d->f42);
				g_c63d->f2 = 0;
				continue;
			on:
				mod6_1097(g_c63d);
			}
		}

		/* pass 2: pairwise contact reactions */
		if (g_7af0)
			mod7_16CD(g_a858);
		for (g_c63d = g_a858; g_c63d; g_c63d = g_c63d->next)
		{
			if (g_c63d->f2 != 0)
			for (hit = g_c63d->next; hit; hit = hit->next)
			{
				if (hit->f2 == 0)
					continue;
				if (g_c63d->f26 > hit->f22
				    && g_c63d->f22 < hit->f26
				    && g_c63d->f24 < hit->f28
				    && g_c63d->f28 > hit->f24)
				{
					if (g_c63d->f1c->contact)
						(*g_c63d->f1c->contact)(g_c63d, hit);
					if (hit->f1c->contact)
						(*hit->f1c->contact)(hit, g_c63d);
					if (g_c63d->f0 == 0)
						break;
				}
			}
		}

		/* pass 3: run think functions */
		if (g_a86f)
			mod7_18E9(g_a858);
		else
			mod8_08B1(g_a858);
		for (g_c63d = g_a858; g_c63d; g_c63d = g_c63d->next)
		{
			if (g_c63d->f2 == 0)
				continue;
			if (g_c63d->f32 >= g_a864 - 1)
			{
				if (g_c63d->f0 == 2)
					g_7af2 = 1;
				else
					Func8FCD(g_c63d);
				continue;
			}
			if (g_c63d->f4 != 0 && g_c63d->f1c->think != 0)
			{
				g_c63d->f4 = 0;
				(*g_c63d->f1c->think)(g_c63d);
			}
		}

		/* scroll, draw, score box */
		if (g_a86f != 0 && g_a86f != 0x11)
			Func8C0F(g_a858);
		else
			Func8AC5(g_a858);
		mod8_0157(g_a856);
		if (g_a5bd)
			g_a5bd = 0;
		mod16_1C51();
		if (g_c653)
		{
			if ((g_c653 -= g_a5ce) < 0)
				g_c653 = 0;
		}
		if (g_c6af)
		{
			mod23_0AD7(0xe);
			g_a5ca = g_a5bf;
		}
		if (g_a87b)
			mod23_0AD7(g_a87b);

		/* transition / debug keys */
		if (g_3bd6 == 2)
		{
			if (g_c7d9 == 0 && mod14_0F51())
			{
				g_7af2 = 2;
				if (g_a5c7 != 0x3b)
					g_a5c7 = 0x39;
			}
		}
		else if (g_3bd6 == 3)
			g_7af2 = 2;
		else
			Func7E23();

		if (g_c6ed != 0 && g_c72b != 0 && g_c709 != 0)
		{
			g_7ae0 = 7;
			g_7af2 = 3;
		}
	}
	while (g_7af2 == 0);

	g_c6b3 = 0;
	Func91D4();
}
