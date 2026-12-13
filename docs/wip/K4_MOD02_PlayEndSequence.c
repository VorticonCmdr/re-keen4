/* K4_MOD02 @0x5D01 (274 B) -- LOGIC-COMPLETE (not byte-exact in isolation).
 * Ending/story orchestrator. Byte-exactness requires co-compiling its near-call
 * callees in order: BuildStoryPage(0x5AD3), Func5839(0x5839), Func5BBE(0x5BBE),
 * CheckDemoState(0x4461) -- in isolation they become far lcalls (+1 byte each)
 * and displacements are wrong. Also prefer chained `g_a0a3 = g_74e4 = 0;`
 * (image reuses ax=0). Two palette int-10h blocks use tables pal_4eb4 / pal_1ee
 * with the overscan byte [+0x10] set from g_a5d0 first.
 * Call shapes: mod22_030D(0); mod22_02DD(0x2a/0x40); mod23_07DE(0,0);
 *   mod13_1575(); mod13_10F9(5/0x6c); mod22_035C(0,0,0x6c); mod4_20B9(0xc);
 *   mod4_2084(); mod15_0990(&g_a5af/&g_a0f5/&g_a0f7); mod22_0152(); mod16_0132();
 *   mod13_14FC(). Guard: the mod4_20B9/Func5BBE/mod4_2084 block runs iff g_a5c7==0.
 */
void PlayEndSequence(void)
{
	pal_4eb4[0x10] = g_a5d0b;
	asm	mov	ax,ds
	asm	mov	es,ax
	asm	mov	dx,offset pal_4eb4
	asm	mov	ax,0x1002
	asm	int	0x10
	mod22_030D(0);
	mod22_02DD(0x2a);
	mod23_07DEb(0, 0);
	g_a0a3 = 0;
	g_74e4b = 0;
	mod13_1575();
	mod13_10F9b(5);
	g_a5d2 = 2;
	BuildStoryPage();
	g_a5d2 = 0;
	mod13_10F9b(0x6c);
	g_a836b = 0x8000;
	mod22_035Cb(0, 0, 0x6c);
	mod13_1575();
	pal_1ee[0x10] = g_a5d0b;
	asm	mov	ax,ds
	asm	mov	es,ax
	asm	mov	dx,offset pal_1ee
	asm	mov	ax,0x1002
	asm	int	0x10
	g_a836b = 0;
	Func5839();
	if (g_a5c7 == 0)
	{
		mod4_20B9(0xc);
		Func5BBE();
		mod4_2084();
	}
	mod15_0990b(&g_a5afw);
	mod15_0990b(&g_a0f5b);
	mod15_0990b(&g_a0f7b);
	mod22_030D(0);
	mod22_02DD(0x40);
	mod22_0152();
	mod16_0132();
	mod13_14FCb();
	CheckDemoState();
}
