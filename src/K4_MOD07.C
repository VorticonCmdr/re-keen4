// K4_MOD07.C - Keen 4 game module 7 (actor behaviors). Reconstructed
// from the image (no source sibling). Stage 4.
#include "ID_HEADS.H"
#pragma hdrstop

//===========================================================================
// Object record (only the fields this module touches are named).
struct obj;

// Class definition record; obj->f1c points here (near ptr into DGROUP).
typedef struct objtype {
	char		cpad[0xc];		/* 0x00-0x0b */
	int		t0c;			/* 0x0c */
	char		cpad2[0x6];		/* 0x0e-0x13 */
	void		(far *contact)(struct obj *, struct obj *);	/* 0x14 */
	void		(far *think)(struct obj *);			/* 0x18 */
	int		t1c;						/* 0x1c */
} objtype;

typedef struct obj {
	int		f0;		/* 0x00 */
	int		f2;		/* 0x02 obclass */
	int		f4;		/* 0x04 */
	int		f6;		/* 0x06 */
	int		f8;		/* 0x08 */
	unsigned	fa;		/* 0x0a x (<<8 fixed) */
	unsigned	fc;		/* 0x0c y (<<8 fixed) */
	int		fe;		/* 0x0e */
	int		f10;		/* 0x10 */
	int		f12;		/* 0x12 */
	int		f14;		/* 0x14 */
	int		f16;		/* 0x16 */
	int		f18;		/* 0x18 */
	int		f1a;		/* 0x1a */
	objtype		*f1c;		/* 0x1c class def (near ptr) */
	int		f1e;		/* 0x1e current anim frame */
	int		f20;		/* 0x20 */
	unsigned	f22;		/* 0x22 */
	unsigned	f24;		/* 0x24 */
	unsigned	f26;		/* 0x26 */
	unsigned	f28;		/* 0x28 */
	unsigned	f2a;		/* 0x2a */
	unsigned	f2c;		/* 0x2c */
	unsigned	f2e;		/* 0x2e */
	unsigned	f30;		/* 0x30 */
	unsigned	f32;		/* 0x32 */
	int		f34;		/* 0x34 */
	int		f36;		/* 0x36 */
	int		f38;		/* 0x38 */
	int		f3a;		/* 0x3a */
	int		f3c;		/* 0x3c */
	int		f3e;		/* 0x3e */
	int		f40;		/* 0x40 */
	int		f42;		/* 0x42 */
	int		f44;		/* 0x44 */
	int		f46;		/* 0x46 */
	struct obj	*next;		/* 0x48 */
	struct obj	*prev;		/* 0x4a */
} obj;					/* size 0x4c */

extern obj	*g_a85a;		// @0xa85a new object (set by GetNewObj)
extern obj	*g_a858;		// @0xa858 object list head

extern int	GetNewObj(int usedummy);	// mod4:1E03 (@08F53)
extern void	mod6_118C(obj *ob,int a);	// mod6:118C (set think/behavior)
extern int	mod21_0038(void);		// mod21:0038 (random/timer)
extern void	mod16_1629(int *p,unsigned x,unsigned y,int a,int b,int c);	// mod16:1629
extern void	mod6_120A(obj *ob,int a);	// mod6:120A
extern void	mod18_09E5(int sound);		// mod18:09E5 (SD_PlaySound)
extern unsigned	g_a5ce;				// [0xa5ce] tics
extern unsigned	g_a86b;				// [0xa86b] map tile-ptr segment
extern unsigned	g_a86d;				// [0xa86d] map tile-ptr segment (plane 2)
extern unsigned	g_a866;				// [0xa866] map width (tiles)
extern unsigned	g_a864;				// [0xa864] map height (tiles)
extern void	mod1_0223(char *msg);		// mod1:0223 (error/quit message)
extern unsigned	g_c923;				// [0xc923] map plane segment
extern unsigned	g_c9a7[];			// [0xc9a7] row-offset table
extern void	mod4_1E7D(obj *ob);		// mod4:1E7D
extern void	mod4_1E03(int a);		// mod4:1E03
extern void	mod4_1897(obj *ob);		// mod4:1897
extern void	mod8_0D45(obj *ob);		// mod8:0D45
extern void	mod8_0C78(unsigned x,unsigned y,int frame);	// mod8:0C78 (draw sprite)
extern void	mod16_0F13(void far *p,int a,int b,int c,int d,int e);	// mod16:0F13
extern int	g_13be[];			// DGROUP @0x13be per-direction speed table
extern int	g_13d0[];			// DGROUP @0x13d0 per-direction x-velocity table
extern int	g_13dc[];			// DGROUP @0x13dc council-sound table
extern int	g_13d4[];			// DGROUP @0x13d4
extern int	g_13f4[];			// DGROUP @0x13f4 council-state table
extern int	g_140c[];			// DGROUP @0x140c council-frame table
extern int	g_7ae2[];			// [0x7ae2] per-council found-flags
extern int	g_7ada;				// [0x7ada]
extern int	g_7aec;				// [0x7aec]
extern void	mod4_1EE4(int a);		// mod4:1EE4
extern void	mod9_07DB(void);		// mod9:07DB
extern void	mod9_0647(void);		// mod9:0647
extern void	mod6_0B49(obj *o);		// mod6:0B49
extern void	mod6_06A5(obj *o);		// mod6:06A5 RemoveObj
extern int	g_7b60;				// [0x7b60]
extern void	mod6_0D33(obj *a,obj *b);	// mod6:0D33
extern void	mod6_0DA0(obj *a,obj *b,int c);	// mod6:0DA0
extern char	g_1424[];			// DGROUP data @0x1424
extern void	mod7_13E9(void);		// mod7:13E9
extern int	g_c9a3;				// [0xc9a3]
extern void	mod6_149F(obj *ob,int a,int b);	// mod6:149F
extern void	mod6_1517(obj *ob,int a,int b);	// mod6:1517
extern int	g_7af2;				// [0x7af2]
extern int	g_7ade;				// [0x7ade]
extern void	mod9_0AE4(void);		// mod9:0AE4
extern void	mod16_0D44(void);		// mod16:0D44
extern void	mod10_0212(int a,int b);	// mod10:0212
extern int	g_7adc;				// [0x7adc]
extern int	g_c9a5;				// [0xc9a5]
extern void	mod6_1701(obj *ob);		// mod6:1701
extern int	g_c6ab;				// [0xc6ab]
extern int	g_c6ad;				// [0xc6ad]
extern int	g_cb37;				// [0xcb37]
extern int	g_a85c;				// [0xa85c]
extern int	g_a86f;				// [0xa86f] map level number
extern int	g_7aee;				// [0x7aee] demo/record mode flag
extern void	mod6_1315(obj *ob);		// mod6:1315
extern void	mod6_1394(obj *ob);		// mod6:1394
extern void	mod6_158F(obj *ob);		// mod6:158F
extern void	mod6_1695(obj *a,obj *b,int c);	// mod6:1695
extern void	mod6_13FE(obj *ob,int a,int b);	// mod6:13FE
extern int	mod6_1260(obj *ob);		// mod6:1260
extern void	mod6_1296(obj *ob);		// mod6:1296
extern int	g_a5ca;				// [0xa5ca] (low word, int view)
extern long	g_time;				// [0xa5ca] 32-bit tic counter
extern long	g_cb39;				// [0xcb39] 32-bit stuck-timer
extern int	g_a852;				// [0xa852] pole/ride tile value
extern int	g_c63f;				// [0xc63f]
extern int	g_c653;				// [0xc653]
extern int	g_a850;				// [0xa850] rescued flag
extern int	g_c641;				// [0xc641] latch
extern int	g_c643;				// [0xc643] event
extern int	g_c645;				// [0xc645] latch
extern int	g_c647;				// [0xc647] event
extern int	g_c649;				// [0xc649] latch
extern int	g_c64b;				// [0xc64b] event
extern int	g_cb3d;				// [0xcb3d]
extern int	g_a854;				// [0xa854] game mode
extern int	g_7af4;				// [0x7af4]
extern void	mod14_08B6(void);		// mod14:08B6
extern int	g_cb37;				// [0xcb37]
extern void	Func0C39C(obj *o);		// @0C39C RESCUED
extern obj	*g_7af0;			// [0x7af0]
extern void	mod16_183E(int *h);		// mod16:183E free masked sprite
int		abs(int v);

