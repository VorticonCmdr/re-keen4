/* K4_MOD02 @0x5F59 (235 B) -- BYTE-EXACT (DIFFS=0), self-contained (all far calls
 * + ltoa, reloc-masked; no near calls, so exact in isolation). 8-entry scoreboard:
 * per entry draws the name, a medals row (count tiles), and the right-aligned score.
 * Two idioms that were essential:
 *   - mod16_131B takes TWO int args (0,0) -> `xor ax; push ax; push ax` (reuses
 *     ax=0). As (long)0 bcc emits an extra `xor dx` (+2 bytes, whole-fn cascade).
 *   - outer index `i` must be UNSIGNED (`i < 8` -> cmp;jae). `int i` emits jge.
 * HiScore struct (stride 0x40): char name[0x3a]; long score @0x3a; unsigned count @0x3e.
 * The right-align measure is a far function pointer at DGROUP [0x43bc]:
 *   void (far *)(char far *s, int *w, int *h); called (char far*)buf so bcc pushes
 *   ss then offset. Digits remapped to font tiles with += 0x51.
 * Needs externs: mod16_131B(int,int); mod22_0AA4(unsigned,unsigned,int);
 *   mod19_0CED(char*); g_a5c8,g_a5b7,g_a5b9,g_a836 (unsigned); g_6025 (char);
 *   char *ltoa(long,char*,int); HiScore g_highscores[] @0x43c4;
 *   void (far *g_measure43bc)(char far*,int*,int*) @0x43bc.
 */
void Func5F59(void)
{
	unsigned	i;
	int		j, w, h;
	unsigned	saved;
	char		buf[0x10];
	register char	*si;
	register HiScore *di;

	mod16_131B(0, 0);
	saved = g_a836b;
	g_a836b = g_a5c8;
	for (i = 0, di = g_highscores; i < 8; i++, di++)
	{
		g_a5b7w = (i << 4) + 0x33;
		g_a5b9 = 0x18;
		mod19_0CEDs(di->name);
		g_a5b9 = 0x98;
		for (j = 0; j < di->count; j++)
		{
			mod22_0AA4(g_a5b9, g_a5b7w + 1, 0x47);
			g_a5b9 += 8;
		}
		ltoa(di->score, buf, 10);
		for (si = buf; *si != 0; si++)
			*si += 0x51;
		(*g_measure43bc)((char far *)buf, &w, &h);
		g_a5b9 = 0x128 - w;
		mod19_0CEDs(buf);
	}
	g_6025b = 0xf;
	g_a836b = saved;
}
