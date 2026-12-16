//! Faithful Rust port of `src/K4_MOD11.C`:
//! Wormouth, Thundercloud (+ Lightning), Berkeloid (+ Fireballs), Inchworm,
//! Foot, Bounder, Lick, Moving Platform (with rocket exhausts), and Drop Platform.

use ck4_formats::Keen4Assets;

use crate::keen::kill_keen;
use crate::obj::{
    get_new_obj, get_new_obj_or_dummy, remove_obj, ExtraSprite, ACTIVE_ALWAYS, ACTIVE_REMOVABLE,
    ACTIVE_YES,
    CLASS_BERKELOID, CLASS_BOUNDER, CLASS_FOOT, CLASS_INCHWORM, CLASS_KEEN,
    CLASS_KEEN_SHOT, CLASS_LICK, CLASS_LIGHTNING, CLASS_PLATFORM, CLASS_STUNNED,
    CLASS_THUNDERCLOUD, CLASS_WORMOUTH,
};
use crate::physics::{accelerate_x, do_gravity, on_screen, stun_obj};
use crate::rng::next_rnd;
use crate::state_machine::{change_state, new_state};
use crate::tile_anim::info_at;
use crate::types::{GameState, SimCtx};
use crate::worldmap::explode_shot;

/// `K4_MOD11.C:Func10D58` (@10D58) — spawn Wormouth.
pub fn spawn_wormouth(assets: &Keen4Assets, state: &mut GameState, tx: i32, ty: i32) {
    let Some(idx) = get_new_obj(state) else {
        return;
    };
    let rnd = next_rnd(assets, &mut state.rnd_index);
    {
        let ob = &mut state.objs[idx];
        ob.obclass = CLASS_WORMOUTH;
        ob.active = ACTIVE_YES;
        ob.priority = 0;
        ob.x = tx << 8;
        ob.y = (ty << 8) + 0x8F;
        ob.xdir = if rnd < 0x80 { 1 } else { -1 };
        ob.ydir = 1;
    }
    new_state(assets, state, idx, 0x26DE);
}

/// `K4_MOD11.C:Func10DC3` (@10DC3).
pub fn t_worm_slide(state: &mut GameState, idx: usize) {
    let px = state.objs[0].x;
    let ob = &mut state.objs[idx];
    if px > ob.x {
        ob.xdir = 1;
        ob.state = 0x26DE;
    }
}

/// `K4_MOD11.C:Func10DE3` (@10DE3).
pub fn t_worm_peek1(state: &mut GameState, idx: usize) {
    let px = state.objs[0].x;
    let ob = &mut state.objs[idx];
    ob.xdir = if px > ob.x { 1 } else { -1 };
}

/// `K4_MOD11.C:Func10E06` (@10E06).
pub fn t_worm_peek2(state: &mut GameState, idx: usize) {
    let px = state.objs[0].x;
    let ob = &mut state.objs[idx];
    if px < ob.x {
        ob.xdir = -1;
        ob.state = 0x26DE;
    }
}

/// `K4_MOD11.C:Func10E26` (@10E26) — Wormouth peek/bite AI.
pub fn t_worm_wait(ctx: &mut SimCtx<'_>, state: &mut GameState, idx: usize) {
    let (px, pbottom) = (state.objs[0].x, state.objs[0].bottom);
    let (ox, obottom, xdir) = {
        let ob = &state.objs[idx];
        (ob.x, ob.bottom, ob.xdir)
    };
    let dx = (px as u16).wrapping_sub(ox as u16) as i16 as i32;
    let dy = (pbottom as u16).wrapping_sub(obottom as u16) as i16 as i32;
    if !(-768..=0x300).contains(&dx) && next_rnd(ctx.assets, &mut state.rnd_index) < 6 {
        state.objs[idx].state = 0x26FC;
        return;
    }
    if !(-256..=0x100).contains(&dy) {
        return;
    }
    if (xdir == 1 && dx > 0x80 && dx < 0x180) || (xdir == -1 && dx < -0x80 && dx > -512) {
        ctx.play_sfx(5);
        state.objs[idx].state = 0x27EC;
    }
}

/// `K4_MOD11.C:Func10EAF` (@10EAF) — Wormouth stun contact.
pub fn c_worm_harm(ctx: &mut SimCtx<'_>, state: &mut GameState, idx: usize, hit_idx: usize) {
    if state.objs[hit_idx].obclass == CLASS_KEEN_SHOT {
        stun_obj(ctx, state, idx, hit_idx, 0x2882);
    }
}

