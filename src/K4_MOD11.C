// K4_MOD11.C - Keen 4 game module 11 (actor spawn + behavior routines).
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
extern void	mod6_1695(obj *a,obj *b,int c);	// mod6:1695
extern void	mod6_13FE(obj *ob,int a,int b);	// mod6:13FE
extern int	mod6_1260(obj *ob);		// mod6:1260
extern void	mod6_1296(obj *ob);		// mod6:1296
extern int	g_a5ca;				// [0xa5ca] (low word, int view)
extern long	g_time;				// [0xa5ca] 32-bit tic counter
extern obj	*g_7af0;			// [0x7af0]
extern void	mod16_183E(int *h);		// mod16:183E free masked sprite
int		abs(int v);

//===========================================================================

//===========================================================================
// @10D58 - spawn object (class 0x26de), random initial facing.
//===========================================================================
void Func10D58(int x, int y)
{
	GetNewObj(0);
	g_a85a->f0 = 0xc;
	g_a85a->f2 = 1;
	g_a85a->f20 = 0;
	g_a85a->fa = x << 8;
	g_a85a->fc = (y << 8) + 0x8f;
	if (mod21_0038() < 0x80)
		g_a85a->fe = 1;
	else
		g_a85a->fe = 0xffff;
	g_a85a->f10 = 1;
	mod6_118C(g_a85a, 0x26de);
}

//===========================================================================
// @10DC3 - if player is to the right, face right and switch to class 0x26de.
//===========================================================================
void Func10DC3(obj *o)
{
	if (g_a858->fa > o->fa)
	{
		o->fe = 1;
		o->f1c = (objtype *)0x26de;
	}
}

//===========================================================================
// @10DE3 - face the player horizontally.
//===========================================================================
void Func10DE3(obj *o)
{
	if (g_a858->fa > o->fa)
		o->fe = 1;
	else
		o->fe = 0xffff;
}

//===========================================================================
// @10E06 - if player is to the left, face left and switch to class 0x26de.
//===========================================================================
void Func10E06(obj *o)
{
	if (g_a858->fa < o->fa)
	{
		o->fe = 0xffff;
		o->f1c = (objtype *)0x26de;
	}
}

//===========================================================================
// @10E26 - aim behavior: pick class by player range, fire when lined up.
//===========================================================================
void Func10E26(obj *o)
{
	int	dx;
	int	dy;

	dx = g_a858->fa - o->fa;
	dy = g_a858->f28 - o->f28;
	if (dx < -768 || dx > 0x300)
	{
		if (mod21_0038() < 6)
		{
			o->f1c = (objtype *)0x26fc;
			return;
		}
	}
	if (dy < -256 || dy > 0x100)
		return;
	if ((o->fe == 1 && dx > 0x80 && dx < 0x180) ||
	    (o->fe == -1 && dx < -0x80 && dx > -512))
	{
		mod18_09E5(5);
		o->f1c = (objtype *)0x27ec;
	}
}

//===========================================================================
// @10EAF - contact: push a class-3 object (class 0x2882).
//===========================================================================
void Func10EAF(obj *a, obj *b)
{
	if (b->f0 == 3)
		mod6_1695(a, b, 0x2882);
}

//===========================================================================
// @10ECE - contact with the player (class 2): block unless facing away.
//===========================================================================
void Func10ECE(obj *a, obj *b)
{
	if (b->f0 == 2)
	{
		if ((a->fe == 1 && a->fa > b->fa) ||
		    (a->fe == -1 && a->fa < b->fa))
			;
		else
			mod7_13E9();
	}
	else
	{
		Func10EAF(a, b);
	}
}

//===========================================================================
// @10F14 - spawn object (class 0x28a0).
//===========================================================================
void Func10F14(int x, int y)
{
	GetNewObj(0);
	g_a85a->f0 = 0xd;
	g_a85a->f2 = 1;
	g_a85a->f20 = 2;
	g_a85a->fa = x << 8;
	g_a85a->fc = y << 8;
	g_a85a->f10 = g_a85a->fe = 1;
	mod6_118C(g_a85a, 0x28a0);
}

