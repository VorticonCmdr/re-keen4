// K4_MOD02.C - Keen 4 game module 2 (intro / screen / story sequences).
// Reconstructed from the image (no source sibling). Stage 4.
#include "ID_HEADS.H"
#pragma hdrstop

//===========================================================================
// Cross-module far-call targets and near-data offsets are relocation-masked,
// so placeholder names are fine; signatures (arg counts) must be right.

extern char	g_a5c7;				// [0xa5c7]
extern int	g_a5bd;				// [0xa5bd]
extern int	g_7af4,g_7af2,g_474a;		// shared with module 1
extern void	mod14_08B6(void);		// mod14:08B6
extern void	mod3_0063(void);		// mod3:0063
extern void	mod5_09A5(void);		// mod5:09A5
extern void	mod20_2580(void);		// mod20:2580

// --- @44BB ---  (grsegs, MM_GetPtr, MM_FreePtr come from ID_CA.H/ID_MM.H)
typedef struct { word w,h; } pictype;

extern word	chunkTable[];			// DGROUP 0x200
extern word	widths[],heights[];		// 0xa0c3, 0xa0b9
extern memptr	dstsegs[];			// 0xa0cd
extern pictype	_seg *g_a5d4;			// [0xa5d4] pic-table (seg ptr)
extern void	mod13_10F9(int chunk);		// CA_CacheGrChunk

//===========================================================================

/*
=====================
=
= CheckDemoState  (@4461) - after a demo/level step, decide the attract-loop
=   exit state [0x7af2] (5 or 6) from the current game flags.
=
=====================
*/

void CheckDemoState(void)
{
	if (g_a5c7 == 0)
		return;
	if (g_7af4)
	{
		g_7af2 = 5;
		g_474a = 2;
		mod14_08B6();
		mod3_0063();
		return;
	}
	if (g_a5c7 == 0x3b)
	{
		mod5_09A5();
		return;
	}
	mod20_2580();
	if (g_474a)
	{
		g_7af2 = 5;
		return;
	}
	if (g_a5bd)
		g_7af2 = 6;
}

//===========================================================================

/*
=====================
=
= ExpandSprite  (@44BB) - cache graphic chunkTable[index], read its pic
=   dimensions, allocate a word buffer and expand each source byte to a
=   doubled word; then free the source chunk.
=
=====================
*/

void ExpandSprite(int index)
{
	unsigned	chunk;
	unsigned	idx2;
		int	width;
		int	height;
	unsigned	count;
	byte	far	*src;
	word	far	*dst;
	register int	si;

	chunk = chunkTable[index];
	mod13_10F9(chunk);
	idx2 = chunk - 6;
	widths[index] = width = g_a5d4[idx2].w;
	heights[index] = height = g_a5d4[idx2].h;
	count = width*height*2;
	MM_GetPtr(&dstsegs[index],count*2);
	src = (byte far *)grsegs[chunk];
	dst = (word far *)dstsegs[index];
	for (si=0; si<count; si++)
		*dst++ = *src++ << 1;
	MM_FreePtr(&grsegs[chunk]);
}
