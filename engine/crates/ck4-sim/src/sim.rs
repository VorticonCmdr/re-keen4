use crate::sprites::actor_sprite;
use crate::types::*;
use crate::world::{initial_game_state, load_map_into_state};
use ck4_formats::Keen4Assets;
use std::collections::VecDeque;

// Keen 4 SFX indices matching AUDIO.CK4 / SFX_NAMES
pub const SFX_WALK1: usize = 0;
pub const SFX_WALK2: usize = 1;
pub const SFX_JUMP: usize = 2;
pub const SFX_LAND: usize = 3;
pub const SFX_STUNNER_FIRE: usize = 4;
pub const SFX_STUNNER_HIT: usize = 5;
pub const SFX_SHOT_WALL: usize = 6;
pub const SFX_POGO: usize = 7;
pub const SFX_CANDY: usize = 8;
pub const SFX_BIG_SCORE: usize = 9;
pub const SFX_EXTRA_LIFE: usize = 10;
pub const SFX_KEYGEM: usize = 11;
pub const SFX_SWITCH: usize = 13;
pub const SFX_DOOR_OPEN: usize = 14;
pub const SFX_DIE: usize = 16;
pub const SFX_BUMP: usize = 19;
pub const SFX_WORLD_STEP: usize = 20;
pub const SFX_ENTER_LEVEL: usize = 21;
pub const SFX_COUNCIL_RESCUED: usize = 32;
pub const SFX_SWIM: usize = 50;
pub const SFX_LEVEL_COMPLETE: usize = 51;

pub const MAX_REWIND_SNAPSHOTS: usize = 360; // 30s at 1 snapshot / 6 ticks

pub struct KeenSim {
    pub state: GameState,
    pub assist: AssistSettings,
    pub cheats: CheatFlags,
    pub debug: DebugOverlays,
    pub display: DisplayConfig,
    pub rewind: VecDeque<GameState>,
    pub sound_queue: Vec<SoundEvent>,
    prev_input: InputState,
    current_song: Option<usize>,
}

impl KeenSim {
    pub fn new(assets: &Keen4Assets) -> Self {
        Self {
            state: initial_game_state(assets, Difficulty::Normal),
            assist: AssistSettings::default(),
            cheats: CheatFlags::default(),
            debug: DebugOverlays::default(),
            display: DisplayConfig::default(),
            rewind: VecDeque::with_capacity(MAX_REWIND_SNAPSHOTS),
            sound_queue: Vec::new(),
            prev_input: InputState::default(),
            current_song: None,
        }
    }

    pub fn new_game(&mut self, assets: &Keen4Assets, difficulty: Difficulty) {
        self.state = initial_game_state(assets, difficulty);
        self.rewind.clear();
        self.warp_to_level(assets, 0, difficulty);
    }

    pub fn warp_to_level(&mut self, assets: &Keen4Assets, map_idx: usize, difficulty: Difficulty) {
        self.state.difficulty = difficulty;
        let show_intro = map_idx != 0;
        load_map_into_state(assets, &mut self.state, map_idx, show_intro);
        self.update_song_for_map(assets, map_idx);
        if map_idx != 0 {
            self.sound_queue.push(SoundEvent::PlaySfx(SFX_ENTER_LEVEL));
        }
    }

    pub fn return_to_world_map(&mut self, assets: &Keen4Assets) {
        load_map_into_state(assets, &mut self.state, 0, false);
        self.update_song_for_map(assets, 0);
    }

    pub fn grant_all_cheat_items(&mut self) {
        self.state.gems = [1, 1, 1, 1];
        self.state.ammo = 99;
        self.state.has_wetsuit = true;
        self.sound_queue.push(SoundEvent::PlaySfx(SFX_KEYGEM));
    }

    pub fn complete_current_level(&mut self, assets: &Keen4Assets) {
        let map_idx = self.state.current_map;
        if map_idx == 0 {
            return;
        }
        if let Some(done) = self.state.completed_levels.get_mut(map_idx) {
            if !*done {
                *done = true;
                self.state.council_rescued = self.state.council_rescued.saturating_add(1).min(8);
            }
        }
        self.award_points(1000);
        self.sound_queue.push(SoundEvent::PlaySfx(SFX_LEVEL_COMPLETE));
        self.state.mode = GameMode::LevelComplete { map_idx, timer: 95 };
        // Immediately unlock transition on next ticks -> WorldMap
        let _ = assets;
    }

    pub fn step_rewind(&mut self, assets: &Keen4Assets) -> bool {
        if let Some(prev) = self.rewind.pop_back() {
            let map_idx = prev.current_map;
            self.state = prev;
            self.update_song_for_map(assets, map_idx);
            true
        } else {
            false
        }
    }

    pub fn save_state_json(&self) -> Result<String, serde_json::Error> {
        let payload = SaveStatePayload {
            version: SAVE_STATE_VERSION,
            state: self.state.clone(),
        };
        serde_json::to_string(&payload)
    }

    pub fn load_state_json(&mut self, assets: &Keen4Assets, json: &str) -> Result<(), String> {
        let payload: SaveStatePayload =
            serde_json::from_str(json).map_err(|e| format!("Invalid save state JSON: {e}"))?;
        validate_save_state(assets, &payload)?;
        self.state = payload.state;
        self.update_song_for_map(assets, self.state.current_map);
        Ok(())
    }

    fn update_song_for_map(&mut self, assets: &Keen4Assets, map_idx: usize) {
        let song = assets
            .strings
            .song_mapping
            .get(map_idx)
            .copied()
            .filter(|&s| s >= 0 && (s as usize) < assets.audio.music_tracks.len())
            .map(|s| s as usize);
        if self.current_song != song {
            self.current_song = song;
            self.sound_queue.push(SoundEvent::SetMusic(song));
        }
    }

    pub fn current_song(&self) -> Option<usize> {
        self.current_song
    }

    pub fn step(&mut self, assets: &Keen4Assets, input: InputState) {
        self.state.tick = self.state.tick.wrapping_add(1);
        self.state.anim_tick = self.state.anim_tick.wrapping_add(1);

        let just_jump = input.jump && !self.prev_input.jump;
        let just_pogo = input.pogo && !self.prev_input.pogo;
        let just_fire = input.fire && !self.prev_input.fire;
        let just_up = input.up && !self.prev_input.up;
        let just_confirm = input.start_confirm && !self.prev_input.start_confirm;
        let any_confirm = just_jump || just_pogo || just_fire || just_confirm;

        match self.state.mode.clone() {
            GameMode::TitleScreen => {
                if self.current_song != Some(5) {
                    self.current_song = Some(5);
                    self.sound_queue.push(SoundEvent::SetMusic(Some(5)));
                }
                if any_confirm {
                    self.sound_queue.push(SoundEvent::PlaySfx(SFX_ENTER_LEVEL));
                    self.return_to_world_map(assets);
                }
            }
            GameMode::LevelIntro { map_idx, timer } => {
                if timer <= 1 || any_confirm {
                    self.state.mode = GameMode::PlayingLevel;
                } else {
                    self.state.mode = GameMode::LevelIntro {
                        map_idx,
                        timer: timer - 1,
                    };
                }
            }
            GameMode::LevelComplete { map_idx, timer } => {
                if timer <= 1 || any_confirm {
                    let _ = map_idx;
                    self.return_to_world_map(assets);
                } else {
                    self.state.mode = GameMode::LevelComplete {
                        map_idx,
                        timer: timer - 1,
                    };
                }
            }
            GameMode::Dialog {
                title: _,
                body: _,
                resume_to_world,
            } => {
                if any_confirm {
                    if resume_to_world {
                        self.return_to_world_map(assets);
                    } else {
                        self.state.mode = GameMode::PlayingLevel;
                    }
                }
            }
            GameMode::PlayerDying { timer } => {
                self.state.keen.action = KeenAction::Dead;
                self.state.keen.anim_tick += 1;
                self.state.keen.y += self.state.keen.vy;
                self.state.keen.vy = (self.state.keen.vy + 0.14).min(4.0);
                if timer <= 1 {
                    self.state.lives -= 1;
                    if self.state.lives < 0 {
                        self.state.mode = GameMode::GameOver;
                    } else {
                        let map_idx = self.state.current_map;
                        if map_idx == 0 {
                            self.return_to_world_map(assets);
                        } else {
                            self.return_to_world_map(assets);
                        }
                    }
                } else {
                    self.state.mode = GameMode::PlayerDying { timer: timer - 1 };
                }
            }
            GameMode::GameOver => {
                if any_confirm {
                    self.new_game(assets, self.state.difficulty);
                }
            }
            GameMode::WorldMap => {
                if self.state.tick % 6 == 0 {
                    self.push_rewind();
                }
                self.step_world_map(assets, input, any_confirm);
            }
            GameMode::PlayingLevel => {
                if self.state.tick % 6 == 0 {
                    self.push_rewind();
                }
                self.step_level(assets, input, just_jump, just_pogo, just_fire, just_up);
            }
        }

        // Decay floating popups
        for p in &mut self.state.popups {
            p.y -= 0.25;
            p.timer = p.timer.saturating_sub(1);
        }
        self.state.popups.retain(|p| p.timer > 0);

        self.prev_input = input;
    }