//===========================================================================

//===========================================================================
// @10D58 - spawn object (class 0x26de), random initial facing.
//===========================================================================

//===========================================================================
// @0BD7E - spawn the player object (class 0x98c) at a tile, with facing.
//===========================================================================
void Func0BD7E(int x, int y, int facing)
{
	g_a858->f0 = 2;
	g_a858->f2 = 2;
	g_a858->f20 = 1;
	g_a858->fa = x << 8;
	g_a858->fc = (y << 8) + 0xff0f;
	g_a858->fe = facing;
	g_a858->f10 = 1;
	mod6_118C(g_a858, 0x98c);
}

//===========================================================================
// @0BDC2 - try to grab a pole/climbable the player overlaps: if enough time
//          has passed and the aligned tile has the climb property, snap on.
//===========================================================================
void Func0CD8C(obj *o);		/* forward: @0CD8C (same-segment) */

int Func0BDC2(obj *o)
{
	unsigned far	*fp;

	if (g_time < g_cb39)
		g_cb39 = 0;
	else if (g_time - g_cb39 < 0x13)
		return 0;
	if (g_a852 == -1)
		fp = (unsigned far *)MK_FP(g_a86b, (g_c9a7[(o->f24 + 0x60) >> 8] >> 1) << 1);
	else
		fp = (unsigned far *)MK_FP(g_a86b, (g_c9a7[o->f32 + 1] >> 1) << 1);
	fp += o->f34;
	if ((((unsigned char far *)MK_FP(g_c923, 0))[0x44a6 + *fp] & 0x7f) == 1)
	{
		o->fa = ((o->f34 - 1) << 8) + 0x80;
		g_c9a5 = 0;
		g_c9a3 = g_a852 << 5;
		o->f6 = 0;
		o->f1c = (objtype *)0xef0;
		return 1;
	}
	return 0;
}

//===========================================================================
// @0BEA7 - react to the tile under the player's hand column: climb a pole
//          (prop 5/6/0xf) or mount a platform edge (prop 2/0x20), aligning
//          to the tile and switching to the matching state.
//===========================================================================
int Func0BEA7(obj *o)
{
	int	prop;
	int	prop2;
	unsigned	d;

	prop = ((unsigned char far *)MK_FP(g_c923, 0))[0x44a6 +
		((unsigned far *)MK_FP(g_a86b, (g_c9a7[o->f2e] >> 1) << 1))[o->f34]];
	if (prop == 5 || prop == 6 || prop == 0xf)
	{
		d = ((unsigned)o->f34 << 8) - 0x40;
		if (o->fa != d)
		{
			o->f3e = d;
			o->f1c = (objtype *)0xe3c;
		}
		else
			o->f1c = (objtype *)0xde2;
		g_c63f = 1;
		return 1;
	}
	if (prop == 2 || prop == 0x20)
	{
		d = ((unsigned)o->f34 << 8) + 0x60;
		prop2 = ((unsigned char far *)MK_FP(g_c923, 0))[0x44a6 +
			(((unsigned far *)MK_FP(g_a86b, (g_c9a7[o->f2e] >> 1) << 1)) - 1)[o->f34]];
		if (prop2 == 2 || prop2 == 0x20)
			d -= 0x100;
		if (o->fa != d)
		{
			o->f3e = d;
			o->f1c = (objtype *)0xe3c;
		}
		else
		{
			g_c653 = 0x6e;
			o->f1c = (objtype *)0xe5a;
			o->f20 = 0;
		}
		g_c63f = 1;
		return 1;
	}
	return 0;
}

//===========================================================================
// @0BFA4 / @0BFBC - play sound 0 / 1 then advance (dead o++).
//===========================================================================
void Func0BFA4(obj *o)
{
	mod18_09E5(0);
	o++;
}

void Func0BFBC(obj *o)
{
	mod18_09E5(1);
	o++;
}

//===========================================================================
// @0BFD5 - player master think: handle rescue, scripted events (c643/c64b/
//          c647 edges) and, on the world map / level entry (a852 -1 or 1),
//          run the pole-grab and tile-property checks.
//===========================================================================
void Func0BFD5(obj *o)
{
	if (g_a850 != 0)
	{
		o->f1c = (objtype *)0x1094;
		Func0C39C(o);
		g_c9a5 = o->fe * o->f1c->t0c * (int)g_a5ce / 4;
		return;
	}
	if (g_c643 != 0 && g_c641 == 0)
	{
		g_c641 = 1;
		if (g_a852 == -1)
			o->f1c = (objtype *)0xda6;
		else
			o->f1c = (objtype *)0xd6a;
		return;
	}
	if (g_c64b != 0 && g_c649 == 0)
	{
		g_c649 = 1;
		mod18_09E5(2);
		o->f16 = 0;
		o->f18 = 0xffd8;
		g_c9a3 = 0;
		g_cb3d = 0x12;
		o->f1c = (objtype *)0x1166;
		return;
	}
	if (g_c647 != 0 && g_c645 == 0)
	{
		g_c645 = 1;
		mod18_09E5(2);
		o->f1c = (objtype *)0x110c;
		o->f16 = 0;
		o->f18 = 0xffd0;
		g_c9a3 = 0;
		g_cb3d = 0x18;
		return;
	}
	switch (g_a852)
	{
	case -1:
		if (!Func0BDC2(o) && (g_c63f != 0 || !Func0BEA7(o)))
			o->f1c = (objtype *)0xc02;
		break;
	case 1:
		if (!Func0BDC2(o))
			o->f1c = (objtype *)0xc3e;
		break;
	}
}

//===========================================================================
// @0C105 - the "fall through the floor" / exit animation: in game mode 8 with
//          no pending event, advance a staged counter (f3e) through three
//          timed phases, swapping the sprite each phase; otherwise hand off to
//          the master think.
//===========================================================================
void Func0C105(obj *o)
{
	if (g_a854 != 8 || g_c64b != 0 || g_c647 != 0 || g_c643 != 0)
	{
		o->f3e = o->f40 = 0;
		o->f1c = (objtype *)0x98c;
		Func0BFD5(o);
		return;
	}
	if ((o->f36 & 0xfff8) != 0x18)
		o->f3e += g_a5ce;
	switch (o->f40)
	{
	case 0:
		if (o->f3e > 0xc8)
		{
			o->f40++;
			o->f1c = (objtype *)0x9aa;
			o->f3e = 0;
		}
		break;
	case 1:
		if (o->f3e > 0x12c)
		{
			o->f40++;
			o->f3e = 0;
			if (g_cb37 == 1)
			{
				g_cb37 = 2;
				o->f1c = (objtype *)0xa7c;
			}
			else
				o->f1c = (objtype *)0x9c8;
		}
		break;
	case 2:
		if (o->f3e > 0x2bc)
		{
			o->f40++;
			o->f1c = (objtype *)0xad6;
			o->f3e = 0;
		}
		break;
	}
}

