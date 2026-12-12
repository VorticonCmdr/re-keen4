// K4_MOD10.C - Keen 4 game module 10 (actor spawn + behavior routines).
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
	char		pad2a[2];	/* 0x2a-0x2b */
	unsigned	f2c;		/* 0x2c */
	unsigned	f2e;		/* 0x2e */
	unsigned	f30;		/* 0x30 */
	unsigned	f32;		/* 0x32 */
	char		pad34[2];	/* 0x34-0x35 */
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
extern void	rf_0D63(int a,int b,int c,int d,int e,int f);	// mod16:0D63
extern void	mod6_118C(obj *ob,int a);	// mod6:118C (set think/behavior)
extern int	g_1fa0[];			// [0x1fa0] anim-base table
extern int	mod21_0038(void);		// mod21:0038 (random/timer)
extern unsigned	g_a5ce;				// [0xa5ce] tics
extern void	mod18_09E5(int sound);		// mod18:09E5 (SD_PlaySound)
extern void	mod7_13E9(void);		// mod7:13E9
extern void	mod6_1695(obj *a,obj *b,int c);	// mod6:1695
extern void	mod6_1315(obj *ob);		// mod6:1315
extern void	mod8_0D45(obj *ob);		// mod8:0D45
extern void	mod16_1629(int *p,unsigned x,unsigned y,int a,int b,int c);	// mod16:1629
extern void	mod6_120A(obj *ob,int a);	// mod6:120A
extern int	mod6_05F9(obj *ob,int a);	// mod6:05F9
extern void	mod6_149F(obj *ob,int a,int b);	// mod6:149F
extern void	mod6_1517(obj *ob,int a,int b);	// mod6:1517
extern void	mod6_0B49(obj *ob);		// mod6:0B49
extern void	mod6_13FE(obj *ob,int a,int b);	// mod6:13FE
extern int	g_c9a3, g_c9a5;			// [0xc9a3],[0xc9a5]

//===========================================================================
// @0FFD6 - spawn an object of class @0x1dfc at (tilex,tiley).
//===========================================================================
void Func0FFD6(int tilex, int tiley)
{
	GetNewObj(0);
	g_a85a->f0 = 1;
	g_a85a->f2 = 2;
	g_a85a->fa = tilex;
	g_a85a->fc = tiley;
	g_a85a->f1c = (objtype *)0x1dfc;
}

//===========================================================================
// @10004 - if object o is within the active tile window, mark it visible
// (f1c=0x1ece); otherwise hand it to rf_0D63 (off-screen).
// Note: `register obj *o` lands o in DI and reserves SI (Borland pairs si+di
// saves even though SI is unused here) - matching the image's phantom-SI.
//===========================================================================
void Func10004(register obj *o)
{
	if (g_a858->f30 >= o->fa
		&& g_a858->f2c <= o->fa + 5
		&& g_a858->f2e >= o->fc
		&& g_a858->f32 <= o->fc + 4)
		o->f1c = (objtype *)0x1ece;
	else
		rf_0D63(8, 0x3c, o->fa, o->fc, 6, 4);
}

//===========================================================================
// @10061-@10151 - draw sprite helpers (rf_0D63 with a per-actor chunk).
//===========================================================================
void Func10061(obj *o)
{
	rf_0D63(0x0e, 0x3c, o->fa, o->fc, 6, 4);
}

void Func10089(obj *o)
{
	rf_0D63(0x14, 0x3c, o->fa, o->fc, 6, 4);
}

void Func100B1(obj *o)
{
	rf_0D63(0x1a, 0x3c, o->fa, o->fc, 6, 4);
}

void Func100D9(obj *o)
{
	rf_0D63(0x14, 0x3c, o->fa, o->fc, 6, 4);
}

void Func10101(obj *o)
{
	rf_0D63(0x0e, 0x3c, o->fa, o->fc, 6, 4);
}

void Func10129(obj *o)
{
	rf_0D63(0x08, 0x3c, o->fa, o->fc, 6, 4);
}

void Func10151(obj *o)
{
	rf_0D63(0x02, 0x3c, o->fa, o->fc, 6, 4);
}

