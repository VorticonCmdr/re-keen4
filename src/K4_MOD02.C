// K4_MOD02.C - Keen 4 game module 2 (intro / screen / story sequences).
// Reconstructed from the image (no source sibling). Stage 4.
#include "ID_HEADS.H"
#pragma hdrstop

/* K4_MOD02 game communals 0xA0A1..0xA5AF: SOLE declaration (all scattered
   externs removed), DESCENDING address order so bc31 -Fc emits them ascending
   -> 0xA0A1.. right after _mminfo (20B). heights@A0B9[5]/widths@A0C3[5] word,
   dstsegs@A0CD[5] memptr. leftedge int[200], scaler long[200], yscale uns[8]. */
unsigned	g_a5af;			/* A5AF */
long		scaler_a28f[200];	/* A28F */
int		leftedge_a0ff[200];	/* A0FF */
unsigned	g_a0fd;			/* A0FD */
long		g_a0f9;			/* A0F9 */
unsigned	g_a0f7;			/* A0F7 */
unsigned	g_a0f5;			/* A0F5 */
unsigned	g_a0f3;			/* A0F3 */
unsigned	g_a0f1;			/* A0F1 */
unsigned	g_a0ef;			/* A0EF */
unsigned	g_a0ed;			/* A0ED */
unsigned	yscale_a0dd[8];		/* A0DD */
int		g_a0db;			/* A0DB */
unsigned	g_a0d9;			/* A0D9 */
unsigned	g_a0d7;			/* A0D7 */
memptr		dstsegs[5];		/* A0CD */
word		widths[5];		/* A0C3 */
word		heights[5];		/* A0B9 */
unsigned	g_a0b7;			/* A0B7 */
int		g_a0b5;			/* A0B5 */
unsigned	g_a0b3;			/* A0B3 */
unsigned	g_a0b1;			/* A0B1 */
unsigned	g_a0af;			/* A0AF */
unsigned	g_a0ad;			/* A0AD */
unsigned	g_a0ab;			/* A0AB */
byte		g_a0a9;			/* A0A9 */
int		g_a0a7;			/* A0A7 */
unsigned	g_a0a5;			/* A0A5 */
unsigned	g_a0a3;			/* A0A3 */
unsigned	g_a0a1;			/* A0A1 */


//===========================================================================
// Cross-module far-call targets and near-data offsets are relocation-masked,
// so placeholder names are fine; signatures (arg counts) must be right.

extern int	g_a5bd;				// [0xa5bd]
extern int	g_7af4,g_7af2;
extern void	mod14_08B6(void);		// mod14:08B6
extern void	mod3_0063(void);		// mod3:0063
extern void	mod5_09A5(void);		// mod5:09A5
extern void	mod20_2580(void);		// mod20:2580

// --- DGROUP data tables @0x1EE ---
char pal_1ee[18]={0x00,0x01,0x02,0x03,0x04,0x10,0x06,0x07,0x1f,0x1f,0x1f,0x1f,0x1f,0x1f,0x1f,0x1f,0x00};
word chunkTable[4]={0x68,0x69,0x6a,0x6b};
char pal_208[17]={0x00,0x18,0x18,0x07,0x01,0x01,0x01,0x01,0x11,0x11,0x11,0x11,0x13,0x13,0x13,0x13,0x00};
char palette2[17]={0x00,0x18,0x18,0x07,0x01,0x01,0x01,0x01,0x11,0x11,0x11,0x11,0x13,0x13,0x13,0x18,0x00};
byte g_22a[8]={0xff,0x7f,0x3f,0x1f,0x0f,0x07,0x03,0x01};
byte g_232[8]={0x00,0x80,0xc0,0xe0,0xf0,0xf8,0xfc,0xfe};
unsigned g_23a[5]={0x0201,0x0804,0x2010,0x8040,0x0000};	/* trailing 0 word: 2 bytes _DATA before mod3 (img 0x242) */

// --- @44BB ---  (grsegs, MM_GetPtr, MM_FreePtr come from ID_CA.H/ID_MM.H)
typedef struct { word w,h; } pictype;

extern pictype	_seg *g_a5d4;			// [0xa5d4] pic-table (seg ptr)
extern void	mod13_10F9(int chunk);		// CA_CacheGrChunk

// --- @0458A (EGA HUD/sprite blitter) ---
extern unsigned	linewidth;
extern unsigned	arr5fd2[];			// 0x5fd2
extern int	ScaleSprite(int arg);		// @0472A (fwd)

/* K4_MOD02 file-static _BSS @0x74E0 (declaration order = offset order) */
static int	arr74e0[2];			// 0x74e0
static int	g_74e4;				// 0x74e4
static int	g_74e6;				// 0x74e6
static int	g_74e8;				// 0x74e8
static int	g_74ea;				// 0x74ea
static int	g_74ec;				// 0x74ec
static unsigned	g_74ee;				// 0x74ee

// --- @0472A (ScaleSprite) ---

// --- @04BCD (scaled-offset-table precompiler) ---
extern void	mod15_071B(unsigned *p, unsigned long size);	// MM_GetPtr

// --- @04AF1 (mask-stream builder) ---

// --- @0483E (view-render loop) ---
extern void	mod23_07DE(int a,int b);	// mod23:07DE
extern int	mod14_0F51(void);		// mod14:0F51
void		BlitHudSprite(int arg6,unsigned x);	// same-module (fwd)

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
	if (LastScan == 0)
		return;
	if (g_7af4)
	{
		g_7af2 = 5;
		restartgame = 2;
		mod14_08B6();
		mod3_0063();
		return;
	}
	if (LastScan == 0x3b)
	{
		mod5_09A5();
		return;
	}
	mod20_2580();
	if (restartgame)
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
		dest = base + ylookup[top];
		asm	mov	es,[screenseg]
		asm	mov	bx,[linewidth]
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
	g_74ee = base + ylookup[y];
	asm	mov	bx,[srcskip]
	asm	push	bp
	asm	mov	bp,[g_a0ab]
	asm	mov	es,[screenseg]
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
		g_a0ad = linewidth - (g_a0b5 + 1);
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


