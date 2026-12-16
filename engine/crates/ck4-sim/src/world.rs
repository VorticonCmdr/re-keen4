//! World & level loading: `ScanInfoPlane` (`K4_MOD09.C:F_EE55`),
//! `ScanWorldFlags` (`K4_MOD03.C:Func6634`), initial attract state, and `NewGame`.

use ck4_formats::Keen4Assets;

use crate::actors_mod10::{
    spawn_arachnut, spawn_bird, spawn_bonus, spawn_council, spawn_egg, spawn_miragia,
    spawn_mushroom, spawn_skypest, spawn_slug,
};
use crate::actors_mod11::{
    spawn_berkeloid, spawn_bounder, spawn_cloud, spawn_drop_platform, spawn_foot, spawn_inchworm,
    spawn_lick, spawn_moving_platform, spawn_wormouth,
};
use crate::actors_mod12::{
    spawn_dart_gun, spawn_dopefish, spawn_lindsey, spawn_mimrock, spawn_mine, spawn_schoolfish,
    spawn_smirky, spawn_water_sprite, spawn_wetsuit,
};
use crate::keen::spawn_keen;
use crate::obj::{init_obj_array, ACTIVE_ALWAYS, ACTIVE_NO};
use crate::rng::init_rnd_t;
use crate::types::{ControlFrame, Difficulty, GameMode, GameState, TerminatorPhase, CLASSIC_W};
use crate::worldmap::{
    spawn_flag, spawn_flip_flag, spawn_map_keen, spawn_scuba_keen, update_camera_center,
};

pub const WORLD_MAP_INDEX: usize = 0;
pub const HIGH_SCORES_MAP_INDEX: usize = 19;
pub const MINTICS: i32 = 2;
pub const DEMOTICS: i32 = 3;
pub const MAX_SCROLL_EDGES: usize = 6;

pub fn initial_terminator_phase(assets: &Keen4Assets) -> TerminatorPhase {
    let keen_w = assets
        .ega
        .terminator_keen
        .as_ref()
        .map(|k| k.width as i32)
        .unwrap_or(1080);
    let lim = (0x78 - keen_w - 0x140).abs();
    TerminatorPhase::Pan {
        acc: 0,
        lim,
        credit_idx: 0,
        credit_y: 0xf0,
        credit_step: -1,
        credit_last_y: 0,
    }
}

/// Creates a clean initial `GameState` starting in `TerminatorIntro` (`DemoLoop` case 0).
pub fn initial_game_state(assets: &Keen4Assets) -> GameState {
    let mut state = GameState {
        mode: GameMode::TerminatorIntro {
            phase: initial_terminator_phase(assets),
            cycle_step: 0,
        },
        difficulty: Difficulty::Normal,
        current_map: WORLD_MAP_INDEX,
        world_x: 0,
        world_y: 0,
        completed_levels: [false; 25],
        just_completed: None,
        score: 0,
        next_extra_life: 20_000,
        ammo: 5,
        drops: 0,
        has_wetsuit: false,
        council_rescued: 0,
        gems: [0; 4],
        lives: 3,
        playstate: 0,
        is_demo: false,
        tick: 0,
        anim_tick: 0,
        tics: DEMOTICS,
        lasttimecount: DEMOTICS,
        play_tic_acc: 0,
        play_first_frame: true,
        rnd_index: 0,
        map_width: 0,
        map_height: 0,
        bg_plane: Vec::new(),
        fg_plane: Vec::new(),
        info_plane: Vec::new(),
        tile_anim_chains: Vec::new(),
        anim_tile_cells: Vec::new(),
        objs: Vec::new(),
        last_obj: None,
        obj_free_head: None,
        riding_obj: None,
        demo_two_button_hold: 0,
        wall_clock_hundredths: None,
        clip_xmove: 0,
        clip_ymove: 0,
        origin_x: 0,
        origin_y: 0,
        scroll_lock: false,
        camera_lead_y: 0x8C,
        scroll_min_x: 2 << 8,
        scroll_max_x: 2 << 8,
        scroll_min_y: 2 << 8,
        scroll_max_y: 2 << 8,
        scroll_blocks_x: Vec::new(),
        scroll_blocks_y: Vec::new(),
        jump_time: 0,
        invuln_timer: 0,
        moon_state: 0,
        switch_used_hold: false,
        pole_cooldown_until: 0,
        coyote_timer: 0,
        jump_buffer: 0,
        ctrl: ControlFrame::default(),
        pending_dialog: None,
        active_sfx_id: None,
        active_sfx_priority: 0,
        sfx_tics_left: 0,
        waiting_for_sound: false,
        sfx_device: 2,
        high_scores: assets.exe.default_high_scores.clone(),
        dissolve_seed: 0x1337_5EED,
        hovered_world_level: None,
        help_menu_cursor: 0,
        storedemo: false,
        fatal_error: None,
        fade_level: 3,
        fade_dir: 0,
        fade_timer: 0,
        loaded_game: false,
        nopanflag: false,
        debug_keys_active: false,
        slow_motion: false,
        slow_motion_wait: 0,
        panel_card_cursors: [0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0],
        sprite_order_seq: 0,
    };
    init_obj_array(&mut state);
    state
}

