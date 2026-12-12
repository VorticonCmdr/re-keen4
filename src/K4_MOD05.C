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
