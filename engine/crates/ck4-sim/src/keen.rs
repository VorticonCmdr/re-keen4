use crate::obj::{
    get_new_obj, get_new_obj_or_dummy, quit_game, remove_obj, ACTIVE_ALWAYS, CLASS_BONUS_ITEM,
    CLASS_COUNCIL_MEMBER, CLASS_FOOT, CLASS_INERT, CLASS_KEEN, CLASS_MAD_MUSHROOM,
    CLASS_PLATFORM, CLASS_PRINCESS_LINDSEY,
};
use crate::physics::{
    accelerate_x, clip_to_sprite, clip_to_sprite_top, clip_to_walls, clip_to_walls_noclamp,
    do_gravity, do_tiny_gravity, do_weak_gravity, friction_x,
};
use crate::rng::next_rnd;
use crate::state_machine::{change_state, new_state};
use crate::tile_anim::{east_at, fg_at, info_at, intile_at, mem_to_map, north_at, set_info_at, south_at, west_at};
use crate::types::{
    DialogOutcome, DialogPage, DialogSpeaker, Difficulty, GameState, SimCtx,
};
use crate::worldmap::{spawn_shot, update_camera_center};
use ck4_formats::Keen4Assets;

/// Port of `K4_MOD04.C:Func9034` (`GivePoints`).
pub fn give_points(ctx: &mut SimCtx<'_>, state: &mut GameState, pts: u32) {
    state.score = (state.score as i32).wrapping_add(pts as i32) as u32;
    if state.is_demo {
        return;
    }
    if (state.score as i32) >= (state.next_extra_life as i32) {
        ctx.play_sfx(0x11);
        state.lives = (state.lives as i16).wrapping_add(1) as i32;
        state.next_extra_life = (state.next_extra_life as i32).wrapping_mul(2) as u32;
    }
}

/// Port of `K4_MOD07.C:F_BD7E` (`SpawnKeen`).
pub fn spawn_keen(assets: &Keen4Assets, state: &mut GameState, tilex: i32, tiley: i32, dir: i16) {
    let ob = &mut state.objs[0];
    ob.used = true;
    ob.obclass = CLASS_KEEN;
    ob.active = ACTIVE_ALWAYS;
    ob.priority = 1;
    ob.x = tilex << 8;
    ob.y = (tiley << 8) + (-241); // 0xFF0F signed (-241 global = -15.06 px, exact K4_MOD07:90!)
    ob.xdir = dir;
    ob.ydir = 1;
    ob.clipping = 1;
    new_state(assets, state, 0, 0x098c);
}

/// Port of `K4_MOD07.C:F_BDC2` (`CheckGrabPole`).
pub fn check_grab_pole(assets: &Keen4Assets, state: &mut GameState, idx: usize) -> bool {
    if state.lasttimecount < state.pole_cooldown_until {
        state.pole_cooldown_until = 0;
    } else if state.lasttimecount - state.pole_cooldown_until < 0x13 {
        return false;
    }

    let ob = &state.objs[idx];
    let ty = if state.ctrl.yaxis == -1 {
        (ob.top + 0x60) >> 8
    } else {
        ob.tilebottom + 1
    };
    let tx = ob.tilemidx;

    if (intile_at(assets, state, tx, ty) & 0x7f) == 1 {
        let yaxis = state.ctrl.yaxis as i32;
        let ob = &mut state.objs[idx];
        ob.x = ((ob.tilemidx - 1) << 8) + 0x80;
        ob.clipping = 0;
        ob.state = 0x0ef0;
        state.clip_xmove = 0;
        state.clip_ymove = yaxis * 32;
        return true;
    }
    false
}

/// Port of `K4_MOD07.C:F_BEA7` (`CheckEnterDoorOrSwitch`).
pub fn check_enter_door_or_switch(assets: &Keen4Assets, state: &mut GameState, idx: usize) -> bool {
    let ob = &state.objs[idx];
    let tx = ob.tilemidx;
    let ty = ob.tiletop;
    let tile = intile_at(assets, state, tx, ty);

    if tile == 5 || tile == 6 || tile == 0x0f {
        let target = (tx << 8) - 0x40;
        let ob = &mut state.objs[idx];
        if ob.x != target {
            ob.temp1 = target;
            ob.state = 0x0e3c;
        } else {
            ob.state = 0x0de2;
        }
        state.switch_used_hold = true;
        return true;
    }

    if tile == 2 || tile == 0x20 {
        let mut target = (tx << 8) + 0x60;
        let tile2 = intile_at(assets, state, tx - 1, ty);
        if tile2 == 2 || tile2 == 0x20 {
            target -= 0x100;
        }
        let ob = &mut state.objs[idx];
        if ob.x != target {
            ob.temp1 = target;
            ob.state = 0x0e3c;
        } else {
            state.invuln_timer = 0x6e;
            ob.state = 0x0e5a;
            ob.priority = 0;
        }
        state.switch_used_hold = true;
        return true;
    }
    false
}

/// Port of `K4_MOD07.C:F_BFD5` (`KeenStandThink`).
pub fn t_stand(ctx: &mut SimCtx<'_>, state: &mut GameState, idx: usize) {
    if state.ctrl.xaxis != 0 {
        state.objs[idx].state = 0x1094;
        t_walk(ctx, state, idx);
        let speed = ctx
            .assets
            .exe
            .state(state.objs[idx].state)
            .map(|s| s.xmove as i32)
            .unwrap_or(24);
        state.clip_xmove = state.objs[idx].xdir as i32 * speed * state.tics / 4;
        return;
    }

    if state.ctrl.button2_fire && !state.ctrl.fire_held {
        state.ctrl.fire_held = true;
        state.objs[idx].state = if state.ctrl.yaxis == -1 { 0x0da6 } else { 0x0d6a };
        return;
    }

    if state.ctrl.button0_jump && !state.ctrl.jump_held {
        state.ctrl.jump_held = true;
        ctx.play_sfx(2);
        let ob = &mut state.objs[idx];
        ob.xspeed = 0;
        ob.yspeed = -0x28;
        state.clip_ymove = 0;
        state.jump_time = 0x12;
        ob.state = 0x1166;
        return;
    }

    if state.ctrl.button1_pogo && !state.ctrl.pogo_held {
        state.ctrl.pogo_held = true;
        ctx.play_sfx(2);
        let ob = &mut state.objs[idx];
        ob.state = 0x110c;
        ob.xspeed = 0;
        ob.yspeed = -0x30;
        state.clip_ymove = 0;
        state.jump_time = 0x18;
        return;
    }

    match state.ctrl.yaxis {
        -1 => {
            if !check_grab_pole(ctx.assets, state, idx) {
                if state.switch_used_hold || !check_enter_door_or_switch(ctx.assets, state, idx) {
                    state.objs[idx].state = 0x0c02;
                }
            }
        }
        1 => {
            if !check_grab_pole(ctx.assets, state, idx) {
                state.objs[idx].state = 0x0c3e;
            }
        }
        _ => {}
    }
}