/// Number of 70 Hz tics per EGA palette fade step (`ID_VW.C:VW_WaitVBL(6)`).
pub const FADE_STEP_TICS: u8 = 6;

/// Begins an authentic 4-step EGA fade-in (`0 -> 3`, `ID_VW.C:VW_FadeIn`).
pub fn start_fade_in(state: &mut GameState) {
    state.fade_level = 0;
    state.fade_dir = 1;
    state.fade_timer = FADE_STEP_TICS;
}

/// Begins an authentic 4-step EGA fade-out (`3 -> 0`, `ID_VW.C:VW_FadeOut`).
pub fn start_fade_out(state: &mut GameState) {
    if state.fade_dir != -1 && state.fade_level > 0 {
        state.fade_level = state.fade_level.saturating_sub(1);
        state.fade_dir = -1;
        state.fade_timer = FADE_STEP_TICS;
    }
}

/// Immediately sets full brightness (`fade_level = 3`, `ID_VW.C:VW_SetDefaultColors`).
pub fn reset_fade(state: &mut GameState) {
    state.fade_level = 3;
    state.fade_dir = 0;
    state.fade_timer = 0;
}

/// Begins a white-flash fade-up (`3 -> 4 -> 5`, `ID_VW.C:VW_FadeUp`).
pub fn start_fade_up(state: &mut GameState) {
    state.fade_level = 3;
    state.fade_dir = 2;
    state.fade_timer = FADE_STEP_TICS;
}

/// Begins a white-flash fade-down (`5 -> 4 -> 3`, `ID_VW.C:VW_FadeDown`).
pub fn start_fade_down(state: &mut GameState) {
    state.fade_level = 5;
    state.fade_dir = -2;
    state.fade_timer = FADE_STEP_TICS;
}

/// Advances the active palette fade by `dt` 70 Hz tics.
pub fn step_palette_fade(state: &mut GameState, dt: u8) {
    if state.fade_dir == 0 || dt == 0 {
        return;
    }
    if state.fade_timer > dt {
        state.fade_timer -= dt;
        return;
    }
    match state.fade_dir {
        1 => {
            if state.fade_level < 3 {
                state.fade_level += 1;
            }
            if state.fade_level >= 3 {
                state.fade_level = 3;
                state.fade_dir = 0;
                state.fade_timer = 0;
            } else {
                state.fade_timer = FADE_STEP_TICS;
            }
        }
        -1 => {
            if state.fade_level > 0 {
                state.fade_level -= 1;
            }
            if state.fade_level == 0 {
                state.fade_dir = 0;
                state.fade_timer = 0;
            } else {
                state.fade_timer = FADE_STEP_TICS;
            }
        }
        2 => {
            if state.fade_level < 5 {
                state.fade_level += 1;
            }
            if state.fade_level >= 5 {
                state.fade_level = 5;
                state.fade_dir = 0;
                state.fade_timer = 0;
            } else {
                state.fade_timer = FADE_STEP_TICS;
            }
        }
        -2 => {
            if state.fade_level > 3 {
                state.fade_level -= 1;
            }
            if state.fade_level <= 3 {
                state.fade_level = 3;
                state.fade_dir = 0;
                state.fade_timer = 0;
            } else {
                state.fade_timer = FADE_STEP_TICS;
            }
        }
        _ => {
            state.fade_dir = 0;
            state.fade_timer = 0;
        }
    }
}

