use crate::keen::{award_bonus_type, kill_keen};
use crate::obj::{
    get_new_obj, get_new_obj_or_dummy, quit_game, remove_obj, ACTIVE_ALWAYS, ACTIVE_REMOVABLE,
    ACTIVE_YES, CLASS_BONUS_ITEM, CLASS_INERT, CLASS_KEEN, CLASS_KEEN_SHOT, CLASS_WORLD_FLAG,
};
use crate::rng::next_rnd;
use crate::state_machine::{change_state, new_state};
use crate::tile_anim::{fg_at, info_at, intile_at, mem_to_map, scroll_anim_viewport, sync_anim_viewport};
use crate::types::{
    DialogOutcome, DialogPage, DialogSpeaker, GameState, SimCtx, CLASSIC_H, CLASSIC_W,
};
use ck4_formats::Keen4Assets;

// Parabolic flag flip arc table (`g_cb41[30]`) computed dynamically during SpawnFlipFlag
pub const FLAG_ARC_LEN: usize = 30;

/// Port of `K4_MOD04.C:Func89E7` (`CenterActor`) + `ID_RF.C:RFL_BoundNewOrigin`.
pub fn update_camera_center(assets: &Keen4Assets, state: &mut GameState, idx: usize) {
    state.camera_lead_y = 0x8c;
    let ob = &state.objs[idx];
    let mut ox = (ob.x - 0x980).max(state.scroll_min_x);
    let mut oy = if state.current_map == 0 {
        (ob.y - 0x500).max(state.scroll_min_y)
    } else {
        (ob.bottom - 0x8c0).max(state.scroll_min_y)
    };
    ox = ox.clamp(state.scroll_min_x, state.scroll_max_x.max(state.scroll_min_x));
    oy = oy.clamp(state.scroll_min_y, state.scroll_max_y.max(state.scroll_min_y));

    let ox_tile = ox >> 8;
    for &edge in &state.scroll_blocks_x {
        if edge >= ox_tile && edge <= ox_tile + 10 {
            ox = (edge + 1) << 8;
            break;
        }
        if edge >= ox_tile + 11 && edge <= ox_tile + 20 {
            ox = (edge - 20) << 8;
            break;
        }
    }

    let oy_tile = oy >> 8;
    for &edge in &state.scroll_blocks_y {
        if edge >= oy_tile && edge <= oy_tile + 6 {
            oy = (edge + 1) << 8;
            break;
        }
        if edge >= oy_tile + 7 && edge <= oy_tile + 13 {
            oy = (edge - 13) << 8;
            break;
        }
    }

    state.origin_x = ox;
    state.origin_y = oy;
    sync_anim_viewport(assets, state);
}

/// Applies scroll blocks (infoplane `25` = horiz, `26` = vert) and scroll delta (`Func8AC5` / `Func8C0F`).
fn apply_camera_scroll(assets: &Keen4Assets, state: &mut GameState, mut dx: i32, mut dy: i32) {
    let old_ox = state.origin_x;
    let old_oy = state.origin_y;
    dx = dx.clamp(-0xff, 0xff);
    dy = dy.clamp(-0xff, 0xff);

    let min_x = state.scroll_min_x;
    let max_x = state.scroll_max_x.max(min_x);
    let min_y = state.scroll_min_y;
    let max_y = state.scroll_max_y.max(min_y);

    let mut nx = (state.origin_x + dx).clamp(min_x, max_x);
    let mut ny = (state.origin_y + dy).clamp(min_y, max_y);

    // Horizontal scroll blocks (`25`): prevent camera from crossing x = col << 8
    for &bx in &state.scroll_blocks_x {
        let block_x = bx << 8;
        if state.origin_x + 0x1400 <= block_x && nx + 0x1400 > block_x {
            nx = block_x - 0x1400;
        }
        if state.origin_x >= block_x + 0x100 && nx < block_x + 0x100 {
            nx = block_x + 0x100;
        }
    }

    // Vertical scroll blocks (`26`): prevent camera from crossing y = row << 8
    for &by in &state.scroll_blocks_y {
        let block_y = by << 8;
        if state.origin_y + 0xd00 <= block_y && ny + 0xd00 > block_y {
            ny = block_y - 0xd00;
        }
        if state.origin_y >= block_y + 0x100 && ny < block_y + 0x100 {
            ny = block_y + 0x100;
        }
    }

    state.origin_x = nx.clamp(min_x, max_x);
    state.origin_y = ny.clamp(min_y, max_y);
    scroll_anim_viewport(assets, state, old_ox, old_oy);
}

