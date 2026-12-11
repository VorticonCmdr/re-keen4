#ifndef __ID_HEADS__
#define __ID_HEADS__
#include "ID_TYPES.H"

typedef word    soundnames;     // sound chunk index

#include "ID_SD.H"

/* ---- cross-module routines/vars referenced by ID_SD.C ---- */
extern void     Quit(char *error);
extern int      US_CheckParm(char *parm,char **strings);
extern int      _argc;
extern char     **_argv;
/* game-specific audio chunk layout (fixup wildcards; real values Stage 5) */
#define STARTPCSOUNDS    0
#define STARTADLIBSOUNDS 0x34	/* 52 - from image SD_SetSoundMode (audio chunk layout) */
extern unsigned audiosegs[];
#endif