/// Port of `K4_MOD07.C:F_C105` (`KeenPauseThink`).
pub fn t_pause(ctx: &mut SimCtx<'_>, state: &mut GameState, idx: usize) {
    if state.ctrl.dir != 8 || state.ctrl.button0_jump || state.ctrl.button1_pogo || state.ctrl.button2_fire {
        let ob = &mut state.objs[idx];
        ob.temp1 = 0;
        ob.temp2 = 0;
        ob.state = 0x098c;
        t_stand(ctx, state, idx);
        return;
    }

    let ob = &mut state.objs[idx];
    if (ob.hitnorth & !7) != 0x18 {
        ob.temp1 += state.tics;
    }
    match ob.temp2 {
        0 => {
            if ob.temp1 > 200 {
                ob.temp2 += 1;
                ob.state = 0x09aa;
                ob.temp1 = 0;
            }
        }
        1 => {
            if ob.temp1 > 300 {
                ob.temp2 += 1;
                ob.temp1 = 0;
                if state.moon_state == 1 {
                    state.moon_state = 2;
                    ob.state = 0x0a7c;
                } else {
                    ob.state = 0x09c8;
                }
            }
        }
        2 => {
            if ob.temp1 > 700 {
                ob.temp2 += 1;
                ob.state = 0x0ad6;
                ob.temp1 = 0;
            }
        }
        _ => {}
    }
}

/// Port of `K4_MOD07.C:F_C1CC` (`KeenReadThink`).
pub fn t_read(state: &mut GameState, idx: usize) {
    if state.storedemo {
        state.playstate = 8;
    }
    if state.ctrl.dir != 8 || state.ctrl.button0_jump || state.ctrl.button1_pogo {
        let ob = &mut state.objs[idx];
        ob.temp1 = 0;
        ob.temp2 = 0;
        ob.state = 0x0ba8;
    }
}

/// Port of `K4_MOD07.C:F_C20A` (`KeenLookUpThink`).
pub fn t_lookup(ctx: &mut SimCtx<'_>, state: &mut GameState, idx: usize) {
    if state.ctrl.yaxis == -1
        && state.ctrl.xaxis == 0
        && (!state.ctrl.button0_jump || state.ctrl.jump_held)
        && (!state.ctrl.button1_pogo || state.ctrl.pogo_held)
        && !state.ctrl.button2_fire
    {
        return;
    }
    state.objs[idx].state = 0x098c;
    t_stand(ctx, state, idx);
}

/// Port of `K4_MOD07.C:F_C252` (`KeenLookDownThink` + drop-through one-way platform).
pub fn t_lookdown(ctx: &mut SimCtx<'_>, state: &mut GameState, idx: usize) {
    if state.ctrl.button0_jump && !state.ctrl.jump_held && (state.objs[idx].hitnorth & 7) == 1 {
        state.ctrl.jump_held = true;
        let ob = &state.objs[idx];
        let row = ob.tilebottom;
        let tx = ob.tilemidx;
        let blocked = west_at(ctx.assets, state, tx, row) != 0
            || east_at(ctx.assets, state, tx, row) != 0
            || south_at(ctx.assets, state, tx, row) != 0
            || west_at(ctx.assets, state, tx, row + 1) != 0
            || east_at(ctx.assets, state, tx, row + 1) != 0
            || south_at(ctx.assets, state, tx, row + 1) != 0;
        if blocked {
            return;
        }
        let mut v = (state.tics.max(4)) << 4;
        if let Some(ridx) = state.riding_obj {
            v += state.objs[ridx].ymove;
        }
        state.riding_obj = None;
        state.clip_xmove = 0;
        state.clip_ymove = 0;
        let ob = &mut state.objs[idx];
        ob.bottom += v;
        ob.y += v;
        ob.state = 0x11a2;
        ob.xspeed = 0;
        ob.yspeed = 0;
        ctx.play_sfx(0x14);
        return;
    }

    if state.ctrl.yaxis == 1
        && state.ctrl.xaxis == 0
        && (!state.ctrl.button0_jump || state.ctrl.jump_held)
        && (!state.ctrl.button1_pogo || state.ctrl.pogo_held)
    {
        return;
    }
    state.objs[idx].state = 0x0c98;
}

/// Port of `K4_MOD07.C:F_C39C` (`KeenWalkThink`).
pub fn t_walk(ctx: &mut SimCtx<'_>, state: &mut GameState, idx: usize) {
    if state.ctrl.xaxis == 0 {
        state.objs[idx].state = 0x098c;
        t_stand(ctx, state, idx);
        return;
    }

    state.objs[idx].xdir = state.ctrl.xaxis;

    match state.ctrl.yaxis {
        -1 => {
            if check_grab_pole(ctx.assets, state, idx)
                || state.switch_used_hold
                || check_enter_door_or_switch(ctx.assets, state, idx)
            {
                return;
            }
        }
        1 => {
            if check_grab_pole(ctx.assets, state, idx) {
                return;
            }
        }
        _ => {}
    }

    if state.ctrl.button2_fire && !state.ctrl.fire_held {
        state.ctrl.fire_held = true;
        state.objs[idx].state = if state.ctrl.yaxis == -1 { 0x0da6 } else { 0x0d6a };
        return;
    }

    if state.ctrl.button0_jump && !state.ctrl.jump_held {
        state.ctrl.jump_held = true;
        ctx.play_sfx(2);
        let ob = &mut state.objs[idx];
        ob.xspeed = ob.xdir as i32 * 16;
        ob.yspeed = -0x28;
        state.clip_xmove = 0;
        state.clip_ymove = 0;
        state.jump_time = 0x12;
        ob.state = 0x1166;
    }

    if state.ctrl.button1_pogo && !state.ctrl.pogo_held {
        state.ctrl.pogo_held = true;
        state.objs[idx].state = 0x110c;
        ctx.play_sfx(2);
        let ob = &mut state.objs[idx];
        ob.xspeed = ob.xdir as i32 * 16;
        ob.yspeed = -0x30;
        state.clip_xmove = 0;
        state.jump_time = 0x18;
        return;
    }

    let slope_idx = (state.objs[idx].hitnorth & 7).clamp(0, 7) as usize;
    let delta = ctx.assets.exe.slope_walk_speed[slope_idx] as i32 * state.tics;
    state.clip_xmove += delta;

    let ob = &mut state.objs[idx];
    if (ob.state == 0x1094 || ob.state == 0x10d0) && ob.temp3 == 0 {
        let sfx = if ob.state == 0x1094 { 0 } else { 1 };
        ctx.play_sfx(sfx);
        ob.temp3 = 1;
    } else if ob.state == 0x10b2 || ob.state == 0x10ee {
        ob.temp3 = 0;
    }
}

/// Port of `K4_MOD07.C:F_C548` (`KeenAlignThink`).
pub fn t_align(ctx: &SimCtx<'_>, state: &mut GameState, idx: usize) {
    let tics = state.tics;
    let dx = state.objs[idx].temp1 - state.objs[idx].x;
    if dx < 0 {
        state.clip_xmove -= tics << 4;
        if state.clip_xmove > dx {
            return;
        }
    } else if dx > 0 {
        state.clip_xmove += tics << 4;
        if state.clip_xmove < dx {
            return;
        }
    }
    state.clip_xmove = dx;
    state.objs[idx].temp1 = 0;
    if !check_enter_door_or_switch(ctx.assets, state, idx) {
        state.objs[idx].state = 0x098c;
    }
}

