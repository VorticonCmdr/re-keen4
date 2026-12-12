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

typedef struct obj { char pad[0x48]; struct obj *next; } obj;	// next @0x48
extern obj	*g_a858;			// object list head @0xa858
extern int	g_a864, g_a866;			// map dims
extern unsigned	g_a869[];			// 3 plane sizes @0xa869
extern int	g_7af0;				// @0x7af0

extern int	mod13_0132(int handle, void far *buf, unsigned long count);	// write
extern int	mod13_051E(int a, int b, unsigned len, int d,
			void huge *dest, int tag);			// compress
extern void	MM_GetPtr(memptr *p, unsigned long size);		// mod15:071B
extern void	mod15_0990(memptr *p);					// mod15:0990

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

//=============================================================================
// @06283 - SaveTheGame: gamestate + 3 compressed map planes + object list
//=============================================================================
int Func6283(int handle)
{
	unsigned	bp_2;		/* [bp-2] compressed len */
	unsigned	bp_4;		/* [bp-4] plane size    */
	memptr		bp_6;		/* [bp-6] temp buffer   */
	obj		*si;
	unsigned	di;

	g_7af0 = 0;
	if (mod13_0132(handle, (void far *)g_7a9c, 0x56L) == 0)
		return 0;
	bp_4 = g_a866 * g_a864 * 2;
	MM_GetPtr(&bp_6, (unsigned long)bp_4);
	for (di = 0; di < 3; di++)
	{
		bp_2 = mod13_051E(0, g_a869[di], bp_4, 0,
			(byte huge *)MK_FP((unsigned)bp_6, 0) + 2, 0xabcd);
		*(int far *)MK_FP((unsigned)bp_6, 0) = bp_2;
		if (mod13_0132(handle, (void far *)MK_FP((unsigned)bp_6, 0),
			(unsigned long)(bp_2 + 2)) == 0)
		{
			mod15_0990(&bp_6);
			return 0;
		}
	}
	si = g_a858;
	while (si != 0)
	{
		if (mod13_0132(handle, (void far *)si, 0x4cL) == 0)
		{
			mod15_0990(&bp_6);
			return 0;
		}
		si = si->next;
	}
	mod15_0990(&bp_6);
	return 1;
}