//=============================================================================
// @0483E DrawView - fixed-point view-render loop (map/sprite column scaler)
//=============================================================================
void DrawView(void)
{
	int		xf;		/* [bp-2]  */
	int		xb;		/* [bp-4]  */
	int		h;		/* [bp-6]  */
	unsigned	i;		/* [bp-8]  */
	unsigned	lim;		/* [bp-0xa]*/
	int		dstoff;		/* [bp-0xc]*/
	int		w140;		/* [bp-0xe]*/
	int		t10;		/* [bp-0x10]*/
	int		t12;		/* [bp-0x12]*/
	int		yidx;		/* [bp-0x14]*/
	unsigned	yseg;		/* [bp-0x16]*/
	int		srcoff;		/* [bp-0x18]*/
	int		c1;		/* [bp-0x1a]*/
	int		c2;		/* [bp-0x1c]*/
	int		c3;		/* [bp-0x1e]*/
	int		sstride;	/* [bp-0x20]*/
	int		dstride;	/* [bp-0x22]*/
	long		y;		/* [bp-0x26]..[bp-0x24] */

	asm	cli
	asm	mov	dx,0x3ce
	asm	mov	ax,5
	asm	out	dx,ax
	asm	sti
	asm	cli
	asm	mov	dx,0x3ce
	asm	mov	ax,4
	asm	out	dx,ax
	asm	sti
	g_a0d7 = *(int far *)MK_FP(g_a0f1, 2) + 0xc8;
	asm	cli
	asm	mov	dx,0x3ce
	asm	mov	ax,0x104
	asm	out	dx,ax
	asm	sti
	t10 = 0x78 - *(int far *)MK_FP(g_a0f3, 2);
	w140 = 0x140;
	t12 = t10 - w140;
	lim = abs(t12);
	g_a0a3 = g_74e4 = 0;
	lasttimecount = TimeCount;
	while (TimeCount == lasttimecount)
		;
	lasttimecount = TimeCount;
	for (i = 0; i <= lim; i += tics)
	{
		xf = (int)((long)g_a0d7 * (lim - i) / lim);
		BlitHudSprite(i, xf);
		xb = w140 + (int)((long)t12 * i / lim);
		xb += xf & 7;
		h = (xb + 0x800) / 8 + 0xff00;
		yidx = (xb + 0x800) & 7;
		yseg = yscale_a0dd[yidx];
		srcoff = 0;
		dstoff = g_a0a3 + xf / 8;
		if (h > 0)
		{
			c1 = (h + 1) / 2;
			if (h & 1)
				dstoff--;
			c2 = 0x15 - c1;
			c3 = 0;
		}
		else
		{
			if (-g_a0db + 0x28 < h)
			{
				c1 = 0;
				c2 = 0x15;
				c3 = 0;
				srcoff -= h;
			}
			else
			{
				c1 = 0;
				c2 = (g_a0db + h) / 2;
				c3 = 0x15 - c2;
				srcoff -= h;
			}
		}
		sstride = g_a0db - 2 * c2;
		dstride = 0xf8 - 2 * (c1 + c2 + c3);
		asm	cli
		asm	mov	dx,0x3c4
		asm	mov	ax,0x202
		asm	out	dx,ax
		asm	sti
		asm	mov	di,[dstoff]
		asm	mov	es,[screenseg]
		asm	mov	si,[srcoff]
		asm	mov	[g_a0d9],si
		asm	mov	ds,[yseg]
		asm	mov	dx,0xc8
L5:
		asm	xor	ax,ax
		asm	mov	cx,[c1]
		asm	rep	stosw
		asm	mov	cx,[c2]
		asm	rep	movsw
		asm	xor	ax,ax
		asm	mov	cx,[c3]
		asm	rep	stosw
		asm	test	dx,1
		asm	jne	L6
		asm	mov	si,ss:[g_a0d9]
		asm	jmp	L7
L6:
		asm	add	si,[sstride]
		asm	mov	ss:[g_a0d9],si
L7:
		asm	add	di,[dstride]
		asm	dec	dx
		asm	jne	L5
		asm	mov	ax,ss
		asm	mov	ds,ax
		mod23_07DE(g_a0a3 + xf / 8, xf & 7);
		g_74e4 ^= 1;
		if (g_74e4)
			g_a0a3 = 0x7c;
		else
			g_a0a3 = 0;
		do
		{
			y = TimeCount;
			tics = (unsigned)y - (unsigned)lasttimecount;
		} while (tics < 2);
		lasttimecount = y;
		if (mod14_0F51())
		{
			if (LastScan != 0x3b)
				LastScan = 0x39;
		}
		if (LastScan != 0)
			return;
	}
	g_a0a1 = xf / 8;
}


//=============================================================================
// @04AF1 CompileMask - build OR/AND plane-mask byte stream from word runs
//=============================================================================
void CompileMask(word far *src, byte far *dest)
{
	register unsigned si;
	int		di;
	int		mask;
	int		n;

	mask = si = 0;
	for (;;)
	{
		di = *src++;
		if (di == -1)
		{
			*dest++ = mask;
			*dest = 0;
			return;
		}
		si += di;
		if (si > 7)
		{
			*dest++ = mask;
			mask = 0;
			n = (si >> 3) - 1;
			while (n--)
				*dest++ = 0;
			si &= 7;
		}
		di = *src++;
		if (di == -1)
		{
			*dest++ = mask;
			*dest = 0;
			return;
		}
		mask |= g_22a[si];
		si += di;
		if (si > 7)
		{
			*dest++ = mask;
			mask = 0xff;
			n = (si >> 3) - 1;
			while (n--)
				*dest++ = 0xff;
			si &= 7;
		}
		mask &= g_232[si];
	}
}


