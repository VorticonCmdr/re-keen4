//! Faithful Rust port of `src/K4_MOD12.C`:
//! Treasure Eater (Smirky), Mimrock, Dopefish (+ Burp Bubble),
//! Schoolfish, Water Sprite, Mine, Princess Lindsey, Dart Gun, and Wetsuit.

use ck4_formats::Keen4Assets;

use crate::keen::kill_keen;
use crate::obj::{
    get_new_obj, get_new_obj_or_dummy, remove_obj, ACTIVE_ALWAYS, ACTIVE_REMOVABLE, ACTIVE_YES,
    CLASS_BONUS_ITEM,
    CLASS_DOPEFISH, CLASS_ENEMY_SHOT, CLASS_INERT, CLASS_KEEN, CLASS_KEEN_SHOT, CLASS_MIMROCK,
    CLASS_MINE, CLASS_PRINCESS_LINDSEY, CLASS_SCHOOLFISH, CLASS_STUNNED, CLASS_TREASURE_EATER,
    CLASS_WATER_SPRITE, CLASS_WETSUIT,
};
use crate::physics::{accelerate_xv, accelerate_yv};
use crate::rng::next_rnd;
use crate::state_machine::{change_state, new_state};
use crate::tile_anim::{intile_at, mem_to_map, north_at};
use crate::types::{DialogOutcome, DialogPage, DialogSpeaker, GameState, SimCtx};
use crate::worldmap::explode_shot;

/// `K4_MOD12.C:Func11F80` (@11F80) — spawn Treasure Eater (Smirky).
pub fn spawn_smirky(assets: &Keen4Assets, state: &mut GameState, tx: i32, ty: i32) {
    let Some(idx) = get_new_obj(state) else {
        return;
    };
    let rnd = next_rnd(assets, &mut state.rnd_index);
    {
        let ob = &mut state.objs[idx];
        ob.obclass = CLASS_TREASURE_EATER;
        ob.active = ACTIVE_YES;
        ob.priority = 3;
        ob.x = tx << 8;
        ob.y = (ty << 8) - 0x180;
        ob.xdir = if rnd < 0x80 { 1 } else { -1 };
        ob.ydir = 1;
    }
    new_state(assets, state, idx, 0x31E2);
}

/// `K4_MOD12.C:Func11FEB` (@11FEB) — Smirky hop/treasure-search/teleport AI.
pub fn t_smirky_wait(ctx: &mut SimCtx<'_>, state: &mut GameState, idx: usize) {
    state.objs[idx].state = 0x330E;
    let (oleft, otop, oright, oleft_t, otop_t, oright_t, obottom_t, omidx_t, xdir) = {
        let ob = &state.objs[idx];
        (
            ob.left,
            ob.top,
            ob.right,
            ob.tileleft,
            ob.tiletop,
            ob.tileright,
            ob.tilebottom,
            ob.tilemidx,
            ob.xdir,
        )
    };

    let mut cur = state.objs.first().and_then(|o| o.next);
    let mut guard = 0usize;
    while let Some(i) = cur {
        if i >= state.objs.len() || guard >= crate::obj::MAX_ACTORS * 2 {
            break;
        }
        guard += 1;
        let d = &state.objs[i];
        if d.used
            && d.obclass == CLASS_BONUS_ITEM
            && d.active == ACTIVE_YES
            && d.right > oleft
            && d.left < oright
            && d.bottom < otop
            && d.bottom + 0x300 > otop
        {
            let ob = &mut state.objs[idx];
            ob.xspeed = 0;
            ob.yspeed = -0x30;
            return;
        }
        cur = d.next;
    }

    for y in (otop_t - 3)..otop_t {
        for x in oleft_t..=oright_t {
            let prop = intile_at(ctx.assets, state, x, y);
            if prop == 4 || (0x15..=0x1C).contains(&prop) {
                let ob = &mut state.objs[idx];
                ob.xspeed = 0;
                ob.yspeed = -0x30;
                return;
            }
        }
    }

    if state.objs[idx].temp1 >= 2 {
        state.objs[idx].state = 0x321E;
        return;
    }

    let check_x = omidx_t + (xdir as i32) * 4;
    for j in 0..4 {
        if north_at(ctx.assets, state, check_x, obottom_t - 2 + j) != 0 {
            let ob = &mut state.objs[idx];
            ob.xspeed = (xdir as i32) * 0x14;
            ob.yspeed = -0x18;
            return;
        }
    }

    state.objs[idx].temp1 += 1;
    if state.objs[idx].temp1 == 2 {
        ctx.play_sfx(0x1E);
        state.objs[idx].state = 0x321E;
        return;
    }
    let ob = &mut state.objs[idx];
    ob.xdir = -ob.xdir;
    ob.xspeed = (ob.xdir as i32) * 0x14;
    ob.yspeed = -0x18;
}

