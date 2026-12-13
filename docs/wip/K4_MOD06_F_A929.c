/*=========================================================================
 * K4_MOD06 F_A929 draft -- set sprite shape + compute hitbox (@0xA929, 172B).
 * BYTE-EXACT body in isolation under bc31; residual is the same-module F_558
 * (@0x558) call form (resolves on assembly).
 *
 * Picks the shape from the state by facing (_e>0), looks the sprite bbox up in
 * the far sprite table at g_c7d7 (stride 0x12), builds the object global hitbox
 * (_22/_24/_26/_28), the mid-x (_2a), and the tile hitbox (_2c/_2e/_30/_32/_34
 * = global >> 8), then calls F_558.
 *
 * KEY IDIOM: the table index (ob->_1e - 0x7c) * 0x12 must emit
 *   sub ax,0x7c ; mov dx,0x12 ; imul dx     (subtract-first, signed multiply)
 * A plain signed `(ob->_1e-0x7c)*0x12` makes bc31 DISTRIBUTE to _1e*0x12-0x8b8.
 * A fully-unsigned expr avoids distribution but emits `mul` not `imul`.
 * The fix is the sub-vs-add-signedness combo: unsigned subtract (-> SUB, not
 * ADD -0x7c) THEN signed cast for the multiply (-> imul):
 *   (int)((unsigned)ob->_1e - 0x7c) * 0x12
 *=======================================================================*/
#include <dos.h>
typedef unsigned char byte;
typedef unsigned word;
typedef struct { int _00; int _02; } statetype;
typedef struct { word _pad[4]; int _08; int _0a; int _0c; int _0e; } spritetab;
typedef struct {
	word _00[5]; word _0a; word _0c; int _e; word _10[7]; int _1e;
	word _20; word _22; word _24; word _26; word _28; word _2a;
	word _2c; word _2e; word _30; word _32; word _34;
} objtype;
extern word g_c7d7;
extern void F_558(objtype *ob);		/* same-module 0x558 */

void F_A929(objtype *ob, statetype *st)
{
	spritetab far *bb;

	if (ob->_e > 0)
		ob->_1e = st->_02;
	else
		ob->_1e = st->_00;
	bb = (spritetab far *)MK_FP(g_c7d7, (int)((unsigned)ob->_1e - 0x7c) * 0x12);
	ob->_22 = ob->_0a + bb->_08;
	ob->_26 = ob->_0a + bb->_0c;
	ob->_24 = ob->_0c + bb->_0a;
	ob->_28 = ob->_0c + bb->_0e;
	ob->_2a = ob->_22 + ((ob->_26 - ob->_22) >> 1);
	ob->_2c = ob->_22 >> 8;
	ob->_30 = ob->_26 >> 8;
	ob->_2e = ob->_24 >> 8;
	ob->_32 = ob->_28 >> 8;
	ob->_34 = ob->_2a >> 8;
	F_558(ob);
}