/// Port of `K4_MOD07.C:F_C5B2` (`KeenEnterDoor` teleport).
pub fn t_enter_door(ctx: &SimCtx<'_>, state: &mut GameState, idx: usize) {
    let ob = &state.objs[idx];
    let tile = info_at(state, ob.tileleft, ob.tilebottom);
    let dest_x = ((tile >> 8) as i32) << 8;
    let dest_y = (((tile & 0xff) as i32) << 8) - 0x100 + 0xf;
    let next_st = ctx
        .assets
        .exe
        .state(ob.state)
        .map(|s| s.next_state)
        .unwrap_or(0x098c);

    let ob = &mut state.objs[idx];
    ob.x = dest_x;
    ob.y = dest_y;
    ob.priority = 1;
    ob.clipping = 0;
    change_state(ctx.assets, state, idx, next_st);
    state.objs[idx].clipping = 1;
    update_camera_center(ctx.assets, state, idx);
}

/// Port of `K4_MOD07.C:F_C629` (`KeenSwitch` bridge toggle & platform blocker XOR 0x1F).
pub fn t_switch(ctx: &mut SimCtx<'_>, state: &mut GameState, idx: usize) {
    let ob = &state.objs[idx];
    let tx = ob.tilemidx;
    let ty = ob.tiletop;
    let tile = fg_at(state, tx, ty);
    let delta = ctx.assets.maps.tile_info.fg_anim.get(tile).copied().unwrap_or(0) as i32;
    let next_tile = (tile as i32 + delta).max(0) as u16;
    let info = info_at(state, tx, ty);
    let hi = ((info >> 8) & 0xff) as i32;
    let lo = (info & 0xff) as i32;
    let intile = intile_at(ctx.assets, state, tx, ty);

    mem_to_map(ctx.assets, state, 1, tx, ty, 1, 1, &[next_tile]);
    ctx.play_sfx(0x15);

    if intile == 0x0f {
        for row in lo..(lo + 2) {
            let start_col = hi - i32::from(row != lo);
            for col in start_col..(state.map_width as i32) {
                let t2 = fg_at(state, col, row);
                let c = ctx.assets.maps.tile_info.fg_anim.get(t2).copied().unwrap_or(0) as i32;
                if c == 0 {
                    break;
                }
                let updated = (t2 as i32 + c).max(0) as u16;
                mem_to_map(ctx.assets, state, 1, col, row, 1, 1, &[updated]);
            }
        }
    } else {
        let cur = info_at(state, hi, lo);
        set_info_at(state, hi, lo, cur ^ 0x1f);
    }
}

/// Port of `K4_MOD07.C:F_C7A4` (`KeenPlaceGem` spawns door-opener `0x17EC`).
pub fn t_place_gem(ctx: &mut SimCtx<'_>, state: &mut GameState, idx: usize) {
    let ob = &state.objs[idx];
    let tx = ob.tilemidx;
    let ty = ob.tilebottom;
    let new_tile = (fg_at(state, tx, ty) + 0x12) as u16;
    let info = info_at(state, tx, ty);
    let door_x = ((info >> 8) & 0xff) as i32;
    let door_y = (info & 0xff) as i32;

    mem_to_map(ctx.assets, state, 1, tx, ty, 1, 1, &[new_tile]);
    ctx.play_sfx(0x12);

    let Some(didx) = get_new_obj(state) else {
        return;
    };
    if door_x < 2
        || door_x > state.map_width as i32
        || door_y < 2
        || door_y > state.map_height as i32
    {
        quit_game(state, "Keyholder points to a bad spot!");
        return;
    }

    let val = fg_at(state, door_x, door_y);
    let mut rows = 1i32;
    while door_y + rows < state.map_height as i32 && fg_at(state, door_x, door_y + rows) == val {
        rows += 1;
    }

    let d = &mut state.objs[didx];
    d.x = door_x;
    d.y = door_y;
    d.temp1 = rows;
    d.active = ACTIVE_ALWAYS;
    d.clipping = 0;
    d.obclass = CLASS_INERT;
    new_state(ctx.assets, state, didx, 0x17ec);
}

/// Port of `K4_MOD07.C:F_C8CB` (`KeenAirThink`).
pub fn t_air(ctx: &mut SimCtx<'_>, state: &mut GameState, idx: usize) {
    if ctx.cheats.jump_cheat && state.ctrl.button0_jump {
        state.objs[idx].yspeed = -0x28;
        state.jump_time = 0x12;
        state.ctrl.jump_held = true;
    }

    if state.jump_time != 0 {
        let tics = state.tics;
        let ob = &mut state.objs[idx];
        if state.jump_time <= tics {
            state.clip_ymove = ob.yspeed * state.jump_time;
            state.jump_time = 0;
        } else {
            state.clip_ymove = ob.yspeed * tics;
            if !ctx.cheats.jump_cheat {
                state.jump_time -= tics;
            }
        }
        if !state.ctrl.button0_jump {
            state.jump_time = 0;
        }
        if state.jump_time == 0 {
            if let Some(nxt) = ctx.assets.exe.state(ob.state).map(|s| s.next_state) {
                if nxt != 0 {
                    ob.state = nxt;
                }
            }
        }
    } else {
        let ltc = state.lasttimecount;
        let tics = state.tics;
        let ob = &mut state.objs[idx];
        if state.difficulty == Difficulty::Easy {
            do_weak_gravity(ob, ltc, tics, &mut state.clip_ymove);
        } else {
            do_gravity(ob, ltc, tics, &mut state.clip_ymove);
        }
        if ob.yspeed > 0 && ob.state != 0x11a2 && ob.state != 0x11c0 {
            if let Some(nxt) = ctx.assets.exe.state(ob.state).map(|s| s.next_state) {
                if nxt != 0 {
                    ob.state = nxt;
                }
            }
        }
    }

    let ltc = state.lasttimecount;
    let tics = state.tics;
    if state.ctrl.xaxis != 0 {
        let ob = &mut state.objs[idx];
        ob.xdir = state.ctrl.xaxis;
        accelerate_x(ob, state.ctrl.xaxis as i32 * 2, 0x18, ltc, tics, &mut state.clip_xmove);
    } else {
        friction_x(&mut state.objs[idx], ltc, tics, &mut state.clip_xmove);
    }

    if state.objs[idx].hitsouth == 0x11 {
        state.objs[idx].xspeed = 0;
        state.clip_xmove = 0;
    }

    if state.ctrl.button2_fire && !state.ctrl.fire_held {
        state.ctrl.fire_held = true;
        state.objs[idx].state = match state.ctrl.yaxis {
            -1 => 0x1238,
            0 => 0x11de,
            _ => 0x1292,
        };
        return;
    }

    if state.ctrl.button1_pogo && !state.ctrl.pogo_held {
        state.ctrl.pogo_held = true;
        state.objs[idx].state = 0x112a;
        state.jump_time = 0;
        return;
    }

    // QoL assist: optional coyote jump or jump buffer if enabled and not in demo
    if !state.is_demo && ctx.assist.coyote_time {
        if state.coyote_timer > 0 && state.ctrl.button0_jump && !state.ctrl.jump_held {
            state.coyote_timer = 0;
            state.ctrl.jump_held = true;
            ctx.play_sfx(2);
            state.objs[idx].yspeed = -0x28;
            state.jump_time = 0x12;
            state.objs[idx].state = 0x1166;
            return;
        }
        state.coyote_timer = state.coyote_timer.saturating_sub(state.tics as u8);
    } else {
        state.coyote_timer = 0;
    }
    if !state.is_demo && ctx.assist.jump_buffer {
        if state.ctrl.button0_jump && !state.ctrl.jump_held {
            state.jump_buffer = 6;
        } else {
            state.jump_buffer = state.jump_buffer.saturating_sub(state.tics as u8);
        }
    } else {
        state.jump_buffer = 0;
    }

    if state.ctrl.yaxis == -1 {
        check_grab_pole(ctx.assets, state, idx);
    }
}

