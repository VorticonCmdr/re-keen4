/*=========================================================================
 * K4_MOD06 action-handler drafts (object think/react functions @0xB9F9..).
 * Reconstructed independently from work/keen4.bin. Verified byte-exact in
 * isolation (BC31 -c -mm -G -O -Z -f-), excluding same-module near-call
 * displacements. Status:
 *   A_BA31 @0BA31  30B  BYTE-EXACT
 *   A_BA4F @0BA4F  15B  BYTE-EXACT
 *   A_BA5E @0BA5E  36B  BYTE-EXACT
 *   A_B9F9 @0B9F9  logic-complete (calls same-module F_B5C6; near-call form
 *                  resolves on in-order assembly -- 1-byte lcall->push cs;call)
 *   A_BA15 @0BA15  logic-complete (calls same-module F_B645; same resolution)
 * Confirmed objtype offsets: 0x04(int), 0x16=xmove(int), 0x18=ymove(int),
 * 0x3e(int), 0x40(int counter). xmove/ymove * g_a5ce(tics) -> imul (signed).
 * g_c9a5/g_c9a3 are the computed int move deltas. To assemble in order these
 * belong after the module-6 functions preceding 0xB9F9.
 *=======================================================================*/
#include <dos.h>
typedef unsigned char byte;
typedef unsigned word;

typedef struct {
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
	word	_46;		/* 0x46 */
} objtype;

extern int	g_c9a5, g_c9a3;		/* 0xc9a5, 0xc9a3 */
extern int	g_a5ce;			/* 0xa5ce tics */
extern void	F_B5C6(objtype *ob);	/* same-module 0xB5C6 */
extern void	F_B645(objtype *ob);	/* same-module 0xB645 */

/* @0B9F9 */
void A_B9F9(objtype *ob)
{
	F_B5C6(ob);
	g_c9a5 = ob->xmove * g_a5ce;
}

/* @0BA15 */
void A_BA15(objtype *ob)
{
	F_B645(ob);
	g_c9a5 = ob->xmove * g_a5ce;
}

/* @0BA31 */
void A_BA31(objtype *ob)
{
	g_c9a5 = ob->xmove * g_a5ce;
	g_c9a3 = ob->ymove * g_a5ce;
}

/* @0BA4F */
void A_BA4F(objtype *ob)
{
	ob->_04 = 1;
}

/* @0BA5E */
void A_BA5E(objtype *ob)
{
	ob->_3e = 0;
	ob->_04 = 1;
	if (++ob->_40 == 3)
		ob->_40 = 0;
}

/*-------------------------------------------------------------------------
 * @0BA9E F_BA9E -- sprite-placement handler. BYTE-EXACT in isolation.
 * RF_PlaceSprite(void**,unsigned globalx,unsigned globaly,unsigned spritenum,
 *                drawtype draw,int priority) is ID_RF mod16:0x1620.
 * Needs objtype offsets 0x0a,0x0c,0x1e,0x20(int),0x46(void*).
 *-----------------------------------------------------------------------*/
extern void RF_PlaceSprite(void **user, unsigned globalx, unsigned globaly,
	unsigned spritenumber, int draw, int priority);

/* objtype fields used: _0a,_0c,_1e,_20(int),_46(void*) */
void F_BA9E(objtype *ob)
{
	RF_PlaceSprite(&ob->_46, ob->_0a, ob->_0c, ob->_1e, 0, ob->_20);
}