//=============================================================================
// @04BCD BuildScaleTables - precompute per-scanline scaled-offset tables
//=============================================================================
void BuildScaleTables(void)
{
	word far	*src;		/* [bp-4]=off, [bp-2]=seg */
	word far	*dest;		/* [bp-8]=off, [bp-6]=seg */
	int		row;		/* [bp-0xa] */
	register int	si;
	register int	di;

	mod15_071B(&g_a0ef, 0x7530L);
	dest = (word far *)MK_FP(g_a0ef, 0x194);
	for (row = 0; row < 0xc8; row++)
	{
		((word far *)MK_FP(g_a0ef, 4))[row] = FP_OFF(dest);
		si = 0;
		_disable();
		outport(0x3ce, 0x104);
		_enable();
		src = (word far *)MK_FP(g_a0f3, ((word far *)MK_FP(g_a0f3, 4))[row]);
		di = *src++;
		do
		{
			*dest++ = si;
			si = si + di;
			di = *src++;
		} while (di != -1);
		si += 0x50;
		_disable();
		outport(0x3ce, 4);
		_enable();
		src = (word far *)MK_FP(g_a0f1, ((word far *)MK_FP(g_a0f1, 4))[row]);
		src++;
		di = *src++;
		do
		{
			*dest++ = si;
			si = si + di;
			di = *src++;
		} while (di != -1);
		*dest++ = si;
		*dest++ = 0xffff;
	}
}


//=============================================================================
// @04CCF RenderMaskedRow - draw one masked sprite row to screen with clip
//=============================================================================
void RenderMaskedRow(word far *list, unsigned row, int xc, word far *offt)
{
	byte far	*dest;		/* [bp-2:seg][bp-4:off] */
	int		prev;		/* [bp-6]  */
	int		rbound;		/* [bp-8]  */
	int		delta;		/* [bp-0xa]*/
	int		mask;		/* [bp-0xc]*/
	word		bitacc;		/* [bp-0xe]*/
	int		n;		/* [bp-0x10]*/
	register int	si;		/* list element -> SI */
	register int	dx;		/* offt value; DI asm-reserved -> DX scratch.
	   STATUS vs image 0x4CCF: 0 real codegen diffs (body byte-exact), but 441 B vs
	   447 B -- 6 bytes short. The image keeps a SECOND function epilogue (0x1b9,
	   after the term-block epilogue at 0x1b3): the two `if(dx>rbound)return;` guards
	   and the term-block `if(bitacc>7)` skip-branch all target 0x1b9, while the
	   term-body fall-through flows to 0x1b3. bc31 here merges all exits into the one
	   epilogue 0x1b3. MINIMAL REPRO (scratchpad fa..fj): the goto-loop + two guard
	   returns + trailing if naturally yields TWO epilogues under -O; adding an
	   `if(..){..}` block immediately BEFORE a guard `return` (as here: the
	   `if(bitacc>7){asm}` flush) flips bc31 to MERGE them into one. The image has the
	   identical flush-if-then-return shape yet keeps TWO -- so this is bc31's -O
	   tail-merge (cross-jump) heuristic, which I have not been able to steer from
	   source after ~10 experiments; -O is mandatory (without it both this fn and
	   ScaleViewUp break, 300+/70+ diffs), so it cannot simply be disabled. This 6 B
	   is the ONLY thing between the enabled set and ~100%: ScaleViewUp @0x4E8E is
	   byte-exact but shows non-matching in-order solely because this fn is 6 B short.
	   See docs/matching-progress.md correction note. NEXT: bisect the tail-merge
	   heuristic (epilogue distance / jump count) or try per-TU optimization pragmas. */

	mask = bitacc = 0;
	rbound = 0x140 - xc;
	dest = (byte far *)MK_FP(0xa000, g_a0a3 + g_a0a1 + ylookup[row]);
	if (xc < 0)
	{
		prev = -xc;
		mask = 0;
		bitacc = 0;
		while (1)
		{
			do
			{
				si = *list++;
				dx = offt[si];
				if (dx > prev)
					goto and_phase;
				si = *list++;
				dx = offt[si];
			} while (dx <= prev);
			break;
		}
		goto or_phase;
	}
	else
	{
		mask = 0;
		bitacc = xc & 7;
		dest += xc >> 3;
		prev = 0;
		list++;
	}
or_read:
	si = *list++;
	dx = offt[si];
or_phase:
	delta = dx - prev;
	prev = dx;
	bitacc += delta;
	if (bitacc > 7)
	{
		asm {
			les	di, dest
			mov	al, byte ptr mask
			stosb
			mov	cx, bitacc
			shr	cx, 1
			shr	cx, 1
			shr	cx, 1
			dec	cx
			xor	al, al
			mov	byte ptr mask, al
			rep	stosb
			and	word ptr bitacc, 7
			mov	word ptr dest, di
		}
	}
	if (dx > rbound)
		return;
	si = *list++;
	if (si == -1)
		goto term;
	dx = offt[si];
and_phase:
	delta = dx - prev;
	prev = dx;
	mask |= g_22a[bitacc];
	bitacc += delta;
	if (bitacc > 7)
	{
		asm {
			les	di, dest
			mov	al, byte ptr mask
			stosb
			mov	cx, bitacc
			shr	cx, 1
			shr	cx, 1
			shr	cx, 1
			dec	cx
			mov	al, 0ffh
			mov	byte ptr mask, al
			rep	stosb
			and	word ptr bitacc, 7
			mov	word ptr dest, di
		}
	}
	if (dx > rbound)
		return;
	mask &= g_232[bitacc];
	goto or_read;
term:
	delta = 0x140 - prev;
	bitacc += delta;
	if (bitacc > 7)
	{
		*dest++ = mask;
		mask = 0;
		n = (bitacc >> 3) - 1;
		while (n--)
			*dest++ = 0;
		bitacc &= 7;
		return;
	}
	return;
}

