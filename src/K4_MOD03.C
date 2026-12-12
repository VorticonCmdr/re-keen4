//=============================================================================
// K4_MOD03.C  (segment base 0x61B6)  -  Stage 4 reconstruction
//=============================================================================

#include "ID_HEADS.H"
#pragma hdrstop

extern memptr	g_7b6f[];			// grseg table @DGROUP 0x7b6f
extern void	mod15_0A5B(memptr *p, int flag);	// mod15:0A5B

void *memset(void *s, int c, unsigned n);

extern char	g_7a9c[];			// gamestate base @0x7a9c
extern int	g_7ad6, g_7ad8, g_7ada, g_7aec;	// gamestate fields

extern char	g_24e[];			// data/strings
extern void	mod22_0982(void);
extern void	mod22_0A84(void);
extern void	mod19_1046(int a, int b);
extern void	mod19_0E13(char *s);
extern void	mod14_08B6(void);
extern void	mod14_0FA0(long a, int b);

typedef struct obj {
	int		f0;		/* 0x00 */
	char		pad2[2];	/* 0x02 */
	int		f4;		/* 0x04 */
	char		pad6[0x38];	/* 0x06 */
	int		f3e;		/* 0x3e */
	int		f40;		/* 0x40 */
	int		f42;		/* 0x42 */
	int		f44;		/* 0x44 */
	int		f46;		/* 0x46 */
	struct obj	*next;		/* 0x48 */
	int		f4a;		/* 0x4a */
} obj;					/* size 0x4c */
extern obj	*g_a856, *g_a858, *g_a85a;	// object list heads
extern int	g_a864, g_a866;			// map dims
extern unsigned	g_a869[];			// 3 plane sizes @0xa869
extern int	g_7af0;				// @0x7af0
extern unsigned char g_7b6e;			// display scale @0x7b6e
extern char	g_a868;				// @0xa868
extern int	g_a871;				// out-of-memory flag @0xa871
extern unsigned	g_a5b7;				// window var @0xa5b7
extern char	g_259[], g_279[];		// strings

extern int	mod13_0132(int handle, void far *buf, unsigned long count);	// write
extern int	mod13_00E6(int handle, void far *buf, unsigned long count);	// read
extern int	mod13_051E(int a, int b, unsigned len, int d,
			void huge *dest, int tag);			// compress
extern int	mod13_066B(void far *src, int a, int b, unsigned c,
			int d, int tag);				// expand
extern void	MM_GetPtr(memptr *p, unsigned long size);		// mod15:071B
extern void	mod15_0990(memptr *p);					// mod15:0990 free
extern void	mod15_0F6D(int flag);					// mod15:0F6D
extern void	mod19_0EB1(char *s);					// US_Print
extern void	mod14_0EED(void);					// IN_Ack
extern void	mod4_1D90(void);
extern void	mod4_1E03(int a);
extern int	Func6743(int a);					// @06743
extern void	mod13_14FC(void);					// mod13:14FC
extern void	mod8_0A63(int x, int y);				// mod8:0A63
extern void	mod8_0A05(int x, int y);				// mod8:0A05
extern unsigned	g_7aa0[];			// type dispatch table @0x7aa0
extern unsigned	g_a86b, g_a86d;			// plane segments
extern int	g_a844;				// @0xa844
extern int	g_a846;				// @0xa846
extern long	g_a5bf, g_a5ca;			// time-count longs
extern void	mod22_016F(void);			// mod22:016F
extern void	mod22_01C2(void);			// mod22:01C2
extern void	mod16_0C3B(void (*cb)());		// mod16:0C3B (far fn ptr)
void		Func6711(void);				// @06711 callback

