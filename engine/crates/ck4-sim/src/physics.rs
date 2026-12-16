use crate::obj::{ExtraSprite, Obj, CLASS_BLUE_BIRD, CLASS_DOPEFISH, CLASS_KEEN, CLASS_SCHOOLFISH};
use crate::rng::next_rnd;
use crate::state_machine::change_state;
use crate::tile_anim::{east_at, intile_at, north_at, south_at, west_at};
use crate::types::{GameState, SimCtx};
use crate::worldmap::explode_shot;
use ck4_formats::Keen4Assets;

/// Internal scratch old-bounds deltas used during `ClipToWalls`.
#[derive(Debug, Clone, Copy, Default)]
struct ClipScratch {
    old_left: i32,
    old_top: i32,
    old_right: i32,
    old_bottom: i32,
    old_midx: i32,
    old_tiletop: i32,
    old_tilebottom: i32,
    dx_left: i32,
    dx_right: i32,
    dy_top: i32,
    dy_bottom: i32,
    dx_mid: i32,
}

/// Port of `K4_MOD06.C:MoveObjHoriz` (@0xA335, which shifts vertical `y` + `top`/`bottom`).
pub fn move_obj_vert(ob: &mut Obj, dy: i32) {
    let dy16 = dy as u16;
    let y = (ob.y as u16).wrapping_add(dy16);
    let top = (ob.top as u16).wrapping_add(dy16);
    let bottom = (ob.bottom as u16).wrapping_add(dy16);
    ob.y = y as i32;
    ob.top = top as i32;
    ob.bottom = bottom as i32;
    ob.tiletop = (top >> 8) as i32;
    ob.tilebottom = (bottom >> 8) as i32;
}

/// Port of `K4_MOD06.C:MoveObjVert` (@0xA35D, which shifts horizontal `x` + `left`/`right`).
pub fn move_obj_horiz(ob: &mut Obj, dx: i32) {
    let dx16 = dx as u16;
    let x = (ob.x as u16).wrapping_add(dx16);
    let left = (ob.left as u16).wrapping_add(dx16);
    let right = (ob.right as u16).wrapping_add(dx16);
    ob.x = x as i32;
    ob.left = left as i32;
    ob.right = right as i32;
    ob.tileleft = (left >> 8) as i32;
    ob.tileright = (right >> 8) as i32;
}

/// Port of `K4_MOD06.C:ClipToWalls` (@0xA385) — corner floor step-snap for player.
fn snap_corner_floor(assets: &Keen4Assets, state: &GameState, ob: &mut Obj, cs: &ClipScratch) {
    let row_above = (ob.tilebottom as u16).wrapping_sub(1) as i32;
    let (tx, col_idx, move_x) = if ob.xdir == 1 {
        let tx = ob.tileright;
        let mv = (ob.right as u16).wrapping_sub(ob.midx as u16) as i16 as i32;
        if west_at(assets, state, tx, row_above - 1) != 0
            || west_at(assets, state, tx, row_above) != 0
        {
            return;
        }
        (tx, 0usize, mv)
    } else {
        let tx = ob.tileleft;
        let mv = (ob.left as u16).wrapping_sub(ob.midx as u16) as i16 as i32;
        if east_at(assets, state, tx, row_above - 1) != 0
            || east_at(assets, state, tx, row_above) != 0
        {
            return;
        }
        (tx, 0xfusize, mv)
    };
    if north_at(assets, state, tx, row_above) != 0 {
        return;
    }
    let floortile = north_at(assets, state, tx, ob.tilebottom);
    if floortile != 1 {
        return;
    }
    let slope = assets.exe.slope_table[(floortile & 7) as usize][col_idx] as i32;
    let d = ((ob.tilebottom as u16) << 8)
        .wrapping_add(slope as u16)
        .wrapping_sub(1)
        .wrapping_sub(ob.bottom as u16) as i16 as i32;
    if d > 0 || -cs.dy_bottom > d {
        return;
    }
    ob.hitnorth = floortile;
    move_obj_vert(ob, d);
    move_obj_horiz(ob, move_x);
}