    fn push_rewind(&mut self) {
        if self.rewind.len() >= MAX_REWIND_SNAPSHOTS {
            self.rewind.pop_front();
        }
        self.rewind.push_back(self.state.clone());
    }

    fn step_world_map(&mut self, assets: &Keen4Assets, input: InputState, enter_level: bool) {
        let mut dx = 0.0f32;
        let mut dy = 0.0f32;
        if input.left {
            dx -= 1.0;
        }
        if input.right {
            dx += 1.0;
        }
        if input.up {
            dy -= 1.0;
        }
        if input.down {
            dy += 1.0;
        }

        if dx != 0.0 || dy != 0.0 {
            self.state.world_dir = match (dx as i8, dy as i8) {
                (0, -1) => 0,
                (1, -1) => 1,
                (1, 0) => 2,
                (1, 1) => 3,
                (0, 1) => 4,
                (-1, 1) => 5,
                (-1, 0) => 6,
                _ => 7,
            };
            self.state.world_walk_ticks = self.state.world_walk_ticks.wrapping_add(1);
            if self.state.world_walk_ticks % 18 == 1 {
                self.sound_queue.push(SoundEvent::PlaySfx(SFX_WORLD_STEP));
            }
        } else {
            self.state.world_walk_ticks = 0;
        }

        let speed = 1.65;
        let nx = self.state.world_x + dx * speed;
        let ny = self.state.world_y + dy * speed;
        if self.cheats.no_clip || !self.world_blocked(assets, nx, self.state.world_y) {
            self.state.world_x = nx;
        }
        if self.cheats.no_clip || !self.world_blocked(assets, self.state.world_x, ny) {
            self.state.world_y = ny;
        }

        // Clamp to map inner border
        let max_x = (self.state.map_width as f32 - 3.0) * 16.0;
        let max_y = (self.state.map_height as f32 - 3.0) * 16.0;
        self.state.world_x = self.state.world_x.clamp(32.0, max_x);
        self.state.world_y = self.state.world_y.clamp(32.0, max_y);

        // Check hovered level portal in info plane (0xC001..0xC012)
        let tx = ((self.state.world_x + 8.0) / 16.0).floor() as i32;
        let ty = ((self.state.world_y + 12.0) / 16.0).floor() as i32;
        let info = self.get_info(tx, ty);
        self.state.hovered_world_level = if (0xc001..=0xc012).contains(&info) {
            Some((info - 0xc000) as usize)
        } else {
            None
        };

        if let Some(lvl) = self.state.hovered_world_level {
            if enter_level && lvl < assets.maps.maps.len() {
                self.warp_to_level(assets, lvl, self.state.difficulty);
                return;
            }
        }

        self.update_camera(self.state.world_x, self.state.world_y);
    }

    fn world_blocked(&self, assets: &Keen4Assets, x: f32, y: f32) -> bool {
        let corners = [
            (x + 4.0, y + 8.0),
            (x + 12.0, y + 8.0),
            (x + 4.0, y + 18.0),
            (x + 12.0, y + 18.0),
        ];
        let ti = &assets.maps.tile_info;
        for (cx, cy) in corners {
            let tx = (cx / 16.0).floor() as i32;
            let ty = (cy / 16.0).floor() as i32;
            let fg = self.get_fg(tx, ty) as usize;
            if fg == 0 {
                continue;
            }
            let intile = ti.fg_intile.get(fg).copied().unwrap_or(0) & 0x7f;
            if intile == 7 && (self.state.has_wetsuit || self.cheats.god_mode) {
                continue;
            }
            let n = ti.north_wall.get(fg).copied().unwrap_or(0);
            let e = ti.east_wall.get(fg).copied().unwrap_or(0);
            let s = ti.south_wall.get(fg).copied().unwrap_or(0);
            let w = ti.west_wall.get(fg).copied().unwrap_or(0);
            if n != 0 || e != 0 || s != 0 || w != 0 {
                return true;
            }
        }
        false
    }

    fn step_level(
        &mut self,
        assets: &Keen4Assets,
        input: InputState,
        just_jump: bool,
        just_pogo: bool,
        just_fire: bool,
        just_up: bool,
    ) {
        if self.state.keen.invuln_timer > 0 {
            self.state.keen.invuln_timer -= 1;
        }
        if self.state.keen.shoot_timer > 0 {
            self.state.keen.shoot_timer -= 1;
        }
        if self.state.keen.shoot_cooldown > 0 {
            self.state.keen.shoot_cooldown -= 1;
        }
        if self.state.keen.drop_through_timer > 0 {
            self.state.keen.drop_through_timer -= 1;
        }

        if self.cheats.no_clip {
            let speed = 3.2;
            if input.left {
                self.state.keen.x -= speed;
                self.state.keen.facing = -1;
            }
            if input.right {
                self.state.keen.x += speed;
                self.state.keen.facing = 1;
            }
            if input.up {
                self.state.keen.y -= speed;
            }
            if input.down {
                self.state.keen.y += speed;
            }
            self.state.keen.action = KeenAction::Jump;
            self.update_camera(self.state.keen.x, self.state.keen.y);
            return;
        }

        if self.state.keen.swimming {
            self.step_swimming(assets, input, just_jump);
        } else {
            self.step_platforming(assets, input, just_jump, just_pogo, just_fire, just_up);
        }

        // Check tile intile triggers (drops, hazards, doors, switches, keygem holders)
        self.check_keen_tile_triggers(assets, just_up);

        // Step all active actors
        self.step_actors(assets);

        // Check level exit at map boundary (left / right / bottom edge after border 2 tiles)
        let kx = self.state.keen.x;
        let ky = self.state.keen.y;
        let right_edge = (self.state.map_width as f32 - 2.2) * 16.0;
        let bottom_edge = (self.state.map_height as f32 - 1.5) * 16.0;
        if kx < 20.0 || kx > right_edge || ky > bottom_edge {
            self.complete_current_level(assets);
            return;
        }

        self.update_camera(self.state.keen.x, self.state.keen.y);
    }