//===========================================================================
// @10179 - spawn animated object (class 0x1eec), anim frame from g_1fa0[anim].
//===========================================================================
void Func10179(int x, int y, int anim)
{
	GetNewObj(0);
	g_a85a->f6 = 0;
	g_a85a->f20 = 2;
	g_a85a->f0 = 4;
	g_a85a->fa = x << 8;
	g_a85a->fc = y << 8;
	g_a85a->f10 = 0xffff;
	g_a85a->f3e = anim;
	g_a85a->f40 = g_a85a->f1e = g_1fa0[anim];
	g_a85a->f42 = g_a85a->f40 + 2;
	mod6_118C(g_a85a, 0x1eec);
}

//===========================================================================
// @101E2 - spawn object (class 0x1f46).
//===========================================================================
void Func101E2(int x, int y)
{
	GetNewObj(1);
	g_a85a->f6 = 0;
	g_a85a->f20 = 3;
	g_a85a->f0 = 1;
	g_a85a->fa = x << 8;
	g_a85a->fc = y << 8;
	mod6_118C(g_a85a, 0x1f46);
}

//===========================================================================
// @10224 - advance anim frame, wrapping f1e back to f40 at f42.
//===========================================================================
void Func10224(obj *o)
{
	if (++o->f1e == o->f42)
		o->f1e = o->f40;
}

//===========================================================================
// @1023F - spawn object (class 0x1fb8); fe set by sign of mod21_0038().
//===========================================================================
void Func1023F(int x, int y)
{
	GetNewObj(0);
	g_a85a->f0 = 6;
	g_a85a->f2 = 1;
	g_a85a->f20 = 0;
	g_a85a->fa = x << 8;
	g_a85a->fc = (y << 8) + 0xfe8f;
	if (mod21_0038() < 0x80)
		g_a85a->fe = 1;
	else
		g_a85a->fe = 0xffff;
	g_a85a->f10 = 1;
	mod6_118C(g_a85a, 0x1fb8);
}

//===========================================================================
// @102AA - mark object visible (class 0x1ff4) if g_a5ce*8 exceeds the timer.
//===========================================================================
void Func102AA(obj *o)
{
	int v = mod21_0038();

	if ((g_a5ce << 3) > v)
		o->f1c = (objtype *)0x1ff4;
}

//===========================================================================
// @102D2 - spawn object (class 0x2012); fe set by sign of mod21_0038().
//===========================================================================
void Func102D2(int x, int y)
{
	GetNewObj(0);
	g_a85a->f0 = 5;
	g_a85a->f2 = 1;
	g_a85a->f20 = 2;
	g_a85a->fa = x << 8;
	g_a85a->fc = (y << 8) + 0xff8f;
	if (mod21_0038() < 0x80)
		g_a85a->fe = 1;
	else
		g_a85a->fe = 0xffff;
	g_a85a->f10 = 1;
	mod6_118C(g_a85a, 0x2012);
}

//===========================================================================
// @1033D - occasionally turn to face the player (class 0x204e) + play sound.
//===========================================================================
void Func1033D(obj *o)
{
	if (mod21_0038() < 0x10)
	{
		if (o->fa < g_a858->fa)
			o->fe = 1;
		else
			o->fe = 0xffff;
		o->f1c = (objtype *)0x204e;
		mod18_09E5(0x2e);
	}
}

//===========================================================================
// @1037A - spawn child object (class 0x20a8) below the source object.
//===========================================================================
void Func1037A(obj *src)
{
	GetNewObj(1);
	g_a85a->f0 = 1;
	g_a85a->f2 = 3;
	g_a85a->f20 = 0;
	g_a85a->fa = src->fa;
	g_a85a->fc = src->f28 - 0x80;
	mod6_118C(g_a85a, 0x20a8);
}

//===========================================================================
// @103BE - contact handler: react to object b's class.
//===========================================================================
void Func103BE(obj *a, obj *b)
{
	if (b->f0 == 2)
	{
		mod7_13E9();
		return;
	}
	if (b->f0 == 3)
	{
		if (mod21_0038() < 0x80)
			mod6_1695(a, b, 0x206c);
		else
			mod6_1695(a, b, 0x208a);
		a->f18 = 0xffe8;
		a->f16 = a->fe << 3;
	}
}

//===========================================================================
// @10417 - spawn object (class 0x20e4).
//===========================================================================
void Func10417(int x, int y)
{
	GetNewObj(0);
	g_a85a->f0 = 9;
	g_a85a->f2 = 1;
	g_a85a->f20 = 0;
	g_a85a->fa = x << 8;
	g_a85a->fc = (y << 8) + 0xff0f;
	g_a85a->fe = 1;
	g_a85a->f10 = 1;
	mod6_118C(g_a85a, 0x20e4);
}