extern int	g_3bd6;				// @0x3bd6
extern int	g_7aea, g_7aee;			// @0x7aea, @0x7aee
extern int	g_a86f;				// @0xa86f
extern int	g_a5b1;				// @0xa5b1
extern char	g_7b0a[];			// save-name buffer @0x7b0a
extern char	g_299[];			// string @0x299
extern char far	*g_1958[];			// far-ptr table @0x1958
extern unsigned char far fdata_2a88[];		// far data seg 0x2a88
extern void	mod21_0010(int a);			// mod21:0010
extern void	mod13_1242(int a);			// mod13:1242
extern void	mod16_01BB(void);			// mod16:01BB
extern void	mod9_0005(void);			// mod9:0005
extern void	mod16_0311(void);			// mod16:0311
extern void	mod13_0B0A(void);			// mod13:0B0A
extern void	mod13_182D(char *s);			// mod13:182D
extern long	mod15_0EEF(void);			// mod15:0EEF free mem
extern void	mod13_10F9(int chunk);			// mod13:10F9
extern void	mod22_0C62(int a, int b, int c);	// mod22:0C62
extern void	mod1_0000(char *a, unsigned *b, unsigned *c);	// mod1:0000
extern long	g_a838, g_a83c, g_a840;			// long counters
extern memptr	g_7c55[];				// song purge table @0x7c55
extern memptr	g_7c57[];				// @0x7c57 (overlaps g_7c55+2; reconcile Stage 5)
extern int	g_7c5f;					// @0x7c5f
extern int	g_a85e, g_a860;				// @0xa85e, @0xa860
extern int	g_a5b3;					// window var
extern unsigned	g_a5b5;					// window var
extern int	g_7af2;					// @0x7af2
extern char	g_29e[], g_2c0[];			// strings @0x29e, @0x2c0
extern char	g_244[];				// "DEMO?.CK4" @0x244
extern char far	*g_6020fp;				// far ptr @0x6020
extern void	mod22_0982(void);			// mod22:0982
extern void	mod19_0CED(char *s);			// mod19:0CED US_CPrint
extern int	mod19_11DB(char far *a, char *b, int c, int d, int e, int f); // US_LineInput
extern void	mod14_0D47(int a);			// mod14:0D47
extern void	mod14_0DAF(void);			// mod14:0DAF
extern void	mod14_0DCD(void);			// mod14:0DCD
extern char	g_2d7[];				// "EndDemoRecord: ..." @0x2d7
extern unsigned	g_a862;					// demo size
extern char far	*g_18f4[];				// level-name far-ptr table @0x18f4
extern char	g_7ae2[];				// @0x7ae2
extern char	g_2ff[], g_317[], g_321[];		// menu strings
extern void	mod22_0F83(int x1, int x2, int y, int c);	// VWB_Hlin
extern void	mod22_0FCC(int y1, int y2, int x, int c);	// VWB_Vlin
extern long	g_a5bf;					// time count @0xa5bf
extern unsigned char g_a5c7;				// last scancode @0xa5c7
extern int	g_a848, g_a84a, g_a852;			// control info
extern void	mod14_09CC(int a, void *b);		// mod14:09CC ReadControl
extern int	g_a5c5;					// demo buf seg
extern int	mod0_3172(char *name, int a, int b);	// open/creat
extern void	mod0_3caa(int h, void *buf, int n);	// write
extern void	mod0_2d1b(int h);			// close
extern void	mod1_0223(char *s);			// mod1:0223 error print
extern int	g_474a;					// @0x474a vbl adjust
extern char	g_335[], g_358[], g_389[];		// strings (insuff mem / one moment)
extern int	g_a85c;					// @0xa85c
extern void	mod18_0AF1(void);			// mod18:0AF1
extern void	mod4_21B8(void);			// mod4:21B8
extern int	g_7b5e;					// @0x7b5e
extern void	mod1_031D(void);			// mod1:031D
extern void	mod18_09E5(int a);			// mod18:09E5
extern void	mod9_0BA7(void);			// mod9:0BA7
extern int	g_7ae0;					// @0x7ae0 level result
extern void	mod16_0132(void);			// mod16:0132
extern void	mod5_0B2D(void);			// mod5:0B2D
extern void	mod2_1BE4(int a, int b, int c);		// mod2:1BE4 play level
extern int	g_7ad2, g_7ad4;				// @0x7ad2, @0x7ad4
extern int	g_7af4;					// @0x7af4
extern int	g_a834, g_a836;				// @0xa834, @0xa836
void		Func6F3F(void);				// @06F3F GameLoop