    fn step_swimming(&mut self, assets: &Keen4Assets, input: InputState, just_jump: bool) {
        let mut ax = 0.0f32;
        let mut ay = 0.0f32;
        if input.left {
            ax -= 0.12;
            self.state.keen.facing = -1;
        }
        if input.right {
            ax += 0.12;
            self.state.keen.facing = 1;
        }
        if input.up {
            ay -= 0.12;
        }
        if input.down {
            ay += 0.12;
        }
        if just_jump {
            self.state.keen.vy -= 1.6;
            self.sound_queue.push(SoundEvent::PlaySfx(SFX_SWIM));
        }
        self.state.keen.vx = (self.state.keen.vx + ax) * 0.94;
        self.state.keen.vy = (self.state.keen.vy + ay + 0.015) * 0.95;
        self.state.keen.vx = self.state.keen.vx.clamp(-2.2, 2.2);
        self.state.keen.vy = self.state.keen.vy.clamp(-2.4, 2.2);

        self.move_keen_with_tiles(assets, self.state.keen.vx, self.state.keen.vy);
        self.state.keen.action = KeenAction::Swim;
        self.state.keen.anim_tick += 1;
    }

    fn step_platforming(
        &mut self,
        assets: &Keen4Assets,
        input: InputState,
        just_jump: bool,
        just_pogo: bool,
        just_fire: bool,
        _just_up: bool,
    ) {
        // Jump buffer
        if just_jump {
            self.state.keen.jump_buffer = if self.assist.jump_buffer { 8 } else { 1 };
        } else if self.state.keen.jump_buffer > 0 {
            self.state.keen.jump_buffer -= 1;
        }

        // Coyote timer
        if self.state.keen.on_ground {
            self.state.keen.coyote_timer = if self.assist.coyote_time { 7 } else { 0 };
        } else if self.state.keen.coyote_timer > 0 {
            self.state.keen.coyote_timer -= 1;
        }

        // Facing updates when not mid-pole
        if !self.state.keen.on_pole && self.state.keen.shoot_timer == 0 {
            if input.left {
                self.state.keen.facing = -1;
            } else if input.right {
                self.state.keen.facing = 1;
            }
        }

        // Toggle pogo
        if just_pogo {
            if self.state.keen.on_pole {
                self.state.keen.on_pole = false;
            }
            self.state.keen.pogo_active = !self.state.keen.pogo_active;
            if self.state.keen.pogo_active && self.state.keen.on_ground {
                self.state.keen.vy = if self.cheats.jump_cheat { -5.2 } else { -3.55 };
                self.state.keen.on_ground = false;
                self.sound_queue.push(SoundEvent::PlaySfx(SFX_POGO));
            }
        }

        // Fire Neural Stunner
        if just_fire && self.state.keen.shoot_cooldown == 0 {
            if self.state.ammo > 0 || self.cheats.god_mode {
                if !self.cheats.god_mode {
                    self.state.ammo -= 1;
                }
                self.state.keen.pogo_active = false;
                self.state.keen.shoot_timer = 14;
                self.state.keen.shoot_cooldown = 16;
                let dir = self.state.keen.facing;
                let sx = self.state.keen.x + if dir > 0 { 16.0 } else { -6.0 };
                let sy = self.state.keen.y + 8.0;
                let mut shot = Actor {
                    id: self.state.next_actor_id,
                    kind: ActorKind::StunnerShot,
                    x: sx,
                    y: sy,
                    vx: 4.2 * dir as f32,
                    vy: 0.0,
                    dir,
                    state_timer: 140,
                    stunned_ticks: 0,
                    active: true,
                    home_y: sy,
                };
                if input.up && !self.state.keen.on_ground {
                    shot.vx = 0.0;
                    shot.vy = -4.2;
                }
                self.state.next_actor_id += 1;
                self.state.actors.push(shot);
                self.sound_queue.push(SoundEvent::PlaySfx(SFX_STUNNER_FIRE));
            } else {
                self.sound_queue.push(SoundEvent::PlaySfx(SFX_BUMP));
            }
        }

        // Pole grabbing & climbing
        let center_tx = ((self.state.keen.x + 12.0) / 16.0).floor() as i32;
        let body_ty = ((self.state.keen.y + 16.0) / 16.0).floor() as i32;
        let on_pole_tile = self.tile_intile(assets, center_tx, body_ty) == 1;

        if !self.state.keen.on_pole && on_pole_tile && (input.up || (!self.state.keen.on_ground && input.down)) {
            self.state.keen.on_pole = true;
            self.state.keen.pogo_active = false;
            self.state.keen.on_ground = false;
            self.state.keen.vx = 0.0;
            self.state.keen.vy = 0.0;
            self.state.keen.pole_x = center_tx;
            self.state.keen.x = (center_tx * 16) as f32;
        }

        if self.state.keen.on_pole {
            let pole_here = self.tile_intile(assets, self.state.keen.pole_x, body_ty) == 1;
            if !pole_here {
                self.state.keen.on_pole = false;
            } else if just_jump {
                self.state.keen.on_pole = false;
                self.state.keen.vy = if self.cheats.jump_cheat { -5.0 } else { -3.4 };
                self.state.keen.vx = self.state.keen.facing as f32 * 1.4;
                self.sound_queue.push(SoundEvent::PlaySfx(SFX_JUMP));
            } else {
                let climb = if input.up {
                    -1.25
                } else if input.down {
                    2.0
                } else {
                    0.0
                };
                if climb != 0.0 {
                    self.state.keen.anim_tick += 1;
                }
                self.state.keen.y += climb;
                self.state.keen.action = KeenAction::Pole;
                return;
            }
        }

        // Drop through one-way platforms (Down + Jump)
        if self.state.keen.on_ground && input.down && just_jump {
            let feet_tx = ((self.state.keen.x + 12.0) / 16.0).floor() as i32;
            let feet_ty = ((self.state.keen.y + 33.0) / 16.0).floor() as i32;
            if self.tile_north(assets, feet_tx, feet_ty) == 17 {
                self.state.keen.drop_through_timer = 14;
                self.state.keen.on_ground = false;
                self.state.keen.y += 4.0;
                self.state.keen.jump_buffer = 0;
            }
        }

        // Jump execution (normal or pogo super bounce)
        if self.state.keen.jump_buffer > 0 && (self.state.keen.on_ground || self.state.keen.coyote_timer > 0) {
            self.state.keen.jump_buffer = 0;
            self.state.keen.coyote_timer = 0;
            self.state.keen.on_ground = false;
            if self.state.keen.pogo_active {
                self.state.keen.vy = if self.cheats.jump_cheat { -6.0 } else { -4.65 };
                self.sound_queue.push(SoundEvent::PlaySfx(SFX_POGO));
            } else {
                self.state.keen.vy = if self.cheats.jump_cheat { -5.4 } else { -3.75 };
                self.sound_queue.push(SoundEvent::PlaySfx(SFX_JUMP));
            }
        }

        // Variable jump height cut when jump button released early
        if !input.jump && !self.state.keen.pogo_active && self.state.keen.vy < -1.5 {
            self.state.keen.vy *= 0.86;
        }

        // Horizontal movement
        let target_vx = if self.state.keen.shoot_timer > 0 && self.state.keen.on_ground {
            0.0
        } else if self.state.keen.pogo_active {
            let dir = if input.left { -1.0 } else if input.right { 1.0 } else { 0.0 };
            self.state.keen.vx + dir * 0.14
        } else if input.left {
            -1.95
        } else if input.right {
            1.95
        } else {
            0.0
        };

        if self.state.keen.pogo_active {
            self.state.keen.vx = target_vx.clamp(-2.25, 2.25);
        } else if self.state.keen.on_ground {
            self.state.keen.vx = target_vx;
        } else {
            self.state.keen.vx += (target_vx - self.state.keen.vx) * 0.18;
        }

        // Gravity
        self.state.keen.vy = (self.state.keen.vy + 0.165).min(4.6);

        let was_on_ground = self.state.keen.on_ground;
        self.move_keen_with_tiles(assets, self.state.keen.vx, self.state.keen.vy);

        // Automatic pogo bounce on landing
        if self.state.keen.pogo_active && self.state.keen.on_ground {
            self.state.keen.on_ground = false;
            self.state.keen.vy = if input.jump {
                if self.cheats.jump_cheat { -5.8 } else { -4.55 }
            } else {
                -3.35
            };
            self.sound_queue.push(SoundEvent::PlaySfx(SFX_POGO));
        } else if !was_on_ground && self.state.keen.on_ground {
            self.sound_queue.push(SoundEvent::PlaySfx(SFX_LAND));
        }

        // Walk footstep SFX & action state
        self.state.keen.action = if self.state.keen.shoot_timer > 0 {
            KeenAction::Shoot
        } else if self.state.keen.pogo_active {
            KeenAction::Pogo
        } else if !self.state.keen.on_ground {
            if self.state.keen.vy < 0.0 {
                KeenAction::Jump
            } else {
                KeenAction::Fall
            }
        } else if self.state.keen.vx.abs() > 0.1 {
            if self.state.keen.anim_tick % 14 == 0 {
                let sfx = if (self.state.keen.anim_tick / 14) % 2 == 0 {
                    SFX_WALK1
                } else {
                    SFX_WALK2
                };
                self.sound_queue.push(SoundEvent::PlaySfx(sfx));
            }
            KeenAction::Walk
        } else if input.down {
            KeenAction::Duck
        } else if input.up {
            KeenAction::LookUp
        } else {
            KeenAction::Stand
        };
        self.state.keen.anim_tick += 1;
    }

