/* K4_MOD02 @0x5BBE (323 B) -- STRUCTURAL DECODE. Compiled-scaler driver: the
 * horizontally-scrolling background/parallax renderer that INVOKES the scaler
 * code built by @0x5839. Core is inline asm (register-level call into generated
 * code), so byte-exactness needs asm + full-module assembly.
 *
 * Per-frame: resets scroll accumulators (a5cc/a5ca/a5c1/a5bf/a5ce=0); sets EGA
 * GC mode 5 (data-rotate/write-mode) and SC map-mask 0x8; then:
 *   acc = 0;                                    // [bp-6]
 *   do {
 *     for (si = 0xc7; si >= 0; si--) {
 *       col = acc - leftedge_a0ff[si];          // [bx-0x5f01] table, word
 *       if (col < 0 || col >= g_a0fd) a5c8 = 0; // off-screen -> blank
 *       else a5c8 = col * 0x2a;                 // imul 0x2a = scaled src offset
 *       a0fb = scalerPtrHi[si]; a0f9 = scalerPtrLo[si];   // far code ptr table
 *                                               // [bx-0x5d6f]/[bx-0x5d71], stride 4
 *       // --- inline asm: invoke the compiled scaler ---
 *       //   es=g_a830; di=g_a0a3; ds=g_a0f5;
 *       //   push bp; bp=ss:[a5c8]; ax=ss:[a0f7]; xor bh,bh;
 *       //   cli; lcall ss:[a0f9]; sti; pop bp; ax=ss; ds=ax;
 *     }
 *     mod23_07DE(g_a0a3, 0);
 *     g_74e4 ^= 1;  g_a0a3 = g_74e4 << 0xf;     // double-buffer page flip
 *     // scroll physics: a5ce += (a5bf - a5ca); a5cc:a5ca = a5c1:a5bf;
 *     // if (a5ce > 0x14) a5ce = 0x14;  acc += a5ce>>2;  a5ce &= 3;
 *     if (mod14_0F51() && g_a5c7!=0x3b) g_a5c7 = 0x39;   // poll input
 *   } while (g_a5c7==0 && g_a0fd+0x190 >= acc);
 *
 * Needs: leftedge/scalerptr tables (0xa0ff-0x5f01, -0x5d6f/-0x5d71 stride-4);
 *   g_a5c8,a0fb,a0f9,a830,a0a3,a0f5,a0f7,a0fd,74e4,a5ce,a5ca,a5cc,a5bf,a5c1
 *   (unsigned), g_a5c7 (char); mod23_07DE; mod14_0F51.
 * PAIR: @0x5839 builds the scaler code this calls; both are the hardest in mod 2.
 */