/// `K4_MOD12.C:Func1219C` (@1219C) — Smirky teleports to next active bonus item or disappears.
pub fn t_smirky_teleport(ctx: &mut SimCtx<'_>, state: &mut GameState, idx: usize) {
    state.objs[idx].temp1 = 0;
    let mut found = None;
    let mut cur = state.objs.first().and_then(|o| o.next);
    let mut guard = 0usize;
    while let Some(i) = cur {
        if i >= state.objs.len() || guard >= crate::obj::MAX_ACTORS * 2 {
            break;
        }
        guard += 1;
        let d = &state.objs[i];
        if d.used && d.obclass == CLASS_BONUS_ITEM {
            found = Some((d.x, d.y));
            break;
        }
        cur = d.next;
    }
    if let Some((bx, by)) = found {
        {
            let ob = &mut state.objs[idx];
            ob.x = bx - 0x80;
            ob.y = by;
        }
        new_state(ctx.assets, state, idx, 0x3296);
    } else {
        remove_obj(state, idx);
    }
}

/// `K4_MOD12.C:Func121EB` (@121EB) — Smirky steals touched bonus or is stunned by shot.
pub fn c_smirky(ctx: &mut SimCtx<'_>, state: &mut GameState, idx: usize, hit_idx: usize) {
    let hclass = state.objs[hit_idx].obclass;
    if hclass == CLASS_BONUS_ITEM {
        {
            let b = &mut state.objs[hit_idx];
            b.obclass = CLASS_INERT;
            b.priority = 3;
        }
        change_state(ctx.assets, state, hit_idx, 0x33C2);
        ctx.play_sfx(0x1D);
        return;
    }
    if hclass == CLASS_KEEN_SHOT {
        {
            let ob = &mut state.objs[idx];
            ob.temp1 = 0;
            ob.temp2 = 0;
            ob.temp3 = 0;
            ob.temp4 = ob.obclass as i32;
            ob.obclass = CLASS_STUNNED;
        }
        explode_shot(ctx, state, hit_idx);
        change_state(ctx.assets, state, idx, 0x3386);
        state.objs[idx].yspeed -= 0x10;
    }
}

/// `K4_MOD12.C:Func1225C` (@1225C) — Smirky eats foreground bonus tiles it passes over.
fn smirky_eat_tiles(ctx: &Keen4Assets, state: &mut GameState, idx: usize) {
    let (tleft, ttop, tright, tbottom) = {
        let ob = &state.objs[idx];
        (ob.tileleft, ob.tiletop, ob.tileright, ob.tilebottom)
    };
    let mw = state.map_width as isize;
    let mut fp = (ttop as isize) * mw + (tleft as isize);
    let stride = mw - (tright as isize - tleft as isize + 1);
    for y in ttop..=tbottom {
        for x in tleft..=tright {
            let fg = if fp >= 0 {
                state.fg_plane.get(fp as usize).copied().unwrap_or(0) as usize
            } else {
                0
            };
            let prop = ctx.maps.tile_info.fg_intile.get(fg).copied().unwrap_or(0) & 0x7F;
            if prop == 4 || (0x15..=0x1C).contains(&prop) {
                mem_to_map(ctx, state, 1, x, y, 1, 1, &[0]);
                if let Some(pidx) = get_new_obj_or_dummy(state) {
                    {
                        let p = &mut state.objs[pidx];
                        p.obclass = CLASS_INERT;
                        p.priority = 3;
                        p.clipping = 0;
                        p.x = x << 8;
                        p.y = y << 8;
                        p.active = ACTIVE_REMOVABLE;
                    }
                    change_state(ctx, state, pidx, 0x33C2);
                } else {
                    state.clip_xmove = 0;
                    state.clip_ymove = 0;
                }
                break;
            }
            fp += 1;
        }
        fp += stride;
    }
}

