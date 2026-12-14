use crate::sprites::actor_sprite;
use crate::types::{Actor, ActorKind, Difficulty, GameMode, GameState, KeenAction};
use ck4_formats::Keen4Assets;

pub fn load_map_into_state(assets: &Keen4Assets, state: &mut GameState, map_idx: usize, show_intro: bool) {
    let idx = map_idx.min(assets.maps.maps.len().saturating_sub(1));
    let map = &assets.maps.maps[idx];
    state.current_map = idx;
    state.map_width = map.width;
    state.map_height = map.height;
    state.bg_plane = map.bg_plane.clone();
    state.fg_plane = map.fg_plane.clone();
    state.info_plane = map.info_plane.clone();
    state.actors.clear();
    state.popups.clear();
    state.gems = [0; 4];
    state.hovered_world_level = None;

    if idx == 0 {
        state.mode = GameMode::WorldMap;
        state.keen.swimming = false;
        if state.world_x == 0.0 && state.world_y == 0.0 {
            for y in 0..map.height as usize {
                for x in 0..map.width as usize {
                    if map.info_plane[y * map.width as usize + x] == 3 {
                        state.world_x = (x * 16) as f32;
                        state.world_y = (y * 16) as f32;
                        state.world_dir = 4;
                        break;
                    }
                }
            }
        }
        return;
    }

    let thresh = state.difficulty.level_threshold();
    let w = map.width as usize;
    let h = map.height as usize;

    let mut spawn_x = 64.0f32;
    let mut spawn_y = 64.0f32;
    let mut spawn_facing = 1i8;
    let mut spawn_swim = false;

    for y in 0..h {
        for x in 0..w {
            let tile = map.info_plane[y * w + x];
            if tile == 0 {
                continue;
            }
            let px = (x * 16) as f32;
            let py = (y * 16) as f32;

            match tile {
                1 => {
                    spawn_x = px;
                    spawn_y = py - 16.0;
                    spawn_facing = 1;
                }
                2 => {
                    spawn_x = px;
                    spawn_y = py - 16.0;
                    spawn_facing = -1;
                }
                42 => {
                    spawn_x = px;
                    spawn_y = py - 16.0;
                    spawn_facing = 1;
                    spawn_swim = true;
                }
                4 => spawn_actor(state, ActorKind::CouncilMember, px, py - 16.0, 1),
                5 => spawn_actor(state, ActorKind::Berkeloid, px, py - 16.0, -1),
                6 => spawn_actor(state, ActorKind::PrincessLindsey, px, py - 16.0, 1),
                7 => spawn_actor(state, ActorKind::Skypest, px, py, 1),
                8 => spawn_actor(state, ActorKind::Wormouth, px, py - 4.0, -1),
                9 => spawn_actor(state, ActorKind::Inchworm, px, py, 1),
                10 => spawn_actor(state, ActorKind::Bounder, px, py - 8.0, 1), // fallback alt
                11 => spawn_actor(state, ActorKind::Bounder, px, py - 8.0, 1),
                12 => spawn_actor(state, ActorKind::Bounder, px, py - 8.0, 1),
                13 => spawn_actor(state, ActorKind::BlueBirdEgg, px, py - 8.0, 1),
                14 => spawn_actor(state, ActorKind::Lick, px, py - 4.0, -1),
                15 => spawn_actor(state, ActorKind::Dopefish, px, py, -1),
                16 => spawn_actor(state, ActorKind::Schoolfish, px, py, 1),
                17 => spawn_actor(state, ActorKind::WaterMine, px, py, 1),
                18 => spawn_actor(state, ActorKind::Arachnut, px, py - 16.0, 1),
                19 => spawn_actor(state, ActorKind::Mimrock, px, py - 8.0, -1),
                20 => spawn_actor(state, ActorKind::SpriteEnemy, px, py - 12.0, -1),
                21 => spawn_actor(state, ActorKind::MadMushroom, px, py - 16.0, 1),
                22 => spawn_actor(state, ActorKind::PoisonSlug, px, py - 8.0, -1),
                23 => {
                    if thresh >= 2 {
                        spawn_actor(state, ActorKind::WaterMine, px, py, 1);
                    }
                }
                24 => {
                    if thresh >= 3 {
                        spawn_actor(state, ActorKind::WaterMine, px, py, 1);
                    }
                }
                27..=30 => {
                    let mut a = make_actor(state.next_actor_id, ActorKind::MovingPlatform, px, py, 1);
                    state.next_actor_id += 1;
                    let (vx, vy) = match tile {
                        27 => (0.0, -0.8),
                        28 => (0.8, 0.0),
                        29 => (0.0, 0.8),
                        _ => (-0.8, 0.0),
                    };
                    a.vx = vx;
                    a.vy = vy;
                    state.actors.push(a);
                }
                32 => spawn_actor(state, ActorKind::DroppingPlatform, px, py, 1),
                33 => {} // Miragia/misc
                35 => spawn_actor(state, ActorKind::Wetsuit, px, py - 8.0, 1),
                43 => {
                    if thresh >= 2 {
                        spawn_actor(state, ActorKind::PoisonSlug, px, py - 8.0, -1);
                    }
                }
                44 => {
                    if thresh >= 3 {
                        spawn_actor(state, ActorKind::PoisonSlug, px, py - 8.0, -1);
                    }
                }
                45 => {
                    if thresh >= 2 {
                        spawn_actor(state, ActorKind::Wormouth, px, py - 4.0, -1);
                    }
                }
                46 => {
                    if thresh >= 3 {
                        spawn_actor(state, ActorKind::Wormouth, px, py - 4.0, -1);
                    }
                }
                47 => {
                    if thresh >= 2 {
                        spawn_actor(state, ActorKind::Lick, px, py - 4.0, -1);
                    }
                }
                48 => {
                    if thresh >= 3 {
                        spawn_actor(state, ActorKind::Lick, px, py - 4.0, -1);
                    }
                }
                49 => {
                    if thresh >= 2 {
                        spawn_actor(state, ActorKind::Berkeloid, px, py - 16.0, -1);
                    }
                }
                50 => {
                    if thresh >= 3 {
                        spawn_actor(state, ActorKind::Berkeloid, px, py - 16.0, -1);
                    }
                }
                51 => {
                    if thresh >= 2 {
                        spawn_actor(state, ActorKind::Skypest, px, py, 1);
                    }
                }
                52 => {
                    if thresh >= 3 {
                        spawn_actor(state, ActorKind::Skypest, px, py, 1);
                    }
                }
                53..=56 => spawn_actor(state, ActorKind::DartShooter((tile - 53) as u8), px, py, 1),
                57..=68 => spawn_actor(state, ActorKind::Collectible(tile), px, py, 1),
                73 => {
                    if thresh >= 2 {
                        spawn_actor(state, ActorKind::SpriteEnemy, px, py - 12.0, -1);
                    }
                }
                74 => {
                    if thresh >= 3 {
                        spawn_actor(state, ActorKind::SpriteEnemy, px, py - 12.0, -1);
                    }
                }
                76 => spawn_actor(state, ActorKind::BlueBird, px, py - 8.0, -1),
                77 => {
                    if thresh >= 2 {
                        spawn_actor(state, ActorKind::BlueBird, px, py - 8.0, -1);
                    }
                }
                78 => {
                    if thresh >= 3 {
                        spawn_actor(state, ActorKind::BlueBird, px, py - 8.0, -1);
                    }
                }
                79..=82 => {
                    if thresh >= 2 {
                        spawn_actor(state, ActorKind::DartShooter((tile - 79) as u8), px, py, 1);
                    }
                }
                83..=86 => {
                    if thresh >= 3 {
                        spawn_actor(state, ActorKind::DartShooter((tile - 83) as u8), px, py, 1);
                    }
                }
                87 => {
                    if thresh >= 2 {
                        spawn_actor(state, ActorKind::Dopefish, px, py, -1);
                    }
                }
                88 => {
                    if thresh >= 3 {
                        spawn_actor(state, ActorKind::Dopefish, px, py, -1);
                    }
                }
                _ => {}
            }
        }
    }

    state.keen = Default::default();
    state.keen.x = spawn_x;
    state.keen.y = spawn_y;
    state.keen.facing = spawn_facing;
    state.keen.swimming = spawn_swim;
    if spawn_swim {
        state.keen.action = KeenAction::Swim;
    } else {
        // Snap Keen's 32px-tall feet cleanly onto the nearest floor tile below spawn
        let feet_x = state.keen.x + 12.0;
        let base_ty = ((state.keen.y + 31.0) / 16.0).floor() as i32;
        if let Some(floor_y) = find_floor_below(assets, state, feet_x, base_ty) {
            state.keen.y = floor_y - 32.0;
            state.keen.on_ground = true;
        }
    }

    // Snap ground-bound actors cleanly onto the floor using their actual SpriteMeta height
    for i in 0..state.actors.len() {
        let kind = state.actors[i].kind;
        if !is_grounded_spawn(kind) {
            continue;
        }
        let sprite_h = actor_sprite(&state.actors[i], 0)
            .and_then(|cid| assets.ega.sprite_by_chunk(cid))
            .map(|s| ((s.meta.yh / 16) + 1).max(16) as f32)
            .unwrap_or(24.0);
        let probe_x = state.actors[i].x + 8.0;
        let base_ty = ((state.actors[i].y + 8.0) / 16.0).floor() as i32;
        if let Some(floor_y) = find_floor_below(assets, state, probe_x, base_ty) {
            state.actors[i].y = floor_y - sprite_h;
            state.actors[i].home_y = state.actors[i].y;
        }
    }

    state.cam_x = (state.keen.x - 160.0).max(32.0);
    state.cam_y = (state.keen.y - 100.0).max(32.0);
    state.mode = if show_intro {
        GameMode::LevelIntro {
            map_idx: idx,
            timer: 140,
        }
    } else {
        GameMode::PlayingLevel
    };
}

