use crate::actors_mod10;
use crate::actors_mod11;
use crate::actors_mod12;
use crate::keen;
use crate::obj::remove_obj;
use crate::physics::{
    clip_to_walls, do_gravity, do_weak_gravity, full_clip_to_walls, r_stunned, r_walk,
};
use crate::types::{GameState, SimCtx};
use crate::worldmap;
use ck4_formats::Keen4Assets;

/// Port of `K4_MOD06.C:F_B4BC` (`NewState`). Sets state, updates shape & bbox (without solid clip).
pub fn new_state(assets: &Keen4Assets, state: &mut GameState, idx: usize, new_st: u16) {
    state.objs[idx].state = new_st;
    if let Some(st) = assets.exe.state(new_st) {
        if st.right_shape != 0 {
            state.objs[idx].shapenum = if state.objs[idx].xdir > 0 {
                st.right_shape
            } else {
                st.left_shape
            };
        }
        if state.objs[idx].shapenum == -1 {
            state.objs[idx].shapenum = 0;
        }
    }
    let save_clip = state.objs[idx].clipping;
    state.objs[idx].clipping = 0;
    state.clip_xmove = 0;
    state.clip_ymove = 0;
    clip_to_walls(assets, state, idx);
    state.objs[idx].clipping = save_clip;
    if save_clip == 2 {
        full_clip_to_walls(assets, state, idx);
    } else if save_clip == 1 {
        clip_to_walls(assets, state, idx);
    }
}

/// Port of `K4_MOD06.C:F_B53A` (`ChangeState`). Sets state, zeroes `ticcount`, updates shape & bbox.
pub fn change_state(assets: &Keen4Assets, state: &mut GameState, idx: usize, new_st: u16) {
    state.objs[idx].state = new_st;
    state.objs[idx].ticcount = 0;
    if let Some(st) = assets.exe.state(new_st) {
        if st.right_shape != 0 {
            state.objs[idx].shapenum = if state.objs[idx].xdir > 0 {
                st.right_shape
            } else {
                st.left_shape
            };
        }
        if state.objs[idx].shapenum == -1 {
            state.objs[idx].shapenum = 0;
        }
    }
    state.objs[idx].needtoredraw = 1;
    state.clip_xmove = 0;
    state.clip_ymove = 0;
    if state.objs[idx].hitnorth != 0x19 {
        clip_to_walls(assets, state, idx);
    }
}

/// Port of `K4_MOD06.C:F_B21E` (`StateMachine`).
fn step_state_machine(
    ctx: &mut SimCtx<'_>,
    state: &mut GameState,
    idx: usize,
    n: i32,
) -> i32 {
    let st_off = state.objs[idx].state;
    let Some(st) = ctx.assets.exe.state(st_off).copied() else {
        return 0;
    };

    if st.progress == 2 {
        if st.think_addr != 0 {
            if state.objs[idx].nothink != 0 {
                state.objs[idx].nothink -= 1;
            } else {
                dispatch_think(ctx, state, idx, st.think_addr);
            }
        }
        return 0;
    }

    let newt = state.objs[idx].ticcount + n;
    if st.tictime as i32 > newt || st.tictime == 0 {
        state.objs[idx].ticcount = newt;
        if st.progress == 1 || st.progress == 4 {
            let ob = &state.objs[idx];
            if ob.xdir != 0 {
                state.clip_xmove += if ob.xdir == 1 {
                    st.xmove as i32 * n
                } else {
                    -n * st.xmove as i32
                };
            }
            if ob.ydir != 0 {
                state.clip_ymove += if ob.ydir == 1 {
                    st.ymove as i32 * n
                } else {
                    -n * st.ymove as i32
                };
            }
        }
        if st.progress == 4 || st.progress == 3 {
            if st.think_addr != 0 {
                if state.objs[idx].nothink != 0 {
                    state.objs[idx].nothink -= 1;
                } else {
                    dispatch_think(ctx, state, idx, st.think_addr);
                }
            }
        }
        return 0;
    }

    let d1 = st.tictime as i32 - state.objs[idx].ticcount;
    let d2 = newt - st.tictime as i32;
    state.objs[idx].ticcount = 0;

    if st.progress == 1 || st.progress == 4 {
        let ob = &state.objs[idx];
        if ob.xdir != 0 {
            state.clip_xmove += if ob.xdir == 1 {
                st.xmove as i32 * d1
            } else {
                -d1 * st.xmove as i32
            };
        }
        if ob.ydir != 0 {
            state.clip_ymove += if ob.ydir == 1 {
                st.ymove as i32 * d1
            } else {
                -d1 * st.ymove as i32
            };
        }
    } else {
        let ob = &state.objs[idx];
        if ob.xdir != 0 {
            state.clip_xmove += if ob.xdir == 1 {
                st.xmove as i32
            } else {
                -(st.xmove as i32)
            };
        }
        if ob.ydir != 0 {
            state.clip_ymove += if ob.ydir == 1 {
                st.ymove as i32
            } else {
                -(st.ymove as i32)
            };
        }
    }

    if st.think_addr != 0 {
        if state.objs[idx].nothink != 0 {
            state.objs[idx].nothink -= 1;
        } else {
            dispatch_think(ctx, state, idx, st.think_addr);
        }
    }

    if state.objs[idx].state == st.offset {
        state.objs[idx].state = st.next_state;
    } else if state.objs[idx].state == 0 {
        return 0;
    }
    d2
}