    fn move_keen_with_tiles(&mut self, assets: &Keen4Assets, dx: f32, dy: f32) {
        // Keen hitbox matches EGAGRAPH SpriteMeta box=(4, 0)..(19, 31)
        let hb_w = 16.0f32;
        let hb_h = 32.0f32;
        let x_pad = 4.0f32;

        // Horizontal step
        let next_x = self.state.keen.x + dx;
        if dx > 0.0 {
            if self.hits_wall_x(assets, next_x + x_pad + hb_w, self.state.keen.y + 4.0, self.state.keen.y + hb_h - 4.0, true) {
                let tx = ((next_x + x_pad + hb_w) / 16.0).floor();
                self.state.keen.x = tx * 16.0 - (x_pad + hb_w) - 0.01;
                self.state.keen.vx = 0.0;
            } else {
                self.state.keen.x = next_x;
            }
        } else if dx < 0.0 {
            if self.hits_wall_x(assets, next_x + x_pad, self.state.keen.y + 4.0, self.state.keen.y + hb_h - 4.0, false) {
                let tx = ((next_x + x_pad) / 16.0).floor() + 1.0;
                self.state.keen.x = tx * 16.0 - x_pad + 0.01;
                self.state.keen.vx = 0.0;
            } else {
                self.state.keen.x = next_x;
            }
        }

        // Vertical step + slope support
        let next_y = self.state.keen.y + dy;
        self.state.keen.on_ground = false;
        self.state.keen.standing_platform = None;

        if dy >= 0.0 {
            // Check tile floor or slope beneath left & right feet
            let prev_feet = self.state.keen.y + hb_h;
            let new_feet = next_y + hb_h;
            let mut snapped_y: Option<f32> = None;

            for fx in [self.state.keen.x + 5.0, self.state.keen.x + 19.0] {
                let tx = (fx / 16.0).floor() as i32;
                let start_ty = ((prev_feet - 6.0) / 16.0).floor() as i32;
                let end_ty = (new_feet / 16.0).floor() as i32;
                for ty in start_ty..=end_ty {
                    let north = self.tile_north(assets, tx, ty);
                    if north == 0 {
                        continue;
                    }
                    if north == 17 && self.state.keen.drop_through_timer > 0 {
                        continue;
                    }
                    let floor_y = slope_floor_y(north, tx, ty, fx);
                    if prev_feet <= floor_y + 7.0 && new_feet >= floor_y {
                        let candidate = floor_y - hb_h;
                        snapped_y = Some(match snapped_y {
                            Some(cur) => cur.min(candidate),
                            None => candidate,
                        });
                    }
                }
            }

            // Check moving / dropping platforms
            for (idx, a) in self.state.actors.iter().enumerate() {
                if !a.active {
                    continue;
                }
                if !matches!(a.kind, ActorKind::MovingPlatform | ActorKind::DroppingPlatform | ActorKind::Bounder) {
                    continue;
                }
                let pw = if matches!(a.kind, ActorKind::Bounder) { 20.0 } else { 32.0 };
                if self.state.keen.x + 19.0 > a.x && self.state.keen.x + 5.0 < a.x + pw {
                    if prev_feet <= a.y + 7.0 && new_feet >= a.y {
                        let candidate = a.y - hb_h;
                        if snapped_y.map_or(true, |cur| candidate <= cur) {
                            snapped_y = Some(candidate);
                            self.state.keen.standing_platform = Some(idx);
                        }
                    }
                }
            }

            if let Some(sy) = snapped_y {
                self.state.keen.y = sy;
                self.state.keen.vy = 0.0;
                self.state.keen.on_ground = true;
            } else {
                self.state.keen.y = next_y;
            }
        } else {
            // Moving upward -> check south_wall ceilings
            let mut hit_ceil = false;
            for fx in [self.state.keen.x + 5.0, self.state.keen.x + 19.0] {
                let tx = (fx / 16.0).floor() as i32;
                let ty = (next_y / 16.0).floor() as i32;
                if self.tile_south(assets, tx, ty) != 0 {
                    hit_ceil = true;
                    break;
                }
            }
            if hit_ceil {
                let ty = (next_y / 16.0).floor() + 1.0;
                self.state.keen.y = ty * 16.0 + 0.01;
                self.state.keen.vy = 0.0;
            } else {
                self.state.keen.y = next_y;
            }
        }

        // Carry Keen on standing platform
        if let Some(pidx) = self.state.keen.standing_platform {
            if let Some(plat) = self.state.actors.get(pidx) {
                self.state.keen.x += plat.vx;
            }
        }
    }

    fn hits_wall_x(&self, assets: &Keen4Assets, x: f32, y_top: f32, y_bot: f32, moving_right: bool) -> bool {
        let tx = (x / 16.0).floor() as i32;
        let ty0 = (y_top / 16.0).floor() as i32;
        let ty1 = (y_bot / 16.0).floor() as i32;
        for ty in ty0..=ty1 {
            let block = if moving_right {
                self.tile_west(assets, tx, ty)
            } else {
                self.tile_east(assets, tx, ty)
            };
            if block != 0 {
                return true;
            }
        }
        false
    }

