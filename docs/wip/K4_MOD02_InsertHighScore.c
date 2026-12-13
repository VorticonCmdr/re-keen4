/* K4_MOD02 @0x6044 (337 B) -- LOGIC-COMPLETE, size-exact (337/337). Inserts a
 * qualifying score into the 8-entry sorted table, shifting lower entries down,
 * then renders the board + the new entry's name-entry prompt.
 * KEY STRUCTURE: the local is ONE `HiScore newentry` struct (0x40 B). Its name
 * buffer + adjacent score/count fields ARE the entry; strcpy fills the name,
 * the =score/=count fill the rest, and `g_highscores[i] = newentry` rep-movsw's
 * the whole 0x40 B in. Compare is a signed long on .score, then unsigned on
 * .count. for-init uses the comma operator (i=0, insertpos=-1) to emit i first.
 * RESIDUALS (109 strict diffs, all one family, a SOURCE/reg-alloc idiom -- NOT a
 * compiler gate; bc31 is the correct compiler, see docs/compiler-sourcing.md):
 *   - `g_highscores[j-1]` in the shift loop: image emits `mov si,[bp-4]; dec si;
 *     shl si,cl; add si,base`; bc31 folds -1 into the base displacement
 *     (`shl si,cl; add si,base-0x40`, no dec). That 1-byte difference cascades the
 *     +0x78..+0xf9 block. Confirmed addressing-mode, and it is DRIVEN BY REGISTER
 *     ALLOCATION: in a standalone where `j` lives in a register bc31 always folds
 *     (no dec), regardless of writing `[j-1]`, `[j+1]` shift-up, or a precomputed
 *     `k=j-1`. The image's `dec` form appears because here `j` is a STACK local
 *     ([bp-4]) under the full function's register pressure. So it resolves only
 *     with the whole function's real register context (integrate + match in place),
 *     not by rewriting the index expression in isolation. (ScaleViewUp @0x4E8E was
 *     the same lesson: all "residuals" were source, closed under the bc31 we have.)
 *   - +0x10a: near call to DrawHighScores(0x5F59) -- far lcall in isolation.
 * Needs externs: HiScore g_highscores[]; g_str242[]; g_a5bb,g_a5b1,g_7aea,g_a5b7,
 *   g_a5b9 (unsigned); strcpy; mod3_0593(int); mod16_1C51(); Func5F59()=
 *   DrawHighScores; mod19_11DB(unsigned,unsigned,HiScore*,int,int,int,int).
 * Call: mod19_11DB(g_a5b9, g_a5b7, &g_highscores[insertpos], 0, 1, 0x39, 0x70).
 */
void InsertHighScore(long score, unsigned count)
{
	HiScore	newentry;
	unsigned	i, j;
	int	insertpos;

	strcpy(newentry.name, g_str242);
	newentry.score = score;
	newentry.count = count;
	for (i = 0, insertpos = -1; i < 8; i++)
	{
		if (g_highscores[i].score < newentry.score
		 || (g_highscores[i].score == newentry.score
		     && g_highscores[i].count < newentry.count))
		{
			for (j = 8; j > i; j--)
				g_highscores[j] = g_highscores[j - 1];
			g_highscores[i] = newentry;
			insertpos = i;
			g_a5bb = 1;
			break;
		}
	}
	if (insertpos != -1)
	{
		g_a5b1x = 1;
		g_7aeaw = 0x13;
		mod3_0593(1);
		Func5F59();
		mod16_1C51();
		mod16_1C51();
		g_a5b7w = (i << 4) + 0x33;
		g_a5b9 = 0x18;
		mod19_11DB(g_a5b9, g_a5b7w, &g_highscores[insertpos], 0, 1, 0x39, 0x70);
		g_a5b1x = 0;
	}
}