//===========================================================================
// @10F5E - wander, occasionally re-face; attack when the player is close.
//===========================================================================
void Func10F5E(obj *o)
{
	if (mod21_0038() < g_a5ce)
		o->fe = (o->fa > g_a858->fa) ? 0xffff : 1;
	mod6_13FE(o, o->fe, 0xa);
	if (g_a858->f28 < o->f28 || (int)(g_a858->f24 - o->f28) > 0x400)
		return;
	if (o->f22 < g_a858->f26 && o->f26 > g_a858->f22)
		o->f1c = (objtype *)0x28fa;
}

//===========================================================================
// @10FCA - move; when the sprite reaches a tile edge, reverse (via g_c9a5).
//===========================================================================
void Func10FCA(obj *o)
{
	mod6_13FE(o, o->fe, 0xa);
	if (g_c9a5 < 0)
	{
		if ((int)((o->fa & 0x7f) + g_c9a5) <= 0)
		{
			g_c9a5 = -(o->fa & 0x7f);
			o->f1c = (objtype *)0x2936;
		}
	}
	if (g_c9a5 > 0)
	{
		if ((o->fa & 0x7f) + g_c9a5 >= 0x80)
		{
			g_c9a5 = 0x80 - (o->fa & 0x7f);
			o->f1c = (objtype *)0x2936;
		}
	}
}

//===========================================================================
// @11033 - animate: bounce off a side wall, then draw.
//===========================================================================
void Func11033(obj *o)
{
	if (o->f3c != 0)
	{
		o->f16 = 0;
		o->fe = 0xffff;
	}
	else if (o->f38 != 0)
	{
		o->f16 = 0;
		o->fe = 1;
	}
	mod16_1629(&o->f46, o->fa, o->fc, o->f1e, 0, o->f20);
}

//===========================================================================
// @1107C - spawn object (class 0x2a44) offset from o.
//===========================================================================
void Func1107C(obj *o)
{
	GetNewObj(1);
	g_a85a->f0 = 0x19;
	g_a85a->f2 = 3;
	g_a85a->f6 = 0;
	g_a85a->fa = o->fa + 0x100;
	g_a85a->fc = o->fc + 0x100;
	mod6_118C(g_a85a, 0x2a44);
	mod18_09E5(0x27);
}

//===========================================================================
// @110CF - contact: push a class-2 object (class 0x28be).
//===========================================================================
void Func110CF(obj *a, obj *b)
{
	if (b->f0 == 2)
		mod6_120A(a, 0x28be);
}

//===========================================================================
// @110ED - spawn object (class 0x2af8), random facing.
//===========================================================================
void Func110ED(int x, int y)
{
	GetNewObj(0);
	g_a85a->f0 = 0xe;
	g_a85a->f2 = 1;
	g_a85a->f20 = 2;
	g_a85a->fa = x << 8;
	g_a85a->fc = (y << 8) + 0xfe00;
	if (mod21_0038() < 0x80)
		g_a85a->fe = 1;
	else
		g_a85a->fe = 0xffff;
	g_a85a->f10 = 1;
	g_a85a->f40 = 8;
	mod6_118C(g_a85a, 0x2af8);
}

//===========================================================================
// @1115D - aim behavior: occasionally re-face / change class; fire when
//          the player is level and in front.
//===========================================================================
void Func1115D(obj *o)
{
	int	dx;
	int	dy;

	if (mod21_0038() < 0x20)
		o->fe = (g_a858->fa < o->fa) ? 0xffff : 1;
	if (mod21_0038() < 8)
	{
		o->f1c = (objtype *)0x2b70;
		return;
	}
	if (mod21_0038() > 0x40)
		return;
	dx = g_a858->fa - o->fa;
	dy = g_a858->fc - o->fc;
	if (dy < -256 || dy > 0x100)
		return;
	if ((o->fe == 1 && dx > 0) || (o->fe == -1 && dx < 0))
	{
		o->f1c = (objtype *)0x2b70;
		mod18_09E5(0x21);
	}
}

//===========================================================================
// @111F6 - fire a shot (class 0x2cd8) in o's facing direction.
//===========================================================================
void Func111F6(obj *o)
{
	GetNewObj(1);
	g_a85a->f2 = 3;
	g_a85a->f0 = 0xe;
	g_a85a->fc = o->fc + 0x80;
	g_a85a->f18 = 0xfff8;
	if (o->fe == 1)
	{
		g_a85a->f16 = 0x30;
		g_a85a->fa = o->fa + 0x200;
		g_a85a->fe = 1;
	}
	else
	{
		g_a85a->f16 = 0xffd0;
		g_a85a->fa = o->fa - 0x100;
		g_a85a->fe = 0xffff;
	}
	mod6_118C(g_a85a, 0x2cd8);
	o->f4 = 1;
}