//===========================================================================
// @10465 - face the player then run mod6_1315.
//===========================================================================
void Func10465(obj *o)
{
	if (g_a858->fa < o->fa)
		o->fe = 0xffff;
	else
		o->fe = 1;
	mod6_1315(o);
}

//===========================================================================
// @10490 - contact handler keyed on object b's class.
//===========================================================================
void Func10490(register obj *a, obj *b)
{
	a++;
	if (b->f0 == 3)
	{
		mod8_0D45(b);
		return;
	}
	if (b->f0 == 2)
		mod7_13E9();
}

//===========================================================================
// @104BE - animated/flashing behavior with a 3-step counter and sounds, then
// draw via mod16_1629.
//===========================================================================
void Func104BE(obj *o)
{
	if (o->f3a != 0)
		o->f18 = 0;
	if (o->f36 != 0)
	{
		o->f18 = 0;
		if (++o->f3e == 3)
		{
			o->f3e = 0;
			o->f18 = 0xffbc;
			mod18_09E5(0x10);
		}
		else
		{
			mod18_09E5(0x1c);
			o->f18 = 0xffd8;
		}
	}
	mod16_1629(&o->f46, o->fa, o->fc, o->f1e, 0, o->f20);
}

//===========================================================================
// @1052F - spawn object (class 0x2120).
//===========================================================================
void Func1052F(int x, int y)
{
	GetNewObj(0);
	g_a85a->f0 = 8;
	g_a85a->f2 = 1;
	g_a85a->f20 = 2;
	g_a85a->fa = x << 8;
	g_a85a->fc = (y << 8) + 0xff8f;
	g_a85a->fe = 1;
	g_a85a->f10 = 1;
	mod6_118C(g_a85a, 0x2120);
}

//===========================================================================
// @1057D - set object class field to 0x1b.
//===========================================================================
void Func1057D(obj *o)
{
	o->f0 = 0x1b;
}

//===========================================================================
// @1058B - spawn object (class 0x21b6) facing the player.
//===========================================================================
void Func1058B(int x, int y)
{
	GetNewObj(1);
	g_a85a->f0 = 0x1b;
	g_a85a->f2 = 1;
	g_a85a->f20 = 2;
	g_a85a->fa = x << 8;
	g_a85a->fc = (y << 8) + 0xff0f;
	if (g_a85a->fa < g_a858->fa)
		g_a85a->fe = 1;
	else
		g_a85a->fe = 0xffff;
	g_a85a->f10 = 1;
	mod6_118C(g_a85a, 0x21b6);
}

//===========================================================================
// @105F9 - death handler: convert a to a corpse (0x213e) and spawn 4 gibs.
//===========================================================================
void Func105F9(obj *a, obj *b)
{
	if (b->f0 == 3 || b->f0 == 2)
	{
		if (b->f0 == 3)
			mod8_0D45(b);
		a->f0 = 1;
		a->f2 = 3;
		mod6_120A(a, 0x213e);

		GetNewObj(1);
		g_a85a->f0 = 0x1b;
		g_a85a->f2 = 1;
		g_a85a->fa = a->fa;
		g_a85a->fc = a->fc - 0x80;
		if (a->fa < g_a858->fa)
			g_a85a->fe = 1;
		else
			g_a85a->fe = 0xffff;
		g_a85a->f10 = 1;
		mod6_118C(g_a85a, 0x21b6);

		GetNewObj(1);
		g_a85a->f0 = 1;
		g_a85a->f2 = 3;
		g_a85a->fa = a->fa;
		g_a85a->fc = a->fc;
		g_a85a->f16 = 0xffe4;
		g_a85a->f18 = 0xffd8;
		mod6_118C(g_a85a, 0x215c);

		GetNewObj(1);
		g_a85a->f0 = 1;
		g_a85a->f2 = 3;
		g_a85a->fa = a->fa;
		g_a85a->fc = a->fc;
		g_a85a->f16 = 0x1c;
		g_a85a->f18 = 0xffd8;
		mod6_118C(g_a85a, 0x217a);

		GetNewObj(1);
		g_a85a->f0 = 1;
		g_a85a->f2 = 3;
		g_a85a->fa = a->fa;
		g_a85a->fc = a->fc;
		g_a85a->f16 = 0;
		g_a85a->f18 = 0xffc8;
		mod6_118C(g_a85a, 0x2198);
	}
}