/// Port of `K4_MOD07.C:F_CA39` (`KeenPogoBounce`).
pub fn t_pogo_bounce(ctx: &mut SimCtx<'_>, state: &mut GameState, idx: usize) {
    state.objs[idx].yspeed = -0x30;
    state.clip_ymove = state.objs[idx].yspeed * 6;
    state.jump_time = 0x18;
    ctx.play_sfx(7);
}

/// Port of `K4_MOD07.C:F_CA65` (`KeenPogoThink`).
pub fn t_pogo(ctx: &mut SimCtx<'_>, state: &mut GameState, idx: usize) {
    let ltc = state.lasttimecount;
    let tics = state.tics;

    if state.jump_time != 0 {
        let ob = &mut state.objs[idx];
        if state.ctrl.button0_jump || state.jump_time <= 9 {
            do_tiny_gravity(ob, ltc, tics, &mut state.clip_ymove);
        } else {
            do_gravity(ob, ltc, tics, &mut state.clip_ymove);
        }
        if state.jump_time <= tics {
            state.jump_time = 0;
        } else {
            state.jump_time -= tics;
        }
        if state.jump_time == 0 {
            if let Some(nxt) = ctx.assets.exe.state(ob.state).map(|s| s.next_state) {
                if nxt != 0 {
                    ob.state = nxt;
                }
            }
        }
    } else {
        let ob = &mut state.objs[idx];
        if state.difficulty == Difficulty::Easy {
            do_weak_gravity(ob, ltc, tics, &mut state.clip_ymove);
        } else {
            do_gravity(ob, ltc, tics, &mut state.clip_ymove);
        }
    }

    if state.ctrl.xaxis != 0 {
        let ob = &mut state.objs[idx];
        if ob.xspeed == 0 {
            ob.xdir = state.ctrl.xaxis;
        }
        accelerate_x(ob, state.ctrl.xaxis as i32, 0x18, ltc, tics, &mut state.clip_xmove);
    } else {
        let ob = &mut state.objs[idx];
        state.clip_xmove += ob.xspeed * tics;
        if ob.xspeed > 0 {
            ob.xdir = 1;
        } else if ob.xspeed < 0 {
            ob.xdir = -1;
        }
    }

    if state.objs[idx].hitsouth == 0x11 {
        state.objs[idx].xspeed = 0;
        state.clip_xmove = 0;
    }

    if state.ctrl.button2_fire && !state.ctrl.fire_held {
        state.ctrl.fire_held = true;
        state.objs[idx].state = match state.ctrl.yaxis {
            -1 => 0x1238,
            0 => 0x11de,
            _ => 0x1292,
        };
        return;
    }

    if state.ctrl.button1_pogo && !state.ctrl.pogo_held {
        state.ctrl.pogo_held = true;
        state.objs[idx].state = 0x11a2;
    }
}

/// Port of `K4_MOD07.C:F_CB9D` (`KeenPoleThink` — common jump/shoot off pole).
fn handle_pole_jump_shoot(ctx: &mut SimCtx<'_>, state: &mut GameState, idx: usize) {
    if state.ctrl.xaxis != 0 {
        state.objs[idx].xdir = state.ctrl.xaxis;
    }
    if state.ctrl.button2_fire && !state.ctrl.fire_held {
        state.ctrl.fire_held = true;
        state.objs[idx].state = match state.ctrl.yaxis {
            -1 => 0x101c,
            0 => 0x0fe0,
            _ => 0x1058,
        };
    }
    if state.ctrl.button0_jump && !state.ctrl.jump_held {
        state.ctrl.jump_held = true;
        ctx.play_sfx(2);
        let xvel_idx = (state.ctrl.xaxis + 1).clamp(0, 2) as usize;
        let xv = ctx.assets.exe.pole_xvel[xvel_idx] as i32;
        let ob = &mut state.objs[idx];
        ob.xspeed = xv;
        ob.yspeed = -0x14;
        ob.clipping = 1;
        state.jump_time = 10;
        ob.state = 0x1166;
        ob.ydir = 1;
        state.pole_cooldown_until = state.lasttimecount;
    }
}

/// Port of `K4_MOD07.C:F_CC43` (`KeenPoleSitThink`).
pub fn t_pole_sit(ctx: &mut SimCtx<'_>, state: &mut GameState, idx: usize) {
    match state.ctrl.yaxis {
        -1 => {
            state.objs[idx].state = 0x0f0e;
            state.objs[idx].ydir = -1;
            return;
        }
        1 => {
            state.objs[idx].state = 0x0f68;
            state.objs[idx].ydir = 1;
            t_pole_down(ctx, state, idx);
            return;
        }
        _ => {}
    }
    if state.ctrl.xaxis != 0 {
        let ob = &state.objs[idx];
        if north_at(ctx.assets, state, ob.tilemidx, ob.tilebottom + 1) != 0 {
            let ob = &mut state.objs[idx];
            ob.xspeed = 0;
            ob.yspeed = 0;
            ob.clipping = 1;
            state.jump_time = 0;
            ob.state = 0x11a2;
            ob.ydir = 1;
            ctx.play_sfx(0x14);
            return;
        }
    }
    handle_pole_jump_shoot(ctx, state, idx);
}

/// Port of `K4_MOD07.C:F_CCF9` (`KeenPoleUpThink`).
pub fn t_pole_up(ctx: &mut SimCtx<'_>, state: &mut GameState, idx: usize) {
    let ob = &state.objs[idx];
    if (intile_at(ctx.assets, state, ob.tilemidx, ob.tiletop) & 0x7f) != 1 {
        state.clip_ymove = 0;
        state.objs[idx].state = 0x0ef0;
        handle_pole_jump_shoot(ctx, state, idx);
        return;
    }
    match state.ctrl.yaxis {
        0 => {
            state.objs[idx].state = 0x0ef0;
            state.objs[idx].ydir = 0;
        }
        1 => {
            state.objs[idx].state = 0x0f68;
            state.objs[idx].ydir = 1;
            t_pole_down(ctx, state, idx);
        }
        _ => {}
    }
    handle_pole_jump_shoot(ctx, state, idx);
}