fn spawn_actor(state: &mut GameState, kind: ActorKind, x: f32, y: f32, dir: i8) {
    let a = make_actor(state.next_actor_id, kind, x, y, dir);
    state.next_actor_id += 1;
    state.actors.push(a);
}

fn make_actor(id: usize, kind: ActorKind, x: f32, y: f32, dir: i8) -> Actor {
    let vx = match kind {
        ActorKind::PoisonSlug | ActorKind::CouncilMember => 0.45 * dir as f32,
        ActorKind::Bounder | ActorKind::Mimrock | ActorKind::Lick => 0.55 * dir as f32,
        ActorKind::Wormouth => 0.65 * dir as f32,
        ActorKind::Arachnut => 1.35 * dir as f32,
        ActorKind::Berkeloid => 0.50 * dir as f32,
        ActorKind::BlueBird | ActorKind::Skypest => 0.90 * dir as f32,
        ActorKind::Dopefish => 0.70 * dir as f32,
        ActorKind::Schoolfish => 0.95 * dir as f32,
        ActorKind::SpriteEnemy => 0.50 * dir as f32,
        _ => 0.0,
    };
    Actor {
        id,
        kind,
        x,
        y,
        vx,
        vy: 0.0,
        dir,
        state_timer: ((id as u16) * 23) % 120,
        stunned_ticks: 0,
        active: true,
        home_y: y,
    }
}

