// K4_MOD05.C - Keen 4 game module 5 (isolated leaf: script/text parsing + debug menus).
// Reconstructed from the image (no source sibling). Stage 4.
#include "ID_HEADS.H"
#pragma hdrstop

//===========================================================================

extern char far *scan;		// [0xc933] current parse pointer

extern int	scv0;			// [0xc929] parsed script values
extern int	scv1;			// [0xc92b]
extern int	scv2;			// [0xc92d]
extern int	scv3;			// [0xc92f]

extern word	g_a834,g_a836;	// screen/buffer offsets (Stage-5 names TBD)

// VW routines, called by far-masked target - real names resolve at Stage 6 link:
extern void vwa_0AD7(int on);				// mod23:0AD7
extern void vwa_0499(word a,word b,int w,int h);	// mod23:0499
extern void vw_0C62(int x,int y,int chunk);	// mod22:0C62
extern void vw_0DBC(int x,int y,int w,int h,int c);	// mod22:0DBC (bar)

extern int	g_c927;			// [0xc927] end-of-page flag
extern int	g_c931;			// [0xc931] current row
extern word	arrA[];			// [-0x36a5] per-row x positions
extern word	arrB[];			// [-0x36c9] per-row x positions (alt side)

extern int	pagenum,numpages;	// [0xc981],[0xc97f]
extern char	str[],str2[];		// [0x7b0a],[0x7af6] scratch buffers
extern int	g_c925;			// [0xc925] menu selection index

extern void	ca_10F9(int chunk);	// mod13:10F9 (CA_CacheGrChunk)
extern void	vw_030D(int page);	// mod22:030D
extern void	vw_0A84(void);		// mod22:0A84 (VW_UpdateScreen)

extern word	g_a5d2;			// [0xa5d2]
int	artchunks[5] = {0x1283,0x1285,0x1284,0x1286,0};	// [0x716] selection -> chunk number
extern unsigned	arttext[];		// [0x7b6f] chunk -> text-file segment
extern void	ca_14AF(void);		// mod13:14AF
extern void	ca_1601(void);		// mod13:1601
extern void	ca_14CF(void);		// mod13:14CF
extern void	rf_0132(void);		// mod16:0132
extern void	vwa_07DE(unsigned a,unsigned b);	// mod23:07DE
extern void	mm_0990(void *p);	// mod15:0990 (MM_FreePtr)

extern word	g_a07d;			// [0xa07d] end-text memptr segment
extern word	g_7bcd,g_7bcf;		// [0x7bcd],[0x7bcf] end-text memptrs
extern void	mod4_20B9(int a);	// mod4:20B9
extern void	mod4_2084(void);	// mod4:2084
extern int	mod14_0F51(void);	// mod14:0F51 (poll input)
extern void	mod23_0AD7(int a);	// mod23:0AD7
extern void	ca_1544(void);		// mod13:1544

extern void	Quit(char *msg);			// mod1:0223
extern void	vw_077A(char far *s,unsigned *w,unsigned *h);	// mod22:077A = VW_MeasurePropString
extern void	vw_0E05(char far *s);			// mod22:0E05 (draw prop string)

//===========================================================================

/*
=====================
=
= ScanToEOL
=
=====================
*/

void ScanToEOL(void)
{
	while (*scan++ != '\n')
		;
}

//===========================================================================

/*
=====================
=
= ScanNumber - skip to the next run of digits and return its value
=
=====================
*/

long ScanNumber(void)
{
	char	buf[80];
	char	c;
	char	*dst;

	c = *scan;
	while ((c < '0') || (c > '9'))
	{
		scan++;
		c = *scan;
	}
	dst = buf;
	do
	{
		*dst++ = c;
		scan++;
		c = *scan;
	} while ((c >= '0') && (c <= '9'));
	*dst = 0;
	return atol(buf);
}

//===========================================================================

/*
=====================
=
= ScanThree
=
=====================
*/

void ScanThree(void)
{
	scv2 = ScanNumber();
	scv3 = ScanNumber();
	scv1 = ScanNumber();
	ScanToEOL();
}

//===========================================================================

/*
=====================
=
= ScanFour
=
=====================
*/

void ScanFour(void)
{
	scv2 = ScanNumber();
	scv3 = ScanNumber();
	scv1 = ScanNumber();
	scv0 = ScanNumber();
	ScanToEOL();
}