/// `K4_MOD11.C:Func10ECE` (@10ECE) — Wormouth bite contact.
pub fn c_worm_bite(ctx: &mut SimCtx<'_>, state: &mut GameState, idx: usize, hit_idx: usize) {
    let hclass = state.objs[hit_idx].obclass;
    if hclass == CLASS_KEEN {
        let (ax, xdir) = (state.objs[idx].x, state.objs[idx].xdir);
        let bx = state.objs[hit_idx].x;
        if !((xdir == 1 && ax > bx) || (xdir == -1 && ax < bx)) {
            kill_keen(ctx, state);
        }
    } else {
        c_worm_harm(ctx, state, idx, hit_idx);
    }
}

/// `K4_MOD11.C:Func10F14` (@10F14) — spawn Thundercloud.
pub fn spawn_cloud(assets: &Keen4Assets, state: &mut GameState, tx: i32, ty: i32) {
    let Some(idx) = get_new_obj(state) else {
        return;
    };
    {
        let ob = &mut state.objs[idx];
        ob.obclass = CLASS_THUNDERCLOUD;
        ob.active = ACTIVE_YES;
        ob.priority = 2;
        ob.x = tx << 8;
        ob.y = ty << 8;
        ob.ydir = 1;
        ob.xdir = 1;
    }
    new_state(assets, state, idx, 0x28A0);
}

/// `K4_MOD11.C:Func10F5E` (@10F5E) — Thundercloud patrol & trigger strike.
pub fn t_cloud_float(ctx: &SimCtx<'_>, state: &mut GameState, idx: usize) {
    let (px, pleft, ptop, pright) = {
        let p = &state.objs[0];
        (p.x, p.left, p.top, p.right)
    };
    let (pbottom, ltc, tics) = (state.objs[0].bottom, state.lasttimecount, state.tics);
    if next_rnd(ctx.assets, &mut state.rnd_index) < tics {
        let ob = &mut state.objs[idx];
        ob.xdir = if ob.x > px { -1 } else { 1 };
    }
    let ob = &mut state.objs[idx];
    accelerate_x(ob, ob.xdir as i32, 0x0A, ltc, tics, &mut state.clip_xmove);
    if (pbottom as u16) < (ob.bottom as u16)
        || ((ptop as u16).wrapping_sub(ob.bottom as u16) as i16) > 0x400
    {
        return;
    }
    if ob.left < pright && ob.right > pleft {
        ob.state = 0x28FA;
    }
}

/// `K4_MOD11.C:Func10FCA` (@10FCA) — Thundercloud charging strike alignment.
pub fn t_cloud_strike(state: &mut GameState, idx: usize) {
    let ltc = state.lasttimecount;
    let tics = state.tics;
    let ob = &mut state.objs[idx];
    accelerate_x(ob, ob.xdir as i32, 0x0A, ltc, tics, &mut state.clip_xmove);
    if state.clip_xmove < 0 && ((ob.x & 0x7F) + state.clip_xmove) <= 0 {
        state.clip_xmove = -(ob.x & 0x7F);
        ob.state = 0x2936;
    } else if state.clip_xmove > 0 && ((ob.x & 0x7F) + state.clip_xmove) >= 0x80 {
        state.clip_xmove = 0x80 - (ob.x & 0x7F);
        ob.state = 0x2936;
    }
}

/// `K4_MOD11.C:Func11033` (@11033) — Thundercloud wall bounce react.
pub fn r_cloud(state: &mut GameState, idx: usize) {
    let ob = &mut state.objs[idx];
    if ob.hitwest != 0 {
        ob.xspeed = 0;
        ob.xdir = -1;
    } else if ob.hiteast != 0 {
        ob.xspeed = 0;
        ob.xdir = 1;
    }
}

/// `K4_MOD11.C:Func1107C` (@1107C) — spawn Lightning Bolt (`0x2A44`).
pub fn t_cloud_bolt(ctx: &mut SimCtx<'_>, state: &mut GameState, idx: usize) {
    let (ox, oy) = (state.objs[idx].x, state.objs[idx].y);
    if let Some(bidx) = get_new_obj_or_dummy(state) {
        {
            let b = &mut state.objs[bidx];
            b.obclass = CLASS_LIGHTNING;
            b.active = ACTIVE_REMOVABLE;
            b.clipping = 0;
            b.x = ox + 0x100;
            b.y = oy + 0x100;
        }
        new_state(ctx.assets, state, bidx, 0x2A44);
    } else {
        state.clip_xmove = 0;
        state.clip_ymove = 0;
    }
    ctx.play_sfx(0x27);
}

