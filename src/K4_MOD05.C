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
			Quit((char *)0x720);	/* "PageLayout: Word limit exceeded" - Stage5 string */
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