//=============================================================================
// @061B6 - set flag on two grseg chunk ranges
//=============================================================================
void Func61B6(void)
{
	register int	si;

	for (si = 0x7c; si < 0x209; si++)
		if (g_7b6f[si])
			mod15_0A5B(&g_7b6f[si], 1);
	for (si = 0x20b; si < 0x127f; si++)
		if (g_7b6f[si])
			mod15_0A5B(&g_7b6f[si], 1);
}

//=============================================================================
// @06213 - init gamestate defaults
//=============================================================================
void Func6213(void)
{
	memset(g_7a9c, 0, 0x56);
	g_7ad8 = 0;
	g_7ad6 = 0x4e20;
	g_7aec = 3;
	g_7ada = 5;
}

//=============================================================================
// @06243 - Game Over sequence
//=============================================================================
void Func6243(void)
{
	mod22_0982();
	mod19_1046(0x10, 3);
	mod19_0E13(g_24e);
	mod22_0A84();
	mod14_08B6();
	mod14_0FA0(0x118L, 0);
}

//=============================================================================
// @06283 - SaveTheGame: gamestate + 3 compressed map planes + object list
//=============================================================================
int Func6283(int handle)
{
	unsigned	bp_2;		/* [bp-2] compressed len */
	unsigned	bp_4;		/* [bp-4] plane size    */
	memptr		bp_6;		/* [bp-6] temp buffer   */
	obj		*si;
	unsigned	di;

	g_7af0 = 0;
	if (mod13_0132(handle, (void far *)g_7a9c, 0x56L) == 0)
		return 0;
	bp_4 = g_a866 * g_a864 * 2;
	MM_GetPtr(&bp_6, (unsigned long)bp_4);
	for (di = 0; di < 3; di++)
	{
		bp_2 = mod13_051E(0, g_a869[di], bp_4, 0,
			(byte huge *)MK_FP((unsigned)bp_6, 0) + 2, 0xabcd);
		*(int far *)MK_FP((unsigned)bp_6, 0) = bp_2;
		if (mod13_0132(handle, (void far *)MK_FP((unsigned)bp_6, 0),
			(unsigned long)(bp_2 + 2)) == 0)
		{
			mod15_0990(&bp_6);
			return 0;
		}
	}
	si = g_a858;
	while (si != 0)
	{
		if (mod13_0132(handle, (void far *)si, 0x4cL) == 0)
		{
			mod15_0990(&bp_6);
			return 0;
		}
		si = si->next;
	}
	mod15_0990(&bp_6);
	return 1;
}