/// Port of `K4_MOD06.C:F_A4CF` (@0xA4CF) — corner ceiling snap for player.
fn snap_corner_ceil(assets: &Keen4Assets, state: &GameState, ob: &mut Obj, cs: &ClipScratch) {
    let row = (ob.tiletop as u16).wrapping_add(1) as i32;
    let (tx, col_idx) = if ob.xdir == 1 {
        let tx = ob.tileright;
        if west_at(assets, state, tx, row + 1) != 0 || west_at(assets, state, tx, row + 2) != 0 {
            return;
        }
        (tx, 0usize)
    } else {
        let tx = ob.tileleft;
        if east_at(assets, state, tx, row + 1) != 0 || east_at(assets, state, tx, row + 2) != 0 {
            return;
        }
        (tx, 0xfusize)
    };
    if south_at(assets, state, tx, row) != 0 {
        return;
    }
    let tileval = south_at(assets, state, tx, ob.tiletop);
    if tileval == 0 {
        return;
    }
    let slope = assets.exe.slope_table[(tileval & 7) as usize][col_idx] as i32;
    let d = ((ob.tiletop as u16).wrapping_add(1) << 8)
        .wrapping_sub(slope as u16)
        .wrapping_sub(ob.top as u16) as i16 as i32;
    if d < 0 || -cs.dy_top < d {
        return;
    }
    ob.hitsouth = tileval;
    move_obj_vert(ob, d);
}

/// Port of `K4_MOD06.C:F_A60A` (@0xA60A) — vertical slope/floor/ceiling clip at `tilemidx`.
fn clip_vert_slopes(assets: &Keen4Assets, state: &GameState, ob: &mut Obj, cs: &ClipScratch) {
    let index = (((ob.midx as u16) & 0xf0) >> 4) as usize;
    let limit_down = -cs.dx_mid.abs() - cs.dy_bottom - 0x10;

    let mut ty = (cs.old_tilebottom as u16).wrapping_sub(1);
    while (ob.tilebottom as u16) >= ty {
        let tileval = north_at(assets, state, ob.tilemidx, ty as i32);
        if tileval != 0 {
            let slope = assets.exe.slope_table[(tileval & 7) as usize][index] as i32;
            let d = (ty << 8)
                .wrapping_add(slope as u16)
                .wrapping_sub(1)
                .wrapping_sub(ob.bottom as u16) as i16 as i32;
            if d < 0 && d >= limit_down {
                ob.hitnorth = tileval;
                move_obj_vert(ob, d);
                return;
            }
        }
        if ty == u16::MAX {
            break;
        }
        ty = ty.wrapping_add(1);
    }

    let limit_up = cs.dx_mid.abs() - cs.dy_top + 0x10;
    let mut ty = (cs.old_tiletop as u16).wrapping_add(1);
    while (ob.tiletop as u16) <= ty {
        let tileval = south_at(assets, state, ob.tilemidx, ty as i32);
        if tileval != 0 {
            let slope = assets.exe.slope_table[(tileval & 7) as usize][index] as i32;
            let d = ty
                .wrapping_add(1)
                .wrapping_shl(8)
                .wrapping_sub(slope as u16)
                .wrapping_sub(ob.top as u16) as i16 as i32;
            if d > 0 && d <= limit_up {
                let temp = state.clip_ymove + d;
                if temp < 0x100 && temp > -0x100 {
                    ob.hitsouth = tileval;
                    move_obj_vert(ob, d);
                }
            }
        }
        if ty == 0 {
            break;
        }
        ty = ty.wrapping_sub(1);
    }
}

/// Port of `K4_MOD06.C:F_A799` (@0xA799) — horizontal wall clip along `tileleft` and `tileright`.
fn clip_horiz_walls(assets: &Keen4Assets, state: &GameState, ob: &mut Obj) {
    let mut top = ob.tiletop as i16 as i32;
    if ob.hitsouth > 1 {
        top += 1;
    }
    let mut bottom = ob.tilebottom as i16 as i32;
    if ob.hitnorth > 1 {
        bottom -= 1;
    }
    for ty in top..=bottom {
        let east = east_at(assets, state, ob.tileleft, ty);
        ob.hiteast = east;
        if east != 0 {
            let mv = (((ob.tileleft as u16).wrapping_add(1) << 8)
                .wrapping_sub(ob.left as u16)) as i16 as i32;
            move_obj_horiz(ob, mv);
            return;
        }
    }
    for ty in top..=bottom {
        let west = west_at(assets, state, ob.tileright, ty);
        ob.hitwest = west;
        if west != 0 {
            let mv = (((ob.tileright as u16) << 8)
                .wrapping_sub(1)
                .wrapping_sub(ob.right as u16)) as i16 as i32;
            move_obj_horiz(ob, mv);
            return;
        }
    }
}

