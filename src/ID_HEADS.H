#ifndef __ID_HEADS__
#define __ID_HEADS__

#include <ALLOC.H>
#include <DOS.H>
#include <MEM.H>
#include <STDIO.H>
#include <STDLIB.H>
#include <STRING.H>

#include "ID_TYPES.H"

typedef word    soundnames;     // sound chunk index

#include "ID_MM.H"
#include "ID_IN.H"
#include "ID_SD.H"

/* ---- cross-module routines/vars ---- */
extern void     Quit(char *error);
extern int      US_CheckParm(char *parm,char **strings);
extern int      _argc;
extern char     **_argv;

/* ID_CA.C */
extern void     CA_OpenDebug(void);
extern void     CA_CloseDebug(void);

/* ID_VW.C (debug memory display) */
extern void     VW_SetScreen(unsigned crtc,unsigned pelpan);
extern void     VW_SetLineWidth(int width);
extern void     VW_SetDefaultColors(void);
extern void     VW_ColorBorder(int color);
extern void     VW_Plot(unsigned x,unsigned y,unsigned color);
extern void     VW_Hlin(unsigned xl,unsigned xh,unsigned y,unsigned color);
extern unsigned bufferofs;
extern int      bordercolor;

/* game-specific audio chunk layout (fixup wildcards; real values Stage 5) */
#define STARTPCSOUNDS    0
#define STARTADLIBSOUNDS 0x34	/* 52 - from image SD_SetSoundMode (audio chunk layout) */
extern unsigned audiosegs[];
#endif
