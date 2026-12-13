/*=========================================================================
 * K4_MOD06 F_A888 draft -- "box of tiles all clear?" scan (@0xA888, 161B).
 * LOGIC-COMPLETE only. Shares the map-scan far-ptr blocker (see memory
 * map-scan-farptr-blocker): the mapptr _seg+near construction and ob->DI/
 * tile->SI register order are not yet reproducible, so this is NOT byte-exact
 * (algorithm verified correct; ~127B cascade from the mapptr construction).
 * Returns 0 if any tile in [tileleft..tileright]x[tiletop..tilebottom] is solid
 * in any of the 4 collision layers (g_c923 +0xbb2/+0x1716/+0x227a/+0x2dde).
 *=======================================================================*/
#include <dos.h>
typedef unsigned char byte;
typedef unsigned word;
typedef struct { word _00[22]; word _2c; word _2e; word _30; word _32; } objtype;
extern word g_a86b, g_a866, g_c923;
extern word g_rowoff[];

int F_A888(objtype *ob)
{
	word far *mapptr;
	int width, x, y;
	unsigned tile;

	mapptr = (word far *)MK_FP(g_a86b, ((g_rowoff[ob->_2e] >> 1) << 1) + ob->_2c * 2);
	width = g_a866 - (ob->_30 - ob->_2c + 1);
	for (x = ob->_2e; ob->_32 >= x; x++, mapptr += width)
		for (y = ob->_2c; ob->_30 >= y; y++)
		{
			tile = *mapptr++;
			if (((byte far *)MK_FP(g_c923, 0))[tile + 0xbb2]
			 || ((byte far *)MK_FP(g_c923, 0))[tile + 0x1716]
			 || ((byte far *)MK_FP(g_c923, 0))[tile + 0x227a]
			 || ((byte far *)MK_FP(g_c923, 0))[tile + 0x2dde])
				return 0;
		}
	return 1;
}