/// Resets campaign progress and starts `NewGame` at `Difficulty` (`K4_MOD03.C:NewGame`).
pub fn start_new_game(
    assets: &Keen4Assets,
    state: &mut GameState,
    difficulty: Difficulty,
    start_map: usize,
) {
    state.difficulty = difficulty;
    state.score = 0;
    state.next_extra_life = 20_000;
    state.ammo = 5;
    state.drops = 0;
    state.has_wetsuit = false;
    state.council_rescued = 0;
    state.gems = [0; 4];
    state.lives = 3;
    state.completed_levels = [false; 25];
    state.just_completed = None;
    state.world_x = 0;
    state.world_y = 0;
    state.playstate = 0;
    state.is_demo = false;
    state.pending_dialog = None;
    state.fatal_error = None;
    state.riding_obj = None;

    if start_map == WORLD_MAP_INDEX {
        load_map(assets, state, WORLD_MAP_INDEX, false, false);
        state.mode = GameMode::WorldMap;
        start_fade_in(state);
    } else {
        load_map(assets, state, start_map, false, false);
        state.mode = GameMode::LevelIntro {
            map_idx: start_map,
            timer: 70,
            anim_step: 0,
        };
        reset_fade(state);
    }
}

/// Port of `ID_RF.C:RF_SetScrollBlock` (enforces `MAXSCROLLEDGES = 6`).
pub fn set_scroll_block(state: &mut GameState, x: i32, y: i32, horizontal: bool) {
    if horizontal {
        if state.scroll_blocks_y.len() >= MAX_SCROLL_EDGES {
            crate::obj::quit_game(state, "RF_SetScrollBlock: Too many horizontal scroll blocks");
            return;
        }
        state.scroll_blocks_y.push(y);
    } else {
        if state.scroll_blocks_x.len() >= MAX_SCROLL_EDGES {
            crate::obj::quit_game(state, "RF_SetScrollBlock: Too many vertical scroll blocks");
            return;
        }
        state.scroll_blocks_x.push(x);
    }
}