//=============================================================================
// @06390 - LoadTheGame: mirror of SaveTheGame (read + Carmack expand + fixups)
//=============================================================================
int Func6390(int handle)
{
	int		bp_2, bp_4, bp_6;
	unsigned	bp_8;		/* [bp-8] plane length header */
	unsigned	bp_a;		/* [bp-a] plane size */
	memptr		bp_c;		/* [bp-c] buffer */
	unsigned	si;

	if (mod13_00E6(handle, (void far *)g_7a9c, 0x56L) == 0)
		return 0;
	g_7b6e >>= 1;
	g_a868--;
	Func6743(0);
	if (g_a871)
	{
		g_a871 = 0;
		mod19_1046(0x14, 8);
		g_a5b7 += 0x14;
		mod19_0EB1(g_259);
		mod22_0A84();
		mod14_0EED();
		return 0;
	}
	g_7b6e <<= 1;
	g_a868++;
	bp_a = g_a866 * g_a864 * 2;
	mod15_0F6D(1);
	MM_GetPtr(&bp_c, (unsigned long)bp_a);
	mod15_0F6D(0);
	if (g_a871)
	{
		g_a871 = 0;
		mod19_1046(0x14, 8);
		g_a5b7 += 0x14;
		mod19_0EB1(g_279);
		mod22_0A84();
		mod14_0EED();
		return 0;
	}
	for (si = 0; si < 3; si++)
	{
		if (mod13_00E6(handle, (void far *)&bp_8, 2L) == 0)
		{
			mod15_0990(&bp_c);
			return 0;
		}
		if (mod13_00E6(handle, (void far *)MK_FP((unsigned)bp_c, 0),
			(unsigned long)bp_8) == 0)
		{
			mod15_0990(&bp_c);
			return 0;
		}
		mod13_066B((void far *)MK_FP((unsigned)bp_c, 0), 0, g_a869[si],
			bp_a, 0, 0xabcd);
	}
	mod15_0990(&bp_c);
	mod4_1D90();

	g_a85a = g_a858;
	bp_2 = g_a85a->f4a;
	bp_4 = (int)g_a85a->next;
	if (mod13_00E6(handle, (void far *)g_a85a, 0x4cL) == 0)
		return 0;
	g_a85a->f4a = bp_2;
	g_a85a->next = (obj *)bp_4;
	g_a85a->f4 = 1;
	g_a85a->f46 = 0;

	g_a85a = g_a856;
	while (1)
	{
		bp_2 = g_a85a->f4a;
		bp_4 = (int)g_a85a->next;
		if (mod13_00E6(handle, (void far *)g_a85a, 0x4cL) == 0)
			return 0;
		bp_6 = (int)g_a85a->next;
		g_a85a->f4a = bp_2;
		g_a85a->next = (obj *)bp_4;
		g_a85a->f4 = 1;
		g_a85a->f46 = 0;
		if (g_a85a->f0 == 0x21)
			g_a85a->f42 = 0;
		else if (g_a85a->f0 == 0x14)
			g_a85a->f40 = g_a85a->f42 = 0;
		if (bp_6)
		{
			mod4_1E03(0);
			continue;
		}
		break;
	}
	g_a856->f40 = 0xffff;
	g_a856->f3e = 0xffff;
	g_a856->f42 = 0xffff;
	g_a856->f44 = 0xffff;
	return 1;
}

//=============================================================================
// @06616 - re-init gamestate with display scale toggled around mod13:14FC
//=============================================================================
void Func6616(void)
{
	Func6213();
	g_a868--;
	g_7b6e >>= 1;
	mod13_14FC();
	g_7b6e <<= 1;
	g_a868++;
}

//=============================================================================
// @06634 - ScanInfoPlane: spawn objects from the map info plane
//=============================================================================
void Func6634(void)
{
	unsigned	y;		/* [bp-2] */
	int		idx;		/* [bp-4] */
	unsigned	val;		/* [bp-6] */
	unsigned	hi;		/* [bp-8] */
	word far	*info;		/* [bp-c] */
	unsigned	x;
	unsigned	type;

	idx = 0;
	info = (word far *)MK_FP(g_a86d, 0);
	for (y = 0; y < g_a864; y++)
	{
		for (x = 0; x < g_a866; x++, info++, idx++)
		{
			val = *info;
			type = val & 0xff;
			if (type >= 1 && type <= 0x11 && g_7aa0[type])
			{
				hi = val >> 8;
				*info = 0;
				if (hi == 0xd0)
					*(word far *)MK_FP(g_a86b, idx * 2) = 0;
				else if (hi == 0xf0)
				{
					if (g_a844 == type)
						mod8_0A63(x, y);
					else
						mod8_0A05(x, y);
				}
			}
		}
	}
}