    fn check_keen_tile_triggers(&mut self, assets: &Keen4Assets, just_up: bool) {
        let tx = ((self.state.keen.x + 12.0) / 16.0).floor() as i32;
        let ty = ((self.state.keen.y + 16.0) / 16.0).floor() as i32;
        let feet_ty = ((self.state.keen.y + 28.0) / 16.0).floor() as i32;

        for cy in [ty, feet_ty] {
            let fg = self.get_fg(tx, cy) as usize;
            let intile = assets.maps.tile_info.fg_intile.get(fg).copied().unwrap_or(0) & 0x7f;
            match intile {
                // Hazard
                3 => {
                    self.hurt_keen();
                    return;
                }
                // Doorway teleport when pressing Up
                2 if just_up => {
                    let info = self.get_info(tx, cy);
                    if info != 0 {
                        let dst_x = ((info >> 8) & 0xff) as f32 * 16.0;
                        let dst_y = (info & 0xff) as f32 * 16.0 - 8.0;
                        self.state.keen.x = dst_x;
                        self.state.keen.y = dst_y;
                        self.state.keen.vx = 0.0;
                        self.state.keen.vy = 0.0;
                        self.sound_queue.push(SoundEvent::PlaySfx(SFX_DOOR_OPEN));
                        return;
                    }
                }
                // Toggle Switch (5, 6, 15)
                5 | 6 | 15 if just_up => {
                    let info = self.get_info(tx, cy);
                    if info != 0 {
                        let target_x = ((info >> 8) & 0xff) as i32;
                        let target_y = (info & 0xff) as i32;
                        self.toggle_bridge_at(assets, target_x, target_y);
                        self.sound_queue.push(SoundEvent::PlaySfx(SFX_SWITCH));
                    }
                }
                // Keygem Holder (7=Red, 8=Yellow, 9=Blue, 10=Green)
                7..=10 => {
                    let gem_idx = (intile - 7) as usize;
                    if self.state.gems[gem_idx] > 0 {
                        self.state.gems[gem_idx] -= 1;
                        let info = self.get_info(tx, cy);
                        // Clear holder intile by advancing FG tile if animated or clearing door
                        if info != 0 {
                            let dx = ((info >> 8) & 0xff) as i32;
                            let dy = (info & 0xff) as i32;
                            self.open_gem_door(assets, dx, dy);
                        }
                        self.sound_queue.push(SoundEvent::PlaySfx(SFX_DOOR_OPEN));
                    }
                }
                // Tile-embedded pickup items (21..=28)
                21..=28 => {
                    self.clear_fg(tx, cy);
                    match intile {
                        21 => {
                            self.state.drops += 1;
                            if self.state.drops >= 100 {
                                self.state.drops -= 100;
                                self.state.lives += 1;
                                self.sound_queue.push(SoundEvent::PlaySfx(SFX_EXTRA_LIFE));
                                self.add_popup(self.state.keen.x, self.state.keen.y, "1UP!", 11);
                            } else {
                                self.sound_queue.push(SoundEvent::PlaySfx(SFX_CANDY));
                                self.add_popup(self.state.keen.x, self.state.keen.y, "DROP", 11);
                            }
                        }
                        22..=25 => {
                            let gem = (intile - 22) as usize;
                            self.state.gems[gem] = self.state.gems[gem].saturating_add(1);
                            self.sound_queue.push(SoundEvent::PlaySfx(SFX_KEYGEM));
                            self.add_popup(self.state.keen.x, self.state.keen.y, "GEM!", 14);
                        }
                        26 => {
                            self.state.ammo += 5;
                            self.sound_queue.push(SoundEvent::PlaySfx(SFX_CANDY));
                            self.add_popup(self.state.keen.x, self.state.keen.y, "+5 AMMO", 14);
                        }
                        _ => {
                            self.award_points(100);
                            self.sound_queue.push(SoundEvent::PlaySfx(SFX_CANDY));
                            self.add_popup(self.state.keen.x, self.state.keen.y, "100", 10);
                        }
                    }
                }
                _ => {}
            }
        }
    }

    fn toggle_bridge_at(&mut self, assets: &Keen4Assets, start_x: i32, y: i32) {
        let mut x = start_x;
        let max_w = self.state.map_width as i32;
        while x >= 0 && x < max_w {
            let cur = self.get_fg(x, y);
            if cur == 0 {
                // Place solid bridge tile using neighboring tile or animated flip
                break;
            }
            let delta = assets.maps.tile_info.fg_anim.get(cur as usize).copied().unwrap_or(0);
            if delta != 0 {
                let next = (cur as i32 + delta as i32).max(0) as u16;
                self.set_fg(x, y, next);
            } else {
                self.set_fg(x, y, 0);
            }
            x += 1;
        }
    }

    fn open_gem_door(&mut self, assets: &Keen4Assets, x: i32, start_y: i32) {
        let mut y = start_y;
        let max_h = self.state.map_height as i32;
        while y >= 0 && y < max_h {
            let fg = self.get_fg(x, y);
            if fg == 0 {
                break;
            }
            let north = assets.maps.tile_info.north_wall.get(fg as usize).copied().unwrap_or(0);
            let west = assets.maps.tile_info.west_wall.get(fg as usize).copied().unwrap_or(0);
            if north == 0 && west == 0 {
                break;
            }
            self.set_fg(x, y, 0);
            y += 1;
        }
    }