/// Port of `K4_MOD06.C:F_B3C7` (`DoActor`).
pub fn do_actor(ctx: &mut SimCtx<'_>, state: &mut GameState, idx: usize) {
    state.clip_xmove = 0;
    state.clip_ymove = 0;
    state.objs[idx].xmove = 0;
    state.objs[idx].ymove = 0;
    let old_shape = state.objs[idx].shapenum;
    let mut prev_state = state.objs[idx].state;

    let mut tc = step_state_machine(ctx, state, idx, state.tics);
    if state.objs[idx].state != prev_state {
        state.objs[idx].ticcount = 0;
        prev_state = state.objs[idx].state;
    }

    while tc != 0 {
        let cur_st = match ctx.assets.exe.state(prev_state) {
            Some(s) => *s,
            None => break,
        };
        if !cur_st.skippable && (cur_st.tictime as i32) <= tc {
            tc = step_state_machine(ctx, state, idx, (cur_st.tictime as i32) - 1);
        } else {
            tc = step_state_machine(ctx, state, idx, tc);
        }
        if state.objs[idx].state != prev_state {
            state.objs[idx].ticcount = 0;
            prev_state = state.objs[idx].state;
        }
    }

    if state.objs[idx].state == 0 {
        remove_obj(state, idx);
        return;
    }

    if let Some(st) = ctx.assets.exe.state(state.objs[idx].state) {
        if st.right_shape != 0 {
            state.objs[idx].shapenum = if state.objs[idx].xdir > 0 {
                st.right_shape
            } else {
                st.left_shape
            };
        }
        if state.objs[idx].shapenum == -1 {
            state.objs[idx].shapenum = 0;
        }
    }

    if state.clip_xmove != 0
        || state.clip_ymove != 0
        || state.objs[idx].shapenum != old_shape
        || state.objs[idx].hitnorth == 0x19
    {
        if state.objs[idx].clipping == 2 {
            full_clip_to_walls(ctx.assets, state, idx);
        } else {
            clip_to_walls(ctx.assets, state, idx);
        }
    }
}