//=============================================================================
// @066F1 - reset demo-record state, register parser callback
//=============================================================================
void Func66F1(void)
{
	mod22_016F();
	g_a846 = 0;
	mod16_0C3B(Func6711);
}

//=============================================================================
// @06711 - on second call, stop recording and snapshot time count
//=============================================================================
void Func6711(void)
{
	if (++g_a846 == 2)
	{
		mod22_01C2();
		mod16_0C3B(0);
		g_a5bf = g_a5ca;
	}
}

//=============================================================================
// @06743 - set up / load a level (SetupGameLevel)
//=============================================================================
int Func6743(int si)
{
	if (g_3bd6)
	{
		mod21_0010(0);
		g_7aee = 2;
	}
	else
		mod21_0010(1);
	mod13_1242(g_7aea);
	mod16_01BB();
	mod13_14FC();
	mod9_0005();
	if (g_a86f != 0)
		goto load_name;
	Func6634();
	mod16_0311();
	mod15_0F6D(0);
	mod13_0B0A();
	if (!si)
		goto do_lock;
	if (g_a5b1)
	{
		mod13_182D(0);
		goto do_lock;
	}
	if (g_3bd6)
	{
		mod13_182D(g_299);
		goto do_lock;
	}
	goto load_name;
load_name:
	_fstrcpy((char far *)g_7b0a, g_1958[g_a86f]);
	mod13_182D(g_7b0a);
do_lock:
	mod15_0F6D(1);
	if (g_a871 == 0 && si)
		Func66F1();
}

//=============================================================================
// @0681F - level setup pt.2 (memory check / object-array init)
//=============================================================================
void Func681F(char *di, int arg8)
{
	unsigned bp_2, bp_4;
	long	freemem;
	int	si;

	freemem = mod15_0EEF();
	if (freemem < 0x800L)
		g_a838 = 5;
	else
	{
		g_a838 = 0;
		for (si = 0; si < 6; si++)
		{
			mod13_10F9(si + 0x73);
			fdata_2a88[si + 0x73] &= ~g_7b6e;
			if (g_7c55[si])
				mod15_0A5B(&g_7c55[si], 3);
			else
			{
				g_a871 = 0;
				g_a838 = 5;
				break;
			}
		}
	}
	mod19_1046(0x1a, 8);
	if (g_7c55[0])
		mod22_0C62(g_a5b5, g_a860, 0x73);
	else
		g_a838 = 5;
	fdata_2a88[0x73] &= ~g_7b6e;
	g_a5b3 -= 0x30;
	g_a5b5 += 0x30;
	mod1_0000(di, &bp_2, &bp_4);
	g_a5b7 += ((g_a85e - bp_4) >> 1) - 4;
	mod19_0EB1(di);
	mod22_0A84();
	g_a83c = g_a840 = (unsigned)arg8 / 6;
	if (g_a83c != 0)
		return;
	if (g_a838 != 0)
		return;
	g_a838 = 5;
	if (g_7c5f)
		mod22_0C62(g_a5b5 - 0x18, g_a860 + 0x28, 0x78);
	mod22_0A84();
}

//=============================================================================
// @0699C - demo/level countdown step (advances song index)
//=============================================================================
void Func699C(void)
{
	if (--g_a840 != 0)
		return;
	if (g_a838 > 4L)
		return;
	g_a840 = g_a83c;
	if (g_7c57[(int)g_a838])
	{
		mod22_0C62(g_a5b5 - 0x18, g_a860 + 0x28, (int)g_a838 + 0x74);
		mod22_0A84();
	}
	g_a838++;
}

//=============================================================================
// @06A0D - empty stub
//=============================================================================
void Func6A0D(void)
{
}