/// Port of `K4_MOD07.C:F_CD8C` (`KeenPoleDownThink`).
pub fn t_pole_down(ctx: &mut SimCtx<'_>, state: &mut GameState, idx: usize) {
    let ob = &state.objs[idx];
    let row = (ob.bottom - 0x40) >> 8;
    if (intile_at(ctx.assets, state, ob.tilemidx, row) & 0x7f) != 1 {
        ctx.play_sfx(0x14);
        let xvel_idx = (state.ctrl.xaxis + 1).clamp(0, 2) as usize;
        let xv = ctx.assets.exe.pole_xvel[xvel_idx] as i32;
        let ob = &mut state.objs[idx];
        ob.state = 0x11a2;
        state.jump_time = 0;
        ob.xspeed = xv;
        ob.yspeed = 0;
        ob.clipping = 1;
        ob.tilebottom -= 1;
        return;
    }
    match state.ctrl.yaxis {
        -1 => {
            state.objs[idx].state = 0x0f0e;
            state.objs[idx].ydir = -1;
        }
        0 => {
            state.objs[idx].state = 0x0ef0;
            state.objs[idx].ydir = 0;
        }
        _ => {}
    }
    handle_pole_jump_shoot(ctx, state, idx);
}

/// Port of `K4_MOD07.C:F_CE50` (`KeenHangThink`).
pub fn t_ledge_hang(
    assets: &Keen4Assets,
    state: &mut GameState,
    idx: usize,
) {
    if state.ctrl.yaxis == -1 || state.objs[idx].xdir == state.ctrl.xaxis {
        let (col, row_above, xdir) = {
            let ob = &mut state.objs[idx];
            ob.state = 0x1328;
            let col = if ob.xdir == 1 { ob.tileright } else { ob.tileleft };
            (col, ob.tiletop - 1, ob.xdir)
        };
        state.clip_ymove = if xdir == 1 { -256 } else { -128 };
        if (intile_at(assets, state, col, row_above) & 0x80) == 0 {
            state.objs[idx].priority = 3;
        }
    } else if state.ctrl.yaxis == 1 || (state.ctrl.xaxis != 0 && state.objs[idx].xdir != state.ctrl.xaxis) {
        let ob = &mut state.objs[idx];
        ob.state = 0x11a2;
        ob.clipping = 1;
    }
}

/// Port of `K4_MOD07.C:F_CF05` (`KeenShoot`).
pub fn t_shoot(ctx: &mut SimCtx<'_>, state: &mut GameState, idx: usize) {
    let ob = &state.objs[idx];
    let st = ob.state;
    let x = ob.x;
    let y = ob.y;
    let dir = ob.xdir;

    match st {
        0x0d6a => {
            if dir == 1 {
                spawn_shot(ctx, state, x + 0x100, y + 0x40, 2);
            } else {
                spawn_shot(ctx, state, x - 0x80, y + 0x40, 6);
            }
        }
        0x11fc => {
            if dir == 1 {
                spawn_shot(ctx, state, x + 0x100, y + 0x20, 2);
            } else {
                spawn_shot(ctx, state, x, y + 0x20, 6);
            }
        }
        0x12b0 => spawn_shot(ctx, state, x + 0x80, y + 0x120, 4),
        0x1256 | 0x0da6 => spawn_shot(ctx, state, x + 0x50, y - 0xa0, 0),
        0x0fe0 => {
            if dir == 1 {
                spawn_shot(ctx, state, x + 0x100, y + 0x40, 2);
            } else {
                spawn_shot(ctx, state, x - 0x80, y + 0x40, 6);
            }
        }
        0x101c => {
            if dir == 1 {
                spawn_shot(ctx, state, x + 0x60, y + 0x40, 0);
            } else {
                spawn_shot(ctx, state, x + 0xc0, y + 0x40, 0);
            }
        }
        0x1058 => {
            if dir == 1 {
                spawn_shot(ctx, state, x + 0x60, y + 0x180, 4);
            } else {
                spawn_shot(ctx, state, x + 0xc0, y + 0x180, 4);
            }
        }
        _ => {}
    }
}

/// Port of `K4_MOD07.C:F_D129` (`KeenDieThink`).
pub fn t_die(_ctx: &mut SimCtx<'_>, state: &mut GameState, idx: usize) {
    let ltc = state.lasttimecount;
    let tics = state.tics;
    let ob = &mut state.objs[idx];
    do_weak_gravity(ob, ltc, tics, &mut state.clip_ymove);
    state.clip_xmove = ob.xspeed * tics;
    if !crate::physics::on_screen(state, &state.objs[idx]) {
        state.playstate = 1;
    }
}

/// Port of `K4_MOD07.C:F_D159` (`KillKeen`).
pub fn kill_keen(ctx: &mut SimCtx<'_>, state: &mut GameState) {
    if state.invuln_timer != 0 || ctx.cheats.god_mode || state.objs[0].state == 0x0cd4 {
        return;
    }
    state.moon_state = 0;
    state.invuln_timer = 0x1e;
    state.scroll_lock = true;
    state.objs[0].clipping = 0;
    state.objs[0].priority = 3;

    let r = next_rnd(ctx.assets, &mut state.rnd_index);
    let death_st = if state.current_map == 0x11 {
        if r < 0x80 { 0x0d2e } else { 0x0d4c }
    } else if r < 0x80 {
        0x0cf2
    } else {
        0x0d10
    };
    change_state(ctx.assets, state, 0, death_st);
    ctx.play_sfx(0x17);
    state.objs[0].yspeed = -40;
    state.objs[0].xspeed = 0x10;
}

/// Collects a bonus item (`type 0..=11`) cleanly (shared between `c_keen` and `get_bonus_tile`).
pub fn award_bonus_type(ctx: &mut SimCtx<'_>, state: &mut GameState, t: usize) {
    let sfx = ctx.assets.exe.bonus_sfx.get(t).copied().unwrap_or(8) as usize;
    let pts = ctx.assets.exe.bonus_pts.get(t).copied().unwrap_or(0).max(0) as u32;
    ctx.play_sfx(sfx);
    give_points(ctx, state, pts);
    if t < 4 {
        state.gems[t] = state.gems[t].saturating_add(1);
    } else if t == 10 {
        state.lives = state.lives.saturating_add(1);
    } else if t == 11 {
        let diff_idx = (state.difficulty as usize).min(3);
        let add_ammo = ctx.assets.exe.ammo_per_diff[diff_idx] as i32;
        state.ammo += add_ammo;
    }
}