/// Port of `K4_MOD06.C:F_A888` (@0xA888). Returns `true` if object bbox overlaps no solid tiles.
pub fn check_rect_clear(assets: &Keen4Assets, state: &GameState, ob: &Obj) -> bool {
    for ty in (ob.tiletop as u16)..=(ob.tilebottom as u16) {
        for tx in (ob.tileleft as u16)..=(ob.tileright as u16) {
            if north_at(assets, state, tx as i32, ty as i32) != 0
                || east_at(assets, state, tx as i32, ty as i32) != 0
                || south_at(assets, state, tx as i32, ty as i32) != 0
                || west_at(assets, state, tx as i32, ty as i32) != 0
            {
                return false;
            }
        }
    }
    true
}

/// Port of `K4_MOD06.C:F_A929` (`CheckPosition`).
pub fn check_position(
    assets: &Keen4Assets,
    state: &mut GameState,
    idx: usize,
    new_state: u16,
) -> bool {
    let shape = if let Some(st) = assets.exe.state(new_state) {
        if state.objs[idx].xdir > 0 {
            st.right_shape
        } else {
            st.left_shape
        }
    } else {
        state.objs[idx].shapenum
    };
    state.objs[idx].shapenum = shape;
    state.objs[idx].recompute_bounds(assets);
    check_rect_clear(assets, state, &state.objs[idx])
}

/// Port of `K4_MOD06.C:F_A9D5` (`ClipToWalls` midclip).
pub fn clip_to_walls(
    assets: &Keen4Assets,
    state: &mut GameState,
    idx: usize,
) {
    let (old_x, old_y, cur_state, cur_hitnorth) = {
        let ob = &state.objs[idx];
        (ob.x, ob.y, ob.state, ob.hitnorth)
    };
    let mut was_clamped = false;

    let push_to_floor = assets
        .exe
        .state(cur_state)
        .map(|s| s.push_to_floor)
        .unwrap_or(false);
    if push_to_floor {
        if cur_hitnorth == 0x19 {
            state.clip_ymove = 0x91;
        } else {
            state.clip_ymove = state.clip_xmove.abs() + 0x10;
            was_clamped = true;
        }
    }

    state.clip_xmove = state.clip_xmove.clamp(-239, 239);
    state.clip_ymove = state.clip_ymove.clamp(-239, 255);
    let xmove = state.clip_xmove;
    let ymove = state.clip_ymove;

    let ob = &mut state.objs[idx];
    ob.x = (ob.x as u16).wrapping_add(xmove as u16) as i32;
    ob.y = (ob.y as u16).wrapping_add(ymove as u16) as i32;
    ob.needtoredraw = 1;

    if ob.shapenum == 0 {
        return;
    }

    let mut cs = ClipScratch {
        old_tiletop: ob.tiletop,
        old_tilebottom: ob.tilebottom,
        old_right: ob.right,
        old_top: ob.top,
        old_left: ob.left,
        old_bottom: ob.bottom,
        old_midx: ob.midx,
        ..Default::default()
    };

    ob.recompute_bounds(assets);
    ob.hitnorth = 0;
    ob.hiteast = 0;
    ob.hitsouth = 0;
    ob.hitwest = 0;

    if ob.clipping != 0 {
        cs.dx_left = (ob.left as u16).wrapping_sub(cs.old_left as u16) as i16 as i32;
        cs.dx_right = (ob.right as u16).wrapping_sub(cs.old_right as u16) as i16 as i32;
        cs.dy_top = (ob.top as u16).wrapping_sub(cs.old_top as u16) as i16 as i32;
        cs.dy_bottom = (ob.bottom as u16).wrapping_sub(cs.old_bottom as u16) as i16 as i32;
        cs.dx_mid = (ob.midx as u16).wrapping_sub(cs.old_midx as u16) as i16 as i32;

        let mut copy = state.objs[idx].clone();
        clip_vert_slopes(assets, state, &mut copy, &cs);
        if idx == 0 {
            if copy.hitnorth == 0 && cs.dy_bottom > 0 {
                snap_corner_floor(assets, state, &mut copy, &cs);
            }
            if copy.hitsouth == 0 && cs.dy_top < 0 {
                snap_corner_ceil(assets, state, &mut copy, &cs);
            }
        }
        clip_horiz_walls(assets, state, &mut copy);
        state.objs[idx] = copy;
    }

    let ob = &mut state.objs[idx];
    if was_clamped && ob.hitnorth == 0 {
        ob.y = old_y as u16 as i32;
        ob.x = (old_x as u16).wrapping_add(xmove as u16) as i32;
        ob.recompute_bounds(assets);
    }

    ob.xmove = (ob.xmove as i16).wrapping_add((ob.x as u16).wrapping_sub(old_x as u16) as i16) as i32;
    ob.ymove = (ob.ymove as i16).wrapping_add((ob.y as u16).wrapping_sub(old_y as u16) as i16) as i32;
}