/// `K4_MOD12.C:Func12350` (@12350) — Smirky landing/wall react.
pub fn r_smirky(assets: &Keen4Assets, state: &mut GameState, idx: usize) {
    smirky_eat_tiles(assets, state, idx);
    if state.objs[idx].hitnorth != 0 {
        change_state(assets, state, idx, 0x31E2);
    }
    let ob = &mut state.objs[idx];
    if ob.hiteast != 0 || ob.hitwest != 0 {
        ob.temp1 += 1;
        ob.xdir = -ob.xdir;
        ob.xspeed = 0;
    }
    if ob.hitnorth != 0 {
        ob.yspeed = 0;
    }
}

/// `K4_MOD12.C:Func123B9` (@123B9) — spawn Mimrock.
pub fn spawn_mimrock(assets: &Keen4Assets, state: &mut GameState, tx: i32, ty: i32) {
    let Some(idx) = get_new_obj(state) else {
        return;
    };
    {
        let ob = &mut state.objs[idx];
        ob.obclass = CLASS_MIMROCK;
        ob.active = ACTIVE_YES;
        ob.priority = 3;
        ob.x = tx << 8;
        ob.y = (ty << 8) - 0xD0;
        ob.xdir = 1;
        ob.ydir = 1;
    }
    new_state(assets, state, idx, 0x343A);
}

/// `K4_MOD12.C:Func12406` (@12406) — Mimrock disguised sit check.
pub fn t_mimrock_sit(state: &mut GameState, idx: usize) {
    let (px, pbottom, pxdir) = {
        let p = &state.objs[0];
        (p.x, p.bottom, p.xdir)
    };
    let ob = &mut state.objs[idx];
    if (ob.bottom - pbottom).abs() > 0x500 {
        return;
    }
    if (ob.x - px).abs() > 0x300 {
        if px < ob.x {
            if pxdir == -1 {
                ob.xdir = -1;
                ob.state = 0x3458;
            }
        } else if pxdir == 1 {
            ob.xdir = 1;
            ob.state = 0x3458;
        }
    }
}

/// `K4_MOD12.C:Func1246A` (@1246A) — Mimrock walk/lunge check.
pub fn t_mimrock_walk(state: &mut GameState, idx: usize) {
    let (px, pbottom, pxdir) = {
        let p = &state.objs[0];
        (p.x, p.bottom, p.xdir)
    };
    let tics = state.tics;
    let ob = &mut state.objs[idx];
    if (ob.bottom - pbottom).abs() > 0x500 || ob.xdir != pxdir {
        ob.state = 0x343A;
    } else {
        if (ob.x - px).abs() >= 0x400 {
            return;
        }
        ob.xspeed = (ob.xdir as i32) * 0x14;
        ob.yspeed = -0x28;
        let ymv = ob.yspeed * tics;
        ob.state = 0x350C;
        state.clip_ymove = ymv;
    }
}

/// `K4_MOD12.C:Func124CB` (@124CB) — Mimrock stealth stun contact.
pub fn c_mimrock_stealth(ctx: &mut SimCtx<'_>, state: &mut GameState, idx: usize, hit_idx: usize) {
    if state.objs[hit_idx].obclass != CLASS_KEEN_SHOT {
        return;
    }
    {
        let ob = &mut state.objs[idx];
        ob.temp1 = 0;
        ob.temp2 = 0;
        ob.temp3 = 0;
        ob.temp4 = ob.obclass as i32;
        ob.obclass = CLASS_STUNNED;
    }
    explode_shot(ctx, state, hit_idx);
    change_state(ctx.assets, state, idx, 0x3584);
    state.objs[idx].yspeed -= 0x10;
}

