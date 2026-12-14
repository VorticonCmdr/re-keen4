// K4_MOD01.C - Keen 4 game module 1 (MAIN: demo, EGA combine, story text).
// Reconstructed from the image (no source sibling). Stage 4.
#include "ID_HEADS.H"
#pragma hdrstop

//===========================================================================

// Stored text-measure routine (set to VW_MeasurePropString / VW_MeasureMPropString
// elsewhere); called indirectly at DGROUP [0x43bc].
extern void (*USL_MeasureString)(char far *string,word *width,word *height);	/* id_us_1 global @0x43bc (was MeasureRtn stub) */

//===========================================================================
// Stage-4/5 externs for the init path (@3DFB).  Cross-module far-call targets
// and near-data offsets are relocation-masked, so placeholder names are fine;
// signatures (arg counts) must be right.

char		*ParmStrings[] = {"JERK",""};	// DGROUP 0xAA

/* K4_MOD01 game communals 0x7A96..0x7B6D: declared DESCENDING so bc31 -Fc
   emits them ASCENDING (reverse source-decl order) -> they take the start of
   the game _COMDEF_ region before _ca_levelbit@0x7B6E. thinktable[3] = 3 far
   ptrs = 12 B @0x7B62. Non-MOD01-used ones are char[size] placeholders (OMF
   EXTDEF is name-only; other modules keep their own type). */
void		(*thinktable[3])(void);	/* 0x7B62 */
int		g_7b60;			/* 0x7B60 */
int		g_7b5e;			/* 0x7B5E */
int		g_7b5c;			/* 0x7B5C */
int		g_7b5a;			/* 0x7B5A */
char		g_7b0a[80];		/* 0x7B0A */
char		g_7af6[20];		/* 0x7AF6 */
int		g_7af4;			/* 0x7AF4 */
int		g_7af2;			/* 0x7AF2 */
char		g_7af0[2];		/* 0x7AF0 */
char		g_7aee[2];		/* 0x7AEE */
char		g_7aec[2];		/* 0x7AEC */
int		g_7aea;			/* 0x7AEA */
char		g_7ae2[8];		/* 0x7AE2 */
char		g_7ae0[2];		/* 0x7AE0 */
char		g_7ade[2];		/* 0x7ADE */
char		g_7adc[2];		/* 0x7ADC */
char		g_7ada[2];		/* 0x7ADA */
char		g_7ad8[2];		/* 0x7AD8 */
char		g_7ad6[2];		/* 0x7AD6 */
char		g_7ad4[2];		/* 0x7AD4 */
char		g_7ad2[2];		/* 0x7AD2 */
char		g_7aa0[50];		/* 0x7AA0 */
char		g_7a9e[2];		/* 0x7A9E */
char		g_7a9c[2];		/* 0x7A9C */
int		g_7a9a;			/* 0x7A9A */
int		g_7a98;			/* 0x7A98 */
int		g_7a96;			/* 0x7A96 flag set on an unrecognised parm */

extern void	us_078E(void),mm_0439(void),vw_0003(void),rf_0008(void),
		in_07A2(void),sd_081A(void),us_053B(void),us_0905(void),
		ca_093A(void),us_05B5(void),ca_14FC(void),us_0C30(void);
extern void	us_0148(void (*a)(void),void (*b)(void),void (*c)(void));
extern void	ca_182D(int lump);
extern void	MML_UseSpace(unsigned seg,int n);		// mod15:0244
extern void	vw_030D(int page),vw_00AA(int x),vw_00E7(int x);

// module-3 think/control routines referenced as near pointers
extern void	Func6390(void),Func6283(void),Func6616(void),
		Func681F(void),Func699C(void),Func6A0D(void);

extern byte	g_6025;					// [0x6025]
extern byte	far fardata_2032[];			// far table @ 20320

// --- Quit (@3F83) ---
extern int	getch(void);
extern void	gotoxy(int x,int y);
extern int	bioskey(int cmd);
extern void	mod13_1575(void);			// mod13:1575
extern void	vw_02DD(int x);				// mod22:02DD
extern int	USL_CheckParmInArgv(char *parm);			// mod19:06A9 (parm check)
extern long	g_memstat[];				// [0xa08d] four free-mem longs

// --- DemoLoop (@411F) ---
extern int	g_474a;
extern void	mod3_0063(void),mod3_0D8F(void),mod13_0B0A(void);
extern void	mod2_19B3(void),mod2_0FCC(void),mod2_18A1(void),mod2_1D35(void);
extern void	mod2_1A1A(int x);