/// Port of `K4_MOD06.C:FullClipToWalls` (@0xAC66).
pub fn full_clip_to_walls(
    assets: &Keen4Assets,
    state: &mut GameState,
    idx: usize,
) {
    let old_x = state.objs[idx].x;
    let old_y = state.objs[idx].y;

    state.clip_xmove = state.clip_xmove.clamp(-239, 239);
    state.clip_ymove = state.clip_ymove.clamp(-239, 239);
    let xmove = state.clip_xmove;
    let ymove = state.clip_ymove;

    let ob = &mut state.objs[idx];
    ob.x = (ob.x as u16).wrapping_add(xmove as u16) as i32;
    ob.y = (ob.y as u16).wrapping_add(ymove as u16) as i32;
    ob.needtoredraw = 1;

    let (w, h) = match ob.obclass {
        CLASS_KEEN => (0x280, 0x180),
        CLASS_BLUE_BIRD => (0x400, 0x200),
        CLASS_DOPEFISH => (0x580, 0x400),
        CLASS_SCHOOLFISH => (0x100, 0x80),
        _ => {
            crate::obj::quit_game(state, "FullClipToWalls: Bad obclass");
            return;
        }
    };

    let x16 = ob.x as u16;
    let y16 = ob.y as u16;
    let right16 = x16.wrapping_add(w as u16);
    let bottom16 = y16.wrapping_add(h as u16);
    ob.left = x16 as i32;
    ob.right = right16 as i32;
    ob.top = y16 as i32;
    ob.bottom = bottom16 as i32;
    ob.tileleft = (x16 >> 8) as i32;
    ob.tileright = (right16 >> 8) as i32;
    ob.tiletop = (y16 >> 8) as i32;
    ob.tilebottom = (bottom16 >> 8) as i32;
    ob.hitnorth = 0;
    ob.hiteast = 0;
    ob.hitsouth = 0;
    ob.hitwest = 0;

    let mut copy = state.objs[idx].clone();
    if !check_rect_clear(assets, state, &copy) {
        move_obj_horiz(&mut copy, -xmove);
        if check_rect_clear(assets, state, &copy) {
            if xmove > 0 {
                copy.hitwest = 1;
            } else {
                copy.hiteast = 1;
            }
        } else {
            if ymove > 0 {
                copy.hitnorth = 1;
            } else {
                copy.hitsouth = 1;
            }
            move_obj_horiz(&mut copy, xmove);
            move_obj_vert(&mut copy, -ymove);
            if !check_rect_clear(assets, state, &copy) {
                move_obj_horiz(&mut copy, -xmove);
                if xmove > 0 {
                    copy.hitwest = 1;
                } else {
                    copy.hiteast = 1;
                }
            }
        }
    }
    copy.xmove = (copy.xmove as i16).wrapping_add((copy.x as u16).wrapping_sub(old_x as u16) as i16) as i32;
    copy.ymove = (copy.ymove as i16).wrapping_add((copy.y as u16).wrapping_sub(old_y as u16) as i16) as i32;
    copy.recompute_sprite_box_only(assets);
    state.objs[idx] = copy;
}