//===========================================================================
// @0C1CC - world-map walk-off handler: fire the level load, and if not already
//          in the normal play mode, reset and switch to the walk sprite.
//===========================================================================
void Func0C1CC(obj *o)
{
	if (g_7af4 != 0)
	{
		g_7af2 = 8;
		mod14_08B6();
	}
	if (g_a854 != 8 || g_c64b != 0 || g_c647 != 0)
	{
		o->f3e = o->f40 = 0;
		o->f1c = (objtype *)0xba8;
	}
}

//===========================================================================
// @0C20A - unless a quiet world-map idle state holds, run the master think.
//===========================================================================
void Func0C20A(obj *o)
{
	if (g_a852 == -1 && g_a850 == 0
		&& (g_c64b == 0 || g_c649 != 0)
		&& (g_c647 == 0 || g_c645 != 0)
		&& g_c643 == 0)
		return;
	o->f1c = (objtype *)0x98c;
	Func0BFD5(o);
}

//===========================================================================
// @0C252 - level-entry warp: when the entry event latches, verify the three
//          tile columns under the door are walkable, then drop the player into
//          the level at the computed offset; otherwise set the exit sprite.
//===========================================================================
void Func0C252(obj *o)
{
	/*
	 * WIP: image keeps object->SI and the far-read tile->DI, but the tile is
	 * read 6x here so bcc ranks it into SI ahead of the param (the inverse of
	 * @0CC43/@0C5B2, where the far-read-si-di-order idiom works because the
	 * tile is read once).  The image also spills f32 to a [bp-6] temp before
	 * the far-ptr build (xor dx,dx form).  Logic verified; residual is the
	 * SI/DI swap + far-ptr evaluation order (not yet controllable in C).
	 */
	unsigned	tile;
	unsigned far	*fp;
	int		t;

	if (g_c64b != 0 && g_c649 == 0 && (o->f36 & 7) == 1)
	{
		g_c649 = 1;
		fp = (unsigned far *)MK_FP(g_a86b, 0) + (g_c9a7[o->f32] >> 1) + o->f34;
		tile = *fp;
		if (((unsigned char far *)MK_FP(g_c923, 0))[tile + 0x2dde] == 0
			&& ((unsigned char far *)MK_FP(g_c923, 0))[tile + 0x1716] == 0
			&& ((unsigned char far *)MK_FP(g_c923, 0))[tile + 0x227a] == 0)
		{
			fp += g_a866;
			tile = *fp;
			if (((unsigned char far *)MK_FP(g_c923, 0))[tile + 0x2dde] == 0
				&& ((unsigned char far *)MK_FP(g_c923, 0))[tile + 0x1716] == 0
				&& ((unsigned char far *)MK_FP(g_c923, 0))[tile + 0x227a] == 0)
			{
				t = (g_a5ce >= 4 ? g_a5ce : 4) << 4;
				if (g_7af0 != 0)
					t += g_7af0->f14;
				o->f28 += t;
				g_7af0 = 0;
				o->fc += t;
				g_c9a3 = g_c9a5 = 0;
				o->f1c = (objtype *)0x11a2;
				o->f18 = o->f16 = 0;
				mod18_09E5(0x14);
			}
		}
		return;
	}
	if (g_a852 == 1 && g_a850 == 0
		&& (g_c64b == 0 || g_c649 != 0)
		&& (g_c647 == 0 || g_c645 != 0))
		o->f1c = (objtype *)0xc98;
}

//===========================================================================
// @0C39C - player master controller: run the think handler, honour the pause
//          state, service the keygem/switch events, apply per-frame velocity,
//          and fire the walk/jump sound triggers by animation state.
//===========================================================================
void Func0C39C(obj *o)
{
	int		lv;

	if (g_a850 == 0)
	{
		o->f1c = (objtype *)0x98c;
		Func0BFD5(o);
		return;
	}
	o->fe = g_a850;
	switch (g_a852)
	{
	case -1:
		if (!(Func0BDC2(o) || g_c63f != 0 || Func0BEA7(o)))
			break;
		return;
	case 1:
		if (!Func0BDC2(o))
			break;
		return;
	}
	if (g_c643 != 0 && g_c641 == 0)
	{
		g_c641 = 1;
		if (g_a852 == -1)
			o->f1c = (objtype *)0xda6;
		else
			o->f1c = (objtype *)0xd6a;
		return;
	}
	if (g_c64b != 0 && g_c649 == 0)
	{
		g_c649 = 1;
		mod18_09E5(2);
		o->f16 = o->fe << 4;
		o->f18 = 0xffd8;
		g_c9a5 = g_c9a3 = 0;
		g_cb3d = 0x12;
		o->f1c = (objtype *)0x1166;
	}
	if (g_c647 != 0 && g_c645 == 0)
	{
		g_c645 = 1;
		o->f1c = (objtype *)0x110c;
		mod18_09E5(2);
		o->f16 = o->fe << 4;
		o->f18 = 0xffd0;
		g_c9a5 = 0;
		g_cb3d = 0x18;
		return;
	}
	lv = g_13be[o->f36 & 7] * (int)g_a5ce;
	g_c9a5 += lv;
	if (o->f1c == (objtype *)0x1094 && o->f42 == 0)
	{
		mod18_09E5(0);
		o->f42 = 1;
		return;
	}
	if (o->f1c == (objtype *)0x10d0 && o->f42 == 0)
	{
		mod18_09E5(1);
		o->f42 = 1;
		return;
	}
	if (o->f1c == (objtype *)0x10b2 || o->f1c == (objtype *)0x10ee)
		o->f42 = 0;
}

//===========================================================================
// @0C548 - ease g_c9a5 toward the target delta (o->f3e - o->fa) by one step of
//          (g_a5ce << 4); on arrival zero f3e, react to the tile, set the
//          default sprite.
//===========================================================================
void Func0C548(obj *o)
{
	int		di;

	di = o->f3e - o->fa;
	if (di < 0)
	{
		g_c9a5 -= g_a5ce << 4;
		if (g_c9a5 > di)
			return;
	}
	else if (di > 0)
	{
		g_c9a5 += g_a5ce << 4;
		if (g_c9a5 < di)
			return;
	}
	g_c9a5 = di;
	o->f3e = 0;
	if (Func0BEA7(o))
		return;
	o->f1c = (objtype *)0x98c;
}

//===========================================================================
// @0C5B2 - load the tile's info word under the object's tile cell: set the
//          clipped x/y from the high/low bytes, mark on-screen, run the
//          contact handler (mod6:120A) then the think reset (mod4:1897).
//===========================================================================
void Func0C5B2(obj *o)
{
	register obj	*si = o;
	unsigned far	*fp;
	register unsigned di;

	fp = (unsigned far *)MK_FP(g_a86d, (g_c9a7[si->f32] >> 1) << 1) + si->f2c;
	di = *fp;
	si->fc = ((di & 0xff) << 8) - 0x100 + 0xf;
	si->fa = (di >> 8) << 8;
	si->f20 = 1;
	si->f6 = 0;
	mod6_120A(si, si->f1c->t1c);
	si->f6 = 1;
	mod4_1897(si);
}