/// `K4_MOD11.C:Func110CF` (@110CF) — Sleeping Cloud wakes when Keen touches it.
pub fn c_cloud_sleep(assets: &Keen4Assets, state: &mut GameState, idx: usize, hit_idx: usize) {
    if state.objs[hit_idx].obclass == CLASS_KEEN {
        change_state(assets, state, idx, 0x28BE);
    }
}

/// `K4_MOD11.C:Func110ED` (@110ED) — spawn Berkeloid.
pub fn spawn_berkeloid(assets: &Keen4Assets, state: &mut GameState, tx: i32, ty: i32) {
    let Some(idx) = get_new_obj(state) else {
        return;
    };
    let rnd = next_rnd(assets, &mut state.rnd_index);
    {
        let ob = &mut state.objs[idx];
        ob.obclass = CLASS_BERKELOID;
        ob.active = ACTIVE_YES;
        ob.priority = 2;
        ob.x = tx << 8;
        ob.y = (ty << 8) - 0x200;
        ob.xdir = if rnd < 0x80 { 1 } else { -1 };
        ob.ydir = 1;
        ob.temp2 = 8;
    }
    new_state(assets, state, idx, 0x2AF8);
}

/// `K4_MOD11.C:Func1115D` (@1115D) — Berkeloid patrol & fireball throw.
pub fn t_berkeloid_float(ctx: &mut SimCtx<'_>, state: &mut GameState, idx: usize) {
    let (px, py) = (state.objs[0].x, state.objs[0].y);
    if next_rnd(ctx.assets, &mut state.rnd_index) < 0x20 {
        let ob = &mut state.objs[idx];
        ob.xdir = if px < ob.x { -1 } else { 1 };
    }
    if next_rnd(ctx.assets, &mut state.rnd_index) < 8 {
        state.objs[idx].state = 0x2B70;
        return;
    }
    if next_rnd(ctx.assets, &mut state.rnd_index) > 0x40 {
        return;
    }
    let (ox, oy, xdir) = {
        let ob = &state.objs[idx];
        (ob.x, ob.y, ob.xdir)
    };
    let dx = (px as u16).wrapping_sub(ox as u16) as i16 as i32;
    let dy = (py as u16).wrapping_sub(oy as u16) as i16 as i32;
    if !(-256..=0x100).contains(&dy) {
        return;
    }
    if (xdir == 1 && dx > 0) || (xdir == -1 && dx < 0) {
        state.objs[idx].state = 0x2B70;
        ctx.play_sfx(0x21);
    }
}

/// `K4_MOD11.C:Func111F6` (@111F6) — spawn Berkeloid fireball (`0x2CD8`).
pub fn t_berkeloid_throw(ctx: &SimCtx<'_>, state: &mut GameState, idx: usize) {
    let (ox, oy, xdir) = {
        let ob = &state.objs[idx];
        (ob.x, ob.y, ob.xdir)
    };
    if let Some(fidx) = get_new_obj_or_dummy(state) {
        {
            let f = &mut state.objs[fidx];
            f.active = ACTIVE_REMOVABLE;
            f.obclass = CLASS_BERKELOID;
            f.y = oy + 0x80;
            f.yspeed = -8;
            if xdir == 1 {
                f.xspeed = 0x30;
                f.x = ox + 0x200;
                f.xdir = 1;
            } else {
                f.xspeed = -0x30;
                f.x = ox - 0x100;
                f.xdir = -1;
            }
        }
        new_state(ctx.assets, state, fidx, 0x2CD8);
    } else {
        state.clip_xmove = 0;
        state.clip_ymove = 0;
    }
    state.objs[idx].needtoredraw = 1;
}

/// `K4_MOD11.C:Func11282` (@11282) — Berkeloid & fireball contact.
pub fn c_berkeloid(ctx: &mut SimCtx<'_>, state: &mut GameState, hit_idx: usize) {
    let hclass = state.objs[hit_idx].obclass;
    if hclass == CLASS_KEEN_SHOT {
        explode_shot(ctx, state, hit_idx);
        return;
    }
    if hclass == CLASS_KEEN {
        kill_keen(ctx, state);
    }
}

