/* K4_MOD06.C -- Keen 4 module 6 (object movement / clipping, image 0xA335..0xBD7E).
 * Assembled from 39 drafts by tools/assemble_mod6.py. */
#include "k4_m6.h"
/* DGROUP 0x79C: slope-tile Y-offset lookup g_slope[floortile&7][sub-x].
 * row0=flat-solid(256), row1=empty(0), rows2-7 = the 6 slope profiles. */
int g_slope[8][16] = {
	{256,256,256,256,256,256,256,256,256,256,256,256,256,256,256,256},
	{0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0},
	{0,8,16,24,32,40,48,56,64,72,80,88,96,104,112,120},
	{128,136,144,152,160,168,176,184,192,200,208,216,224,232,240,248},
	{0,16,32,48,64,80,96,112,128,144,160,176,192,208,224,240},
	{120,112,104,96,88,80,72,64,56,48,40,32,24,16,8,0},
	{248,240,232,224,216,208,200,192,184,176,168,160,152,144,136,128},
	{240,224,208,192,176,160,144,128,112,96,80,64,48,32,16,0},
};

/* DGROUP 0x89C/0x8BA: two statetypes. #1 all-zero but _04=2; #2 _04=2 with
   think/_10 and contact+react/_14 all = F_BC32 (far). (ddiff masks the ptr relocs.) */
void F_BC32(void);
statetype g_state89c = {0,0,2,0,0,0,0,0, 0, {0,0}, 0};
statetype g_state8ba = {0,0,2,0,0,0,0,0, F_BC32, {F_BC32,F_BC32}, 0};

/* ---- @A335 MoveObjHoriz ---- */
void MoveObjHoriz(objtype *ob, int dx)
{
	ob->x += dx;
	ob->_22[1] += dx;
	ob->_22[3] += dx;
	ob->_22[6] = ob->_22[1] >> 8;
	ob->_30[1] = ob->_22[3] >> 8;
}

/* ---- @A35D MoveObjVert ---- */
void MoveObjVert(objtype *ob, int dy)
{
	ob->y += dy;
	ob->_22[0] += dy;
	ob->_22[2] += dy;
	ob->_22[5] = ob->_22[0] >> 8;
	ob->_30[0] = ob->_22[2] >> 8;
}

/* ---- @A385 ClipToWalls ---- */
void ClipToWalls(objtype *ob)
{
	unsigned far *mapptr;
	int d;
	unsigned floortile;
	int slope, index, move;

	mapptr = (unsigned far *)mapsegs[1] + (mapbwidthtable[ob->_30[1] - 1] >> 1);
	if (ob->_0e == 1)
	{
		index = 0;
		mapptr += ob->_30[0];
		move = ob->_22[2] - ob->_22[4];
		if (tinf[*(mapptr - mapwidth) + 0x2dde]) return;
		if (tinf[*mapptr + 0x2dde]) return;
	}
	else
	{
		index = 0xf;
		mapptr += ob->_22[5];
		move = ob->_22[0] - ob->_22[4];
		if (tinf[*(mapptr - mapwidth) + 0x1716]) return;
		if (tinf[*mapptr + 0x1716]) return;
	}
	if (!!tinf[*mapptr + 0xbb2]) return;
	mapptr += mapwidth;
	if ((floortile = tinf[*mapptr + 0xbb2]) != 1) return;
	slope = g_slope[floortile & 7][index];
	d = (ob->_30[1] << 8) + slope - 1 - ob->_22[3];
	if (d > 0) return;
	if (-g_c985 > d) return;
	ob->_36 = floortile;
	MoveObjHoriz(ob, d);
	MoveObjVert(ob, move);
}

/* ---- @A4CF F_A4CF ---- */
void F_A4CF(objtype *ob)
{
	unsigned far *mapptr;
	int index;
	int d;
	unsigned tileval;
	int slope;

	mapptr = (unsigned far *)mapsegs[1] + (mapbwidthtable[ob->_22[6] + 1] >> 1);
	if (ob->_0e == 1)
	{
		index = 0;
		mapptr += ob->_30[0];
		if (tinf[*(mapptr + mapwidth) + 0x2dde]) return;
		if (tinf[*(mapptr + 2 * mapwidth) + 0x2dde]) return;
	}
	else
	{
		index = 0xf;
		mapptr += ob->_22[5];
		if (tinf[*(mapptr + mapwidth) + 0x1716]) return;
		if (tinf[*(mapptr + 2 * mapwidth) + 0x1716]) return;
	}
	if (!!tinf[*mapptr + 0x227a]) return;
	mapptr -= mapwidth;
	if ((tileval = tinf[*mapptr + 0x227a]) == 0) return;
	slope = g_slope[tileval & 7][index];
	d = ((ob->_22[6] + 1) << 8) - slope - ob->_22[1];
	if (d < 0) return;
	if (-g_c989 < d) return;
	ob->_3a = tileval;
	MoveObjHoriz(ob, d);
}

