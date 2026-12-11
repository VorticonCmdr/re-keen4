/* Keen 4 graphics chunk layout (GRAPHCK4.H).
 * TODO(stage5): values below are PLACEHOLDERS (Keen Dreams values) until the
 * real Keen 4 boundaries are derived from the image (grstarts / CAL_SetupGrFile).
 * The decompression core (CAL_HuffExpand/CarmackExpand) does not use these. */
#define NUMCHUNKS    4751	/* 0x128f - from image CA_ClearAllMarks memset */
#define NUMFONT      1
#define NUMFONTM     0
#define NUMPICS      65
#define NUMPICM      2
#define NUMSPRITES   297
#define NUMTILE8     72
#define NUMTILE8M    36
#define NUMTILE16    1440
#define NUMTILE16M   1206
#define NUMTILE32    0
#define NUMTILE32M   0
#define STRUCTPIC    0
#define STRUCTPICM   1
#define STARTFONT    3
#define STARTFONTM   4
#define STARTPICS    4
#define STARTPICM    69
#define STARTSPRITES 71
#define STARTTILE8   368
#define STARTTILE8M  369
#define STARTTILE16  370
#define STARTTILE16M 1810
#define STARTTILE32  3016
#define STARTTILE32M 3016
#define STARTEXTERNS 3016
#define STRUCTSPRITE 2
