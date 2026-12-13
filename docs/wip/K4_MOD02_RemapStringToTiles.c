/* K4_MOD02 @0x5A53 (128 B) -- BYTE-EXACT (DIFFS=0) vs image 0x5A53-0x5AD3.
 * ASCII->font-tile remap, in place. arg: char *s (near). No externs needed.
 * Note: plain char is signed (matches image jl/jg); c += 0xdf / 0xd9 emit the
 * exact byte adds. First-try byte-exact -- a clean cascade with no optimizer traps.
 */
void RemapStringToTiles(char *s)
{
	register char	*si;
	char		c;

	for (si = s; *si != 0; si++)
	{
		c = *si;
		if (c >= 'A' && c <= 'Z')
			c += 0xdf;
		else if (c >= 'a' && c <= 'z')
			c += 0xd9;
		else if (c == '.')
			c = 0x54;
		else if (c == ',')
			c = 0x55;
		else if (c == '-')
			c = 0x56;
		else if (c == '"')
			c = 0x57;
		else if (c == ' ')
			c = 0x58;
		else if (c == '!')
			c = 0x59;
		else if (c == '\'')
			c = 0x5a;
		else if (c == '\n')
			;
		else
			c = 0x54;
		*si = c;
	}
}