fn is_grounded_spawn(kind: ActorKind) -> bool {
    matches!(
        kind,
        ActorKind::PoisonSlug
            | ActorKind::MadMushroom
            | ActorKind::Bounder
            | ActorKind::Lick
            | ActorKind::Wormouth
            | ActorKind::Inchworm
            | ActorKind::Arachnut
            | ActorKind::Mimrock
            | ActorKind::CouncilMember
            | ActorKind::PrincessLindsey
            | ActorKind::TreasureEater
    )
}

fn find_floor_below(assets: &Keen4Assets, state: &GameState, px: f32, start_ty: i32) -> Option<f32> {
    let tx = (px / 16.0).floor() as i32;
    let w = state.map_width as i32;
    let h = state.map_height as i32;
    if tx < 0 || tx >= w {
        return None;
    }
    let min_ty = (start_ty - 1).max(0);
    let max_ty = (start_ty + 4).min(h - 1);
    let local_x = (px - (tx * 16) as f32).clamp(0.0, 15.99);
    for ty in min_ty..=max_ty {
        let fg = state.fg_plane[ty as usize * state.map_width as usize + tx as usize] as usize;
        let north = assets.maps.tile_info.north_wall.get(fg).copied().unwrap_or(0);
        if north != 0 {
            let base_y = (ty * 16) as f32;
            let floor_y = match north {
                1 | 17 => base_y,
                2 => base_y + local_x * 0.5,
                3 => base_y + 8.0 + local_x * 0.5,
                4 => base_y + local_x,
                5 => base_y + 8.0 - local_x * 0.5,
                6 => base_y + 16.0 - local_x * 0.5,
                7 => base_y + (15.0 - local_x),
                _ => base_y,
            };
            return Some(floor_y);
        }
    }
    None
}

pub fn initial_game_state(assets: &Keen4Assets, difficulty: Difficulty) -> GameState {
    let mut state = GameState {
        mode: GameMode::TitleScreen,
        difficulty,
        current_map: 0,
        world_x: 0.0,
        world_y: 0.0,
        world_dir: 4,
        world_walk_ticks: 0,
        completed_levels: [false; 20],
        council_rescued: 0,
        score: 0,
        next_extra_life: 20_000,
        lives: 3,
        ammo: 5,
        drops: 0,
        gems: [0; 4],
        has_wetsuit: false,
        tick: 0,
        anim_tick: 0,
        map_width: assets.maps.maps[0].width,
        map_height: assets.maps.maps[0].height,
        bg_plane: assets.maps.maps[0].bg_plane.clone(),
        fg_plane: assets.maps.maps[0].fg_plane.clone(),
        info_plane: assets.maps.maps[0].info_plane.clone(),
        keen: Default::default(),
        cam_x: 0.0,
        cam_y: 0.0,
        actors: Vec::new(),
        next_actor_id: 1,
        popups: Vec::new(),
        hovered_world_level: None,
    };
    load_map_into_state(assets, &mut state, 0, false);
    state.mode = GameMode::TitleScreen;
    state
}