/// Loads `map_idx`, resets per-level state, and runs `ScanInfoPlane` (+ `ScanWorldFlags` for map 0).
pub fn load_map(
    assets: &Keen4Assets,
    state: &mut GameState,
    map_idx: usize,
    is_demo: bool,
    preserve_world_pos: bool,
) {
    let idx = map_idx.min(assets.maps.map_count().saturating_sub(1));
    let m = match assets.maps.get_map(idx) {
        Ok(m) => m,
        Err(e) => {
            state.fatal_error = Some(e.0);
            return;
        }
    };

    state.current_map = idx;
    state.is_demo = is_demo;
    state.gems = [0; 4];
    state.scroll_lock = false;
    state.camera_lead_y = 0x8C;
    state.invuln_timer = 0;
    state.switch_used_hold = false;
    state.coyote_timer = 0;
    state.jump_buffer = 0;
    state.ctrl = ControlFrame::default();
    state.pending_dialog = None;
    state.waiting_for_sound = false;
    state.hovered_world_level = None;
    state.fatal_error = None;
    state.loaded_game = false;
    state.slow_motion_wait = 0;
    state.sprite_order_seq = 0;

    state.map_width = m.width;
    state.map_height = m.height;
    state.bg_plane = m.bg_plane.clone();
    state.fg_plane = m.fg_plane.clone();
    state.info_plane = m.info_plane.clone();

    state.scroll_blocks_x.clear();
    state.scroll_blocks_y.clear();
    let mw = state.map_width as i32;
    let mh = state.map_height as i32;
    set_scroll_block(state, 0, 1, true);
    set_scroll_block(state, 0, mh - 2, true);
    set_scroll_block(state, 1, 0, false);
    set_scroll_block(state, mw - 2, 0, false);
    state.scroll_min_x = 2 << 8;
    state.scroll_min_y = 2 << 8;
    state.scroll_max_x = ((mw - 2) << 8) - (CLASSIC_W as i32 * 16);
    state.scroll_max_y = (mh - 2 - 13) << 8;
    if state.scroll_max_x < state.scroll_min_x {
        state.scroll_max_x = state.scroll_min_x;
    }
    if state.scroll_max_y < state.scroll_min_y {
        state.scroll_max_y = state.scroll_min_y;
    }

    init_rnd_t(
        &mut state.rnd_index,
        !is_demo,
        state.wall_clock_hundredths,
        state.tick,
    );
    init_obj_array(state);

    scan_info_plane(assets, state, preserve_world_pos);
    state.playstate = 0;
    if idx == WORLD_MAP_INDEX {
        scan_world_flags(assets, state);
    }
    crate::tile_anim::init_tile_anims(assets, state);
    update_camera_center(assets, state, 0);

    // Match `K4_MOD04.C:PlayLoop` entry (`mod21_0010(!g_3bd6)` & `lasttimecount = tics = 3`).
    init_rnd_t(
        &mut state.rnd_index,
        !is_demo,
        state.wall_clock_hundredths,
        state.tick,
    );
    state.lasttimecount = DEMOTICS;
    state.tics = DEMOTICS;
    state.play_tic_acc = 0;
    state.play_first_frame = true;
    state.demo_two_button_hold = 0;
    state.clip_xmove = 0;
    state.clip_ymove = 0;
}

