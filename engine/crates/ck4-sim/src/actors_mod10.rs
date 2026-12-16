//! Faithful Rust port of `src/K4_MOD10.C`:
//! Miragia, Bonus items, Drop splash, Council Member, Poison Slug (+ poo),
//! Mad Mushroom, Bird Egg & Blue Bird, Arachnut, and Skypest.

use ck4_formats::Keen4Assets;

use crate::keen::kill_keen;
use crate::obj::{
    get_new_obj, get_new_obj_or_dummy, ACTIVE_ALWAYS, ACTIVE_REMOVABLE, ACTIVE_YES,
    CLASS_ARACHNUT, CLASS_BLUE_BIRD, CLASS_BONUS_ITEM, CLASS_COUNCIL_MEMBER, CLASS_EGG,
    CLASS_INERT, CLASS_KEEN, CLASS_KEEN_SHOT, CLASS_MAD_MUSHROOM, CLASS_POISON_SLUG,
    CLASS_SKYPEST,
};
use crate::physics::{
    accelerate_x, accelerate_xv, accelerate_yv, check_position, clip_to_walls_noclamp,
    do_weak_gravity, stun_obj,
};
use crate::rng::next_rnd;
use crate::state_machine::{change_state, new_state};
use crate::tile_anim::map_to_map;
use crate::types::{GameState, SimCtx};
use crate::worldmap::explode_shot;

/// `K4_MOD10.C:Func0FFD6` (@0FFD6) — spawn Miragia controller at tile `(tx, ty)`.
pub fn spawn_miragia(assets: &Keen4Assets, state: &mut GameState, tx: i32, ty: i32) {
    let Some(idx) = get_new_obj(state) else {
        return;
    };
    let ob = &mut state.objs[idx];
    ob.obclass = CLASS_INERT;
    ob.active = ACTIVE_ALWAYS;
    ob.x = tx;
    ob.y = ty;
    ob.state = 0x1DFC;
    if let Some(st) = assets.exe.state(0x1DFC) {
        ob.ticcount = 0;
        let _ = st;
    }
}

/// `K4_MOD10.C:Func10004..Func10129` — Miragia animation tile-block copy.
pub fn t_miragia_copy(assets: &Keen4Assets, state: &mut GameState, idx: usize, step: usize) {
    let (ox, oy) = {
        let ob = &state.objs[idx];
        (ob.x, ob.y)
    };
    if step == 0 {
        let p = &state.objs[0];
        if p.tileright >= ox && p.tileleft <= ox + 5 && p.tiletop >= oy && p.tilebottom <= oy + 4
        {
            state.objs[idx].state = 0x1ECE;
            return;
        }
    }
    const SRC_X: [i32; 7] = [8, 0x0E, 0x14, 0x1A, 0x14, 0x0E, 8];
    let sx = SRC_X.get(step).copied().unwrap_or(8);
    map_to_map(assets, state, sx, 0x3C, ox, oy, 6, 4);
}

/// `K4_MOD10.C:Func10151` (@10151) — Miragia invisible/wait phase.
pub fn t_miragia_wait(assets: &Keen4Assets, state: &mut GameState, idx: usize) {
    let (ox, oy) = (state.objs[idx].x, state.objs[idx].y);
    map_to_map(assets, state, 2, 0x3C, ox, oy, 6, 4);
}

/// `K4_MOD10.C:Func10179` (@10179) — spawn floating bonus item.
pub fn spawn_bonus(assets: &Keen4Assets, state: &mut GameState, tx: i32, ty: i32, kind: i32) {
    let Some(idx) = get_new_obj(state) else {
        return;
    };
    let base_spr = usize::try_from(kind)
        .ok()
        .and_then(|k| assets.exe.bonus_base_spr.get(k))
        .copied()
        .unwrap_or(0) as i16;
    {
        let ob = &mut state.objs[idx];
        ob.clipping = 0;
        ob.priority = 2;
        ob.obclass = CLASS_BONUS_ITEM;
        ob.x = ((tx as u16) << 8) as i32;
        ob.y = ((ty as u16) << 8) as i32;
        ob.ydir = -1;
        ob.temp1 = kind;
        ob.temp2 = base_spr as i32;
        ob.shapenum = base_spr;
        ob.temp3 = (base_spr + 2) as i32;
    }
    new_state(assets, state, idx, 0x1EEC);
}