//===========================================================================

/*
=====================
=
= ScanPicCommand - draw a pic at (scv3&~7,scv2) and hold for scv0 tics
=
=====================
*/

void ScanPicCommand(void)
{
	ScanFour();
	vwa_0AD7(1);
	vwa_0499(g_a836,g_a834,0x28,0xc8);
	TimeCount = 0;
	while (scv0 > TimeCount)
		;
	vw_0C62(scv3 & 0xfff8,scv2,scv1);
}

//===========================================================================

/*
=====================
=
= ScanCommand - interpret one '^'-command from the script
=
=====================
*/

void ScanCommand(void)
{
			int		a2,a4,a6,a8,aa;
register	int		x,rowmax;

	scan++;
	switch (toupper(*scan))
	{
	case 'B':
		scv2 = ScanNumber();
		scv3 = ScanNumber();
		a6 = ScanNumber();
		a8 = ScanNumber();
		vw_0DBC(scv3,scv2,a6,a8,4);
		ScanToEOL();
		break;
	case 'E':
	case 'P':
		g_c927 = 1;
		scan--;
		break;
	case 'C':
		scan++;
		a2 = toupper(*scan);
		if ((a2 >= '0') && (a2 <= '9'))
			fontcolor = a2 - '0';
		else if ((a2 >= 'A') && (a2 <= 'F'))
			fontcolor = a2 - 'A' + 10;
		fontcolor ^= 4;
		scan++;
		break;
	case 'L':
		py = ScanNumber();
		g_c931 = (py - 10) / 10;
		py = g_c931 * 10 + 10;
		px = ScanNumber();
		while (*scan++ != '\n')
			;
		break;
	case 'T':
		ScanPicCommand();
		break;
	case 'G':
		ScanThree();
		vw_0C62(scv3 & 0xfff8,scv2,scv1);
		a6 = pictable[scv1 - STARTPICS].width << 3;
		a8 = pictable[scv1 - STARTPICS].height;
		aa = scv3 + a6 / 2;
		if (aa > 0xa0)
			x = scv3 - 8;
		else
			x = scv3 + a6 + 8;
		a4 = (scv2 - 10) / 10;
		if (a4 < 0)
			a4 = 0;
		rowmax = (scv2 + a8 - 10) / 10;
		if (rowmax >= 0x12)
			rowmax = 0x11;
		for (a2 = a4;a2 <= rowmax;a2++)
			if (aa > 0xa0)
				arrB[a2] = x;
			else
				arrA[a2] = x;
		if (arrA[g_c931] > px)
			px = arrA[g_c931];
		break;
	}
}

//===========================================================================

/*
=====================
=
= NextLine - advance to the next layout row, or seek the next page break
=
=====================
*/

void NextLine(void)
{
	char	c;

	if (++g_c931 == 0x12)
	{
		g_c927 = 1;
		for (;;)
		{
			if (*scan == '^')
			{
				c = toupper(scan[1]);
				if (c == 'E' || c == 'P')
				{
					g_c927 = 1;
					return;
				}
			}
			scan++;
		}
	}
	else
	{
		px = arrA[g_c931];
		py += 10;
	}
}

//===========================================================================

/*
=====================
=
= ScanChar - consume one char; a newline advances to the next row
=
=====================
*/

void ScanChar(void)
{
	char	c;

	c = *scan++;
	if (c == '\n')
		NextLine();
}

//===========================================================================

/*
=====================
=
= HandleWord - read one whitespace-delimited word, wrap and draw it
=
=====================
*/

void HandleWord(void)
{
			char		word[0x50];
			unsigned	wwidth,wheight,newpos;
register	int			wordindex;

	word[0] = *scan++;
	wordindex = 1;
	while (*scan > 32)
	{
		word[wordindex] = *scan++;
		if (++wordindex == 0x50)
			Quit("PageLayout: Word limit exceeded");
	}
	word[wordindex] = 0;

	vw_077A((char far *)word,&wwidth,&wheight);

	while (px + wwidth > arrB[g_c931])
	{
		NextLine();
		if (g_c927)
			return;
	}

	newpos = px + wwidth;
	vw_0E05((char far *)word);
	px = newpos;

	while (*scan == ' ')
	{
		px += 7;
		scan++;
	}
}

//===========================================================================

/*
=====================
=
= PageLayout - clear screen, draw window pics, word-wrap one page of text
=
=====================
*/