//===========================================================================
// @1126E - mark o for its next state.
//===========================================================================
void Func1126E(obj *o)
{
	o->f8 = 4;
	o->f4 = 1;
}

//===========================================================================
// @11282 - contact: eat a class-3 item, or stop against a class-2 block.
//===========================================================================
void Func11282(obj *a, obj *b)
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
// @112B0 - animate: land/stop on floor, convert on side contact, draw.
//===========================================================================
void Func112B0(obj *o)
{
	if (o->f38 != 0 || o->f3c != 0)
		o->f16 = 0;
	if (o->f36 != 0)
	{
		mod18_09E5(0x28);
		mod6_120A(o, 0x2d14);
	}
	mod16_1629(&o->f46, o->fa, o->fc, o->f1e, 0, o->f20);
}

//===========================================================================
// @11307 - ballistic arc in f3e (clamped), drawn relative to fc.
//===========================================================================
void Func11307(obj *o)
{
	o->f3e = o->f3e + o->f40 * (int)g_a5ce;
	if (o->f3e > 0)
	{
		o->f3e = 0;
		o->f40 = 0xfff8;
	}
	else if (o->f3e < -256)
	{
		o->f3e = 0xff00;
		o->f40 = 8;
	}
	mod16_1629(&o->f46, o->fa, o->fc + o->f3e, o->f1e, 0, 0);
}

//===========================================================================
// @11362 - knockback: shove o opposite its facing on the matching contact,
//          randomize its stun timer, then fall (Func11307).
//===========================================================================
void Func11362(obj *o)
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
	else if (o->f36 == 0)
	{
		o->fa -= o->f12 * 2;
		o->fe = -o->fe;
		o->f8 = mod21_0038() >> 5;
		mod6_120A(o, (int)o->f1c);
	}
	Func11307(o);
}

//===========================================================================
// @11404 - spawn object (class 0x2e9a), random facing and phase.
//===========================================================================
void Func11404(int x, int y)
{
	GetNewObj(0);
	g_a85a->f0 = 0x10;
	g_a85a->f2 = 1;
	g_a85a->f20 = 2;
	g_a85a->fa = x << 8;
	g_a85a->fc = y << 8;
	if (mod21_0038() < 0x80)
		g_a85a->fe = 1;
	else
		g_a85a->fe = 0xffff;
	g_a85a->f10 = 1;
	mod6_118C(g_a85a, 0x2e9a);
	g_a85a->f1a = mod21_0038() / 0x20;
}

//===========================================================================
// @1147E - spawn object (class 0x2ef4) three tiles up.
//===========================================================================
void Func1147E(int x, int y)
{
	GetNewObj(0);
	g_a85a->f0 = 0x11;
	g_a85a->f2 = 1;
	g_a85a->f20 = 0;
	g_a85a->fa = x << 8;
	g_a85a->fc = (y - 3) << 8;
	mod6_118C(g_a85a, 0x2ef4);
}

//===========================================================================
// @114C2 - face away from the player.
//===========================================================================
void Func114C2(obj *o)
{
	if (o->fa > g_a858->fa)
		o->fe = 0xffff;
	else
		o->fe = 1;
}

//===========================================================================
// @114E5 - contact with a class-0x10 object: run a hit counter, and on the
//          11th hit erupt into four class-0x2e22 shards and clear every
//          class-0x10 object on the field.
//===========================================================================
void Func114E5(obj *a, obj *b)
{
	obj	*p;

	if (b->f0 != 0x10)
		return;
	if (a->f3e != g_a5ca)
	{
		a->f3e = g_a5ca;
		a->f40 = 0;
	}
	if (++a->f40 != 0xb)
		return;
	mod18_09E5(0x2d);
	a->fc -= 0x500;
	a->f0 = 0x11;
	mod6_120A(a, 0x2ef4);
	GetNewObj(1);
	g_a85a->fa = a->fa - 0x80;
	g_a85a->fc = a->fc + 0x100;
	g_a85a->f20 = 3;
	mod6_118C(g_a85a, 0x2e22);
	GetNewObj(1);
	g_a85a->fa = a->fa + 0x100;
	g_a85a->fc = a->fc + 0x180;
	g_a85a->f20 = 3;
	mod6_118C(g_a85a, 0x2e22);
	GetNewObj(1);
	g_a85a->fa = a->fa + 0x280;
	g_a85a->fc = a->fc + 0x100;
	g_a85a->f20 = 3;
	mod6_118C(g_a85a, 0x2e22);
	GetNewObj(1);
	g_a85a->fa = a->fa;
	g_a85a->fc = a->fc - 0x80;
	g_a85a->f20 = 3;
	mod6_118C(g_a85a, 0x2e22);
	for (p = g_a858->next; p != 0; p = p->next)
		if (p->f0 == 0x10)
			mod4_1E7D(p);
}

