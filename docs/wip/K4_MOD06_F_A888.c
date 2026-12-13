/*=========================================================================
 * K4_MOD06 F_A888 draft (@0xA888, 161B) -- "is this tile box clear?" scan.
 * BYTE-EXACT (161/161, 0 non-relocation diffs) under bc31.
 *
 * *** This cracks the map-scan family blocker: use Borland `_seg` pointers. ***
 * id's own source (work/ref/keen/id_ca.h, kd_play.c) declares the map planes and
 * tile-info table as `_seg` pointers -- `unsigned _seg *mapsegs[3]`, `byte _seg
 * *tinf` -- and scans with `(unsigned far *)mapsegs[1] + mapbwidthtable[y]/2 +
 * tileleft` and `tinf[WALL+*map]`. The `_seg` type (segment value, implicit
 * offset 0) is what produces the image's seg-in-AX + `xor dx,dx` construction
 * AND the ob->DI / tile->SI promotion. `MK_FP(seg,0)` does not; `register` hints
 * do nothing under -O. See memory map-scan-farptr-blocker.
 *
 * Scans the object's tile box [_2e.._32] x [_2c.._30] over map plane g_a86b; if
 * any tile hits one of the four collision tables in g_c923 (offsets 0xbb2 /
 * 0x1716 / 0x227a / 0x2dde), the box is blocked -> return 0; else return 1.
 * Local frame order matters: x@[bp-2], mapptr@[bp-4:6], width@[bp-8].
 *=======================================================================*/
#include <dos.h>
typedef unsigned char byte;
typedef unsigned word;
typedef struct { word _00[22]; word _2c; word _2e; word _30; word _32; } objtype;
extern unsigned _seg *g_a86b;	/* map plane segment pointer (id: mapsegs[1]) */
extern byte     _seg *g_c923;	/* collision/tile-info table (id: tinf)       */
extern word g_a866;		/* map width                                  */
extern word g_rowoff[];		/* byte row-offset table (id: mapbwidthtable) */

int F_A888(objtype *ob)
{
	int x;
	unsigned far *mapptr;
	int width, y;
	unsigned tile;

	mapptr = (unsigned far *)g_a86b + (g_rowoff[ob->_2e] >> 1) + ob->_2c;
	width = g_a866 - (ob->_30 - ob->_2c + 1);
	for (x = ob->_2e; ob->_32 >= x; x++, mapptr += width)
		for (y = ob->_2c; ob->_30 >= y; y++)
		{
			tile = *mapptr++;
			if (g_c923[tile + 0xbb2] || g_c923[tile + 0x1716]
			 || g_c923[tile + 0x227a] || g_c923[tile + 0x2dde])
				return 0;
		}
	return 1;
}