// --- CombineEGA (@0424B) --- (open/rename/remove come from ID_HEADS headers)
extern int	close(int handle);
extern long	lseek(int handle,long off,int whence);
extern long	filelength(int handle);
extern void	far *farmalloc(unsigned long size);
extern void	farfree(void far *p);
extern void	mod13_00E6(int handle,void far *buf,long len);	// CA far read
extern void	mod13_0132(int handle,void far *buf,long len);	// CA far write

// --- main (@04401) ---

//===========================================================================

/*
=====================
=
= USL_MeasureMultiline
=
= Measure a '\n'-separated multi-line string: total height, max line width.
=
=====================
*/

void USL_MeasureMultiline(char *str,word *width,word *height)
{
	char	buf[80];
	char	c;
	word	w,h;
	char	*dst;

	*width = *height = 0;
	dst = buf;
	while ((c = *str++))
	{
		*dst++ = c;
		if ((c == '\n') || !*str)
		{
			(*USL_MeasureString)(buf,&w,&h);
			*height += h;
			if (*width < w)
				*width = w;
			dst = buf;
		}
	}
}

//===========================================================================

/*
==========================
=
= ShutdownId
=
= Shuts down all ID_?? managers
=
==========================
*/

void ShutdownId(void)
{
	US_Shutdown();
	SD_Shutdown();
	IN_Shutdown();
	RF_Shutdown();
	VW_Shutdown();
	CA_Shutdown();
	MM_Shutdown();
}

//===========================================================================

/*
=====================
=
= InitGame  (@3DFB) - command-line scan then start every subsystem
=
=====================
*/

void InitGame(void)
{
	int		n;
register int		i;
register unsigned	seg;

	for (i=1; i<_argc; i++)
		if (!US_CheckParm(_argv[i],ParmStrings))
			g_7a96 = 1;

	us_078E();
	mm_0439();
	vw_0003();
	rf_0008();
	in_07A2();
	sd_081A();
	us_053B();
	us_0905();
	ca_093A();
	us_05B5();

	us_0148(Func6390,Func6283,Func6616);

	thinktable[2] = Func681F;
	thinktable[1] = Func699C;
	thinktable[0] = Func6A0D;

	ca_14FC();

	CA_MarkGrChunk(3);
	CA_MarkGrChunk(0x209);
	CA_MarkGrChunk(0x20a);
	CA_MarkGrChunk(0x7a);
	CA_MarkGrChunk(0x7b);

	ca_182D(0);

	MM_SetLock(&grsegs[3],1);
	MM_SetLock(&grsegs[521],1);
	MM_SetLock(&grsegs[522],1);
	MM_SetLock(&grsegs[122],1);
	MM_SetLock(&grsegs[123],1);

	g_6025 = 0xf;

	us_0C30();

	seg = FP_SEG(fardata_2032);
	n = 0xfa;
	if (FP_OFF(fardata_2032))
	{
		seg++;
		n--;
	}
	MML_UseSpace(seg,n);

	vw_00AA(2);
	vw_00E7(3);
	vw_030D(0);
}

//===========================================================================

/*
=====================
=
= Quit  (@3F83) - shut down, optionally print an error, return to DOS/TED5
=
=====================
*/

void Quit(char *error)
{
	unsigned	screen;

	if (!error)
	{
		mod13_1575();
		ca_10F9(0x127f);
		screen = (unsigned)grsegs[4735];
	}
	vw_030D(0);
	vw_02DD(0x28);
	ShutdownId();
	if (error && *error)
	{
		puts(error);
		if (g_7b5e)
		{
			getch();
			execlp("TED5.EXE","TED5.EXE","/LAUNCH",NULL);
		}
		else if (USL_CheckParmInArgv("windows"))
			bioskey(0);
		exit(1);
	}
	if (!g_7b5a)
	{
		movedata(screen,7,0xb800,0,0xfa0);
		gotoxy(1,0x18);
		if (USL_CheckParmInArgv("windows"))
			bioskey(0);
	}
	exit(0);
}

//===========================================================================

/*
=====================
=
= RunTED  (@407D) - shut down and launch the TED5 level editor
=
=====================
*/

void RunTED(void)
{
	ShutdownId();
	execlp("TED5.EXE","TED5.EXE","/LAUNCH",NULL);
}

