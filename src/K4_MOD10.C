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
	int		fa;		/* 0x0a tile x */
	int		fc;		/* 0x0c tile y */
	char		pad0e[0x0e];	/* 0x0e-0x1b */
	objtype		*f1c;		/* 0x1c class def (near ptr) */
	char		pad1e[4];	/* 0x1e-0x21 */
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
// WIP 4/90: image reserves SI (push/pop, never written) and holds o in DI, with
// g_a858 in BX - a phantom SI save (same register-reservation family as @0775F).
// A register var forces o->DI but then occupies SI (image keeps it in BX); no C
// form reproduces the untouched SI save.  Also B/D compares want field-left
// (cmp mem,ax; ja) vs mine (cmp ax,mem; jb).  Deferred.
//===========================================================================
void Func10004(obj *o)
{
	if (g_a858->f30 < o->fa
		|| g_a858->f2c > o->fa + 5
		|| g_a858->f2e < o->fc
		|| g_a858->f32 > o->fc + 4)
	{
		rf_0D63(8, 0x3c, o->fa, o->fc, 6, 4);
		return;
	}
	o->f1c = (objtype *)0x1ece;
}