//===========================================================================
// @1162B - empty contact (advance both object pointers, no effect).
//===========================================================================
void Func1162B(obj *a, obj *b)
{
	a++;
	b++;
}

//===========================================================================
// @1163C - spawn object (class 0x2f12).
//===========================================================================
void Func1163C(int x, int y)
{
	GetNewObj(0);
	g_a85a->f0 = 0xf;
	g_a85a->f2 = 1;
	g_a85a->f20 = 0;
	g_a85a->fa = x << 8;
	g_a85a->fc = (y << 8) - 0x80;
	g_a85a->f10 = 1;
	g_a85a->fe = 0;
	mod6_118C(g_a85a, 0x2f12);
}

//===========================================================================
// @1168A - class-3 contact: stash the old class in f44 and morph to 0x21.
//===========================================================================
void Func1168A(obj *a, obj *b)
{
	if (b->f0 != 3)
		return;
	a->f3e = 0;
	a->f40 = 0;
	a->f42 = 0;
	a->f44 = a->f0;
	mod8_0D45(b);
	mod6_120A(a, 0x2f8a);
	a->f0 = 0x21;
	a->f18 -= 0x20;
}

//===========================================================================
// @116D0 - main think: when not wedged against a wall, chase the player or
//          pick a random heading, choose the matching sprite, then draw.
//===========================================================================
void Func116D0(obj *o)
{
	int	dy;

	if (o->f3a != 0)
		o->f18 = 0;
	if (o->f36 != 0)
	{
		o->f40++;
		if (mod6_1260(o) != 0)
			mod18_09E5(0x10);
		o->f18 = 0xffce;
		if (g_7af0 == o)
		{
			o->f40 = 0;
			if (g_a858->f22 < o->f22 - 0x40)
				o->fe = 0xffff;
			else if (g_a858->f26 > o->f26 + 0x40)
				o->fe = 1;
			else
				o->fe = 0;
			o->f16 = o->fe * 0x18;
		}
		else if (o->f40 <= 2 || o->f3e == 0)
		{
			o->f3e = 1;
			o->fe = o->f16 = 0;
			mod6_120A(o, 0x2f12);
		}
		else
		{
			o->f3e = 0;
			dy = mod21_0038();
			if (dy < 0x64)
				o->fe = 0xffff;
			else if (dy < 0xc8)
				o->fe = 1;
			else
				o->fe = 0;
			o->f16 = o->fe * 0x18;
		}
		if (o->fe != 0)
			mod6_120A(o, 0x2f4e);
		else
			mod6_120A(o, 0x2f12);
	}
	if (o->f38 != 0 || o->f3c != 0)
	{
		o->fe = -o->fe;
		o->f16 = -o->f16;
	}
	mod16_1629(&o->f46, o->fa, o->fc, o->f1e, 0, o->f20);
}

//===========================================================================
// @1181A - spawn object (class 0x3002), random facing and timer.
//===========================================================================
void Func1181A(int x, int y)
{
	GetNewObj(0);
	g_a85a->f0 = 0x12;
	g_a85a->f2 = 1;
	g_a85a->f20 = 2;
	g_a85a->fa = x << 8;
	g_a85a->fc = y << 8;
	if (mod21_0038() < 0x80)
		g_a85a->fe = 1;
	else
		g_a85a->fe = 0xffff;
	g_a85a->f10 = 1;
	g_a85a->f8 = mod21_0038() / 0x40;
	mod6_118C(g_a85a, 0x3002);
}