/// `K4_MOD11.C:Func112B0` (@112B0) — Fireball landing react.
pub fn r_flame_drop(ctx: &mut SimCtx<'_>, state: &mut GameState, idx: usize) {
    let hit_floor = {
        let ob = &mut state.objs[idx];
        if ob.hiteast != 0 || ob.hitwest != 0 {
            ob.xspeed = 0;
        }
        ob.hitnorth != 0
    };
    if hit_floor {
        ctx.play_sfx(0x28);
        change_state(ctx.assets, state, idx, 0x2D14);
    }
}

/// `K4_MOD11.C:Func11307` (@11307) — Berkeloid hover bob (`temp1`/`temp2`).
pub fn r_berkeloid_bob(_assets: &Keen4Assets, state: &mut GameState, idx: usize) {
    let tics = state.tics;
    let ob = &mut state.objs[idx];
    ob.temp1 += ob.temp2 * tics;
    if ob.temp1 > 0 {
        ob.temp1 = 0;
        ob.temp2 = -8;
    } else if ob.temp1 < -256 {
        ob.temp1 = -256;
        ob.temp2 = 8;
    }
}

/// `K4_MOD11.C:Func11362` (@11362) — Berkeloid patrol turn/bob react.
pub fn r_berkeloid_throw(assets: &Keen4Assets, state: &mut GameState, idx: usize) {
    let (turn_l, turn_r, no_floor, cur_st) = {
        let ob = &state.objs[idx];
        (
            ob.xdir == 1 && ob.hitwest != 0,
            ob.xdir == -1 && ob.hiteast != 0,
            ob.hitnorth == 0,
            ob.state,
        )
    };
    if turn_l {
        let rnd = next_rnd(assets, &mut state.rnd_index);
        let ob = &mut state.objs[idx];
        ob.x -= ob.xmove;
        ob.xdir = -1;
        ob.nothink = (rnd >> 5) as i16;
        change_state(assets, state, idx, cur_st);
    } else if turn_r {
        let rnd = next_rnd(assets, &mut state.rnd_index);
        let ob = &mut state.objs[idx];
        ob.x -= ob.xmove;
        ob.xdir = 1;
        ob.nothink = (rnd >> 5) as i16;
        change_state(assets, state, idx, cur_st);
    } else if no_floor {
        let rnd = next_rnd(assets, &mut state.rnd_index);
        let ob = &mut state.objs[idx];
        ob.x -= ob.xmove * 2;
        ob.xdir = -ob.xdir;
        ob.nothink = (rnd >> 5) as i16;
        change_state(assets, state, idx, cur_st);
    }
    r_berkeloid_bob(assets, state, idx);
}

/// `K4_MOD11.C:Func11404` (@11404) — spawn Inchworm.
pub fn spawn_inchworm(assets: &Keen4Assets, state: &mut GameState, tx: i32, ty: i32) {
    let Some(idx) = get_new_obj(state) else {
        return;
    };
    let rnd = next_rnd(assets, &mut state.rnd_index);
    {
        let ob = &mut state.objs[idx];
        ob.obclass = CLASS_INCHWORM;
        ob.active = ACTIVE_YES;
        ob.priority = 2;
        ob.x = tx << 8;
        ob.y = ty << 8;
        ob.xdir = if rnd < 0x80 { 1 } else { -1 };
        ob.ydir = 1;
    }
    new_state(assets, state, idx, 0x2E9A);
    let t_rnd = next_rnd(assets, &mut state.rnd_index);
    state.objs[idx].ticcount = t_rnd / 0x20;
}

/// `K4_MOD11.C:Func1147E` (@1147E) — spawn Foot.
pub fn spawn_foot(assets: &Keen4Assets, state: &mut GameState, tx: i32, ty: i32) {
    let Some(idx) = get_new_obj(state) else {
        return;
    };
    {
        let ob = &mut state.objs[idx];
        ob.obclass = CLASS_FOOT;
        ob.active = ACTIVE_YES;
        ob.priority = 0;
        ob.x = tx << 8;
        ob.y = (ty - 3) << 8;
    }
    new_state(assets, state, idx, 0x2EF4);
}