//===========================================================================
// @0C629 - draw the object's current map cell: blit the foreground tile, play
//          a sound, and either (prop2==0xf) re-blit the masked overlay column
//          by column across the sprite's span, or XOR the info-plane cell.
//===========================================================================
void Func0C629(obj *o)
{
	unsigned	prop2;
	unsigned	tile;
	int		chunk;
	unsigned	info;
	unsigned	hi;
	unsigned	lo;
	unsigned	idx;
	unsigned far	*fp;
	int		inner;
	char		pb;
	int		di;
	int		si;

	idx = (g_c9a7[o->f2e] >> 1) + o->f34;
	tile = *(unsigned far *)MK_FP(g_a86b, idx << 1);
	chunk = tile + ((signed char far *)MK_FP(g_c923, 0))[tile + 0x3942];
	info = *(unsigned far *)MK_FP(g_a86d, idx << 1);
	hi = info >> 8;
	lo = info & 0xff;
	prop2 = ((unsigned char far *)MK_FP(g_c923, 0))[tile + 0x44a6];
	mod16_0F13((void far *)&chunk, 1, o->f34, o->f2e, 1, 1);
	mod18_09E5(0x15);
	if (prop2 == 0xf)
	{
		for (di = lo; di < lo + 2; di++)
		{
			fp = (unsigned far *)MK_FP(g_a86b, (g_c9a7[di] >> 1) << 1)
				+ hi - (di != lo ? 1 : 0);
			for (si = hi - (di != lo ? 1 : 0); si < g_a866; si++)
			{
				inner = *fp;
				fp++;
				/* WIP: es/bx order fixed via index-first MK_FP; residual is
				   the signed-char test -- image promotes (cbw; or ax,ax) where
				   bcc byte-tests (or al,al).  Same byte-test variance as @0CE50;
				   not controllable in C.  89 diffs (was 94). */
				if ((pb = *(signed char far *)MK_FP(g_c923, inner + 0x3942)) == 0)
					break;
				inner += pb;
				mod16_0F13((void far *)&inner, 1, si, di, 1, 1);
			}
		}
	}
	else
	{
		fp = (unsigned far *)MK_FP(g_a86d, 0) + (g_c9a7[lo] >> 1) + hi;
		*fp ^= 0x1f;
	}
}

//===========================================================================
// @0C7A4 - place the keyholder's companion object: draw tile+0x12 at the
//          keyholder cell, spawn a new object there, validate the cell is
//          inside the map (warn "bad spot" if not), then scan downward
//          counting matching tiles to size f3e, and start behavior 0x17ec.
//===========================================================================
void Func0C7A4(obj *o)
{
	int		chunk;
	unsigned	info, hi, lo, idx;
	unsigned far	*fp;
	unsigned	first;
	int		di;

	idx = (g_c9a7[o->f32] >> 1) + o->f34;
	chunk = *(unsigned far *)MK_FP(g_a86b, idx << 1) + 0x12;
	info = *(unsigned far *)MK_FP(g_a86d, idx << 1);
	hi = info >> 8;
	lo = info & 0xff;
	mod16_0F13((void far *)&chunk, 1, o->f34, o->f32, 1, 1);
	mod18_09E5(0x12);
	GetNewObj(0);
	g_a85a->fa = hi;
	g_a85a->fc = lo;
	if (hi > g_a866 || hi < 2 || lo > g_a864 || lo < 2)
		mod1_0223("Keyholder points to a bad spot!");
	fp = (unsigned far *)MK_FP(g_a86b, (g_c9a7[lo] >> 1) << 1) + hi;
	first = *fp;
	di = 1;
	fp += g_a866;
	while (*fp == first)
	{
		di++;
		fp += g_a866;
	}
	g_a85a->f3e = di;
	g_a85a->f2 = 2;
	g_a85a->f6 = 0;
	g_a85a->f0 = 1;
	mod6_118C(g_a85a, 0x17ec);
}

//===========================================================================
// @0C8CB - ride/pole physics tick: advance the scripted y-move over g_cb3d
//          tics (g_c9a3), drive the ride animation, apply the rescued-Keen
//          direction, then fire the one-shot keycard / exit-door events.
//===========================================================================
void Func0C8CB(obj *o)
{
	if (g_c6ad != 0 && g_c64b != 0)
	{
		o->f18 = 0xffd8;
		g_cb3d = 0x12;
		g_c649 = 1;
	}
	if (g_cb3d != 0)
	{
		if (g_cb3d <= g_a5ce)
		{
			g_c9a3 = o->f18 * g_cb3d;
			g_cb3d = 0;
		}
		else
		{
			g_c9a3 = o->f18 * (int)g_a5ce;
			if (g_c6ad == 0)
				g_cb3d -= g_a5ce;
		}
		if (g_c64b == 0)
			g_cb3d = 0;
		if (g_cb3d == 0 && o->f1c->t1c != 0)
			o->f1c = (objtype *)o->f1c->t1c;
	}
	else
	{
		if (g_7aee == 1)
			mod6_1315(o);
		else
			mod6_1296(o);
		if (o->f18 > 0 && o->f1c != (objtype *)0x11a2 && o->f1c != (objtype *)0x11c0)
			o->f1c = (objtype *)o->f1c->t1c;
	}
	if (g_a850 != 0)
	{
		o->fe = g_a850;
		mod6_13FE(o, g_a850 << 1, 0x18);
	}
	else
		mod6_158F(o);
	if (o->f3a == 0x11)
		o->f16 = g_c9a5 = 0;
	if (g_c643 != 0 && g_c641 == 0)
	{
		g_c641 = 1;
		switch (g_a852)
		{
		case -1:
			o->f1c = (objtype *)0x1238;
			return;
		case 0:
			o->f1c = (objtype *)0x11de;
			return;
		case 1:
			o->f1c = (objtype *)0x1292;
			return;
		}
	}
	if (g_c647 != 0 && g_c645 == 0)
	{
		g_c645 = 1;
		o->f1c = (objtype *)0x112a;
		g_cb3d = 0;
		return;
	}
	if (g_a852 == -1)
		Func0BDC2(o);
}

//===========================================================================
// @0CA39 - start the pole-dismount hop: set upward velocity, scripted rise
//          over 0x18 tics, play the jump sound.
//===========================================================================
void Func0CA39(obj *o)
{
	o->f18 = 0xffd0;
	g_c9a3 = o->f18 * 6;
	g_cb3d = 0x18;
	mod18_09E5(7);
}

//===========================================================================
// @0CA65 - horizontal ride/pole tick: drive the ride animation, advance the
//          x-scroll accumulator g_c9a5 by f16*tics, set facing, then fire the
//          one-shot keycard / exit-door events.
//===========================================================================
void Func0CA65(obj *o)
{
	if (g_cb3d != 0)
	{
		if (g_c64b != 0 || g_cb3d <= 9)
			mod6_1394(o);
		else
			mod6_1296(o);
		if (g_cb3d <= g_a5ce)
			g_cb3d = 0;
		else
			g_cb3d -= g_a5ce;
		if (g_cb3d == 0 && o->f1c->t1c != 0)
			o->f1c = (objtype *)o->f1c->t1c;
	}
	else
	{
		if (g_7aee == 1)
			mod6_1315(o);
		else
			mod6_1296(o);
	}
	if (g_a850 != 0)
	{
		if (o->f16 == 0)
			o->fe = g_a850;
		mod6_13FE(o, g_a850, 0x18);
	}
	else
	{
		g_c9a5 = g_c9a5 + o->f16 * (int)g_a5ce;
		if (o->f16 > 0)
			o->fe = 1;
		else if (o->f16 < 0)
			o->fe = 0xffff;
	}
	if (o->f3a == 0x11)
		o->f16 = g_c9a5 = 0;
	if (g_c643 != 0 && g_c641 == 0)
	{
		g_c641 = 1;
		switch (g_a852)
		{
		case -1:
			o->f1c = (objtype *)0x1238;
			return;
		case 0:
			o->f1c = (objtype *)0x11de;
			return;
		case 1:
			o->f1c = (objtype *)0x1292;
			return;
		}
	}
	if (g_c647 != 0 && g_c645 == 0)
	{
		g_c645 = 1;
		o->f1c = (objtype *)0x11a2;
	}
}

