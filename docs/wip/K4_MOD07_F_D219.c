/* F_D219 @0xD219 393B -- LOGIC-COMPLETE: 393/393, aligned; only diffs are the 12 jump-table words (6 non-reloc rows, code identical).
 * Idioms: nested-label switch (case 0x14 inside the 0x21 if-block) reproduces the two dead retf copies; case order = image order. */
#include <dos.h>
typedef struct { int _0; int p2[0xe]; unsigned _1e; int _20; int p22[0xa]; int _36; int p38[2]; int _3e; int p40[1]; int _44; int p46[2]; } objtype;
extern int g_13dc[], g_140c[], g_13f4[], g_13d4[], g_7ae2[];
extern int g_7aec, g_7aee, g_7ada, g_7af2, g_7af0, g_a86f, g_1f28;
extern void F_18_09e5(int);
extern void F_4_1ee4(int);
extern void F_4_1e7d(objtype *);
extern void F_6_120a(objtype *, int *);
extern void F_6_0d33(objtype *, objtype *);
extern void F_6_0da0(objtype *, objtype *, int);
extern void F_9_07db(void);
extern void F_9_0647(void);
extern void F_16_0d44(void);
void F_D219(objtype *ob, objtype *o2)
{
	switch (o2->_0) {
	case 4:
		switch (o2->_3e) {
		case 0: case 1: case 2: case 3: case 4: case 5:
		case 6: case 7: case 8: case 9: case 10: case 11:
			F_18_09e5(g_13dc[o2->_3e]);
			o2->_0 = 1;
			o2->_20 = 3;
			o2->_1e = g_140c[o2->_3e];
			F_4_1ee4(g_13f4[o2->_3e]);
			if (o2->_3e < 4) g_7ae2[o2->_3e]++;
			else if (o2->_3e == 10) g_7aec++;
			else if (o2->_3e == 11) g_7ada += g_13d4[g_7aee];
			F_6_120a(o2, &g_1f28);
		}
		break;
	case 6:
		if (ob->_36 == 0) break;
		if (g_a86f == 0xe) {
			F_9_07db();
			F_16_0d44();
			F_4_1e7d(o2);
		} else {
			F_18_09e5(0x1f);
			g_7af2 = 3;
		}
		break;
	case 0x21:
		if (o2->_44 == 0xf) {
	case 0x14:
			if (g_7af0 == 0) { F_6_0d33(ob, o2); break; }
			break;
		}
		break;
	case 0xf:
		F_6_0da0(ob, o2, 0);
		break;
	case 0x18:
		F_9_0647();
		F_4_1e7d(o2);
		F_16_0d44();
		break;
	case 0x11:
		g_7af2 = 7;
		break;
	}
}