extern unsigned	bufferofs;
extern void	mod22_0641(unsigned a,int b,int c,int d,int e);
extern void	mod15_0990(unsigned *p);

void ScaleViewUp(void)
{
	int		inner;
	unsigned	i;
	unsigned	total;
	unsigned	cur;
	int		step;
	unsigned	facc;
	unsigned	finc;
	long		tc;
	byte far	*src;
	unsigned	viewh;
	unsigned	e6;
	unsigned	newpos;
	int		scrn[2];
	long		t;
	register int	si;

	asm	mov	ax,ds
	asm	mov	es,ax
	asm	mov	dx,offset palette2
	asm	mov	ax,0x1002
	asm	int	0x10
	asm	cli
	asm	mov	dx,0x3ce
	asm	mov	ax,0x104
	asm	out	dx,ax
	asm	sti
	t = 0x78L - *(unsigned far *)MK_FP(g_a0f3, 2);
	BuildScaleTables();
	mod15_071B(&g_a0ed, 0x1388L);
	cur = 0x100;
	step = 0x21;
	step = 0x21;
	scrn[0] = scrn[1] = 0xc8;
	i = 1;
	total = 0x1e;
	while (i <= total)
	{
		if (i == total)
		{
			cur = step;
			inner = 0;
			e6 = 4;
		}
		else
		{
			cur = 0x100 - (0x100 - step) * i / total;
			inner = (int)(t * (total - i) / total);
			e6 = (i << 2) / total;
		}
		asm	xor	ax,ax
		asm	xor	dx,dx
		asm	mov	cx,0x9c4
		asm	mov	bx,[cur]
		asm	mov	es,[g_a0ed]
		asm	xor	di,di
	fill:
		asm	mov	es:[di],ah
		asm	inc	di
		asm	mov	es:[di],dl
		asm	inc	di
		asm	add	ax,bx
		asm	adc	dx,0
		asm	loop	fill
		if (i == total)
			inner = 0;
		else
			inner = (int)(t * (total - i) / total);
		viewh = *(unsigned far *)MK_FP(g_a0ed, 0x190);
		facc = 0;
		finc = 0x10000L / cur;
		bufferofs = g_a0a3 + g_a0a1;
		if (e6 > 0)
			mod22_0641(0, 0, 0x140, e6, 0);
		asm	cli
		asm	mov	dx,0x3ce
		asm	mov	ax,5
		asm	out	dx,ax
		asm	sti
		asm	cli
		asm	mov	dx,0x3c4
		asm	mov	ax,0xf02
		asm	out	dx,ax
		asm	sti
		for (si = 0; si < viewh; si++)
		{
			src = (byte far *)MK_FP(g_a0ef,
				*(unsigned far *)MK_FP(g_a0ef, ((facc >> 8) << 1) + 4));
			RenderMaskedRow((word far *)src, si + e6, inner,
				(word far *)MK_FP(g_a0ed, 0));
			facc += finc;
		}
		bufferofs = g_a0a3 + g_a0a1;
		newpos = viewh + e6;
		if (scrn[g_74e4] > newpos)
		{
			mod22_0641(0, newpos, 0x140, scrn[g_74e4] - newpos, 0);
			scrn[g_74e4] = newpos;
		}
		mod23_07DE(g_a0a3 + g_a0a1, 0);
		g_74e4 ^= 1;
		if (g_74e4)
			g_a0a3 = 0x7c;
		else
			g_a0a3 = 0;
		tc = TimeCount;
		tics = (unsigned)tc - (unsigned)lasttimecount;
		lasttimecount = tc;
		if (tics > 8)
			tics = 8;
		if (i == total)
			break;
		i += tics;
		if (i > total)
			i = total;
		if (mod14_0F51())
			if (LastScan != 0x3b)
				LastScan = 0x39;
		if (LastScan != 0)
			return;
	}
	mod15_0990(&g_a0ed);
	mod15_0990(&g_a0ef);
}

extern unsigned	displayofs;
extern void	mod22_0152(void);
extern void	mod22_035C(int a, int b, int c);
extern void	mod23_0AD7(int a);
extern void	mod14_0FA0(long v, int c);
extern int	rand(void);

