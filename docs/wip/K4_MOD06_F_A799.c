/*=========================================================================
 * K4_MOD06 F_A799 draft (@0xA799, 239B) -- east/west wall clip
 * (id ClipToEastWalls/ClipToWestWalls). BYTE-EXACT modulo link resolution
 * (g_rowoff DGROUP relocs on the [bx+0] displacement -> linked [bx-0x3659];
 * two same-module F_2D near-call fixups). Verified: 0 real diffs, aligned.
 *
 * Uses the map-scan _seg recipe (F_A888) PLUS id's assignment-in-condition
 * idiom: `if (ob->hiteast = tinf[WALL+*map])` -- writing `ob->_38 =
 * g_c923[...]` as the if-test keeps the value in ax (int-promoted store +
 * `or ax,ax`), where a separate store + `if(ob->_38)` re-reads the field.
 *
 * Scans tile rows top..bottom (top/bottom nudged by the slope flags _3a/_36).
 * First loop: west walls (0x1716) at column _2c; on a hit, snap east via F_2D
 * with move = ((_2c+1)<<8) - _22. Second loop: east walls (0x2dde) at column
 * _30; on a hit, snap west with move = (_30<<8) - 1 - _26.
 *=======================================================================*/
#include <dos.h>
typedef unsigned char byte;
typedef unsigned word;
typedef struct {
	word pad0[17]; word _22; word _24; word _26; word _28; word _2a;
	word _2c; word _2e; word _30; word _32; word _34;
	int _36; int _38; int _3a; int _3c;
} objtype;
extern unsigned _seg *g_a86b;	/* map plane (id: mapsegs) */
extern byte     _seg *g_c923;	/* collision tables (id: tinf) */
extern word g_rowoff[];		/* row byte-offset table (id: mapbwidthtable) */
extern void F_2D(objtype *ob, int d);	/* same-module 0x2d (horizontal move) */

void F_A799(objtype *ob)
{
	int y, move, top, bottom;
	unsigned far *mapptr;

	top = ob->_2e;
	if (ob->_3a > 1) top++;
	bottom = ob->_32;
	if (ob->_36 > 1) bottom--;
	for (y = top; y <= bottom; y++)
	{
		mapptr = (unsigned far *)g_a86b + (g_rowoff[y] >> 1) + ob->_2c;
		if (ob->_38 = g_c923[*mapptr + 0x1716])
		{
			move = ((ob->_2c + 1) << 8) - ob->_22;
			F_2D(ob, move);
			return;
		}
	}
	for (y = top; y <= bottom; y++)
	{
		mapptr = (unsigned far *)g_a86b + (g_rowoff[y] >> 1) + ob->_30;
		if (ob->_3c = g_c923[*mapptr + 0x2dde])
		{
			move = (ob->_30 << 8) - 1 - ob->_26;
			F_2D(ob, move);
			return;
		}
	}
}