/// `K4_MOD11.C:Func114C2` (@114C2) — Inchworm faces away from Keen.
pub fn t_inchworm(_ctx: &SimCtx<'_>, state: &mut GameState, idx: usize) {
    let px = state.objs[0].x;
    let ob = &mut state.objs[idx];
    ob.xdir = if ob.x > px { -1 } else { 1 };
}

/// `K4_MOD11.C:Func114E5` (@114E5) — 12 Inchworms merge into The Foot.
pub fn c_inchworm(ctx: &mut SimCtx<'_>, state: &mut GameState, idx: usize, hit_idx: usize) {
    if state.objs[hit_idx].obclass != CLASS_INCHWORM {
        return;
    }
    let ltc = (state.lasttimecount as i16) as i32;
    {
        let ob = &mut state.objs[idx];
        if ob.temp1 != ltc {
            ob.temp1 = ltc;
            ob.temp2 = 0;
        }
        ob.temp2 += 1;
        if ob.temp2 != 0x0B {
            return;
        }
    }
    ctx.play_sfx(0x2D);
    state.objs[idx].y -= 0x500;
    state.objs[idx].obclass = CLASS_FOOT;
    change_state(ctx.assets, state, idx, 0x2EF4);

    let (ax, ay) = (state.objs[idx].x, state.objs[idx].y);
    for (dx, dy) in [(-0x80, 0x100), (0x100, 0x180), (0x280, 0x100), (0, -0x80)] {
        if let Some(pidx) = get_new_obj_or_dummy(state) {
            {
                let p = &mut state.objs[pidx];
                p.x = ax + dx;
                p.y = ay + dy;
                p.priority = 3;
            }
            new_state(ctx.assets, state, pidx, 0x2E22);
        } else {
            state.clip_xmove = 0;
            state.clip_ymove = 0;
        }
    }

    let mut cur = state.objs.first().and_then(|o| o.next);
    let mut guard = 0usize;
    while let Some(i) = cur {
        if i >= state.objs.len() || guard >= crate::obj::MAX_ACTORS * 2 {
            break;
        }
        guard += 1;
        let next = state.objs[i].next;
        if state.objs[i].used && state.objs[i].obclass == CLASS_INCHWORM {
            remove_obj(state, i);
        }
        cur = next;
    }
}

/// `K4_MOD11.C:Func1163C` (@1163C) — spawn Bounder.
pub fn spawn_bounder(assets: &Keen4Assets, state: &mut GameState, tx: i32, ty: i32) {
    let Some(idx) = get_new_obj(state) else {
        return;
    };
    {
        let ob = &mut state.objs[idx];
        ob.obclass = CLASS_BOUNDER;
        ob.active = ACTIVE_YES;
        ob.priority = 0;
        ob.x = tx << 8;
        ob.y = (ty << 8) - 0x80;
        ob.ydir = 1;
        ob.xdir = 0;
    }
    new_state(assets, state, idx, 0x2F12);
}

/// `K4_MOD11.C:Func1168A` (@1168A) — Bounder stunned by shot.
pub fn c_bounder(ctx: &mut SimCtx<'_>, state: &mut GameState, idx: usize, hit_idx: usize) {
    if state.objs[hit_idx].obclass != CLASS_KEEN_SHOT {
        return;
    }
    {
        let ob = &mut state.objs[idx];
        ob.temp1 = 0;
        ob.temp2 = 0;
        ob.temp3 = 0;
        ob.temp4 = ob.obclass as i32;
    }
    explode_shot(ctx, state, hit_idx);
    change_state(ctx.assets, state, idx, 0x2F8A);
    let ob = &mut state.objs[idx];
    ob.obclass = CLASS_STUNNED;
    ob.yspeed -= 0x20;
}