/* ---- @A60A F_A60A ---- */
void F_A60A(objtype *ob)
{
	unsigned far *mapptr;
	unsigned tileval;
	int counter, slope, temp, limit, index, d;

	index = (ob->_22[4] & 0xf0) >> 4;
	limit = -abs(g_c983) - g_c985 - 0x10;
	mapptr = (unsigned far *)mapsegs[1] + (mapbwidthtable[(*(int *)&g_c999) - 1] >> 1) + ob->_30[2];
	for (counter = (*(int *)&g_c999) - 1; ob->_30[1] >= counter; counter++, mapptr += mapwidth)
	{
		if ((tileval = tinf[*mapptr + 0xbb2]) == 0) continue;
		slope = g_slope[tileval & 7][index];
		d = (counter << 8) + slope - 1 - ob->_22[3];
		if (d >= 0) continue;
		if (d < limit) continue;
		ob->_36 = tileval;
		MoveObjHoriz(ob, d);
		return;
	}
	limit = abs(g_c983) - g_c989 + 0x10;
	mapptr = (unsigned far *)mapsegs[1] + (mapbwidthtable[(*(int *)&g_c99d) + 1] >> 1) + ob->_30[2];
	for (counter = (*(int *)&g_c99d) + 1; ob->_22[6] <= counter; counter--, mapptr -= mapwidth)
	{
		if ((tileval = tinf[*mapptr + 0x227a]) == 0) continue;
		slope = g_slope[tileval & 7][index];
		d = ((counter + 1) << 8) - slope - ob->_22[1];
		if (d <= 0) continue;
		if (d > limit) continue;
		temp = g_c9a3 + d;
		if (temp >= 0x100) continue;
		if (temp <= -0x100) continue;
		ob->_3a = tileval;
		MoveObjHoriz(ob, d);
	}
}

/* ---- @A799 F_A799 ---- */
void F_A799(objtype *ob)
{
	int y, move, top, bottom;
	unsigned far *mapptr;

	top = ob->_22[6];
	if ((*(int *)&ob->_3a) > 1) top++;
	bottom = ob->_30[1];
	if (ob->_36 > 1) bottom--;
	for (y = top; y <= bottom; y++)
	{
		mapptr = (unsigned far *)mapsegs[1] + (mapbwidthtable[y] >> 1) + ob->_22[5];
		if (ob->_38 = tinf[*mapptr + 0x1716])
		{
			move = ((ob->_22[5] + 1) << 8) - ob->_22[0];
			MoveObjVert(ob, move);
			return;
		}
	}
	for (y = top; y <= bottom; y++)
	{
		mapptr = (unsigned far *)mapsegs[1] + (mapbwidthtable[y] >> 1) + ob->_30[0];
		if (ob->_3c = tinf[*mapptr + 0x2dde])
		{
			move = (ob->_30[0] << 8) - 1 - ob->_22[2];
			MoveObjVert(ob, move);
			return;
		}
	}
}

/* ---- @A888 F_A888 ---- */
int F_A888(objtype *ob)
{
	int x;
	unsigned far *mapptr;
	int width, y;
	unsigned tile;

	mapptr = (unsigned far *)mapsegs[1] + (mapbwidthtable[ob->_22[6]] >> 1) + ob->_22[5];
	width = mapwidth - (ob->_30[0] - ob->_22[5] + 1);
	for (x = ob->_22[6]; ob->_30[1] >= x; x++, mapptr += width)
		for (y = ob->_22[5]; ob->_30[0] >= y; y++)
		{
			tile = *mapptr++;
			if (tinf[tile + 0xbb2] || tinf[tile + 0x1716]
			 || tinf[tile + 0x227a] || tinf[tile + 0x2dde])
				return 0;
		}
	return 1;
}