//===========================================================================
// @1074B - face player; if far enough below and flag set, become class 0x224c.
//===========================================================================
void Func1074B(register obj *o)
{
	if (o->fa < g_a858->fa)
		o->fe = 1;
	else
		o->fe = 0xffff;
	if (o->f28 >= g_a858->f28 + 0x300
		&& g_a858->f36 != 0
		&& mod6_05F9(o, 0x224c) != 0)
	{
		o->f1c = (objtype *)0x224c;
		o->f6 = 2;
		o->f18 = 0xfff8;
		o->f3e = 0;
	}
}

//===========================================================================
// @107A9 - face/aim at player, play directional move sounds.
//===========================================================================
void Func107A9(obj *o)
{
	if (o->f3e == 0)
	{
		if (o->fa < g_a858->fa)
			o->fe = 1;
		else
			o->fe = 0xffff;
		mod6_149F(o, o->fe, 0x10);
		if (o->fc < g_a858->fc)
		{
			mod6_1517(o, 1, 0x10);
			return;
		}
	}
	mod6_1517(o, 0xffff, 0x10);
}

//===========================================================================
// @10812 - contact: stun (class 2) or convert to 0x22e2 (class 3).
//===========================================================================
void Func10812(obj *a, obj *b)
{
	if (b->f0 == 2)
	{
		mod7_13E9();
		return;
	}
	if (b->f0 == 3)
	{
		a->f16 = 0;
		a->f6 = 1;
		mod6_1695(a, b, 0x22e2);
	}
}

//===========================================================================
// @1084C - contact: convert to 0x22e2 on class 3.
//===========================================================================
void Func1084C(obj *a, obj *b)
{
	if (b->f0 == 3)
	{
		a->f16 = 0;
		mod6_1695(a, b, 0x22e2);
	}
}

//===========================================================================
// @10873 - walk/turn behavior: reverse at blocked edges, maybe trigger 0x224c.
//===========================================================================
void Func10873(obj *o)
{
	if (o->fe == 1 && o->f3c != 0)
	{
		o->fa -= o->f12;
		o->fe = 0xffff;
		o->f8 = mod21_0038() >> 5;
		mod6_120A(o, (int)o->f1c);
	}
	else if (o->fe == -1 && o->f38 != 0)
	{
		o->fa -= o->f12;
		o->fe = 1;
		o->f8 = mod21_0038() >> 5;
		mod6_120A(o, (int)o->f1c);
	}
	if (o->f36 == 0)
	{
		o->f18 = 0xfff0;
		o->f6 = 2;
		mod6_120A(o, 0x224c);
	}
	mod16_1629(&o->f46, o->fa, o->fc, o->f1e, 0, o->f20);
}

//===========================================================================
// @10917 - draw; switch to class 0x21d4 while flag f36 set.
//===========================================================================
void Func10917(obj *o)
{
	if (o->f36 != 0)
		mod6_120A(o, 0x21d4);
	mod16_1629(&o->f46, o->fa, o->fc, o->f1e, 0, o->f20);
}

//===========================================================================
// @10951 - draw; clear f16/f18 while flag f36 set.
//===========================================================================
void Func10951(obj *o)
{
	if (o->f36 != 0)
		o->f16 = o->f18 = 0;
	mod16_1629(&o->f46, o->fa, o->fc, o->f1e, 0, o->f20);
}

//===========================================================================
// @10986 - main walk/aim/attack behavior.
//===========================================================================
void Func10986(obj *o)
{
	int save;

	if (o->f3a != 0 || o->f36 != 0)
		if (o->f3e == 0)
			o->f3e++;
	if ((o->f38 != 0 && o->f16 < 0) || (o->f3c != 0 && o->f16 > 0))
	{
		o->f16 = 0;
		o->fe = -o->fe;
	}
	if (o->f36 == 1 && g_a858->f28 - o->f28 < 0x80)
	{
		save = (int)o->f1c;
		o->f6 = 1;
		mod6_120A(o, 0x21d4);
		g_c9a5 = 0;
		g_c9a3 = 0x80;
		mod6_0B49(o);
		if (o->f36 == 0)
		{
			o->f6 = 2;
			mod6_120A(o, save);
		}
		return;
	}
	if (o->f3a == 0 && o->f36 == 0)
		o->f3e = 0;
	mod16_1629(&o->f46, o->fa, o->fc, o->f1e, 0, o->f20);
}