//=============================================================================
// @06A12 - "Record a demo from level(0-21)" prompt
//=============================================================================
void Func6A12(void)
{
	int	bp_2;
	int	si;

	mod22_0982();
	mod19_1046(0x1e, 3);
	g_a5b7 += 6;
	mod19_0CED(g_29e);
	mod22_0A84();
	bp_2 = !mod19_11DB(g_6020fp, g_7b0a, 0, 1, 2, 0);
	if (bp_2 != 0)
		return;
	si = atol(g_7b0a);
	if (si < 0 || si > 0x15)
		return;
	g_7aea = si;
	g_7af2 = 4;
	mod14_0D47(0x1000);
}

//=============================================================================
// @06AA6 - "Save as demo #(0-9)" / write DEMO?.CK4
//=============================================================================
void Func6AA6(void)
{
	int	handle;
	int	ok;
	char	demname[10] = "DEMO?.CK4";

	mod14_0DAF();
	mod22_0982();
	mod19_1046(0x16, 3);
	g_a5b7 += 6;
	mod19_0CED(g_2c0);
	mod22_0A84();
	ok = !mod19_11DB(g_6020fp, g_7b0a, 0, 1, 2, 0);
	if (ok == 0)
	{
		if (g_7b0a[0] >= '0' && g_7b0a[0] <= '9')
		{
			demname[4] = g_7b0a[0];
			handle = mod0_3172(demname, 0x8102, 0x8180);
			if (handle == -1)
				mod1_0223(g_2d7);
			mod0_3caa(handle, &g_a86f, 2);
			mod0_3caa(handle, &g_a862, 2);
			mod13_0132(handle, MK_FP(g_a5c5, 0), (unsigned long)g_a862);
			mod0_2d1b(handle);
		}
		mod14_0DCD();
	}
}

//=============================================================================
// @06BAE - post-death retry menu (Try Again / Exit to Shadowlands)
//=============================================================================
void Func6BAE(void)
{
	int		bp_2, bp_4, bp_6;
	unsigned	bp_8, bp_a;
	int		si, di;

	_fstrcpy((char far *)g_7b0a, g_18f4[g_a86f]);
	mod1_0000(g_7b0a, &bp_8, &bp_a);
	memset(g_7ae2, 0, 8);
	g_7aec--;
	if (g_7aec < 0)
		return;
	mod22_0982();
	mod19_1046(0x14, 8);
	g_a5b7 += 3;
	mod19_0EB1(g_2ff);
	bp_2 = g_a5b7 + 0x16;
	if (bp_a < 0xf)
		g_a5b7 += 4;
	mod19_0EB1(g_7b0a);
	g_a5b7 = bp_2 + 2;
	mod19_0EB1(g_317);
	g_a5b7 += 4;
	bp_4 = g_a5b7 - 2;
	mod19_0EB1(g_321);
	mod14_08B6();
	bp_6 = 0;
	for (;;)
	{
		if (bp_6)
			si = bp_4;
		else
			si = bp_2;
		if ((g_a5bf >> 4) & 1)
			di = 0xc;
		else
			di = 1;
		mod22_0F83(g_a5b5 + 4, g_a5b5 + g_a5b3 - 4, si, di);
		mod22_0F83(g_a5b5 + 4, g_a5b5 + g_a5b3 - 4, si + 1, di);
		mod22_0F83(g_a5b5 + 4, g_a5b5 + g_a5b3 - 4, si + 0xc, di);
		mod22_0F83(g_a5b5 + 4, g_a5b5 + g_a5b3 - 4, si + 0xd, di);
		mod22_0FCC(si + 1, si + 0xb, g_a5b5 + 4, di);
		mod22_0FCC(si + 1, si + 0xb, g_a5b5 + 5, di);
		mod22_0FCC(si + 1, si + 0xb, g_a5b5 + g_a5b3 - 4, di);
		mod22_0FCC(si + 1, si + 0xb, g_a5b5 + g_a5b3 - 5, di);
		mod22_0A84();
		mod22_0F83(g_a5b5 + 4, g_a5b5 + g_a5b3 - 4, si, 0xf);
		mod22_0F83(g_a5b5 + 4, g_a5b5 + g_a5b3 - 4, si + 1, 0xf);
		mod22_0F83(g_a5b5 + 4, g_a5b5 + g_a5b3 - 4, si + 0xc, 0xf);
		mod22_0F83(g_a5b5 + 4, g_a5b5 + g_a5b3 - 4, si + 0xd, 0xf);
		mod22_0FCC(si + 1, si + 0xb, g_a5b5 + 4, 0xf);
		mod22_0FCC(si + 1, si + 0xb, g_a5b5 + 5, 0xf);
		mod22_0FCC(si + 1, si + 0xb, g_a5b5 + g_a5b3 - 4, 0xf);
		mod22_0FCC(si + 1, si + 0xb, g_a5b5 + g_a5b3 - 5, 0xf);
		if (g_a5c7 == 1)
		{
			g_7aea = 0;
			mod14_08B6();
			return;
		}
		mod14_09CC(0, &g_a848);
		if (g_a848 != 0 || g_a84a != 0 || g_a5c7 == 0x1c || g_a5c7 == 0x39)
		{
			if (bp_6 == 0)
				return;
			else
				g_7aea = 0;
			return;
		}
		if (g_a852 == -1 || g_a5c7 == 0x48)
			bp_6 = 0;
		else if (g_a852 == 1 || g_a5c7 == 0x50)
			bp_6 = 1;
	}
}