/// Port of `K4_MOD06.C:F_AE79` (@0xAE79) — clip without push-to-floor or clamps.
pub fn clip_to_walls_noclamp(
    assets: &Keen4Assets,
    state: &mut GameState,
    idx: usize,
) {
    let xmove = state.clip_xmove;
    let ymove = state.clip_ymove;
    let ob = &mut state.objs[idx];
    let old_x = ob.x;
    let old_y = ob.y;
    ob.x = (ob.x as u16).wrapping_add(xmove as u16) as i32;
    ob.y = (ob.y as u16).wrapping_add(ymove as u16) as i32;
    ob.needtoredraw = 1;
    if ob.shapenum == 0 {
        return;
    }

    let mut cs = ClipScratch {
        old_tiletop: ob.tiletop,
        old_tilebottom: ob.tilebottom,
        old_right: ob.right,
        old_top: ob.top,
        old_left: ob.left,
        old_bottom: ob.bottom,
        old_midx: ob.midx,
        ..Default::default()
    };

    ob.recompute_bounds(assets);
    if ob.clipping != 0 {
        cs.dx_left = (ob.left as u16).wrapping_sub(cs.old_left as u16) as i16 as i32;
        cs.dx_right = (ob.right as u16).wrapping_sub(cs.old_right as u16) as i16 as i32;
        cs.dy_top = (ob.top as u16).wrapping_sub(cs.old_top as u16) as i16 as i32;
        cs.dy_bottom = (ob.bottom as u16).wrapping_sub(cs.old_bottom as u16) as i16 as i32;
        cs.dx_mid = (ob.midx as u16).wrapping_sub(cs.old_midx as u16) as i16 as i32;

        let mut copy = state.objs[idx].clone();
        clip_vert_slopes(assets, state, &mut copy, &cs);
        clip_horiz_walls(assets, state, &mut copy);
        state.objs[idx] = copy;
    }

    let ob = &mut state.objs[idx];
    ob.xmove = (ob.xmove as i16).wrapping_add((ob.x as u16).wrapping_sub(old_x as u16) as i16) as i32;
    ob.ymove = (ob.ymove as i16).wrapping_add((ob.y as u16).wrapping_sub(old_y as u16) as i16) as i32;
}

/// Port of `K4_MOD06.C:F_AFCA` (@0xAFCA) — horizontal push out of another sprite.
pub fn push_obj(assets: &Keen4Assets, state: &mut GameState, idx: usize, hit_idx: usize) {
    let ob = &state.objs[idx];
    let hit = &state.objs[hit_idx];
    let dx = (hit.xmove as i16).wrapping_sub(ob.xmove as i16) as i32;
    let d1 = (hit.right as u16).wrapping_sub(ob.left as u16) as i16 as i32;
    let d2 = (ob.right as u16).wrapping_sub(hit.left as u16) as i16 as i32;

    if d1 > 0 && d1 <= dx {
        state.clip_xmove = d1;
        let push = assets
            .exe
            .state(ob.state)
            .map(|s| s.push_to_floor)
            .unwrap_or(false);
        state.clip_ymove = if push { d1 + 0x10 } else { 0 };
        clip_to_walls(assets, state, idx);
        state.objs[idx].hiteast = 1;
        return;
    }
    if d2 > 0 && -dx >= d2 {
        state.clip_xmove = -d2;
        let push = assets
            .exe
            .state(ob.state)
            .map(|s| s.push_to_floor)
            .unwrap_or(false);
        state.clip_ymove = if push { d2 + 0x10 } else { 0 };
        clip_to_walls(assets, state, idx);
        state.objs[idx].hitwest = 1;
    }
}