//===========================================================================
// @11894 - aim: face the player, fire when level and in range, otherwise
//          set a horizontal lunge speed scaled by distance.
//===========================================================================
void Func11894(obj *o)
{
	int	dx;
	int	dy;

	if (o->fa > g_a858->fa)
		o->fe = 0xffff;
	else
		o->fe = 1;
	dx = g_a858->fa - o->fa;
	dy = g_a858->fc - o->fc;
	if (dy >= -256 && dy <= 0x100 &&
	    ((o->fe == 1 && dx > -0x20 && dx < 0x180) ||
	     (o->fe == -1 && dx < 0x20 && dx > -0x200)))
	{
		mod18_09E5(0x20);
		o->f1c = (objtype *)0x303e;
		return;
	}
	if (abs(dx) > 0x300)
	{
		o->f16 = o->fe << 5;
		o->f18 = 0xffe0;
	}
	else
	{
		o->f16 = (o->fe << 5) / 2;
		o->f18 = 0xfff0;
	}
}

//===========================================================================
// @1194E - class-3 contact: deliver a hit (class 0x312e) and recoil upward.
//===========================================================================
void Func1194E(obj *a, obj *b)
{
	if (b->f0 != 3)
		return;
	mod6_1695(a, b, 0x312e);
	a->f18 -= 0x10;
}

//===========================================================================
// @11974 - contact: stop against a class-2 block when moving into it,
//          otherwise defer to the class-3 hit handler.
//===========================================================================
void Func11974(obj *a, obj *b)
{
	if (b->f0 == 2)
	{
		if ((a->fe == 1 && g_a858->fa > a->fa) ||
		    (a->fe == -1 && g_a858->fa < a->fa))
			mod7_13E9();
		return;
	}
	Func1194E(a, b);
}

//===========================================================================
// @119C2 - animate: step the walk cycle when grounded, then draw.
//===========================================================================
void Func119C2(obj *o)
{
	if (o->f36 != 0)
		mod6_120A(o, 0x3020);
	mod16_1629(&o->f46, o->fa, o->fc, o->f1e, 0, o->f20);
}

//===========================================================================
// @119FC - spawn object (class 0x316a) with an initial heading (0-3).
//===========================================================================
void Func119FC(int x, int y, int dir)
{
	GetNewObj(0);
	g_a85a->f0 = 0x14;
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
	mod6_118C(g_a85a, 0x316a);
}

//===========================================================================
// @11A96 - clip the object's motion (g_c9a5 horizontal, g_c9a3 vertical)
//          against solid (0x1f) tiles in whichever direction it is heading,
//          reversing or stopping it at a wall.
//===========================================================================
void Func11A96(obj *o)
{
	unsigned	t;
	unsigned	tile;

	g_c9a5 = o->fe * 0xc * g_a5ce;
	g_c9a3 = o->f10 * 0xc * g_a5ce;
	if (o->fe == 1)
	{
		t = o->f26 + g_c9a5;
		tile = t >> 8;
		if (o->f30 != tile)
		{
			if (*((unsigned far *)MK_FP(g_a86d, (g_c9a7[o->f2e] >> 1) << 1) + tile) == 0x1f)
			{
				o->fe = 0xffff;
				g_c9a5 -= t & 0xff;
			}
		}
	}
	else if (o->fe == -1)
	{
		t = o->f22 + g_c9a5;
		tile = t >> 8;
		if (o->f2c != tile)
		{
			if (*((unsigned far *)MK_FP(g_a86d, (g_c9a7[o->f2e] >> 1) << 1) + tile) == 0x1f)
			{
				o->fe = 1;
				g_c9a5 += 0x100 - (t & 0xff);
			}
		}
	}
	else if (o->f10 == 1)
	{
		t = o->f28 + g_c9a3;
		tile = t >> 8;
		if (o->f32 != tile)
		{
			if (*((unsigned far *)MK_FP(g_a86d, (g_c9a7[tile] >> 1) << 1) + o->f2c) == 0x1f)
			{
				if (*((unsigned far *)MK_FP(g_a86d, (g_c9a7[tile - 2] >> 1) << 1) + o->f2c) == 0x1f)
				{
					g_c9a3 = 0;
					o->f4 = 1;
				}
				else
				{
					o->f10 = 0xffff;
					g_c9a3 -= t & 0xff;
				}
			}
		}
	}
	else if (o->f10 == -1)
	{
		t = o->f24 + g_c9a3;
		tile = t >> 8;
		if (o->f2e != tile)
		{
			if (*((unsigned far *)MK_FP(g_a86d, (g_c9a7[tile] >> 1) << 1) + o->f2c) == 0x1f)
			{
				if (*((unsigned far *)MK_FP(g_a86d, (g_c9a7[tile + 2] >> 1) << 1) + o->f2c) == 0x1f)
				{
					g_c9a3 = 0;
					o->f4 = 1;
				}
				else
				{
					o->f10 = 1;
					g_c9a3 += 0x100 - (t & 0xff);
				}
			}
		}
	}
}