pub fn has_think_handler(addr: u32) -> bool {
    matches!(
        addr,
        0x0B9F9
            | 0x0BA15
            | 0x0BA31
            | 0x0BA4F
            | 0x0BC32
            | 0x0BFA4
            | 0x0BFBC
            | 0x0BFD5
            | 0x0C105
            | 0x0C1CC
            | 0x0C20A
            | 0x0C252
            | 0x0C39C
            | 0x0C548
            | 0x0C5B2
            | 0x0C629
            | 0x0C7A4
            | 0x0C8CB
            | 0x0CA39
            | 0x0CA65
            | 0x0CC43
            | 0x0CCF9
            | 0x0CD8C
            | 0x0CE41
            | 0x0CE50
            | 0x0CF05
            | 0x0D0BA
            | 0x0D0D9
            | 0x0D104
            | 0x0D10F
            | 0x0D129
            | 0x0E507
            | 0x0E548
            | 0x0E603
            | 0x0E67E
            | 0x0EA1A
            | 0x0EA45
            | 0x0EAA3
            | 0x0EBBC
            | 0x0EDD7
            | 0x0FC69
            | 0x0FDF5
            | 0x10004
            | 0x10061
            | 0x10089
            | 0x100B1
            | 0x100D9
            | 0x10101
            | 0x10129
            | 0x10151
            | 0x10224
            | 0x102AA
            | 0x1033D
            | 0x1037A
            | 0x10465
            | 0x1057D
            | 0x1074B
            | 0x107A9
            | 0x10ACB
            | 0x10BB9
            | 0x10CC3
            | 0x10DC3
            | 0x10DE3
            | 0x10E06
            | 0x10E26
            | 0x10F5E
            | 0x10FCA
            | 0x1107C
            | 0x1115D
            | 0x111F6
            | 0x1126E
            | 0x114C2
            | 0x11894
            | 0x11A96
            | 0x11EA1
            | 0x11ED4
            | 0x11F4D
            | 0x11FEB
            | 0x1219C
            | 0x12406
            | 0x1246A
            | 0x12672
            | 0x12683
            | 0x126EC
            | 0x127E0
            | 0x12884
            | 0x128E6
            | 0x12A68
            | 0x12B23
            | 0x12B8A
            | 0x12BAD
            | 0x12D73
            | 0x12E58
    )
}

pub fn has_contact_handler(addr: u32) -> bool {
    matches!(
        addr,
        0x0BA82
            | 0x0BC32
            | 0x0D219
            | 0x0D3A2
            | 0x0FEA8
            | 0x103BE
            | 0x10490
            | 0x105F9
            | 0x10812
            | 0x1084C
            | 0x10AEE
            | 0x10B1A
            | 0x10C29
            | 0x10C82
            | 0x10EAF
            | 0x10ECE
            | 0x110CF
            | 0x11282
            | 0x114E5
            | 0x1162B
            | 0x1168A
            | 0x1194E
            | 0x11974
            | 0x121EB
            | 0x124CB
            | 0x12511
            | 0x12922
            | 0x12CF8
            | 0x12F82
    )
}

pub fn has_react_handler(addr: u32) -> bool {
    matches!(
        addr,
        0x0BA9E
            | 0x0BAC5
            | 0x0BB77
            | 0x0BC32
            | 0x0BC43
            | 0x0D7EB
            | 0x0D812
            | 0x0D8CB
            | 0x0D9B0
            | 0x0DCE9
            | 0x0DDD9
            | 0x0EC84
            | 0x0FF75
            | 0x104BE
            | 0x10873
            | 0x10917
            | 0x10951
            | 0x10986
            | 0x10CDD
            | 0x11033
            | 0x112B0
            | 0x11307
            | 0x11362
            | 0x116D0
            | 0x119C2
            | 0x11CA8
            | 0x12350
            | 0x12533
            | 0x125A0
            | 0x129AE
            | 0x12C13
    )
}