/// Port of `K4_MOD07.C:F_D219` (`KeenContact`).
pub fn c_keen(ctx: &mut SimCtx<'_>, state: &mut GameState, idx: usize, hit_idx: usize) {
    let hit_class = state.objs[hit_idx].obclass;
    match hit_class {
        CLASS_BONUS_ITEM => {
            let raw_t = state.objs[hit_idx].temp1;
            if (0..=11).contains(&raw_t) {
                let t = raw_t as usize;
                let spr = ctx.assets.exe.bonus_popup_spr[t];
                award_bonus_type(ctx, state, t);
                let h = &mut state.objs[hit_idx];
                h.obclass = CLASS_INERT;
                h.priority = 3;
                h.shapenum = spr;
                change_state(ctx.assets, state, hit_idx, 0x1f28);
            }
        }
        CLASS_COUNCIL_MEMBER => {
            if state.objs[idx].hitnorth == 0 {
                return;
            }
            if state.current_map == 0x0e {
                // Pyramid of the Forbidden: Janitor dialog!
                state.pending_dialog = Some((
                    vec![
                        DialogPage {
                            speaker: DialogSpeaker::CouncilElder,
                            header: None,
                            body: ctx.assets.exe.janitor_pages[0].clone(),
                            extra_pic: None,
                            wait_tics: 60,
                        },
                        DialogPage {
                            speaker: DialogSpeaker::CouncilElder,
                            header: None,
                            body: ctx.assets.exe.janitor_pages[1].clone(),
                            extra_pic: None,
                            wait_tics: 60,
                        },
                        DialogPage {
                            speaker: DialogSpeaker::KeenNormal,
                            header: None,
                            body: ctx.assets.exe.janitor_pages[2].clone(),
                            extra_pic: None,
                            wait_tics: 60,
                        },
                        DialogPage {
                            speaker: DialogSpeaker::CouncilElder,
                            header: None,
                            body: ctx.assets.exe.janitor_pages[3].clone(),
                            extra_pic: None,
                            wait_tics: 60,
                        },
                        DialogPage {
                            speaker: DialogSpeaker::KeenShocked,
                            header: None,
                            body: String::new(),
                            extra_pic: None,
                            wait_tics: 30,
                        },
                    ],
                    DialogOutcome::ResumeLevel,
                    Some(5),
                ));
                remove_obj(state, hit_idx);
            } else {
                ctx.play_sfx(0x1f);
                state.playstate = 3;
            }
        }
        crate::obj::CLASS_STUNNED => {
            if state.objs[hit_idx].temp4 == 0x0f && state.riding_obj.is_none() {
                clip_to_sprite_top(ctx.assets, state, idx, hit_idx);
            }
        }
        CLASS_PLATFORM => {
            if state.riding_obj.is_none() {
                clip_to_sprite_top(ctx.assets, state, idx, hit_idx);
            }
        }
        crate::obj::CLASS_BOUNDER => {
            clip_to_sprite(ctx.assets, state, idx, hit_idx, false);
        }
        CLASS_PRINCESS_LINDSEY => {
            let pages = if state.current_map == 7 {
                vec![
                    DialogPage {
                        speaker: DialogSpeaker::PrincessLindsey,
                        header: Some(ctx.assets.exe.lindsey_header.clone()),
                        body: ctx.assets.exe.lindsey_lines[0].clone(),
                        extra_pic: None,
                        wait_tics: 60,
                    },
                    DialogPage {
                        speaker: DialogSpeaker::KeenNormal,
                        header: None,
                        body: ctx.assets.exe.lindsey_lines[2].clone(),
                        extra_pic: None,
                        wait_tics: 30,
                    },
                    DialogPage {
                        speaker: DialogSpeaker::KeenThumbsUp,
                        header: None,
                        body: ctx.assets.exe.lindsey_lines[2].clone(),
                        extra_pic: None,
                        wait_tics: 30,
                    },
                ]
            } else {
                vec![
                    DialogPage {
                        speaker: DialogSpeaker::PrincessLindsey,
                        header: Some(ctx.assets.exe.lindsey_header.clone()),
                        body: ctx.assets.exe.lindsey_lines[1].clone(),
                        extra_pic: None,
                        wait_tics: 60,
                    },
                    DialogPage {
                        speaker: DialogSpeaker::KeenNormal,
                        header: None,
                        body: ctx.assets.exe.lindsey_lines[3].clone(),
                        extra_pic: None,
                        wait_tics: 30,
                    },
                    DialogPage {
                        speaker: DialogSpeaker::KeenThumbsUp,
                        header: None,
                        body: ctx.assets.exe.lindsey_lines[3].clone(),
                        extra_pic: None,
                        wait_tics: 30,
                    },
                ]
            };
            ctx.play_sfx(0x2d);
            state.pending_dialog = Some((pages, DialogOutcome::ResumeLevel, None));
            remove_obj(state, hit_idx);
        }
        CLASS_FOOT => {
            state.playstate = 7;
        }
        _ => {}
    }
}

/// Port of `K4_MOD07.C:F_D3A2` (`KeenPoleContact`).
pub fn c_keen_pole(ctx: &mut SimCtx<'_>, state: &mut GameState, idx: usize, hit_idx: usize) {
    match state.objs[hit_idx].obclass {
        CLASS_PLATFORM => {
            state.objs[idx].clipping = 1;
            change_state(ctx.assets, state, idx, 0x11a2);
            state.jump_time = 0;
            state.objs[idx].xspeed = 0;
            state.objs[idx].yspeed = 0;
            clip_to_sprite_top(ctx.assets, state, idx, hit_idx);
        }
        CLASS_MAD_MUSHROOM | crate::obj::CLASS_ARACHNUT | crate::obj::CLASS_BERKELOID => {
            kill_keen(ctx, state);
        }
        crate::obj::CLASS_BOUNDER => {
            state.objs[idx].priority = 1;
            state.objs[idx].clipping = 1;
            change_state(ctx.assets, state, idx, 0x11a2);
            state.jump_time = 0;
            state.objs[idx].xspeed = 0;
            state.objs[idx].yspeed = 0;
            clip_to_sprite(ctx.assets, state, idx, hit_idx, false);
        }
        _ => {}
    }
}

/// Port of `K4_MOD07.C:F_D43D` (`MoveWithPlatform`).
pub fn move_with_platform(ctx: &mut SimCtx<'_>, state: &mut GameState, idx: usize) {
    let Some(ridx) = state.riding_obj else {
        return;
    };
    if !state.objs.get(ridx).map_or(false, |o| o.used) {
        state.riding_obj = None;
        return;
    }
    let left_k = state.objs[idx].left;
    let right_k = state.objs[idx].right;
    let left_p = state.objs[ridx].left;
    let right_p = state.objs[ridx].right;
    if right_k < left_p || left_k > right_p {
        state.riding_obj = None;
        return;
    }
    if state.objs[idx].ymove < 0 {
        state.riding_obj = None;
        let plat_ymove = state.objs[ridx].ymove;
        if plat_ymove < 0 {
            state.clip_xmove = 0;
            state.clip_ymove = plat_ymove;
            clip_to_walls_noclamp(ctx.assets, state, idx);
        }
        return;
    }

    let plat_xmove = state.objs[ridx].xmove;
    let plat_top = state.objs[ridx].top;
    let plat_x = state.objs[ridx].x;
    let keen_bottom = state.objs[idx].bottom;

    state.clip_xmove = plat_xmove;
    state.clip_ymove = plat_top - keen_bottom - 0x10;
    clip_to_walls_noclamp(ctx.assets, state, idx);

    let ob = &mut state.objs[idx];
    if state.nopanflag {
        ob.x = (ob.x & !0x7f) | (plat_x & 0x7f);
    } else {
        ob.x |= plat_x & 0x1f;
    }
    if ob.hitsouth != 0 {
        state.riding_obj = None;
        return;
    }
    ob.hitnorth = 0x19;
}

