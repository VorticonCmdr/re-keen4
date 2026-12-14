#ifndef __ID_HEADS__
#define __ID_HEADS__

#include <ALLOC.H>
#include <CTYPE.H>
#include <DOS.H>
#include <ERRNO.H>
#include <FCNTL.H>
#include <IO.H>
#include <MEM.H>
#include <PROCESS.H>
#include <STDIO.H>
#include <STDLIB.H>
#include <STRING.H>
#include <stat.h>

#define __ID_GLOB__

#include "ID_TYPES.H"

typedef word    soundnames;     // sound chunk index

#include "GRAPHCK4.H"
#include "AUDIOCK4.H"

#define TEXTGR  0
#define CGAGR   1
#define EGAGR   2
#define VGAGR   3
#define GRMODE  EGAGR
#define GREXT   "EGA"
#define EXTENSION "CK4"

#include "ID_MM.H"
#include "ID_CA.H"
#include "ID_VW.H"
#include "ID_RF.H"
#include "ID_IN.H"
#include "ID_SD.H"
#include "ID_US.H"

/* ---- cross-module routines/vars not yet provided by an included header ---- */
extern byte far fardata_2032[];		/* 0x20320 BSAVE title screen (was introscn stub) */
extern void     Quit(char *error);
extern int      US_CheckParm(char *parm,char **strings);
extern int      _argc;
extern char     **_argv;

#endif
