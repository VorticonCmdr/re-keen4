/* K4_MOD09 F_FEA8: touch handler, collect item by hit->_3e */
#include <dos.h>
typedef unsigned char byte;
typedef unsigned word;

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

typedef struct { char b[0x4c]; } big;
extern word g_13dc[], g_140c[], g_13f4[];
extern int g_13d4[];
extern int g_7ae2[], g_7aec, g_7aee, g_7ada, g_7af2;
extern void far mod4_1EE4(int);
extern void far mod6_120A(objtype *, int);
extern void far mod18_09E5(int);
void F_FEA8(big *p, objtype *hit)
{
	switch (hit->_00[0]) {
	case 4:
		switch (hit->_3e) {
		case 0: case 1: case 2: case 3: case 4: case 5:
		case 6: case 7: case 8: case 9: case 10: case 11:
			mod18_09E5(g_13dc[hit->_3e]);
			hit->_00[0] = 1;
			hit->_20 = 3;
			hit->_1e = g_140c[hit->_3e];
			mod4_1EE4(g_13f4[hit->_3e]);
			if (hit->_3e < 4)
				g_7ae2[hit->_3e]++;
			else if (hit->_3e == 10)
				g_7aec++;
			else if (hit->_3e == 11)
				g_7ada += g_13d4[g_7aee];
			mod6_120A(hit, 0x1f28);
			break;
		}
		break;
	case 6:
		g_7af2 = 3;
		break;
	}
	p++;
}
