/* Keen 4 graphics chunk layout (GRAPHCK4.H).
 * TODO(stage5): values below are PLACEHOLDERS (Keen Dreams values) until the
 * real Keen 4 boundaries are derived from the image (grstarts / CAL_SetupGrFile).
 * The decompression core (CAL_HuffExpand/CarmackExpand) does not use these. */
#define NUMCHUNKS    4751	/* 0x128f - from image CA_ClearAllMarks memset */
#define NUMFONT      3	/* STARTFONTM-STARTFONT */
#define NUMFONTM     0
#define NUMPICS      115	/* 0x1cc/4 - from CAL_SetupGrFile pictable alloc */
#define NUMPICM      3	/* 0xc/4 - from CAL_SetupGrFile picmtable alloc */
#define NUMSPRITES   397	/* 0x1bea/18 - from CAL_SetupGrFile spritetable alloc */
#define NUMTILE8    108
#define NUMTILE8M    36
#define NUMTILE16    1296
#define NUMTILE16M    2916
#define NUMTILE32    0
#define NUMTILE32M    0
#define STRUCTPIC    0
#define STRUCTPICM   1
#define STARTFONT    3
#define STARTFONTM   6	/* from VW_MeasureMPropString (=STARTPICS, NUMFONTM=0) */
#define STARTPICS    6	/* from VW_DrawPic pictable index (chunk-6) */
#define STARTPICM    121	/* 0x79 = STARTPICS+NUMPICS, from VW_DrawMPic */
#define STARTSPRITES 0x7c	/* 124 - from CAL_ExpandGrChunk */
#define STARTTILE8    0x209
#define STARTTILE8M    0x20a
#define STARTTILE16    0x20b
#define STARTTILE16M    0x71b
#define STARTTILE32    0x127f
#define STARTTILE32M    0x127f
#define STARTEXTERNS 0x127f
#define STRUCTSPRITE 2