/* ---- @A929 F_A929 ---- */
void F_A929(objtype *ob, statetype *st)
{
	spritetab far *bb;

	if (ob->_0e > 0)
		ob->_1e = st->_02;
	else
		ob->_1e = st->_00;
	bb = (spritetab far *)MK_FP(spritetable, (int)((unsigned)ob->_1e - 0x7c) * 0x12);
	ob->_22[0] = ob->y + bb->_08;
	ob->_22[2] = ob->y + bb->_0c;
	ob->_22[1] = ob->x + bb->_0a;
	ob->_22[3] = ob->x + bb->_0e;
	ob->_22[4] = ob->_22[0] + ((ob->_22[2] - ob->_22[0]) >> 1);
	ob->_22[5] = ob->_22[0] >> 8;
	ob->_30[0] = ob->_22[2] >> 8;
	ob->_22[6] = ob->_22[1] >> 8;
	ob->_30[1] = ob->_22[3] >> 8;
	ob->_30[2] = ob->_22[4] >> 8;
	F_A888(ob);
}

/* ---- @A9D5 F_A9D5 ---- */
void F_A9D5(objtype *ob)
{
	int oldx, oldy;
	spritetab far *bb;
	int wasclamped;

	oldx = (*(word *)&ob->y);
	oldy = (*(word *)&ob->x);
	wasclamped = 0;
	if (ob->_1c->_08 != 0)
	{
		if (ob->_36 == 0x19)
			g_c9a3 = 0x91;
		else
		{
			if (g_c9a5 > 0)
				g_c9a3 = g_c9a5 + 0x10;
			else
				g_c9a3 = -g_c9a5 + 0x10;
			wasclamped = 1;
		}
	}
	if (g_c9a5 > 0xef)
		g_c9a5 = 0xef;
	else if (g_c9a5 < -239)
		g_c9a5 = -239;
	if (g_c9a3 > 0xff)
		g_c9a3 = 0xff;
	else if (g_c9a3 < -239)
		g_c9a3 = -239;
	(*(word *)&ob->y) += g_c9a5;
	(*(word *)&ob->x) += g_c9a3;
	ob->_04 = 1;
	if (ob->_1e == 0)
		return;
	bb = (spritetab far *)MK_FP(spritetable, (int)((unsigned)ob->_1e - 0x7c) * 0x12);
	g_c99b = ob->_30[0];
	g_c99d = ob->_22[6];
	g_c99f = ob->_22[5];
	g_c999 = ob->_30[1];
	g_c997 = ob->_30[2];
	g_c991 = ob->_22[2];
	g_c993 = ob->_22[1];
	g_c995 = ob->_22[0];
	g_c98f = ob->_22[3];
	g_c98d = ob->_22[4];
	ob->_22[0] = (*(word *)&ob->y) + bb->_08;
	ob->_22[2] = (*(word *)&ob->y) + bb->_0c;
	ob->_22[1] = (*(word *)&ob->x) + bb->_0a;
	ob->_22[3] = (*(word *)&ob->x) + bb->_0e;
	ob->_22[4] = ob->_22[0] + ((ob->_22[2] - ob->_22[0]) >> 1);
	ob->_22[5] = ob->_22[0] >> 8;
	ob->_30[0] = ob->_22[2] >> 8;
	ob->_22[6] = ob->_22[1] >> 8;
	ob->_30[1] = ob->_22[3] >> 8;
	ob->_30[2] = ob->_22[4] >> 8;
	ob->_36 = ob->_38 = ob->_3a = ob->_3c = 0;
	if (ob->_06 != 0)
	{
		g_c98b = ob->_22[0] - g_c995;
		g_c987 = ob->_22[2] - g_c991;
		g_c989 = ob->_22[1] - g_c993;
		g_c985 = ob->_22[3] - g_c98f;
		g_c983 = ob->_22[4] - g_c98d;
		F_A60A(ob);
		if (ob == g_a858 && g_c9a1 == 0)
		{
			if (ob->_36 == 0 && g_c985 > 0)
				ClipToWalls(ob);
			if (ob->_3a == 0 && g_c989 < 0)
				F_A4CF(ob);
		}
		F_A799(ob);
	}
	if (wasclamped != 0 && ob->_36 == 0)
	{
		(*(word *)&ob->x) = oldy;
		(*(word *)&ob->y) = oldx + g_c9a5;
		ob->_22[0] = (*(word *)&ob->y) + bb->_08;
		ob->_22[2] = (*(word *)&ob->y) + bb->_0c;
		ob->_22[1] = (*(word *)&ob->x) + bb->_0a;
		ob->_22[3] = (*(word *)&ob->x) + bb->_0e;
		ob->_22[4] = ob->_22[0] + ((ob->_22[2] - ob->_22[0]) >> 1);
		ob->_22[5] = ob->_22[0] >> 8;
		ob->_30[0] = ob->_22[2] >> 8;
		ob->_22[6] = ob->_22[1] >> 8;
		ob->_30[1] = ob->_22[3] >> 8;
		ob->_30[2] = ob->_22[4] >> 8;
	}
	ob->_12 += (*(word *)&ob->y) - oldx;
	(*(int *)&ob->_14) += (*(word *)&ob->x) - oldy;
}