void DissolveScreen(void)
{
	int		j;		/* bp-2  */
	int		t;		/* bp-4  */
	int		i;		/* bp-6  */
	int		plane;		/* bp-8  */
	unsigned	srccol;		/* bp-0xa */
	int		c;		/* bp-0xc */
	unsigned	destbase;	/* bp-0xe */
	int		rowstart;	/* bp-0x10 */
	int		rowend;		/* bp-0x12 */
	int		planew;		/* bp-0x14 */
	unsigned	bittab[4];	/* bp-0x1c */
	unsigned	col[0x140];	/* bp-0x29c */
	unsigned	prog[0xc8];	/* bp-0x42c */

	bittab[0] = g_23a[0];
	bittab[1] = g_23a[1];
	bittab[2] = g_23a[2];
	bittab[3] = g_23a[3];
	for (i = 0; i < 0x140; i++)
		col[i] = i;
	for (i = 0; i < 0x140; i++)
	{
		j = (int)(0x140L * rand() / 0x8000L);
		t = col[j];
		col[j] = col[i];
		col[i] = t;
	}
	for (i = 0; i < 0xc8; i++)
		prog[i] = col[i];
	mod22_0152();
	if (g_74e4)
	{
		bufferofs = g_a0a1 + 0x7c;
		displayofs = g_a0a1;
	}
	else
	{
		bufferofs = g_a0a1;
		displayofs = g_a0a1 + 0x7c;
	}
	mod23_07DE(displayofs, 0);
	mod22_035C(0, 0, 0x6d);
	planew = displayofs - bufferofs;
	asm	mov	es,[screenseg]
	for (i = 0; i < 0x168; i++)
	{
		rowstart = i - 0xa0;
		if (rowstart < 0)
			rowstart = 0;
		rowend = i;
		if (rowend >= 0xc8)
			rowend = 0xc7;
		for (c = rowstart; c <= rowend; c++)
		{
			destbase = bufferofs + ylookup[c];
			for (plane = 0; plane < 2; plane++)
			{
				srccol = col[prog[c]];
				if (++prog[c] == 0x140)
					prog[c] = 0;
				asm {
					mov	cx, srccol
					mov	si, cx
					and	si, 7
					cli
					mov	dx, 0x3ce
					mov	al, 8
					mov	ah, byte ptr bittab[si]
					out	dx, ax
					sti
					mov	si, destbase
					shr	cx, 1
					shr	cx, 1
					shr	cx, 1
					add	si, cx
					mov	di, si
					add	di, planew
					mov	dx, 0x3c4
					mov	ax, 0x102
					out	dx, ax
					mov	dx, 0x3ce
					mov	ax, 4
					out	dx, ax
					mov	bl, byte ptr es:[si]
					xchg	byte ptr es:[di], bl
					mov	dx, 0x3c4
					mov	ax, 0x202
					out	dx, ax
					mov	dx, 0x3ce
					mov	ax, 0x104
					out	dx, ax
					mov	bl, byte ptr es:[si]
					xchg	byte ptr es:[di], bl
					mov	dx, 0x3c4
					mov	ax, 0x402
					out	dx, ax
					mov	dx, 0x3ce
					mov	ax, 0x204
					out	dx, ax
					mov	bl, byte ptr es:[si]
					xchg	byte ptr es:[di], bl
					mov	dx, 0x3c4
					mov	ax, 0x802
					out	dx, ax
					mov	dx, 0x3ce
					mov	ax, 0x304
					out	dx, ax
					mov	bl, byte ptr es:[si]
					xchg	byte ptr es:[di], bl
				}
			}
		}
		mod23_0AD7(1);
		if (mod14_0F51())
			if (LastScan != 0x3b)
				LastScan = 0x39;
		if (LastScan != 0)
		{
			asm {
				cli
				mov	dx, 0x3ce
				mov	ax, 0xff08
				out	dx, ax
				sti
				cli
				mov	dx, 0x3c4
				mov	ax, 0xf02
				out	dx, ax
				sti
			}
			return;
		}
	}
	asm {
		cli
		mov	dx, 0x3ce
		mov	ax, 0xff08
		out	dx, ax
		sti
		cli
		mov	dx, 0x3c4
		mov	ax, 0xf02
		out	dx, ax
		sti
	}
	mod14_0FA0(0x1a4L, 0);
}

//===========================================================================
// --- appended functions 0x542C..0x61B6 ---

/* @0x542C SetupGameLevel */
extern char	colors[];
extern unsigned	g_a5d0;
extern void	mod22_030D(int a);
extern void	mod22_02DD(int a);
extern void	mod13_1575(void);
extern void	mod13_14FC(void);
extern void	mod16_0132(void);
extern void	mod14_0EED(void);
extern void	mod22_035C(int a, int b, int c);
extern unsigned	bufferofs;
extern void	mod15_0A5B(unsigned *p, int purge);
extern void	mod23_0499(unsigned a, unsigned b, int c, int d);
typedef struct { unsigned x,y; } maskent;

