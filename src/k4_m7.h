/* k4_m7.h -- canonical types + externs for the consolidated K4_MOD07.C.
 * Every module-7 function is adapted to use THESE field names/types so the
 * whole module compiles as one translation unit. Field offsets are the object
 * byte offsets (e.g. _2e is [si+0x2e]); default int, with unsigned/pointer
 * overrides where a function's codegen requires them. Adjust a field's type
 * here only if a function proves it needs it, and re-verify the others. */
#ifndef K4_M7_H
#define K4_M7_H
#include <dos.h>

typedef unsigned char byte;
typedef unsigned      word;

/* state record (ob->_1c points to one; ob->_1c->_0c is read). States are near
 * pointers into DGROUP, assigned as constants, e.g. ob->_1c = (statetype*)0x1238. */
typedef struct state {
	int _00, _02, _04, _06, _08, _0a, _0c, _0e, _10, _12, _14, _16, _18, _1a, _1c;
} statetype;

/* the game object. Fields at every even offset 0x00..0x52. */
typedef struct {
	int _00, _02, _04, _06, _08, _0a, _0c, _0e, _10, _12, _14, _16, _18, _1a;
	statetype *_1c;
	int _1e, _20;
	unsigned _22, _24, _26, _28;
	int _2a, _2c, _2e, _30, _32, _34, _36, _38, _3a, _3c, _3e, _40, _42, _44,
	    _46, _48, _4a;			/* sizeof(objtype)==0x4c (dead ob++ in F_BFA4) */
} objtype;

/* --- globals (image address = name) --- */
extern int           mapon;			/* @0xa86f (ID_CA global) */
extern byte     _seg *tinf;			/* collision tables (id: tinf) */
extern unsigned mapbwidthtable[];				/* row byte-offset table @0xc9a7 */
extern unsigned mapwidth, mapheight;			/* map width/height */
extern unsigned _seg *mapsegs[3];
extern long lasttimecount;			/* TimeCount @A5CA (placed by MOD02) */
extern int  tics;				/* tics */
extern int  g_cb3d;				/* CB3D (highest of the 3) */
extern long g_cb39;				/* CB39 time threshold (4B long) */
extern int  g_cb37;				/* CB37 (lowest of the 3) */
extern int  g_c9a3, g_c9a5;			/* signed y/x move accumulators */
extern int  g_a850, g_a852, g_a854, g_a85c;	/* facing/level flags */
extern objtype *g_a858, *g_a85a;		/* player / active object pointers */
extern int  g_c63f, g_c641, g_c643, g_c645, g_c647, g_c649, g_c64b;
extern int  g_c653, g_c6ab, g_c6ad;
extern int  g_7adc, g_7aec, g_7aee, g_7af0, g_7af2, g_7af4, g_7b60;
extern int  g_13be, g_13d0, g_1424, g_1f28, g_7ada;

#endif