/* ---- @AC66 FullClipToWalls ---- */
void FullClipToWalls(objtype *ob)
{
	int oldx, oldy, w, h;
	spritetab far *bb;

	oldx = (*(word *)&ob->y);
	oldy = (*(word *)&ob->x);
	if (g_c9a5 > 0xef) g_c9a5 = 0xef;
	else if (g_c9a5 < -239) g_c9a5 = -239;
	if (g_c9a3 > 0xef) g_c9a3 = 0xef;
	else if (g_c9a3 < -239) g_c9a3 = -239;
	(*(word *)&ob->y) += g_c9a5;
	(*(word *)&ob->x) += g_c9a3;
	ob->_04 = 1;
	bb = (spritetab far *)MK_FP(spritetable, (int)((unsigned)ob->_1e - 0x7c) * 0x12);
	switch ((*(int *)&ob->_00[0]))
	{
	case 2:    w = 0x280; h = 0x180; break;
	case 0x1b: w = 0x400; h = 0x200; break;
	case 0x15: w = 0x580; h = 0x400; break;
	case 0x16: w = 0x100; h = 0x80;  break;
	default:   mod1_0223("FullClipToWalls: Bad obclass");
	}
	ob->_22[2] = (*(word *)&ob->y) + w;
	ob->_22[0] = (*(word *)&ob->y);
	ob->_22[1] = (*(word *)&ob->x);
	ob->_22[3] = (*(word *)&ob->x) + h;
	ob->_22[5] = ob->_22[0] >> 8;
	ob->_30[0] = ob->_22[2] >> 8;
	ob->_22[6] = ob->_22[1] >> 8;
	ob->_30[1] = ob->_22[3] >> 8;
	ob->_36 = ob->_38 = ob->_3a = ob->_3c = 0;
	if (F_A888(ob) == 0)
	{
		MoveObjVert(ob, -g_c9a5);
		if (F_A888(ob) != 0)
		{
			if (g_c9a5 > 0) ob->_3c = 1;
			else ob->_38 = 1;
		}
		else
		{
			if (g_c9a3 > 0) ob->_36 = 1;
			else ob->_3a = 1;
			MoveObjVert(ob, g_c9a5);
			MoveObjHoriz(ob, -g_c9a3);
			if (F_A888(ob) == 0)
			{
				MoveObjVert(ob, -g_c9a5);
				if (g_c9a5 > 0) ob->_3c = 1;
				else ob->_38 = 1;
			}
		}
	}
	ob->_12 += (*(word *)&ob->y) - oldx;
	(*(int *)&ob->_14) += (*(word *)&ob->x) - oldy;
	ob->_22[0] = (*(word *)&ob->y) + bb->_08;
	ob->_22[2] = (*(word *)&ob->y) + bb->_0c;
	ob->_22[1] = (*(word *)&ob->x) + bb->_0a;
	ob->_22[3] = (*(word *)&ob->x) + bb->_0e;
	ob->_22[4] = ob->_22[0] + ((ob->_22[2] - ob->_22[0]) >> 1);
}

/* ---- @AE79 F_AE79 ---- */
void F_AE79(objtype *ob)
{
	int oldx, oldy;
	spritetab far *bb;

	oldx = (*(word *)&ob->y);
	oldy = (*(word *)&ob->x);
	(*(word *)&ob->y) += g_c9a5;
	(*(word *)&ob->x) += g_c9a3;
	ob->_04 = 1;
	if (ob->_1e == 0)
		return;
	bb = (spritetab far *)MK_FP(spritetable, (int)((unsigned)ob->_1e - 0x7c) * 0x12);
	g_c99b = ob->_30[0];
	g_c99d = ob->_22[6];
	g_c99f = ob->_22[5];
	g_c999 = ob->_30[1];
	g_c997 = ob->_30[2];
	g_c991 = ob->_22[2];
	g_c993 = ob->_22[1];
	g_c995 = ob->_22[0];
	g_c98f = ob->_22[3];
	g_c98d = ob->_22[4];
	ob->_22[0] = (*(word *)&ob->y) + bb->_08;
	ob->_22[2] = (*(word *)&ob->y) + bb->_0c;
	ob->_22[1] = (*(word *)&ob->x) + bb->_0a;
	ob->_22[3] = (*(word *)&ob->x) + bb->_0e;
	ob->_22[4] = ob->_22[0] + ((ob->_22[2] - ob->_22[0]) >> 1);
	ob->_22[5] = ob->_22[0] >> 8;
	ob->_30[0] = ob->_22[2] >> 8;
	ob->_22[6] = ob->_22[1] >> 8;
	ob->_30[1] = ob->_22[3] >> 8;
	ob->_30[2] = ob->_22[4] >> 8;
	if (ob->_06 != 0)
	{
		g_c98b = ob->_22[0] - g_c995;
		g_c987 = ob->_22[2] - g_c991;
		g_c989 = ob->_22[1] - g_c993;
		g_c985 = ob->_22[3] - g_c98f;
		g_c983 = ob->_22[4] - g_c98d;
		F_A60A(ob);
		F_A799(ob);
	}
	ob->_12 += (*(word *)&ob->y) - oldx;
	(*(int *)&ob->_14) += (*(word *)&ob->x) - oldy;
}

