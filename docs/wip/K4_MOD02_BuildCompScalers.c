/* K4_MOD02 @0x5839 (538 B) -- STRUCTURAL DECODE. The compiled-scaler EMITTER:
 * generates native x86 draw code into a buffer for each of 0xc8 sprite scales.
 * The hardest function in module 2 (self-modifying/code-generating + long-math);
 * byte-exactness needs the shipping compiler. Pairs with @0x5BBE (the driver).
 *
 * Flow:
 *   MakeAndMaskTable();                       // push cs;call 0x57CB (banked, adjacent)
 *   MM_GetPtr(&g_a5af, 0x2e630L);             // the code buffer
 *   es:di = g_a5af:0;
 *   for (s = 0xc7; s >= 0; s--) {
 *     mod22_0576(0, 0x140, s, 1, es);         // decode/stage chunk s
 *     scalerPtr[s] = (es:di) far;             // [bx-0x5d6f]/[bx-0x5d71] stride 4
 *     // --- long math: compute per-column source step via 0:0613 (ldiv) and
 *     //     0:06E2 (lshift); width = chunkheight*2 etc. ---
 *     // emit routine PROLOGUE (bytes via stosw/stosb):
 *     //   8c d1 | 8e d0 | 81 c7 <destoff> | 30 c0        (seg setup; di+=destoff; xor al)
 *     // per source column (si loop, col<width):
 *     //   if (srcrow != lastrow) { 8a 5e <row> ;         // mov bl,[bp+row]
 *     //                            0a 87 <mask16> }       // or al,[bx+mask]
 *     //   ... accumulate; when bitpos wraps (==8): aa 30 c0  (stosb; xor al,al)
 *     // EPILOGUE: aa | 8e d1 | cb                          (stosb; mov ss,cx...; retf)
 *     // normalize es:di -> es += di>>4; di &= 0xf;
 *     mod23_0499(g_chunkbase[s], g_chunkbase[s]+0x8000, 0x28, 1, es);  // register the code
 *     if (g_a5c7) break;
 *   }
 *
 * Emitted-opcode constants that must match exactly: 0xd18c,0xd08e,0xc781,0xc030,
 *   0x5e8a,0x870a,0x30aa,0xc0,0xaa,0xd18e,0xcb (the generated scaler's instrs).
 * Long helpers: 0:0613 = long-divide, 0:06E2 = long-shift (see DissolveScreen).
 * Needs: g_a5af, scalerPtr tables, g_chunkbase_a5d6[], g_a5c7; MakeAndMaskTable,
 *   MM_GetPtr(long), mod22_0576, mod23_0499. RESIDUAL RISK: everything (emitted
 *   immediates via stosw scheduling + long-math helper selection + es-normalize).
 */
