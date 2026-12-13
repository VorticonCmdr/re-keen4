/*=========================================================================
 * K4_MOD06 F_AFCA draft -- horizontal collision clip (@0xAFCA). BYTE-EXACT
 * (153/153) through the body in isolation under bc31; residual is 2
 * same-module RemoveObj (@0xA9D5) call forms (resolve on assembly).
 * Two mirrored overlap tests (right edge then left edge); on hit sets the
 * move accumulators, adds 0x10 if the state is solid (statep->_08!=0), calls
 * RemoveObj, and sets a clip flag (_38 right / _3c left). statetype._08 @off 8.
 *=======================================================================*/
#include <dos.h>
typedef unsigned char byte;
typedef unsigned word;
typedef struct { word _00[4]; int _08; } statetype;
typedef struct {
	word _00[9]; int _12; word _14[4]; statetype *_1c;
	word _1e[2]; int _22; word _24; int _26; word _28[6];
	word _34[2]; int _38; word _3a; int _3c;
} objtype;
extern int g_c9a3, g_c9a5;
extern void RemoveObj(objtype *ob);	/* same-module 0xA9D5 */

void F_AFCA(objtype *ob, objtype *hit)
{
	int d12, d1, d2;

	d12 = hit->_12 - ob->_12;
	d1 = hit->_26 - ob->_22;
	d2 = ob->_26 - hit->_22;
	if (d1 > 0 && d1 <= d12)
	{
		g_c9a5 = d1;
		if (ob->_1c->_08 != 0)
			g_c9a3 = d1 + 0x10;
		RemoveObj(ob);
		ob->_38 = 1;
		return;
	}
	if (d2 > 0 && -d12 >= d2)
	{
		g_c9a5 = -d2;
		if (ob->_1c->_08 != 0)
			g_c9a3 = d2 + 0x10;
		RemoveObj(ob);
		ob->_3c = 1;
	}
}