/* ---- @AFCA F_AFCA ---- */
void F_AFCA(objtype *ob, objtype *hit)
{
	int d12, d1, d2;

	d12 = hit->_12 - ob->_12;
	d1 = hit->_22[2] - ob->_22[0];
	d2 = ob->_22[2] - hit->_22[0];
	if (d1 > 0 && d1 <= d12)
	{
		g_c9a5 = d1;
		if (ob->_1c->_08 != 0)
			g_c9a3 = d1 + 0x10;
		F_A9D5(ob);
		ob->_38 = 1;
		return;
	}
	if (d2 > 0 && -d12 >= d2)
	{
		g_c9a5 = -d2;
		if (ob->_1c->_08 != 0)
			g_c9a3 = d2 + 0x10;
		F_A9D5(ob);
		ob->_3c = 1;
	}
}

/* ---- @B063 F_B063 ---- */
void F_B063(objtype *ob, objtype *hit)
{
	int	save;	/* [bp-2] */
	int	dx;	/* [bp-4] */
	int	dy;	/* [bp-6] */

	dx = ob->_14 - hit->_14;
	dy = ob->_22[3] - hit->_22[1];
	if (dy < 0 || dy > dx)
		return;
	if (ob == g_a858)
		g_7af0 = hit;
	g_c9a3 = -dy;
	save = ((word *)ob->_1c)[4];
	((word *)ob->_1c)[4] = 0;
	F_A9D5(ob);
	((word *)ob->_1c)[4] = save;
	if (ob->_3a != 0)
		return;
	ob->_36 = 0x19;
}

/* ---- @B0D0 F_B0D0 ---- */
void F_B0D0(objtype *ob, objtype *hit, int flag)
{
	int dx, dy, d1, d2, d3, d4;

	dx = hit->_12 - ob->_12;
	(*(word *)&g_c9a5) = g_c9a3 = 0;
	d1 = (*(int *)&hit->_22[2]) - (*(int *)&ob->_22[0]);
	d2 = (*(int *)&ob->_22[2]) - (*(int *)&hit->_22[0]);
	if (d1 > 0 && dx + 1 >= d1)
	{
		(*(word *)&g_c9a5) = d1;
		ob->xmove = 0;
		F_AE79(ob);
		if (flag != 0 && ob->_3c != 0) mod7_13E9();
		ob->_38 = 1;
		return;
	}
	if (d2 > 0 && -dx + 1 >= d2)
	{
		(*(word *)&g_c9a5) = -d2;
		ob->xmove = 0;
		F_AE79(ob);
		if (flag != 0 && ob->_38 != 0) mod7_13E9();
		ob->_3c = 1;
		return;
	}
	dy = (*(int *)&ob->_14) - (*(int *)&hit->_14);
	d3 = hit->_22[3] - ob->_22[1];
	d4 = ob->_22[3] - hit->_22[1];
	if (d4 >= 0 && d4 <= dy)
	{
		if (ob == g_a858) g_7af0 = hit;
		g_c9a3 = -d4;
		F_AE79(ob);
		if (flag != 0 && (*(int *)&ob->_3a) != 0) mod7_13E9();
		if ((*(int *)&ob->_3a) == 0) {
			ob->_36 = 0x19;
			return;
		}
		return;
	}
	if (d3 >= 0 && d3 <= dy)
	{
		g_c9a3 = d3;
		F_A9D5(ob);
		if (flag != 0 && ob->_36 != 0) mod7_13E9();
		(*(int *)&ob->_3a) = 0x19;
	}
}