pub fn dispatch_think(
    ctx: &mut SimCtx<'_>,
    state: &mut GameState,
    idx: usize,
    addr: u32,
) {
    match addr {
        // K4_MOD06
        0x0B9F9 => {
            let ltc = state.lasttimecount;
            let tics = state.tics;
            let ob = &mut state.objs[idx];
            do_gravity(ob, ltc, tics, &mut state.clip_ymove);
            state.clip_xmove = ob.xspeed * tics;
        }
        0x0BA15 => {
            let ltc = state.lasttimecount;
            let tics = state.tics;
            let ob = &mut state.objs[idx];
            do_weak_gravity(ob, ltc, tics, &mut state.clip_ymove);
            state.clip_xmove = ob.xspeed * tics;
        }
        0x0BA31 => {
            let tics = state.tics;
            let ob = &state.objs[idx];
            state.clip_xmove = ob.xspeed * tics;
            state.clip_ymove = ob.yspeed * tics;
        }
        0x0BA4F => {
            state.objs[idx].needtoredraw = 1;
        }
        0x0BC32 => crate::obj::quit_game(state, "Object with bad state!"),

        // K4_MOD07 (Keen)
        0x0BFA4 => ctx.play_sfx(0),
        0x0BFBC => ctx.play_sfx(1),
        0x0BFD5 => keen::t_stand(ctx, state, idx),
        0x0C105 => keen::t_pause(ctx, state, idx),
        0x0C1CC => keen::t_read(state, idx),
        0x0C20A => keen::t_lookup(ctx, state, idx),
        0x0C252 => keen::t_lookdown(ctx, state, idx),
        0x0C39C => keen::t_walk(ctx, state, idx),
        0x0C548 => keen::t_align(ctx, state, idx),
        0x0C5B2 => keen::t_enter_door(ctx, state, idx),
        0x0C629 => keen::t_switch(ctx, state, idx),
        0x0C7A4 => keen::t_place_gem(ctx, state, idx),
        0x0C8CB => keen::t_air(ctx, state, idx),
        0x0CA39 => keen::t_pogo_bounce(ctx, state, idx),
        0x0CA65 => keen::t_pogo(ctx, state, idx),
        0x0CC43 => keen::t_pole_sit(ctx, state, idx),
        0x0CCF9 => keen::t_pole_up(ctx, state, idx),
        0x0CD8C => keen::t_pole_down(ctx, state, idx),
        0x0CE41 => state.objs[idx].clipping = 1,
        0x0CE50 => keen::t_ledge_hang(ctx.assets, state, idx),
        0x0CF05 => keen::t_shoot(ctx, state, idx),
        0x0D0BA => {
            if state.objs[idx].xdir == 1 {
                state.clip_xmove = 0x80;
            } else {
                state.clip_ymove = -0x80;
            }
        }
        0x0D0D9 => {
            state.clip_xmove = if state.objs[idx].xdir == 1 { 0x80 } else { -0x80 };
            state.clip_ymove = -0x80;
        }
        0x0D104 => {
            state.clip_ymove = -0x80;
        }
        0x0D10F => {
            state.objs[idx].clipping = 1;
            state.objs[idx].priority = 1;
            state.clip_ymove = 0x80;
        }
        0x0D129 => keen::t_die(ctx, state, idx),

        // K4_MOD08 (World Map, Flags, Shots, Gem Door)
        0x0E507 => worldmap::t_map_keen_stand(ctx, state, idx),
        0x0E548 => worldmap::t_map_keen_walk(ctx, state, idx),
        0x0E603 => worldmap::t_map_foot_fly(state, idx),
        0x0E67E => worldmap::t_map_keen_swim(ctx, state, idx),
        0x0EA1A => worldmap::t_flag_throw(ctx, state, idx),
        0x0EA45 => worldmap::t_flag_arc(ctx, state, idx),
        0x0EAA3 => worldmap::t_flag_land(ctx, state, idx),
        0x0EBBC => worldmap::t_stunner_shot(ctx, state, idx),
        0x0EDD7 => worldmap::t_door_open(ctx, state, idx),

        // K4_MOD09 (Scuba Keen)
        0x0FC69 => worldmap::t_scuba_idle(ctx, state, idx),
        0x0FDF5 => worldmap::t_scuba_move(ctx, state, idx),

        // K4_MOD10
        0x10004 => actors_mod10::t_miragia_copy(ctx.assets, state, idx, 0),
        0x10061 => actors_mod10::t_miragia_copy(ctx.assets, state, idx, 1),
        0x10089 => actors_mod10::t_miragia_copy(ctx.assets, state, idx, 2),
        0x100B1 => actors_mod10::t_miragia_copy(ctx.assets, state, idx, 3),
        0x100D9 => actors_mod10::t_miragia_copy(ctx.assets, state, idx, 4),
        0x10101 => actors_mod10::t_miragia_copy(ctx.assets, state, idx, 5),
        0x10129 => actors_mod10::t_miragia_copy(ctx.assets, state, idx, 6),
        0x10151 => actors_mod10::t_miragia_wait(ctx.assets, state, idx),
        0x10224 => actors_mod10::t_popup_erase(state, idx),
        0x102AA => actors_mod10::t_council(ctx, state, idx),
        0x1033D => actors_mod10::t_slug(ctx, state, idx),
        0x1037A => actors_mod10::t_slug_poo(ctx, state, idx),
        0x10465 => actors_mod10::t_mushroom(ctx, state, idx),
        0x1057D => actors_mod10::t_bird_unfreeze(state, idx),
        0x1074B => actors_mod10::t_bird_walk(ctx, state, idx),
        0x107A9 => actors_mod10::t_bird_fly(state, idx),
        0x10ACB => actors_mod10::t_arachnut(state, idx),
        0x10BB9 => actors_mod10::t_skypest_fly(ctx, state, idx),
        0x10CC3 => actors_mod10::t_skypest_ground(state, idx),

        // K4_MOD11
        0x10DC3 => actors_mod11::t_worm_slide(state, idx),
        0x10DE3 => actors_mod11::t_worm_peek1(state, idx),
        0x10E06 => actors_mod11::t_worm_peek2(state, idx),
        0x10E26 => actors_mod11::t_worm_wait(ctx, state, idx),
        0x10F5E => actors_mod11::t_cloud_float(ctx, state, idx),
        0x10FCA => actors_mod11::t_cloud_strike(state, idx),
        0x1107C => actors_mod11::t_cloud_bolt(ctx, state, idx),
        0x1115D => actors_mod11::t_berkeloid_float(ctx, state, idx),
        0x111F6 => actors_mod11::t_berkeloid_throw(ctx, state, idx),
        0x1126E => {
            state.objs[idx].nothink = 4;
            state.objs[idx].needtoredraw = 1;
        }
        0x114C2 => actors_mod11::t_inchworm(ctx, state, idx),
        0x11894 => actors_mod11::t_lick_hop(ctx, state, idx),
        0x11A96 => actors_mod11::t_platform_move(state, idx),
        0x11EA1 => actors_mod11::t_drop_plat_wait(state, idx),
        0x11ED4 => actors_mod11::t_drop_plat_fall(state, idx),
        0x11F4D => actors_mod11::t_drop_plat_rise(state, idx),

        // K4_MOD12
        0x11FEB => actors_mod12::t_smirky_wait(ctx, state, idx),
        0x1219C => actors_mod12::t_smirky_teleport(ctx, state, idx),
        0x12406 => actors_mod12::t_mimrock_sit(state, idx),
        0x1246A => actors_mod12::t_mimrock_walk(state, idx),
        0x12672 => state.playstate = 1,
        0x12683 => actors_mod12::t_dopefish_swim(state, idx),
        0x126EC => actors_mod12::t_dopefish_eat(ctx, state, idx),
        0x127E0 => actors_mod12::t_dopefish_return(ctx.assets, state, idx),
        0x12884 => actors_mod12::t_bubble_rise(ctx, state, idx),
        0x128E6 => actors_mod12::t_keen_eaten(ctx.assets, state, idx),
        0x12A68 => actors_mod12::t_schoolfish_swim(state, idx),
        0x12B23 => actors_mod12::t_sprite_hover(state, idx),
        0x12B8A => actors_mod12::t_sprite_aim(state, idx),
        0x12BAD => actors_mod12::t_sprite_shoot(ctx, state, idx),
        0x12D73 => actors_mod12::t_lindsey_float(state, idx),
        0x12E58 => actors_mod12::t_dart_gun(ctx, state, idx),

        _ => {}
    }
}

