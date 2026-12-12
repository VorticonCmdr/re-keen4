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
	char		pad8[2];	/* 0x08-0x09 */
	int		fa;		/* 0x0a x (<<8 fixed) */
	int		fc;		/* 0x0c y (<<8 fixed) */
	char		pad0e[2];	/* 0x0e-0x0f */
	int		f10;		/* 0x10 */
	char		pad12[0x0a];	/* 0x12-0x1b */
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
	char		pad34[0x0a];	/* 0x34-0x3d */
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
// @10004 - if object o overlaps the main object's tile window, mark it
// (f1c=0x1ece); otherwise hand it to rf_0D63.
// WIP (right SIZE, 93 b, so later funcs align; body not byte-exact yet): the
// image holds o in DI, reserves SI (Borland pairs si+di saves) but leaves SI
// UNWRITTEN, and keeps the compare base (g_a858) in BX.  The `register obj *m`
// below forces o->DI at the correct size, but materialises m in SI where the
// image uses BX - a phantom-SI quirk (same register-reservation family as
// @0775F).  Also B/D compares want field-left (cmp mem,ax; ja).  Deferred.
//===========================================================================
void Func10004(obj *o)
{
	register obj *m = g_a858;

	if (m->f30 < o->fa
		|| m->f2c > o->fa + 5
		|| m->f2e < o->fc
		|| m->f32 > o->fc + 4)
	{
		rf_0D63(8, 0x3c, o->fa, o->fc, 6, 4);
		return;
	}
	o->f1c = (objtype *)0x1ece;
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
