/* K4_MOD07 F_DCE9 @0xDCE9, 240B. STATUS=BYTE-EXACT-MODULO-LINK. Idioms: guard chain combined with || / &&; nested if/else; inline F_1629 tail. */
typedef unsigned word;
typedef struct { word p0[5]; word _0a; word _0c; word _0e; word p10[1]; word _12; word _14; int _16; int _18; word p1a[2]; word _1e; word _20; word p22[1]; word _24; word p26[7]; word _34; word _36; word _38; int _3a; word _3c; } objtype;
extern int g_c6ad, g_cb3d;
extern void F_D159(void);
extern void F_09e5(int a);
extern void F_120a(objtype *ob, int s);
extern void F_1629(void *a, word b, word c, word d, word e, word f);
void F_DCE9(objtype *ob)
{
	if ((ob->_38 && ob->_0e == -1) || (ob->_3c && ob->_0e == 1))
		ob->_16 = 0;
	if (ob->_3a) {
		if (ob->_3a == 0x11) {
			ob->_0c -= 0x20;
			ob->_24 -= 0x20;
			ob->_16 = 0;
			ob->_0a = (ob->_34 << 8) - 0x20;
		} else if (!g_c6ad) {
			F_09e5(0xf);
			if (ob->_3a > 1) {
				ob->_18 += 0x10;
				if (ob->_18 < 0)
					ob->_18 = 0;
			} else
				ob->_18 = 0;
			g_cb3d = 0;
		}
	}
	if (ob->_36) {
		ob->_14 = 0;
		if ((ob->_36 & 0xfff8) == 8)
			F_D159();
		else if (ob->_36 == 0x19) {
			if (!g_cb3d) {
				ob->_18 = -0x30;
				g_cb3d = 0x18;
				F_09e5(7);
				F_120a(ob, 0x112a);
			}
		}
	}
	F_1629((char *)ob + 0x46, ob->_0a, ob->_0c, ob->_1e, 0, ob->_20);
}
