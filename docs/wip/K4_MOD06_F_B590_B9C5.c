/*=========================================================================
 * K4_MOD06 drafts: F_B590 (active-window test) + F_B9C5 (spawn/init).
 * Reconstructed independently from work/keen4.bin, verified under bc31.
 *
 * F_B590 @0xB590 (int, 54B) -- logic-complete. The three off-window checks
 *   are ONE || returning 0; residual is the bc31 return-0 merge heuristic
 *   (image shares one ret0 placed after the 4th check; bc31 here emits a
 *   second inline ret0 -- same class as RenderMaskedRow, ~12B).
 *
 * F_B9C5 @0xB9C5 (52B) -- BYTE-EXACT modulo the same-module F_120A call
 *   (lcall in isolation -> push cs;call near on assembly). KEY idiom: the
 *   three zeroings are a DESCENDING chain `ob->_3e = ob->_40 = ob->_42 = 0;`
 *   -- chained assignment evaluates right-to-left, so this stores _42,_40,_3e
 *   in that order sharing xor ax,ax (separate `=0` statements emit immediate
 *   stores and don't share; an ascending chain stores in the wrong order).
 *=======================================================================*/
#include <dos.h>
typedef unsigned char byte;
typedef unsigned word;
typedef struct {
	word _00; word _02[21]; word _2c; word _2e; word _30; word _32;
	word _34[4]; word _3c; word _3e; word _40; word _42; word _44;
} objtype;
extern word g_c6a5, g_c6a7, g_c7cf, g_c7d1;
extern void F_mod8_0D45(int a);			/* mod8:0x0D45 */
extern void F_120A(objtype *ob, int b);		/* same-module 0x120A */

int F_B590(objtype *ob)
{
	if (ob->_30 < g_c7d1 || ob->_32 < g_c7cf || ob->_2c > g_c6a7)
		return 0;
	if (ob->_2e <= g_c6a5)
		return 1;
	return 0;
}

void F_B9C5(objtype *ob, int a, int b)
{
	F_mod8_0D45(a);
	ob->_3e = ob->_40 = ob->_42 = 0;
	ob->_44 = ob->_00;
	F_120A(ob, b);
	ob->_00 = 0x21;
}
