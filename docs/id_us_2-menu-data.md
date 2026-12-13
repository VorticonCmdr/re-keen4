# ID_US_2 menu _DATA + 5 short FAR_DATA segments — reconstruction recipe

Image bytes from work/keen4.bin, DG=0x2F350 (DGROUP offset X at file 0x2F350+X); far segment at
paragraph*16. Verified by ddiff/objdiff. UserItem=18 B, UserItemGroup=22 B (both already correct
in src lines 142-152). Each far segment holds its UserItem array + terminator + its groups, in
declaration order.

## _DATA layout 0x474A.. (the pointer table was NOT wrong — unrelocated addends)
- 0x474A restartgame=gd_Continue (int 0) — ok
- 0x474C KeyMaps[11] (src 167) — ok; targets = &KbdDefs[0].<field> in ID_IN _DATA @0x3BC2
  (button0=3BC2,button1=3BC3,&firescan=0x0394,upleft=3BC4,up=3BC5,upright=3BC6,right=3BC8,
   downright=3BCB,down=3BCA,downleft=3BC9,left=3BC7)
- 0x4762 CtlNames[5] (src 770, fn-local static) -> 0x4BD7 "KEYBOARD",0x4BE0 "KEYBOARD"(2nd copy,
  not merged),0x4BE9 "JOYSTICK #1",0x4BF5 "JOYSTICK #2",0x4C01 "MOUSE" — ok
- 0x476C cj_buttonnames[4] -> 4CE2 4CE6 4CEB 4CF2  **DONE** {"Red","Blue","Yellow","Green"}
- 0x4774 cj_buttonlabels[4] -> 4CF8 4CFD 4D02 4D07  **DONE** {"Jump","Pogo","Fire","Status"}
  (defined between USL_Joy2Custom and USL_CJButtons so pool order is right)
- 0x477C string pool begins ("DEBUG\0"); predicted _DATA end 0x4EAD/0x4EAE (ID_VW ";OFOLO" at 0x4EAE)

## Remaining FAR_DATA segment fixes (each also inserts its text into the _DATA pool)
Deltas ours->image: 0x1FD5 +18, 0x1FE7 +22, 0x1FF8 +18, 0x2011 +22, 0x201A +36.

1. **soundi para 0x1FD5** (+1 item, img 112B): add 4th radio button before terminator:
   `{DefRButton(sc_Q,"QUIET ADLIB/SOUNDBLASTER")},` (text 0x47B1, hk 0x10=sc_Q). Group {8,0,0x5D,...} ok.

2. **loadsave para 0x1FE7** (+22, img 258B->pad 272): 6 items, term, loadgamegroup@0x7E,
   savegamegroup@0x94, then 4 option groups @0xAA,0xC0,0xD6,0xEC.
   - Fix the 6 load/save item hotkeys: image `01 00 00 00 0N 00 ..` N=2,3,4,5,6,7 (no sc_1.. macros;
     use the numbers): `{uii_Button,ui_Normal,2}` .. `{...,7}` (src has sc_None).
   - Option-group order in segment must be score, two, jerky, comp (src has score, comp, two).
     Customs (group+12, seg 0x1ADA): 0xAA score=USL_ScoreCustom(0x092C), 0xC0 two=USL_TwoCustom(0x09D7),
     0xD6 jerky=USL_JerkyCustom(0x0965, **add jerkygroup**, fn at src 727), 0xEC comp=USL_CompCustom(0x099E).
     Group fields all zero except custom.

3. **optionsi para 0x1FF8** (+1 item, img 112B): rewrite to 4 folders (texts are 4 separate empty
   strings 0x4818..0x481B):
   `{DefFolder(sc_S,"",&scoregroup)}` hk0x1F, `{DefFolder(sc_T,"",&twogroup)}` hk0x14,
   `{DefFolder(sc_M,"",&jerkygroup)}` hk0x32 NEW, `{DefFolder(sc_C,"",&compgroup)}` hk0x2E (now 4th).
   Matches cfg text assigns src 695-698 (score=[0],two=[1],jerky=[2],svga=[3]). Group {8,0,0x63,...} ok.

4. **keysi/joystick para 0x2011** (+22, img 142B): items MOVEMENT(hk0x32,child 1FFF:00A2) +
   BUTTONS(hk0x30,child 200B:0048) unchanged. Add 3rd custom-only group @0x78:
   `UserItemGroup far joy3group = {CustomGroup(CP_JOYSTICKMENUPIC,sc_None,USL_CJGamepad)};`
   (title 0x62, custom 0x12CC; follows joy1group@0x4C cust0x107B, joy2group@0x62 cust0x10B7).
   Add USL_CJGamepad to forward decls (defined src 1105).

5. **configi para 0x201A** (+2 items, img 188B->pad192): 7 items + term:
   `{DefFolder(sc_S,"SOUND",&soundgroup)}` child1FD5:005A, `{DefFolder(sc_M,"MUSIC",&musicgroup)}` child1FDC:0036,
   `{DefFolder(sc_O,"OPTIONS",&optionsgroup)}` NEW hk0x18 text0x4889 child1FF8:005A,
   `{uii_Folder,ui_Separated,sc_K,"USE KEYBOARD",uc_None,&keysgroup}` flags8 hk0x25 child2011:0036,
   `{DefFolder(2,"USE JOYSTICK #1",&joy1group)}` hk2, `{DefFolder(3,"USE JOYSTICK #2",&joy2group)}` hk3,
   `{DefFolder(sc_G,"",&joy3group)}` NEW hk0x22 text""@0x48BE child2011:0078, `{uii_Bad}`.
   Fix configgroup x: image {0,0,0x5C,sc_None,configi,USL_ConfigCustom} (src has x=8; custom 0x0A10).
   ponggroup follows @0xA6 custom 0x1E34.

6. **rooti para 0x2026**: PADDLE WAR hotkey = 0x19 (sc_P), src has sc_B. Other 7 rooti items ok;
   rootgroup {32,4,0x58,...} ok.

Order: cj arrays (done) -> load/save hotkeys + jerkygroup (score,two,jerky,comp) -> optionsi 4 items
-> soundi QUIET -> joy3group + 2 configi items -> configgroup x=0 + PADDLE WAR sc_P -> ddiff/objdiff.
