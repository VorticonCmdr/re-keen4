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