/// Port of `K4_MOD04.C:Func8AC5` (`ScrollScreenWorld` — World Map and Map 17 Well of Wishes).
pub fn scroll_screen_world(assets: &Keen4Assets, state: &mut GameState, idx: usize) {
    if state.scroll_lock {
        return;
    }
    let ob = &state.objs[idx];
    let dx = if ob.left < state.origin_x + 0x900 {
        ob.left - (state.origin_x + 0x900)
    } else if ob.right > state.origin_x + 0xc00 {
        ob.right + 0x10 - (state.origin_x + 0xc00)
    } else {
        0
    };
    let dy = if ob.top < state.origin_y + 0x500 {
        ob.top - (state.origin_y + 0x500)
    } else if ob.bottom > state.origin_y + 0x700 {
        ob.bottom - (state.origin_y + 0x700)
    } else {
        0
    };
    if dx != 0 || dy != 0 {
        apply_camera_scroll(assets, state, dx, dy);
    }
}

/// Port of `K4_MOD04.C:Func8C0F` (`ScrollScreenSide`).
pub fn scroll_screen_side(ctx: &mut SimCtx<'_>, state: &mut GameState, idx: usize) {
    if state.scroll_lock {
        return;
    }
    let ob = &state.objs[idx];
    // Horizontal map border exit
    if ob.left < state.scroll_min_x || ob.right > state.scroll_max_x + (CLASSIC_W as i32 * 16) {
        state.playstate = 2;
        return;
    }
    // Bottom of map death (`originymax + 0xD00`)
    if ob.bottom > state.scroll_max_y + 0xd00 {
        let excess = ob.bottom - (state.scroll_max_y + 0xd00);
        state.objs[idx].y -= excess;
        ctx.play_sfx(0x14);
        ctx.cheats.god_mode = false;
        kill_keen(ctx, state);
        return;
    }

    let ob = &state.objs[idx];
    let h = if ob.x < state.origin_x + 0x900 {
        ob.x - (state.origin_x + 0x900)
    } else if ob.x > state.origin_x + 0xc00 {
        ob.x - (state.origin_x + 0xc00)
    } else {
        0
    };

    let mut v = 0i32;
    if ob.state == 0x0c20 {
        let d4 = if state.camera_lead_y + state.tics > 0xa7 {
            0xa7 - state.camera_lead_y
        } else {
            state.tics
        };
        state.camera_lead_y += d4;
        v = -d4 << 4;
    } else if ob.state == 0x0c7a {
        let d4 = if state.camera_lead_y - state.tics < 0x21 {
            state.camera_lead_y - 0x21
        } else {
            state.tics
        };
        state.camera_lead_y -= d4;
        v = d4 << 4;
    }

    let st = ob.state;
    if ob.hitnorth != 0 || ob.clipping == 0 || st == 0x12ec {
        if st != 0x1328 && st != 0x1346 && st != 0x1364 && st != 0x1382 {
            v += ob.ymove;
            let d8 = state.origin_y + v + (state.camera_lead_y << 4);
            if ob.bottom != d8 {
                let d4 = (d8 - ob.bottom).abs() as i16;
                let mut d6 = (d4.wrapping_shl(4) >> 7).min(0x30).wrapping_mul(state.tics as i16);
                if d6 < 0x10 {
                    d6 = d4.min(0x10);
                }
                let d6 = d6 as i32;
                if ob.bottom < d8 {
                    v -= d6;
                } else {
                    v += d6;
                }
            }
        }
    } else {
        state.camera_lead_y = 0x8c;
    }

    let d4 = (ob.bottom - 0x200) - (state.origin_y + v);
    if d4 < 0 {
        v += d4;
    }
    let d4_bot = (ob.bottom + 0x200) - (state.origin_y + v + (CLASSIC_H as i32 * 16));
    if d4_bot > 0 {
        v += d4_bot;
    }

    if h != 0 || v != 0 {
        apply_camera_scroll(ctx.assets, state, h, v);
    }
}