/// `K4_MOD10.C:Func101E2` (@101E2) — spawn drop splash / floating score popup.
pub fn spawn_drop_splash(assets: &Keen4Assets, state: &mut GameState, tx: i32, ty: i32) {
    let Some(idx) = get_new_obj_or_dummy(state) else {
        state.clip_xmove = 0;
        state.clip_ymove = 0;
        return;
    };
    {
        let ob = &mut state.objs[idx];
        ob.clipping = 0;
        ob.priority = 3;
        ob.obclass = CLASS_INERT;
        ob.x = ((tx as u16) << 8) as i32;
        ob.y = ((ty as u16) << 8) as i32;
    }
    new_state(assets, state, idx, 0x1F46);
    state.objs[idx].active = ACTIVE_YES;
}

/// `K4_MOD10.C:Func10224` (@10224) — animate bonus sprite between `temp2..temp3`.
pub fn t_popup_erase(state: &mut GameState, idx: usize) {
    let ob = &mut state.objs[idx];
    ob.shapenum += 1;
    if ob.shapenum as i32 == ob.temp3 {
        ob.shapenum = ob.temp2 as i16;
    }
}

/// `K4_MOD10.C:Func1023F` (@1023F) — spawn Council Member.
pub fn spawn_council(assets: &Keen4Assets, state: &mut GameState, tx: i32, ty: i32) {
    let Some(idx) = get_new_obj(state) else {
        return;
    };
    let rnd = next_rnd(assets, &mut state.rnd_index);
    {
        let ob = &mut state.objs[idx];
        ob.obclass = CLASS_COUNCIL_MEMBER;
        ob.active = ACTIVE_YES;
        ob.priority = 0;
        ob.x = ((tx as u16) << 8) as i32;
        ob.y = ((ty as u16) << 8).wrapping_sub(0x171) as i32;
        ob.xdir = if rnd < 0x80 { 1 } else { -1 };
        ob.ydir = 1;
    }
    new_state(assets, state, idx, 0x1FB8);
}

/// `K4_MOD10.C:Func102AA` (@102AA) — Council Member think routine.
pub fn t_council(ctx: &SimCtx<'_>, state: &mut GameState, idx: usize) {
    let v = next_rnd(ctx.assets, &mut state.rnd_index);
    if (state.tics << 3) > v {
        state.objs[idx].state = 0x1FF4;
    }
}

/// `K4_MOD10.C:Func102D2` (@102D2) — spawn Poison Slug.
pub fn spawn_slug(assets: &Keen4Assets, state: &mut GameState, tx: i32, ty: i32) {
    let Some(idx) = get_new_obj(state) else {
        return;
    };
    let rnd = next_rnd(assets, &mut state.rnd_index);
    {
        let ob = &mut state.objs[idx];
        ob.obclass = CLASS_POISON_SLUG;
        ob.active = ACTIVE_YES;
        ob.priority = 2;
        ob.x = ((tx as u16) << 8) as i32;
        ob.y = ((ty as u16) << 8).wrapping_sub(0x71) as i32;
        ob.xdir = if rnd < 0x80 { 1 } else { -1 };
        ob.ydir = 1;
    }
    new_state(assets, state, idx, 0x2012);
}

/// `K4_MOD10.C:Func1033D` (@1033D) — Poison Slug crawl & occasional poo drop.
pub fn t_slug(ctx: &mut SimCtx<'_>, state: &mut GameState, idx: usize) {
    if next_rnd(ctx.assets, &mut state.rnd_index) < 0x10 {
        let px = state.objs[0].x;
        let ob = &mut state.objs[idx];
        ob.xdir = if ob.x < px { 1 } else { -1 };
        ob.state = 0x204E;
        ctx.play_sfx(0x2E);
    }
}

