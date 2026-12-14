# BSS game-global ownership map (for K4_STUBS relocation)

Generated from K4_STUBS.C stubs x K4_MOD*.C references. Relocate each
single-owner stub into its owning module (correct type/size, declaration
order = offset order) so link-order cumulative _BSS/_COMDEF_ places it at
its real DGROUP offset. Verify against fresh KEEN4.MAP + engine-bss-ground-truth.md.

Total stubs: 218

## K4_MOD01.C (6)
  g_7a96 g_7a9a g_7b5a g_7b5c g_memstat thinktable

## K4_MOD02.C (43)
  arr5fd2 arr74e0 dstsegs g_74e4 g_74e6 g_74e8 g_74ea g_74ec g_74ee g_a0a1 g_a0a3 g_a0a5 g_a0a7 g_a0a9 g_a0ab g_a0ad g_a0af g_a0b1 g_a0b3 g_a0b5 g_a0b7 g_a0d7 g_a0d9 g_a0db g_a0ed g_a0ef g_a0f1 g_a0f3 g_a0f5 g_a0f7 g_a0f9 g_a0fd g_a5af g_a5bb g_a5d4 g_a830 g_highscores g_str242 heights leftedge_a0ff scaler_a28f widths yscale_a0dd

## K4_MOD03.C (10)
  g_6020fp g_7aa0 g_7ad4 g_7ad8 g_a838 g_a83c g_a840 g_a844 g_a846 g_a868

## K4_MOD04.C (35)
  g_6020 g_6022 g_7af6 g_a095 g_a099 g_a09d g_a873 g_a875 g_a877 g_a879 g_a87b g_a87d g_a87f g_a881 g_a883 g_c637 g_c639 g_c63b g_c63d g_c6af g_c6b1 g_c6b3 g_c6bd g_c6bf g_c6c1 g_c6c3 g_c6c5 g_c7c9 g_c7cb g_c7cd g_c7db g_c7dd g_c917 g_lastobj g_objfreelist

## K4_MOD05.C (13)
  arrA arrB arttext g_c925 g_c927 g_c931 numpages pagenum scv0 scv1 scv2 scv3 str2

## K4_MOD06.C (16)
  g_c983 g_c985 g_c987 g_c989 g_c98b g_c98d g_c98f g_c991 g_c993 g_c995 g_c997 g_c999 g_c99b g_c99d g_c99f g_c9a1

## K4_MOD07.C (3)
  g_cb37 g_cb39 g_cb3d

## K4_MOD08.C (2)
  g_7a9e g_cb41

## K4_MOD09.C (1)
  g_cbbd