/// Port of `K4_MOD07.C:F_D4E5` (`GetBonusTile`).
fn get_bonus_tile(ctx: &mut SimCtx<'_>, state: &mut GameState, tx: i32, ty: i32, t: usize) {
    mem_to_map(ctx.assets, state, 1, tx, ty, 1, 1, &[0]);
    award_bonus_type(ctx, state, t);
    let spr = ctx.assets.exe.bonus_popup_spr.get(t).copied().unwrap_or(219);
    if let Some(pidx) = get_new_obj_or_dummy(state) {
        let p = &mut state.objs[pidx];
        p.obclass = CLASS_INERT;
        p.priority = 3;
        p.x = tx << 8;
        p.y = ty << 8;
        p.ydir = -1;
        p.temp2 = spr as i32;
        p.shapenum = spr;
        new_state(ctx.assets, state, pidx, 0x1f28);
        state.objs[pidx].clipping = 0;
    } else {
        state.clip_xmove = 0;
        state.clip_ymove = 0;
    }
}

/// Port of `K4_MOD07.C:F_D5AF` (`GetDrop` — Vitalin drop INTILE 4).
fn get_drop(ctx: &mut SimCtx<'_>, state: &mut GameState, tx: i32, ty: i32) {
    mem_to_map(ctx.assets, state, 1, tx, ty, 1, 1, &[0]);
    ctx.play_sfx(10);
    // Drop splash animation (0x1F46)
    crate::actors_mod10::spawn_drop_splash(ctx.assets, state, tx, ty);
    state.drops += 1;
    if state.drops == 100 {
        state.drops = 0;
        ctx.play_sfx(0x11);
        state.lives += 1;
        if let Some(pidx) = get_new_obj_or_dummy(state) {
            let p = &mut state.objs[pidx];
            p.obclass = CLASS_INERT;
            p.priority = 3;
            p.x = tx << 8;
            p.y = (ty - 1) << 8;
            p.ydir = -1;
            p.temp2 = 0xda;
            p.shapenum = 0xda;
            new_state(ctx.assets, state, pidx, 0x1f28);
            state.objs[pidx].clipping = 0;
        } else {
            state.clip_xmove = 0;
            state.clip_ymove = 0;
        }
    }
}

/// Port of `K4_MOD07.C:F_D659` (`CheckInTiles`).
pub fn check_in_tiles(ctx: &mut SimCtx<'_>, state: &mut GameState, idx: usize) {
    if state.moon_state == 1 {
        state.moon_state = 0;
    }

    let mut ty = state.objs[idx].tiletop;
    while (ty as u16) <= (state.objs[idx].tilebottom as u16) {
        let mut tx = state.objs[idx].tileleft;
        while (tx as u16) <= (state.objs[idx].tileright as u16) {
            let info = intile_at(ctx.assets, state, tx, ty) & 0x7f;
            match info {
                3 => {
                    kill_keen(ctx, state);
                }
                4 => {
                    get_drop(ctx, state, tx, ty);
                }
                7..=10 => {
                    let ob = &state.objs[idx];
                    if ob.tilebottom != ty || ob.hitnorth == 0 || ob.state == 0x0e1e {
                        return;
                    }
                    let gem_idx = (info - 7) as usize;
                    if state.gems[gem_idx] == 0 {
                        return;
                    }
                    let target_x = (tx << 8) - 0x40;
                    if ob.x != target_x {
                        let ob = &mut state.objs[idx];
                        ob.temp1 = target_x;
                        ob.state = 0x0e3c;
                        return;
                    } else {
                        state.gems[gem_idx] -= 1;
                        change_state(ctx.assets, state, idx, 0x0e1e);
                    }
                }
                16 => {
                    if state.moon_state == 0 {
                        state.moon_state = 1;
                    }
                }
                21..=28 => {
                    get_bonus_tile(ctx, state, tx, ty, (info - 21 + 4) as usize);
                }
                _ => {}
            }
            tx += 1;
        }
        ty += 1;
    }
}

/// Port of `K4_MOD07.C:F_D812` (`KeenStandReact`).
pub fn r_keen_stand(ctx: &mut SimCtx<'_>, state: &mut GameState, idx: usize) {
    let hn = state.objs[idx].hitnorth;
    if hn == 0 {
        state.coyote_timer = if !state.is_demo && ctx.assist.coyote_time {
            5
        } else {
            0
        };
        ctx.play_sfx(0x14);
        let ob = &mut state.objs[idx];
        ob.xspeed = ob.xdir as i32 * 8;
        ob.yspeed = 0;
        change_state(ctx.assets, state, idx, 0x11a2);
        state.jump_time = 0;
    } else if (hn & !7) == 8 {
        state.coyote_timer = 0;
        kill_keen(ctx, state);
    } else if hn == 0x29 {
        state.coyote_timer = 0;
        state.clip_xmove = state.tics << 3;
        state.clip_ymove = 0;
        state.objs[idx].temp1 = 0;
        clip_to_walls(ctx.assets, state, idx);
    } else if hn == 0x31 {
        state.coyote_timer = 0;
        state.clip_xmove = state.tics * -8;
        state.clip_ymove = 0;
        state.objs[idx].temp1 = 0;
        clip_to_walls(ctx.assets, state, idx);
    } else {
        state.coyote_timer = 0;
    }
}

/// Port of `K4_MOD07.C:F_D8CB` (`KeenWalkReact`).
pub fn r_keen_walk(ctx: &mut SimCtx<'_>, state: &mut GameState, idx: usize) {
    let ob = &state.objs[idx];
    let hn = ob.hitnorth;
    if hn == 0 {
        state.coyote_timer = if !state.is_demo && ctx.assist.coyote_time {
            5
        } else {
            0
        };
        ctx.play_sfx(0x14);
        let ob = &mut state.objs[idx];
        ob.xspeed = ob.xdir as i32 * 8;
        ob.yspeed = 0;
        change_state(ctx.assets, state, idx, 0x11a2);
        state.jump_time = 0;
    } else if (hn & !7) == 8 {
        state.coyote_timer = 0;
        kill_keen(ctx, state);
    } else if hn == 0x29 {
        state.coyote_timer = 0;
        state.clip_xmove = state.tics << 3;
        state.clip_ymove = 0;
        clip_to_walls(ctx.assets, state, idx);
    } else if hn == 0x31 {
        state.coyote_timer = 0;
        state.clip_xmove = state.tics * -8;
        state.clip_ymove = 0;
        clip_to_walls(ctx.assets, state, idx);
    } else if (ob.hiteast != 0 && ob.xdir == -1) || (ob.hitwest != 0 && ob.xdir == 1) {
        state.coyote_timer = 0;
        let dir = ob.xdir;
        let shape = if dir == 1 { 130 } else { 138 };
        let ob = &mut state.objs[idx];
        ob.ticcount = 0;
        ob.state = 0x098c;
        ob.shapenum = shape;
    } else {
        state.coyote_timer = 0;
    }
}