/// `K4_MOD10.C:Func1037A` (@1037A) — spawn Poison Slug poo (`0x20A8`).
pub fn t_slug_poo(ctx: &SimCtx<'_>, state: &mut GameState, idx: usize) {
    let (sx, sbottom) = (state.objs[idx].x, state.objs[idx].bottom);
    let Some(cidx) = get_new_obj_or_dummy(state) else {
        state.clip_xmove = 0;
        state.clip_ymove = 0;
        return;
    };
    {
        let c = &mut state.objs[cidx];
        c.obclass = CLASS_INERT;
        c.active = ACTIVE_REMOVABLE;
        c.priority = 0;
        c.x = (sx as u16) as i32;
        c.y = (sbottom as u16).wrapping_sub(0x80) as i32;
    }
    new_state(ctx.assets, state, cidx, 0x20A8);
}

/// `K4_MOD10.C:Func103BE` (@103BE) — Poison Slug contact.
pub fn c_slug(ctx: &mut SimCtx<'_>, state: &mut GameState, idx: usize, hit_idx: usize) {
    let hclass = state.objs[hit_idx].obclass;
    if hclass == CLASS_KEEN {
        kill_keen(ctx, state);
        return;
    }
    if hclass == CLASS_KEEN_SHOT {
        let stun_st = if next_rnd(ctx.assets, &mut state.rnd_index) < 0x80 {
            0x206C
        } else {
            0x208A
        };
        stun_obj(ctx, state, idx, hit_idx, stun_st);
        let ob = &mut state.objs[idx];
        ob.yspeed = -0x18;
        ob.xspeed = (ob.xdir as i32) << 3;
    }
}

/// `K4_MOD10.C:Func10417` (@10417) — spawn Mad Mushroom.
pub fn spawn_mushroom(assets: &Keen4Assets, state: &mut GameState, tx: i32, ty: i32) {
    let Some(idx) = get_new_obj(state) else {
        return;
    };
    {
        let ob = &mut state.objs[idx];
        ob.obclass = CLASS_MAD_MUSHROOM;
        ob.active = ACTIVE_YES;
        ob.priority = 0;
        ob.x = ((tx as u16) << 8) as i32;
        ob.y = ((ty as u16) << 8).wrapping_sub(0xF1) as i32;
        ob.xdir = 1;
        ob.ydir = 1;
    }
    new_state(assets, state, idx, 0x20E4);
}

/// `K4_MOD10.C:Func10465` (@10465) — Mad Mushroom think (face Keen + gravity).
pub fn t_mushroom(ctx: &SimCtx<'_>, state: &mut GameState, idx: usize) {
    let px = state.objs[0].x;
    let ltc = state.lasttimecount;
    let tics = state.tics;
    let ob = &mut state.objs[idx];
    ob.xdir = if px < ob.x { -1 } else { 1 };
    do_weak_gravity(ob, ltc, tics, &mut state.clip_ymove);
    let _ = ctx;
}

/// `K4_MOD10.C:Func10490` (@10490) — Mad Mushroom contact.
pub fn c_mushroom(ctx: &mut SimCtx<'_>, state: &mut GameState, hit_idx: usize) {
    let hclass = state.objs[hit_idx].obclass;
    if hclass == CLASS_KEEN_SHOT {
        explode_shot(ctx, state, hit_idx);
        return;
    }
    if hclass == CLASS_KEEN {
        kill_keen(ctx, state);
    }
}

/// `K4_MOD10.C:Func104BE` (@104BE) — Mad Mushroom bounce react.
pub fn r_mushroom(ctx: &mut SimCtx<'_>, state: &mut GameState, idx: usize) {
    let ob = &mut state.objs[idx];
    if ob.hitsouth != 0 {
        ob.yspeed = 0;
    }
    if ob.hitnorth != 0 {
        ob.yspeed = 0;
        ob.temp1 += 1;
        if ob.temp1 == 3 {
            ob.temp1 = 0;
            ob.yspeed = -0x44;
            ctx.play_sfx(0x10);
        } else {
            ctx.play_sfx(0x1C);
            ob.yspeed = -0x28;
        }
    }
}

/// `K4_MOD10.C:Func1052F` (@1052F) — spawn Blue Bird Egg.
pub fn spawn_egg(assets: &Keen4Assets, state: &mut GameState, tx: i32, ty: i32) {
    let Some(idx) = get_new_obj(state) else {
        return;
    };
    {
        let ob = &mut state.objs[idx];
        ob.obclass = CLASS_EGG;
        ob.active = ACTIVE_YES;
        ob.priority = 2;
        ob.x = ((tx as u16) << 8) as i32;
        ob.y = ((ty as u16) << 8).wrapping_sub(0x71) as i32;
        ob.xdir = 1;
        ob.ydir = 1;
    }
    new_state(assets, state, idx, 0x2120);
}

