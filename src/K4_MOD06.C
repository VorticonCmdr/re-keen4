/*=========================================================================
 * K4_MOD06.C  -- Keen 4 game object movement / physics  (image base 0xA335)
 * Reconstructed independently from work/keen4.bin (galaxy objtype layout
 * inferred from field offsets; sibling used only as structural template).
 *=======================================================================*/

#include <dos.h>

typedef unsigned char	byte;
typedef unsigned	word;

/* objtype -- offsets verified against the image (filler for not-yet-seen fields) */
typedef struct
{
	word	_00[5];		/* 0x00..0x09 header (obclass/active/...)  */
	word	y;		/* 0x0a global Y origin                    */
	word	x;		/* 0x0c global X origin                    */
	word	_0e;		/* 0x0e (state flag)                       */
	word	_10[9];		/* 0x10..0x21                              */
	word	top;		/* 0x22 global hitbox                      */
	word	left;		/* 0x24                                    */
	word	bottom;		/* 0x26                                    */
	word	right;		/* 0x28                                    */
	word	_2a;		/* 0x2a                                    */
	word	tiletop;	/* 0x2c tile hitbox (global>>8)            */
	word	tileleft;	/* 0x2e                                    */
	word	tilebottom;	/* 0x30                                    */
	word	tileright;	/* 0x32                                    */
	word	_34;		/* 0x34                                    */
	word	clipdir;	/* 0x36 last slope/clip tile               */
} objtype;

extern word	g_a86b, g_a866, g_c923, g_c985;
extern word	g_rowoff[];		/* 0xc9a7 map row-offset table */
extern word	g_slopetab[8][0x10];	/* 0x79c tile-slope shapes     */
void MoveObjHoriz(objtype *ob, int dx);
void MoveObjVert(objtype *ob, int dy);

//=============================================================================
// @0A335 MoveObjHoriz - shift object X origin + hitbox, recompute tile edges
//=============================================================================
void MoveObjHoriz(objtype *ob, int dx)
{
	ob->x += dx;
	ob->left += dx;
	ob->right += dx;
	ob->tileleft = ob->left >> 8;
	ob->tileright = ob->right >> 8;
}

//=============================================================================
// @0A35D MoveObjVert - shift object Y origin + hitbox, recompute tile edges
//=============================================================================
void MoveObjVert(objtype *ob, int dy)
{
	ob->y += dy;
	ob->top += dy;
	ob->bottom += dy;
	ob->tiletop = ob->top >> 8;
	ob->tilebottom = ob->bottom >> 8;
}

//=============================================================================
// @0A385 ClipToWalls - right/left tile collision + slope clip along a column
//=============================================================================
void ClipToWalls(objtype *obp)
{
	register objtype *ob;
	word far	*mapptr;
	word		tileval;
	int		shape;
	int		dir;
	int		ycount;
	register int	di;

	ob = obp;
	mapptr = (word far *)MK_FP(g_a86b, (g_rowoff[ob->tileright - 1] >> 1) << 1);
	if (ob->_0e == 1)
	{
		dir = 0;
		mapptr += ob->tilebottom;
		ycount = ob->bottom - ob->_2a;
		if (((byte far *)MK_FP(g_c923, 0))[*(mapptr - g_a866) + 0x2dde] != 0)
			return;
		if (((byte far *)MK_FP(g_c923, 0))[*mapptr + 0x2dde] != 0)
			return;
	}
	else
	{
		dir = 0xf;
		mapptr += ob->tiletop;
		ycount = ob->top - ob->_2a;
		if (((byte far *)MK_FP(g_c923, 0))[*(mapptr - g_a866) + 0x1716] != 0)
			return;
		if (((byte far *)MK_FP(g_c923, 0))[*mapptr + 0x1716] != 0)
			return;
	}
	if (((byte far *)MK_FP(g_c923, 0))[*mapptr + 0xbb2] != 0)
		return;
	mapptr += g_a866;
	tileval = ((byte far *)MK_FP(g_c923, 0))[*mapptr + 0xbb2];
	if (tileval != 1)
		return;
	shape = g_slopetab[tileval & 7][dir];
	di = (ob->tileright << 8) + shape - 1 - ob->right;
	if (di > 0)
		return;
	if (-g_c985 > di)
		return;
	ob->clipdir = tileval;
	MoveObjHoriz(ob, di);
	MoveObjVert(ob, ycount);
}
