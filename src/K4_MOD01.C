// K4_MOD01.C - Keen 4 game module 1 (MAIN: demo, EGA combine, story text).
// Reconstructed from the image (no source sibling). Stage 4.
#include "ID_HEADS.H"
#pragma hdrstop

//===========================================================================

// Stored text-measure routine (set to VW_MeasurePropString / VW_MeasureMPropString
// elsewhere); called indirectly at DGROUP [0x43bc].
extern void (*MeasureRtn)(char far *string,word *width,word *height);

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
			(*MeasureRtn)(buf,&w,&h);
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
