/* K4_MOD02 @0x5E13 (103 B) -- reconstructed logic; 7 diffs vs image:
 *   5 = compiler instruction-scheduling in the mod14_0FA0(0x1a4,0,0) arg push
 *       (image loads 0x1a4 into dx early to keep ax=0 live across both 0-pushes;
 *       bc31 reloads ax -- not closable from C), 2 = position-dependent near-call
 *       displacement to CheckDemoState (resolves once module is in-order).
 * Needs externs: mod22_035C(int,int,int), mod23_0499(unsigned,unsigned,int,int),
 *   mod14_0FA0(int,int,int), mod13_14FC(void), g_a832, g_a834b(0xa834), g_a836;
 *   plus existing mod13_10F9, mod23_07DE, CheckDemoState.
 * Call shapes (verified from image):
 *   mod13_10F9(0x6d); mod22_035C(0,0,0x6d); mod23_07DE(g_a834b,0);
 *   mod23_0499(g_a836,g_a834b,0x2a,0xe0); mod14_0FA0(0x1a4,0,0); mod13_14FC();
 */
void Func5E13(void)
{
	g_a832 = 0;
	mod13_10F9(0x6d);
	mod22_035C(0, 0, 0x6d);
	mod23_07DE(g_a834b, 0);
	mod23_0499(g_a836, g_a834b, 0x2a, 0xe0);
	mod14_0FA0(0x1a4, 0, 0);
	mod13_14FC();
	CheckDemoState();
}