/// `K4_MOD10.C:Func1057D` (@1057D) — hatch state unfreeze into `CLASS_BLUE_BIRD`.
pub fn t_bird_unfreeze(state: &mut GameState, idx: usize) {
    state.objs[idx].obclass = CLASS_BLUE_BIRD;
}

/// `K4_MOD10.C:Func1058B` (@1058B) — spawn Blue Bird directly.
pub fn spawn_bird(assets: &Keen4Assets, state: &mut GameState, tx: i32, ty: i32) {
    let Some(idx) = get_new_obj_or_dummy(state) else {
        state.clip_xmove = 0;
        state.clip_ymove = 0;
        return;
    };
    let px = state.objs[0].x;
    {
        let ob = &mut state.objs[idx];
        ob.obclass = CLASS_BLUE_BIRD;
        ob.active = ACTIVE_YES;
        ob.priority = 2;
        ob.x = ((tx as u16) << 8) as i32;
        ob.y = ((ty as u16) << 8).wrapping_sub(0xF1) as i32;
        ob.xdir = if (ob.x as u16) < (px as u16) { 1 } else { -1 };
        ob.ydir = 1;
    }
    new_state(assets, state, idx, 0x21B6);
}

/// `K4_MOD10.C:Func105F9` (@105F9) — Egg hatched / broken contact handler.
pub fn c_egg(ctx: &mut SimCtx<'_>, state: &mut GameState, idx: usize, hit_idx: usize) {
    let hclass = state.objs[hit_idx].obclass;
    if hclass != CLASS_KEEN_SHOT && hclass != CLASS_KEEN {
        return;
    }
    if hclass == CLASS_KEEN_SHOT {
        explode_shot(ctx, state, hit_idx);
    }
    state.objs[idx].obclass = CLASS_INERT;
    state.objs[idx].active = ACTIVE_REMOVABLE;
    change_state(ctx.assets, state, idx, 0x213E);

    let (ax, ay) = (state.objs[idx].x, state.objs[idx].y);
    let px = state.objs[0].x;

    // Hatched Blue Bird
    if let Some(bird_idx) = get_new_obj_or_dummy(state) {
        {
            let b = &mut state.objs[bird_idx];
            b.obclass = CLASS_BLUE_BIRD;
            b.active = ACTIVE_YES;
            b.x = (ax as u16) as i32;
            b.y = (ay as u16).wrapping_sub(0x80) as i32;
            b.xdir = if (ax as u16) < (px as u16) { 1 } else { -1 };
            b.ydir = 1;
        }
        new_state(ctx.assets, state, bird_idx, 0x21B6);
    } else {
        state.clip_xmove = 0;
        state.clip_ymove = 0;
    }

    // 3 eggshell gibs
    for (st, xv, yv) in [(0x215C, -0x1C, -0x28), (0x217A, 0x1C, -0x28), (0x2198, 0, -0x38)] {
        if let Some(gidx) = get_new_obj_or_dummy(state) {
            {
                let g = &mut state.objs[gidx];
                g.obclass = CLASS_INERT;
                g.active = ACTIVE_REMOVABLE;
                g.x = (ax as u16) as i32;
                g.y = (ay as u16) as i32;
                g.xspeed = xv;
                g.yspeed = yv;
            }
            new_state(ctx.assets, state, gidx, st);
        } else {
            state.clip_xmove = 0;
            state.clip_ymove = 0;
        }
    }
}

/// `K4_MOD10.C:Func1074B` (@1074B) — Blue Bird walking think.
pub fn t_bird_walk(ctx: &SimCtx<'_>, state: &mut GameState, idx: usize) {
    let (px, pbottom, phitnorth) = {
        let p = &state.objs[0];
        (p.x, p.bottom, p.hitnorth)
    };
    let take_off = {
        let ob = &mut state.objs[idx];
        ob.xdir = if ob.x < px { 1 } else { -1 };
        (ob.bottom as u16) >= (pbottom as u16).wrapping_add(0x300) && phitnorth != 0
    };
    if take_off && check_position(ctx.assets, state, idx, 0x224C) {
        let ob = &mut state.objs[idx];
        ob.state = 0x224C;
        ob.clipping = 2;
        ob.yspeed = -8;
        ob.temp1 = 0;
    }
}

