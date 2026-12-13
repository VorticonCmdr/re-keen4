/* F_DDD9 @0xDDD9 130B -- BYTE-EXACT-MODULO-LINK (aligned, 0 non-reloc). Idioms: far map ptr built in ONE initializer: (unsigned far*)MK_FP(g_a86b,(g_rowoff[row]>>1)<<1)+col (spills to [bp-4]); temp d in DI. */
#include "k4_m7.h"
extern void far F_120A(objtype *, int);
extern void far F_1629(void *, int, int, int, int, int);
void F_DDD9(objtype *ob)
{
	unsigned far *mapptr = (unsigned far *)MK_FP(g_a86b,(g_rowoff[ob->_32]>>1)<<1) + ob->_34;
	int d;
	if (g_c923[*mapptr + 0xbb2] == 1) {
		d = (ob->_28 & 0xff) + 1;
		ob->_0c -= d;
		ob->_28 -= d;
		ob->_32--;
		ob->_06 = 1;
		F_120A(ob, 0xc3e);
		F_1629((char *)ob + 0x46, ob->_0a, ob->_0c, ob->_1e, 0, ob->_20);
	}
}
