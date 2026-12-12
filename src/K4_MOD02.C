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

// --- @0458A (EGA HUD/sprite blitter) ---
extern unsigned	g_a0a3,g_a0a5,g_a0af,g_a0b3,g_a0ad,g_a0b7,g_a0ab;
extern unsigned	g_a0b1;
extern int	g_a0a7,g_a0b5;
extern byte	g_a0a9;
extern unsigned	g_a82e,g_a830,g_74ee;
extern int	g_74e4;
extern int	arr74e0[];			// 0x74e0
extern unsigned	arr5fd2[];			// 0x5fd2
extern int	ylook_a5d6[];			// 0xa5d6 (accessed [bx-0x5a2a])
extern int	ScaleSprite(int arg);		// @0472A (fwd)

// --- @0472A (ScaleSprite) ---
extern int	g_74ea,g_74ec,g_74e6,g_74e8;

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

//===========================================================================

/*
=====================
=
= BlitHudSprite  (@0458A) - EGA plane-masked blit of a scaled sprite into the
=   status area; three inline-asm sections (map-mask, plane-clear, plane blit).
=
=====================
*/

void BlitHudSprite(int arg6,unsigned x)
{
		int	plane;
		int	base;
		int	y;
		int	top;
		int	ht;
		int	count;
		int	srcskip;
		int	dest;

	plane = x & 7;
	base = g_a0a3 + (x >> 3) + (0x14 - ((unsigned)g_a0b5 >> 1));
	asm	cli
	asm	mov	dx,0x3c4
	asm	mov	ax,0x0c02
	asm	out	dx,ax
	asm	sti
	y = ScaleSprite(arg6);
	top = y + g_a0b1;
	if (top < 0)
		top = 0;
	ht = arr74e0[g_74e4];
	if (top < 0xc8 && ht > top)
	{
		count = ht - top;
		dest = base + ylook_a5d6[top];
		asm	mov	es,[g_a830]
		asm	mov	bx,[g_a82e]
		asm	sub	bx,[g_a0b3]
		asm	sub	bx,[g_a0b3]
		asm	mov	di,[dest]
		asm	mov	dx,[count]
		asm	mov	si,[g_a0b3]
		asm	xor	ax,ax
L1:
		asm	mov	cx,si
		asm	rep	stosw
		asm	add	di,bx
		asm	dec	dx
		asm	jne	L1
	}
	if (top > 0xc8)
		top = 0xc8;
	arr74e0[g_74e4] = top;
	g_a0a7 = g_a0b1;
	srcskip = 0;
	if (y < 0)
	{
		asm	mov	ax,[y]
		asm	neg	ax
		asm	mov	dx,[g_a0b5]
		asm	shl	dx,1
		asm	imul	dx
		asm	mov	[srcskip],ax
		g_a0a7 += y;
		y = 0;
	}
	else if (y + g_a0b1 > 0xc8)
		g_a0a7 = 0xc8 - y;
	g_a0a5 = srcskip + g_a0af;
	if (g_a0a7 <= 0)
		return;
	g_a0ab = arr5fd2[plane];
	g_74ee = base + ylook_a5d6[y];
	asm	mov	bx,[srcskip]
	asm	push	bp
	asm	mov	bp,[g_a0ab]
	asm	mov	es,[g_a830]
	asm	mov	ds,[g_a0b7]
	asm	mov	ah,4
	asm	mov	ss:[g_a0a9],ah
L2:
	asm	mov	dx,0x3c4
	asm	mov	al,2
	asm	out	dx,ax
	asm	mov	dx,ss:[g_a0a7]
	asm	mov	di,ss:[g_74ee]
L3:
	asm	mov	cx,ss:[g_a0b5]
	asm	xor	al,al
L4:
	asm	mov	si,[bx]
	asm	add	bx,2
	asm	xor	ah,ah
	asm	or	ax,[bp+si]
	asm	stosb
	asm	mov	al,ah
	asm	loop	L4
	asm	stosb
	asm	mov	word ptr es:[di],0
	asm	add	di,ss:[g_a0ad]
	asm	dec	dx
	asm	jne	L3
	asm	mov	bx,ss:[g_a0a5]
	asm	mov	ah,ss:[g_a0a9]
	asm	shl	ah,1
	asm	mov	ss:[g_a0a9],ah
	asm	cmp	ah,0x10
	asm	jne	L2
	asm	pop	bp
	asm	mov	ax,ss
	asm	mov	ds,ax
}


//=============================================================================
// @0472A ScaleSprite - sprite vertical-scale state machine
//=============================================================================
int ScaleSprite(int y)
{
	switch (g_74ea + 1)
	{
	case 0:
		g_a0b7 = (unsigned)dstsegs[g_74ec];
		g_a0b5 = widths[g_74ec];
		g_a0b3 = (unsigned)(g_a0b5 + 3) >> 1;
		g_a0b1 = heights[g_74ec];
		g_a0ad = g_a82e - (g_a0b5 + 1);
		g_a0af = g_a0b5 * (int)g_a0b1 * 2;
		g_74ea++;
		g_74e6 = y;
		g_74e8 = 0xf0;
	case 1:
		g_74e8 -= (y - g_74e6) * 2;
		if (g_74e8 < 0x64)
		{
			g_74e8 = 0x64;
			g_74ea++;
		}
		g_74e6 = y;
		return g_74e8 - (g_a0b1 >> 1);
	case 2:
		if (y - g_74e6 > 0xc8)
		{
			g_74ea++;
			g_74e6 = y;
		}
		return 0x64 - (g_a0b1 >> 1);
	case 3:
		g_74e8 -= (y - g_74e6) * 2;
		if (g_74e8 < -0x28)
		{
			g_74e8 = -0x28;
			if (++g_74ec < 4)
				g_74ea = -1;
			else
				g_74ea = 3;
		}
		g_74e6 = y;
		return g_74e8 - (g_a0b1 >> 1);
	}
	return -0x28;
}