/// `K4_MOD10.C:Func107A9` (@107A9) — Blue Bird flying think.
pub fn t_bird_fly(state: &mut GameState, idx: usize) {
    let (px, py) = (state.objs[0].x, state.objs[0].y);
    let ltc = state.lasttimecount;
    let tics = state.tics;
    let ob = &mut state.objs[idx];
    if ob.temp1 == 0 {
        ob.xdir = if ob.x < px { 1 } else { -1 };
    }
    accelerate_xv(ob, ob.xdir as i32, 0x10, ltc, tics, &mut state.clip_xmove);
    let ay = if ob.y < py { 1 } else { -1 };
    accelerate_yv(ob, ay, 0x10, ltc, tics, &mut state.clip_ymove);
}

/// `K4_MOD10.C:Func10812` (@10812) — Blue Bird flying/walking contact.
pub fn c_bird_fly(ctx: &mut SimCtx<'_>, state: &mut GameState, idx: usize, hit_idx: usize) {
    let hclass = state.objs[hit_idx].obclass;
    if hclass == CLASS_KEEN {
        kill_keen(ctx, state);
        return;
    }
    if hclass == CLASS_KEEN_SHOT {
        state.objs[idx].xspeed = 0;
        state.objs[idx].clipping = 1;
        stun_obj(ctx, state, idx, hit_idx, 0x22E2);
    }
}

/// `K4_MOD10.C:Func1084C` (@1084C) — Blue Bird stunned contact.
pub fn c_bird_stunned(ctx: &mut SimCtx<'_>, state: &mut GameState, idx: usize, hit_idx: usize) {
    if state.objs[hit_idx].obclass == CLASS_KEEN_SHOT {
        state.objs[idx].xspeed = 0;
        stun_obj(ctx, state, idx, hit_idx, 0x22E2);
    }
}

/// `K4_MOD10.C:Func10873` (@10873) — Blue Bird walk react.
pub fn r_bird_walk(ctx: &mut SimCtx<'_>, state: &mut GameState, idx: usize) {
    let (turn_left, turn_right, cur_st) = {
        let ob = &state.objs[idx];
        (
            ob.xdir == 1 && ob.hitwest != 0,
            ob.xdir == -1 && ob.hiteast != 0,
            ob.state,
        )
    };
    if turn_left {
        let rnd = next_rnd(ctx.assets, &mut state.rnd_index);
        let ob = &mut state.objs[idx];
        ob.x = (ob.x as u16).wrapping_sub(ob.xmove as u16) as i32;
        ob.xdir = -1;
        ob.nothink = (rnd >> 5) as i16;
        change_state(ctx.assets, state, idx, cur_st);
    } else if turn_right {
        let rnd = next_rnd(ctx.assets, &mut state.rnd_index);
        let ob = &mut state.objs[idx];
        ob.x = (ob.x as u16).wrapping_sub(ob.xmove as u16) as i32;
        ob.xdir = 1;
        ob.nothink = (rnd >> 5) as i16;
        change_state(ctx.assets, state, idx, cur_st);
    }
    if state.objs[idx].hitnorth == 0 {
        state.objs[idx].yspeed = -0x10;
        state.objs[idx].clipping = 2;
        change_state(ctx.assets, state, idx, 0x224C);
    }
}

/// `K4_MOD10.C:Func10917` (@10917) — Blue Bird hatch/recover react.
pub fn r_bird_recover(assets: &Keen4Assets, state: &mut GameState, idx: usize) {
    if state.objs[idx].hitnorth != 0 {
        change_state(assets, state, idx, 0x21D4);
    }
}

/// `K4_MOD10.C:Func10951` (@10951) — Blue Bird stunned react.
pub fn r_bird_stunned(state: &mut GameState, idx: usize) {
    let ob = &mut state.objs[idx];
    if ob.hitnorth != 0 {
        ob.xspeed = 0;
        ob.yspeed = 0;
    }
}

