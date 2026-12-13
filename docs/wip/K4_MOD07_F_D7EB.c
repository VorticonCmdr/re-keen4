/* K4_MOD07 F_D7EB @0xD7EB, 39B, STATUS=BYTE-EXACT-MODULO-LINK (tail stub in F_D659 range). */
#include "k4_m7.h"
extern void F_1629(void *a, word b, word c, word d, word e, word f);
void F_D7EB(objtype *ob)
{
	F_1629((char *)ob + 0x46, ob->_0a, ob->_0c, ob->_1e, 0, ob->_20);
}