/// Port of `K4_MOD08.C:F_E362` (`SpawnMapKeen` + Foot teleport flight).
pub fn spawn_map_keen(assets: &Keen4Assets, state: &mut GameState, tilex: i32, tiley: i32) {
    let ob = &mut state.objs[0];
    ob.used = true;
    ob.obclass = CLASS_KEEN;
    ob.active = ACTIVE_ALWAYS;

    if state.playstate == 7 {
        ob.clipping = 0;
        ob.x = state.world_x;
        ob.y = state.world_y;
        ob.priority = 3;
        ob.xdir = 0;
        ob.ydir = 0;
        if (state.world_x as u16) < 0x1400 {
            ob.temp1 = 0x118;
            ob.xspeed = ((0x1e00u16.wrapping_sub(ob.x as u16) / 0x118u16).wrapping_add(1)) as i16 as i32;
            ob.yspeed = ((0x3700u16.wrapping_sub(ob.y as u16) / 0x118u16).wrapping_add(1)) as i16 as i32;
        } else {
            ob.temp1 = 0x8c;
            ob.xspeed = (((0x1000i16.wrapping_sub(ob.x as i16)) / 0x8ci16).wrapping_add(1)) as i32;
            ob.yspeed = (((0x2f00i16.wrapping_sub(ob.y as i16)) / 0x8ci16).wrapping_add(1)) as i32;
        }
        new_state(assets, state, 0, 0x1492);
        state.playstate = 0;
    } else {
        if state.world_x == 0 {
            ob.x = tilex << 8;
            ob.y = tiley << 8;
        } else {
            ob.x = state.world_x;
            ob.y = state.world_y;
        }
        ob.clipping = 1;
        ob.priority = 1;
        ob.xdir = 0;
        ob.ydir = 0;
        ob.temp1 = 6;
        ob.temp2 = 3;
        ob.temp3 = 0;
        ob.shapenum = 0x100;
        new_state(assets, state, 0, 0x14ec);
    }
}

/// Port of `K4_MOD08.C:F_E486` (`CheckEnterLevel`).
pub fn check_enter_level(ctx: &mut SimCtx<'_>, state: &mut GameState, idx: usize) {
    let ob = &state.objs[idx];
    state.hovered_world_level = None;
    for ty in (ob.tiletop as u16)..=(ob.tilebottom as u16) {
        for tx in (ob.tileleft as u16)..=(ob.tileright as u16) {
            let t = info_at(state, tx as i32, ty as i32);
            if t > 0xc000 && t <= 0xc012 {
                let lvl = (t - 0xc000) as usize;
                state.hovered_world_level = Some(lvl);
                if state.ctrl.button0_jump || state.ctrl.button1_pogo || state.ctrl.button2_fire {
                    state.world_x = state.objs[idx].x;
                    state.world_y = state.objs[idx].y;
                    state.playstate = 2; // warp / enter level!
                    // Target map stored in hovered_world_level
                    ctx.play_sfx(12);
                }
            }
        }
    }
}

/// Port of `K4_MOD08.C:F_E507` (`MapKeenStand`).
pub fn t_map_keen_stand(ctx: &mut SimCtx<'_>, state: &mut GameState, idx: usize) {
    if state.ctrl.dir != 8 {
        state.objs[idx].state = 0x15a0;
        state.objs[idx].temp2 = 0;
        t_map_keen_walk(ctx, state, idx);
    }
    if state.ctrl.button0_jump || state.ctrl.button1_pogo || state.ctrl.button2_fire {
        check_enter_level(ctx, state, idx);
    } else {
        // Also update hover banner even without pressing enter
        let ob = &state.objs[idx];
        state.hovered_world_level = None;
        for ty in ob.tiletop..=ob.tilebottom {
            for tx in ob.tileleft..=ob.tileright {
                let t = info_at(state, tx, ty);
                if t > 0xc000 && t <= 0xc012 {
                    state.hovered_world_level = Some((t - 0xc000) as usize);
                }
            }
        }
    }
}