/// `K4_MOD12.C:Func12511` (@12511) — Mimrock jumping contact.
pub fn c_mimrock_jump(ctx: &mut SimCtx<'_>, state: &mut GameState, idx: usize, hit_idx: usize) {
    if state.objs[hit_idx].obclass == CLASS_KEEN {
        kill_keen(ctx, state);
        return;
    }
    c_mimrock_stealth(ctx, state, idx, hit_idx);
}

/// `K4_MOD12.C:Func12533` (@12533) — Mimrock air/bounce react.
pub fn r_mimrock_walk(ctx: &mut SimCtx<'_>, state: &mut GameState, idx: usize) {
    if state.objs[idx].hitnorth != 0 {
        ctx.play_sfx(0x0F);
        state.objs[idx].yspeed = -0x14;
        change_state(ctx.assets, state, idx, 0x3566);
    }
    let ob = &mut state.objs[idx];
    if ob.hiteast != 0 || ob.hitwest != 0 {
        ob.xspeed = 0;
    }
    if ob.hitnorth != 0 || ob.hitsouth != 0 {
        ob.yspeed = 0;
    }
}

/// `K4_MOD12.C:Func125A0` (@125A0) — Mimrock landing react.
pub fn r_mimrock_jump(ctx: &mut SimCtx<'_>, state: &mut GameState, idx: usize) {
    if state.objs[idx].hitnorth != 0 {
        ctx.play_sfx(0x0F);
        change_state(ctx.assets, state, idx, 0x343A);
    }
    let ob = &mut state.objs[idx];
    if ob.hiteast != 0 || ob.hitwest != 0 {
        ob.xspeed = 0;
    }
    if ob.hitnorth != 0 {
        ob.yspeed = 0;
    }
}

/// `K4_MOD12.C:Func12602` (@12602) — spawn Dopefish.
pub fn spawn_dopefish(assets: &Keen4Assets, state: &mut GameState, tx: i32, ty: i32) {
    let Some(idx) = get_new_obj(state) else {
        return;
    };
    let rnd = next_rnd(assets, &mut state.rnd_index);
    {
        let ob = &mut state.objs[idx];
        ob.obclass = CLASS_DOPEFISH;
        ob.active = ACTIVE_YES;
        ob.priority = 2;
        ob.clipping = 2;
        ob.x = tx << 8;
        ob.y = (ty << 8) - 0x300;
        ob.xdir = if rnd < 0x80 { 1 } else { -1 };
        ob.ydir = 1;
    }
    new_state(assets, state, idx, 0x35C0);
}

/// `K4_MOD12.C:Func12683` (@12683) — Dopefish chases player underwater.
pub fn t_dopefish_swim(state: &mut GameState, idx: usize) {
    let (px, py) = (state.objs[0].x, state.objs[0].y);
    let (ltc, tics) = (state.lasttimecount, state.tics);
    let ob = &mut state.objs[idx];
    if ob.temp1 == 0 {
        ob.xdir = if ob.x < px { 1 } else { -1 };
    }
    accelerate_xv(ob, ob.xdir as i32, 0x0A, ltc, tics, &mut state.clip_xmove);
    let ay = if ob.y < py { 1 } else { -1 };
    accelerate_yv(ob, ay, 0x0A, ltc, tics, &mut state.clip_ymove);
}

/// `K4_MOD12.C:Func126EC` (@126EC) — Dopefish swoops to swallow target (`temp4`).
pub fn t_dopefish_eat(
    ctx: &mut SimCtx<'_>,
    state: &mut GameState,
    idx: usize,
) {
    let m_idx = state.objs[idx].temp4 as usize;
    if m_idx >= state.objs.len() {
        return;
    }
    let (my, mleft, mright) = {
        let m = &state.objs[m_idx];
        (m.y, m.left, m.right)
    };
    let (oy, oleft, oright, xdir) = {
        let ob = &state.objs[idx];
        (ob.y, ob.left, ob.right, ob.xdir)
    };
    let vert_diff = my - 0x100 - oy;
    let horiz_diff = if xdir == 1 {
        mright + 0x20 - oright
    } else {
        mleft - 0x20 - oleft
    };

    let step = state.tics * 0x20;
    let xmv = if horiz_diff < 0 {
        (-step).max(horiz_diff)
    } else {
        step.min(horiz_diff)
    };
    let ymv = if vert_diff < 0 {
        (-step).max(vert_diff)
    } else {
        step.min(vert_diff)
    };
    state.clip_xmove = xmv;
    state.clip_ymove = ymv;

    if xmv == horiz_diff && ymv == vert_diff {
        if m_idx == 0 {
            change_state(ctx.assets, state, 0, 0x36CE);
        } else {
            let next_st = ctx
                .assets
                .exe
                .state(state.objs[m_idx].state)
                .map(|s| s.next_state)
                .unwrap_or(0);
            if next_st != 0 {
                change_state(ctx.assets, state, m_idx, next_st);
            } else {
                remove_obj(state, m_idx);
            }
        }
        state.objs[idx].state = 0x361A;
    }
}