void PageLayout(boolean shownumber)
{
	int		i,oldfontcolor;
	char	ch;

	oldfontcolor = fontcolor;
	fontcolor = 0xa;

	vw_0DBC(0,0,320,200,4);			// VWB_Bar(0,0,320,200,BACKCOLOR)
	vw_0C62(0,0,0x50);				// VWB_DrawPic top/left/right window
	vw_0C62(0,8,0x51);
	vw_0C62(0x138,8,0x52);
	if (shownumber)
		vw_0C62(8,0xb0,0x53);
	else
		vw_0C62(8,0xc0,0x54);

	for (i = 0;i < 0x12;i++)
	{
		arrA[i] = 0xa;				// leftmargin[i] = LEFTMARGIN
		arrB[i] = 0x136;			// rightmargin[i] = SCREENPIXWIDTH-RIGHTMARGIN
	}

	px = 0xa;
	py = 0xa;
	g_c931 = 0;						// rowon = 0
	g_c927 = 0;						// layoutdone = false

	while (*scan <= 32)
		scan++;
	if (*scan != '^' || toupper(*++scan) != 'P')
		Quit("PageLayout: Text not headed with ^P");
	while (*scan++ != '\n')
		;

	do
	{
		ch = *scan;
		if (ch == '^')
			ScanCommand();			// HandleCommand
		else if (ch <= 32)
			ScanChar();				// HandleCtrls
		else
			HandleWord();
	} while (!g_c927);

	pagenum++;

	if (shownumber)
	{
		strcpy(str,"pg ");
		itoa(pagenum,str2,10);
		strcat(str,str2);
		strcat(str," of ");
		itoa(numpages,str2,10);
		strcat(str,str2);
		fontcolor = 8;
		py = 0xba;
		px = 0xda;
		vw_0E05((char far *)str);
	}

	fontcolor = oldfontcolor;
}

//===========================================================================

/*
=====================
=
= BackPage - scan backwards for the previous ^P
=
=====================
*/

void BackPage(void)
{
	pagenum--;
	do
	{
		scan--;
		if (*scan == '^' && toupper(*(scan + 1)) == 'P')
			return;
	} while (1);
}

//===========================================================================

/*
=====================
=
= CacheLayoutGraphics - scan the whole layout file, mark & cache all graphics
=
=====================
*/

void CacheLayoutGraphics(void)
{
	char far	*bombpoint, far *textstart;
	char		ch;

	textstart = scan;
	bombpoint = scan + 30000;
	numpages = pagenum = 0;

	CA_MarkGrChunk(0x50);
	CA_MarkGrChunk(0x51);
	CA_MarkGrChunk(0x52);
	CA_MarkGrChunk(0x53);
	CA_MarkGrChunk(0x54);

	do
	{
		if (*scan == '^')
		{
			ch = toupper(*++scan);
			if (ch == 'P')
				numpages++;
			if (ch == 'E')
			{
				CA_CacheMarks(0);
				scan = textstart;
				return;
			}
			if (ch == 'G')
			{
				ScanThree();
				CA_MarkGrChunk(scv1);
			}
			if (ch == 'T')
			{
				ScanFour();
				CA_MarkGrChunk(scv1);
			}
		}
		else
			scan++;
	} while (scan < bombpoint);

	Quit("CacheLayoutGraphics: No ^E to terminate file!");
}

//===========================================================================

/*
=====================
=
= HelpMenu - interactive 4-item article selector (keyboard + joystick)
=
=====================
*/