/* ---- @B21E F_B21E ---- */
int F_B21E(objtype *ob, int n)
{
	int newt, d1, d2;
	statetype *st;

	st = ob->_1c;
	if (st->_04 == 2)
	{
		if (st->_10 != 0)
		{
			if (ob->_08 != 0)
				ob->_08--;
			else
				(*st->_10)(ob);
		}
		return 0;
	}
	newt = ob->_1a + n;
	if (st->_0a > newt || st->_0a == 0)
	{
		ob->_1a = newt;
		if (st->_04 == 1 || st->_04 == 4)
		{
			if (ob->_0e != 0)
				g_c9a5 += (ob->_0e == 1) ? (st->_0c * n) : (-n * st->_0c);
			if (ob->_10 != 0)
				g_c9a3 += (ob->_10 == 1) ? (st->_0e * n) : (-n * st->_0e);
		}
		if (st->_04 == 4 || st->_04 == 3)
		{
			if (st->_10 != 0)
			{
				if (ob->_08 != 0)
					ob->_08--;
				else
					(*st->_10)(ob);
			}
		}
		return 0;
	}
	d1 = st->_0a - ob->_1a;
	d2 = newt - st->_0a;
	ob->_1a = 0;
	if (st->_04 == 1 || st->_04 == 4)
	{
		if (ob->_0e != 0)
			g_c9a5 += (ob->_0e == 1) ? (st->_0c * d1) : (-d1 * st->_0c);
		if (ob->_10 != 0)
			g_c9a3 += (ob->_10 == 1) ? (st->_0e * d1) : (-d1 * st->_0e);
	}
	else
	{
		if (ob->_0e != 0)
			g_c9a5 += (ob->_0e == 1) ? st->_0c : -st->_0c;
		if (ob->_10 != 0)
			g_c9a3 += (ob->_10 == 1) ? st->_0e : -st->_0e;
	}
	if (st->_10 != 0)
	{
		if (ob->_08 != 0)
			ob->_08--;
		else
			(*st->_10)(ob);
	}
	if (ob->_1c == st)
		ob->_1c = st->_1c;
	else if (ob->_1c == 0)
		return 0;
	return d2;
}

/* ---- @B3C7 F_B3C7 ---- */
void F_B3C7(objtype *ob)
{
	int tc;
	int shape;
	statetype *st;

	ob->_12 = ob->_14 = g_c9a5 = g_c9a3 = 0;
	shape = ob->_1e;
	st = ob->_1c;
	tc = F_B21E(ob, tics);
	if (ob->_1c != st) { ob->_1a = 0; st = ob->_1c; }
	while (tc != 0)
	{
		if (st->_06 == 0 && st->_0a <= tc)
			tc = F_B21E(ob, st->_0a - 1);
		else
			tc = F_B21E(ob, tc);
		if (ob->_1c != st) { ob->_1a = 0; st = ob->_1c; }
	}
	if (st == 0) { mod4_1E7D(ob); return; }
	if (st->_02 != 0)
	{
		if (ob->_0e > 0) ob->_1e = st->_02;
		else ob->_1e = st->_00;
	}
	if (ob->_1e == -1) ob->_1e = 0;
	if (g_c9a5 != 0 || g_c9a3 != 0 || ob->_1e != shape || ob->_36 == 0x19)
	{
		if (ob->_06 == 2) FullClipToWalls(ob);
		else F_A9D5(ob);
	}
}

/* ---- @B4BC F_B4BC ---- */
void F_B4BC(objtype *ob, statetype *st)
{
	int save;

	ob->_1c = st;
	if (st->_02 != 0)
	{
		if (ob->_0e > 0)
			ob->_1e = st->_02;
		else
			ob->_1e = st->_00;
	}
	if (ob->_1e == -1)
		ob->_1e = 0;
	save = ob->_06;
	ob->_06 = 0;
	g_c9a5 = g_c9a3 = 0;
	F_A9D5(ob);
	ob->_06 = save;
	if (ob->_06 == 2)
		FullClipToWalls(ob);
	else if (ob->_06 == 1)
		F_A9D5(ob);
}

/* ---- @B53A F_B53A ---- */
void F_B53A(objtype *ob, statetype *st)
{
	ob->_1c = st;
	ob->_1a = 0;
	if (st->_02 != 0)
	{
		if (ob->_0e > 0)
			ob->_1e = st->_02;
		else
			ob->_1e = st->_00;
	}
	if (ob->_1e == -1)
		ob->_1e = 0;
	ob->_04 = 1;
	g_c9a5 = g_c9a3 = 0;
	if (ob->_36 != 0x19)
		F_A9D5(ob);
}

/* ---- @B590 F_B590 ---- */
int F_B590(objtype *ob)
{
	if (ob->_30[0] < originxtile || ob->_30[1] < originytile || ob->_22[5] > g_c6a7 || ob->_22[6] > g_c6a5)
		return 0;
	return 1;
}

