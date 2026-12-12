// K4_MOD02.C - Keen 4 game module 2 (intro / screen / story sequences).
// Reconstructed from the image (no source sibling). Stage 4.
#include "ID_HEADS.H"
#pragma hdrstop

//===========================================================================
// Cross-module far-call targets and near-data offsets are relocation-masked,
// so placeholder names are fine; signatures (arg counts) must be right.

extern char	g_a5c7;				// [0xa5c7]
extern int	g_a5bd;				// [0xa5bd]
extern int	g_7af4,g_7af2,g_474a;		// shared with module 1
extern void	mod14_08B6(void);		// mod14:08B6
extern void	mod3_0063(void);		// mod3:0063
extern void	mod5_09A5(void);		// mod5:09A5
extern void	mod20_2580(void);		// mod20:2580

//===========================================================================

/*
=====================
=
= CheckDemoState  (@4461) - after a demo/level step, decide the attract-loop
=   exit state [0x7af2] (5 or 6) from the current game flags.
=
=====================
*/

void CheckDemoState(void)
{
	if (g_a5c7 == 0)
		return;
	if (g_7af4)
	{
		g_7af2 = 5;
		g_474a = 2;
		mod14_08B6();
		mod3_0063();
		return;
	}
	if (g_a5c7 == 0x3b)
	{
		mod5_09A5();
		return;
	}
	mod20_2580();
	if (g_474a)
	{
		g_7af2 = 5;
		return;
	}
	if (g_a5bd)
		g_7af2 = 6;
}