/// Port of `K4_MOD06.C:F_B063` (@0xB063) — one-way standable platform top.
pub fn clip_to_sprite_top(assets: &Keen4Assets, state: &mut GameState, idx: usize, hit_idx: usize) {
    let ob = &state.objs[idx];
    let hit = &state.objs[hit_idx];
    let dy = (ob.ymove as i16).wrapping_sub(hit.ymove as i16) as i32;
    let d = (ob.bottom as u16).wrapping_sub(hit.top as u16) as i16 as i32;
    if d < 0 || d > dy {
        return;
    }
    if idx == 0 {
        state.riding_obj = Some(hit_idx);
    }
    state.clip_ymove = -d;
    let saved_state = state.objs[idx].state;
    // Temporarily suppress push_to_floor during platform snap (F_B063 saves/zeroes _1c[4])
    state.objs[idx].state = 0x089c; // zero push_to_floor state
    clip_to_walls(assets, state, idx);
    state.objs[idx].state = saved_state;
    if state.objs[idx].hitsouth == 0 {
        state.objs[idx].hitnorth = 0x19;
    }
}

/// Port of `K4_MOD06.C:F_B0D0` (@0xB0D0) — 4-sided solid sprite collision (Bounder, etc.).
pub fn clip_to_sprite(
    assets: &Keen4Assets,
    state: &mut GameState,
    idx: usize,
    hit_idx: usize,
    crush: bool,
) -> bool {
    state.clip_xmove = 0;
    state.clip_ymove = 0;
    let mut killed = false;
    let ob = &state.objs[idx];
    let hit = &state.objs[hit_idx];
    let dx = (hit.xmove as i16).wrapping_sub(ob.xmove as i16) as i32;
    let d1 = (hit.right as u16).wrapping_sub(ob.left as u16) as i16 as i32;
    let d2 = (ob.right as u16).wrapping_sub(hit.left as u16) as i16 as i32;

    if d1 > 0 && dx + 1 >= d1 {
        state.clip_xmove = d1;
        state.objs[idx].xspeed = 0;
        clip_to_walls_noclamp(assets, state, idx);
        if crush && state.objs[idx].hitwest != 0 {
            killed = true;
        }
        state.objs[idx].hiteast = 1;
        return killed;
    }
    if d2 > 0 && -dx + 1 >= d2 {
        state.clip_xmove = -d2;
        state.objs[idx].xspeed = 0;
        clip_to_walls_noclamp(assets, state, idx);
        if crush && state.objs[idx].hiteast != 0 {
            killed = true;
        }
        state.objs[idx].hitwest = 1;
        return killed;
    }

    let dy = (ob.ymove as i16).wrapping_sub(hit.ymove as i16) as i32;
    let d3 = (hit.bottom as u16).wrapping_sub(ob.top as u16) as i16 as i32;
    let d4 = (ob.bottom as u16).wrapping_sub(hit.top as u16) as i16 as i32;
    if d4 >= 0 && d4 <= dy {
        if idx == 0 {
            state.riding_obj = Some(hit_idx);
        }
        state.clip_ymove = -d4;
        clip_to_walls_noclamp(assets, state, idx);
        if crush && state.objs[idx].hitsouth != 0 {
            killed = true;
        }
        if state.objs[idx].hitsouth == 0 {
            state.objs[idx].hitnorth = 0x19;
        }
        return killed;
    }
    if d3 >= 0 && d3 <= dy {
        state.clip_ymove = d3;
        clip_to_walls(assets, state, idx);
        if crush && state.objs[idx].hitnorth != 0 {
            killed = true;
        }
        state.objs[idx].hitsouth = 0x19;
    }
    killed
}

/// Port of `K4_MOD06.C:F_B590` (`OnScreen`).
pub fn on_screen(state: &GameState, ob: &Obj) -> bool {
    let origin_xtile = (state.origin_x as u16) >> 8;
    let origin_ytile = (state.origin_y as u16) >> 8;
    let right_tile = origin_xtile.wrapping_add(20);
    let bottom_tile = origin_ytile.wrapping_add(13);
    !((ob.tileright as u16) < origin_xtile
        || (ob.tilebottom as u16) < origin_ytile
        || (ob.tileleft as u16) > right_tile
        || (ob.tiletop as u16) > bottom_tile)
}