/* ---- @B5C6 F_B5C6 ---- */
void F_B5C6(objtype *ob)
{
	long	i;

	for (i = lasttimecount - tics; i < lasttimecount; i++)
	{
		if (i & 1)
		{
			if (ob->ymove < 0 && ob->ymove >= -4)
			{
				g_c9a3 += ob->ymove;
				ob->ymove = 0;
				return;
			}
			ob->ymove += 4;
			if (ob->ymove > 0x46)
				ob->ymove = 0x46;
		}
		g_c9a3 += ob->ymove;
	}
}

/* ---- @B645 F_B645 ---- */
void F_B645(objtype *ob)
{
	long i;
	for (i = lasttimecount - tics; i < lasttimecount; i++)
	{
		if (i & 1)
		{
			if (ob->ymove < 0 && ob->ymove >= -3)
			{
				g_c9a3 += ob->ymove;
				ob->ymove = 0;
				return;
			}
			ob->ymove += 3;
			if (ob->ymove > 0x46)
				ob->ymove = 0x46;
		}
		g_c9a3 += ob->ymove;
	}
}

/* ---- @B6C4 F_B6C4 ---- */
void F_B6C4(objtype *ob)
{
	long i;
	for (i = lasttimecount - tics; i < lasttimecount; i++) {
		if ((i == 0) & 3) {
			ob->ymove++;
			if (ob->ymove > 0x46) ob->ymove = 0x46;
		}
		g_c9a3 += ob->ymove;
	}
}

/* ---- @B72E F_B72E ---- */
void F_B72E(objtype *ob, int accel, int limit)
{
	int sign;
	long i;

	sign = ob->xmove & 0x8000;
	for (i = lasttimecount - tics; i < lasttimecount; i++)
	{
		if (i & 1)
		{
			ob->xmove += accel;
			if ((ob->xmove & 0x8000) != sign)
			{
				sign = ob->xmove & 0x8000;
				ob->_0e = sign ? -1 : 1;
			}
			if (ob->xmove > limit)
				ob->xmove = limit;
			else if (ob->xmove < -limit)
				ob->xmove = -limit;
		}
		g_c9a5 += ob->xmove;
	}
}

/* ---- @B7CF F_B7CF ---- */
void F_B7CF(objtype *ob, int accel, int limit)
{
	long i;
	for (i = lasttimecount - tics; i < lasttimecount; i++)
	{
		if (i & 1)
		{
			ob->xmove += accel;
			if (ob->xmove > limit)
				ob->xmove = limit;
			else if (ob->xmove < -limit)
				ob->xmove = -limit;
		}
		g_c9a5 += ob->xmove;
	}
}

/* ---- @B847 F_B847 ---- */
void F_B847(objtype *ob, int accel, int limit)
{
	long i;
	for (i = lasttimecount - tics; i < lasttimecount; i++)
	{
		if (i & 1)
		{
			ob->ymove += accel;
			if (ob->ymove > limit)
				ob->ymove = limit;
			else if (ob->ymove < -limit)
				ob->ymove = -limit;
		}
		g_c9a3 += ob->ymove;
	}
}

/* ---- @B8BF F_B8BF ---- */
void F_B8BF(objtype *ob)
{
	int sign;
	int step;
	long i;

	sign = ob->xmove & 0x8000;
	if (ob->xmove > 0)
		step = -1;
	else if (ob->xmove < 0)
		step = 1;
	else
		step = 0;
	for (i = lasttimecount - tics; i < lasttimecount; i++)
	{
		if (i & 1)
		{
			ob->xmove += step;
			if ((ob->xmove & 0x8000) != sign)
				ob->xmove = 0;
		}
		g_c9a5 += ob->xmove;
	}
}

/* ---- @B946 F_B946 ---- */
void F_B946(objtype *ob)
{
	int sign;	/* intentionally uninitialized -- matches shipped code */
	int step;
	long i;

	if (ob->ymove > 0)
		step = -1;
	else if (ob->ymove < 0)
		step = 1;
	else
		step = 0;
	for (i = lasttimecount - tics; i < lasttimecount; i++)
	{
		if (i & 1)
		{
			ob->ymove += step;
			if ((ob->ymove & 0x8000) != sign)
				ob->ymove = 0;
		}
		g_c9a3 += ob->ymove;
	}
}

/* ---- @B9C5 F_B9C5 ---- */
void F_B9C5(objtype *ob, int a, statetype *b)
{
	mod8_0D45(a);
	ob->_3e = ob->_40 = ob->_42[0] = 0;
	ob->_42[1] = ob->_00[0];
	F_B53A(ob, b);
	ob->_00[0] = 0x21;
}