/// `K4_MOD12.C:Func127E0` (@127E0) — Dopefish returns to `(temp2, temp3)` origin.
pub fn t_dopefish_return(
    assets: &Keen4Assets,
    state: &mut GameState,
    idx: usize,
) {
    let tics = state.tics;
    let (xmv, ymv, dx, dy) = {
        let ob = &mut state.objs[idx];
        let dx = ob.temp2 - ob.x;
        let dy = ob.temp3 - ob.y;
        let step = tics * 0x20;
        let xmv = if dx < 0 { (-step).max(dx) } else { step.min(dx) };
        let ymv = if dy < 0 { (-step).max(dy) } else { step.min(dy) };
        if xmv == dx && ymv == dy {
            if let Some(st) = assets.exe.state(ob.state) {
                ob.state = st.next_state;
            }
            ob.clipping = 2;
        }
        (xmv, ymv, dx, dy)
    };
    let _ = (dx, dy);
    state.clip_xmove = xmv;
    state.clip_ymove = ymv;
}

/// `K4_MOD12.C:Func12884` (@12884) — Dopefish spawns burp bubble (`0x36EC`).
pub fn t_bubble_rise(ctx: &mut SimCtx<'_>, state: &mut GameState, idx: usize) {
    let (ox, oy) = (state.objs[idx].x, state.objs[idx].y);
    if let Some(bidx) = get_new_obj_or_dummy(state) {
        {
            let b = &mut state.objs[bidx];
            b.x = ox + 0x380;
            b.y = oy + 0x200;
            b.obclass = CLASS_INERT;
            b.priority = 3;
            b.active = ACTIVE_REMOVABLE;
            b.clipping = 0;
            b.yspeed = -0x14;
            b.xspeed = 4;
        }
        new_state(ctx.assets, state, bidx, 0x36EC);
    } else {
        state.clip_xmove = 0;
        state.clip_ymove = 0;
    }
    ctx.play_sfx(0x2A);
}

/// `K4_MOD12.C:Func128E6` (@128E6) — Burp bubble floats up & despawns above top.
pub fn t_keen_eaten(assets: &Keen4Assets, state: &mut GameState, idx: usize) {
    let tics = state.tics;
    {
        let ob = &state.objs[idx];
        state.clip_xmove = ob.xspeed * tics;
        state.clip_ymove = ob.yspeed * tics;
    }
    if next_rnd(assets, &mut state.rnd_index) < (tics << 4) {
        state.objs[idx].xspeed = -state.objs[idx].xspeed;
    }
    if state.objs[idx].y < 0x300 {
        remove_obj(state, idx);
    }
}

/// `K4_MOD12.C:Func12922` (@12922) — Dopefish contact (eats Schoolfish or Keen).
pub fn c_dopefish(ctx: &mut SimCtx<'_>, state: &mut GameState, idx: usize, hit_idx: usize) {
    let hclass = state.objs[hit_idx].obclass;
    if hclass == CLASS_SCHOOLFISH {
        change_state(ctx.assets, state, hit_idx, 0x3692);
    } else if hclass == CLASS_KEEN && !ctx.cheats.god_mode {
        {
            let k = &mut state.objs[hit_idx];
            k.obclass = CLASS_INERT;
            k.clipping = 0;
        }
        ctx.play_sfx(0x17);
        change_state(ctx.assets, state, hit_idx, 0x36B0);
    } else {
        return;
    }

    let hmidx = state.objs[hit_idx].midx;
    {
        let ob = &mut state.objs[idx];
        ob.temp2 = ob.x;
        ob.temp3 = ob.y;
        ob.temp4 = hit_idx as i32;
        ob.xdir = if hmidx < ob.midx { -1 } else { 1 };
    }
    change_state(ctx.assets, state, idx, 0x35FC);
    state.objs[idx].clipping = 0;
}

