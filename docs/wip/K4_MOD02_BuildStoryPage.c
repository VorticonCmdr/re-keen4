/* K4_MOD02 @0x5AD3 (235 B) -- BYTE-EXACT (DIFFS=0) when co-compiled with
 * RemapStringToTiles (its immediate predecessor at 0x5A53; the push cs;call near
 * then lands the exact displacement). Parses far story text at 0x1f32:0 into
 * lines, lays them out, movedata()s to a buffer, clears via mod22_0641.
 * Frame note: buf is char[0x50] (scalars src+c occupy the 6-byte [bp-6..-1]
 * block above it) -> sub sp,0x56. buf[0x51] would mis-size the frame.
 * Needs externs: g_a5b3,g_a5b5,g_a5b7,g_a836,g_a832,g_a0fd,g_a0f7 (unsigned);
 *   mod19_0EB1(char*); mod22_0641(unsigned,int,int,int,int); movedata (mem.h);
 *   plus existing g_a830, ylook_a5d6, mod15_071B, and RemapStringToTiles defined
 *   immediately before it.
 * Call shapes: mod19_0EB1(buf); mod15_071B(&g_a0f7,g_a836);
 *   movedata(g_a830,0,g_a0f7,0,g_a836); mod22_0641(0,0,0x140,0xc8,0).
 */
void BuildStoryPage(void)
{
	char far	*src;		/* bp-4:bp-2 */
	char		c;		/* bp-5 */
	char		buf[0x50];	/* bp-0x56 */
	register char	*si;

	g_a5b5 = 0;
	g_a5b3 = 0x150;
	g_a5b7 = 1;
	g_a836 = 0;
	g_a832 = 0;
	src = (char far *)MK_FP(0x1f32, 0);
	g_a0fd = 0;
	while (*src != 0)
	{
		si = buf;
		do
		{
			c = *src++;
			*si++ = c;
		} while (c != '\n' && c != 0);
		*si = 0;
		RemapStringToTiles(buf);
		mod19_0EB1(buf);
		g_a836 += ylook_a5d6[g_a5b7];
		g_a0fd += g_a5b7;
		g_a5b7 = 0;
	}
	mod15_071B(&g_a0f7, g_a836);
	asm	cli
	asm	mov	dx,0x3ce
	asm	mov	ax,0x104
	asm	out	dx,ax
	asm	sti
	movedata(g_a830, 0, g_a0f7, 0, g_a836);
	g_a836 = 0;
	mod22_0641(0, 0, 0x140, 0xc8, 0);
}