/* ---- @B9F9 F_B9F9 ---- */
void F_B9F9(objtype *ob)
{
	F_B5C6(ob);
	g_c9a5 = ob->xmove * tics;
}

/* ---- @BA15 F_BA15 ---- */
void F_BA15(objtype *ob)
{
	F_B645(ob);
	g_c9a5 = ob->xmove * tics;
}

/* ---- @BA31 F_BA31 ---- */
void F_BA31(objtype *ob)
{
	g_c9a5 = ob->xmove * tics;
	g_c9a3 = ob->ymove * tics;
}

/* ---- @BA4F F_BA4F ---- */
void F_BA4F(objtype *ob)
{
	ob->_04 = 1;
}

/* ---- @BA5E F_BA5E ---- */
void F_BA5E(objtype *ob)
{
	ob->_3e = 0;
	ob->_04 = 1;
	if (++ob->_40 == 3)
		ob->_40 = 0;
}

/* ---- @BA82 F_BA82 ---- */
void F_BA82(register int *a, register int *p)
{
	a += 38;
	if (*p == 2) mod7_13E9();
}

/* ---- @BA9E F_BA9E ---- */
void F_BA9E(objtype *ob)
{
	RF_PlaceSprite(&ob->_46, ob->y, ob->x, ob->_1e, 0, ob->_20);
}

/* ---- @BAC5 F_BAC5 ---- */
void F_BAC5(objtype *ob)
{
	if (ob->_0e == 1 && ob->_3c) {
		ob->y -= ob->_12;
		ob->_0e = -1;
		ob->_08 = mod21_0038() >> 5;
		F_B53A(ob, ob->_1c);
	} else if (ob->_0e == -1 && ob->_38) {
		ob->y -= ob->_12;
		ob->_0e = 1;
		ob->_08 = mod21_0038() >> 5;
		F_B53A(ob, ob->_1c);
	} else if (ob->_36 == 0) {
		ob->y -= ob->_12;
		ob->_0e = -ob->_0e;
		ob->_08 = mod21_0038() >> 5;
		F_B53A(ob, ob->_1c);
	}
	mod16_1629(&ob->_46, ob->y, ob->x, ob->_1e, 0, ob->_20);
}

/* ---- @BB77 F_BB77 ---- */
void F_BB77(objtype *ob)
{
	if (ob->_0e == 1 && ob->_3c) {
		ob->y -= ob->_12;
		ob->_0e = -1;
		ob->_08 = mod21_0038() >> 5;
		F_B53A(ob, ob->_1c);
	} else if (ob->_0e == -1 && ob->_38) {
		ob->y -= ob->_12;
		ob->_0e = 1;
		ob->_08 = mod21_0038() >> 5;
		F_B53A(ob, ob->_1c);
	} else if (ob->_36 == 0 || (ob->_36 & 0xfff8)) {
		ob->y -= ob->_12 << 1;
		ob->_0e = -ob->_0e;
		ob->_08 = mod21_0038() >> 5;
		F_B53A(ob, ob->_1c);
	}
	mod16_1629(&ob->_46, ob->y, ob->x, ob->_1e, 0, ob->_20);
}

/* ---- @BC32 F_BC32 ---- */
void F_BC32(void)
{
	mod1_0223("Object with bad state!");
}

/* ---- @BC43 F_BC43 ---- */
void F_BC43(objtype *ob)
{
	register objtype *o = ob;
	register int dx;
	int dy;

	if (o->_3c || o->_38)
		o->xmove = 0;
	if (o->_3a)
		o->ymove = 0;
	if (o->_36) {
		o->xmove = o->ymove = 0;
		if (((int *)o->_1c)[14])
			F_B53A(o, (statetype *)((int *)o->_1c)[14]);
	}
	mod16_1629(&o->_46, o->y, o->x, o->_1e, 0, o->_20);
	dy = dx = 0;
	switch (o->_42[1]) {
	case 19: dx = -64; break;
	case 8: dy = 0x80; dx = -128; break;
	case 26: dy = 0x80; break;
	case 15: dy = 0x40; dx = -128; break;
	case 12: dy = 0x40; dx = -350; break;
	case 18: dx = -128; break;
	case 16: dy = -64; dx = -128; break;
	case 5: dx = -128; break;
	}
	o->_3e = o->_3e + (*(int *)&tics);
	if (o->_3e > 10) {
		o->_3e -= 10;
		if (++o->_40 == 3)
			o->_40 = 0;
	}
	mod16_1629(&o->_42, o->y + dy, o->x + dx, o->_40 + 0xa4, 0, 3);
}