//===========================================================================
// @0CB9D - keycard/gem pickup: set facing, fire the one-shot card-spin
//          (switch g_a852) and the one-shot jump-and-grab event (set x/y
//          velocity, start the grab animation, stamp the stuck-timer).
//===========================================================================
void Func0CB9D(obj *o)
{
	if (g_a850 != 0)
		o->fe = g_a850;
	if (g_c643 != 0 && g_c641 == 0)
	{
		g_c641 = 1;
		switch (g_a852)
		{
		case -1:
			o->f1c = (objtype *)0x101c;
			break;
		case 0:
			o->f1c = (objtype *)0xfe0;
			break;
		case 1:
			o->f1c = (objtype *)0x1058;
			break;
		}
	}
	if (g_c64b != 0 && g_c649 == 0)
	{
		g_c649 = 1;
		mod18_09E5(2);
		o->f16 = g_13d0[g_a850];
		o->f18 = 0xffec;
		o->f6 = 1;
		g_cb3d = 0xa;
		o->f1c = (objtype *)0x1166;
		o->f10 = 1;
		g_cb39 = g_time;
	}
}

//===========================================================================
// @0CC43 - gem-grab dispatch: card-direction states (g_a852 -1/1), else if a
//          rescued Keen stands on a solid tile just right of the object, stop
//          and play the land, otherwise continue the pickup (Func0CB9D).
//===========================================================================
void Func0CC43(obj *o)
{
	register obj	*si = o;	/* first reg local -> SI */
	unsigned far	*fp;
	register unsigned di;		/* second reg local -> DI (tile) */

	switch (g_a852)
	{
	case -1:
		si->f1c = (objtype *)0xf0e;
		si->f10 = 0xffff;
		return;
	case 1:
		si->f1c = (objtype *)0xf68;
		si->f10 = 1;
		Func0CD8C(si);
		return;
	}
	if (g_a850 != 0)
	{
		fp = (unsigned far *)MK_FP(g_a86b,
			((g_c9a7[si->f32 + 1] >> 1) + si->f34) << 1);
		di = *fp;
		if (((unsigned char far *)MK_FP(g_c923, 0))[di + 0xbb2] != 0)
		{
			si->f16 = 0;
			si->f18 = 0;
			si->f6 = 1;
			g_cb3d = 0;
			si->f1c = (objtype *)0x11a2;
			si->f10 = 1;
			mod18_09E5(0x14);
			return;
		}
	}
	Func0CB9D(si);
}

//===========================================================================
// @0CCF9 - gem-grab tile gate: if the tile under the object is not the grab
//          marker (prop&0x7f != 1) reset and resume pickup; otherwise branch
//          on the card direction and resume pickup.
//===========================================================================
void Func0CCF9(obj *o)
{
	unsigned far	*fp;

	fp = (unsigned far *)MK_FP(g_a86b, (g_c9a7[o->f2e] >> 1) << 1) + o->f34;
	if ((((unsigned char far *)MK_FP(g_c923, 0))[*fp + 0x44a6] & 0x7f) != 1)
	{
		g_c9a3 = 0;
		o->f1c = (objtype *)0xef0;
		Func0CB9D(o);
		return;
	}
	switch (g_a852)
	{
	case 0:
		o->f1c = (objtype *)0xef0;
		o->f10 = 0;
		break;
	case 1:
		o->f1c = (objtype *)0xf68;
		o->f10 = 1;
		Func0CD8C(o);
		break;
	}
	Func0CB9D(o);
}

//===========================================================================
// @0CD8C - climb one rung up the gem post: if the tile above is still post
//          (prop&0x7f==1) branch on card direction, otherwise finish at the
//          top (land anim, x-velocity from g_13d0, step the row up).
//===========================================================================
void Func0CD8C(obj *o)
{
	unsigned far	*fp;
	unsigned	row;

	row = (o->f28 - 0x40) >> 8;
	fp = (unsigned far *)MK_FP(g_a86b, (g_c9a7[row] >> 1) << 1) + o->f34;
	if ((((unsigned char far *)MK_FP(g_c923, 0))[*fp + 0x44a6] & 0x7f) != 1)
	{
		mod18_09E5(0x14);
		o->f1c = (objtype *)0x11a2;
		g_cb3d = 0;
		o->f16 = g_13d0[g_a850];
		o->f18 = 0;
		o->f6 = 1;
		o->f32--;
		return;
	}
	switch (g_a852)
	{
	case -1:
		o->f1c = (objtype *)0xf0e;
		o->f10 = 0xffff;
		break;
	case 0:
		o->f1c = (objtype *)0xef0;
		o->f10 = 0;
		break;
	}
	Func0CB9D(o);
}

//===========================================================================
// @0CE41 - grab complete: mark the object active (f6=1).
//===========================================================================
void Func0CE41(obj *o)
{
	o->f6 = 1;
}

//===========================================================================
// @0CE50 - gem-post top check: when aligned with the rescued Keen, read the
//          tile ahead (facing-dependent column) and either lock movement
//          (f20=3) if solid, or hand off; otherwise set the catch pose.
//===========================================================================
void Func0CE50(obj *o)
{
	unsigned	tile;

	if (g_a852 == -1 || o->fe == g_a850)
	{
		o->f1c = (objtype *)0x1328;
		if (o->fe == 1)
			tile = *((unsigned far *)MK_FP(g_a86b,
				(g_c9a7[o->f2e - 1] >> 1) << 1) + o->f30);
		else
			tile = *((unsigned far *)MK_FP(g_a86b,
				(g_c9a7[o->f2e - 1] >> 1) << 1) + o->f2c);
		if (o->fe == 1)
			g_c9a3 = 0xff00;
		else
			g_c9a3 = 0xff80;
		/* WIP: image loads byte+promotes (mov al; mov ah,0; test ax,0x80); bcc
		   here memory-byte-tests (test byte,0x80).  Not controllable in C. */
		if (((unsigned char far *)MK_FP(g_c923, 0))[tile + 0x44a6] & 0x80)
			return;
		o->f20 = 3;
	}
	else
	{
		if (g_a852 != 1)
		{
			if (g_a850 == 0 || o->fe == g_a850)
				return;
		}
		o->f1c = (objtype *)0x11a2;
		o->f6 = 1;
	}
}