/// `K4_MOD12.C:Func129AE` (@129AE) — Dopefish & Schoolfish wall bounce react.
pub fn r_bubble(state: &mut GameState, idx: usize) {
    let ob = &mut state.objs[idx];
    if (ob.hitsouth != 0 || ob.hitnorth != 0) && ob.temp1 == 0 {
        ob.temp1 += 1;
    }
    if ob.hiteast != 0 || ob.hitwest != 0 {
        ob.xspeed = 0;
        ob.xdir = -ob.xdir;
        ob.temp1 = 1;
    }
    if ob.hitsouth == 0 && ob.hitnorth == 0 {
        ob.temp1 = 0;
    }
}

/// `K4_MOD12.C:Func12A19` (@12A19) — spawn Schoolfish.
pub fn spawn_schoolfish(assets: &Keen4Assets, state: &mut GameState, tx: i32, ty: i32) {
    let Some(idx) = get_new_obj(state) else {
        return;
    };
    {
        let ob = &mut state.objs[idx];
        ob.obclass = CLASS_SCHOOLFISH;
        ob.active = ACTIVE_YES;
        ob.clipping = 2;
        ob.priority = 0;
        ob.x = tx << 8;
        ob.y = ty << 8;
        ob.xdir = 1;
        ob.ydir = 1;
    }
    new_state(assets, state, idx, 0x3764);
}

/// `K4_MOD12.C:Func12A68` (@12A68) — Schoolfish swim toward player.
pub fn t_schoolfish_swim(state: &mut GameState, idx: usize) {
    t_dopefish_swim(state, idx);
}

/// `K4_MOD12.C:Func12AD1` (@12AD1) — spawn Water Sprite.
pub fn spawn_water_sprite(assets: &Keen4Assets, state: &mut GameState, tx: i32, ty: i32) {
    let Some(idx) = get_new_obj(state) else {
        return;
    };
    {
        let ob = &mut state.objs[idx];
        ob.obclass = CLASS_WATER_SPRITE;
        ob.active = ACTIVE_YES;
        ob.priority = 0;
        ob.clipping = 0;
        ob.x = tx << 8;
        ob.y = ty << 8;
        ob.temp1 = ob.y;
        ob.xdir = 1;
        ob.ydir = 1;
    }
    new_state(assets, state, idx, 0x37A0);
}

/// `K4_MOD12.C:Func12B23` (@12B23) — Water Sprite patrol & attack when level.
pub fn t_sprite_hover(state: &mut GameState, idx: usize) {
    let (px, ptop, pbottom) = {
        let p = &state.objs[0];
        (p.x, p.top, p.bottom)
    };
    let (ltc, tics) = (state.lasttimecount, state.tics);
    let ob = &mut state.objs[idx];
    accelerate_yv(ob, ob.ydir as i32, 8, ltc, tics, &mut state.clip_ymove);
    if ob.temp1 - ob.y > 0x20 {
        ob.ydir = 1;
    }
    if ob.y - ob.temp1 > 0x20 {
        ob.ydir = -1;
    }
    if ptop < ob.bottom && pbottom > ob.top {
        ob.xdir = if px < ob.x { -1 } else { 1 };
        ob.state = 0x37BE;
    }
}

/// `K4_MOD12.C:Func12B8A` (@12B8A) — Water Sprite aim confirmation.
pub fn t_sprite_aim(state: &mut GameState, idx: usize) {
    let (ptop, pbottom) = (state.objs[0].top, state.objs[0].bottom);
    let ob = &mut state.objs[idx];
    if ptop < ob.bottom && pbottom > ob.top {
        ob.state = 0x37DC;
    }
}

