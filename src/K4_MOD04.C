// K4_MOD04.C - Keen 4 game module 4 (DEBUG keys: object list, warp, border,
// VBL, etc.).  Reconstructed from the image (no source sibling). Stage 4.
#include "ID_HEADS.H"
#pragma hdrstop

//===========================================================================
// Object record (only the fields this module touches are named).
typedef struct obj {
	int		f0;		/* 0x00 */
	int		f2;		/* 0x02 obclass */
	char		pad4[0x44];	/* 0x04 */
	struct obj	*next;		/* 0x48 */
	int		f4a;		/* 0x4a */
} obj;					/* size 0x4c */

extern obj	*g_a858;			// object list head @0xa858
extern unsigned	g_a5b7;				// window var @0xa5b7
extern char	g_3be[], g_3cf[];		// debug strings

extern void	mod22_0982(void);		// mod22:0982
extern void	mod22_0A84(void);		// mod22:0A84 VW_UpdateScreen
extern void	mod19_1046(int a, int b);	// mod19:1046 US_CenterWindow
extern void	mod19_0CED(char *s);		// mod19:0CED US_CPrint
extern void	mod19_0EB1(char *s);		// mod19:0EB1 US_Print
extern void	mod19_0D66(unsigned long n);	// mod19:0D66 US_PrintUnsigned
extern void	mod14_0EED(void);		// mod14:0EED IN_Ack

extern char	g_3e2[], g_3ef[], g_3fc[], g_408[], g_416[], g_424[];	// mem strings
extern long	g_a095, g_a099, g_a09d;		// MM near-heap segment sizes
extern long	mod15_0E88(void);		// mod15:0E88 MM_UsedMemory
extern long	mod15_0EEF(void);		// mod15:0EEF MM_FreeMemory
extern void	mod15_0D46(void);		// mod15:0D46

//===========================================================================
// @07159 DebugObjects - count active/inactive objects and show the tally.
//===========================================================================
void Func7159(void)
{
	unsigned	total;		/* [bp-2] */
	register unsigned di;		/* active count -> DI */
	register obj	*si;		/* list walk -> SI */

	di = total = 0;
	si = g_a858;
	while (si != 0)
	{
		if (si->f2 != 0)
			di++;
		else
			total++;
		si = si->next;
	}
	mod22_0982();
	mod19_1046(0x12, 4);
	g_a5b7 += 7;
	mod19_0CED(g_3be);
	mod19_0D66(di);
	mod19_0CED(g_3cf);
	mod19_0D66(total);
	mod22_0A84();
	mod14_0EED();
}

//===========================================================================
// @071DD DebugMemory - show Total/Used/Free near-heap memory in KB.
//===========================================================================
void Func71DD(void)
{
	mod22_0982();
	mod19_1046(0x10, 7);
	mod19_0EB1(g_3e2);
	mod19_0EB1(g_3ef);
	mod19_0CED(g_3fc);
	mod19_0D66((g_a09d + g_a095 + g_a099) / 0x400);
	mod19_0CED(g_408);
	mod19_0D66(mod15_0E88() / 0x400);
	mod19_0CED(g_416);
	mod19_0D66(mod15_0EEF() / 0x400);
	mod19_0CED(g_424);
	mod22_0A84();
	mod14_0EED();
	mod15_0D46();
}