int HelpMenu(void)
{
			CursorInfo	cu;
			ControlInfo	ci;
register	int			si;
register	unsigned	di;

	vw_0DBC(0,0,320,200,4);
	ca_10F9(6);
	ca_10F9(0x2d);
	ca_10F9(0x50);
	ca_10F9(0x51);
	ca_10F9(0x52);
	ca_10F9(0x54);
	vw_0C62(0,0,0x50);
	vw_0C62(0,8,0x51);
	vw_0C62(0x138,8,0x52);
	vw_0C62(8,0xc0,0x54);
	vw_0C62(0x60,8,6);
	si = 0;
	for (;;)
	{
		IN_ClearKeysDown();
		if (g_c925 < 0)
			g_c925 = 0;
		else if (g_c925 > 3)
			g_c925 = 3;
		vw_0C62(0x30,g_c925 * 0x18 + 0x30,0x2d);
		vw_0A84();
		vw_0DBC(0x30,g_c925 * 0x18 + 0x30,0x27,0x18,4);
		IN_ReadControl(0,&ci);
		IN_ReadCursor(&cu);
		if (LastScan)
		{
			di = LastScan;
			IN_ClearKeysDown();
			switch (di)
			{
			case 0x48:
				g_c925--;
				break;
			case 0x50:
				g_c925++;
				break;
			case 0x1c:
				vw_030D(4);
				return g_c925;
			case 1:
				vw_030D(4);
				return -1;
			}
		}
		si += cu.y;
		if (cu.button0 || cu.button1 || ci.button0 || ci.button1)
		{
			vw_030D(4);
			return g_c925;
		}
		if (si < -0x28)
		{
			si += 0x28;
			g_c925--;
		}
		else if (si > 0x28)
		{
			si -= 0x28;
			g_c925++;
		}
	}
}

//===========================================================================

/*
=====================
=
= HelpScreens - top-level help/story driver: menu, then paged articles
=
=====================
*/

void HelpScreens(void)
{
			int		save_a834,save_a836,save_a5d2,temp;
register	int		si,di;

	save_a5d2 = g_a5d2;
	save_a834 = g_a834;
	save_a836 = g_a836;
	g_a5d2 = 0;
	asm	cli
	asm	mov	dx,0x3c4
	asm	mov	ax,0xf02
	asm	out	dx,ax
	asm	sti
	ca_14AF();
	ca_1601();
	vw_030D(4);
	rf_0132();
	g_a836 = 0;
	g_a834 = 0x8000;
	vwa_07DE(g_a834,0);

	for (;;)
	{
		di = HelpMenu();
		vw_030D(4);
		if (di == -1)
		{
			ca_14CF();
			IN_ClearKeysDown();
			g_a836 = save_a836;
			g_a834 = save_a834;
			g_a5d2 = save_a5d2;
			vw_030D(4);
			rf_0132();
			return;
		}
		di = artchunks[di];
		ca_10F9(di);
		scan = (char far *)MK_FP(arttext[di],0);
		CacheLayoutGraphics();
		si = 1;
		do
		{
			if (si)
			{
				si = 0;
				PageLayout(1);
				vwa_07DE(g_a836,0);
				temp = g_a834;
				g_a834 = g_a836;
				g_a836 = temp;
			}
			LastScan = 0;
			while (!LastScan)
				;
			switch (LastScan)
			{
			case 0x48:
			case 0x49:
			case 0x4b:
				if (pagenum > 1)
				{
					BackPage();
					BackPage();
					si = 1;
				}
				break;
			case 0x4d:
			case 0x50:
			case 0x51:
				if (pagenum < numpages)
					si = 1;
				break;
			}
		} while (LastScan != 1);
		mm_0990(&arttext[di]);
		IN_ClearKeysDown();
	}
}

//===========================================================================

/*
=====================
=
= EndText - end-of-game story pages with a two-frame animated sprite
=
=====================
*/

void EndText(void)
{
			unsigned	segm;
register	int		si;

	vw_030D(4);
	rf_0132();
	ca_14AF();
	ca_1601();
	ca_10F9(0x30);
	ca_10F9(0x2f);
	ca_10F9(0x1287);
	scan = (char far *)MK_FP(segm = g_a07d,0);
	CacheLayoutGraphics();
	mod4_20B9(7);
	while (pagenum < numpages)
	{
		PageLayout(0);
		IN_ClearKeysDown();
		vwa_07DE(g_a836,0);
		for (;;)
		{
			vw_0C62(0x12a,0xb8,0x2f);
			for (si=0; si<0x46; si++)
			{
				if (mod14_0F51())
					goto animdone;
				mod23_0AD7(1);
			}
			vw_0C62(0x12a,0xb8,0x30);
			for (si=0; si<0x46; si++)
			{
				if (mod14_0F51())
					goto animdone;
				mod23_0AD7(1);
			}
		}
animdone:
		;
	}
	mod4_2084();
	mm_0990(&g_a07d);
	mm_0990(&g_7bcd);
	mm_0990(&g_7bcf);
	ca_14CF();
	IN_ClearKeysDown();
	vw_030D(4);
	rf_0132();
	ca_1544();
}
