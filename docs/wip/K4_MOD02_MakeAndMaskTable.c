/* K4_MOD02 @0x57CB MakeAndMaskTable -- BYTE-EXACT (DIFFS=0) vs image 0x57CB-0x5839.
 * 110 bytes. Needs: extern unsigned g_a0f5;  (plus mod15_071B).
 * Not enterable yet: the in-order link chain is broken upstream by ScaleViewUp's
 * compiler-gap residual (4 bytes short), so this byte-exact fn still won't match
 * in place until 0x4E8E/0x516B/0x542C are present and correct-sized.
 * Proves: bc31 matches SIMPLE functions byte-exact; the gap is complexity-specific.
 */
void MakeAndMaskTable(void)
{
	unsigned	mask;		/* bp-2 */
	byte far	*ptr;		/* bp-6:bp-4 */
	register unsigned inner, outer;	/* inner->SI, outer->DI */

	mod15_071B(&g_a0f5, 0x4000L);
	ptr = MK_FP(g_a0f5, 0);
	for (outer = 1; outer < 0x100; outer <<= 1)
		for (mask = 1; mask < 0x100; mask <<= 1)
			for (inner = 0; inner < 0x100; inner++, ptr++)
				if (inner & outer)
					*ptr = mask;
				else
					*ptr = 0;
}