/// Port of `K4_MOD09.C:F_EE55` (`ScanInfoPlane`).
pub fn scan_info_plane(assets: &Keen4Assets, state: &mut GameState, preserve_world_pos: bool) {
    let mw = state.map_width as usize;
    let mh = state.map_height as usize;
    let thresh = state.difficulty.level_threshold();

    for y in 0..mh {
        for x in 0..mw {
            let tile = state.info_plane[y * mw + x];
            if tile == 0 {
                continue;
            }
            let xi = x as i32;
            let yi = y as i32;
            match tile {
                1 => spawn_keen(assets, state, xi, yi, 1),
                2 => spawn_keen(assets, state, xi, yi, -1),
                3 => {
                    spawn_map_keen(assets, state, xi, yi);
                    if preserve_world_pos && (state.world_x != 0 || state.world_y != 0) {
                        state.objs[0].x = state.world_x;
                        state.objs[0].y = state.world_y;
                        state.objs[0].recompute_bounds(assets);
                    } else if state.current_map == WORLD_MAP_INDEX && !state.is_demo {
                        state.world_x = state.objs[0].x;
                        state.world_y = state.objs[0].y;
                    }
                }
                4 => spawn_council(assets, state, xi, yi),
                5 | 49 | 50 => {
                    if (tile == 5) || (tile == 49 && thresh >= 2) || (tile == 50 && thresh >= 3) {
                        spawn_berkeloid(assets, state, xi, yi);
                    }
                }
                6 => spawn_lindsey(assets, state, xi, yi),
                7 | 51 | 52 => {
                    if (tile == 7) || (tile == 51 && thresh >= 2) || (tile == 52 && thresh >= 3) {
                        spawn_wormouth(assets, state, xi, yi);
                    }
                }
                8 | 45 | 46 => {
                    if (tile == 8) || (tile == 45 && thresh >= 2) || (tile == 46 && thresh >= 3) {
                        spawn_skypest(assets, state, xi, yi);
                    }
                }
                9 => spawn_cloud(assets, state, xi, yi),
                10 => spawn_foot(assets, state, xi, yi),
                11 => spawn_inchworm(assets, state, xi, yi),
                12 => spawn_bounder(assets, state, xi, yi),
                13 => spawn_egg(assets, state, xi, yi),
                14 | 47 | 48 => {
                    if (tile == 14) || (tile == 47 && thresh >= 2) || (tile == 48 && thresh >= 3)
                    {
                        spawn_lick(assets, state, xi, yi);
                    }
                }
                15 | 87 | 88 => {
                    if (tile == 15) || (tile == 87 && thresh >= 2) || (tile == 88 && thresh >= 3)
                    {
                        spawn_dopefish(assets, state, xi, yi);
                    }
                }
                16 => spawn_schoolfish(assets, state, xi, yi),
                17 | 23 | 24 => {
                    if (tile == 17) || (tile == 23 && thresh >= 2) || (tile == 24 && thresh >= 3)
                    {
                        spawn_water_sprite(assets, state, xi, yi);
                    }
                }
                18 => spawn_smirky(assets, state, xi, yi),
                19 => spawn_mimrock(assets, state, xi, yi),
                20 | 73 | 74 => {
                    if (tile == 20) || (tile == 73 && thresh >= 2) || (tile == 74 && thresh >= 3)
                    {
                        spawn_arachnut(assets, state, xi, yi);
                    }
                }
                21 => spawn_mushroom(assets, state, xi, yi),
                22 | 43 | 44 => {
                    if (tile == 22) || (tile == 43 && thresh >= 2) || (tile == 44 && thresh >= 3)
                    {
                        spawn_slug(assets, state, xi, yi);
                    }
                }
                25 => set_scroll_block(state, xi, yi, true),
                26 => set_scroll_block(state, xi, yi, false),
                27..=30 => spawn_moving_platform(assets, state, xi, yi, (tile - 27) as i32),
                32 => spawn_drop_platform(assets, state, xi, yi),
                33 => spawn_miragia(assets, state, xi, yi),
                34 => {
                    if state.ammo < 5 {
                        spawn_bonus(assets, state, xi, yi, 11);
                    }
                }
                35 => spawn_wetsuit(assets, state, xi, yi),
                42 => spawn_scuba_keen(assets, state, xi, yi),
                53..=56 => spawn_dart_gun(assets, state, xi, yi, (tile - 53) as i32),
                57..=68 => spawn_bonus(assets, state, xi, yi, (tile - 57) as i32),
                69..=72 => spawn_mine(assets, state, xi, yi, (tile - 69) as i32),
                76..=78 => {
                    if (tile == 76) || (tile == 77 && thresh >= 2) || (tile == 78 && thresh >= 3)
                    {
                        spawn_bird(assets, state, xi, yi);
                    }
                }
                79..=82 => {
                    if thresh >= 2 {
                        spawn_dart_gun(assets, state, xi, yi, (tile - 79) as i32);
                    }
                }
                83..=86 => {
                    if thresh >= 3 {
                        spawn_dart_gun(assets, state, xi, yi, (tile - 83) as i32);
                    }
                }
                _ => {}
            }
        }
    }

    for ob in &mut state.objs {
        if ob.used && ob.active != ACTIVE_ALWAYS {
            ob.active = ACTIVE_NO;
        }
    }
}

/// Port of `K4_MOD03.C:Func6634` (`ScanWorldFlags`):
/// removes level-block barriers (`0xD0xx`) and spawns completed level flags (`0xF0xx`).
pub fn scan_world_flags(assets: &Keen4Assets, state: &mut GameState) {
    let mw = state.map_width as usize;
    let mh = state.map_height as usize;

    for y in 0..mh {
        for x in 0..mw {
            let idx = y * mw + x;
            let val = state.info_plane[idx];
            let level = (val & 0xFF) as usize;
            if (1..=0x11).contains(&level) && state.completed_levels[level] {
                let hi = val >> 8;
                state.info_plane[idx] = 0;
                if hi == 0xD0 {
                    state.fg_plane[idx] = 0;
                } else if hi == 0xF0 {
                    if state.just_completed == Some(level) {
                        spawn_flip_flag(assets, state, x as i32, y as i32);
                    } else {
                        spawn_flag(assets, state, x as i32, y as i32);
                    }
                }
            }
        }
    }
    state.just_completed = None;
}
