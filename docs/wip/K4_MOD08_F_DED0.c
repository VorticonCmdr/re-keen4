/* F_DED0 @0DED0 83B: planar-tile column blit. Copies 4 rows of 8 bytes: src = g_7f81:(tile<<5), dest = destseg:dest,
 * 8 bytes per row written with stride `width` (byte-stepped column copy), dest += adv per row. */
#include <dos.h>
typedef unsigned char byte;
typedef unsigned word;

typedef struct {
	word	_00[2];		/* 0x00..0x03 */
	int	_04;		/* 0x04 */
	word	_06;		/* 0x06 */
	int	_08;		/* 0x08 */
	int	y;		/* 0x0a */
	int	x;		/* 0x0c */
	int	_0e;		/* 0x0e state/dir */
	word	_10;		/* 0x10 */
	int	_12;		/* 0x12 */
	word	_14;		/* 0x14 */
	int	xmove;		/* 0x16 */
	int	ymove;		/* 0x18 */
	word	_1a;		/* 0x1a */
	int	_1c;		/* 0x1c */
	int	_1e;		/* 0x1e */
	int	_20;		/* 0x20 */
	word	_22[7];		/* 0x22..0x2f */
	word	_30[3];		/* 0x30..0x35 */
	int	_36;		/* 0x36 */
	int	_38;		/* 0x38 */
	word	_3a;		/* 0x3a */
	int	_3c;		/* 0x3c */
	int	_3e;		/* 0x3e */
	int	_40;		/* 0x40 */
	word	_42[2];		/* 0x42..0x45 */
	void	*_46;		/* 0x46 */
} objtype;

extern word g_7f81;

void F_DED0(word tile, word dest, word destseg, word width, word adv)
{
	word srcseg = g_7f81;
	asm	mov	si,tile
	asm	shl	si,1
	asm	shl	si,1
	asm	shl	si,1
	asm	shl	si,1
	asm	shl	si,1
	asm	mov	ds,srcseg
	asm	mov	es,destseg
	asm	mov	cx,4
rowloop:
	asm	mov	bx,width
	asm	dec	bx
	asm	mov	di,dest
	asm	movsb
	asm	add	di,bx
	asm	movsb
	asm	add	di,bx
	asm	movsb
	asm	add	di,bx
	asm	movsb
	asm	add	di,bx
	asm	movsb
	asm	add	di,bx
	asm	movsb
	asm	add	di,bx
	asm	movsb
	asm	add	di,bx
	asm	movsb
	asm	mov	ax,adv
	asm	add	dest,ax
	asm	loop	rowloop
	asm	mov	ax,ss
	asm	mov	ds,ax
}