/// Port of `K4_MOD08.C:F_E548` (`MapKeenWalk`).
pub fn t_map_keen_walk(ctx: &mut SimCtx<'_>, state: &mut GameState, idx: usize) {
    if state.objs[idx].temp3 != 0 {
        state.objs[idx].temp3 = (state.objs[idx].temp3 - 4).max(0);
    } else {
        state.objs[idx].xdir = state.ctrl.xaxis;
        state.objs[idx].ydir = state.ctrl.yaxis;
        if state.ctrl.button0_jump || state.ctrl.button1_pogo || state.ctrl.button2_fire {
            check_enter_level(ctx, state, idx);
        }
        if state.ctrl.dir == 8 {
            let ob = &mut state.objs[idx];
            ob.state = 0x14ec;
            let d = (ob.temp1 as usize).min(7);
            ob.shapenum = (ctx.assets.exe.world_walk_bases[d] + 3) as i16;
            return;
        }
        state.objs[idx].temp1 = state.ctrl.dir as i32;
    }

    let ob = &mut state.objs[idx];
    ob.temp2 = (ob.temp2 + 1) % 4;
    let d = (ob.temp1 as usize).min(7);
    let seq = ctx.assets.exe.world_walk_seq[ob.temp2 as usize];
    ob.shapenum = (ctx.assets.exe.world_walk_bases[d] + seq) as i16;
    if ob.temp2 == 1 {
        ctx.play_sfx(0);
    } else if ob.temp2 == 3 {
        ctx.play_sfx(1);
    }
}

/// Port of `K4_MOD08.C:F_E603` (`MapKeenFootFly`).
pub fn t_map_foot_fly(state: &mut GameState, idx: usize) {
    let tics = state.tics;
    let ob = &mut state.objs[idx];
    ob.temp1 -= tics;
    let mut xmv = ob.xspeed * tics;
    let mut ymv = ob.yspeed * tics;
    if ob.temp1 <= 0 {
        xmv -= ob.xspeed * (-ob.temp1);
        ymv -= ob.yspeed * (-ob.temp1);
        ob.priority = 1;
        ob.temp1 = 6;
        ob.temp2 = 3;
        ob.temp3 = 0;
        ob.xdir = 0;
        ob.ydir = 0;
        ob.state = 0x14ec;
        ob.shapenum = 0x100;
        ob.clipping = 1;
    }
    state.clip_xmove = xmv;
    state.clip_ymove = ymv;
}

/// Port of `K4_MOD08.C:F_E67E` (`MapKeenSwim`).
pub fn t_map_keen_swim(ctx: &mut SimCtx<'_>, state: &mut GameState, idx: usize) {
    if state.objs[idx].temp3 != 0 {
        state.objs[idx].temp3 = (state.objs[idx].temp3 - 6).max(0);
    } else {
        let ob = &mut state.objs[idx];
        ob.xdir = state.ctrl.xaxis;
        ob.ydir = state.ctrl.yaxis;
        if ob.xdir != 0 || ob.ydir != 0 {
            ob.temp1 = state.ctrl.dir as i32;
        }
    }
    let ob = &mut state.objs[idx];
    let d = (ob.temp1 as usize).min(7);
    ob.shapenum = (ctx.assets.exe.world_swim_bases[d] + ob.temp2 as u16) as i16;
    ob.temp2 = (ob.temp2 + 1) % 2;
    if ob.temp2 == 0 {
        ctx.play_sfx(0x1a);
    } else {
        ctx.play_sfx(0x1b);
    }
}

/// Port of `K4_MOD08.C:F_E701` (`CheckMapWater`).
pub fn check_map_water(ctx: &mut SimCtx<'_>, state: &mut GameState, idx: usize) {
    let ob = &state.objs[idx];
    if ob.temp3 != 0 {
        return;
    }
    let tx = ob.tilemidx;
    let ty = (ob.top + ((ob.bottom - ob.top) >> 1)) >> 8;
    let tile = intile_at(ctx.assets, state, tx, ty);
    if (0x0b..=0x0e).contains(&tile) {
        if !state.has_wetsuit {
            ctx.play_sfx(0x0e);
            state.pending_dialog = Some((
                vec![DialogPage {
                    speaker: DialogSpeaker::KeenNormal,
                    header: None,
                    body: ctx.assets.exe.cant_swim.clone(),
                    extra_pic: None,
                    wait_tics: 30,
                }],
                DialogOutcome::ResumeWorldMap,
                None,
            ));
            state.clip_xmove = -state.objs[idx].xmove;
            state.clip_ymove = -state.objs[idx].ymove;
            state.objs[idx].xdir = 0;
            state.objs[idx].ydir = 0;
            crate::physics::clip_to_walls(ctx.assets, state, idx);
            return;
        }
        let mut dir = ctx.assets.exe.water_dirs[(tile - 0x0b) as usize] as i32;
        let is_swim = state.objs[idx].state == 0x14ce;
        if is_swim {
            dir = ctx.assets.exe.opposite_dir[dir as usize] as i32;
        }
        let ob = &mut state.objs[idx];
        ob.temp1 = dir;
        match dir {
            0 => {
                ob.xdir = 0;
                ob.ydir = -1;
            }
            2 => {
                ob.xdir = 1;
                ob.ydir = 0;
            }
            4 => {
                ob.xdir = 0;
                ob.ydir = 1;
            }
            6 => {
                ob.xdir = -1;
                ob.ydir = 0;
            }
            _ => {}
        }
        ob.temp2 = 0;
        ob.temp3 = 0x12;
        let next = if is_swim { 0x15a0 } else { 0x14ce };
        change_state(ctx.assets, state, idx, next);
    }
}