## MULTI-referenced (64) -- need original owner, not first referencer
  g_3bd6: K4_MOD04.C,K4_MOD03.C,K4_MOD08.C
  g_474a: K4_MOD04.C,K4_MOD03.C,K4_MOD02.C,K4_MOD01.C
  g_6025: K4_MOD02.C,K4_MOD01.C
  g_7a98: K4_MOD04.C,K4_MOD01.C
  g_7a9c: K4_MOD03.C,K4_MOD08.C
  g_7ad2: K4_MOD04.C,K4_MOD03.C,K4_MOD08.C
  g_7ad6: K4_MOD04.C,K4_MOD03.C
  g_7ada: K4_MOD04.C,K4_MOD07.C,K4_MOD03.C,K4_MOD09.C,K4_MOD08.C
  g_7adc: K4_MOD04.C,K4_MOD07.C
  g_7ade: K4_MOD04.C,K4_MOD12.C,K4_MOD08.C,K4_MOD11.C
  g_7ae0: K4_MOD04.C,K4_MOD03.C,K4_MOD09.C
  g_7ae2: K4_MOD04.C,K4_MOD07.C,K4_MOD03.C,K4_MOD09.C
  g_7aea: K4_MOD04.C,K4_MOD03.C,K4_MOD09.C,K4_MOD08.C,K4_MOD02.C,K4_MOD01.C
  g_7aec: K4_MOD04.C,K4_MOD07.C,K4_MOD03.C,K4_MOD09.C,K4_MOD08.C
  g_7aee: K4_MOD04.C,K4_MOD07.C,K4_MOD03.C,K4_MOD09.C
  g_7af0: K4_MOD04.C,K4_MOD07.C,K4_MOD03.C,K4_MOD06.C,K4_MOD11.C
  g_7af2: K4_MOD04.C,K4_MOD07.C,K4_MOD03.C,K4_MOD09.C,K4_MOD12.C,K4_MOD08.C,K4_MOD02.C,K4_MOD11.C,K4_MOD01.C
  g_7af4: K4_MOD04.C,K4_MOD07.C,K4_MOD03.C,K4_MOD02.C,K4_MOD01.C
  g_7b0a: K4_MOD04.C,K4_MOD03.C
  g_7b5e: K4_MOD04.C,K4_MOD03.C,K4_MOD01.C
  g_7b60: K4_MOD07.C,K4_MOD01.C
  g_7b6e: K4_MOD03.C,K4_MOD09.C,K4_MOD08.C
  g_a5b1: K4_MOD04.C,K4_MOD03.C,K4_MOD08.C,K4_MOD02.C
  g_a5b3: K4_MOD04.C,K4_MOD03.C,K4_MOD09.C,K4_MOD02.C
  g_a5b5: K4_MOD04.C,K4_MOD03.C,K4_MOD09.C,K4_MOD02.C
  g_a5bd: K4_MOD04.C,K4_MOD02.C
  g_a5c8: K4_MOD04.C,K4_MOD02.C
  g_a5d0: K4_MOD04.C,K4_MOD02.C
  g_a5d2: K4_MOD02.C,K4_MOD05.C
  g_a848: K4_MOD04.C,K4_MOD03.C
  g_a84a: K4_MOD04.C,K4_MOD03.C
  g_a850: K4_MOD07.C,K4_MOD09.C,K4_MOD08.C
  g_a852: K4_MOD04.C,K4_MOD07.C,K4_MOD03.C,K4_MOD09.C,K4_MOD08.C
  g_a854: K4_MOD07.C,K4_MOD08.C
  g_a856: K4_MOD04.C,K4_MOD03.C,K4_MOD09.C,K4_MOD08.C
  g_a858: K4_MOD10.C,K4_MOD04.C,K4_MOD07.C,K4_MOD03.C,K4_MOD09.C,K4_MOD12.C,K4_MOD06.C,K4_MOD08.C,K4_MOD11.C
  g_a85a: K4_MOD10.C,K4_MOD04.C,K4_MOD07.C,K4_MOD03.C,K4_MOD09.C,K4_MOD12.C,K4_MOD08.C,K4_MOD11.C
  g_a85c: K4_MOD04.C,K4_MOD07.C,K4_MOD03.C
  g_a85e: K4_MOD04.C,K4_MOD03.C
  g_a860: K4_MOD04.C,K4_MOD03.C,K4_MOD09.C
  g_a871: K4_MOD04.C,K4_MOD03.C
  g_c63f: K4_MOD04.C,K4_MOD07.C
  g_c641: K4_MOD04.C,K4_MOD07.C
  g_c643: K4_MOD04.C,K4_MOD07.C,K4_MOD08.C
  g_c645: K4_MOD04.C,K4_MOD07.C
  g_c647: K4_MOD04.C,K4_MOD07.C,K4_MOD08.C
  g_c649: K4_MOD04.C,K4_MOD07.C,K4_MOD09.C
  g_c64b: K4_MOD04.C,K4_MOD07.C,K4_MOD09.C,K4_MOD08.C
  g_c64f: K4_MOD04.C,K4_MOD08.C
  g_c653: K4_MOD04.C,K4_MOD07.C
  g_c6a5: K4_MOD04.C,K4_MOD06.C,K4_MOD08.C
  g_c6a7: K4_MOD04.C,K4_MOD06.C,K4_MOD08.C
  g_c6ab: K4_MOD04.C,K4_MOD07.C,K4_MOD12.C,K4_MOD11.C
  g_c6ad: K4_MOD04.C,K4_MOD07.C
  g_c7cf: K4_MOD04.C,K4_MOD06.C,K4_MOD08.C
  g_c7d1: K4_MOD04.C,K4_MOD06.C,K4_MOD08.C
  g_c7d3: K4_MOD04.C,K4_MOD08.C
  g_c7d5: K4_MOD04.C,K4_MOD08.C
  g_c7d7: K4_MOD04.C,K4_MOD06.C,K4_MOD08.C
  g_c7d9: K4_MOD04.C,K4_MOD08.C
  g_c9a3: K4_MOD10.C,K4_MOD07.C,K4_MOD09.C,K4_MOD12.C,K4_MOD06.C,K4_MOD08.C,K4_MOD11.C
  g_c9a5: K4_MOD10.C,K4_MOD07.C,K4_MOD09.C,K4_MOD12.C,K4_MOD06.C,K4_MOD08.C,K4_MOD11.C
  scan: K4_MOD04.C,K4_MOD12.C,K4_MOD05.C,K4_MOD01.C
  str: K4_MOD05.C,K4_MOD01.C

## NOT referenced by any K4_MOD (25) -- engine communals / define in engine modules
  TEDDeath cfg_7a96 cfg_a5c7 cfg_c64f cfg_c651 cfg_c6bb cfg_c6c5 cfg_c6cb cfg_cc87 cfg_cc8f cfg_e76a cfg_e880 cfg_e882 cfg_e884 cfg_e886 cj_buttonmap firescan in_gate in_k0 in_k1 in_k2 in_k3 nopanflag showscorebox vblsyncflag
