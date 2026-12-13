/*=========================================================================
 * K4_MOD07 small motion/state setters -- all BYTE-EXACT-MODULO-LINK.
 *   F_CE41 @0xCE41 (15B)   F_D0BA @0xD0BA (31B)   F_D0D9 @0xD0D9 (43B)
 *   F_D104 @0xD104 (11B)   F_D10F @0xD10F (26B)   F_D129 @0xD129 (48B)
 *
 * g_c9a5 / g_c9a3 are the signed x / y move accumulators; 0x80 = +128,
 * 0xff80 = -128. F_D129 interpolates a per-tic move (ob->_16 * g_a5ce, a plain
 * int multiply -> `imul`) and calls two module-6 helpers; the second returns a
 * flag, and when zero it sets the DGROUP global g_7af2. F_D104 ignores its arg
 * (no `push si`, so declare the param but leave it unused).
 *=======================================================================*/
#include <dos.h>
typedef unsigned char byte;
typedef unsigned word;
typedef struct {
	word p0[3]; word _06; word p8[3]; word _0e; word p10[3]; word _16;
	word p18[4]; word _20;
} objtype;
extern int g_c9a5, g_c9a3;		/* signed x / y move accumulators */
extern int g_a5ce;			/* tics (per-frame time delta) */
extern int g_7af2;			/* DGROUP flag */
extern void far F_6_1315(objtype *ob);	/* mod6:1315 */
extern int  far F_6_1260(objtype *ob);	/* mod6:1260 (returns flag) */

void F_CE41(objtype *ob) { ob->_06 = 1; }

void F_D0BA(objtype *ob)
{
	if (ob->_0e == 1) g_c9a5 = 0x80;
	else g_c9a3 = 0xff80;
}

void F_D0D9(objtype *ob)
{
	if (ob->_0e == 1) { g_c9a5 = 0x80; g_c9a3 = 0xff80; }
	else { g_c9a5 = 0xff80; g_c9a3 = 0xff80; }
}

void F_D104(objtype *ob) { g_c9a3 = 0xff80; }

void F_D10F(objtype *ob) { ob->_06 = 1; ob->_20 = 1; g_c9a3 = 0x80; }

void F_D129(objtype *ob)
{
	F_6_1315(ob);
	g_c9a5 = ob->_16 * g_a5ce;
	if (F_6_1260(ob) == 0)
		g_7af2 = 1;
}