/// Port of `K4_MOD08.C:F_E855` (`SpawnFlag`).
pub fn spawn_flag(assets: &Keen4Assets, state: &mut GameState, tx: i32, ty: i32) {
    if let Some(idx) = get_new_obj(state) {
        let ob = &mut state.objs[idx];
        ob.clipping = 0;
        ob.priority = 3;
        ob.obclass = CLASS_WORLD_FLAG;
        ob.active = ACTIVE_YES;
        ob.x = (tx << 8) + 0x60;
        ob.y = (ty << 8) - 0x1e0;
        ob.ticcount = next_rnd(assets, &mut state.rnd_index) / 16;
        new_state(assets, state, idx, 0x15ee);
    }
}

/// Port of `K4_MOD08.C:F_E8B3` (`SpawnFlipFlag`).
pub fn spawn_flip_flag(assets: &Keen4Assets, state: &mut GameState, tx: i32, ty: i32) {
    if let Some(idx) = get_new_obj(state) {
        let ob = &mut state.objs[idx];
        ob.clipping = 0;
        ob.priority = 3;
        ob.obclass = CLASS_WORLD_FLAG;
        ob.active = ACTIVE_YES;
        ob.x = state.world_x - 0x100;
        ob.y = state.world_y - 0x100;
        ob.temp1 = (tx << 8) + 0x60; // target pole x
        ob.temp2 = (ty << 8) - 0x260; // target pole y
        ob.temp3 = 0; // arc progress 0..=0x3a
        new_state(assets, state, idx, 0x1666);
    }
}

/// Port of `K4_MOD08.C:F_EA1A`.
pub fn t_flag_throw(ctx: &mut SimCtx<'_>, state: &mut GameState, idx: usize) {
    if state.is_screen_faded() {
        return;
    }
    if state.sfx_tics_left > 0 {
        state.waiting_for_sound = true;
        return;
    }
    ctx.play_sfx(0x2b);
    if let Some(nxt) = ctx.assets.exe.state(state.objs[idx].state).map(|s| s.next_state) {
        if nxt != 0 {
            state.objs[idx].state = nxt;
        }
    }
}

/// Port of `K4_MOD08.C:F_EA45` (parabolic flag arc computed from start world pos to flagpole).
pub fn t_flag_arc(ctx: &mut SimCtx<'_>, state: &mut GameState, idx: usize) {
    let ob = &mut state.objs[idx];
    ob.temp3 = (ob.temp3 + state.tics).min(0x3a);
    let i = ob.temp3 / 2;
    let start_x = state.world_x - 0x100;
    let start_y = state.world_y - 0x100;
    let dx = ob.temp1 - start_x;
    let dy = ob.temp2 - start_y;

    let xi = i.min(0x18);
    let px = start_x + (dx * xi / 0x18);
    let mut py = start_y + (dy * i / 0x1e);
    py -= if i < 10 {
        i * 0x30
    } else if i < 0x0f {
        (i << 4) + 0x140
    } else if i < 0x14 {
        ((0x14 - i) << 4) + 0x1e0
    } else {
        (0x1d - i) * 0x30
    };

    ob.x = px;
    ob.y = py;
    ob.needtoredraw = 1;
    if ob.temp1 == 0 {
        ctx.play_sfx(0x2b);
    }
}

/// Port of `K4_MOD08.C:F_EAA3`.
pub fn t_flag_land(ctx: &mut SimCtx<'_>, state: &mut GameState, idx: usize) {
    let ob = &mut state.objs[idx];
    ob.x = ob.temp1;
    ob.y = ob.temp2 + 0x80;
    ctx.play_sfx(0x2c);
}

