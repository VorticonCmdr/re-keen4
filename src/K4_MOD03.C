//=============================================================================
// K4_MOD03.C  (segment base 0x61B6)  -  Stage 4 reconstruction
//=============================================================================

#include "ID_HEADS.H"
#pragma hdrstop

extern memptr	g_7b6f[];			// grseg table @DGROUP 0x7b6f
extern void	mod15_0A5B(memptr *p, int flag);	// mod15:0A5B

void *memset(void *s, int c, unsigned n);

extern char	g_7a9c[];			// gamestate base @0x7a9c
extern int	g_7ad6, g_7ad8, g_7ada, g_7aec;	// gamestate fields

extern char	g_24e[];			// data/strings
extern void	mod22_0982(void);
extern void	mod22_0A84(void);
extern void	mod19_1046(int a, int b);
extern void	mod19_0E13(char *s);
extern void	mod14_08B6(void);
extern void	mod14_0FA0(long a, int b);

//=============================================================================
// @061B6 - set flag on two grseg chunk ranges
//=============================================================================
void Func61B6(void)
{
	register int	si;

	for (si = 0x7c; si < 0x209; si++)
		if (g_7b6f[si])
			mod15_0A5B(&g_7b6f[si], 1);
	for (si = 0x20b; si < 0x127f; si++)
		if (g_7b6f[si])
			mod15_0A5B(&g_7b6f[si], 1);
}

//=============================================================================
// @06213 - init gamestate defaults
//=============================================================================
void Func6213(void)
{
	memset(g_7a9c, 0, 0x56);
	g_7ad8 = 0;
	g_7ad6 = 0x4e20;
	g_7aec = 3;
	g_7ada = 5;
}

//=============================================================================
// @06243 - Game Over sequence
//=============================================================================
void Func6243(void)
{
	mod22_0982();
	mod19_1046(0x10, 3);
	mod19_0E13(g_24e);
	mod22_0A84();
	mod14_08B6();
	mod14_0FA0(0x118L, 0);
}