/// `K4_MOD12.C:Func12BAD` (@12BAD) — Water Sprite shoots bubble (`0x3818`).
pub fn t_sprite_shoot(ctx: &mut SimCtx<'_>, state: &mut GameState, idx: usize) {
    let (ox, oy, xdir) = {
        let ob = &state.objs[idx];
        (ob.x, ob.y, ob.xdir)
    };
    let maybe_sidx = get_new_obj_or_dummy(state);
    ctx.play_sfx(4);
    if let Some(sidx) = maybe_sidx {
        {
            let s = &mut state.objs[sidx];
            s.x = ox;
            s.y = oy + 0x80;
            s.priority = 0;
            s.obclass = CLASS_ENEMY_SHOT;
            s.active = ACTIVE_REMOVABLE;
            s.xdir = xdir;
        }
        new_state(ctx.assets, state, sidx, 0x3818);
    } else {
        state.clip_xmove = 0;
        state.clip_ymove = 0;
    }
    ctx.play_sfx(0x26);
}

/// `K4_MOD12.C:Func12C13` (@12C13) — Projectile despawns on wall collision.
pub fn r_shot_wall(state: &mut GameState, idx: usize) {
    let ob = &state.objs[idx];
    if ob.hitnorth != 0 || ob.hiteast != 0 || ob.hitsouth != 0 || ob.hitwest != 0 {
        remove_obj(state, idx);
    }
}

/// `K4_MOD12.C:Func12C5E` (@12C5E) — spawn Underwater Mine (`dir = 0..3`).
pub fn spawn_mine(assets: &Keen4Assets, state: &mut GameState, tx: i32, ty: i32, dir: i32) {
    let Some(idx) = get_new_obj(state) else {
        return;
    };
    {
        let ob = &mut state.objs[idx];
        ob.obclass = CLASS_MINE;
        ob.active = ACTIVE_ALWAYS;
        ob.priority = 0;
        ob.x = tx << 8;
        ob.y = ty << 8;
        match dir {
            0 => {
                ob.xdir = 0;
                ob.ydir = -1;
            }
            1 => {
                ob.xdir = 1;
                ob.ydir = 0;
            }
            2 => {
                ob.xdir = 0;
                ob.ydir = 1;
            }
            3 => {
                ob.xdir = -1;
                ob.ydir = 0;
            }
            _ => {}
        }
    }
    new_state(assets, state, idx, 0x3890);
}

/// `K4_MOD12.C:Func12CF8` (@12CF8) — Mine explodes on Keen contact.
pub fn c_mine(ctx: &mut SimCtx<'_>, state: &mut GameState, idx: usize, hit_idx: usize) {
    if state.objs[hit_idx].obclass == CLASS_KEEN {
        change_state(ctx.assets, state, idx, 0x38AE);
        ctx.play_sfx(0x25);
        kill_keen(ctx, state);
    }
}

/// `K4_MOD12.C:Func12D27` (@12D27) — spawn Princess Lindsey.
pub fn spawn_lindsey(assets: &Keen4Assets, state: &mut GameState, tx: i32, ty: i32) {
    let Some(idx) = get_new_obj(state) else {
        return;
    };
    {
        let ob = &mut state.objs[idx];
        ob.obclass = CLASS_PRINCESS_LINDSEY;
        ob.active = ACTIVE_YES;
        ob.priority = 0;
        ob.x = tx << 8;
        ob.y = (ty << 8) - 0x100;
        ob.temp1 = ob.y;
        ob.ydir = 1;
    }
    new_state(assets, state, idx, 0x38EA);
}

/// `K4_MOD12.C:Func12D73` (@12D73) — Princess Lindsey bobbing hover.
pub fn t_lindsey_float(state: &mut GameState, idx: usize) {
    let (ltc, tics) = (state.lasttimecount, state.tics);
    let ob = &mut state.objs[idx];
    accelerate_yv(ob, ob.ydir as i32, 8, ltc, tics, &mut state.clip_ymove);
    if ob.temp1 - ob.y > 0x20 {
        ob.ydir = 1;
    }
    if ob.y - ob.temp1 > 0x20 {
        ob.ydir = -1;
    }
}

