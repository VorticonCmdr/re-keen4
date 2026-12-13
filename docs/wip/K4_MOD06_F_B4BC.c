/*=========================================================================
 * K4_MOD06 F_B4BC draft -- set state + think dispatch (@0xB4BC). BYTE-EXACT
 * (126/126) through the body in isolation under bc31; residual is 3
 * same-module call forms (RemoveObj@0xA9D5 x2, think-handler@0xAC66 x1;
 * lcall->push cs;call near on assembly). Like F_B53A but saves/restores _06
 * around RemoveObj then dispatches: _06==2 -> F_AC66, _06==1 -> RemoveObj.
 * Chained g_c9a5=g_c9a3=0 stores c9a3 then c9a5.
 *=======================================================================*/
#include <dos.h>
typedef unsigned char byte;
typedef unsigned word;
typedef struct { int _00; int _02; } statetype;
typedef struct {
	word _00[3]; int _06; word _08[3]; int _e; word _10[5];
	word _1a; statetype *_1c; int _1e;
} objtype;
extern int g_c9a3, g_c9a5;
extern void RemoveObj(objtype *ob);	/* same-module 0xA9D5 */
extern void F_AC66(objtype *ob);	/* same-module 0xAC66 */

void F_B4BC(objtype *ob, statetype *st)
{
	int save;

	ob->_1c = st;
	if (st->_02 != 0 && ob->_e > 0)
		ob->_1e = st->_02;
	else
		ob->_1e = st->_00;
	if (ob->_1e == -1)
		ob->_1e = 0;
	save = ob->_06;
	ob->_06 = 0;
	g_c9a5 = g_c9a3 = 0;
	RemoveObj(ob);
	ob->_06 = save;
	if (ob->_06 == 2)
		F_AC66(ob);
	else if (ob->_06 == 1)
		RemoveObj(ob);
}