/// `K4_MOD10.C:Func10986` (@10986) — Blue Bird fly react.
pub fn r_bird_fly(assets: &Keen4Assets, state: &mut GameState, idx: usize) {
    let pbottom = state.objs[0].bottom;
    let ob = &mut state.objs[idx];
    if ob.hitsouth != 0 || ob.hitnorth != 0 {
        if ob.temp1 == 0 {
            ob.temp1 += 1;
        }
    }
    if (ob.hiteast != 0 && ob.xspeed < 0) || (ob.hitwest != 0 && ob.xspeed > 0) {
        ob.xspeed = 0;
        ob.xdir = -ob.xdir;
    }
    if ob.hitnorth == 1 && (pbottom as u16).wrapping_sub(ob.bottom as u16) < 0x80 {
        let save = ob.state;
        ob.clipping = 1;
        change_state(assets, state, idx, 0x21D4);
        state.clip_xmove = 0;
        state.clip_ymove = 0x80;
        clip_to_walls_noclamp(assets, state, idx);
        if state.objs[idx].hitnorth == 0 {
            state.objs[idx].clipping = 2;
            change_state(assets, state, idx, save);
        }
        return;
    }
    if state.objs[idx].hitsouth == 0 && state.objs[idx].hitnorth == 0 {
        state.objs[idx].temp1 = 0;
    }
}

/// `K4_MOD10.C:Func10A60` (@10A60) — spawn Arachnut.
pub fn spawn_arachnut(assets: &Keen4Assets, state: &mut GameState, tx: i32, ty: i32) {
    let Some(idx) = get_new_obj(state) else {
        return;
    };
    let rnd = next_rnd(assets, &mut state.rnd_index);
    {
        let ob = &mut state.objs[idx];
        ob.obclass = CLASS_ARACHNUT;
        ob.active = ACTIVE_YES;
        ob.priority = 0;
        ob.x = ((tx as u16) << 8) as i32;
        ob.y = ((ty as u16) << 8).wrapping_sub(0x171) as i32;
        ob.xdir = if rnd < 0x80 { 1 } else { -1 };
        ob.ydir = 1;
    }
    new_state(assets, state, idx, 0x2378);
}

/// `K4_MOD10.C:Func10ACB` (@10ACB) — Arachnut think (face Keen).
pub fn t_arachnut(state: &mut GameState, idx: usize) {
    let px = state.objs[0].x;
    let ob = &mut state.objs[idx];
    ob.xdir = if ob.x > px { -1 } else { 1 };
}

/// `K4_MOD10.C:Func10AEE` (@10AEE) — Arachnut active contact.
pub fn c_arachnut(ctx: &mut SimCtx<'_>, state: &mut GameState, idx: usize, hit_idx: usize) {
    let hclass = state.objs[hit_idx].obclass;
    if hclass == CLASS_KEEN_SHOT {
        stun_obj(ctx, state, idx, hit_idx, 0x23F0);
        return;
    }
    if hclass == CLASS_KEEN {
        kill_keen(ctx, state);
    }
}

/// `K4_MOD10.C:Func10B1A` (@10B1A) — Arachnut stunned contact.
pub fn c_arachnut_stunned(
    ctx: &mut SimCtx<'_>,
    state: &mut GameState,
    idx: usize,
    hit_idx: usize,
) {
    if state.objs[hit_idx].obclass == CLASS_KEEN_SHOT {
        stun_obj(ctx, state, idx, hit_idx, 0x23F0);
    }
}

/// `K4_MOD10.C:Func10B39` (@10B39) — spawn Skypest.
pub fn spawn_skypest(assets: &Keen4Assets, state: &mut GameState, tx: i32, ty: i32) {
    let Some(idx) = get_new_obj(state) else {
        return;
    };
    let rx = next_rnd(assets, &mut state.rnd_index);
    let ry = next_rnd(assets, &mut state.rnd_index);
    {
        let ob = &mut state.objs[idx];
        ob.obclass = CLASS_SKYPEST;
        ob.active = ACTIVE_YES;
        ob.priority = 0;
        ob.x = ((tx as u16) << 8) as i32;
        ob.y = ((ty as u16) << 8) as i32;
        ob.xdir = if rx < 0x80 { 1 } else { -1 };
        ob.ydir = if ry < 0x80 { 1 } else { -1 };
    }
    new_state(assets, state, idx, 0x2486);
}