/// Port of `K4_MOD08.C:F_EAC8` (`SpawnShot`).
pub fn spawn_shot(ctx: &mut SimCtx<'_>, state: &mut GameState, x: i32, y: i32, dir: i32) {
    if state.ammo == 0 {
        ctx.play_sfx(0x15);
        return;
    }
    state.ammo -= 1;
    let maybe_idx = get_new_obj_or_dummy(state);
    ctx.play_sfx(4);
    let (xd, yd) = match dir {
        0 => (0, -1),
        2 => (1, 0),
        4 => (0, 1),
        6 => (-1, 0),
        _ => {
            quit_game(state, "SpawnShot: Bad dir!");
            return;
        }
    };
    if let Some(idx) = maybe_idx {
        let ob = &mut state.objs[idx];
        ob.x = x;
        ob.y = y;
        ob.priority = 0;
        ob.obclass = CLASS_KEEN_SHOT;
        ob.active = ACTIVE_ALWAYS;
        ob.xdir = xd;
        ob.ydir = yd;
        new_state(ctx.assets, state, idx, 0x1738);
    } else {
        state.clip_xmove = 0;
        state.clip_ymove = 0;
    }
}

/// Port of `K4_MOD08.C:F_EB95` (`ExplodeShot`).
pub fn explode_shot(ctx: &mut SimCtx<'_>, state: &mut GameState, idx: usize) {
    state.objs[idx].obclass = CLASS_INERT;
    change_state(ctx.assets, state, idx, 0x17b0);
    ctx.play_sfx(0x19);
}

/// Port of `K4_MOD08.C:F_EBBC` (`ShotThink` — collides with offscreen actors up to 10x6 tiles out).
pub fn t_stunner_shot(ctx: &mut SimCtx<'_>, state: &mut GameState, idx: usize) {
    let ox = (state.origin_x >> 8) as u16;
    let oy = (state.origin_y >> 8) as u16;
    let rx = ox.wrapping_add(20);
    let by = oy.wrapping_add(13);

    let ob = &state.objs[idx];
    let tl = ob.tileleft as u16;
    let tt = ob.tiletop as u16;
    let tr = ob.tileright as u16;
    let tb = ob.tilebottom as u16;
    if !(tr < ox || tb < oy || tl > rx || tt > by) {
        return;
    }

    if tr.wrapping_add(10) < ox
        || tl.wrapping_sub(10) > rx
        || tb.wrapping_add(6) < oy
        || tt.wrapping_sub(6) > by
    {
        remove_obj(state, idx);
        return;
    }

    let (s_left, s_top, s_right, s_bot) = (ob.left, ob.top, ob.right, ob.bottom);
    let mut cur = state.objs.first().and_then(|o| o.next);
    let mut guard = 0usize;
    while let Some(other_idx) = cur {
        if other_idx >= state.objs.len() || guard >= crate::obj::MAX_ACTORS * 2 {
            break;
        }
        guard += 1;
        if other_idx != idx && state.objs[other_idx].used {
            let o = &state.objs[other_idx];
            if o.active == 0 && s_bot > o.top && s_top < o.bottom && s_left < o.right && s_right > o.left
            {
                if let Some(st) = ctx.assets.exe.state(o.state).copied() {
                    if st.contact_addr != 0 {
                        crate::state_machine::dispatch_contact(ctx, state, other_idx, idx, st.contact_addr);
                        state.objs[other_idx].needtoredraw = 1;
                        state.objs[other_idx].active = ACTIVE_YES;
                    }
                }
                if state.objs[idx].obclass == crate::obj::CLASS_NOTHING {
                    return;
                }
            }
        }
        cur = state.objs[other_idx].next;
    }
}