//===========================================================================

/*
=====================
=
= MemError  (@409D) - if total free memory is too low, bail out to DOS
=
=====================
*/

void MemError(void)
{
	unsigned	screen;

	if (g_memstat[0]+g_memstat[1]+g_memstat[2]+g_memstat[3] >= 0x4baf0L)
		return;
	ca_10F9(0x1282);
	screen = (unsigned)grsegs[4738];
	ShutdownId();
	movedata(screen,7,0xb800,0,0xfa0);
	gotoxy(1,0x18);
	exit(1);
}

//===========================================================================

static char *SkillStrings[] = {"easy","normal","hard",""};	// DGROUP 0xAE

/*
=====================
=
= DemoLoop  (@411F) - attract-mode state machine (title/demo cycling);
=   also handles the TED5 /LAUNCH level pre-pass.
=
=====================
*/

void DemoLoop(void)
{
	register int	di;
	register int	si;
			int	parm;

	if (g_7b5e)
	{
		mod3_0063();
		mod13_0B0A();
		g_7aea = g_7b5c;
		g_474a = 2;
		for (si=1; si<_argc; si++)
		{
			if ((parm = US_CheckParm(_argv[si],SkillStrings)) == 0xffff)
				continue;
			g_474a = parm+1;
			break;
		}
		mod3_0D8F();
		RunTED();
	}

	di = 0;
	g_7af2 = 0;
	for (;;)
	{
		switch (di++)
		{
		case 0:
			if (g_7b60)
				mod2_19B3();
			else
				mod2_0FCC();
			break;
		case 1:
			mod2_1A1A(0);
			break;
		case 2:
			mod2_18A1();
			break;
		case 3:
			mod2_1A1A(1);
			break;
		case 4:
			mod2_1D35();
			break;
		case 5:
			mod2_1A1A(2);
			break;
		case 6:
			di = 0;
			mod2_1A1A(3);
			break;
		}

		while (g_7af2==5 || g_7af2==6)
		{
			mod3_0D8F();
			mod2_1D35();
			if (g_7af2==5 || g_7af2==6)
				continue;
			mod2_19B3();
			if (g_7af2==5 || g_7af2==6)
				continue;
		}
	}
}

//===========================================================================

/*
=====================
=
= CombineEGA  (@0424B) - if EGAGRAPH.CK4 is missing, rename EGA1.CK4 to it
=   and append EGA2.CK4, then delete EGA2.CK4.
=
=====================
*/

void CombineEGA(void)
{
	register int	dst,src;
			int	handle;
			long	remaining;
			void far *buf;

	if ((handle = open("EGAGRAPH.CK4",0x8001)) != 0xffff)
	{
		close(handle);
		return;
	}

	puts("Combining EGA1.CK4 and EGA2.CK4 into EGAGRAPH.CK4...");
	if (rename("EGA1.CK4","EGAGRAPH.CK4") == 0xffff)
	{
		puts("Can't rename EGA1.CK4!");
		exit(1);
	}
	if ((dst = open("EGAGRAPH.CK4",0x8802)) == 0xffff)
	{
		puts("Can't open EGAGRAPH.CK4!");
		exit(1);
	}
	lseek(dst,0L,2);
	if ((src = open("EGA2.CK4",0x8001)) == 0xffff)
	{
		puts("Can't find EGA2.CK4!");
		exit(1);
	}
	remaining = filelength(src);
	buf = farmalloc(0x7d00L);
	while (remaining)
	{
		if (remaining > 0x7d00L)
		{
			mod13_00E6(src,buf,0x7d00L);
			mod13_0132(dst,buf,0x7d00L);
			remaining -= 0x7d00L;
		}
		else
		{
			mod13_00E6(src,buf,remaining);
			mod13_0132(dst,buf,remaining);
			remaining = 0;
		}
	}
	farfree(buf);
	close(dst);
	close(src);
	remove("EGA2.CK4");
}

//===========================================================================

/*
=====================
=
= main  (@04401)
=
=====================
*/

void main(void)
{
	CombineEGA();
	if (USL_CheckParmInArgv("DEMO"))
		g_7af4 = 1;
	if (USL_CheckParmInArgv("JOYPAD"))
		g_7a9a = 1;
	InitGame();
	MemError();
	if (g_7b5a || g_7b5e)
		g_7a98 = 1;
	DemoLoop();
	Quit("Demo loop exited???");
}
