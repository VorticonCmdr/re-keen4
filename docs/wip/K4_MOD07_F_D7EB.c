/* K4_MOD07 F_D7EB @0xD7EB, 39B, STATUS=BYTE-EXACT-MODULO-LINK (tail stub in F_D659 range). */
typedef unsigned word;
typedef struct { word p0[5]; word _0a; word _0c; word p0e[7]; word _1e; word _20; word p22[20]; word _4a[1]; } objtype;
extern void F_1629(void *a, word b, word c, word d, word e, word f);
void F_D7EB(objtype *ob)
{
	F_1629((char *)ob + 0x46, ob->_0a, ob->_0c, ob->_1e, 0, ob->_20);
}