/// Port of `K4_MOD08.C:F_EC84` (`ShotReact` — passes through `north_wall`/`south_wall == 0x11` pole holes).
pub fn r_stunner_shot(ctx: &mut SimCtx<'_>, state: &mut GameState, idx: usize) {
    let (hn, hs, tl, tr, tt, tb) = {
        let ob = &state.objs[idx];
        (ob.hitnorth, ob.hitsouth, ob.tileleft, ob.tileright, ob.tiletop, ob.tilebottom)
    };
    if hn == 1 && tl != tr {
        let tile_val = fg_at(state, tr, tt - 1);
        let wall = ctx.assets.maps.tile_info.north_wall.get(tile_val).copied().unwrap_or(0);
        if wall == 0x11 {
            let ob = &mut state.objs[idx];
            ob.hitnorth = 0x11;
            ob.x += 0x100 - (ob.x & 0xff);
        }
    } else if hn == 0x11 && tl != tr {
        state.objs[idx].x &= !0xff;
    }

    if hs == 1 && tl != tr {
        let tile_val = fg_at(state, tr, tb + 1);
        let wall = ctx.assets.maps.tile_info.south_wall.get(tile_val).copied().unwrap_or(0);
        if wall == 0x11 {
            let ob = &mut state.objs[idx];
            ob.hitsouth = 0x11;
            ob.x += 0x100 - (ob.x & 0xff);
        }
    } else if hs == 0x11 && tl != tr {
        state.objs[idx].x &= !0xff;
    }

    let ob = &mut state.objs[idx];

    if ob.hitnorth == 0x11 || ob.hitsouth == 0x11 {
        let speed = ctx
            .assets
            .exe
            .state(ob.state)
            .map(|s| s.ymove as i32)
            .unwrap_or(64);
        let dy = speed * state.tics * ob.ydir as i32;
        ob.y += dy;
        ob.top += dy;
        ob.bottom += dy;
        ob.tiletop = ob.top >> 8;
        ob.tilebottom = ob.bottom >> 8;
    } else if ob.hitnorth != 0 || ob.hitsouth != 0 || ob.hiteast != 0 || ob.hitwest != 0 {
        explode_shot(ctx, state, idx);
    }
}

/// Port of `K4_MOD08.C:F_EDD7` (`DoorOpenThink`).
pub fn t_door_open(ctx: &SimCtx<'_>, state: &mut GameState, idx: usize) {
    let ob = &state.objs[idx];
    let tx = ob.x;
    let ty = ob.y;
    let rows = (ob.temp1 + 2).clamp(1, 50);
    let mut col_tiles = Vec::with_capacity(rows as usize);
    for r in 0..rows {
        col_tiles.push((fg_at(state, tx, ty + r) + 1) as u16);
    }
    mem_to_map(ctx.assets, state, 1, tx, ty, 1, rows, &col_tiles);
}

/// Port of `K4_MOD09.C:F_FB50` (`SpawnScubaKeen`).
pub fn spawn_scuba_keen(assets: &Keen4Assets, state: &mut GameState, tilex: i32, tiley: i32) {
    let ob = &mut state.objs[0];
    ob.used = true;
    ob.obclass = CLASS_KEEN;
    ob.active = ACTIVE_ALWAYS;
    ob.priority = 1;
    ob.x = tilex << 8;
    ob.y = tiley << 8;
    ob.xdir = 1;
    ob.ydir = 1;
    ob.clipping = 2;
    new_state(assets, state, 0, 0x19ec);
}

/// Port of `K4_MOD09.C:F_FB95` (`SpawnKeenBubble`).
fn spawn_keen_bubble(ctx: &mut SimCtx<'_>, state: &mut GameState, idx: usize) {
    state.objs[idx].temp4 = 0;
    let maybe_bidx = get_new_obj_or_dummy(state);
    let st = match next_rnd(ctx.assets, &mut state.rnd_index) / 64 {
        0 => 0x1a64,
        1 => 0x1a82,
        2 => 0x1aa0,
        _ => 0x1abe,
    };
    if let Some(bidx) = maybe_bidx {
        let k = &state.objs[idx];
        let bx = if k.xdir == -1 { k.x } else { k.x + 0x180 };
        let by = k.y;
        let b = &mut state.objs[bidx];
        b.x = bx;
        b.y = by;
        b.obclass = CLASS_INERT;
        b.priority = 3;
        b.active = ACTIVE_REMOVABLE;
        b.clipping = 0;
        b.yspeed = -24;
        b.xspeed = 4;
        new_state(ctx.assets, state, bidx, st);
    } else {
        state.clip_xmove = 0;
        state.clip_ymove = 0;
    }
    ctx.play_sfx(0x24);
}