void Func6F3F(void)	// @06F3F GameLoop
{
	register int si;

	if (g_7af2 == 6)
		goto L6FC4;
restart:
	g_7aee = g_474a;
	g_474a = 0;
reload:
	Func6743(1);
	if (g_a871 != 0)
	{
		if (g_7aea != 0)
		{
			g_a871 = 0;
			mod19_1046(0x14, 8);
			g_a5b7 += 0x14;
			mod19_0EB1(g_335);
			mod22_0A84();
			mod14_0EED();
			g_7aea = 0;
			Func6743(1);
		}
		if (g_a871 != 0)
			mod1_0223(g_358);
	}
L6FC4:
	g_a85c = 0;
	mod18_0AF1();
	mod4_21B8();
	if (g_7af2 != 6)
		memset(g_7ae2, 0, 8);
	mod22_0982();
	if (g_7b5e != 0)
	{
		if (g_7af2 == 6)
			goto L6FC4;
		if (g_7af2 == 1)
			goto reload;
		mod1_031D();
	}
	g_a844 = 0xffff;
	switch (g_7af2)
	{
	case 5:
		goto restart;
	case 6:
		goto L6FC4;
	case 1:
		Func6BAE();
		break;
	case 3:
		if (g_a86f != 0)
			mod18_09E5(0xd);
		g_a844 = g_a86f;
		g_7aa0[g_a86f] = 1;
		mod9_0BA7();
		if (g_7ae0 != 8)
			g_7aea = 0;
		else
		{
			Func61B6();
			mod16_0132();
			mod22_0982();
			mod5_0B2D();
			mod2_1BE4(g_7ad2, g_7ad4, g_7ae0);
			return;
		}
		break;
	case 2:
	case 7:
	case 0xd:
		if (g_a86f != 0)
		{
			mod18_09E5(0xd);
			g_7aea = 0;
			g_a844 = g_a86f;
			g_7aa0[g_a86f] = 1;
			if (g_7af4 == 0)
				break;
			if (g_a86f == 2)
			{
				mod14_08B6();
				return;
			}
			break;
		}
		else
		{
			si = g_a836;
			g_a836 = g_a834;
			mod19_1046(0x1a, 8);
			g_a5b7 += 0x19;
			mod19_0EB1(g_389);
			g_a836 = si;
		}
		break;
	case 8:
		mod14_08B6();
		return;
	}
	if (g_7aec >= 0)
		goto reload;
	Func6243();
	mod2_1BE4(g_7ad2, g_7ad4, g_7ae0);
	return;
}
