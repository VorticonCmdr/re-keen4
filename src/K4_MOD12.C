// K4_MOD12.C - Keen 4 game module 12 (actor spawn + behavior routines).
// Reconstructed from the image (no source sibling). Stage 4.
#include "ID_HEADS.H"
#pragma hdrstop

//===========================================================================
// Object record (only the fields this module touches are named).
struct obj;

// Class definition record; obj->f1c points here (near ptr into DGROUP).
typedef struct objtype {
	char		cpad[0x14];		/* 0x00-0x13 */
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
	char		pad14[2];	/* 0x14-0x15 */
	int		f16;		/* 0x16 */
	int		f18;		/* 0x18 */
	char		pad1a[2];	/* 0x1a-0x1b */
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
extern unsigned	g_a866;				// [0xa866] map width (tiles)
extern unsigned	g_c923;				// [0xc923] map plane segment
extern unsigned	g_c9a7[];			// [0xc9a7] row-offset table
extern void	mod4_1E7D(obj *ob);		// mod4:1E7D
extern void	mod8_0D45(obj *ob);		// mod8:0D45
extern void	mod16_0F13(void far *p,int a,int b,int c,int d,int e);	// mod16:0F13
extern char	g_1424[];			// DGROUP data @0x1424
extern void	mod7_13E9(void);		// mod7:13E9
extern int	g_c9a3;				// [0xc9a3]
extern void	mod6_149F(obj *ob,int a,int b);	// mod6:149F
extern void	mod6_1517(obj *ob,int a,int b);	// mod6:1517
extern int	g_7af2;				// [0x7af2]
extern int	g_7ade;				// [0x7ade]
extern void	mod9_0AE4(void);		// mod9:0AE4
extern void	mod16_0D44(void);		// mod16:0D44
extern int	g_c9a5;				// [0xc9a5]
extern void	mod6_1701(obj *ob);		// mod6:1701
extern int	g_c6ab;				// [0xc6ab]
int		abs(int v);

//===========================================================================
// @11F80 - spawn object (class 0x31e2).
//===========================================================================
void Func11F80(int x, int y)
{
	GetNewObj(0);
	g_a85a->f0 = 0x1a;
	g_a85a->f2 = 1;
	g_a85a->f20 = 3;
	g_a85a->fa = x << 8;
	g_a85a->fc = (y << 8) + 0xfe80;
	if (mod21_0038() < 0x80)
		g_a85a->fe = 1;
	else
		g_a85a->fe = 0xffff;
	g_a85a->f10 = 1;
	mod6_118C(g_a85a, 0x31e2);
}

//===========================================================================
// @11FEB - "pole/door" think: collide with class-4 objects, scan map tiles
// across the body for blocking properties, else advance to the next phase.
//===========================================================================
void Func11FEB(obj *o)
{
	unsigned	k;
	int		j;
	unsigned far	*fp;
	unsigned	prop;
	int		stride;
	int		width;
	obj		*d;

	o->f1c = (objtype *)0x330e;
	for (d = g_a858->next; d; d = d->next)
	{
		if (d->f0 == 4 && d->f2 == 1 &&
		    d->f26 > o->f22 && d->f22 < o->f26 &&
		    d->f28 < o->f24 && d->f28 + 0x300 > o->f24)
		{
			o->f16 = 0;
			o->f18 = 0xffd0;
			return;
		}
	}
	fp = (unsigned far *)MK_FP(g_a86b, (g_c9a7[o->f2e - 3] >> 1) << 1) + o->f2c;
	width = o->f30 - o->f2c + 1;
	stride = g_a866 - width;
	for (j = 0; j < 3; j++, fp += stride)
	{
		for (k = 0; k < width; k++, fp++)
		{
			prop = ((unsigned char far *)MK_FP(g_c923, 0))[0x44a6 + *fp];
			if (prop == 4 || (prop >= 0x15 && prop <= 0x1c))
			{
				o->f16 = 0;
				o->f18 = 0xffd0;
				return;
			}
		}
	}
	if (o->f3e >= 2)
	{
		o->f1c = (objtype *)0x321e;
		return;
	}
	fp = (unsigned far *)MK_FP(g_a86b, (g_c9a7[o->f32 - 2] >> 1) << 1) + o->f34;
	fp += o->fe * 4;
	for (j = 0; j < 4; j++, fp += g_a866)
	{
		if (((unsigned char far *)MK_FP(g_c923, 0))[0xbb2 + *fp] != 0)
		{
			o->f16 = o->fe * 0x14;
			o->f18 = 0xffe8;
			return;
		}
	}
	if (++o->f3e == 2)
	{
		mod18_09E5(0x1e);
		o->f1c = (objtype *)0x321e;
		return;
	}
	o->fe = -o->fe;
	o->f16 = o->fe * 0x14;
	o->f18 = 0xffe8;
}

//===========================================================================
// @1219C - snap to the first class-4 object, or spawn fallback (mod4:1E7D).
//===========================================================================
void Func1219C(obj *o)
{
	obj *d;

	o->f3e = 0;
	for (d = g_a858->next; d; d = d->next)
	{
		if (d->f0 == 4)
		{
			o->fa = d->fa - 0x80;
			o->fc = d->fc;
			mod6_118C(o, 0x3296);
			return;
		}
	}
	mod4_1E7D(o);
}

//===========================================================================
// @121EB - contact: wake a class-4 (->1) or convert a class-3 to class 0x21.
//===========================================================================
void Func121EB(obj *a, obj *b)
{
	if (b->f0 == 4)
	{
		b->f0 = 1;
		b->f20 = 3;
		mod6_120A(b, 0x33c2);
		mod18_09E5(0x1d);
		return;
	}
	if (b->f0 == 3)
	{
		a->f3e = 0;
		a->f40 = 0;
		a->f42 = 0;
		a->f44 = a->f0;
		a->f0 = 0x21;
		mod8_0D45(b);
		mod6_120A(a, 0x3386);
		a->f18 -= 0x10;
	}
}

//===========================================================================
// @1225C - scan the body's tile rectangle; spawn a class-0x33c2 object at the
// first blocking tile of each row.
//===========================================================================
void Func1225C(obj *o)
{
	unsigned	y;
	unsigned far	*fp;
	int		stride;
	unsigned	prop;
	unsigned	x;

	fp = (unsigned far *)MK_FP(g_a86b, (g_c9a7[o->f2e] >> 1) << 1) + o->f2c;
	stride = g_a866 - (o->f30 - o->f2c + 1);
	for (y = o->f2e; y <= o->f32; y++, fp += stride)
	{
		for (x = o->f2c; x <= o->f30; x++, fp++)
		{
			prop = ((unsigned char far *)MK_FP(g_c923, 0))[0x44a6 + *fp] & 0x7f;
			if (prop == 4 || (prop >= 0x15 && prop <= 0x1c))
			{
				mod16_0F13((void far *)g_1424, 1, x, y, 1, 1);
				GetNewObj(1);
				g_a85a->f0 = 1;
				g_a85a->f20 = 3;
				g_a85a->f6 = 0;
				g_a85a->fa = x << 8;
				g_a85a->fc = y << 8;
				g_a85a->f2 = 3;
				mod6_120A(g_a85a, 0x33c2);
				break;
			}
		}
	}
}

//===========================================================================
// @12350 - tile-scan driver (calls @1225C) then animate/draw.
//===========================================================================
void Func12350(obj *o)
{
	Func1225C(o);
	if (o->f36 != 0)
		mod6_120A(o, 0x31e2);
	if (o->f38 != 0 || o->f3c != 0)
	{
		o->f3e++;
		o->fe = -o->fe;
		o->f16 = 0;
	}
	if (o->f36 != 0)
		o->f18 = 0;
	mod16_1629(&o->f46, o->fa, o->fc, o->f1e, 0, o->f20);
}

//===========================================================================
// @123B9 - spawn object (class 0x343a).
//===========================================================================
void Func123B9(int x, int y)
{
	GetNewObj(0);
	g_a85a->f0 = 0x13;
	g_a85a->f2 = 1;
	g_a85a->f20 = 3;
	g_a85a->fa = x << 8;
	g_a85a->fc = (y << 8) + 0xff30;
	g_a85a->f10 = g_a85a->fe = 1;
	mod6_118C(g_a85a, 0x343a);
}

//===========================================================================
// @12406 - face the player when close (horizontal chase turn).
//===========================================================================
void Func12406(obj *o)
{
	if (abs(o->f28 - g_a858->f28) > 0x500)
		return;
	if (abs(o->fa - g_a858->fa) > 0x300)
	{
		if (g_a858->fa < o->fa)
		{
			if (g_a858->fe == -1)
			{
				o->fe = 0xffff;
				o->f1c = (objtype *)0x3458;
			}
		}
		else
		{
			if (g_a858->fe == 1)
			{
				o->fe = 1;
				o->f1c = (objtype *)0x3458;
			}
		}
	}
}

//===========================================================================
// @1246A - lunge at the player if aligned, else revert.
//===========================================================================
void Func1246A(obj *o)
{
	if (abs(o->f28 - g_a858->f28) > 0x500 || o->fe != g_a858->fe)
	{
		o->f1c = (objtype *)0x343a;
	}
	else
	{
		if (abs(o->fa - g_a858->fa) >= 0x400)
			return;
		o->f16 = o->fe * 0x14;
		o->f18 = 0xffd8;
		g_c9a3 = o->f18 * g_a5ce;
		o->f1c = (objtype *)0x350c;
	}
}

//===========================================================================
// @124CB - contact: convert a class-3 object to class 0x21.
//===========================================================================
void Func124CB(obj *a, obj *b)
{
	if (b->f0 == 3)
	{
		a->f3e = 0;
		a->f40 = 0;
		a->f42 = 0;
		a->f44 = a->f0;
		a->f0 = 0x21;
		mod8_0D45(b);
		mod6_120A(a, 0x3584);
		a->f18 -= 0x10;
	}
}

//===========================================================================
// @12511 - contact: stun a class-2, else run the face-player check.
//===========================================================================
void Func12511(obj *a, obj *b)
{
	if (b->f0 == 2)
	{
		mod7_13E9();
		return;
	}
	Func124CB(a, b);
}

//===========================================================================
// @12533 - hit reaction: knock back (class 0x3566) and clear velocity flags.
//===========================================================================
void Func12533(obj *o)
{
	if (o->f36 != 0)
	{
		mod18_09E5(0xf);
		o->f18 = 0xffec;
		mod6_120A(o, 0x3566);
	}
	if (o->f38 != 0 || o->f3c != 0)
		o->f16 = 0;
	if (o->f36 != 0 || o->f3a != 0)
		o->f18 = 0;
	mod16_1629(&o->f46, o->fa, o->fc, o->f1e, 0, o->f20);
}

//===========================================================================
// @125A0 - landed reaction: revert to class 0x343a and clear velocity flags.
//===========================================================================
void Func125A0(obj *o)
{
	if (o->f36 != 0)
	{
		mod18_09E5(0xf);
		mod6_120A(o, 0x343a);
	}
	if (o->f38 != 0 || o->f3c != 0)
		o->f16 = 0;
	if (o->f36 != 0)
		o->f18 = 0;
	mod16_1629(&o->f46, o->fa, o->fc, o->f1e, 0, o->f20);
}

//===========================================================================
// @12602 - spawn object (class 0x35c0).
//===========================================================================
void Func12602(int x, int y)
{
	GetNewObj(0);
	g_a85a->f0 = 0x15;
	g_a85a->f2 = 1;
	g_a85a->f20 = 2;
	g_a85a->f6 = 2;
	g_a85a->fa = x << 8;
	g_a85a->fc = (y << 8) + 0xfd00;
	if (mod21_0038() < 0x80)
		g_a85a->fe = 1;
	else
		g_a85a->fe = 0xffff;
	g_a85a->f10 = 1;
	mod6_118C(g_a85a, 0x35c0);
}

//===========================================================================
// @12672 - mark the level as finished.
//===========================================================================
void Func12672(obj *o)
{
	o + 1;
	g_7af2 = 1;
}

//===========================================================================
// @12683 - face & accelerate toward the player.
//===========================================================================
void Func12683(obj *o)
{
	if (o->f3e == 0)
	{
		if (o->fa < g_a858->fa)
			o->fe = 1;
		else
			o->fe = 0xffff;
	}
	mod6_149F(o, o->fe, 0xa);
	if (o->fc < g_a858->fc)
		mod6_1517(o, 1, 0xa);
	else
		mod6_1517(o, 0xffff, 0xa);
}

//===========================================================================
// @126EC - follower tracks its master (f44); steer toward it, snap on arrival.
//===========================================================================
void Func126EC(obj *o)
{
	int	dy;
	int	dx;
	obj	*m;

	m = (obj *)o->f44;
	dx = m->fc - 0x100 - o->fc;
	if (o->fe == 1)
		dy = m->f26 + 0x20 - o->f26;
	else
		dy = m->f22 - 0x20 - o->f22;
	if (dy < 0)
	{
		g_c9a5 = g_a5ce * -0x20;
		if (g_c9a5 < dy)
			g_c9a5 = dy;
	}
	else
	{
		g_c9a5 = g_a5ce * 0x20;
		if (g_c9a5 > dy)
			g_c9a5 = dy;
	}
	if (dx < 0)
	{
		g_c9a3 = g_a5ce * -0x20;
		if (g_c9a3 < dx)
			g_c9a3 = dx;
	}
	else
	{
		g_c9a3 = g_a5ce * 0x20;
		if (g_c9a3 > dx)
			g_c9a3 = dx;
	}
	if (g_c9a5 == dy && g_c9a3 == dx)
	{
		if (m == g_a858)
			mod6_120A(m, 0x36ce);
		else if (m->f1c->t1c != 0)
			mod6_120A(m, m->f1c->t1c);
		else
			mod4_1E7D(m);
		o->f1c = (objtype *)0x361a;
	}
}

//===========================================================================
// @127E0 - steer toward stored target (f40,f42); on arrival advance class.
//===========================================================================
void Func127E0(obj *o)
{
	int	dx;
	int	dy;

	dy = o->f42 - o->fc;
	dx = o->f40 - o->fa;
	if (dx < 0)
	{
		g_c9a5 = g_a5ce * -0x20;
		if (g_c9a5 < dx)
			g_c9a5 = dx;
	}
	else
	{
		g_c9a5 = g_a5ce * 0x20;
		if (g_c9a5 > dx)
			g_c9a5 = dx;
	}
	if (dy < 0)
	{
		g_c9a3 = g_a5ce * -0x20;
		if (g_c9a3 < dy)
			g_c9a3 = dy;
	}
	else
	{
		g_c9a3 = g_a5ce * 0x20;
		if (g_c9a3 > dy)
			g_c9a3 = dy;
	}
	if (g_c9a5 == dx && g_c9a3 == dy)
	{
		o->f1c = (objtype *)o->f1c->t1c;
		o->f6 = 2;
	}
}

//===========================================================================
// @12884 - spawn a projectile (class 0x36ec) offset from o.
//===========================================================================
void Func12884(obj *o)
{
	GetNewObj(1);
	g_a85a->fa = o->fa + 0x380;
	g_a85a->fc = o->fc + 0x200;
	g_a85a->f0 = 1;
	g_a85a->f20 = 3;
	g_a85a->f2 = 3;
	g_a85a->f6 = 0;
	g_a85a->f18 = 0xffec;
	g_a85a->f16 = 4;
	mod6_118C(g_a85a, 0x36ec);
	mod18_09E5(0x2a);
}

//===========================================================================
// @128E6 - wander; randomly flip, and despawn once off the bottom.
//===========================================================================
void Func128E6(obj *o)
{
	mod6_1701(o);
	if (mod21_0038() < g_a5ce << 4)
		o->f16 = -o->f16;
	if (o->fc < 0x300)
		mod4_1E7D(o);
}

//===========================================================================
// @12922 - contact: hatch class-0x16/class-2, else latch onto b and chase it.
//===========================================================================
void Func12922(obj *a, obj *b)
{
	if (b->f0 == 0x16)
	{
		mod6_120A(b, 0x3692);
	}
	else if (b->f0 == 2 && g_c6ab == 0)
	{
		b->f0 = 1;
		b->f6 = 0;
		mod18_09E5(0x17);
		mod6_120A(b, 0x36b0);
	}
	else
	{
		return;
	}
	a->f40 = a->fa;
	a->f42 = a->fc;
	a->f44 = (int)b;
	if (b->f2a < a->f2a)
		a->fe = 0xffff;
	else
		a->fe = 1;
	mod6_120A(a, 0x35fc);
	a->f6 = 0;
}

//===========================================================================
// @129AE - animate: latch f3e on activation, bounce on wall contact, draw.
//===========================================================================
void Func129AE(obj *o)
{
	if (o->f3a != 0 || o->f36 != 0)
		if (o->f3e == 0)
			o->f3e++;
	if (o->f38 != 0 || o->f3c != 0)
	{
		o->f16 = 0;
		o->fe = -o->fe;
		o->f3e = 1;
	}
	if (o->f3a == 0 && o->f36 == 0)
		o->f3e = 0;
	mod16_1629(&o->f46, o->fa, o->fc, o->f1e, 0, o->f20);
}

//===========================================================================
// @12A19 - spawn object (class 0x3764).
//===========================================================================
void Func12A19(int x, int y)
{
	GetNewObj(0);
	g_a85a->f0 = 0x16;
	g_a85a->f2 = 1;
	g_a85a->f6 = 2;
	g_a85a->f20 = 0;
	g_a85a->fa = x << 8;
	g_a85a->fc = y << 8;
	g_a85a->f10 = g_a85a->fe = 1;
	mod6_118C(g_a85a, 0x3764);
}

//===========================================================================
// @12A68 - face & accelerate toward the player (variant of @12683).
//===========================================================================
void Func12A68(obj *o)
{
	if (o->f3e == 0)
	{
		if (o->fa < g_a858->fa)
			o->fe = 1;
		else
			o->fe = 0xffff;
	}
	mod6_149F(o, o->fe, 0xa);
	if (o->fc < g_a858->fc)
		mod6_1517(o, 1, 0xa);
	else
		mod6_1517(o, 0xffff, 0xa);
}

//===========================================================================
// @12AD1 - spawn object (class 0x37a0); remember spawn row in f3e.
//===========================================================================
void Func12AD1(int x, int y)
{
	GetNewObj(0);
	g_a85a->f0 = 0x17;
	g_a85a->f2 = 1;
	g_a85a->f20 = 0;
	g_a85a->f6 = 0;
	g_a85a->fa = x << 8;
	g_a85a->fc = g_a85a->f3e = y << 8;
	g_a85a->f10 = g_a85a->fe = 1;
	mod6_118C(g_a85a, 0x37a0);
}

//===========================================================================
// @12B23 - vertical patrol around f3e; face & attack player when level.
//===========================================================================
void Func12B23(obj *o)
{
	mod6_1517(o, o->f10, 8);
	if ((int)(o->f3e - o->fc) > 0x20)
		o->f10 = 1;
	if ((int)(o->fc - o->f3e) > 0x20)
		o->f10 = 0xffff;
	if (g_a858->f24 < o->f28 && g_a858->f28 > o->f24)
	{
		if (g_a858->fa < o->fa)
			o->fe = 0xffff;
		else
			o->fe = 1;
		o->f1c = (objtype *)0x37be;
	}
}

//===========================================================================
// @12B8A - become class 0x37dc when overlapping the player horizontally.
//===========================================================================
void Func12B8A(obj *o)
{
	if (g_a858->f24 < o->f28 && g_a858->f28 > o->f24)
		o->f1c = (objtype *)0x37dc;
}

//===========================================================================
// @12BAD - spawn a shot (class 0x3818) below o, inheriting its facing.
//===========================================================================
void Func12BAD(obj *o)
{
	GetNewObj(1);
	g_a85a->fa = o->fa;
	g_a85a->fc = o->fc + 0x80;
	g_a85a->f20 = 0;
	g_a85a->f0 = 0x1f;
	g_a85a->f2 = 3;
	mod18_09E5(4);
	g_a85a->fe = o->fe;
	mod6_118C(g_a85a, 0x3818);
	mod18_09E5(0x26);
}

//===========================================================================
// @12C13 - despawn if any wall flag is set, else draw.
//===========================================================================
void Func12C13(obj *o)
{
	if (o->f36 != 0 || o->f38 != 0 || o->f3a != 0 || o->f3c != 0)
	{
		mod4_1E7D(o);
		return;
	}
	mod16_1629(&o->f46, o->fa, o->fc, o->f1e, 0, o->f20);
}

//===========================================================================
// @12C5E - spawn object (class 0x3890) with a direction selector.
//===========================================================================
void Func12C5E(int x, int y, int dir)
{
	GetNewObj(0);
	g_a85a->f0 = 0x20;
	g_a85a->f2 = 2;
	g_a85a->f20 = 0;
	g_a85a->fa = x << 8;
	g_a85a->fc = y << 8;
	switch (dir)
	{
	case 0:
		g_a85a->fe = 0;
		g_a85a->f10 = 0xffff;
		break;
	case 1:
		g_a85a->fe = 1;
		g_a85a->f10 = 0;
		break;
	case 2:
		g_a85a->fe = 0;
		g_a85a->f10 = 1;
		break;
	case 3:
		g_a85a->fe = 0xffff;
		g_a85a->f10 = 0;
		break;
	}
	mod6_118C(g_a85a, 0x3890);
}

//===========================================================================
// @12CF8 - contact: smash a class-2 block (class 0x38ae) and stun.
//===========================================================================
void Func12CF8(obj *a, obj *b)
{
	if (b->f0 == 2)
	{
		mod6_120A(a, 0x38ae);
		mod18_09E5(0x25);
		mod7_13E9();
	}
}

//===========================================================================
// @12D27 - spawn object (class 0x38ea); remember spawn row in f3e.
//===========================================================================
void Func12D27(int x, int y)
{
	GetNewObj(0);
	g_a85a->f0 = 0x18;
	g_a85a->f2 = 1;
	g_a85a->f20 = 0;
	g_a85a->fa = x << 8;
	g_a85a->fc = g_a85a->f3e = (y << 8) + 0xff00;
	g_a85a->f10 = 1;
	mod6_118C(g_a85a, 0x38ea);
}

//===========================================================================
// @12D73 - vertical patrol around f3e (no player interaction).
//===========================================================================
void Func12D73(obj *o)
{
	mod6_1517(o, o->f10, 8);
	if ((int)(o->f3e - o->fc) > 0x20)
		o->f10 = 1;
	if ((int)(o->fc - o->f3e) > 0x20)
		o->f10 = 0xffff;
}

//===========================================================================
// @12DAD - spawn object (class 0x3962) offset by a 4-way direction.
//===========================================================================
void Func12DAD(int x, int y, int dir)
{
	GetNewObj(0);
	g_a85a->f0 = 1;
	g_a85a->f2 = 1;
	g_a85a->fa = x << 8;
	g_a85a->f6 = 0;
	g_a85a->fc = y << 8;
	g_a85a->f3e = dir;
	switch (dir)
	{
	case 0:
		g_a85a->fc -= 0x30;
		g_a85a->fa += 0x90;
		g_a85a->f1e = 0x17c;
		break;
	case 1:
		g_a85a->fa += 0x80;
		g_a85a->fc += 0x50;
		g_a85a->f1e = 0x180;
		break;
	case 2:
		g_a85a->fa += 0x90;
		g_a85a->f1e = 0x17e;
		break;
	case 3:
		g_a85a->fc += 0x70;
		g_a85a->fa -= 0x30;
		g_a85a->f1e = 0x182;
		break;
	}
	mod6_118C(g_a85a, 0x3962);
}

//===========================================================================
// @12E58 - spawn a shot (class 0x39bc/0x3980/0x39f8) in o's stored direction.
//===========================================================================
void Func12E58(obj *o)
{
	GetNewObj(1);
	g_a85a->fa = o->fa;
	g_a85a->fc = o->fc;
	g_a85a->f0 = 0x1f;
	g_a85a->f2 = 3;
	switch (o->f3e)
	{
	case 0:
		g_a85a->fe = 0;
		g_a85a->f10 = 0xffff;
		mod6_118C(g_a85a, 0x39bc);
		break;
	case 1:
		g_a85a->fe = 1;
		g_a85a->f10 = 0;
		mod6_118C(g_a85a, 0x3980);
		break;
	case 2:
		g_a85a->fe = 0;
		g_a85a->f10 = 1;
		mod6_118C(g_a85a, 0x39f8);
		break;
	case 3:
		g_a85a->fe = 0xffff;
		g_a85a->f10 = 0;
		mod6_118C(g_a85a, 0x3980);
		break;
	}
	mod18_09E5(0x29);
}

//===========================================================================
// @12F1C - draw.
//===========================================================================
void Func12F1C(obj *o)
{
	mod16_1629(&o->f46, o->fa, o->fc, o->f1e, 0, o->f20);
}

//===========================================================================
// @12F43 - spawn object (class 0x3a34) one row up.
//===========================================================================
void Func12F43(int x, int y)
{
	GetNewObj(0);
	g_a85a->f0 = 0x1e;
	g_a85a->f2 = 1;
	g_a85a->fa = x << 8;
	g_a85a->fc = (y << 8) + 0xff00;
	mod6_118C(g_a85a, 0x3a34);
}

//===========================================================================
// @12F82 - contact: trigger the level-exit when the player hits from above.
//===========================================================================
void Func12F82(obj *a, obj *b)
{
	if (b->f0 == 2 && b->f36 != 0)
	{
		g_7ade = 1;
		mod18_09E5(0x2d);
		mod9_0AE4();
		mod16_0D44();
		g_7af2 = 2;
		a++;
	}
}