/// `K4_MOD10.C:Func10BB9` (@10BB9) — Skypest flying think.
pub fn t_skypest_fly(ctx: &SimCtx<'_>, state: &mut GameState, idx: usize) {
    let ltc = state.lasttimecount;
    let tics = state.tics;
    if next_rnd(ctx.assets, &mut state.rnd_index) < tics {
        state.objs[idx].xdir = -state.objs[idx].xdir;
    }
    if state.objs[idx].ydir == -1 && next_rnd(ctx.assets, &mut state.rnd_index) < tics {
        state.objs[idx].ydir = 1;
    }
    if state.objs[idx].ydir == 1 && next_rnd(ctx.assets, &mut state.rnd_index) < (tics * 2) {
        state.objs[idx].ydir = -state.objs[idx].ydir;
    }
    let ob = &mut state.objs[idx];
    accelerate_x(ob, ob.xdir as i32, 0x14, ltc, tics, &mut state.clip_xmove);
    accelerate_yv(ob, ob.ydir as i32, 0x14, ltc, tics, &mut state.clip_ymove);
}

/// `K4_MOD10.C:Func10C29` (@10C29) — Skypest flying contact (pushed by shot).
pub fn c_skypest_fly(ctx: &mut SimCtx<'_>, state: &mut GameState, idx: usize, hit_idx: usize) {
    let hclass = state.objs[hit_idx].obclass;
    if hclass == CLASS_KEEN {
        kill_keen(ctx, state);
    }
    if hclass == CLASS_KEEN_SHOT {
        let (hxdir, hydir) = (state.objs[hit_idx].xdir, state.objs[hit_idx].ydir);
        let ob = &mut state.objs[idx];
        if hxdir == 1 {
            ob.xspeed = 0x14;
        } else if hxdir == -1 {
            ob.xspeed = -0x14;
        } else if hydir == 1 {
            ob.yspeed = 0x14;
        } else if hydir == -1 {
            ob.yspeed = -0x14;
        }
        explode_shot(ctx, state, hit_idx);
    }
}

/// `K4_MOD10.C:Func10C82` (@10C82) — Skypest landed contact (squished by Keen pogo/fall).
pub fn c_skypest_landed(ctx: &mut SimCtx<'_>, state: &mut GameState, idx: usize, hit_idx: usize) {
    let hstate = state.objs[hit_idx].state;
    if hstate == 0x110C || hstate == 0x112A || hstate == 0x1148 {
        change_state(ctx.assets, state, idx, 0x24C2);
        ctx.play_sfx(0x16);
        state.objs[idx].obclass = CLASS_INERT;
    }
}

/// `K4_MOD10.C:Func10CC3` (@10CC3) — Skypest take-off from ground.
pub fn t_skypest_ground(state: &mut GameState, idx: usize) {
    let ob = &mut state.objs[idx];
    ob.ydir = -1;
    ob.yspeed = -0x10;
    state.clip_ymove = -0x90;
}

/// `K4_MOD10.C:Func10CDD` (@10CDD) — Skypest flying react (land on floor, bounce walls/ceil).
pub fn r_skypest_fly(assets: &Keen4Assets, state: &mut GameState, idx: usize) {
    if state.objs[idx].hitsouth != 0 {
        let ob = &mut state.objs[idx];
        ob.yspeed = 8;
        ob.ydir = 1;
    }
    if state.objs[idx].hitnorth != 0
        && state.objs[idx].hiteast == 0
        && state.objs[idx].hitwest == 0
    {
        state.objs[idx].y = (state.objs[idx].y as u16).wrapping_add(0x80) as i32;
        change_state(assets, state, idx, 0x24E0);
    }
    let ob = &mut state.objs[idx];
    if ob.hitwest != 0 {
        ob.xspeed = 0;
        ob.xdir = -1;
    }
    if ob.hiteast != 0 {
        ob.xspeed = 0;
        ob.xdir = 1;
    }
}