/// Port of `K4_MOD09.C:F_FC69` (`SwimKeenThink1`).
pub fn t_scuba_idle(ctx: &mut SimCtx<'_>, state: &mut GameState, idx: usize) {
    let ob = &mut state.objs[idx];
    let xneg = ob.xspeed < 0;
    let yflag = ob.yspeed < 4;
    ob.temp4 += state.tics;
    if ob.temp4 > 0x3c {
        spawn_keen_bubble(ctx, state, idx);
    }

    if state.ctrl.button0_jump && !state.ctrl.jump_held {
        state.ctrl.jump_held = true;
        let ob = &mut state.objs[idx];
        if state.ctrl.xaxis != 0 {
            ob.xspeed = state.ctrl.xaxis as i32 * 18;
        }
        if state.ctrl.yaxis != 0 {
            ob.yspeed = state.ctrl.yaxis as i32 * 18;
        }
        if let Some(nxt) = ctx.assets.exe.state(ob.state).map(|s| s.next_state) {
            if nxt != 0 {
                ob.state = nxt;
            }
        }
    }

    if state.ctrl.xaxis != 0 {
        state.objs[idx].xdir = state.ctrl.xaxis;
    }

    let ltc = state.lasttimecount;
    let tics = state.tics;
    let ob = &mut state.objs[idx];
    for i in (ltc - tics)..ltc {
        if (i & 7) == 0 {
            let mut dx = if ob.xspeed > 12 {
                -3
            } else if ob.xspeed > 0 {
                -1
            } else if ob.xspeed > -12 {
                1
            } else {
                3
            };
            dx += state.ctrl.xaxis as i32 * 2;
            ob.xspeed += dx;
            if state.ctrl.xaxis == 0 && (ob.xspeed < 0) != xneg {
                ob.xspeed = 0;
            }
            let mut dy = if ob.yspeed > 12 {
                -3
            } else if ob.yspeed > 4 {
                -1
            } else if ob.yspeed > -12 {
                1
            } else {
                3
            };
            dy += state.ctrl.yaxis as i32 * 2;
            ob.yspeed += dy;
            if state.ctrl.yaxis == 0 && ob.yspeed > 4 && yflag {
                ob.yspeed = 0;
            }
        }
        state.clip_xmove += ob.xspeed;
        state.clip_ymove += ob.yspeed;
    }
}

/// Port of `K4_MOD09.C:F_FDF5` (`SwimKeenThink2`).
pub fn t_scuba_move(ctx: &mut SimCtx<'_>, state: &mut GameState, idx: usize) {
    let ob = &mut state.objs[idx];
    ob.temp4 += state.tics;
    if ob.temp4 > 0x3c {
        spawn_keen_bubble(ctx, state, idx);
    }

    if state.ctrl.button0_jump && !state.ctrl.jump_held {
        state.ctrl.jump_held = true;
        let ob = &mut state.objs[idx];
        ob.xspeed = state.ctrl.xaxis as i32 * 18;
        if state.ctrl.yaxis != 0 {
            ob.yspeed = state.ctrl.yaxis as i32 * 18;
        }
        ob.state = if ob.state == 0x1a28 { 0x1a46 } else { 0x1a28 };
    }

    let tics = state.tics;
    let (xspeed, yspeed) = (state.objs[idx].xspeed, state.objs[idx].yspeed);
    state.clip_xmove += xspeed * tics;
    state.clip_ymove += yspeed * tics;
    if state.clip_xmove > 0 {
        state.objs[idx].xdir = 1;
    } else if state.clip_xmove < 0 {
        state.objs[idx].xdir = -1;
    }
    state.clip_ymove += tics << 2;
}

/// Port of `K4_MOD09.C:F_FEA8` (`SwimKeenContact`).
pub fn c_scuba_keen(ctx: &mut SimCtx<'_>, state: &mut GameState, _idx: usize, hit_idx: usize) {
    match state.objs[hit_idx].obclass {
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
        crate::obj::CLASS_COUNCIL_MEMBER => {
            state.playstate = 3;
        }
        _ => {}
    }
}

/// Port of `K4_MOD09.C:F_FF75` (`SwimKeenReact`).
pub fn r_scuba_keen(state: &mut GameState, idx: usize) {
    let ob = &mut state.objs[idx];
    if (ob.hiteast != 0 && ob.xspeed < 0) || (ob.hitwest != 0 && ob.xspeed > 0) {
        ob.xspeed = 0;
    }
    if (ob.hitnorth != 0 && ob.yspeed > 0) || (ob.hitsouth != 0 && ob.yspeed < 0) {
        ob.yspeed = 0;
    }
}
