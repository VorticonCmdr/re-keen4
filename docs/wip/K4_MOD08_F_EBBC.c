/* K4_MOD08 F_EBBC: offscreen cull / touch players: remove if far offscreen, else call think of overlapping chain objs */
#include <dos.h>
typedef unsigned char byte;
typedef unsigned word;

typedef struct objtype_s {
	word	_00[2];		/* 0x00..0x03 */
	int	_04;		/* 0x04 */
	word	_06;		/* 0x06 */
	int	_08;		/* 0x08 */
	int	y;		/* 0x0a */
	int	x;		/* 0x0c */
	int	_0e;		/* 0x0e state/dir */
	word	_10;		/* 0x10 */
	int	_12;		/* 0x12 */
	word	_14;		/* 0x14 */
	int	xmove;		/* 0x16 */
	int	ymove;		/* 0x18 */
	word	_1a;		/* 0x1a */
	int	_1c;		/* 0x1c */
	int	_1e;		/* 0x1e */
	int	_20;		/* 0x20 */
	word	_22[7];		/* 0x22..0x2f */
	word	_30[3];		/* 0x30..0x35 */
	int	_36;		/* 0x36 */
	int	_38;		/* 0x38 */
	word	_3a;		/* 0x3a */
	int	_3c;		/* 0x3c */
	int	_3e;		/* 0x3e */
	int	_40;		/* 0x40 */
	word	_42[2];		/* 0x42..0x45 */
	void	*_46;		/* 0x46 */
	struct objtype_s *_48;	/* 0x48 next object (added; sizeof 0x4a) */
} objtype;


typedef struct {
	int	_00[7];		/* 0x00..0x0d */
	int	_0e;		/* 0x0e */
	int	_10, _12;	/* 0x10,0x12 */
	void	(far *think)(objtype *, objtype *);	/* 0x14 */
} statetype;

extern word g_c7d1, g_c7cf, g_c6a7, g_c6a5;
extern objtype *g_a858;
extern void far mod4_1E7D(objtype *);
void F_EBBC(objtype *ob)
{
	objtype *p;

	if (!(ob->_30[0] < g_c7d1 || ob->_30[1] < g_c7cf || ob->_22[5] > g_c6a7 || ob->_22[6] > g_c6a5))
		return;
	if (ob->_30[0] + 10 < g_c7d1 || ob->_22[5] - 10 > g_c6a7 ||
	    ob->_30[1] + 6 < g_c7cf || ob->_22[6] - 6 > g_c6a5) {
		mod4_1E7D(ob);
		return;
	}
	for (p = g_a858->_48; p; p = p->_48) {
		if (p->_00[1] == 0 && ob->_22[2] > p->_22[0] && ob->_22[0] < p->_22[2] &&
		    ob->_22[1] < p->_22[3] && ob->_22[3] > p->_22[1]) {
			if (((statetype *)p->_1c)->think) {
				((statetype *)p->_1c)->think(p, ob);
				p->_04 = 1;
				p->_00[1] = 1;
			}
			if (ob->_00[0] == 0)
				return;
		}
	}
}