/// `K4_MOD11.C:Func116D0` (@116D0) — Bounder bounce react.
pub fn r_bounder(ctx: &mut SimCtx<'_>, state: &mut GameState, idx: usize) {
    let on_scr = on_screen(state, &state.objs[idx]);
    let riding_this = state.riding_obj == Some(idx);
    let (pleft, pright) = (state.objs[0].left, state.objs[0].right);

    let ob = &mut state.objs[idx];
    if ob.hitsouth != 0 {
        ob.yspeed = 0;
    }
    let bounced = ob.hitnorth != 0;
    if bounced {
        ob.temp2 += 1;
        if on_scr {
            ctx.play_sfx(0x10);
        }
        ob.yspeed = -0x32;
        if riding_this {
            ob.temp2 = 0;
            if (pleft as u16) < (ob.left as u16).wrapping_sub(0x40) {
                ob.xdir = -1;
            } else if (pright as u16) > (ob.right as u16).wrapping_add(0x40) {
                ob.xdir = 1;
            } else {
                ob.xdir = 0;
            }
            ob.xspeed = ob.xdir as i32 * 0x18;
        } else if ob.temp2 <= 2 || ob.temp1 == 0 {
            ob.temp1 = 1;
            ob.xdir = 0;
            ob.xspeed = 0;
            change_state(ctx.assets, state, idx, 0x2F12);
        } else {
            ob.temp1 = 0;
            let dy = next_rnd(ctx.assets, &mut state.rnd_index);
            let ob = &mut state.objs[idx];
            if dy < 0x64 {
                ob.xdir = -1;
            } else if dy < 0xC8 {
                ob.xdir = 1;
            } else {
                ob.xdir = 0;
            }
            ob.xspeed = ob.xdir as i32 * 0x18;
        }
        let target_st = if state.objs[idx].xdir != 0 {
            0x2F4E
        } else {
            0x2F12
        };
        change_state(ctx.assets, state, idx, target_st);
    }

    let ob = &mut state.objs[idx];
    if ob.hiteast != 0 || ob.hitwest != 0 {
        ob.xdir = -ob.xdir;
        ob.xspeed = -ob.xspeed;
    }
}

/// `K4_MOD11.C:Func1181A` (@1181A) — spawn Lick.
pub fn spawn_lick(assets: &Keen4Assets, state: &mut GameState, tx: i32, ty: i32) {
    let Some(idx) = get_new_obj(state) else {
        return;
    };
    let r1 = next_rnd(assets, &mut state.rnd_index);
    {
        let ob = &mut state.objs[idx];
        ob.obclass = CLASS_LICK;
        ob.active = ACTIVE_YES;
        ob.priority = 2;
        ob.x = tx << 8;
        ob.y = ty << 8;
        ob.xdir = if r1 < 0x80 { 1 } else { -1 };
        ob.ydir = 1;
    }
    let r2 = next_rnd(assets, &mut state.rnd_index);
    state.objs[idx].nothink = (r2 / 0x40) as i16;
    new_state(assets, state, idx, 0x3002);
}

/// `K4_MOD11.C:Func11894` (@11894) — Lick hop / fire breath think.
pub fn t_lick_hop(ctx: &mut SimCtx<'_>, state: &mut GameState, idx: usize) {
    let (px, py) = (state.objs[0].x, state.objs[0].y);
    let ob = &mut state.objs[idx];
    ob.xdir = if ob.x > px { -1 } else { 1 };
    let dx = (px as u16).wrapping_sub(ob.x as u16) as i16 as i32;
    let dy = (py as u16).wrapping_sub(ob.y as u16) as i16 as i32;
    if (-256..=0x100).contains(&dy)
        && ((ob.xdir == 1 && dx > -0x20 && dx < 0x180)
            || (ob.xdir == -1 && dx < 0x20 && dx > -0x200))
    {
        ctx.play_sfx(0x20);
        ob.state = 0x303E;
        return;
    }
    if (dx as i16).wrapping_abs() > 0x300 {
        ob.xspeed = (ob.xdir as i32) << 5;
        ob.yspeed = -0x20;
    } else {
        ob.xspeed = ((ob.xdir as i32) << 5) / 2;
        ob.yspeed = -0x10;
    }
}

/// `K4_MOD11.C:Func1194E` (@1194E) — Lick stunned by shot.
pub fn c_lick_stun(ctx: &mut SimCtx<'_>, state: &mut GameState, idx: usize, hit_idx: usize) {
    if state.objs[hit_idx].obclass != CLASS_KEEN_SHOT {
        return;
    }
    stun_obj(ctx, state, idx, hit_idx, 0x312E);
    state.objs[idx].yspeed -= 0x10;
}

/// `K4_MOD11.C:Func11974` (@11974) — Lick fire breath contact.
pub fn c_lick_fire(ctx: &mut SimCtx<'_>, state: &mut GameState, idx: usize, hit_idx: usize) {
    if state.objs[hit_idx].obclass == CLASS_KEEN {
        let (xdir, ax) = (state.objs[idx].xdir, state.objs[idx].x);
        let px = state.objs[hit_idx].x;
        if (xdir == 1 && px > ax) || (xdir == -1 && px < ax) {
            kill_keen(ctx, state);
        }
        return;
    }
    c_lick_stun(ctx, state, idx, hit_idx);
}

