/* K4_MOD02 @0x6195 (33 B) -- LOGIC-COMPLETE. Final function of module 2.
 * Sets the load flag, calls mod14_08B6(), loads level 4 (world map) via
 * LoadLevelChunk(4), clears the flag. The only residual is the near call to
 * LoadLevelChunk(0x5E7A): far lcall (+1 byte) + wrong displacement in isolation,
 * resolves when co-compiled in order. Needs externs: g_a5b1 (unsigned);
 * mod14_08B6(void); LoadLevelChunk(int).
 * Call chain now fully reconstructed: LoadWorldMap -> LoadLevelChunk -> Func5F59.
 */
void LoadWorldMap(void)
{
	g_a5b1x = 1;
	mod14_08B6();
	LoadLevelChunk(4);
	g_a5b1x = 0;
}