    fn step_actors(&mut self, assets: &Keen4Assets) {
        let kx = self.state.keen.x + 4.0;
        let ky = self.state.keen.y + 4.0;
        let kw = 16.0f32;
        let kh = 28.0f32;
        let len = self.state.actors.len();

        let mut shots_to_spawn: Vec<Actor> = Vec::new();
        let mut rescued_council = false;
        let mut dialog_to_open: Option<(String, String)> = None;

        for idx in 0..len {
            let mut actor = self.state.actors[idx].clone();
            if !actor.active {
                continue;
            }

            if actor.stunned_ticks > 0 {
                actor.stunned_ticks -= 1;
                self.state.actors[idx] = actor;
                continue;
            }

            actor.state_timer = actor.state_timer.wrapping_add(1);

            match actor.kind {
                ActorKind::StunnerShot => {
                    actor.x += actor.vx;
                    actor.y += actor.vy;
                    actor.state_timer = actor.state_timer.saturating_sub(2);
                    let tx = ((actor.x + 6.0) / 16.0).floor() as i32;
                    let ty = ((actor.y + 6.0) / 16.0).floor() as i32;
                    if actor.state_timer <= 2 || self.tile_west(assets, tx, ty) != 0 || self.tile_north(assets, tx, ty) == 1 {
                        actor.active = false;
                        self.sound_queue.push(SoundEvent::PlaySfx(SFX_SHOT_WALL));
                    } else {
                        for other in &mut self.state.actors {
                            if !other.active || other.id == actor.id {
                                continue;
                            }
                            if is_stunnable(other.kind) && other.stunned_ticks == 0 && aabb_hit(actor.x, actor.y, 12.0, 12.0, other.x, other.y, 20.0, 22.0) {
                                other.stunned_ticks = 350;
                                actor.active = false;
                                self.sound_queue.push(SoundEvent::PlaySfx(SFX_STUNNER_HIT));
                                break;
                            }
                        }
                    }
                }
                ActorKind::MovingPlatform => {
                    let next_x = actor.x + actor.vx;
                    let next_y = actor.y + actor.vy;
                    let tx = ((next_x + 16.0) / 16.0).floor() as i32;
                    let ty = ((next_y + 8.0) / 16.0).floor() as i32;
                    let info = self.get_info(tx, ty);
                    match info {
                        43 => {
                            actor.vx = 0.0;
                            actor.vy = -0.8;
                        }
                        44 => {
                            actor.vx = 0.8;
                            actor.vy = 0.0;
                        }
                        45 => {
                            actor.vx = 0.0;
                            actor.vy = 0.8;
                        }
                        46 => {
                            actor.vx = -0.8;
                            actor.vy = 0.0;
                        }
                        31 => {
                            actor.vx = -actor.vx;
                            actor.vy = -actor.vy;
                        }
                        _ => {}
                    }
                    actor.x += actor.vx;
                    actor.y += actor.vy;
                }
                ActorKind::DroppingPlatform => {
                    if self.state.keen.standing_platform == Some(idx) {
                        actor.vy = (actor.vy + 0.06).min(1.6);
                    } else if actor.y > actor.home_y {
                        actor.vy = -0.5;
                    } else {
                        actor.vy = 0.0;
                        actor.y = actor.home_y;
                    }
                    actor.y += actor.vy;
                }
                ActorKind::DartShooter(dir) => {
                    if actor.state_timer % 140 == 0 {
                        let (vx, vy) = match dir {
                            0 => (0.0, -2.6),
                            1 => (2.6, 0.0),
                            2 => (0.0, 2.6),
                            _ => (-2.6, 0.0),
                        };
                        shots_to_spawn.push(Actor {
                            id: self.state.next_actor_id,
                            kind: ActorKind::Dart,
                            x: actor.x,
                            y: actor.y,
                            vx,
                            vy,
                            dir: 1,
                            state_timer: 180,
                            stunned_ticks: 0,
                            active: true,
                            home_y: actor.y,
                        });
                        self.state.next_actor_id += 1;
                    }
                }
                ActorKind::Dart => {
                    actor.x += actor.vx;
                    actor.y += actor.vy;
                    let tx = ((actor.x + 6.0) / 16.0).floor() as i32;
                    let ty = ((actor.y + 6.0) / 16.0).floor() as i32;
                    if actor.state_timer > 240 || self.tile_north(assets, tx, ty) == 1 {
                        actor.active = false;
                    }
                    if aabb_hit(kx, ky, kw, kh, actor.x, actor.y, 12.0, 12.0) {
                        self.hurt_keen();
                    }
                }
                ActorKind::Collectible(cid) => {
                    if aabb_hit(kx, ky, kw, kh, actor.x, actor.y, 14.0, 14.0) {
                        actor.active = false;
                        self.collect_item(cid, actor.x, actor.y);
                    }
                }
                ActorKind::Wetsuit => {
                    if aabb_hit(kx, ky, kw, kh, actor.x, actor.y, 20.0, 20.0) {
                        actor.active = false;
                        self.state.has_wetsuit = true;
                        self.sound_queue.push(SoundEvent::PlaySfx(SFX_COUNCIL_RESCUED));
                        dialog_to_open = Some((
                            "WETSUIT ACQUIRED!".to_string(),
                            "Keen slipped into the Wetsuit! Now he can dive into the Well of Wishes.".to_string(),
                        ));
                    }
                }
                ActorKind::CouncilMember => {
                    self.patrol_ground_actor(assets, &mut actor, 0.45);
                    if aabb_hit(kx, ky, kw, kh, actor.x, actor.y, 20.0, 26.0) {
                        actor.active = false;
                        rescued_council = true;
                    }
                }
                ActorKind::PrincessLindsey => {
                    if aabb_hit(kx, ky, kw, kh, actor.x, actor.y, 20.0, 28.0) {
                        actor.active = false;
                        let hint = assets
                            .strings
                            .janitor_dialogue
                            .first()
                            .cloned()
                            .unwrap_or_else(|| "Princess Lindsey says: Beware the Shikadi in the Shadowlands!".to_string());
                        self.sound_queue.push(SoundEvent::PlaySfx(SFX_COUNCIL_RESCUED));
                        dialog_to_open = Some(("PRINCESS LINDSEY".to_string(), hint));
                    }
                }
                ActorKind::MadMushroom => {
                    let feet_h = actor_feet_height(assets, &actor, self.state.anim_tick);
                    actor.vy += 0.14;
                    let next_y = actor.y + actor.vy;
                    let tx = ((actor.x + 12.0) / 16.0).floor() as i32;
                    let ty = ((next_y + feet_h) / 16.0).floor() as i32;
                    if actor.vy > 0.0 && self.tile_north(assets, tx, ty) != 0 {
                        let floor_y = slope_floor_y(self.tile_north(assets, tx, ty), tx, ty, actor.x + 12.0);
                        actor.y = floor_y - feet_h;
                        actor.vy = -3.1;
                    } else {
                        actor.y = next_y;
                    }
                    actor.dir = if kx < actor.x { -1 } else { 1 };
                    if aabb_hit(kx + 2.0, ky + 2.0, kw - 4.0, kh - 4.0, actor.x + 2.0, actor.y + 2.0, 22.0, feet_h - 4.0) {
                        self.hurt_keen();
                    }
                }
                ActorKind::Bounder => {
                    let feet_h = actor_feet_height(assets, &actor, self.state.anim_tick);
                    actor.vy += 0.14;
                    let nx = actor.x + actor.vx;
                    let tx_w = ((nx + 10.0) / 16.0).floor() as i32;
                    let ty_m = ((actor.y + feet_h * 0.5) / 16.0).floor() as i32;
                    if self.tile_west(assets, tx_w, ty_m) != 0 || self.tile_east(assets, tx_w, ty_m) != 0 {
                        actor.vx = -actor.vx;
                        actor.dir = -actor.dir;
                    } else {
                        actor.x = nx;
                    }
                    let ny = actor.y + actor.vy;
                    let ty_f = ((ny + feet_h) / 16.0).floor() as i32;
                    let north = self.tile_north(assets, tx_w, ty_f);
                    if actor.vy > 0.0 && north != 0 {
                        let floor_y = slope_floor_y(north, tx_w, ty_f, actor.x + 10.0);
                        actor.y = floor_y - feet_h;
                        actor.vy = -2.8;
                    } else {
                        actor.y = ny;
                    }
                }
                ActorKind::Dopefish | ActorKind::Schoolfish | ActorKind::SpriteEnemy => {
                    actor.x += actor.vx;
                    let tx = ((actor.x + 12.0) / 16.0).floor() as i32;
                    let ty = ((actor.y + 12.0) / 16.0).floor() as i32;
                    if self.tile_west(assets, tx, ty) != 0 || self.tile_east(assets, tx, ty) != 0 {
                        actor.vx = -actor.vx;
                        actor.dir = -actor.dir;
                    }
                    if aabb_hit(kx + 2.0, ky + 2.0, kw - 4.0, kh - 4.0, actor.x + 4.0, actor.y + 4.0, 20.0, 18.0) {
                        self.hurt_keen();
                    }
                }
                ActorKind::WaterMine => {
                    actor.y = actor.home_y + ((actor.state_timer as f32) * 0.04).sin() * 6.0;
                    if aabb_hit(kx + 2.0, ky + 2.0, kw - 4.0, kh - 4.0, actor.x + 3.0, actor.y + 3.0, 14.0, 14.0) {
                        self.hurt_keen();
                    }
                }
                ActorKind::Slime => {
                    if actor.state_timer > 90 {
                        actor.active = false;
                    }
                }
                _ => {
                    let speed = if matches!(actor.kind, ActorKind::Arachnut) { 1.35 } else { 0.5 };
                    self.patrol_ground_actor(assets, &mut actor, speed);
                    if aabb_hit(kx + 2.0, ky + 2.0, kw - 4.0, kh - 4.0, actor.x + 2.0, actor.y + 4.0, 18.0, 18.0) {
                        if matches!(actor.kind, ActorKind::Skypest) && self.state.keen.vy > 0.5 {
                            actor.active = false;
                            self.state.keen.vy = -2.6;
                            self.sound_queue.push(SoundEvent::PlaySfx(SFX_STUNNER_HIT));
                        } else {
                            self.hurt_keen();
                        }
                    }
                }
            }

            self.state.actors[idx] = actor;
        }

        self.state.actors.extend(shots_to_spawn);
        self.state.actors.retain(|a| a.active || a.stunned_ticks > 0);

        if rescued_council {
            self.complete_current_level(assets);
        } else if let Some((title, body)) = dialog_to_open {
            self.state.mode = GameMode::Dialog {
                title,
                body,
                resume_to_world: false,
            };
        }
    }