/// `K4_MOD11.C:Func119C2` (@119C2) — Lick ground react.
pub fn r_lick(assets: &Keen4Assets, state: &mut GameState, idx: usize) {
    if state.objs[idx].hitnorth != 0 {
        change_state(assets, state, idx, 0x3020);
    }
}

/// `K4_MOD11.C:Func119FC` (@119FC) — spawn Moving Platform (`dir = 0..3`).
pub fn spawn_moving_platform(
    assets: &Keen4Assets,
    state: &mut GameState,
    tx: i32,
    ty: i32,
    dir: i32,
) {
    let Some(idx) = get_new_obj(state) else {
        return;
    };
    {
        let ob = &mut state.objs[idx];
        ob.obclass = CLASS_PLATFORM;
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
    new_state(assets, state, idx, 0x316A);
}

/// `K4_MOD11.C:Func11A96` (@11A96) — Moving Platform patrol against `0x1F` info-plane markers.
pub fn t_platform_move(state: &mut GameState, idx: usize) {
    let (xdir, ydir, left, top, right, bottom, tleft, ttop, tright, tbottom) = {
        let ob = &state.objs[idx];
        (
            ob.xdir, ob.ydir, ob.left, ob.top, ob.right, ob.bottom, ob.tileleft, ob.tiletop,
            ob.tileright, ob.tilebottom,
        )
    };
    let tics = state.tics;
    state.clip_xmove = (xdir as i32) * 0x0C * tics;
    state.clip_ymove = (ydir as i32) * 0x0C * tics;

    if xdir == 1 {
        let t = (right as u16).wrapping_add(state.clip_xmove as u16);
        let tile = (t >> 8) as i32;
        if (tright as u16) != (tile as u16) && info_at(state, tile, ttop) == 0x1F {
            state.objs[idx].xdir = -1;
            state.clip_xmove -= (t & 0xFF) as i32;
        }
    } else if xdir == -1 {
        let t = (left as u16).wrapping_add(state.clip_xmove as u16);
        let tile = (t >> 8) as i32;
        if (tleft as u16) != (tile as u16) && info_at(state, tile, ttop) == 0x1F {
            state.objs[idx].xdir = 1;
            state.clip_xmove += 0x100 - (t & 0xFF) as i32;
        }
    } else if ydir == 1 {
        let t = (bottom as u16).wrapping_add(state.clip_ymove as u16);
        let tile = (t >> 8) as i32;
        if (tbottom as u16) != (tile as u16) && info_at(state, tleft, tile) == 0x1F {
            if info_at(state, tleft, tile - 2) == 0x1F {
                state.clip_ymove = 0;
                state.objs[idx].needtoredraw = 1;
            } else {
                state.objs[idx].ydir = -1;
                state.clip_ymove -= (t & 0xFF) as i32;
            }
        }
    } else if ydir == -1 {
        let t = (top as u16).wrapping_add(state.clip_ymove as u16);
        let tile = (t >> 8) as i32;
        if (ttop as u16) != (tile as u16) && info_at(state, tleft, tile) == 0x1F {
            if info_at(state, tleft, tile + 2) == 0x1F {
                state.clip_ymove = 0;
                state.objs[idx].needtoredraw = 1;
            } else {
                state.objs[idx].ydir = 1;
                state.clip_ymove += 0x100 - (t & 0xFF) as i32;
            }
        }
    }
}

/// `K4_MOD11.C:Func11CA8` (@11CA8) — Moving Platform rocket exhaust sprites (`0x1E5..0x1EA`).
pub fn r_platform_move(state: &mut GameState, idx: usize) {
    let blink = ((state.lasttimecount >> 2) & 1) as i16;
    let ob = &mut state.objs[idx];
    if ob.xdir == 1 {
        ob.extra_sprite = Some(ExtraSprite {
            x: ob.x - 0x10,
            y: ob.y + 0x30,
            shapenum: blink + 0x1E5,
            priority: 0,
        });
        ob.extra_sprite2 = None;
    } else if ob.xdir == -1 {
        ob.extra_sprite = None;
        ob.extra_sprite2 = Some(ExtraSprite {
            x: ob.x + 0x300,
            y: ob.y + 0x50,
            shapenum: blink + 0x1E5,
            priority: 1,
        });
    } else if ob.ydir == -1 {
        ob.extra_sprite = Some(ExtraSprite {
            x: ob.x + 0x20,
            y: ob.y + 0x90,
            shapenum: blink + 0x1E9,
            priority: 0,
        });
        ob.extra_sprite2 = Some(ExtraSprite {
            x: ob.x + 0x2E0,
            y: ob.y + 0x80,
            shapenum: blink + 0x1E7,
            priority: 0,
        });
    } else if ob.ydir == 1 {
        if blink != 0 {
            ob.extra_sprite = Some(ExtraSprite {
                x: ob.x + 0x20,
                y: ob.y + 0x90,
                shapenum: blink + 0x1E9,
                priority: 0,
            });
            ob.extra_sprite2 = Some(ExtraSprite {
                x: ob.x + 0x2E0,
                y: ob.y + 0x80,
                shapenum: blink + 0x1E7,
                priority: 0,
            });
        } else {
            ob.extra_sprite = None;
            ob.extra_sprite2 = None;
        }
    }
}

/// `K4_MOD11.C:Func11E4E` (@11E4E) — spawn Drop Platform (`home_y` stored in `temp1`).
pub fn spawn_drop_platform(assets: &Keen4Assets, state: &mut GameState, tx: i32, ty: i32) {
    let Some(idx) = get_new_obj(state) else {
        return;
    };
    {
        let ob = &mut state.objs[idx];
        ob.obclass = CLASS_PLATFORM;
        ob.active = ACTIVE_ALWAYS;
        ob.priority = 0;
        ob.x = tx << 8;
        ob.y = ty << 8;
        ob.temp1 = ob.y;
        ob.xdir = 0;
        ob.ydir = 1;
        ob.clipping = 0;
    }
    new_state(assets, state, idx, 0x3188);
}

/// `K4_MOD11.C:Func11EA1` (@11EA1) — Drop Platform wait/sink when Keen rides it.
pub fn t_drop_plat_wait(state: &mut GameState, idx: usize) {
    if state.riding_obj != Some(idx) {
        return;
    }
    let ymove = state.tics << 4;
    state.clip_ymove = ymove;
    let ob = &mut state.objs[idx];
    ob.yspeed = 0;
    if (ob.y as u16)
        .wrapping_add(ymove as u16)
        .wrapping_sub(ob.temp1 as u16)
        >= 0x80
    {
        ob.state = 0x31A6;
    }
}

/// `K4_MOD11.C:Func11ED4` (@11ED4) — Drop Platform falling under gravity.
pub fn t_drop_plat_fall(state: &mut GameState, idx: usize) {
    let ltc = state.lasttimecount;
    let tics = state.tics;
    do_gravity(&mut state.objs[idx], ltc, tics, &mut state.clip_ymove);
    if state.clip_ymove >= 0xF0 {
        state.clip_ymove = 0xF0;
    }
    let (t, tbottom, tleft, obottom) = {
        let ob = &state.objs[idx];
        (
            (ob.bottom as u16).wrapping_add(state.clip_ymove as u16),
            ob.tilebottom,
            ob.tileleft,
            ob.bottom,
        )
    };
    let tile = (t >> 8) as i32;
    if tbottom != tile && info_at(state, tleft, tile) == 0x1F {
        state.clip_ymove = 0xFF - (obottom & 0xFF);
        if state.riding_obj != Some(idx) {
            state.objs[idx].state = 0x31C4;
        }
    }
}

/// `K4_MOD11.C:Func11F4D` (@11F4D) — Drop Platform rising back to home `temp1`.
pub fn t_drop_plat_rise(state: &mut GameState, idx: usize) {
    if state.riding_obj == Some(idx) {
        let ob = &mut state.objs[idx];
        ob.yspeed = 0;
        ob.state = 0x31A6;
        return;
    }
    let (y, temp1) = {
        let ob = &mut state.objs[idx];
        if (ob.y as u16) > (ob.temp1 as u16) {
            return;
        }
        ob.state = 0x3188;
        (ob.y, ob.temp1)
    };
    state.clip_ymove = (temp1 as u16).wrapping_sub(y as u16) as i16 as i32;
}
