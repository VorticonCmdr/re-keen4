/* K4_MOD02 @0x542C (927 B) -- STRUCTURAL RECONSTRUCTION (fully decoded; byte-exact
 * pass deferred to full-module assembly: 5 in-module near calls + imul table
 * codegen + a 5-exit dispatch whose branch layout is bc-version sensitive).
 * The main level setup + play + outcome dispatcher.
 *
 * NEAR-CALL MAP (all resolve in-module once assembled in order):
 *   0x691->0x4AF1 CompileMask   0x5b->0x44BB ExpandSprite   0x3de->0x483D DrawView
 *   0xa2e->0x4E8E ScaleViewUp    0xd0b->0x516B DissolveScreen
 * Far calls (reloc-masked): mod13_1575/10F9/14FC, mod22_030D/02DD/035C/0152,
 *   mod23_07DE/0499, mod15_071B/0990/0A5B, mod16_0132, mod14_0EED/08B6,
 *   mod20_2580, mod3_0063, mod5_09A5.
 *
 * Decoded flow:
 *   flag=0; mod13_1575();
 *   pal_4eb4[0x10]=g_a5d0; EGA set-palette int 10h (table 0x4eb4);
 *   mod22_030D(0); mod22_02DD(0xf8); mod13_10F9(0x6d/0x1280/0x1281);
 *   g_a0f1=g_a071; g_a0f3=g_a06f; SC map-mask 0x102;
 *   es=g_a0f1; g_a0d7 = es:[2]+0xc8; mod23_07DE(0,(g_a0d7>>3)+1);
 *   for(i=0;i<0xc8;i++)                 // blit bg tiles
 *       CompileMask((word far*)MK_FP(g_a0f1, ((word far*)g_a0f1)[i+2]),
 *                   (byte far*)MK_FP(0xa000, ylook_a5d6[i]+0x19));
 *   mod23_0499(0,0x6d,0x7c,0xc8);
 *   es=g_a0f3; g_a0db=((es:[2]+7)>>3); g_a0db=(g_a0db+3)&0xfffe; size=g_a0db*0x64;
 *   for(j=0;j<8;j++) MM_GetPtr(&g_a0dd[j],(long)size);   // 8 shifted mask planes
 *   g_a0f1=g_a071; g_a0f3=g_a06f;
 *   for(i=0;i<0x64;i++){ tbl[i].x=tbl[i].y=(word)(i*g_a0db);  // imul
 *       CompileMask((word far*)MK_FP(g_a0f3,((word far*)g_a0f3)[i*2+2]),
 *                   (byte far*)MK_FP(g_a0dd[0], tbl[i].x)); }
 *   for(k=1;k<8;k++){ ds=g_a0dd[k-1]; es=g_a0dd[k]; cx=size;   // rcr-shift planes
 *       asm{ clc; xor si,si; xor di,di; L: lodsb; rcr al,1; stosb; loop L } ds=ss; }
 *   pal border [0x218]=[0x229]=g_a5d0; EGA set-palette int10h (table 0x208);
 *   for(i=0;i<4;i++) ExpandSprite(i);
 *   g_74e6=0; g_74ec=0; g_74ea=0xffff; DrawView();
 *   for(i=0;i<4;i++) MM_FreePtr(&g_a0cd[i]);
 *   for(j=0;j<8;j++) MM_FreePtr(&g_a0dd[j]);
 *   if(g_a5c7==0) ScaleViewUp();
 *   if(g_a5c7==0){ DissolveScreen(); flag=1; }
 *   MM_SetPurge(&g_a06f,3); MM_SetPurge(&g_a071,3);
 *   mod22_030D(0); mod22_02DD(0x40); mod22_0152(); mod16_0132(); mod13_14FC();
 *   // ---- 5-exit outcome dispatch (sets g_7af2 state code) ----
 *   if(g_a5c7!=0){
 *       if(g_a5c7==0x3b){ mod5_09A5(); return; }
 *       if(flag==0){
 *           mod16_0132(); mod13_10F9(0x6d); mod22_035C(0,0,0x6d);
 *           mod23_07DE(g_a836,0); mod14_0EED(); mod13_14FC();
 *           if(g_7af4){ g_7af2=5; g_474a=2; mod14_08B6(); mod3_0063(); return; }
 *       }
 *       mod20_2580();
 *       if(g_474a){ g_7af2=5; return; }
 *       if(g_a5bd){ g_7af2=6; return; }
 *   }
 *   return;   // a5c7==0 or a5bd==0: plain cleanup return
 */