    fn patrol_ground_actor(&self, assets: &Keen4Assets, actor: &mut Actor, speed: f32) {
        let feet_h = actor_feet_height(assets, actor, 0);
        actor.vx = speed * actor.dir as f32;
        let nx = actor.x + actor.vx;
        let probe_x = if actor.dir > 0 { nx + 18.0 } else { nx - 2.0 };
        let tx = (probe_x / 16.0).floor() as i32;
        let ty_mid = ((actor.y + feet_h * 0.5) / 16.0).floor() as i32;
        let feet_y = actor.y + feet_h;
        let ty_floor_cur = ((feet_y + 2.0) / 16.0).floor() as i32;
        let ty_floor_step = ((feet_y + 12.0) / 16.0).floor() as i32;

        let has_floor = self.tile_north(assets, tx, ty_floor_cur) != 0
            || self.tile_north(assets, tx, ty_floor_step) != 0;

        let blocked = self.tile_west(assets, tx, ty_mid) != 0
            || self.tile_east(assets, tx, ty_mid) != 0
            || self.get_info(tx, ty_mid) == 31
            || !has_floor;

        if blocked {
            actor.dir = -actor.dir;
            actor.vx = -actor.vx;
        } else {
            actor.x = nx;
            let cx = actor.x + 10.0;
            let c_tx = (cx / 16.0).floor() as i32;
            let start_ty = ((feet_y - 6.0) / 16.0).floor() as i32;
            let end_ty = ((feet_y + 10.0) / 16.0).floor() as i32;
            for ty in start_ty..=end_ty {
                let north = self.tile_north(assets, c_tx, ty);
                if north != 0 {
                    actor.y = slope_floor_y(north, c_tx, ty, cx) - feet_h;
                    break;
                }
            }
        }
    }

    fn collect_item(&mut self, cid: u16, x: f32, y: f32) {
        match cid {
            57..=60 => {
                let g = (cid - 57) as usize;
                self.state.gems[g] = self.state.gems[g].saturating_add(1);
                self.sound_queue.push(SoundEvent::PlaySfx(SFX_KEYGEM));
                self.add_popup(x, y, "GEM", 14);
            }
            61 => {
                self.state.drops += 1;
                if self.state.drops >= 100 {
                    self.state.drops -= 100;
                    self.state.lives += 1;
                    self.sound_queue.push(SoundEvent::PlaySfx(SFX_EXTRA_LIFE));
                    self.add_popup(x, y, "1UP!", 11);
                } else {
                    self.sound_queue.push(SoundEvent::PlaySfx(SFX_CANDY));
                    self.add_popup(x, y, "+1", 11);
                }
            }
            62 => {
                self.award_points(100);
                self.sound_queue.push(SoundEvent::PlaySfx(SFX_CANDY));
                self.add_popup(x, y, "100", 10);
            }
            63 => {
                self.award_points(200);
                self.sound_queue.push(SoundEvent::PlaySfx(SFX_CANDY));
                self.add_popup(x, y, "200", 11);
            }
            64 => {
                self.award_points(500);
                self.sound_queue.push(SoundEvent::PlaySfx(SFX_CANDY));
                self.add_popup(x, y, "500", 14);
            }
            65 => {
                self.award_points(1000);
                self.sound_queue.push(SoundEvent::PlaySfx(SFX_BIG_SCORE));
                self.add_popup(x, y, "1000", 12);
            }
            66 => {
                self.award_points(2000);
                self.sound_queue.push(SoundEvent::PlaySfx(SFX_BIG_SCORE));
                self.add_popup(x, y, "2000", 14);
            }
            67 => {
                self.award_points(5000);
                self.sound_queue.push(SoundEvent::PlaySfx(SFX_BIG_SCORE));
                self.add_popup(x, y, "5000", 13);
            }
            68 => {
                self.state.ammo += 5;
                self.sound_queue.push(SoundEvent::PlaySfx(SFX_CANDY));
                self.add_popup(x, y, "+5", 14);
            }
            _ => {}
        }
    }

    fn award_points(&mut self, pts: u32) {
        self.state.score = self.state.score.saturating_add(pts);
        while self.state.score >= self.state.next_extra_life {
            self.state.lives = self.state.lives.saturating_add(1);
            self.sound_queue.push(SoundEvent::PlaySfx(SFX_EXTRA_LIFE));
            // Guard against a zero / overflowing threshold (e.g. from a hand-edited save),
            // which would otherwise loop forever.
            match self.state.next_extra_life.checked_mul(2) {
                Some(next) if next > 0 => self.state.next_extra_life = next,
                _ => {
                    self.state.next_extra_life = u32::MAX;
                    break;
                }
            }
        }
    }

    fn add_popup(&mut self, x: f32, y: f32, text: &str, color: u8) {
        self.state.popups.push(FloatingPopup {
            x,
            y,
            text: text.to_string(),
            color,
            timer: 42,
        });
    }

    fn hurt_keen(&mut self) {
        if self.cheats.god_mode || self.state.keen.invuln_timer > 0 {
            return;
        }
        self.sound_queue.push(SoundEvent::PlaySfx(SFX_DIE));
        self.state.keen.vy = -3.2;
        self.state.keen.action = KeenAction::Dead;
        self.state.mode = GameMode::PlayerDying { timer: 95 };
    }

    fn update_camera(&mut self, target_x: f32, target_y: f32) {
        let (vw, vh) = if self.display.widescreen {
            (WIDE_W as f32, WIDE_H as f32)
        } else {
            (CLASSIC_W as f32, CLASSIC_H as f32)
        };
        let desired_x = target_x - vw * 0.45;
        let desired_y = target_y - vh * 0.48;
        self.state.cam_x += (desired_x - self.state.cam_x) * 0.18;
        self.state.cam_y += (desired_y - self.state.cam_y) * 0.18;

        let min_pos = 32.0;
        let max_x = ((self.state.map_width as f32 - 2.0) * 16.0 - vw).max(min_pos);
        let max_y = ((self.state.map_height as f32 - 2.0) * 16.0 - vh).max(min_pos);
        self.state.cam_x = self.state.cam_x.clamp(min_pos, max_x);
        self.state.cam_y = self.state.cam_y.clamp(min_pos, max_y);
    }

    pub fn get_bg(&self, tx: i32, ty: i32) -> u16 {
        if tx < 0 || ty < 0 || tx >= self.state.map_width as i32 || ty >= self.state.map_height as i32 {
            return 0;
        }
        let idx = ty as usize * self.state.map_width as usize + tx as usize;
        self.state.bg_plane.get(idx).copied().unwrap_or(0)
    }

    pub fn get_fg(&self, tx: i32, ty: i32) -> u16 {
        if tx < 0 || ty < 0 || tx >= self.state.map_width as i32 || ty >= self.state.map_height as i32 {
            return 0;
        }
        let idx = ty as usize * self.state.map_width as usize + tx as usize;
        self.state.fg_plane.get(idx).copied().unwrap_or(0)
    }