/// Port of `K4_MOD06.C:F_B5C6` (`DoGravity` +4 per odd tic, terminal +70).
pub fn do_gravity(ob: &mut Obj, lasttimecount: i32, tics: i32, ymove: &mut i32) {
    for i in (lasttimecount - tics)..lasttimecount {
        if (i & 1) != 0 {
            if ob.yspeed < 0 && ob.yspeed >= -4 {
                *ymove += ob.yspeed;
                ob.yspeed = 0;
                return;
            }
            ob.yspeed += 4;
            if ob.yspeed > 0x46 {
                ob.yspeed = 0x46;
            }
        }
        *ymove += ob.yspeed;
    }
}

/// Port of `K4_MOD06.C:F_B645` (`DoWeakGravity` +3 per odd tic, terminal +70).
pub fn do_weak_gravity(ob: &mut Obj, lasttimecount: i32, tics: i32, ymove: &mut i32) {
    for i in (lasttimecount - tics)..lasttimecount {
        if (i & 1) != 0 {
            if ob.yspeed < 0 && ob.yspeed >= -3 {
                *ymove += ob.yspeed;
                ob.yspeed = 0;
                return;
            }
            ob.yspeed += 3;
            if ob.yspeed > 0x46 {
                ob.yspeed = 0x46;
            }
        }
        *ymove += ob.yspeed;
    }
}

/// Port of `K4_MOD06.C:F_B6C4` (`DoTinyGravity` — preserves shipped `(i == 0) & 3` behavior).
pub fn do_tiny_gravity(ob: &mut Obj, lasttimecount: i32, tics: i32, ymove: &mut i32) {
    for i in (lasttimecount - tics)..lasttimecount {
        if (if i == 0 { 1 } else { 0 } & 3) != 0 {
            ob.yspeed += 1;
            if ob.yspeed > 0x46 {
                ob.yspeed = 0x46;
            }
        }
        *ymove += ob.yspeed;
    }
}

/// Port of `K4_MOD06.C:F_B72E` (`AccelerateX`).
pub fn accelerate_x(
    ob: &mut Obj,
    accel: i32,
    limit: i32,
    lasttimecount: i32,
    tics: i32,
    xmove: &mut i32,
) {
    let mut neg = ob.xspeed < 0;
    for i in (lasttimecount - tics)..lasttimecount {
        if (i & 1) != 0 {
            ob.xspeed += accel;
            let now_neg = ob.xspeed < 0;
            if now_neg != neg {
                neg = now_neg;
                ob.xdir = if neg { -1 } else { 1 };
            }
            ob.xspeed = ob.xspeed.clamp(-limit, limit);
        }
        *xmove += ob.xspeed;
    }
}

/// Port of `K4_MOD06.C:F_B7CF` (`AccelerateXv`).
pub fn accelerate_xv(
    ob: &mut Obj,
    accel: i32,
    limit: i32,
    lasttimecount: i32,
    tics: i32,
    xmove: &mut i32,
) {
    for i in (lasttimecount - tics)..lasttimecount {
        if (i & 1) != 0 {
            ob.xspeed = (ob.xspeed + accel).clamp(-limit, limit);
        }
        *xmove += ob.xspeed;
    }
}

/// Port of `K4_MOD06.C:F_B847` (`AccelerateYv`).
pub fn accelerate_yv(
    ob: &mut Obj,
    accel: i32,
    limit: i32,
    lasttimecount: i32,
    tics: i32,
    ymove: &mut i32,
) {
    for i in (lasttimecount - tics)..lasttimecount {
        if (i & 1) != 0 {
            ob.yspeed = (ob.yspeed + accel).clamp(-limit, limit);
        }
        *ymove += ob.yspeed;
    }
}

/// Port of `K4_MOD06.C:F_B8BF` (`FrictionX`).
pub fn friction_x(ob: &mut Obj, lasttimecount: i32, tics: i32, xmove: &mut i32) {
    let neg = ob.xspeed < 0;
    let step = if ob.xspeed > 0 {
        -1
    } else if ob.xspeed < 0 {
        1
    } else {
        0
    };
    for i in (lasttimecount - tics)..lasttimecount {
        if (i & 1) != 0 {
            ob.xspeed += step;
            if (ob.xspeed < 0) != neg {
                ob.xspeed = 0;
            }
        }
        *xmove += ob.xspeed;
    }
}

