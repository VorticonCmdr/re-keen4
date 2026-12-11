#ifndef __TYPES__
#define __TYPES__
typedef enum {false,true}       boolean;
typedef unsigned char           byte;
typedef unsigned int            word;
typedef unsigned long           longword;
typedef byte *                  Ptr;

typedef struct { int x,y; }     Point;
typedef struct { Point ul,lr; } Rect;

#define nil     ((void *)0)
#endif
