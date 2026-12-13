/*=========================================================================
 * K4_MOD06.C  -- Keen 4 game object movement / physics  (image base 0xA335)
 * Reconstructed independently from work/keen4.bin (galaxy objtype layout
 * inferred from field offsets; sibling used only as structural template).
 *=======================================================================*/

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
} objtype;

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