//===========================================================================
// @11CA8 - draw a turret: body sprite plus a directional muzzle flash that
//          blinks on a 4-tic cadence, freeing the off-direction sprites.
//===========================================================================
void Func11CA8(obj *o)
{
	int	blink;

	mod16_1629(&o->f46, o->fa, o->fc, o->f1e, 0, o->f20);
	blink = (int)(g_time >> 2) & 1;
	if (o->fe == 1)
	{
		mod16_1629(&o->f40, o->fa - 0x10, o->fc + 0x30, blink + 0x1e5, 0, 0);
		if (o->f42 != 0)
			mod16_183E(&o->f42);
	}
	else if (o->fe == -1)
	{
		if (o->f40 != 0)
			mod16_183E(&o->f40);
		mod16_1629(&o->f42, o->fa + 0x300, o->fc + 0x50, blink + 0x1e5, 0, 1);
	}
	else if (o->f10 == -1)
	{
		mod16_1629(&o->f40, o->fa + 0x20, o->fc + 0x90, blink + 0x1e9, 0, 0);
		mod16_1629(&o->f42, o->fa + 0x2e0, o->fc + 0x80, blink + 0x1e7, 0, 0);
	}
	else if (o->f10 == 1)
	{
		if (blink != 0)
		{
			mod16_1629(&o->f40, o->fa + 0x20, o->fc + 0x90, blink + 0x1e9, 0, 0);
			mod16_1629(&o->f42, o->fa + 0x2e0, o->fc + 0x80, blink + 0x1e7, 0, 0);
		}
		else
		{
			if (o->f40 != 0)
				mod16_183E(&o->f40);
			if (o->f42 != 0)
				mod16_183E(&o->f42);
		}
	}
}

//===========================================================================
// @11E4E - spawn object (class 0x3188), recording its home y in f3e.
//===========================================================================
void Func11E4E(int x, int y)
{
	GetNewObj(0);
	g_a85a->f0 = 0x14;
	g_a85a->f2 = 2;
	g_a85a->f20 = 0;
	g_a85a->fa = x << 8;
	g_a85a->fc = g_a85a->f3e = y << 8;
	g_a85a->fe = 0;
	g_a85a->f10 = 1;
	g_a85a->f6 = 0;
	mod6_118C(g_a85a, 0x3188);
}

//===========================================================================
// @11EA1 - rising behavior: push up at 16x speed, switch state once risen
//          0x80 past the home height.
//===========================================================================
void Func11EA1(obj *o)
{
	if (g_7af0 != o)
		return;
	g_c9a3 = g_a5ce << 4;
	o->f18 = 0;
	if (o->fc + g_c9a3 - o->f3e >= 0x80)
		o->f1c = (objtype *)0x31a6;
}

//===========================================================================
// @11ED4 - fall with gravity, clamped, stopping on a solid tile below.
//===========================================================================
void Func11ED4(obj *o)
{
	unsigned	t;
	unsigned	tile;

	mod6_1296(o);
	if (g_c9a3 >= 0xf0)
		g_c9a3 = 0xf0;
	t = o->f28 + g_c9a3;
	tile = t >> 8;
	if (o->f32 != tile)
	{
		if (*((unsigned far *)MK_FP(g_a86d, (g_c9a7[tile] >> 1) << 1) + o->f2c) == 0x1f)
		{
			g_c9a3 = 0xff - (o->f28 & 0xff);
			if (g_7af0 != o)
				o->f1c = (objtype *)0x31c4;
		}
	}
}

//===========================================================================
// @11F4D - lower back toward home height, or re-arm if this is the player's.
//===========================================================================
void Func11F4D(obj *o)
{
	if (g_7af0 == o)
	{
		o->f18 = 0;
		o->f1c = (objtype *)0x31a6;
		return;
	}
	if (o->fc > o->f3e)
		return;
	g_c9a3 = o->f3e - o->fc;
	o->f1c = (objtype *)0x3188;
}