//===========================================================================
// @0CF05 - draw the helper sprite (rescued Keen / council member) that rides
//          along with the object: by the object's current state (f1c) pick the
//          offset and frame, mirroring left/right on facing (fe).
//===========================================================================
void Func0CF05(obj *o)
{
	if (o->f1c == (objtype *)0xd6a)
	{
		if (o->fe == 1)
			mod8_0C78(o->fa + 0x100, o->fc + 0x40, 2);
		else
			mod8_0C78(o->fa - 0x80, o->fc + 0x40, 6);
	}
	if (o->f1c == (objtype *)0x11fc)
	{
		if (o->fe == 1)
			mod8_0C78(o->fa + 0x100, o->fc + 0x20, 2);
		else
			mod8_0C78(o->fa, o->fc + 0x20, 6);
	}
	if (o->f1c == (objtype *)0x12b0)
		mod8_0C78(o->fa + 0x80, o->fc + 0x120, 4);
	if (o->f1c == (objtype *)0x1256)
		mod8_0C78(o->fa + 0x50, o->fc - 0xa0, 0);
	if (o->f1c == (objtype *)0xda6)
		mod8_0C78(o->fa + 0x50, o->fc - 0xa0, 0);
	if (o->f1c == (objtype *)0xfe0)
	{
		if (o->fe == 1)
			mod8_0C78(o->fa + 0x100, o->fc + 0x40, 2);
		else
			mod8_0C78(o->fa - 0x80, o->fc + 0x40, 6);
	}
	if (o->f1c == (objtype *)0x101c)
	{
		if (o->fe == 1)
			mod8_0C78(o->fa + 0x60, o->fc + 0x40, 0);
		else
			mod8_0C78(o->fa + 0xc0, o->fc + 0x40, 0);
	}
	if (o->f1c == (objtype *)0x1058)
	{
		if (o->fe == 1)
			mod8_0C78(o->fa + 0x60, o->fc + 0x180, 4);
		else
			mod8_0C78(o->fa + 0xc0, o->fc + 0x180, 4);
	}
}

//===========================================================================
// @0D0BA - set the diagonal push for a one-axis shove, by facing.
//===========================================================================
void Func0D0BA(obj *o)
{
	if (o->fe == 1)
		g_c9a5 = 0x80;
	else
		g_c9a3 = 0xff80;
}

//===========================================================================
// @0D0D9 - set the up-and-sideways launch vector, by facing.
//===========================================================================
void Func0D0D9(obj *o)
{
	if (o->fe == 1)
	{
		g_c9a5 = 0x80;
		g_c9a3 = 0xff80;
	}
	else
	{
		g_c9a5 = 0xff80;
		g_c9a3 = 0xff80;
	}
}

//===========================================================================
// @0D104 - set a fixed upward impulse (g_c9a3) for a scripted bounce.
//===========================================================================
void Func0D104(obj *o)
{
	g_c9a3 = 0xff80;
}

//===========================================================================
// @0D10F - mark active and give the forward hop impulse.
//===========================================================================
void Func0D10F(obj *o)
{
	o->f6 = 1;
	o->f20 = 1;
	g_c9a3 = 0x80;
}

//===========================================================================
// @0D129 - ride-cart step: run the cart animation, scroll by f16*tics, and
//          when the cart reaches the end (mod6:1260 returns 0) raise the
//          end-of-ride flag.
//===========================================================================
void Func0D129(obj *o)
{
	mod6_1315(o);
	g_c9a5 = o->f16 * (int)g_a5ce;
	if (mod6_1260(o) == 0)
		g_7af2 = 1;
}

//===========================================================================
// @0D159 - trigger the council-member rescue cutscene: once, when idle and
//          the lead object is in its waiting pose, freeze it, start the
//          celebration (random pose by level), and launch it upward.
//===========================================================================
void Func0D159(void)
{
	if (g_c653 != 0)
		return;
	if (g_c6ab != 0)
		return;
	if (g_a858->f1c == (objtype *)0xcd4)
		return;
	/* NOTE: image keeps g_a858 cached in BX from the f1c guard through f6/f20;
	   bcc here reloads bx before f6 (+4 B, cascades).  Logic verified. */
	g_cb37 = 0;
	g_c653 = 0x1e;
	g_a85c = 1;
	g_a858->f6 = 0;
	g_a858->f20 = 3;
	if (g_a86f == 0x11)
	{
		if (mod21_0038() < 0x80)
			mod6_120A(g_a858, 0xd2e);
		else
			mod6_120A(g_a858, 0xd4c);
	}
	else
	{
		if (mod21_0038() < 0x80)
			mod6_120A(g_a858, 0xcf2);
		else
			mod6_120A(g_a858, 0xd10);
	}
	mod18_09E5(0x17);
	g_a858->f18 = 0xffd8;
	g_a858->f16 = 0x10;
}

//===========================================================================
// @0D219 - council-member contact dispatcher.  Two objects: a (the Keen that
//          touched it) and b (the council member).  Branch on the council
//          member's state (b->f0) to run the right rescue animation/logic.
//===========================================================================
void Func0D219(obj *a, obj *b)
{
	switch (b->f0)
	{
	case 4:
		switch (b->f3e)
		{
		case 0:
		case 1:
		case 2:
		case 3:
		case 4:
		case 5:
		case 6:
		case 7:
		case 8:
		case 9:
		case 10:
		case 11:
			mod18_09E5(g_13dc[b->f3e]);
			b->f0 = 1;
			b->f20 = 3;
			b->f1e = g_140c[b->f3e];
			mod4_1EE4(g_13f4[b->f3e]);
			if (b->f3e < 4)
				g_7ae2[b->f3e]++;
			else if (b->f3e == 0xa)
				g_7aec++;
			else if (b->f3e == 0xb)
				g_7ada += g_13d4[g_7aee];
			mod6_120A(b, 0x1f28);
		}
		break;
	case 6:
		if (a->f36 == 0)
			break;
		if (g_a86f == 0xe)
		{
			mod9_07DB();
			mod16_0D44();
			mod4_1E7D(b);
		}
		else
		{
			mod18_09E5(0x1f);
			g_7af2 = 3;
		}
		break;
	case 0x21:
		if (b->f44 != 0xf)
			break;
		/* fall through */
	/* NOTE: image emits TWO dead epilogue copies after case 0x14's mod6_0D33
	   (switch-break-dead-return replication); bcc here emits one, so the tail
	   cases 0xf/0x18/0x11 + jump table cascade -4 B.  Logic byte-exact to +0x137. */
	case 0x14:
		if (g_7af0 == 0)
			mod6_0D33(a, b);
		break;
	case 0xf:
		mod6_0DA0(a, b, 0);
		break;
	case 0x18:
		mod9_0647();
		mod4_1E7D(b);
		mod16_0D44();
		break;
	case 0x11:
		g_7af2 = 7;
		break;
	}
}

//===========================================================================
// @0D3A2 - council member reacts to being bumped, dispatched on the bumping
//          object's state (o2->f0): stop & turn (0x14), re-trigger the rescue
//          (9/0xa/0xe), or stop on a pole (0xf); other states ignored.
//===========================================================================
void Func0D3A2(obj *o, obj *o2)
{
	switch (o2->f0)
	{
	case 0x14:
		o->f6 = 1;
		mod6_120A(o, 0x11a2);
		g_cb3d = o->f16 = o->f18 = 0;
		mod6_0D33(o, o2);
		break;
	case 9:
	case 0xa:
	case 0xe:
		Func0D159();
		break;
	case 0xf:
		o->f20 = 1;
		o->f6 = 1;
		mod6_120A(o, 0x11a2);
		g_cb3d = o->f16 = o->f18 = 0;
		mod6_0DA0(o, o2, 0);
		break;
	}
}

//===========================================================================
// @0D43D - resolve Keen (o) vs the pole/handhold object g_7af0: if their
//          boxes no longer overlap, drop the grab; otherwise snap Keen onto
//          the pole and copy its facing/animation, latching a grab (f36=0x19).
//===========================================================================
void Func0D43D(obj *o)
{
	obj	*d = g_7af0;

	if (o->f26 < d->f22 || o->f22 > d->f26)
	{
		g_7af0 = 0;
		return;
	}
	if (o->f14 < 0)
	{
		g_7af0 = 0;
		if (d->f14 < 0)
		{
			g_c9a5 = 0;
			g_c9a3 = d->f14;
			mod6_0B49(o);
			return;
		}
		return;
	}
	g_c9a5 = d->f12;
	g_c9a3 = d->f24 - o->f28 - 0x10;
	mod6_0B49(o);
	if (g_7b60 != 0)
	{
		o->fa &= 0xff80;
		o->fa |= d->fa & 0x7f;
	}
	else
		o->fa |= d->fa & 0x1f;
	if (o->f3a != 0)
	{
		g_7af0 = 0;
		return;
	}
	o->f36 = 0x19;
}

