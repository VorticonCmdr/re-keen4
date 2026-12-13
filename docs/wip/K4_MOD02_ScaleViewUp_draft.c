/* K4_MOD02 @0x4E8E ScaleViewUp -- reconstructed logic, 7 residual optimizer-
 * encoding diffs vs image (double-store, inner-loop reg-alloc dead-spill,
 * tc a5ca dx-reuse). Drop into K4_MOD02.C after RenderMaskedRow when the
 * exact 1991 compiler build is available. Required externs:
 *   extern unsigned g_a0ed,g_a836,g_a5cc,g_a5ca;
 *   extern char     palette2[];
 *   extern void     mod22_0641(unsigned a,int b,int c,int d,int e);
 *   extern void     mod15_0990(unsigned *p);
 * plus existing: g_a0ef,g_a0f3,g_a0a1,g_a0a3,g_74e4,g_tc,g_a5ce,g_a5c7,
 *   mod15_071B,mod23_07DE,mod14_0F51,BuildScaleTables,RenderMaskedRow.
 * Call shapes verified from image:
 *   mod22_0641(0,0,0x140,e6,0);  mod22_0641(0,newpos,0x140,scrn[g_74e4]-newpos,0);
 *   mod23_07DE(g_a0a3+g_a0a1,0);
 */
void ScaleViewUp(void)
{
	int		inner;		/* bp-2  */
	int		i;		/* bp-4  */
	unsigned	total;		/* bp-6  */
	unsigned	cur;		/* bp-8  */
	int		step;		/* bp-0xa*/
	unsigned	facc;		/* bp-0xc*/
	unsigned	finc;		/* bp-0xe*/
	long		tc;		/* bp-0x12:bp-0x10 */
	int		yoff;		/* bp-0x14*/
	int		yseg;		/* bp-0x16*/
	unsigned	viewh;		/* bp-0x18*/
	unsigned	e6;		/* bp-0x1a*/
	unsigned	newpos;		/* bp-0x1c*/
	int		scrn[2];	/* bp-0x20/bp-0x1e */
	long		t;		/* bp-0x24:bp-0x22 */
	register int	si;

	asm	mov	ax,ds
	asm	mov	es,ax
	asm	mov	dx,offset palette2
	asm	mov	ax,0x1002
	asm	int	0x10
	asm	cli
	asm	mov	dx,0x3ce
	asm	mov	ax,0x104
	asm	out	dx,ax
	asm	sti
	t = 0x78L - *(unsigned far *)MK_FP(g_a0f3, 2);
	BuildScaleTables();
	mod15_071B(&g_a0ed, 0x1388L);
	cur = 0x100;
	step = 0x21;
	scrn[1] = scrn[0] = 0xc8;
	i = 1;
	total = 0x1e;
	while (i <= total)
	{
		if (i == total)
		{
			cur = step;
			inner = 0;
			e6 = 4;
		}
		else
		{
			cur = 0x100 - (0x100 - step) * i / total;
			inner = (int)(t * (total - i) / total);
			e6 = (i << 2) / total;
		}
		asm	xor	ax,ax
		asm	xor	dx,dx
		asm	mov	cx,0x9c4
		asm	mov	bx,[cur]
		asm	mov	es,[g_a0ed]
		asm	xor	di,di
	fill:
		asm	mov	es:[di],ah
		asm	inc	di
		asm	mov	es:[di],dl
		asm	inc	di
		asm	add	ax,bx
		asm	adc	dx,0
		asm	loop	fill
		if (i == total)
			inner = 0;
		else
			inner = (int)(t * (total - i) / total);
		viewh = *(unsigned far *)MK_FP(g_a0ed, 0x190);
		facc = 0;
		finc = 0x10000L / cur;
		g_a836 = g_a0a3 + g_a0a1;
		if (e6 > 0)
			mod22_0641(0, 0, 0x140, e6, 0);
		asm	cli
		asm	mov	dx,0x3ce
		asm	mov	ax,5
		asm	out	dx,ax
		asm	sti
		asm	cli
		asm	mov	dx,0x3c4
		asm	mov	ax,0xf02
		asm	out	dx,ax
		asm	sti
		for (si = 0; si < viewh; si++)
		{
			yseg = *(unsigned far *)MK_FP(g_a0ef, ((facc >> 8) << 1) + 4);
			yoff = g_a0ef;
			RenderMaskedRow(MK_FP(yoff, yseg), si + e6, inner,
				MK_FP(g_a0ed, 0));
			facc += finc;
		}
		g_a836 = g_a0a3 + g_a0a1;
		newpos = viewh + e6;
		if (scrn[g_74e4] > newpos)
		{
			mod22_0641(0, newpos, 0x140, scrn[g_74e4] - newpos, 0);
			scrn[g_74e4] = newpos;
		}
		mod23_07DE(g_a0a3 + g_a0a1, 0);
		g_74e4 ^= 1;
		if (g_74e4)
			g_a0a3 = 0x7c;
		else
			g_a0a3 = 0;
		tc = g_tc;
		g_a5ce = (unsigned)tc - g_a5ca;
		g_a5cc = ((unsigned *)&tc)[1];
		g_a5ca = (unsigned)tc;
		if (g_a5ce > 8)
			g_a5ce = 8;
		if (i != total)
		{
			i += g_a5ce;
			if (i > total)
				i = total;
		}
		if (mod14_0F51())
			if (g_a5c7 != 0x3b)
				g_a5c7 = 0x39;
		if (g_a5c7 != 0)
			goto done;
	}
done:
	mod15_0990(&g_a0ed);
	mod15_0990(&g_a0ef);
}