void SetupGameLevel(void)
{
	unsigned	i;
	unsigned	j;
	unsigned	size;
	word far	*src;
	byte far	*dest;
	unsigned	s1;
	unsigned	s2;
	int		flag;
	unsigned	tbl[200];

	flag = 0;
	mod13_1575();
	colors[0x10] = g_a5d0;
	asm	mov	ax,ds
	asm	mov	es,ax
	asm	mov	dx,offset colors
	asm	mov	ax,0x1002
	asm	int	0x10
	mod22_030D(0);
	mod22_02DD(0xf8);
	mod13_10F9(0x6d);
	mod13_10F9(0x1280);
	mod13_10F9(0x1281);
	g_a0f1 = (unsigned)grsegs[4737];
	g_a0f3 = (unsigned)grsegs[4736];
	asm	cli
	asm	mov	dx,0x3c4
	asm	mov	ax,0x102
	asm	out	dx,ax
	asm	sti
	g_a0d7 = *(int far *)MK_FP(g_a0f1, 2) + 0xc8;
	mod23_07DE((g_a0d7 >> 3) + 1, 0);
	for (i = 0; i < 0xc8; i++)
	{
		src = (word far *)MK_FP(g_a0f1, ((word far *)MK_FP(g_a0f1, 4))[i]);
		dest = (byte far *)MK_FP(0xa000, ylookup[i]);
		dest += 0x19;
		CompileMask(src, dest);
	}
	mod23_0499(0, 0x7c, 0x6d, 0xc8);
	g_a0db = (*(unsigned far *)MK_FP(g_a0f3, 2) + 7) >> 3;
	g_a0db = (g_a0db + 3) & 0xfffe;
	size = g_a0db * 0x64;
	for (j = 0; j < 8; j++)
		mod15_071B(&yscale_a0dd[j], (unsigned long)size);
	g_a0f1 = (unsigned)grsegs[4737];
	g_a0f3 = (unsigned)grsegs[4736];
	for (i = 0; i < 0x64; i++)
	{
		tbl[i * 2] = tbl[i * 2 + 1] = i * g_a0db;
		src = (word far *)MK_FP(g_a0f3, ((word far *)MK_FP(g_a0f3, 4))[i * 2]);
		dest = (byte far *)MK_FP(yscale_a0dd[0], tbl[i * 2]);
		CompileMask(src, dest);
	}
	for (j = 1; j < 8; j++)
	{
		s1 = yscale_a0dd[j - 1];
		s2 = yscale_a0dd[j];
		asm	mov	ds,s1
		asm	mov	es,s2
		asm	mov	cx,size
		asm	clc
		asm	xor	si,si
		asm	xor	di,di
	rcrloop:
		asm	lodsb
		asm	rcr	al,1
		asm	stosb
		asm	loop	rcrloop
		asm	mov	ax,ss
		asm	mov	ds,ax
	}
	pal_208[0x10] = g_a5d0;
	pal_208[0x21] = g_a5d0;
	pal_208[0x10] = g_a5d0;
	asm	mov	ax,ds
	asm	mov	es,ax
	asm	mov	dx,offset pal_208
	asm	mov	ax,0x1002
	asm	int	0x10
	for (i = 0; i < 4; i++)
		ExpandSprite(i);
	g_74e6 = g_74ec = 0;
	g_74ea = -1;
	DrawView();
	for (i = 0; i < 4; i++)
		mod15_0990((unsigned *)&dstsegs[i]);
	for (j = 0; j < 8; j++)
		mod15_0990(&yscale_a0dd[j]);
	if (!LastScan)
		ScaleViewUp();
	if (!LastScan)
	{
		DissolveScreen();
		flag = 1;
	}
	mod15_0A5B(&grsegs[4736], 3);
	mod15_0A5B(&grsegs[4737], 3);
	mod22_030D(0);
	mod22_02DD(0x40);
	mod22_0152();
	mod16_0132();
	mod13_14FC();
	if (LastScan)
	{
		if (LastScan == 0x3b)
		{
			mod5_09A5();
			return;
		}
		if (!flag)
		{
			mod16_0132();
			mod13_10F9(0x6d);
			mod22_035C(0, 0, 0x6d);
			mod23_07DE(bufferofs, 0);
			mod14_0EED();
			mod13_14FC();
			if (g_7af4)
			{
				g_7af2 = 5;
				restartgame = 2;
				mod14_08B6();
				mod3_0063();
				return;
			}
		}
		mod20_2580();
		if (restartgame)
		{
			g_7af2 = 5;
			return;
		}
		if (g_a5bd)
			g_7af2 = 6;
	}
}

extern void	mod15_071B(unsigned *p, unsigned long size);

void MakeAndMaskTable(void)
{
	unsigned	mask;		/* bp-2 */
	byte far	*ptr;		/* bp-6:bp-4 */
	register unsigned inner, outer;	/* inner->SI, outer->DI */

	mod15_071B(&g_a0f5, 0x4000L);
	ptr = MK_FP(g_a0f5, 0);
	for (outer = 1; outer < 0x100; outer <<= 1)
		for (mask = 1; mask < 0x100; mask <<= 1)
			for (inner = 0; inner < 0x100; inner++, ptr++)
				if (inner & outer)
					*ptr = mask;
				else
					*ptr = 0;
}

extern void	mod22_0576(int a,int b,int c,int d);
extern void	mod23_0499(unsigned a, unsigned b, int c, int d);

void BuildCompScalers(void)
{
	register int	si;
	int		s;
	unsigned	w;
	unsigned	v;
	unsigned	inc;
	long		A,B,C,sz;
	char far	*p;
	unsigned char	row,sub,bit;
	unsigned	destoff,x,x26,mask,last;

	MakeAndMaskTable();
	sz = 0x2e630L;
	mod15_071B(&g_a5af, sz);
	p = (char far *)MK_FP(g_a5af, 0);
	asm	mov	es,word ptr p+2
	asm	mov	di,word ptr p
	A = 0xa0000L;
	v = 0xb33;
	B = 0;
	for (s = 0xc7; s >= 0; s--)
	{
		asm	push	es
		mod22_0576(0, 0x140, s, 1);
		asm	pop	es
		asm	mov	word ptr p,di
		asm	mov	word ptr p+2,es
		scaler_a28f[s] = (long)p;
		w = (unsigned)((A / 2L) >> 11) << 1;
		leftedge_a0ff[s] = (int)(B >> 11);
		inc = (unsigned)(0xa8000L / (long)w);
		C = 0;
		B += inc;
		x26 = 0xa0 - (w >> 1);
		destoff = ylookup[s] + (x26 >> 3);
		bit = x26 & 7;
		asm	mov	ax,0xd18c
		asm	stosw
		asm	mov	ax,0xd08e
		asm	stosw
		asm	mov	ax,0xc781
		asm	stosw
		asm	mov	ax,destoff
		asm	stosw
		asm	mov	ax,0xc030
		asm	stosw
		last = 0xffff;
		for (si = 0; si < w; si++)
		{
			x = (unsigned)(C >> 11);
			row = x >> 3;
			sub = x & 7;
			mask = ((((7 - sub) << 3) + 7 - bit) << 8);
			if (row != last)
			{
				asm	mov	ax,0x5e8a
				asm	stosw
				asm	mov	al,row
				asm	stosb
				last = row;
			}
			asm	mov	ax,0x870a
			asm	stosw
			asm	mov	ax,mask
			asm	stosw
			bit++;
			if (bit == 8)
			{
				bit = 0;
				asm	mov	ax,0x30aa
				asm	stosw
				asm	mov	al,0xc0
				asm	stosb
			}
			C += inc;
		}
		if (bit)
		{
			asm	mov	al,0xaa
			asm	stosb
		}
		asm	mov	ax,0xd18e
		asm	stosw
		asm	mov	al,0xcb
		asm	stosb
		asm	mov	ax,di
		asm	shr	ax,1
		asm	shr	ax,1
		asm	shr	ax,1
		asm	shr	ax,1
		asm	mov	bx,es
		asm	add	ax,bx
		asm	mov	es,ax
		asm	and	di,0xf
		A -= v;
		asm	push	es
		mod23_0499(ylookup[s] + 0x8000, ylookup[s], 0x28, 1);
		asm	pop	es
		if (LastScan)
			break;
	}
}