pub fn dispatch_contact(
    ctx: &mut SimCtx<'_>,
    state: &mut GameState,
    idx: usize,
    hit_idx: usize,
    addr: u32,
) {
    match addr {
        // K4_MOD06
        0x0BA82 => {
            if state.objs[hit_idx].obclass == crate::obj::CLASS_KEEN {
                keen::kill_keen(ctx, state);
            }
        }
        0x0BC32 => crate::obj::quit_game(state, "Object with bad state!"),

        // K4_MOD07 (Keen)
        0x0D219 => keen::c_keen(ctx, state, idx, hit_idx),
        0x0D3A2 => keen::c_keen_pole(ctx, state, idx, hit_idx),

        // K4_MOD09 (Scuba Keen)
        0x0FEA8 => worldmap::c_scuba_keen(ctx, state, idx, hit_idx),

        // K4_MOD10
        0x103BE => actors_mod10::c_slug(ctx, state, idx, hit_idx),
        0x10490 => actors_mod10::c_mushroom(ctx, state, hit_idx),
        0x105F9 => actors_mod10::c_egg(ctx, state, idx, hit_idx),
        0x10812 => actors_mod10::c_bird_fly(ctx, state, idx, hit_idx),
        0x1084C => actors_mod10::c_bird_stunned(ctx, state, idx, hit_idx),
        0x10AEE => actors_mod10::c_arachnut(ctx, state, idx, hit_idx),
        0x10B1A => actors_mod10::c_arachnut_stunned(ctx, state, idx, hit_idx),
        0x10C29 => actors_mod10::c_skypest_fly(ctx, state, idx, hit_idx),
        0x10C82 => actors_mod10::c_skypest_landed(ctx, state, idx, hit_idx),

        // K4_MOD11
        0x10EAF => actors_mod11::c_worm_harm(ctx, state, idx, hit_idx),
        0x10ECE => actors_mod11::c_worm_bite(ctx, state, idx, hit_idx),
        0x110CF => actors_mod11::c_cloud_sleep(ctx.assets, state, idx, hit_idx),
        0x11282 => actors_mod11::c_berkeloid(ctx, state, hit_idx),
        0x114E5 => actors_mod11::c_inchworm(ctx, state, idx, hit_idx),
        0x1162B => {}
        0x1168A => actors_mod11::c_bounder(ctx, state, idx, hit_idx),
        0x1194E => actors_mod11::c_lick_stun(ctx, state, idx, hit_idx),
        0x11974 => actors_mod11::c_lick_fire(ctx, state, idx, hit_idx),

        // K4_MOD12
        0x121EB => actors_mod12::c_smirky(ctx, state, idx, hit_idx),
        0x124CB => actors_mod12::c_mimrock_stealth(ctx, state, idx, hit_idx),
        0x12511 => actors_mod12::c_mimrock_jump(ctx, state, idx, hit_idx),
        0x12922 => actors_mod12::c_dopefish(ctx, state, idx, hit_idx),
        0x12CF8 => actors_mod12::c_mine(ctx, state, idx, hit_idx),
        0x12F82 => actors_mod12::c_wetsuit(ctx, state, idx, hit_idx),

        _ => {}
    }
}