/// `K4_MOD12.C:Func12DAD` (@12DAD) — spawn Dart Gun (`dir = 0..3`).
pub fn spawn_dart_gun(assets: &Keen4Assets, state: &mut GameState, tx: i32, ty: i32, dir: i32) {
    let Some(idx) = get_new_obj(state) else {
        return;
    };
    {
        let ob = &mut state.objs[idx];
        ob.obclass = CLASS_INERT;
        ob.active = ACTIVE_YES;
        ob.clipping = 0;
        ob.x = tx << 8;
        ob.y = ty << 8;
        ob.temp1 = dir;
        match dir {
            0 => {
                ob.y -= 0x30;
                ob.x += 0x90;
                ob.shapenum = 0x17C;
            }
            1 => {
                ob.x += 0x80;
                ob.y += 0x50;
                ob.shapenum = 0x180;
            }
            2 => {
                ob.x += 0x90;
                ob.shapenum = 0x17E;
            }
            3 => {
                ob.y += 0x70;
                ob.x -= 0x30;
                ob.shapenum = 0x182;
            }
            _ => {}
        }
    }
    new_state(assets, state, idx, 0x3962);
}

/// `K4_MOD12.C:Func12E58` (@12E58) — Dart Gun fires poison dart.
pub fn t_dart_gun(ctx: &mut SimCtx<'_>, state: &mut GameState, idx: usize) {
    let (ox, oy, dir) = {
        let ob = &state.objs[idx];
        (ob.x, ob.y, ob.temp1)
    };
    if let Some(didx) = get_new_obj_or_dummy(state) {
        let st = {
            let d = &mut state.objs[didx];
            d.x = ox;
            d.y = oy;
            d.obclass = CLASS_ENEMY_SHOT;
            d.active = ACTIVE_REMOVABLE;
            match dir {
                0 => {
                    d.xdir = 0;
                    d.ydir = -1;
                    Some(0x39BC)
                }
                1 => {
                    d.xdir = 1;
                    d.ydir = 0;
                    Some(0x3980)
                }
                2 => {
                    d.xdir = 0;
                    d.ydir = 1;
                    Some(0x39F8)
                }
                3 => {
                    d.xdir = -1;
                    d.ydir = 0;
                    Some(0x3980)
                }
                _ => None,
            }
        };
        if let Some(st) = st {
            new_state(ctx.assets, state, didx, st);
        }
    } else if (0..=3).contains(&dir) {
        state.clip_xmove = 0;
        state.clip_ymove = 0;
    }
    ctx.play_sfx(0x29);
}

/// `K4_MOD12.C:Func12F43` (@12F43) — spawn Wetsuit item.
pub fn spawn_wetsuit(assets: &Keen4Assets, state: &mut GameState, tx: i32, ty: i32) {
    let Some(idx) = get_new_obj(state) else {
        return;
    };
    {
        let ob = &mut state.objs[idx];
        ob.obclass = CLASS_WETSUIT;
        ob.active = ACTIVE_YES;
        ob.x = tx << 8;
        ob.y = (ty << 8) - 0x100;
    }
    new_state(assets, state, idx, 0x3A34);
}

/// `K4_MOD12.C:Func12F82` (@12F82) — Wetsuit pickup dialog & level completion.
pub fn c_wetsuit(ctx: &mut SimCtx<'_>, state: &mut GameState, _idx: usize, hit_idx: usize) {
    if state.objs[hit_idx].obclass == CLASS_KEEN && state.objs[hit_idx].hitnorth != 0 {
        state.has_wetsuit = true;
        ctx.play_sfx(0x2D);
        state.playstate = 2;
        state.pending_dialog = Some((
            vec![
                DialogPage {
                    speaker: DialogSpeaker::KeenNormal,
                    header: None,
                    body: ctx.assets.exe.got_wetsuit.clone(),
                    extra_pic: None,
                    wait_tics: 30,
                },
                DialogPage {
                    speaker: DialogSpeaker::KeenThumbsUp,
                    header: None,
                    body: ctx.assets.exe.got_wetsuit.clone(),
                    extra_pic: None,
                    wait_tics: 30,
                },
            ],
            DialogOutcome::CompleteCurrentLevel {
                rescue_council: false,
            },
            None,
        ));
    }
}