//===========================================================================
// @10A60 - spawn object (class 0x2378).
//===========================================================================
void Func10A60(int x, int y)
{
	GetNewObj(0);
	g_a85a->f0 = 0xa;
	g_a85a->f2 = 1;
	g_a85a->f20 = 0;
	g_a85a->fa = x << 8;
	g_a85a->fc = (y << 8) + 0xfe8f;
	if (mod21_0038() < 0x80)
		g_a85a->fe = 1;
	else
		g_a85a->fe = 0xffff;
	g_a85a->f10 = 1;
	mod6_118C(g_a85a, 0x2378);
}

//===========================================================================
// @10ACB - face the player (<=).
//===========================================================================
void Func10ACB(obj *o)
{
	if (o->fa > g_a858->fa)
		o->fe = 0xffff;
	else
		o->fe = 1;
}

//===========================================================================
// @10AEE - contact: convert to 0x23f0 (class 3) or stun (class 2).
//===========================================================================
void Func10AEE(obj *a, obj *b)
{
	if (b->f0 == 3)
	{
		mod6_1695(a, b, 0x23f0);
		return;
	}
	if (b->f0 == 2)
		mod7_13E9();
}

//===========================================================================
// @10B1A - contact: convert to 0x23f0 on class 3.
//===========================================================================
void Func10B1A(obj *a, obj *b)
{
	if (b->f0 == 3)
		mod6_1695(a, b, 0x23f0);
}

//===========================================================================
// @10B39 - spawn object (class 0x2486) with random x and y directions.
//===========================================================================
void Func10B39(int x, int y)
{
	GetNewObj(0);
	g_a85a->f0 = 0xb;
	g_a85a->f2 = 1;
	g_a85a->f20 = 0;
	g_a85a->fa = x << 8;
	g_a85a->fc = y << 8;
	if (mod21_0038() < 0x80)
		g_a85a->fe = 1;
	else
		g_a85a->fe = 0xffff;
	if (mod21_0038() < 0x80)
		g_a85a->f10 = 1;
	else
		g_a85a->f10 = 0xffff;
	mod6_118C(g_a85a, 0x2486);
}

//===========================================================================
// @10BB9 - randomly flip x/y direction, then move.
//===========================================================================
void Func10BB9(obj *o)
{
	if (mod21_0038() < g_a5ce)
		o->fe = -o->fe;
	if (o->f10 == -1 && mod21_0038() < g_a5ce)
		o->f10 = 1;
	if (o->f10 == 1 && mod21_0038() < g_a5ce * 2)
		o->f10 = -o->f10;
	mod6_13FE(o, o->fe, 0x14);
	mod6_1517(o, o->f10, 0x14);
}

//===========================================================================
// @10C29 - contact: apply directional knockback from object b, then remove b.
//===========================================================================
void Func10C29(obj *a, obj *b)
{
	if (b->f0 == 2)
		mod7_13E9();
	if (b->f0 == 3)
	{
		if (b->fe == 1)
			a->f16 = 0x14;
		else if (b->fe == -1)
			a->f16 = 0xffec;
		else if (b->f10 == 1)
			a->f18 = 0x14;
		else if (b->f10 == -1)
			a->f18 = 0xffec;
		mod8_0D45(b);
	}
}

//===========================================================================
// @10C82 - contact: if b is one of three classes, convert a to 0x24c2.
//===========================================================================
void Func10C82(obj *a, obj *b)
{
	if ((int)b->f1c == 0x110c || (int)b->f1c == 0x112a || (int)b->f1c == 0x1148)
	{
		mod6_120A(a, 0x24c2);
		mod18_09E5(0x16);
		a->f0 = 1;
	}
}

//===========================================================================
// @10CC3 - set reverse/fall state.
//===========================================================================
void Func10CC3(obj *o)
{
	o->f10 = 0xffff;
	o->f18 = 0xfff0;
	g_c9a3 = 0xff70;
}

//===========================================================================
// @10CDD - landing/move behavior then draw.
//===========================================================================
void Func10CDD(obj *o)
{
	if (o->f3a != 0)
	{
		o->f18 = 8;
		o->f10 = 1;
	}
	if (o->f36 != 0 && o->f38 == 0 && o->f3c == 0)
	{
		o->fc += 0x80;
		mod6_120A(o, 0x24e0);
	}
	if (o->f3c != 0)
	{
		o->f16 = 0;
		o->fe = 0xffff;
	}
	if (o->f38 != 0)
	{
		o->f16 = 0;
		o->fe = 1;
	}
	mod16_1629(&o->f46, o->fa, o->fc, o->f1e, 0, o->f20);
}