void RemapStringToTiles(char *s)
{
	register char	*si;
	char		c;

	for (si = s; *si != 0; si++)
	{
		c = *si;
		if (c >= 'A' && c <= 'Z')
			c += 0xdf;
		else if (c >= 'a' && c <= 'z')
			c += 0xd9;
		else if (c == '.')
			c = 0x54;
		else if (c == ',')
			c = 0x55;
		else if (c == '-')
			c = 0x56;
		else if (c == '"')
			c = 0x57;
		else if (c == ' ')
			c = 0x58;
		else if (c == '!')
			c = 0x59;
		else if (c == '\'')
			c = 0x5a;
		else if (c == '\n')
			;
		else
			c = 0x54;
		*si = c;
	}
}

extern unsigned	g_a5b3, g_a5b5, panadjust;
extern void	mod19_0EB1(char *s);
#include <mem.h>

extern char far ck4_story[];
void BuildStoryPage(void)
{
	char far	*src;		/* bp-4:bp-2 */
	char		c;		/* bp-5 */
	char		buf[0x50];	/* bp-0x56 */
	register char	*si;

	g_a5b5 = 0;
	g_a5b3 = 0x150;
	PrintY = 1;
	bufferofs = 0;
	panadjust = 0;
	src = ck4_story;
	g_a0fd = 0;
	while (*src != 0)
	{
		si = buf;
		do
		{
			c = *src++;
			*si++ = c;
		} while (c != '\n' && c != 0);
		*si = 0;
		RemapStringToTiles(buf);
		mod19_0EB1(buf);
		bufferofs += ylookup[PrintY];
		g_a0fd += PrintY;
		PrintY = 0;
	}
	mod15_071B(&g_a0f7, bufferofs);
	asm	cli
	asm	mov	dx,0x3ce
	asm	mov	ax,0x104
	asm	out	dx,ax
	asm	sti
	movedata(screenseg, 0, g_a0f7, 0, bufferofs);
	bufferofs = 0;
	mod22_0641(0, 0, 0x140, 0xc8, 0);
}

extern unsigned	g_a5c8;
void ScalerDriver(void)
{
	register int	si;
	long		t;
	unsigned	acc;
	int		col;

	tics = TimeCount = lasttimecount = 0;
	asm	cli
	asm	mov	dx,0x3ce
	asm	mov	ax,5
	asm	out	dx,ax
	asm	sti
	asm	cli
	asm	mov	dx,0x3c4
	asm	mov	ax,0x802
	asm	out	dx,ax
	asm	sti
	acc = 0;
	while (g_a0fd + 0x190 >= acc)
	{
		for (si = 0xc7; si >= 0; si--)
		{
			col = acc - leftedge_a0ff[si];
			if (col < 0 || col >= g_a0fd)
				g_a5c8 = 0;
			else
				g_a5c8 = col * 0x2a;
			g_a0f9 = scaler_a28f[si];
			asm	mov	es,[screenseg]
			asm	mov	di,[g_a0a3]
			asm	mov	ds,[g_a0f5]
			asm	push	bp
			asm	mov	bp,ss:[g_a5c8]
			asm	mov	ax,ss:[g_a0f7]
			asm	xor	bh,bh
			asm	cli
			asm	call	dword ptr ss:[g_a0f9]
			asm	sti
			asm	pop	bp
			asm	mov	ax,ss
			asm	mov	ds,ax
		}
		mod23_07DE(g_a0a3, 0);
		g_74e4 ^= 1;
		g_a0a3 = g_74e4 << 15;
		t = TimeCount;
		tics = tics + ((unsigned)t - (unsigned)lasttimecount);
		lasttimecount = t;
		if (tics > 0x14)
			tics = 0x14;
		acc = acc + (tics >> 2);
		tics &= 3;
		if (mod14_0F51() && LastScan != 0x3b)
			LastScan = 0x39;
		if (LastScan)
			break;
	}
}

extern char	colors[];
extern unsigned	g_a5d0, g_a5d2;
extern void	mod22_030D(int a);
extern void	mod22_02DD(int a);
extern void	mod13_1575(void);
extern void	mod13_14FC(void);
extern void	mod4_20B9(int a);
extern void	mod4_2084(void);
extern void	mod16_0132(void);