/// Port of `K4_MOD06.C:F_B9C5` (`StunObj`).
pub fn stun_obj(
    ctx: &mut SimCtx<'_>,
    state: &mut GameState,
    idx: usize,
    shot_idx: usize,
    stun_state: u16,
) {
    explode_shot(ctx, state, shot_idx);
    state.objs[idx].temp1 = 0;
    state.objs[idx].temp2 = 0;
    state.objs[idx].temp3 = 0;
    state.objs[idx].temp4 = state.objs[idx].obclass as i32;
    change_state(ctx.assets, state, idx, stun_state);
    state.objs[idx].obclass = crate::obj::CLASS_STUNNED;
}

/// Port of `K4_MOD06.C:F_BAC5` (`R_Walk`) & `F_BB77` (`R_WalkNoSlope`).
pub fn r_walk(
    assets: &Keen4Assets,
    state: &mut GameState,
    idx: usize,
    check_slope_bits: bool,
) {
    let ob = &mut state.objs[idx];
    let turn = if ob.xdir == 1 && ob.hitwest != 0 {
        ob.x = (ob.x as u16).wrapping_sub(ob.xmove as u16) as i32;
        ob.xdir = -1;
        true
    } else if ob.xdir == -1 && ob.hiteast != 0 {
        ob.x = (ob.x as u16).wrapping_sub(ob.xmove as u16) as i32;
        ob.xdir = 1;
        true
    } else if ob.hitnorth == 0 || (check_slope_bits && (ob.hitnorth & !7) != 0) {
        let step = if check_slope_bits {
            (ob.xmove as u16).wrapping_shl(1)
        } else {
            ob.xmove as u16
        };
        ob.x = (ob.x as u16).wrapping_sub(step) as i32;
        ob.xdir = -ob.xdir;
        true
    } else {
        false
    };
    if turn {
        let r = next_rnd(assets, &mut state.rnd_index);
        state.objs[idx].nothink = (r >> 5) as i16;
        let st = state.objs[idx].state;
        change_state(assets, state, idx, st);
    }
}

/// Port of `K4_MOD06.C:F_BC43` (`StunnedReact`).
pub fn r_stunned(assets: &Keen4Assets, state: &mut GameState, idx: usize) {
    let ob = &mut state.objs[idx];
    if ob.hitwest != 0 || ob.hiteast != 0 {
        ob.xspeed = 0;
    }
    if ob.hitsouth != 0 {
        ob.yspeed = 0;
    }
    if ob.hitnorth != 0 {
        ob.xspeed = 0;
        ob.yspeed = 0;
        let next_st = assets
            .exe
            .state(ob.state)
            .map(|s| s.next_state)
            .unwrap_or(0);
        if next_st != 0 {
            change_state(assets, state, idx, next_st);
        }
    }

    let ob = &mut state.objs[idx];
    let (dx, dy) = match ob.temp4 {
        19 => (0, -64),
        8 => (0x80, -128),
        26 => (0x80, 0),
        15 => (0x40, -128),
        12 => (0x40, -350),
        18 => (0, -128),
        16 => (-64, -128),
        5 => (0, -128),
        _ => (0, 0),
    };
    ob.temp1 += state.tics;
    if ob.temp1 > 10 {
        ob.temp1 -= 10;
        ob.temp2 += 1;
        if ob.temp2 == 3 {
            ob.temp2 = 0;
        }
    }
    ob.extra_sprite = Some(ExtraSprite {
        x: ob.x + dx,
        y: ob.y + dy,
        shapenum: (0xa4 + ob.temp2) as i16,
        priority: 3,
    });
}

/// Helper used by actors checking `INTILE` at an arbitrary tile.
pub fn tile_intile_no_prio(assets: &Keen4Assets, state: &GameState, tx: i32, ty: i32) -> u8 {
    intile_at(assets, state, tx, ty) & 0x7f
}