//===========================================================================
// @0D4E5 - spawn the rescued council member at tile (tx,ty) with celebration
//          index idx: place its sprite, play its sound & card, bump the found
//          counters, then configure the new object (g_a85a) and launch it.
//===========================================================================
void Func0D4E5(int tx, int ty, unsigned idx)
{
	mod16_0F13((void far *)g_1424, 1, tx, ty, 1, 1);
	mod18_09E5(g_13dc[idx]);
	mod4_1EE4(g_13f4[idx]);
	if (idx < 4)
		g_7ae2[idx]++;
	else if (idx == 0xa)
		g_7aec++;
	else if (idx == 0xb)
		g_7ada += g_13d4[g_7aee];
	mod4_1E03(1);
	g_a85a->f0 = 1;
	g_a85a->f20 = 3;
	g_a85a->fa = tx << 8;
	g_a85a->fc = ty << 8;
	g_a85a->f10 = 0xffff;
	g_a85a->f40 = g_a85a->f1e = g_140c[idx];
	mod6_118C(g_a85a, 0x1f28);
	g_a85a->f6 = 0;
}

//===========================================================================
// @0D5AF - foot/footprint effect at tile (tx,ty): drop the marker sprite and
//          tick the step counter; every 100th step spawns a bonus object
//          (g_a85a) one tile up and plays the reward fanfare.
//===========================================================================
void Func0D5AF(int tx, int ty)
{
	mod16_0F13((void far *)g_1424, 1, tx, ty, 1, 1);
	mod18_09E5(0xa);
	mod10_0212(tx, ty);
	if (++g_7adc == 0x64)
	{
		g_7adc = 0;
		mod18_09E5(0x11);
		g_7aec++;
		mod4_1E03(1);
		g_a85a->f0 = 1;
		g_a85a->f20 = 3;
		g_a85a->fa = tx << 8;
		g_a85a->fc = (ty - 1) << 8;
		g_a85a->f10 = 0xffff;
		g_a85a->f40 = g_a85a->f1e = 0xda;
		mod6_118C(g_a85a, 0x1f28);
		g_a85a->f6 = 0;
	}
}

//===========================================================================
// @0D659 - scan the actor's tile footprint rectangle (f2c,f2e)-(f30,f32) and
//          react to each tile's property: trigger council rescues, drop
//          footprints, spawn rescued members, and latch pole/goal states.
//===========================================================================
void Func0D659(obj *si)
{
	unsigned		row;
	unsigned far		*fp;
	unsigned		stride;
	unsigned		prop;
	unsigned		tmp;
	unsigned		di;

	if (g_cb37 == 1)
		g_cb37 = 0;
	fp = (unsigned far *)MK_FP(g_a86b, (g_c9a7[si->f2e] >> 1) << 1) + si->f2c;
	stride = g_a866 - (si->f30 - si->f2c + 1);
	for (row = si->f2e; row <= si->f32; row++, fp += stride)
	{
		for (di = si->f2c; di <= si->f30; di++, fp++)
		{
			if ((prop = ((unsigned char far *)MK_FP(g_c923, 0))[*fp + 0x44a6] & 0x7f) == 0)
				continue;
			switch (prop)
			{
			case 3:
				Func0D159();
				break;
			case 4:
				Func0D5AF(di, row);
				break;
			case 7:
			case 8:
			case 9:
			case 0xa:
				if (si->f32 != row)
					return;
				if (si->f36 == 0)
					return;
				if (si->f1c == (objtype *)0xe1e)
					return;
				if (g_7ae2[prop - 7] == 0)
					return;
				tmp = (int)(di << 8) - 0x40;
				if (si->fa != tmp)
				{
					si->f3e = tmp;
					si->f1c = (objtype *)0xe3c;
					return;
				}
				/* WIP: image emits break jmp + a dead jmp here (switch dead-code
				   replication); guard and if/else-break forms both give the
				   correct je branch but one jmp.  64 diffs; see @0D219. */
				g_7ae2[prop - 7]--;
				mod6_120A(si, 0xe1e);
				break;
			case 0x10:
				if (g_cb37 == 0)
					g_cb37 = 1;
				break;
			case 0x15:
			case 0x16:
			case 0x17:
			case 0x18:
			case 0x19:
			case 0x1a:
			case 0x1b:
			case 0x1c:
				Func0D4E5(di, row, prop - 0x15 + 4);
				break;
			}
		}
	}
}

//===========================================================================
// @0D7EB - redraw the actor's masked sprite at its current position/frame via
//          the shape bookkeeping record embedded at offset 0x46.
//===========================================================================
void Func0D7EB(obj *o)
{
	mod16_1629(&o->f46, o->fa, o->fc, o->f1e, 0, o->f20);
}

//===========================================================================
// @0D812 - "gear" item master think: on first activation (f36==0) kick off the
//          pickup bob; while bobbing (f36&0xfff8==8) run the rescue; on the
//          two despawn codes (0x29/0x31) fling the item off and remove it.
//          Always redraws afterward.
//===========================================================================
void Func0D812(obj *o)
{
	if (o->f36 == 0)
	{
		mod18_09E5(0x14);
		o->f16 = o->fe << 3;
		o->f18 = 0;
		mod6_120A(o, 0x11a2);
		g_cb3d = 0;
	}
	else if ((o->f36 & 0xfff8) == 8)
		Func0D159();
	else if (o->f36 == 0x29)
	{
		g_c9a5 = g_a5ce << 3;
		g_c9a3 = 0;
		o->f3e = 0;
		mod6_06A5(o);
	}
	else if (o->f36 == 0x31)
	{
		g_c9a5 = (int)g_a5ce * -8;
		g_c9a3 = 0;
		o->f3e = 0;
		mod6_06A5(o);
	}
	mod16_1629(&o->f46, o->fa, o->fc, o->f1e, 0, o->f20);
}

//===========================================================================
// @0D8CB - council-member master think: shares the gear dispatch (f36 0/8/
//          0x29/0x31) with @0D812, plus an idle branch that, once triggered
//          (f38) and facing right, latches the "look" pose (f1c=0x98c) and
//          picks the frame by facing.  Always redraws.
//===========================================================================
void Func0D8CB(obj *o)
{
	if (o->f36 == 0)
	{
		mod18_09E5(0x14);
		o->f16 = o->fe << 3;
		o->f18 = 0;
		mod6_120A(o, 0x11a2);
		g_cb3d = 0;
	}
	else if ((o->f36 & 0xfff8) == 8)
		Func0D159();
	else if (o->f36 == 0x29)
	{
		g_c9a5 = g_a5ce << 3;
		g_c9a3 = 0;
		mod6_06A5(o);
	}
	else if (o->f36 == 0x31)
	{
		g_c9a5 = (int)g_a5ce * -8;
		g_c9a3 = 0;
		mod6_06A5(o);
	}
	else
	{
		if (o->f38 == 0)
			goto latch;
		if (o->fe == -1)
			goto frame;
		if (o->f3c == 0)
			goto draw;
		if (o->fe != 1)
			goto draw;
latch:
		o->f1a = 0;
		o->f1c = (objtype *)0x98c;
frame:
		o->f1e = (o->fe == 1) ? *(int *)0x98e : *(int *)0x98c;
	}
draw:
	mod16_1629(&o->f46, o->fa, o->fc, o->f1e, 0, o->f20);
}

