/* K4_MOD02 @0x516B (705 B) -- STRUCTURAL RECONSTRUCTION (decoded; not yet byte-
 * verified -- heavy EGA asm + long-math RNG, a hard engine routine).
 * "Sparkle dissolve" screen transition. Fisher-Yates-shuffles a 0x140-column
 * order, then animates: each tick advances every column's source offset and
 * latch-copies 2 planes' worth of pixels via the EGA GC, revealing the new frame.
 *
 * KEY FINDINGS this pass:
 *  - 0:09BF = rand()  (Borland LCG: seed=seed*0x015a4e35+1; return (seed>>16)&0x7fff).
 *  - shuffle index j = (int)((0x140L * (long)rand()) / 0x8000)   [F_LXMUL then ldiv].
 *  - 0:0613 = long divide helper (F_LDIV family); 0:06E2 = long shift; 0:5b8 = F_LXMUL.
 *  - col[]  at [bp-0x29c] (0x140 words); prog[] at [bp-0x42c] (0x140 words).
 *  - saved[4] at [bp-0x1c..-0x16] <- globals [0x23a..0x240] (restored? view state).
 *  - EGA per-plane copy uses GC index 8 (bitmask = 1<<(src&7)) then 4 writes with
 *    SC map-mask 0x102/0x202/0x402/0x802 + GC read-map 0x004/0x104/0x204/0x304,
 *    each `bl=es:[src]; xchg es:[dst],bl` -- latch move, reproduce as inline asm.
 *
 * Decoded algorithm:
 *   for (i=0;i<0x140;i++) col[i]=i;
 *   for (i=0;i<0x140;i++){ j=(int)((0x140L*rand())/0x8000);
 *                          t=col[j]; col[j]=col[i]; col[i]=t; }
 *   for (i=0;i<0xc8;i++) prog[i]=col[i];
 *   mod22_0152();
 *   if (g_74e4){ g_a836=g_a0a1+0x7c; g_a834=g_a0a1; }
 *   else       { g_a836=g_a0a1;      g_a834=g_a0a1+0x7c; }
 *   mod23_07DE(g_a834,0); mod22_035C(0,0,0x6d);
 *   planew = g_a834-g_a836;  es = g_a830;
 *   for (i=0;i<0x168;i++){
 *       rowstart = (i-0xa0 < 0) ? 0 : i-0xa0;
 *       rowend   = (i >= 0xc8) ? 0xc7 : i;
 *       for (c=rowstart; c<=rowend; c++){
 *           destbase = g_a836 + ylook_a5d6[c];
 *           for (plane=0; plane<2; plane++){
 *               srccol = col[prog[c]];
 *               if (++prog[c]==0x140) prog[c]=0;
 *               /* --- inline asm: set GC bitmask 1<<(srccol&7), then 4-plane
 *                  latch move from es:[destbase + ylook/src] ... --- */
 *           }
 *       }
 *       /* mod14_0FA0 pumped once per tick in the full flow */
 *   }
 *   mod23_0AD7(1);
 *   if (mod14_0F51() && g_a5c7!=0x3b) g_a5c7=0x39;
 *   if (g_a5c7!=0){ GC set/reset=0xff08; SC map-mask=0xf02; return; }  // early-out path
 *   // else fall-through path also resets GC/SC then mod14_0FA0(0,0x1a4,0) and returns.
 *
 * Needs externs: ylook_a5d6[], g_a0a1,g_a830,g_a834,g_a836,g_74e4 (unsigned),
 *   g_a5c7 (char), saved globals @0x23a..0x240; rand(); mod22_0152/035C/ ;
 *   mod23_07DE/0AD7; mod14_0F51/0FA0. RESIDUAL RISK: long-math helper selection
 *   for the RNG scale, nested-loop codegen, and lea [bp-disp] table indexing.
 */
