/*=========================================================================
 * K4_MOD06 F_B53A draft -- set sprite state (@0xB53A). BYTE-EXACT (86/86)
 * through the body in isolation under bc31; only residual is the same-module
 * RemoveObj (0x6A5) call form (lcall->push cs;call near on assembly).
 * Picks shape by facing (st->_02 if _e>0 else st->_00), clears on -1,
 * zeroes move accumulators (chained g_c9a5=g_c9a3=0 stores c9a3 then c9a5),
 * removes object unless think-id (_36) == 0x19.
 *=======================================================================*/
#include <dos.h>
typedef unsigned char byte;
typedef unsigned word;
typedef struct { int _00; int _02; } statetype;
typedef struct {
	word _00[2]; int _04; word _06[4]; int _e; word _10[5];
	word _1a; statetype *_1c; int _1e; word _20[11]; int _36;
} objtype;
extern int g_c9a3, g_c9a5;
extern void RemoveObj(objtype *ob);	/* same-module 0x6A5 */

void F_B53A(objtype *ob, statetype *st)
{
	ob->_1c = st;
	ob->_1a = 0;
	if (st->_02 != 0 && ob->_e > 0)
		ob->_1e = st->_02;
	else
		ob->_1e = st->_00;
	if (ob->_1e == -1)
		ob->_1e = 0;
	ob->_04 = 1;
	g_c9a5 = g_c9a3 = 0;
	if (ob->_36 != 0x19)
		RemoveObj(ob);
}
