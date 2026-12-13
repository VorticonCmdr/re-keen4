/* K4_MOD02 @0x5E7A (223 B) -- LOGIC-COMPLETE, structurally BYTE-EXACT (223/223).
 * Only 3 residual bytes, all link-resolved (not logic):
 *   +0xb1  guarded call to Func5F59(0x5F59): far lcall in isolation -> near when
 *          co-compiled (image also has a leading `nop` before push cs;call -- a
 *          1-byte alignment detail to re-check once Func5F59 is present).
 *   +0xd8  CheckDemoState near-call displacement (positional; resolves at link).
 * Level-chunk loader: reads 2-word chunk header via far ptr, MM_GetPtr+MM_SetLock,
 * _fmemcpy expand (src skips the 4-byte header), MM_FreePtr the compressed copy.
 * Param cached in SI by -O. Needs externs: levelChunk_7b6f[],g_7aea,g_a5c3,g_a5c5,
 *   g_a5b1 (unsigned); mod15_0ADE(unsigned*,int); mod15_0990(unsigned*);
 *   mod14_0D8F(unsigned,unsigned); mod14_0DAF(); mod3_0593(int); mod22_0982();
 *   mod13_14FC(); mod4_21B8(); Func5F59(); plus existing mod3_0063, mod13_10F9,
 *   mod15_071B(unsigned*,unsigned long), _fmemcpy, CheckDemoState.
 * Call shapes: mod15_071B(&g_a5c5,g_a5c3); mod15_0ADE(&g_a5c5,1);
 *   _fmemcpy(MK_FP(g_a5c5,0),MK_FP(levelChunk[lvl],4),g_a5c3);
 *   mod15_0990(&levelChunk[lvl]); mod14_0D8F(g_a5c5,g_a5c3); mod3_0593(1).
 */
void LoadLevelChunk(int level)
{
	unsigned far	*chunk;		/* bp-4:bp-2 = MK_FP(levelChunk[level],0) */

	mod3_0063();
	level += 0x128a;
	mod13_10F9b(level);
	chunk = (unsigned far *)MK_FP(levelChunk_7b6f[level], 0);
	g_7aea = chunk[0];
	g_a5c3 = chunk[1];
	mod15_071B(&g_a5c5, g_a5c3);
	mod15_0ADE(&g_a5c5, 1);
	_fmemcpy((void far *)MK_FP(g_a5c5, 0),
		 (void far *)MK_FP(levelChunk_7b6f[level], 4), g_a5c3);
	mod15_0990v(&levelChunk_7b6f[level]);
	mod14_0D8F(g_a5c5, g_a5c3);
	mod3_0593(1);
	if (g_a5b1 != 0)
		Func5F59();
	mod4_21B8();
	mod14_0DAF();
	mod15_0990v(&g_a5c5);
	mod22_0982();
	mod13_14FCv();
	CheckDemoState();
}