pub fn dispatch_react(ctx: &mut SimCtx<'_>, state: &mut GameState, idx: usize, addr: u32) {
    match addr {
        // K4_MOD06
        0x0BA9E => {}
        0x0BC32 => crate::obj::quit_game(state, "Object with bad state!"),
        0x0BAC5 => r_walk(ctx.assets, state, idx, false),
        0x0BB77 => r_walk(ctx.assets, state, idx, true),
        0x0BC43 => r_stunned(ctx.assets, state, idx),

        // K4_MOD07 (Keen)
        0x0D7EB => {}
        0x0D812 => keen::r_keen_stand(ctx, state, idx),
        0x0D8CB => keen::r_keen_walk(ctx, state, idx),
        0x0D9B0 => keen::r_keen_air(ctx, state, idx),
        0x0DCE9 => keen::r_keen_pogo(ctx, state, idx),
        0x0DDD9 => keen::r_keen_pole_down(ctx, state, idx),

        // K4_MOD08
        0x0EC84 => worldmap::r_stunner_shot(ctx, state, idx),

        // K4_MOD09
        0x0FF75 => worldmap::r_scuba_keen(state, idx),

        // K4_MOD10
        0x104BE => actors_mod10::r_mushroom(ctx, state, idx),
        0x10873 => actors_mod10::r_bird_walk(ctx, state, idx),
        0x10917 => actors_mod10::r_bird_recover(ctx.assets, state, idx),
        0x10951 => actors_mod10::r_bird_stunned(state, idx),
        0x10986 => actors_mod10::r_bird_fly(ctx.assets, state, idx),
        0x10CDD => actors_mod10::r_skypest_fly(ctx.assets, state, idx),

        // K4_MOD11
        0x11033 => actors_mod11::r_cloud(state, idx),
        0x112B0 => actors_mod11::r_flame_drop(ctx, state, idx),
        0x11307 => actors_mod11::r_berkeloid_bob(ctx.assets, state, idx),
        0x11362 => actors_mod11::r_berkeloid_throw(ctx.assets, state, idx),
        0x116D0 => actors_mod11::r_bounder(ctx, state, idx),
        0x119C2 => actors_mod11::r_lick(ctx.assets, state, idx),
        0x11CA8 => actors_mod11::r_platform_move(state, idx),

        // K4_MOD12
        0x12350 => actors_mod12::r_smirky(ctx.assets, state, idx),
        0x12533 => actors_mod12::r_mimrock_walk(ctx, state, idx),
        0x125A0 => actors_mod12::r_mimrock_jump(ctx, state, idx),
        0x129AE => actors_mod12::r_bubble(state, idx),
        0x12C13 => actors_mod12::r_shot_wall(state, idx),

        _ => {}
    }
}