void PlayEndSequence(void)
{
	colors[0x10] = g_a5d0;
	asm	mov	ax,ds
	asm	mov	es,ax
	asm	mov	dx,offset colors
	asm	mov	ax,0x1002
	asm	int	0x10
	mod22_030D(0);
	mod22_02DD(0x2a);
	mod23_07DE(0, 0);
	g_a0a3 = g_74e4 = 0;
	mod13_1575();
	mod13_10F9(5);
	g_a5d2 = 2;
	BuildStoryPage();
	g_a5d2 = 0;
	mod13_10F9(0x6c);
	bufferofs = 0x8000;
	mod22_035C(0, 0, 0x6c);
	mod13_1575();
	pal_1ee[0x10] = g_a5d0;
	asm	mov	ax,ds
	asm	mov	es,ax
	asm	mov	dx,offset pal_1ee
	asm	mov	ax,0x1002
	asm	int	0x10
	bufferofs = 0;
	BuildCompScalers();
	if (!LastScan)
	{
		mod4_20B9(0xc);
		ScalerDriver();
		mod4_2084();
	}
	mod15_0990(&g_a5af);
	mod15_0990(&g_a0f5);
	mod15_0990(&g_a0f7);
	mod22_030D(0);
	mod22_02DD(0x40);
	mod22_0152();
	mod16_0132();
	mod13_14FC();
	CheckDemoState();
}

extern void	mod23_0499(unsigned a, unsigned b, int c, int d);

void Func5E13(void)
{
	panadjust = 0;
	mod13_10F9(0x6d);
	mod22_035C(0, 0, 0x6d);
	mod23_07DE(displayofs, 0);
	mod23_0499(bufferofs, displayofs, 0x2a, 0xe0);
	mod14_0FA0(0x1a4L, 0);
	mod13_14FC();
	CheckDemoState();
}

extern unsigned	g_7aea, g_a5b1;
extern void	mod15_0ADE(unsigned *p, int a);
extern void	mod14_0D8F(unsigned a, unsigned b);
extern void	mod14_0DAF(void);
extern void	mod3_0593(int a);
extern void	mod22_0982(void);
extern void	mod4_21B8(void);
void Func5F59(void);

void LoadLevelChunk(int level)
{
	unsigned far	*chunk;		/* bp-4:bp-2 = MK_FP(levelChunk[level],0) */

	mod3_0063();
	level += 0x128a;
	mod13_10F9(level);
	chunk = (unsigned far *)MK_FP((unsigned)grsegs[level], 0);
	g_7aea = chunk[0];
	DemoSize = chunk[1];
	mod15_071B(&DemoBuffer, DemoSize);
	mod15_0ADE(&DemoBuffer, 1);
	_fmemcpy((void far *)MK_FP((unsigned)DemoBuffer, 0),
		 (void far *)MK_FP((unsigned)grsegs[level], 4), DemoSize);
	mod15_0990(&grsegs[level]);
	mod14_0D8F((unsigned)DemoBuffer, DemoSize);
	mod3_0593(1);
	if (g_a5b1 != 0)
		Func5F59();
	mod4_21B8();
	mod14_0DAF();
	mod15_0990(&DemoBuffer);
	mod22_0982();
	mod13_14FC();
	CheckDemoState();
}

typedef struct { char name[0x3a]; long score; unsigned count; } HiScore;
extern HiScore	g_highscores[];			/* 0x43c4 */
/* USL_MeasureString (id_us_1 global @0x43bc) comes from ID_US.H (was a g_measure43bc stub) */
extern char	g_str242[];
extern unsigned	g_a5c8, g_a5bb;
extern void	mod16_131B(int a, int b);
extern void	mod22_0AA4(unsigned a, unsigned b, int c);
extern void	mod19_0CED(char *s);
extern void	mod16_1C51(void);
extern void	mod19_11DB(unsigned a, unsigned b, HiScore *p, int c, int d, int e, int f);
extern char	*ltoa(long v, char *s, int radix);
#include <string.h>

void Func5F59(void)
{
	unsigned	i;
	int		j, w, h;
	unsigned	saved;
	char		buf[0x10];
	register char	*si;
	register HiScore *di;

	mod16_131B(0, 0);
	saved = bufferofs;
	bufferofs = g_a5c8;
	for (i = 0, di = g_highscores; i < 8; i++, di++)
	{
		PrintY = (i << 4) + 0x33;
		PrintX = 0x18;
		mod19_0CED(di->name);
		PrintX = 0x98;
		for (j = 0; j < di->count; j++)
		{
			mod22_0AA4(PrintX, PrintY + 1, 0x47);
			PrintX += 8;
		}
		ltoa(di->score, buf, 10);
		for (si = buf; *si != 0; si++)
			*si += 0x51;
		(*USL_MeasureString)((char far *)buf, &w, &h);
		PrintX = 0x128 - w;
		mod19_0CED(buf);
	}
	fontcolor = 0xf;
	bufferofs = saved;
}

void InsertHighScore(long score, unsigned count)
{
	HiScore	newentry;
	unsigned	i, j;
	int	insertpos;

	strcpy(newentry.name, g_str242);
	newentry.score = score;
	newentry.count = count;
	for (i = 0, insertpos = -1; i < 8; i++)
	{
		if (g_highscores[i].score < newentry.score
		 || (g_highscores[i].score == newentry.score
		     && g_highscores[i].count < newentry.count))
		{
			for (j = 8; j > i; j--)
				g_highscores[j] = g_highscores[j - 1];
			g_highscores[i] = newentry;
			insertpos = i;
			g_a5bb = 1;
			break;
		}
	}
	if (insertpos != -1)
	{
		g_a5b1 = 1;
		g_7aea = 0x13;
		mod3_0593(1);
		Func5F59();
		mod16_1C51();
		mod16_1C51();
		PrintY = (i << 4) + 0x33;
		PrintX = 0x18;
		mod19_11DB(PrintX, PrintY, &g_highscores[insertpos], 0, 1, 0x39, 0x70);
		g_a5b1 = 0;
	}
}

void LoadWorldMap(void)
{
	g_a5b1 = 1;
	mod14_08B6();
	LoadLevelChunk(4);
	g_a5b1 = 0;
}