//===========================================================================
// @0D9B0 - council-member movement master think (825 B): facing/pose
//          housekeeping, turn/step animation (f3a), contact dispatch (f36),
//          then the walk/fall-edge scan.  When moving (f36==0) it snaps to the
//          tile grid and, by direction (g_a850 -1/left or 1/right), probes the
//          four blocking planes of the leading tile plus the two planes of the
//          tile one row below to decide whether to step down; on success it
//          sets facing/velocity and starts walk 0x12ec.  Redraws via mod16:1629.
//          WIP: the per-plane far-char probes hit the byte-promote blocker
//          (image promotes mov al;mov ah,0;or ax,ax, bcc byte-compares) -- see
//          docs/matching-progress.md.  Prefix through the move setup is exact.
//===========================================================================
void Func0D9B0(obj *si)
{
	unsigned far	*fp;
	unsigned	rowtmp;
	unsigned	snapy;
	int		row;
	unsigned	di;

	if ((si->f38 != 0 && si->fe == -1) || (si->f3c != 0 && si->fe == 1))
		si->f16 = 0;
	if (si->f3a != 0)
	{
		if (si->f3a == 0x11)
		{
			si->fc -= 0x20;
			si->f24 -= 0x20;
			si->f16 = 0;
			si->fa = (unsigned)(si->f34 << 8) - 0x20;
		}
		else if (g_c6ad == 0)
		{
			mod18_09E5(0xf);
			if (si->f3a > 1)
			{
				si->f18 += 0x10;
				if (si->f18 < 0)
					si->f18 = 0;
			}
			else
				si->f18 = 0;
			g_cb3d = 0;
		}
	}
	if (si->f36 != 0)
	{
		si->f14 = 0;
		if ((si->f36 & 0xfff8) == 8)
		{
			Func0D159();
			goto draw;
		}
		if (si->f36 == 0x19 && g_cb3d != 0)
			goto draw;
		si->f3e = si->f40 = 0;
		if (si->f1c == (objtype *)0x11de)
			mod6_120A(si, 0xd6a);
		else if (si->f1c == (objtype *)0x1238)
			mod6_120A(si, 0xda6);
		else if (g_a850 != 0)
			mod6_120A(si, 0x1094);
		else
			mod6_120A(si, 0x98c);
		mod18_09E5(3);
		goto draw;
	}
	if (si->f14 <= 0)
		goto draw;
	rowtmp = si->f24 - si->f14;
	snapy = ((si->f24 - 0x40) & 0xff00) + 0x40;
	row = (snapy >> 8) - 1;
	if (rowtmp >= snapy)
		goto draw;
	if (si->f24 < snapy)
		goto draw;
	if (g_a850 == -1)
	{
		fp = (unsigned far *)MK_FP(g_a86b, (g_c9a7[row] >> 1) << 1) + si->f2c;
		if (si->f38 != 0)
			fp -= 1;
		di = *fp;
		if (((unsigned char far *)MK_FP(g_c923, 0))[di + 0x1716])
			goto draw;
		if (((unsigned char far *)MK_FP(g_c923, 0))[di + 0x2dde])
			goto draw;
		if (((unsigned char far *)MK_FP(g_c923, 0))[di + 0xbb2])
			goto draw;
		if (((unsigned char far *)MK_FP(g_c923, 0))[di + 0x227a])
			goto draw;
		if (((unsigned char far *)MK_FP(g_c923, 0))[fp[g_a866] + 0x1716] == 0)
			goto draw;
		if (((unsigned char far *)MK_FP(g_c923, 0))[fp[g_a866] + 0xbb2] == 0)
			goto draw;
		si->fe = -1;
		si->f6 = 0;
		si->fa = (si->fa & 0xff00) + 0x80;
		si->fc = snapy - 0x40;
		si->f14 = 0;
		si->f18 = 0;
		mod6_120A(si, 0x12ec);
		goto draw;
	}
	else if (g_a850 == 1)
	{
		fp = (unsigned far *)MK_FP(g_a86b, (g_c9a7[row] >> 1) << 1) + si->f30;
		if (si->f3c != 0)
			fp += 1;
		di = *fp;
		if (((unsigned char far *)MK_FP(g_c923, 0))[di + 0x1716])
			goto draw;
		if (((unsigned char far *)MK_FP(g_c923, 0))[di + 0x2dde])
			goto draw;
		if (((unsigned char far *)MK_FP(g_c923, 0))[di + 0xbb2])
			goto draw;
		if (((unsigned char far *)MK_FP(g_c923, 0))[di + 0x227a])
			goto draw;
		if (((unsigned char far *)MK_FP(g_c923, 0))[fp[g_a866] + 0x2dde] == 0)
			goto draw;
		if (((unsigned char far *)MK_FP(g_c923, 0))[fp[g_a866] + 0xbb2] == 0)
			goto draw;
		si->fe = 1;
		si->f6 = 0;
		si->fa = (si->fa & 0xff00) + 0x100;
		si->fc = snapy - 0x40;
		si->f14 = 0;
		si->f18 = 0;
		mod6_120A(si, 0x12ec);
	}
draw:
	mod16_1629(&si->f46, si->fa, si->fc, si->f1e, 0, si->f20);
}

//===========================================================================
// @0DCE9 - council-member walk think: apply facing/pose housekeeping, run the
//          turn/step animation (f3a), and on contact states (f36) either hand
//          off to the rescue trigger or start the hop-back bounce.  Redraws.
//===========================================================================
void Func0DCE9(obj *si)
{
	if ((si->f38 != 0 && si->fe == -1) || (si->f3c != 0 && si->fe == 1))
		si->f16 = 0;
	if (si->f3a != 0)
	{
		if (si->f3a == 0x11)
		{
			si->fc -= 0x20;
			si->f24 -= 0x20;
			si->f16 = 0;
			si->fa = (unsigned)(si->f34 << 8) - 0x20;
		}
		else if (g_c6ad == 0)
		{
			mod18_09E5(0xf);
			if (si->f3a > 1)
			{
				si->f18 += 0x10;
				if (si->f18 < 0)
					si->f18 = 0;
			}
			else
				si->f18 = 0;
			g_cb3d = 0;
		}
	}
	if (si->f36 != 0)
	{
		si->f14 = 0;
		if ((si->f36 & 0xfff8) == 8)
			Func0D159();
		else if (si->f36 != 0x19 || g_cb3d == 0)
		{
			si->f18 = 0xffd0;
			g_cb3d = 0x18;
			mod18_09E5(7);
			mod6_120A(si, 0x112a);
		}
	}
	mod16_1629(&si->f46, si->fa, si->fc, si->f1e, 0, si->f20);
}

//===========================================================================
// @0DDD9 - council-member ledge step-down: if the tile under the actor's far
//          edge is a one-way floor (prop==1), shuffle it one tile back-left,
//          start the step frame and redraw.
//===========================================================================
void Func0DDD9(obj *o)
{
	unsigned far	*fp;
	unsigned	di;

	fp = (unsigned far *)MK_FP(g_a86b, (g_c9a7[o->f32] >> 1) << 1) + o->f34;
	if (((unsigned char far *)MK_FP(g_c923, 0))[*fp + 0xbb2] == 1)
	{
		di = (o->f28 & 0xff) + 1;
		o->fc -= di;
		o->f28 -= di;
		o->f32--;
		o->f6 = 1;
		mod6_120A(o, 0xc3e);
		mod16_1629(&o->f46, o->fa, o->fc, o->f1e, 0, o->f20);
	}
}