/// Port of `K4_MOD07.C:F_D9B0` (`KeenAirReact` + ledge grab).
pub fn r_keen_air(ctx: &mut SimCtx<'_>, state: &mut GameState, idx: usize) {
    let ob = &mut state.objs[idx];
    if (ob.hiteast != 0 && ob.xdir == -1) || (ob.hitwest != 0 && ob.xdir == 1) {
        ob.xspeed = 0;
    }

    if ob.hitsouth != 0 {
        if ob.hitsouth == 0x11 {
            ob.top -= 0x20;
            ob.y -= 0x20;
            ob.xspeed = 0;
            ob.x = (ob.tilemidx << 8) - 0x20;
        } else if !ctx.cheats.jump_cheat {
            ctx.play_sfx(0x0f);
            let ob = &mut state.objs[idx];
            if ob.hitsouth > 1 {
                ob.yspeed += 0x10;
                if ob.yspeed < 0 {
                    ob.yspeed = 0;
                }
            } else {
                ob.yspeed = 0;
            }
            state.jump_time = 0;
        }
    }

    let ob = &state.objs[idx];
    if ob.hitnorth != 0 {
        state.objs[idx].ymove = 0;
        let hn = state.objs[idx].hitnorth;
        if (hn & !7) == 8 {
            kill_keen(ctx, state);
            return;
        }
        if hn == 0x19 && state.jump_time != 0 {
            return;
        }
        if !state.is_demo && ctx.assist.jump_buffer && state.jump_buffer > 0 {
            state.jump_buffer = 0;
            state.ctrl.jump_held = true;
            ctx.play_sfx(2);
            state.objs[idx].yspeed = -0x28;
            state.jump_time = 0x12;
            change_state(ctx.assets, state, idx, 0x1166);
            return;
        }
        state.jump_buffer = 0;
        state.coyote_timer = 0;
        let cur_st = state.objs[idx].state;
        state.objs[idx].temp1 = 0;
        state.objs[idx].temp2 = 0;
        let next_st = if cur_st == 0x11de {
            0x0d6a
        } else if cur_st == 0x1238 {
            0x0da6
        } else if state.ctrl.xaxis != 0 {
            0x1094
        } else {
            0x098c
        };
        change_state(ctx.assets, state, idx, next_st);
        ctx.play_sfx(3);
        return;
    }

    // Ledge grab check while falling
    if ob.ymove > 0 {
        let a = ob.top - ob.ymove;
        let b = ((ob.top - 0x40) & !0xff) + 0x40;
        let c = (b >> 8) - 1;
        if a < b && ob.top >= b {
            if state.ctrl.xaxis == -1 {
                let mut tx = ob.tileleft;
                if ob.hiteast != 0 {
                    tx -= 1;
                }
                let empty_above = east_at(ctx.assets, state, tx, c) == 0
                    && west_at(ctx.assets, state, tx, c) == 0
                    && north_at(ctx.assets, state, tx, c) == 0
                    && south_at(ctx.assets, state, tx, c) == 0;
                let ledge_below = east_at(ctx.assets, state, tx, c + 1) != 0
                    && north_at(ctx.assets, state, tx, c + 1) != 0;
                if empty_above && ledge_below {
                    let ob = &mut state.objs[idx];
                    ob.xdir = -1;
                    ob.clipping = 0;
                    ob.x = (ob.x & !0xff) + 0x80;
                    ob.y = b - 0x40;
                    ob.yspeed = 0;
                    ob.ymove = 0;
                    change_state(ctx.assets, state, idx, 0x12ec);
                }
            } else if state.ctrl.xaxis == 1 {
                let mut tx = ob.tileright;
                if ob.hitwest != 0 {
                    tx += 1;
                }
                let empty_above = east_at(ctx.assets, state, tx, c) == 0
                    && west_at(ctx.assets, state, tx, c) == 0
                    && north_at(ctx.assets, state, tx, c) == 0
                    && south_at(ctx.assets, state, tx, c) == 0;
                let ledge_below = west_at(ctx.assets, state, tx, c + 1) != 0
                    && north_at(ctx.assets, state, tx, c + 1) != 0;
                if empty_above && ledge_below {
                    let ob = &mut state.objs[idx];
                    ob.xdir = 1;
                    ob.clipping = 0;
                    ob.x = (ob.x & !0xff) + 0x100;
                    ob.y = b - 0x40;
                    ob.yspeed = 0;
                    ob.ymove = 0;
                    change_state(ctx.assets, state, idx, 0x12ec);
                }
            }
        }
    }
}

/// Port of `K4_MOD07.C:F_DCE9` (`KeenPogoReact`).
pub fn r_keen_pogo(ctx: &mut SimCtx<'_>, state: &mut GameState, idx: usize) {
    let ob = &mut state.objs[idx];
    if (ob.hiteast != 0 && ob.xdir == -1) || (ob.hitwest != 0 && ob.xdir == 1) {
        ob.xspeed = 0;
    }
    if ob.hitsouth != 0 {
        if ob.hitsouth == 0x11 {
            ob.top -= 0x20;
            ob.y -= 0x20;
            ob.xspeed = 0;
            ob.x = (ob.tilemidx << 8) - 0x20;
        } else if !ctx.cheats.jump_cheat {
            ctx.play_sfx(0x0f);
            let ob = &mut state.objs[idx];
            if ob.hitsouth > 1 {
                ob.yspeed += 0x10;
                if ob.yspeed < 0 {
                    ob.yspeed = 0;
                }
            } else {
                ob.yspeed = 0;
            }
            state.jump_time = 0;
        }
    }
    let ob = &state.objs[idx];
    if ob.hitnorth != 0 {
        state.objs[idx].ymove = 0;
        let hn = state.objs[idx].hitnorth;
        if (hn & !7) == 8 {
            kill_keen(ctx, state);
        } else if hn != 0x19 || state.jump_time == 0 {
            state.objs[idx].yspeed = -0x30;
            state.jump_time = 0x18;
            ctx.play_sfx(7);
            change_state(ctx.assets, state, idx, 0x112a);
        }
    }
}

/// Port of `K4_MOD07.C:F_DDD9` (`KeenPoleDownReact`).
pub fn r_keen_pole_down(ctx: &mut SimCtx<'_>, state: &mut GameState, idx: usize) {
    let ob = &state.objs[idx];
    if north_at(ctx.assets, state, ob.tilemidx, ob.tilebottom) == 1 {
        let d = (ob.bottom & 0xff) + 1;
        let ob = &mut state.objs[idx];
        ob.y -= d;
        ob.bottom -= d;
        ob.tilebottom -= 1;
        ob.clipping = 1;
        change_state(ctx.assets, state, idx, 0x0c3e);
    }
}