    pub fn set_fg(&mut self, tx: i32, ty: i32, val: u16) {
        if tx < 0 || ty < 0 || tx >= self.state.map_width as i32 || ty >= self.state.map_height as i32 {
            return;
        }
        let idx = ty as usize * self.state.map_width as usize + tx as usize;
        if let Some(slot) = self.state.fg_plane.get_mut(idx) {
            *slot = val;
        }
    }

    pub fn clear_fg(&mut self, tx: i32, ty: i32) {
        self.set_fg(tx, ty, 0);
    }

    pub fn get_info(&self, tx: i32, ty: i32) -> u16 {
        if tx < 0 || ty < 0 || tx >= self.state.map_width as i32 || ty >= self.state.map_height as i32 {
            return 0;
        }
        let idx = ty as usize * self.state.map_width as usize + tx as usize;
        self.state.info_plane.get(idx).copied().unwrap_or(0)
    }

    fn tile_north(&self, assets: &Keen4Assets, tx: i32, ty: i32) -> u8 {
        let fg = self.get_fg(tx, ty) as usize;
        assets.maps.tile_info.north_wall.get(fg).copied().unwrap_or(0)
    }

    fn tile_south(&self, assets: &Keen4Assets, tx: i32, ty: i32) -> u8 {
        let fg = self.get_fg(tx, ty) as usize;
        assets.maps.tile_info.south_wall.get(fg).copied().unwrap_or(0)
    }

    fn tile_east(&self, assets: &Keen4Assets, tx: i32, ty: i32) -> u8 {
        let fg = self.get_fg(tx, ty) as usize;
        assets.maps.tile_info.east_wall.get(fg).copied().unwrap_or(0)
    }

    fn tile_west(&self, assets: &Keen4Assets, tx: i32, ty: i32) -> u8 {
        let fg = self.get_fg(tx, ty) as usize;
        assets.maps.tile_info.west_wall.get(fg).copied().unwrap_or(0)
    }

    fn tile_intile(&self, assets: &Keen4Assets, tx: i32, ty: i32) -> u8 {
        let fg = self.get_fg(tx, ty) as usize;
        assets.maps.tile_info.fg_intile.get(fg).copied().unwrap_or(0) & 0x7f
    }
}

/// Largest coordinate magnitude accepted from a save state. Keeps every later
/// `f32 -> i32` conversion and pixel/tile arithmetic far away from overflow.
const MAX_SAVE_COORD: f32 = 1_000_000.0;

fn check_coord(name: &str, v: f32) -> Result<(), String> {
    if !v.is_finite() {
        return Err(format!("Invalid save state: {name} is not a finite number"));
    }
    if v.abs() > MAX_SAVE_COORD {
        return Err(format!("Invalid save state: {name} = {v} is out of range"));
    }
    Ok(())
}

/// Validates a user-supplied save state before it replaces the live state.
/// Everything that is later used as an index or converted to an integer
/// coordinate is checked here, so a bad file is rejected instead of panicking.
fn validate_save_state(assets: &Keen4Assets, payload: &SaveStatePayload) -> Result<(), String> {
    if payload.version != SAVE_STATE_VERSION {
        return Err(format!(
            "Unsupported save state version {} (expected {SAVE_STATE_VERSION})",
            payload.version
        ));
    }
    let st = &payload.state;
    let map_count = assets.maps.maps.len();
    if st.current_map >= map_count {
        return Err(format!(
            "Invalid save state: current_map {} is out of range (0..{map_count})",
            st.current_map
        ));
    }
    match &st.mode {
        GameMode::LevelIntro { map_idx, .. } | GameMode::LevelComplete { map_idx, .. } => {
            if *map_idx >= map_count {
                return Err(format!(
                    "Invalid save state: mode map_idx {map_idx} is out of range (0..{map_count})"
                ));
            }
        }
        _ => {}
    }
    if st.map_width == 0 || st.map_height == 0 {
        return Err(format!(
            "Invalid save state: map size {}x{} must be non-zero",
            st.map_width, st.map_height
        ));
    }
    let cells = st.map_width as usize * st.map_height as usize;
    for (name, plane) in [
        ("bg_plane", &st.bg_plane),
        ("fg_plane", &st.fg_plane),
        ("info_plane", &st.info_plane),
    ] {
        if plane.len() != cells {
            return Err(format!(
                "Invalid save state: {name} has {} tiles, expected {}x{} = {cells}",
                plane.len(),
                st.map_width,
                st.map_height
            ));
        }
    }
    if st.next_extra_life == 0 {
        return Err("Invalid save state: next_extra_life must be non-zero".to_string());
    }

    check_coord("world_x", st.world_x)?;
    check_coord("world_y", st.world_y)?;
    check_coord("cam_x", st.cam_x)?;
    check_coord("cam_y", st.cam_y)?;
    let k = &st.keen;
    check_coord("keen.x", k.x)?;
    check_coord("keen.y", k.y)?;
    check_coord("keen.vx", k.vx)?;
    check_coord("keen.vy", k.vy)?;
    if let Some(p) = k.standing_platform {
        if p >= st.actors.len() {
            return Err(format!(
                "Invalid save state: keen.standing_platform {p} is not a valid actor index"
            ));
        }
    }
    for (i, a) in st.actors.iter().enumerate() {
        check_coord(&format!("actors[{i}].x"), a.x)?;
        check_coord(&format!("actors[{i}].y"), a.y)?;
        check_coord(&format!("actors[{i}].vx"), a.vx)?;
        check_coord(&format!("actors[{i}].vy"), a.vy)?;
        check_coord(&format!("actors[{i}].home_y"), a.home_y)?;
    }
    for (i, p) in st.popups.iter().enumerate() {
        check_coord(&format!("popups[{i}].x"), p.x)?;
        check_coord(&format!("popups[{i}].y"), p.y)?;
    }
    Ok(())
}

fn actor_feet_height(assets: &Keen4Assets, actor: &Actor, anim_tick: u64) -> f32 {
    actor_sprite(actor, anim_tick)
        .and_then(|cid| assets.ega.sprite_by_chunk(cid))
        .map(|s| ((s.meta.yh / 16) + 1).max(16) as f32)
        .unwrap_or(24.0)
}

fn is_stunnable(kind: ActorKind) -> bool {
    matches!(
        kind,
        ActorKind::PoisonSlug
            | ActorKind::Bounder
            | ActorKind::Lick
            | ActorKind::Wormouth
            | ActorKind::Skypest
            | ActorKind::Arachnut
            | ActorKind::Mimrock
            | ActorKind::BlueBird
    )
}

fn aabb_hit(ax: f32, ay: f32, aw: f32, ah: f32, bx: f32, by: f32, bw: f32, bh: f32) -> bool {
    ax < bx + bw && ax + aw > bx && ay < by + bh && ay + ah > by
}

fn slope_floor_y(north_flag: u8, tx: i32, ty: i32, px: f32) -> f32 {
    let base_y = (ty * 16) as f32;
    let local_x = (px - (tx * 16) as f32).clamp(0.0, 15.99);
    match north_flag {
        1 | 17 => base_y,
        2 => base_y + local_x * 0.5,          // 22.5 deg descending right (top half)
        3 => base_y + 8.0 + local_x * 0.5,    // 22.5 deg descending right (bottom half)
        4 => base_y + local_x,                // 45 deg descending right
        5 => base_y + 8.0 - local_x * 0.5,    // 22.5 deg ascending right (top half)
        6 => base_y + 16.0 - local_x * 0.5,   // 22.5 deg ascending right (bottom half)
        7 => base_y + (15.0 - local_x),       // 45 deg ascending right
        _ => base_y,
    }
}
