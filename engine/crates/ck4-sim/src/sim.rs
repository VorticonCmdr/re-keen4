//! Full Commander Keen 4 simulation driver (`KeenSim`), `PollControls` (`Func9089`),
//! `PlayLoop` (`Func9308`), retail Demo playback (`ID_IN.C`), dialogs, cheats, rewind,
//! and strict v2 save-state validation.

use std::collections::VecDeque;

use ck4_formats::{FontAsset, Keen4Assets};

use crate::attract::{
    advance_attract_cycle, card_meta, control_hotkey_match, song_for_map,
    start_control_panel, start_demo_playback, start_help_viewer, start_high_scores,
    start_paddle_war, start_retry_menu, start_status_screen, start_terminator_intro, start_title_screen, step_help_viewer, step_paddle_war,
    step_retry_menu, step_star_wars_crawl, step_status_screen, step_terminator_intro,
    step_title_screen, PanelItemKind, PADDLE_PANEL_EX, PADDLE_PANEL_SX,
};
use crate::keen::{check_in_tiles, move_with_platform};
use crate::obj::{
    remove_obj, ACTIVE_ALWAYS, ACTIVE_NO, ACTIVE_REMOVABLE, ACTIVE_YES, CLASS_INERT, CLASS_KEEN,
    CLASS_PLATFORM, CLASS_STUNNED, MAX_ACTORS,
};
use crate::rng::next_rnd;
use crate::state_machine::{dispatch_contact, dispatch_react, do_actor};
use crate::types::{
    AssistSettings, CheatFlags, ControlAction, ControlCard, ControlDialog, ControlReturn,
    DebugOverlays, DialogOutcome, DialogPage, DialogSpeaker, Difficulty, DisplayConfig, GameMode,
    GameState, InputState, KeenAction, SaveStatePayload, SimCtx, SoundEvent, CLASSIC_W,
    SAVE_STATE_VERSION,
};
use crate::world::{
    load_map, reset_fade, start_fade_in, start_fade_out, start_new_game, step_palette_fade,
    DEMOTICS, MINTICS, WORLD_MAP_INDEX,
};
use crate::worldmap::{check_map_water, scroll_screen_side, scroll_screen_world};

// Audio chunk indices matching `AUDIOCK4.H` / `AUDIO.CK4`.
pub const SFX_WALK1: usize = 0x00;
pub const SFX_WALK2: usize = 0x01;
pub const SFX_JUMP: usize = 0x02;
pub const SFX_LAND: usize = 0x03;
pub const SFX_STUNNER_FIRE: usize = 0x04;
pub const SFX_STUNNER_HIT: usize = 0x05;
pub const SFX_SHOT_WALL: usize = 0x19;
pub const SFX_POGO: usize = 0x07;
pub const SFX_CANDY: usize = 0x08;
pub const SFX_BIG_SCORE: usize = 0x08;
pub const SFX_EXTRA_LIFE: usize = 0x11;
pub const SFX_KEYGEM: usize = 0x13;
pub const SFX_SWITCH: usize = 0x15;
pub const SFX_DOOR_OPEN: usize = 0x12;
pub const SFX_DIE: usize = 0x17;
pub const SFX_BUMP: usize = 0x0F;
pub const SFX_WORLD_STEP: usize = 0x00;
pub const SFX_ENTER_LEVEL: usize = 0x0C;
pub const SFX_COUNCIL_RESCUED: usize = 0x0D;
pub const SFX_SWIM: usize = 0x2B;
pub const SFX_LEVEL_COMPLETE: usize = 0x0D;

/// Returns the expected background song index for the active `GameMode` & `current_map`.
pub fn expected_song_for_state(state: &GameState) -> Option<usize> {
    match &state.mode {
        GameMode::NpcDialog { music, .. } => (*music).or_else(|| song_for_map(state.current_map)),
        GameMode::WorldMap
        | GameMode::PlayingLevel
        | GameMode::LevelIntro { .. }
        | GameMode::DemoPlayback { .. }
        | GameMode::StatusScreen { .. }
        | GameMode::DebugWarpPrompt { .. }
        | GameMode::ControlPanel { ingame: true, .. }
        | GameMode::HelpViewer {
            is_endtext: false,
            from_attract: false,
            ..
        }
        | GameMode::PaddleWar {
            return_to_panel: false,
            ..
        } => song_for_map(state.current_map),
        GameMode::StarWarsCrawl { .. } => song_for_map(0x0C),
        GameMode::HelpViewer {
            is_endtext: true, ..
        } => song_for_map(7),
        GameMode::PaddleWar {
            return_to_panel: true,
            return_to_world,
            ..
        } => {
            if *return_to_world {
                song_for_map(state.current_map)
            } else {
                None
            }
        }
        GameMode::TerminatorIntro { .. }
        | GameMode::TitleScreen { .. }
        | GameMode::HighScores { .. }
        | GameMode::RetryMenu { .. }
        | GameMode::GameOver { .. }
        | GameMode::ControlPanel { ingame: false, .. }
        | GameMode::HelpViewer {
            is_endtext: false,
            from_attract: true,
            ..
        } => None,
    }
}

pub const MAX_REWIND_SNAPSHOTS: usize = 360;

#[derive(Debug, Clone)]
pub struct RewindSnapshot {
    pub state: GameState,
    pub cheats: CheatFlags,
    pub prev_input: InputState,
}

pub struct KeenSim {
    pub state: GameState,
    pub assist: AssistSettings,
    pub cheats: CheatFlags,
    pub debug: DebugOverlays,
    pub display: DisplayConfig,
    pub rewind: VecDeque<RewindSnapshot>,
    pub sound_queue: Vec<SoundEvent>,
    pub save_slots: [Option<(String, String)>; 6],
    pub control_panel_snapshot: Option<GameMode>,
    pub panel_sound_choice: u8,
    pub panel_music_choice: u8,
    pub panel_two_button_firing: bool,
    pub panel_fix_jerky: bool,
    pub panel_svga_compat: bool,
    pub last_step_ran_play_loop: bool,
    play_input_latch: InputState,
    prev_input: InputState,
    current_song: Option<usize>,
}

impl KeenSim {
    pub fn new(assets: &Keen4Assets) -> Self {
        Self {
            state: crate::world::initial_game_state(assets),
            assist: AssistSettings::default(),
            cheats: CheatFlags::default(),
            debug: DebugOverlays::default(),
            display: DisplayConfig::default(),
            rewind: VecDeque::with_capacity(MAX_REWIND_SNAPSHOTS),
            sound_queue: Vec::new(),
            save_slots: std::array::from_fn(|_| None),
            control_panel_snapshot: None,
            panel_sound_choice: 2,
            panel_music_choice: 1,
            panel_two_button_firing: false,
            panel_fix_jerky: false,
            panel_svga_compat: false,
            last_step_ran_play_loop: false,
            play_input_latch: InputState::default(),
            prev_input: InputState::default(),
            current_song: None,
        }
    }

    pub fn fatal_error(&self) -> Option<&str> {
        self.state.fatal_error.as_deref()
    }

    pub fn current_song(&self) -> Option<usize> {
        self.current_song
    }

    /// Port of `ID_SD.C:SD_SoundPlaying`. Sound `0` is indistinguishable from "not playing" in C.
    pub fn sound_playing(&self) -> Option<usize> {
        if self.state.sfx_tics_left > 0 {
            self.state.active_sfx_id.filter(|&id| id != 0)
        } else {
            None
        }
    }

    /// Port of `ID_SD.C:SD_StopSound` + synchronizes control-panel radio state.
    pub fn set_sfx_device(&mut self, dev: u8) {
        if self.state.sfx_device != dev {
            self.state.sfx_device = dev;
            self.state.active_sfx_id = None;
            self.state.active_sfx_priority = 0;
            self.state.sfx_tics_left = 0;
            self.state.waiting_for_sound = false;
        }
        let panel_choice = if dev == 2 && self.panel_sound_choice == 3 {
            3
        } else {
            dev.min(3)
        };
        self.panel_sound_choice = panel_choice;
        if let GameMode::ControlPanel {
            ref mut sound_choice,
            ..
        } = self.state.mode
        {
            *sound_choice = panel_choice;
        }
        if let Some(GameMode::ControlPanel {
            ref mut sound_choice,
            ..
        }) = self.control_panel_snapshot
        {
            *sound_choice = panel_choice;
        }
    }

    pub fn set_music_enabled(&mut self, enabled: bool) {
        let choice = u8::from(enabled);
        self.panel_music_choice = choice;
        if let GameMode::ControlPanel {
            ref mut music_choice,
            ..
        } = self.state.mode
        {
            *music_choice = choice;
        }
        if let Some(GameMode::ControlPanel {
            ref mut music_choice,
            ..
        }) = self.control_panel_snapshot
        {
            *music_choice = choice;
        }
    }

    pub fn stop_sound(&mut self) {
        self.state.active_sfx_id = None;
        self.state.active_sfx_priority = 0;
        self.state.sfx_tics_left = 0;
        self.state.waiting_for_sound = false;
        self.sound_queue.push(SoundEvent::StopSfx);
    }

    /// Returns `true` when the active mode is consuming keyboard text input (name / save-slot / debug warp).
    pub fn is_text_entry_active(&self) -> bool {
        matches!(
            self.state.mode,
            GameMode::HighScores {
                entering_slot: Some(_),
                ..
            } | GameMode::ControlPanel {
                editing_slot: Some(_),
                ..
            } | GameMode::DebugWarpPrompt { .. }
        )
    }

    fn flush_sound_events(&mut self, assets: &Keen4Assets, events: Vec<SoundEvent>) {
        for ev in events {
            match ev {
                SoundEvent::SetMusic(song) => {
                    self.current_song = song;
                }
                SoundEvent::PlaySfx(id) => {
                    let sfx_meta = match self.state.sfx_device {
                        0 => None,
                        1 => assets
                            .audio
                            .pc_sounds
                            .get(id)
                            .map(|s| (s.priority, s.data.len())),
                        _ => assets
                            .audio
                            .adlib_sounds
                            .get(id)
                            .map(|s| (s.priority, s.data.len())),
                    };
                    if let Some((priority, data_len)) = sfx_meta {
                        if data_len > 0
                            && (self.state.sfx_tics_left <= 0
                                || self.state.active_sfx_id.is_none()
                                || priority >= self.state.active_sfx_priority)
                        {
                            let tics_left = data_len / 2;
                            if tics_left > 0 {
                                self.state.active_sfx_id = Some(id);
                                self.state.active_sfx_priority = priority;
                                self.state.sfx_tics_left = tics_left as i32;
                            } else {
                                self.state.active_sfx_id = None;
                                self.state.active_sfx_priority = 0;
                                self.state.sfx_tics_left = 0;
                            }
                        }
                    }
                }
                SoundEvent::StopSfx => {
                    self.state.active_sfx_id = None;
                    self.state.active_sfx_priority = 0;
                    self.state.sfx_tics_left = 0;
                    self.state.waiting_for_sound = false;
                }
                SoundEvent::SetSfxDevice(dev) => {
                    self.state.sfx_device = dev;
                    self.state.active_sfx_id = None;
                    self.state.active_sfx_priority = 0;
                    self.state.sfx_tics_left = 0;
                    self.state.waiting_for_sound = false;
                }
                SoundEvent::SetMusicEnabled(_) => {}
            }
            self.sound_queue.push(ev);
        }
        if self.state.waiting_for_sound && self.state.sfx_tics_left <= 0 {
            self.state.waiting_for_sound = false;
        }
    }

    pub fn new_game(&mut self, assets: &Keen4Assets, difficulty: Difficulty) {
        self.rewind.clear();
        self.play_input_latch = InputState::default();
        start_new_game(assets, &mut self.state, difficulty, WORLD_MAP_INDEX);
        let song = song_for_map(WORLD_MAP_INDEX);
        self.current_song = song;
        self.sound_queue.push(SoundEvent::SetMusic(song));
    }

    pub fn warp_to_level(&mut self, assets: &Keen4Assets, map_idx: usize, difficulty: Difficulty) {
        let clamped = map_idx.min(assets.maps.map_count().saturating_sub(1));
        self.rewind.clear();
        self.play_input_latch = InputState::default();
        self.state.difficulty = difficulty;
        reset_fade(&mut self.state);
        if clamped == WORLD_MAP_INDEX {
            load_map(assets, &mut self.state, WORLD_MAP_INDEX, false, false);
            self.state.mode = GameMode::WorldMap;
        } else {
            load_map(assets, &mut self.state, clamped, false, false);
            self.state.mode = GameMode::LevelIntro {
                map_idx: clamped,
                timer: 70,
                anim_step: 0,
            };
        }
        let song = song_for_map(clamped);
        self.current_song = song;
        self.sound_queue.push(SoundEvent::SetMusic(song));
    }

    pub fn return_to_world_map(&mut self, assets: &Keen4Assets) {
        self.play_input_latch = InputState::default();
        load_map(assets, &mut self.state, WORLD_MAP_INDEX, false, true);
        start_fade_in(&mut self.state);
        self.state.mode = GameMode::WorldMap;
        let song = song_for_map(WORLD_MAP_INDEX);
        self.current_song = song;
        self.sound_queue.push(SoundEvent::SetMusic(song));
    }

    pub fn set_cheats(&mut self, cheats: CheatFlags) {
        if cheats.no_clip != self.cheats.no_clip && !self.state.objs.is_empty() {
            self.state.objs[0].clipping = if cheats.no_clip { 0 } else { 1 };
        }
        self.cheats = cheats;
    }

    pub fn grant_all_cheat_items(&mut self) {
        self.state.gems = [99, 99, 99, 99];
        self.state.ammo = 99;
        self.state.has_wetsuit = true;
        self.state.score = (self.state.score as i32).wrapping_add(0xbb8) as u32;
        if !self.state.is_demo && (self.state.score as i32) >= (self.state.next_extra_life as i32) {
            self.sound_queue.push(SoundEvent::PlaySfx(SFX_EXTRA_LIFE));
            self.state.lives = (self.state.lives as i16).wrapping_add(1) as i32;
            self.state.next_extra_life =
                (self.state.next_extra_life as i32).wrapping_mul(2) as u32;
        }
    }

    pub fn complete_current_level(&mut self, assets: &Keen4Assets) {
        let map_idx = self.state.current_map;
        if map_idx == WORLD_MAP_INDEX {
            self.return_to_world_map(assets);
        } else if map_idx < self.state.completed_levels.len() {
            self.state.completed_levels[map_idx] = true;
            self.state.just_completed = Some(map_idx);
            self.sound_queue.push(SoundEvent::PlaySfx(SFX_LEVEL_COMPLETE));
            self.return_to_world_map(assets);
        }
    }

    /// Port of `K4_MOD04.C:Func792A` `F10+W` level warp: restricted to ingame and levels `1..=18`.
    pub fn debug_warp_to_level(&mut self, assets: &Keen4Assets, level: i32) -> bool {
        if !matches!(self.state.mode, GameMode::WorldMap | GameMode::PlayingLevel)
            || !(1..=18).contains(&level)
        {
            return false;
        }
        self.warp_to_level(assets, level as usize, self.state.difficulty);
        true
    }

    /// Port of `K4_MOD04.C:Func792A` `F10+Z`: zeroes lives and calls `KillKeen`.
    pub fn debug_suicide(&mut self, assets: &Keen4Assets) {
        if !matches!(self.state.mode, GameMode::WorldMap | GameMode::PlayingLevel) {
            return;
        }
        self.state.lives = 0;
        let mut sounds = Vec::new();
        let mut ctx = SimCtx {
            assets,
            sounds: &mut sounds,
            cheats: self.cheats,
            assist: self.assist,
            display: self.display,
        };
        crate::keen::kill_keen(&mut ctx, &mut self.state);
        self.flush_sound_events(assets, sounds);
    }

    pub fn open_status_screen(&mut self) {
        let rtw = matches!(self.state.mode, GameMode::WorldMap);
        if matches!(
            self.state.mode,
            GameMode::WorldMap | GameMode::PlayingLevel
        ) {
            self.sound_queue.push(SoundEvent::PlaySfx(0x22));
            self.state.mode = GameMode::StatusScreen {
                scroll_y: -0x98,
                closing: false,
                return_to_world: rtw,
            };
        }
    }

    pub fn open_help_viewer(&mut self, assets: &Keen4Assets, article: Option<usize>) {
        let attract_cycle = match self.state.mode {
            GameMode::TerminatorIntro { cycle_step, .. }
            | GameMode::TitleScreen { cycle_step, .. }
            | GameMode::StarWarsCrawl { cycle_step, .. }
            | GameMode::DemoPlayback { cycle_step, .. } => Some(cycle_step),
            GameMode::HighScores { cycle_step, .. } => cycle_step.or(Some(4)),
            _ => None,
        };
        let rtw = matches!(self.state.mode, GameMode::WorldMap);
        let mut sounds = Vec::new();
        let mut ctx = SimCtx {
            assets,
            sounds: &mut sounds,
            cheats: self.cheats,
            assist: self.assist,
            display: self.display,
        };
        let from_panel = matches!(self.state.mode, GameMode::ControlPanel { .. });
        if from_panel {
            self.control_panel_snapshot = Some(self.state.mode.clone());
        }
        start_help_viewer(
            &mut ctx,
            &mut self.state,
            article,
            false,
            rtw,
            attract_cycle,
            from_panel,
        );
        self.flush_sound_events(assets, sounds);
    }

    pub fn open_paddle_war(&mut self) {
        let rtw = matches!(self.state.mode, GameMode::WorldMap);
        let from_panel = matches!(self.state.mode, GameMode::ControlPanel { .. });
        if from_panel {
            self.control_panel_snapshot = Some(self.state.mode.clone());
        }
        start_paddle_war(&mut self.state, rtw, from_panel);
    }

    pub fn open_high_scores(&mut self, assets: &Keen4Assets) {
        self.play_input_latch = InputState::default();
        let mut sounds = Vec::new();
        let mut ctx = SimCtx {
            assets,
            sounds: &mut sounds,
            cheats: self.cheats,
            assist: self.assist,
            display: self.display,
        };
        start_high_scores(&mut ctx, &mut self.state, None, None);
        reset_fade(&mut self.state);
        self.flush_sound_events(assets, sounds);
    }

    pub fn play_intro_sequence(&mut self, assets: &Keen4Assets) {
        let mut sounds = Vec::new();
        let mut ctx = SimCtx {
            assets,
            sounds: &mut sounds,
            cheats: self.cheats,
            assist: self.assist,
            display: self.display,
        };
        start_terminator_intro(&mut ctx, &mut self.state, 0);
        self.flush_sound_events(assets, sounds);
    }

    pub fn play_demo(&mut self, assets: &Keen4Assets, demo_idx: usize) {
        let cycle_step = demo_idx.saturating_mul(2).saturating_add(1).min(6) as u8;
        self.restart_demo(assets, demo_idx, cycle_step);
    }

    pub fn restart_demo(&mut self, assets: &Keen4Assets, demo_idx: usize, cycle_step: u8) {
        self.play_input_latch = InputState::default();
        let mut sounds = Vec::new();
        let mut ctx = SimCtx {
            assets,
            sounds: &mut sounds,
            cheats: self.cheats,
            assist: self.assist,
            display: self.display,
        };
        start_demo_playback(&mut ctx, &mut self.state, demo_idx, cycle_step);
        self.flush_sound_events(assets, sounds);
    }

    pub fn get_bg(&self, tx: i32, ty: i32) -> u16 {
        if tx < 0
            || ty < 0
            || tx >= self.state.map_width as i32
            || ty >= self.state.map_height as i32
        {
            return 0;
        }
        let idx = ty as usize * self.state.map_width as usize + tx as usize;
        self.state.bg_plane.get(idx).copied().unwrap_or(0)
    }

    pub fn get_fg(&self, tx: i32, ty: i32) -> u16 {
        if tx < 0
            || ty < 0
            || tx >= self.state.map_width as i32
            || ty >= self.state.map_height as i32
        {
            return 0;
        }
        let idx = ty as usize * self.state.map_width as usize + tx as usize;
        self.state.fg_plane.get(idx).copied().unwrap_or(0)
    }

    pub fn get_info(&self, tx: i32, ty: i32) -> u16 {
        if tx < 0
            || ty < 0
            || tx >= self.state.map_width as i32
            || ty >= self.state.map_height as i32
        {
            return 0;
        }
        let idx = ty as usize * self.state.map_width as usize + tx as usize;
        self.state.info_plane.get(idx).copied().unwrap_or(0)
    }

    /// Captures the current simulation state, cheat flags, and edge-input state for rewind.
    pub fn push_rewind_snapshot(&mut self) {
        if self.rewind.len() >= MAX_REWIND_SNAPSHOTS {
            self.rewind.pop_front();
        }
        self.rewind.push_back(RewindSnapshot {
            state: self.state.clone(),
            cheats: self.cheats,
            prev_input: self.prev_input,
        });
    }

    pub fn step_rewind(&mut self, _assets: &Keen4Assets) -> bool {
        if let Some(prev) = self.rewind.pop_back() {
            let cur_sfx_device = self.state.sfx_device;
            self.state = prev.state;
            self.cheats = prev.cheats;
            self.prev_input = prev.prev_input;
            if self.state.sfx_device != cur_sfx_device {
                self.state.sfx_device = cur_sfx_device;
                self.state.active_sfx_id = None;
                self.state.active_sfx_priority = 0;
                self.state.sfx_tics_left = 0;
                self.state.waiting_for_sound = false;
            }
            self.play_input_latch = InputState::default();
            let song = expected_song_for_state(&self.state);
            if song != self.current_song {
                self.current_song = song;
                self.sound_queue.push(SoundEvent::SetMusic(song));
            }
            true
        } else {
            false
        }
    }

    pub fn save_state_json(&self) -> Result<String, String> {
        let mut state = self.state.clone();
        // `K4_MOD03.C:180` (`SaveTheGame`): clears riding platform pointer before writing.
        state.riding_obj = None;
        let payload = SaveStatePayload {
            version: SAVE_STATE_VERSION,
            state,
        };
        serde_json::to_string(&payload).map_err(|e| e.to_string())
    }

    pub fn load_state_json(&mut self, assets: &Keen4Assets, json: &str) -> Result<(), String> {
        let payload: SaveStatePayload =
            serde_json::from_str(json).map_err(|e| format!("Invalid save state JSON: {e}"))?;
        validate_save_state(assets, &payload)?;
        let cur_sfx_device = self.state.sfx_device;
        self.state = payload.state;
        self.state.loaded_game = true;
        self.state.slow_motion_wait = 0;
        self.state.sfx_device = cur_sfx_device;
        self.state.active_sfx_id = None;
        self.state.active_sfx_priority = 0;
        self.state.sfx_tics_left = 0;
        self.state.waiting_for_sound = false;
        if self.state.last_obj.is_none()
            && self.state.objs.len() >= 2
            && self.state.objs[0].next.is_none()
        {
            crate::obj::rebuild_obj_links(&mut self.state);
        } else if self.state.obj_free_head.is_none()
            && self.state.objs.iter().skip(2).any(|o| !o.used)
        {
            crate::obj::rebuild_obj_free_list(&mut self.state);
        }
        if self.state.tile_anim_chains.is_empty() && !self.state.bg_plane.is_empty() {
            crate::tile_anim::init_tile_anims(assets, &mut self.state);
        }
        // `K4_MOD03.C:279-304` (`LoadTheGame`): redraw all loaded objects and clear stale draw handles.
        self.state.sprite_order_seq = 0;
        for ob in &mut self.state.objs {
            if ob.used {
                ob.needtoredraw = 1;
                ob.placed_sprite = None;
                ob.sprite_order = 0;
                if ob.obclass == CLASS_STUNNED {
                    ob.extra_sprite = None;
                } else if ob.obclass == CLASS_PLATFORM {
                    ob.extra_sprite = None;
                    ob.extra_sprite2 = None;
                }
            }
        }
        // `K4_MOD04.C:1556-1565` (`PlayLoop` entry): clear edge latches & invulnerability,
        // recentre camera, reseed RNG, and reset tic timing when loading into active play.
        if matches!(
            self.state.mode,
            GameMode::WorldMap | GameMode::PlayingLevel
        ) {
            self.state.ctrl.jump_held = false;
            self.state.ctrl.pogo_held = false;
            self.state.ctrl.fire_held = false;
            self.state.switch_used_hold = false;
            self.state.playstate = 0;
            self.state.invuln_timer = 0;
            self.state.scroll_lock = false;
            self.state.demo_two_button_hold = 0;
            crate::worldmap::update_camera_center(assets, &mut self.state, 0);
            crate::rng::init_rnd_t(
                &mut self.state.rnd_index,
                !self.state.is_demo,
                self.state.wall_clock_hundredths,
                self.state.tick,
            );
            self.state.lasttimecount = DEMOTICS;
            self.state.tics = DEMOTICS;
            self.state.play_tic_acc = 0;
            self.state.play_first_frame = true;
        }
        self.rewind.clear();
        self.play_input_latch = InputState::default();
        self.sound_queue.push(SoundEvent::StopSfx);
        let song = expected_song_for_state(&self.state);
        self.current_song = song;
        self.sound_queue.push(SoundEvent::SetMusic(song));
        Ok(())
    }

    pub fn keen_action_for_telemetry(&self) -> KeenAction {
        let Some(k) = self.state.objs.first() else {
            return KeenAction::Stand;
        };
        if self.state.current_map == WORLD_MAP_INDEX {
            if matches!(self.state.mode, GameMode::WorldMap) && k.state == 0x1546 {
                return KeenAction::Swim;
            }
            return if k.xdir != 0 || k.ydir != 0 {
                KeenAction::Walk
            } else {
                KeenAction::Stand
            };
        }
        if k.state == 0x0CF2 {
            return KeenAction::Dead;
        }
        if (0x10B2..=0x1148).contains(&k.state) {
            return KeenAction::Pogo;
        }
        if (0x1166..=0x12D8).contains(&k.state) {
            return KeenAction::Pole;
        }
        if k.state == 0x0B8A || k.state == 0x0BE4 {
            return KeenAction::Duck;
        }
        if k.state == 0x0BC6 {
            return KeenAction::LookUp;
        }
        if (0x13A0..=0x13FA).contains(&k.state) {
            return KeenAction::Shoot;
        }
        if (0x1492..=0x16B4).contains(&k.state) {
            return KeenAction::Swim;
        }
        if k.hitnorth == 0 {
            if k.yspeed < 0 {
                KeenAction::Jump
            } else {
                KeenAction::Fall
            }
        } else if k.xmove != 0 {
            KeenAction::Walk
        } else {
            KeenAction::Stand
        }
    }

    /// Advances the simulation by 1 `70 Hz` PIT tic. PlayLoop modes execute one pass per
    /// `DEMOTICS` (3 tics) in demos/high-scores or `MINTICS` (2 tics) in live play (`K4_MOD04.C:1565`, `ID_RF.C:1449-1497`).
    pub fn step(&mut self, assets: &Keen4Assets, input: InputState) {
        self.last_step_ran_play_loop = false;
        if self.state.fatal_error.is_some() {
            self.prev_input = input;
            return;
        }
        self.state.tick = self.state.tick.wrapping_add(1);
        let is_playloop_mode = matches!(
            self.state.mode,
            GameMode::WorldMap
                | GameMode::PlayingLevel
                | GameMode::DemoPlayback { .. }
                | GameMode::HighScores {
                    entering_slot: None,
                    ..
                }
        );
        if !is_playloop_mode {
            self.state.tics = 1;
            self.state.lasttimecount = self.state.lasttimecount.wrapping_add(1);
        }

        if self.state.sfx_tics_left > 0 {
            self.state.sfx_tics_left -= 1;
            if self.state.sfx_tics_left <= 0 {
                self.state.active_sfx_id = None;
                self.state.active_sfx_priority = 0;
                self.state.waiting_for_sound = false;
            }
        }
        if self.state.waiting_for_sound {
            if self.sound_playing().is_some() {
                self.prev_input = input;
                return;
            }
            self.state.waiting_for_sound = false;
        }
        step_palette_fade(&mut self.state, 1);

        // Save periodic rewind snapshots during active play
        if matches!(
            self.state.mode,
            GameMode::WorldMap | GameMode::PlayingLevel
        ) && (self.state.tick % 6 == 0)
        {
            self.push_rewind_snapshot();
        }

        let prev = self.prev_input;
        let prev_confirm = prev.start_confirm;
        let prev_help = prev.help;
        let prev_status = prev.status;
        let prev_esc = prev.escape;
        let prev_bat = prev.cheat_bat;
        let prev_debug_unlock = prev.cheat_debug_unlock;

        let mut sounds = Vec::new();
        {
            let mut ctx = SimCtx {
                assets,
                sounds: &mut sounds,
                cheats: self.cheats,
                assist: self.assist,
                display: self.display,
            };

            match self.state.mode.clone() {
                GameMode::TerminatorIntro { .. } => {
                    step_terminator_intro(
                        &mut ctx,
                        &mut self.state,
                        &input,
                        &prev,
                        (
                            self.panel_sound_choice,
                            self.panel_music_choice,
                            self.panel_two_button_firing,
                            self.panel_fix_jerky,
                            self.panel_svga_compat,
                        ),
                    );
                }
                GameMode::TitleScreen { .. } => {
                    step_title_screen(
                        &mut ctx,
                        &mut self.state,
                        &input,
                        &prev,
                        (
                            self.panel_sound_choice,
                            self.panel_music_choice,
                            self.panel_two_button_firing,
                            self.panel_fix_jerky,
                            self.panel_svga_compat,
                        ),
                    );
                }
                GameMode::StarWarsCrawl { .. } => {
                    step_star_wars_crawl(
                        &mut ctx,
                        &mut self.state,
                        &input,
                        &prev,
                        (
                            self.panel_sound_choice,
                            self.panel_music_choice,
                            self.panel_two_button_firing,
                            self.panel_fix_jerky,
                            self.panel_svga_compat,
                        ),
                    );
                }
                GameMode::HighScores { .. } => {
                    self.step_high_scores(&mut ctx, &input, &prev);
                }
                GameMode::ControlPanel { .. } => {
                    self.step_control_panel(&mut ctx, &input, &prev);
                }
                GameMode::HelpViewer { .. } => {
                    let exited_to_panel = step_help_viewer(&mut ctx, &mut self.state, &input, &prev);
                    if exited_to_panel {
                        if let Some(panel_mode) = self.control_panel_snapshot.take() {
                            self.state.mode = panel_mode;
                        }
                    }
                }
                GameMode::StatusScreen { .. } => {
                    step_status_screen(&mut ctx, &mut self.state, &input, &prev);
                }
                GameMode::RetryMenu { .. } => {
                    step_retry_menu(&mut ctx, &mut self.state, &input, &prev);
                }
                GameMode::PaddleWar { .. } => {
                    let exited_to_panel = step_paddle_war(&mut ctx, &mut self.state, &input, &prev);
                    if exited_to_panel {
                        if let Some(panel_mode) = self.control_panel_snapshot.take() {
                            self.state.mode = panel_mode;
                        }
                    }
                }
                GameMode::LevelIntro {
                    map_idx,
                    mut timer,
                    mut anim_step,
                } => {
                    anim_step = anim_step.wrapping_add(1);
                    timer -= self.state.tics;
                    if timer <= 0
                        || (input.start_confirm && !prev_confirm)
                        || (input.jump && !self.prev_input.jump)
                        || (input.fire && !self.prev_input.fire)
                    {
                        crate::rng::init_rnd_t(
                            &mut self.state.rnd_index,
                            !self.state.is_demo,
                            self.state.wall_clock_hundredths,
                            self.state.tick,
                        );
                        self.state.lasttimecount = DEMOTICS;
                        self.state.tics = DEMOTICS;
                        self.state.play_tic_acc = 0;
                        self.state.play_first_frame = true;
                        self.state.demo_two_button_hold = 0;
                        self.play_input_latch = InputState::default();
                        start_fade_in(&mut self.state);
                        self.state.mode = GameMode::PlayingLevel;
                    } else {
                        if timer <= 18 && self.state.fade_dir == 0 && self.state.fade_level == 3 {
                            start_fade_out(&mut self.state);
                        }
                        self.state.mode = GameMode::LevelIntro {
                            map_idx,
                            timer,
                            anim_step,
                        };
                    }
                }
                GameMode::GameOver { timer } => {
                    let step_tics = self.state.tics.max(1) as u16;
                    if timer <= step_tics
                        || input.any_key
                        || (input.start_confirm && !prev_confirm)
                        || (input.jump && !self.prev_input.jump)
                        || (input.fire && !self.prev_input.fire)
                        || (input.escape && !self.prev_input.escape)
                    {
                        let sc = self.state.score;
                        let cr = self.state.council_rescued as u16;
                        start_high_scores(&mut ctx, &mut self.state, Some((sc, cr)), None);
                    } else {
                        let next_timer = timer - step_tics;
                        if next_timer <= 18 && self.state.fade_dir == 0 && self.state.fade_level == 3 {
                            start_fade_out(&mut self.state);
                        }
                        self.state.mode = GameMode::GameOver {
                            timer: next_timer,
                        };
                    }
                }
                GameMode::NpcDialog {
                    pages,
                    mut page_idx,
                    mut lock_ticks,
                    outcome,
                    music,
                } => {
                    if lock_ticks > 0 {
                        lock_ticks = lock_ticks.saturating_sub(self.state.tics as u16);
                    }
                    let advance = lock_ticks == 0 && any_user_input(&input, &prev);
                    if advance {
                        if page_idx + 1 < pages.len() {
                            page_idx += 1;
                            let w = pages[page_idx].wait_tics;
                            self.state.mode = GameMode::NpcDialog {
                                pages,
                                page_idx,
                                lock_ticks: w,
                                outcome,
                                music,
                            };
                        } else {
                            self.apply_dialog_outcome(&mut ctx, outcome, music);
                        }
                    } else {
                        self.state.mode = GameMode::NpcDialog {
                            pages,
                            page_idx,
                            lock_ticks,
                            outcome,
                            music,
                        };
                    }
                }
                GameMode::DemoPlayback {
                    demo_idx,
                    offset,
                    count_left,
                    current_byte,
                    phase,
                    demo_done,
                    cycle_step,
                } => {
                    if input.help && !prev_help {
                        start_help_viewer(
                            &mut ctx,
                            &mut self.state,
                            None,
                            false,
                            false,
                            Some(cycle_step),
                            false,
                        );
                    } else if any_user_input(&input, &prev) && !input.cheat_end {
                        start_control_panel(
                            &mut ctx,
                            &mut self.state,
                            false,
                            ControlReturn::Attract { cycle_step },
                            (
                                self.panel_sound_choice,
                                self.panel_music_choice,
                                self.panel_two_button_firing,
                                self.panel_fix_jerky,
                                self.panel_svga_compat,
                            ),
                        );
                    } else {
                        self.step_demo_playback(
                            &mut ctx,
                            demo_idx,
                            offset,
                            count_left,
                            current_byte,
                            phase,
                            demo_done,
                            cycle_step,
                            input.cheat_end,
                        );
                    }
                }
                GameMode::DebugWarpPrompt {
                    input: mut warp_buf,
                    return_to_world,
                } => {
                    if input.escape && !prev_esc {
                        self.state.mode = if return_to_world {
                            GameMode::WorldMap
                        } else {
                            GameMode::PlayingLevel
                        };
                    } else if input.enter && !prev.enter {
                        if let Ok(lv) = warp_buf.parse::<i32>() {
                            if (1..=18).contains(&lv) {
                                let target = lv as usize;
                                load_map(ctx.assets, &mut self.state, target, false, false);
                                reset_fade(&mut self.state);
                                self.state.mode = GameMode::LevelIntro {
                                    map_idx: target,
                                    timer: 70,
                                    anim_step: 0,
                                };
                                ctx.set_music(song_for_map(target));
                            } else {
                                self.state.mode = if return_to_world {
                                    GameMode::WorldMap
                                } else {
                                    GameMode::PlayingLevel
                                };
                            }
                        } else {
                            self.state.mode = if return_to_world {
                                GameMode::WorldMap
                            } else {
                                GameMode::PlayingLevel
                            };
                        }
                    } else {
                        if input.backspace && !prev.backspace {
                            warp_buf.pop();
                        }
                        if let Some(ch) = input.typed_char {
                            if ch.is_ascii_digit() && warp_buf.len() < 2 {
                                warp_buf.push(ch);
                            }
                        }
                        self.state.mode = GameMode::DebugWarpPrompt {
                            input: warp_buf,
                            return_to_world,
                        };
                    }
                }
                GameMode::WorldMap | GameMode::PlayingLevel => {
                    let is_world = matches!(self.state.mode, GameMode::WorldMap);
                    if input.help && !prev_help {
                        self.play_input_latch = InputState::default();
                        start_help_viewer(
                            &mut ctx,
                            &mut self.state,
                            None,
                            false,
                            is_world,
                            None,
                            false,
                        );
                    } else if input.escape && !prev_esc {
                        self.play_input_latch = InputState::default();
                        let ret = if is_world {
                            ControlReturn::WorldMap
                        } else {
                            ControlReturn::PlayingLevel
                        };
                        start_control_panel(
                            &mut ctx,
                            &mut self.state,
                            true,
                            ret,
                            (
                                self.panel_sound_choice,
                                self.panel_music_choice,
                                self.panel_two_button_firing,
                                self.panel_fix_jerky,
                                self.panel_svga_compat,
                            ),
                        );
                    } else if input.status && !prev_status {
                        self.play_input_latch = InputState::default();
                        if input.cheat_debug_unlock && !prev_debug_unlock {
                            self.state.debug_keys_active = true;
                            self.state.mode = GameMode::NpcDialog {
                                pages: vec![DialogPage {
                                    speaker: DialogSpeaker::None,
                                    header: None,
                                    body: "Debug keys active".to_string(),
                                    extra_pic: None,
                                    wait_tics: 0,
                                }],
                                page_idx: 0,
                                lock_ticks: 0,
                                outcome: if is_world {
                                    DialogOutcome::ResumeWorldMap
                                } else {
                                    DialogOutcome::ResumeLevel
                                },
                                music: None,
                            };
                        } else {
                            start_status_screen(&mut ctx, &mut self.state, is_world);
                        }
                    } else if input.cheat_debug_unlock && !prev_debug_unlock {
                        self.play_input_latch = InputState::default();
                        self.state.debug_keys_active = true;
                        self.state.mode = GameMode::NpcDialog {
                            pages: vec![DialogPage {
                                speaker: DialogSpeaker::None,
                                header: None,
                                body: "Debug keys active".to_string(),
                                extra_pic: None,
                                wait_tics: 0,
                            }],
                            page_idx: 0,
                            lock_ticks: 0,
                            outcome: if is_world {
                                DialogOutcome::ResumeWorldMap
                            } else {
                                DialogOutcome::ResumeLevel
                            },
                            music: None,
                        };
                    } else {
                        if input.cheat_bat && !prev_bat && !input.cheat_bat_blocked {
                            self.play_input_latch = InputState::default();
                            self.state.ammo = 99;
                            self.state.lives += 1;
                            self.state.gems = [1, 1, 1, 1];
                            self.state.mode = GameMode::NpcDialog {
                                pages: vec![DialogPage {
                                    speaker: DialogSpeaker::None,
                                    header: None,
                                    body: "Cheat Option!\n\nYou just got all\nthe keys, 99 shots,\nand an extra keen!"
                                        .to_string(),
                                    extra_pic: None,
                                    wait_tics: 0,
                                }],
                                page_idx: 0,
                                lock_ticks: 0,
                                outcome: if is_world {
                                    DialogOutcome::ResumeWorldMap
                                } else {
                                    DialogOutcome::ResumeLevel
                                },
                                music: None,
                            };
                        } else if self.state.slow_motion_wait > 0 {
                            self.state.slow_motion_wait -= 1;
                            self.state.lasttimecount = self.state.lasttimecount.wrapping_add(1);
                            self.latch_live_play_edges(&input, &prev);
                        } else {
                            let run_frame = if self.state.play_first_frame {
                                self.state.play_first_frame = false;
                                self.state.play_tic_acc = 1;
                                self.state.tics = DEMOTICS;
                                self.state.lasttimecount = DEMOTICS;
                                true
                            } else if self.state.play_tic_acc >= MINTICS {
                                self.state.play_tic_acc = 1;
                                self.state.tics = MINTICS;
                                self.state.lasttimecount =
                                    self.state.lasttimecount.wrapping_add(MINTICS);
                                true
                            } else {
                                self.state.play_tic_acc += 1;
                                self.latch_live_play_edges(&input, &prev);
                                false
                            };
                            if run_frame {
                                let mut effective = input;
                                // Edge-trigger debug keys cleanly across multi-tic frames
                                effective.debug_e = input.debug_e && !prev.debug_e;
                                effective.debug_g = input.debug_g && !prev.debug_g;
                                effective.debug_i = input.debug_i && !prev.debug_i;
                                effective.debug_j = input.debug_j && !prev.debug_j;
                                effective.debug_n = input.debug_n && !prev.debug_n;
                                effective.debug_s = input.debug_s && !prev.debug_s;
                                effective.debug_w = input.debug_w && !prev.debug_w;
                                effective.debug_z = input.debug_z && !prev.debug_z;
                                Self::merge_live_play_latch(&mut effective, &self.play_input_latch);
                                self.play_input_latch = InputState::default();
                                self.poll_controls_live(&effective);
                                self.step_play_loop_inner(&mut ctx, &effective);
                                self.last_step_ran_play_loop = true;
                            }
                        }
                    }
                }
            }
            self.cheats = ctx.cheats;
            self.display = ctx.display;
        }

        self.flush_sound_events(assets, sounds);
        self.prev_input = input;
    }

    fn apply_dialog_outcome(
        &mut self,
        ctx: &mut SimCtx<'_>,
        outcome: DialogOutcome,
        music: Option<usize>,
    ) {
        match outcome {
            DialogOutcome::ResumeLevel => {
                self.state.mode = GameMode::PlayingLevel;
                if music.is_some() {
                    ctx.set_music(song_for_map(self.state.current_map));
                }
            }
            DialogOutcome::ResumeWorldMap => {
                self.state.mode = GameMode::WorldMap;
                if music.is_some() {
                    ctx.set_music(song_for_map(WORLD_MAP_INDEX));
                }
            }
            DialogOutcome::CompleteCurrentLevel { rescue_council } => {
                let map_idx = self.state.current_map;
                if !rescue_council && map_idx != WORLD_MAP_INDEX {
                    ctx.play_sfx(SFX_LEVEL_COMPLETE);
                }
                if map_idx > 0 && map_idx < self.state.completed_levels.len() {
                    self.state.completed_levels[map_idx] = true;
                    self.state.just_completed = Some(map_idx);
                }
                if rescue_council {
                    // Already incremented before dialog was constructed, or guard <= 8
                    self.state.council_rescued = self.state.council_rescued.min(8);
                }
                if self.state.council_rescued >= 8 {
                    start_help_viewer(ctx, &mut self.state, Some(0), true, true, None, false);
                } else {
                    load_map(ctx.assets, &mut self.state, WORLD_MAP_INDEX, false, true);
                    start_fade_in(&mut self.state);
                    self.state.mode = GameMode::WorldMap;
                    ctx.set_music(song_for_map(WORLD_MAP_INDEX));
                }
                if !rescue_council && map_idx != WORLD_MAP_INDEX {
                    self.state.waiting_for_sound = true;
                }
            }
            DialogOutcome::TriggerEndingSequence => {
                start_help_viewer(ctx, &mut self.state, Some(0), true, true, None, false);
            }
            DialogOutcome::AdvanceAttract { cycle_step } => {
                advance_attract_cycle(ctx, &mut self.state, cycle_step);
            }
        }
    }

    fn decode_demo_frame(
        &mut self,
        ctx: &mut SimCtx<'_>,
        demo_idx: usize,
        mut offset: usize,
        mut count_left: u16,
        mut current_byte: u8,
    ) -> Option<(usize, u16, u8, bool)> {
        let demo = ctx.assets.ega.demos.get(demo_idx)?;

        // Decode 1 DOS demo frame (`ID_IN.C:881-896`, `DEMOTICS = 3` tics per frame).
        if count_left == 0 {
            if offset + 1 >= demo.data.len() {
                return None;
            }
            let raw = demo.data[offset];
            current_byte = demo.data[offset + 1];
            offset += 2;
            count_left = if raw == 0 { 256 } else { raw as u16 };
        }

        let my = ((current_byte & 3) as i16) - 1;
        let mx = (((current_byte >> 2) & 3) as i16) - 1;
        let buttons = (current_byte >> 4) & 3;
        let b0 = (buttons & 1) != 0;
        let b1 = (buttons & 2) != 0;

        self.apply_two_button_controls(mx, my, b0, b1, false);

        count_left = count_left.saturating_sub(1);
        let demo_done = count_left == 0 && offset + 1 >= demo.data.len();

        Some((offset, count_left, current_byte, demo_done))
    }

    fn step_demo_playback(
        &mut self,
        ctx: &mut SimCtx<'_>,
        demo_idx: usize,
        offset: usize,
        count_left: u16,
        current_byte: u8,
        _phase: u8,
        demo_done: bool,
        cycle_step: u8,
        cheat_end: bool,
    ) {
        let advance_frame = if self.state.play_first_frame {
            self.state.play_first_frame = false;
            self.state.play_tic_acc = 1;
            self.state.tics = DEMOTICS;
            self.state.lasttimecount = DEMOTICS;
            true
        } else if self.state.play_tic_acc >= DEMOTICS {
            if demo_done {
                advance_attract_cycle(ctx, &mut self.state, cycle_step);
                return;
            }
            self.state.play_tic_acc = 1;
            self.state.tics = DEMOTICS;
            self.state.lasttimecount = self.state.lasttimecount.wrapping_add(DEMOTICS);
            true
        } else {
            self.state.play_tic_acc += 1;
            false
        };

        if !advance_frame {
            self.play_input_latch.cheat_end |= cheat_end;
            let phase = self.state.play_tic_acc as u8;
            self.state.mode = GameMode::DemoPlayback {
                demo_idx,
                offset,
                count_left,
                current_byte,
                phase,
                demo_done,
                cycle_step,
            };
            if demo_done && self.state.play_tic_acc >= DEMOTICS {
                advance_attract_cycle(ctx, &mut self.state, cycle_step);
            }
            return;
        }

        let Some((next_off, next_cl, next_byte, next_done)) =
            self.decode_demo_frame(ctx, demo_idx, offset, count_left, current_byte)
        else {
            advance_attract_cycle(ctx, &mut self.state, cycle_step);
            return;
        };

        self.state.mode = GameMode::DemoPlayback {
            demo_idx,
            offset: next_off,
            count_left: next_cl,
            current_byte: next_byte,
            phase: 1,
            demo_done: next_done,
            cycle_step,
        };
        let eff_end = cheat_end || std::mem::take(&mut self.play_input_latch.cheat_end);
        let loop_input = InputState {
            cheat_end: eff_end,
            ..Default::default()
        };
        self.step_play_loop_inner(ctx, &loop_input);
        self.last_step_ran_play_loop = true;

        if !matches!(self.state.mode, GameMode::NpcDialog { .. }) && self.state.playstate != 0 {
            advance_attract_cycle(ctx, &mut self.state, cycle_step);
        }
    }

    pub(crate) fn step_high_scores(&mut self, ctx: &mut SimCtx<'_>, input: &InputState, prev: &InputState) {
        let GameMode::HighScores {
            entering_slot,
            mut cursor_blink,
            timer,
            cycle_step,
            demo_offset,
            count_left,
            current_byte,
            phase: _phase,
            demo_done,
            edit_cursor,
            edit_original,
        } = self.state.mode.clone()
        else {
            return;
        };
        cursor_blink = cursor_blink.wrapping_add(self.state.tics.max(1) as u16);

        if let Some(slot) = entering_slot {
            if slot >= self.state.high_scores.len() {
                self.state.demo_two_button_hold = 0;
                self.state.play_first_frame = true;
                self.state.play_tic_acc = 0;
                self.state.lasttimecount = DEMOTICS;
                self.state.tics = DEMOTICS;
                self.state.rnd_index = 0;
                self.state.mode = GameMode::HighScores {
                    entering_slot: None,
                    cursor_blink,
                    timer: 0,
                    cycle_step,
                    demo_offset: 0,
                    count_left: 0,
                    current_byte: 0,
                    phase: 0,
                    demo_done: false,
                    edit_cursor: None,
                    edit_original: String::new(),
                };
                return;
            }
            let mut cur = edit_cursor
                .unwrap_or(self.state.high_scores[slot].name.len())
                .min(self.state.high_scores[slot].name.len());
            if step_line_input(
                &mut self.state.high_scores[slot].name,
                &mut cur,
                input,
                prev,
                ctx.assets.ega.fonts.first(),
                0x39,
                0x70,
            ) {
                cursor_blink = 0;
            }
            if input.enter && !prev.enter {
                self.state.demo_two_button_hold = 0;
                self.state.play_first_frame = true;
                self.state.play_tic_acc = 0;
                self.state.lasttimecount = DEMOTICS;
                self.state.tics = DEMOTICS;
                self.state.rnd_index = 0;
                self.state.mode = GameMode::HighScores {
                    entering_slot: None,
                    cursor_blink,
                    timer: 0,
                    cycle_step,
                    demo_offset: 0,
                    count_left: 0,
                    current_byte: 0,
                    phase: 0,
                    demo_done: false,
                    edit_cursor: None,
                    edit_original: String::new(),
                };
            } else if input.escape && !prev.escape {
                self.state.high_scores[slot].name = edit_original;
                self.state.demo_two_button_hold = 0;
                self.state.play_first_frame = true;
                self.state.play_tic_acc = 0;
                self.state.lasttimecount = DEMOTICS;
                self.state.tics = DEMOTICS;
                self.state.rnd_index = 0;
                self.state.mode = GameMode::HighScores {
                    entering_slot: None,
                    cursor_blink,
                    timer: 0,
                    cycle_step,
                    demo_offset: 0,
                    count_left: 0,
                    current_byte: 0,
                    phase: 0,
                    demo_done: false,
                    edit_cursor: None,
                    edit_original: String::new(),
                };
            } else {
                self.state.demo_two_button_hold = 0;
                self.state.mode = GameMode::HighScores {
                    entering_slot: Some(slot),
                    cursor_blink,
                    timer,
                    cycle_step,
                    demo_offset,
                    count_left,
                    current_byte,
                    phase: _phase,
                    demo_done,
                    edit_cursor: Some(cur),
                    edit_original,
                };
            }
            return;
        }

        if input.help && !prev.help {
            start_help_viewer(
                ctx,
                &mut self.state,
                None,
                false,
                false,
                cycle_step.or(Some(4)),
                false,
            );
            return;
        }
        let attract_exit = (input.any_key
            || (input.start_confirm && !prev.start_confirm)
            || (input.jump && !prev.jump)
            || (input.fire && !prev.fire)
            || (input.escape && !prev.escape))
            && !input.cheat_end;
        if attract_exit {
            start_control_panel(
                ctx,
                &mut self.state,
                false,
                ControlReturn::Attract {
                    cycle_step: cycle_step.unwrap_or(4),
                },
                (
                    self.panel_sound_choice,
                    self.panel_music_choice,
                    self.panel_two_button_firing,
                    self.panel_fix_jerky,
                    self.panel_svga_compat,
                ),
            );
            return;
        }

        let advance_frame = if self.state.play_first_frame {
            self.state.play_first_frame = false;
            self.state.play_tic_acc = 1;
            self.state.tics = DEMOTICS;
            self.state.lasttimecount = DEMOTICS;
            true
        } else if self.state.play_tic_acc >= DEMOTICS {
            if demo_done {
                if let Some(cs) = cycle_step {
                    advance_attract_cycle(ctx, &mut self.state, cs);
                } else {
                    start_title_screen(ctx, &mut self.state, 4);
                }
                return;
            }
            self.state.play_tic_acc = 1;
            self.state.tics = DEMOTICS;
            self.state.lasttimecount = self.state.lasttimecount.wrapping_add(DEMOTICS);
            true
        } else {
            self.state.play_tic_acc += 1;
            false
        };

        if !advance_frame {
            self.play_input_latch.cheat_end |= input.cheat_end;
            let phase = self.state.play_tic_acc as u8;
            self.state.mode = GameMode::HighScores {
                entering_slot: None,
                cursor_blink,
                timer,
                cycle_step,
                demo_offset,
                count_left,
                current_byte,
                phase,
                demo_done,
                edit_cursor: None,
                edit_original: String::new(),
            };
            if demo_done && self.state.play_tic_acc >= DEMOTICS {
                if let Some(cs) = cycle_step {
                    advance_attract_cycle(ctx, &mut self.state, cs);
                } else {
                    start_title_screen(ctx, &mut self.state, 4);
                }
            }
            return;
        }

        let Some((next_off, next_cl, next_byte, next_done)) =
            self.decode_demo_frame(ctx, 4, demo_offset, count_left, current_byte)
        else {
            if let Some(cs) = cycle_step {
                advance_attract_cycle(ctx, &mut self.state, cs);
            } else {
                start_title_screen(ctx, &mut self.state, 4);
            }
            return;
        };

        self.state.mode = GameMode::HighScores {
            entering_slot: None,
            cursor_blink,
            timer,
            cycle_step,
            demo_offset: next_off,
            count_left: next_cl,
            current_byte: next_byte,
            phase: 1,
            demo_done: next_done,
            edit_cursor: None,
            edit_original: String::new(),
        };
        let eff_end = input.cheat_end || std::mem::take(&mut self.play_input_latch.cheat_end);
        let loop_input = InputState {
            cheat_end: eff_end,
            ..Default::default()
        };
        self.step_play_loop_inner(ctx, &loop_input);
        self.last_step_ran_play_loop = true;
        // Keep the high-score board origin aligned to tile (2, 2) even during demo playback
        if self.state.origin_x != self.state.scroll_min_x
            || self.state.origin_y != self.state.scroll_min_y
        {
            self.state.origin_x = self.state.scroll_min_x;
            self.state.origin_y = self.state.scroll_min_y;
            crate::tile_anim::sync_anim_viewport(ctx.assets, &mut self.state);
        }

        if self.state.playstate != 0 {
            if let Some(cs) = cycle_step {
                advance_attract_cycle(ctx, &mut self.state, cs);
            } else {
                start_title_screen(ctx, &mut self.state, 4);
            }
        }
    }

    pub(crate) fn step_control_panel(&mut self, ctx: &mut SimCtx<'_>, input: &InputState, prev: &InputState) {
        let GameMode::ControlPanel {
            mut stack,
            ingame,
            mut dirty,
            return_to,
            mut dialog,
            mut editing_slot,
            mut edit_cursor,
            mut flash_tick,
            mut sound_choice,
            mut music_choice,
            mut two_button_firing,
            mut fix_jerky,
            mut svga_compat,
        } = self.state.mode.clone()
        else {
            return;
        };
        if stack.is_empty() {
            stack.push((ControlCard::Main, 0));
        }
        flash_tick = flash_tick.wrapping_add(self.state.tics.max(1) as u16);

        let sync_option_prefs = |sim: &mut KeenSim, tbf: bool, fj: bool, sv: bool| {
            sim.panel_two_button_firing = tbf;
            if !tbf {
                sim.state.demo_two_button_hold = 0;
            }
            sim.panel_fix_jerky = fj;
            sim.panel_svga_compat = sv;
        };
        let apply_exit_audio = |sim: &mut KeenSim, ctx: &mut SimCtx<'_>, sc: u8, mc: u8| {
            if sc != sim.panel_sound_choice {
                sim.panel_sound_choice = sc;
                sim.state.sfx_device = sc;
                ctx.sounds.push(SoundEvent::SetSfxDevice(sc));
            }
            if mc != sim.panel_music_choice {
                sim.panel_music_choice = mc;
                ctx.sounds.push(SoundEvent::SetMusicEnabled(mc != 0));
            }
        };

        // 1. Editing save-slot name
        if let Some((slot_idx, mut buf)) = editing_slot {
            let mut cur = edit_cursor.unwrap_or(buf.len()).min(buf.len());
            let panel_font = ctx.assets.ega.fonts.get(1).or_else(|| ctx.assets.ega.fonts.first());
            step_line_input(
                &mut buf,
                &mut cur,
                input,
                prev,
                panel_font,
                32,
                (PADDLE_PANEL_EX - PADDLE_PANEL_SX - 22) as u16,
            );
            if input.escape && !prev.escape {
                editing_slot = None;
                edit_cursor = None;
            } else if input.enter && !prev.enter {
                let name = if buf.is_empty() {
                    "Untitled".to_string()
                } else {
                    buf
                };
                // Save snapshot temporarily restored to return_to mode so loading returns straight to game!
                let saved_mode = std::mem::replace(
                    &mut self.state.mode,
                    match return_to {
                        ControlReturn::WorldMap => GameMode::WorldMap,
                        ControlReturn::PlayingLevel => GameMode::PlayingLevel,
                        ControlReturn::Attract { cycle_step } => GameMode::TitleScreen {
                            timer: 420,
                            cycle_step,
                            wait_for_key: false,
                        },
                    },
                );
                let json_res = self.save_state_json();
                self.state.mode = saved_mode;
                match json_res {
                    Ok(json) => {
                        if let Some(slot_ref) = self.save_slots.get_mut(slot_idx) {
                            *slot_ref = Some((name, json));
                        }
                        dirty = false;
                        editing_slot = None;
                        edit_cursor = None;
                    }
                    Err(_) => {
                        editing_slot = None;
                        edit_cursor = None;
                        dialog = Some(ControlDialog::Info {
                            line1: "Error saving game".to_string(),
                            line2: "Press any key".to_string(),
                        });
                    }
                }
            } else {
                editing_slot = Some((slot_idx, buf));
                edit_cursor = Some(cur);
            }
            self.state.mode = GameMode::ControlPanel {
                stack,
                ingame,
                dirty,
                return_to,
                dialog,
                editing_slot,
                edit_cursor,
                flash_tick,
                sound_choice,
                music_choice,
                two_button_firing,
                fix_jerky,
                svga_compat,
            };
            return;
        }

        // 2. Modal dialog active (Confirm or Info)
        if let Some(dlg) = dialog.take() {
            match dlg {
                ControlDialog::Confirm {
                    line1,
                    line2,
                    line3,
                    action,
                } => {
                    let yes = input.typed_char.map(|c| c.to_ascii_lowercase()) == Some('y');
                    let cancel = input.escape && !prev.escape;
                    let other_key = input.any_key && !yes && !cancel;
                    if yes {
                        match action {
                            ControlAction::NewEasy => {
                                apply_exit_audio(self, ctx, sound_choice, music_choice);
                                self.rewind.clear();
                                start_new_game(ctx.assets, &mut self.state, Difficulty::Easy, 0);
                                ctx.set_music(song_for_map(0));
                                return;
                            }
                            ControlAction::NewNormal => {
                                apply_exit_audio(self, ctx, sound_choice, music_choice);
                                self.rewind.clear();
                                start_new_game(ctx.assets, &mut self.state, Difficulty::Normal, 0);
                                ctx.set_music(song_for_map(0));
                                return;
                            }
                            ControlAction::NewHard => {
                                apply_exit_audio(self, ctx, sound_choice, music_choice);
                                self.rewind.clear();
                                start_new_game(ctx.assets, &mut self.state, Difficulty::Hard, 0);
                                ctx.set_music(song_for_map(0));
                                return;
                            }
                            ControlAction::LoadSlot(slot) => {
                                if let Some((_, json)) =
                                    self.save_slots.get(slot).and_then(|s| s.clone())
                                {
                                    apply_exit_audio(self, ctx, sound_choice, music_choice);
                                    if self.load_state_json(ctx.assets, &json).is_ok() {
                                        start_fade_in(&mut self.state);
                                        if let Some(crate::types::SoundEvent::SetMusic(s)) =
                                            self.sound_queue.pop()
                                        {
                                            ctx.set_music(s);
                                        }
                                        return;
                                    }
                                }
                            }
                            ControlAction::EndGame => {
                                apply_exit_audio(self, ctx, sound_choice, music_choice);
                                self.rewind.clear();
                                start_high_scores(ctx, &mut self.state, None, None);
                                return;
                            }
                            ControlAction::Quit => {
                                apply_exit_audio(self, ctx, sound_choice, music_choice);
                                start_terminator_intro(ctx, &mut self.state, 0);
                                return;
                            }
                        }
                    } else if cancel || other_key {
                        // Dialog dismissed back to panel
                    } else {
                        dialog = Some(ControlDialog::Confirm {
                            line1,
                            line2,
                            line3,
                            action,
                        });
                    }
                }
                ControlDialog::Info { line1, line2 } => {
                    let dismiss = input.any_key
                        || (input.start_confirm && !prev.start_confirm)
                        || (input.escape && !prev.escape)
                        || (input.jump && !prev.jump)
                        || (input.fire && !prev.fire);
                    if !dismiss {
                        dialog = Some(ControlDialog::Info { line1, line2 });
                    }
                }
            }
            self.state.mode = GameMode::ControlPanel {
                stack,
                ingame,
                dirty,
                return_to,
                dialog,
                editing_slot: None,
                edit_cursor: None,
                flash_tick,
                sound_choice,
                music_choice,
                two_button_firing,
                fix_jerky,
                svga_compat,
            };
            return;
        }

        // 3. F1 Help
        if input.help && !prev.help {
            let panel_mode = GameMode::ControlPanel {
                stack,
                ingame,
                dirty,
                return_to,
                dialog: None,
                editing_slot: None,
                edit_cursor: None,
                flash_tick,
                sound_choice,
                music_choice,
                two_button_firing,
                fix_jerky,
                svga_compat,
            };
            self.control_panel_snapshot = Some(panel_mode);
            let rtw = matches!(return_to, ControlReturn::WorldMap);
            let attract_cycle = match return_to {
                ControlReturn::Attract { cycle_step } => Some(cycle_step),
                _ => None,
            };
            start_help_viewer(ctx, &mut self.state, None, false, rtw, attract_cycle, true);
            return;
        }

        let slot_names: [Option<String>; 6] =
            std::array::from_fn(|i| self.save_slots[i].as_ref().map(|(n, _)| n.clone()));
        let &(card, mut cursor) = stack.last().unwrap();
        let meta = card_meta(
            card,
            ingame,
            &slot_names,
            sound_choice,
            music_choice,
            ctx.display.show_scorebox,
            two_button_firing,
            fix_jerky,
            svga_compat,
        );
        let item_count = meta.items.len().max(1);
        if cursor >= item_count {
            cursor = 0;
        }

        let activate = (input.enter && !prev.enter)
            || (input.jump && !prev.jump)
            || (input.pogo && !prev.pogo);

        if input.up && !prev.up {
            if cursor > 0 {
                cursor -= 1;
            }
            stack.last_mut().unwrap().1 = cursor;
            self.state.panel_card_cursors[card.index()] = cursor;
        } else if input.down && !prev.down {
            if cursor + 1 < meta.items.len() {
                cursor += 1;
            }
            stack.last_mut().unwrap().1 = cursor;
            self.state.panel_card_cursors[card.index()] = cursor;
        } else if input.escape && !prev.escape {
            if stack.len() > 1 {
                stack.pop();
            } else {
                dialog = Some(ControlDialog::Confirm {
                    line1: "REALLY QUIT?".to_string(),
                    line2: "PRESS Y TO QUIT".to_string(),
                    line3: "ESC TO BACK OUT".to_string(),
                    action: ControlAction::Quit,
                });
            }
        } else if activate {
            if let Some(item) = meta.items.get(cursor) {
                if item.disabled {
                    ctx.play_sfx(0x0E);
                } else {
                    match &item.kind {
                        PanelItemKind::Folder(sub) => {
                            let default_cursor = self.state.panel_card_cursors[sub.index()];
                            stack.push((*sub, default_cursor));
                        }
                        PanelItemKind::ReturnToGame => {
                            sync_option_prefs(self, two_button_firing, fix_jerky, svga_compat);
                            apply_exit_audio(self, ctx, sound_choice, music_choice);
                            match return_to {
                                ControlReturn::WorldMap => {
                                    self.state.mode = GameMode::WorldMap;
                                }
                                ControlReturn::PlayingLevel => {
                                    self.state.mode = GameMode::PlayingLevel;
                                }
                                ControlReturn::Attract { cycle_step } => {
                                    advance_attract_cycle(ctx, &mut self.state, cycle_step);
                                }
                            }
                            return;
                        }
                        PanelItemKind::EndGame => {
                            if ingame && dirty {
                                dialog = Some(ControlDialog::Confirm {
                                    line1: "REALLY END CURRENT GAME?".to_string(),
                                    line2: "PRESS Y TO END IT".to_string(),
                                    line3: "ESC TO BACK OUT".to_string(),
                                    action: ControlAction::EndGame,
                                });
                            } else {
                                apply_exit_audio(self, ctx, sound_choice, music_choice);
                                start_terminator_intro(ctx, &mut self.state, 0);
                                return;
                            }
                        }
                        PanelItemKind::PaddleWar => {
                            let panel_mode = GameMode::ControlPanel {
                                stack,
                                ingame,
                                dirty,
                                return_to,
                                dialog: None,
                                editing_slot: None,
                                edit_cursor: None,
                                flash_tick,
                                sound_choice,
                                music_choice,
                                two_button_firing,
                                fix_jerky,
                                svga_compat,
                            };
                            self.control_panel_snapshot = Some(panel_mode);
                            let rtw = matches!(return_to, ControlReturn::WorldMap);
                            start_paddle_war(&mut self.state, rtw, true);
                            return;
                        }
                        PanelItemKind::Quit => {
                            dialog = Some(ControlDialog::Confirm {
                                line1: "REALLY QUIT?".to_string(),
                                line2: "PRESS Y TO QUIT".to_string(),
                                line3: "ESC TO BACK OUT".to_string(),
                                action: ControlAction::Quit,
                            });
                        }
                        PanelItemKind::NewDifficulty(diff) => {
                            let act = match diff {
                                Difficulty::Easy => ControlAction::NewEasy,
                                Difficulty::Normal => ControlAction::NewNormal,
                                Difficulty::Hard => ControlAction::NewHard,
                            };
                            if ingame && dirty {
                                dialog = Some(ControlDialog::Confirm {
                                    line1: "YOU'RE IN A GAME".to_string(),
                                    line2: "PRESS Y FOR NEW GAME".to_string(),
                                    line3: "ESC TO BACK OUT".to_string(),
                                    action: act,
                                });
                            } else {
                                apply_exit_audio(self, ctx, sound_choice, music_choice);
                                self.rewind.clear();
                                start_new_game(ctx.assets, &mut self.state, *diff, 0);
                                ctx.set_music(song_for_map(0));
                                return;
                            }
                        }
                        PanelItemKind::LoadSlot(slot) => {
                            if ingame && dirty {
                                dialog = Some(ControlDialog::Confirm {
                                    line1: "YOU'RE IN A GAME".to_string(),
                                    line2: "PRESS Y TO LOAD GAME".to_string(),
                                    line3: "ESC TO BACK OUT".to_string(),
                                    action: ControlAction::LoadSlot(*slot),
                                });
                            } else if let Some((_, json)) =
                                self.save_slots.get(*slot).and_then(|s| s.clone())
                            {
                                apply_exit_audio(self, ctx, sound_choice, music_choice);
                                if self.load_state_json(ctx.assets, &json).is_ok() {
                                    start_fade_in(&mut self.state);
                                    if let Some(SoundEvent::SetMusic(s)) = self.sound_queue.pop() {
                                        ctx.set_music(s);
                                    }
                                    return;
                                }
                            }
                        }
                        PanelItemKind::SaveSlot(slot) => {
                            let existing =
                                slot_names.get(*slot).and_then(|s| s.clone()).unwrap_or_default();
                            edit_cursor = Some(existing.len());
                            editing_slot = Some((*slot, existing));
                        }
                        PanelItemKind::SoundRadio(dev) => {
                            sound_choice = *dev;
                        }
                        PanelItemKind::MusicRadio(mode) => {
                            music_choice = *mode;
                        }
                        PanelItemKind::ToggleOption(opt) => match opt {
                            0 => {
                                ctx.display.show_scorebox = !ctx.display.show_scorebox;
                                dialog = Some(ControlDialog::Info {
                                    line1: if ctx.display.show_scorebox {
                                        "Score box now on".to_string()
                                    } else {
                                        "Score box now off".to_string()
                                    },
                                    line2: "Press any key".to_string(),
                                });
                            }
                            1 => {
                                two_button_firing = !two_button_firing;
                                dialog = Some(ControlDialog::Info {
                                    line1: if two_button_firing {
                                        "Two-button firing now on".to_string()
                                    } else {
                                        "Two-button firing now off".to_string()
                                    },
                                    line2: "Press any key".to_string(),
                                });
                            }
                            2 => {
                                fix_jerky = !fix_jerky;
                                dialog = Some(ControlDialog::Info {
                                    line1: if fix_jerky {
                                        "Jerky motion fix enabled".to_string()
                                    } else {
                                        "Jerky motion fix disabled".to_string()
                                    },
                                    line2: "Press any key".to_string(),
                                });
                            }
                            _ => {
                                svga_compat = !svga_compat;
                                dialog = Some(ControlDialog::Info {
                                    line1: if svga_compat {
                                        "SVGA compatibility now on".to_string()
                                    } else {
                                        "SVGA compatibility now off".to_string()
                                    },
                                    line2: "Press any key".to_string(),
                                });
                            }
                        },
                        PanelItemKind::KeyDisplay => {
                            dialog = Some(ControlDialog::Info {
                                line1: "Change controls in Settings".to_string(),
                                line2: "Press any key".to_string(),
                            });
                        }
                    }
                }
            }
        } else if let Some(ch) = input.typed_char {
            if let Some(new_idx) = control_hotkey_match(&meta, ch) {
                stack.last_mut().unwrap().1 = new_idx;
                self.state.panel_card_cursors[card.index()] = new_idx;
            }
        }

        sync_option_prefs(self, two_button_firing, fix_jerky, svga_compat);
        self.state.mode = GameMode::ControlPanel {
            stack,
            ingame,
            dirty,
            return_to,
            dialog,
            editing_slot,
            edit_cursor,
            flash_tick,
            sound_choice,
            music_choice,
            two_button_firing,
            fix_jerky,
            svga_compat,
        };
    }

    /// Latch rising directional/action edges that arrive while waiting between PlayLoop ticks.
    fn latch_live_play_edges(&mut self, input: &InputState, prev: &InputState) {
        self.play_input_latch.left |= input.left && !prev.left;
        self.play_input_latch.right |= input.right && !prev.right;
        self.play_input_latch.up |= input.up && !prev.up;
        self.play_input_latch.down |= input.down && !prev.down;
        self.play_input_latch.jump |= input.jump && !prev.jump;
        self.play_input_latch.pogo |= input.pogo && !prev.pogo;
        self.play_input_latch.fire |= input.fire && !prev.fire;
        self.play_input_latch.cheat_end |= input.cheat_end;
        self.play_input_latch.debug_e |= input.debug_e && !prev.debug_e;
        self.play_input_latch.debug_g |= input.debug_g && !prev.debug_g;
        self.play_input_latch.debug_i |= input.debug_i && !prev.debug_i;
        self.play_input_latch.debug_j |= input.debug_j && !prev.debug_j;
        self.play_input_latch.debug_n |= input.debug_n && !prev.debug_n;
        self.play_input_latch.debug_s |= input.debug_s && !prev.debug_s;
        self.play_input_latch.debug_w |= input.debug_w && !prev.debug_w;
        self.play_input_latch.debug_z |= input.debug_z && !prev.debug_z;
    }

    fn merge_live_play_latch(dst: &mut InputState, latch: &InputState) {
        dst.left |= latch.left;
        dst.right |= latch.right;
        dst.up |= latch.up;
        dst.down |= latch.down;
        dst.jump |= latch.jump;
        dst.pogo |= latch.pogo;
        dst.fire |= latch.fire;
        dst.cheat_end |= latch.cheat_end;
        dst.debug_e |= latch.debug_e;
        dst.debug_g |= latch.debug_g;
        dst.debug_i |= latch.debug_i;
        dst.debug_j |= latch.debug_j;
        dst.debug_n |= latch.debug_n;
        dst.debug_s |= latch.debug_s;
        dst.debug_w |= latch.debug_w;
        dst.debug_z |= latch.debug_z;
    }

    /// Port of `K4_MOD04.C:Func9089` (`PollControls`) + `ID_IN.C:916-924`.
    fn poll_controls_live(&mut self, input: &InputState) {
        let xaxis = if input.left {
            -1
        } else if input.right {
            1
        } else {
            0
        };
        let yaxis = if input.up {
            -1
        } else if input.down {
            1
        } else {
            0
        };
        self.apply_two_button_controls(xaxis, yaxis, input.jump, input.pogo, input.fire);
    }

    pub(crate) fn apply_two_button_controls(
        &mut self,
        xaxis: i16,
        yaxis: i16,
        b0: bool,
        b1: bool,
        direct_fire: bool,
    ) {
        self.state.ctrl.xaxis = xaxis;
        self.state.ctrl.yaxis = yaxis;
        self.state.ctrl.dir = match (xaxis, yaxis) {
            (0, -1) => 0,
            (1, -1) => 1,
            (1, 0) => 2,
            (1, 1) => 3,
            (0, 1) => 4,
            (-1, 1) => 5,
            (-1, 0) => 6,
            (-1, -1) => 7,
            _ => 8,
        };
        if yaxis != -1 {
            self.state.switch_used_hold = false;
        }
        if self.panel_two_button_firing || self.state.is_demo {
            if b0 && b1 {
                self.state.ctrl.button2_fire = true;
                self.state.ctrl.button0_jump = false;
                self.state.ctrl.button1_pogo = false;
                self.state.ctrl.jump_held = false;
                self.state.ctrl.pogo_held = false;
                return;
            }
            self.state.ctrl.button2_fire = false;
            self.state.ctrl.fire_held = false;
            self.state.ctrl.button0_jump = b0;
            if !b0 {
                self.state.ctrl.jump_held = false;
            }
            if b1 {
                if self.state.demo_two_button_hold <= 8 {
                    self.state.demo_two_button_hold += self.state.tics;
                } else {
                    self.state.ctrl.button1_pogo = true;
                }
            } else {
                self.state.ctrl.button1_pogo = self.state.demo_two_button_hold != 0;
                if !self.state.ctrl.button1_pogo {
                    self.state.ctrl.pogo_held = false;
                }
                self.state.demo_two_button_hold = 0;
            }
        } else {
            self.state.ctrl.button0_jump = b0;
            self.state.ctrl.button1_pogo = b1;
            self.state.ctrl.button2_fire = direct_fire;
            if !b0 {
                self.state.ctrl.jump_held = false;
            }
            if !b1 {
                self.state.ctrl.pogo_held = false;
            }
            if !direct_fire {
                self.state.ctrl.fire_held = false;
            }
        }
    }

    /// Faithful port of `K4_MOD04.C:Func9308` (`PlayLoop`) 3-pass actor/collision/react loop.
    #[cfg(test)]
    pub(crate) fn step_play_loop(&mut self, ctx: &mut SimCtx<'_>) {
        let input = InputState::default();
        self.step_play_loop_inner(ctx, &input);
    }

    pub(crate) fn step_play_loop_inner(&mut self, ctx: &mut SimCtx<'_>, input: &InputState) {
        let ox_tile = self.state.origin_x >> 8;
        let oy_tile = self.state.origin_y >> 8;
        let vis_right = ox_tile + 20;
        let vis_bottom = oy_tile + 13;
        let act_min_x = (ox_tile - 4).max(0);
        let act_max_x = (vis_right + 4).max(0);
        let act_min_y = (oy_tile - 4).max(0);
        let act_max_y = (vis_bottom + 4).max(0);

        if self.cheats.no_clip && !self.state.objs.is_empty() {
            self.state.objs[0].clipping = 0;
        }

        // Pass 1: Activate on-screen actors, cull/sleep off-screen, run state machine + physics
        let mut cur = Some(0usize);
        let mut guard = 0usize;
        while let Some(idx) = cur {
            if idx >= self.state.objs.len() || guard >= MAX_ACTORS * 2 {
                break;
            }
            guard += 1;
            if self.state.objs[idx].used {
                if self.state.objs[idx].active == ACTIVE_NO {
                    let ob = &self.state.objs[idx];
                    if ob.tileright >= ox_tile - 1
                        && ob.tileleft <= vis_right + 1
                        && ob.tiletop <= vis_bottom + 1
                        && ob.tilebottom >= oy_tile - 1
                    {
                        let ob = &mut self.state.objs[idx];
                        ob.needtoredraw = 1;
                        ob.active = ACTIVE_YES;
                    }
                }
                if self.state.objs[idx].active != ACTIVE_NO {
                    let on_active_box = {
                        let ob = &self.state.objs[idx];
                        ob.tileright >= act_min_x
                            && ob.tileleft <= act_max_x
                            && ob.tiletop <= act_max_y
                            && ob.tilebottom >= act_min_y
                    };
                    if !on_active_box {
                        let active = self.state.objs[idx].active;
                        if active == ACTIVE_REMOVABLE {
                            let next = self.state.objs[idx].next;
                            remove_obj(&mut self.state, idx);
                            cur = next;
                            continue;
                        }
                        if active != ACTIVE_ALWAYS && idx != 0 {
                            let rnd = next_rnd(ctx.assets, &mut self.state.rnd_index);
                            if rnd < self.state.tics * 2
                                || self.state.is_screen_faded()
                                || self.state.loaded_game
                            {
                                let ob = &mut self.state.objs[idx];
                                ob.placed_sprite = None;
                                ob.sprite_order = 0;
                                if ob.obclass == CLASS_STUNNED {
                                    ob.extra_sprite = None;
                                }
                                ob.active = ACTIVE_NO;
                                cur = ob.next;
                                continue;
                            }
                        }
                    }
                    do_actor(ctx, &mut self.state, idx);
                    if self.state.fatal_error.is_some() {
                        return;
                    }
                }
            }
            cur = self.state.objs[idx].next;
        }

        // Pass 2: Riding platform follow + pairwise AABB contact handlers
        if self.state.riding_obj.is_some() {
            move_with_platform(ctx, &mut self.state, 0);
            if self.state.fatal_error.is_some() {
                return;
            }
        }
        let mut cur_i = Some(0usize);
        let mut guard_i = 0usize;
        while let Some(i) = cur_i {
            if i >= self.state.objs.len() || guard_i >= MAX_ACTORS * 2 {
                break;
            }
            guard_i += 1;
            if self.state.objs[i].active != ACTIVE_NO {
                let mut cur_j = self.state.objs[i].next;
                let mut guard_j = 0usize;
                while let Some(j) = cur_j {
                    if j >= self.state.objs.len() || guard_j >= MAX_ACTORS * 2 {
                        break;
                    }
                    guard_j += 1;
                    if self.state.objs[j].active != ACTIVE_NO {
                        let overlaps = {
                            let a = &self.state.objs[i];
                            let b = &self.state.objs[j];
                            a.right > b.left && a.left < b.right && a.top < b.bottom && a.bottom > b.top
                        };
                        if overlaps {
                            let ca = ctx
                                .assets
                                .exe
                                .state(self.state.objs[i].state)
                                .map(|s| s.contact_addr)
                                .unwrap_or(0);
                            if ca != 0 {
                                dispatch_contact(ctx, &mut self.state, i, j, ca);
                                if self.state.fatal_error.is_some() {
                                    return;
                                }
                            }
                            let cb = ctx
                                .assets
                                .exe
                                .state(self.state.objs[j].state)
                                .map(|s| s.contact_addr)
                                .unwrap_or(0);
                            if cb != 0 {
                                dispatch_contact(ctx, &mut self.state, j, i, cb);
                                if self.state.fatal_error.is_some() {
                                    return;
                                }
                            }
                            if self.state.objs[i].obclass == 0 {
                                break;
                            }
                        }
                    }
                    cur_j = self.state.objs[j].next;
                }
            }
            cur_i = self.state.objs[i].next;
        }

        // Pass 3: Tile hazards/pickups + bottom-of-map check + react handlers
        if self.state.current_map != WORLD_MAP_INDEX {
            check_in_tiles(ctx, &mut self.state, 0);
        } else {
            check_map_water(ctx, &mut self.state, 0);
        }
        if self.state.fatal_error.is_some() {
            return;
        }

        let mh = self.state.map_height as i32;
        let mut cur = Some(0usize);
        let mut guard = 0usize;
        while let Some(i) = cur {
            if i >= self.state.objs.len() || guard >= MAX_ACTORS * 2 {
                break;
            }
            guard += 1;
            if self.state.objs[i].used && self.state.objs[i].active != ACTIVE_NO {
                if self.state.objs[i].tilebottom >= mh - 1 {
                    if i == 0 {
                        self.state.playstate = 1;
                    } else {
                        let next = self.state.objs[i].next;
                        remove_obj(&mut self.state, i);
                        cur = next;
                        continue;
                    }
                    cur = self.state.objs[i].next;
                    continue;
                }
                if self.state.objs[i].needtoredraw != 0 {
                    let ra = ctx
                        .assets
                        .exe
                        .state(self.state.objs[i].state)
                        .map(|s| s.react_addr)
                        .unwrap_or(0);
                    if ra != 0 {
                        self.state.objs[i].needtoredraw = 0;
                        dispatch_react(ctx, &mut self.state, i, ra);
                        if self.state.fatal_error.is_some() {
                            return;
                        }
                        if self.state.objs[i].used && self.state.objs[i].active != ACTIVE_NO {
                            let is_berkeloid_body = matches!(ra, 0x11307 | 0x11362);
                            if self.state.objs[i].shapenum > 0 {
                                let eff_prio = if is_berkeloid_body {
                                    0
                                } else {
                                    self.state.objs[i].priority
                                };
                                let y_extra = if is_berkeloid_body {
                                    self.state.objs[i].temp1
                                } else {
                                    0
                                };
                                let was_placed_same_prio = self.state.objs[i]
                                    .placed_sprite
                                    .map(|ps| ps.priority == eff_prio)
                                    .unwrap_or(false);
                                if !was_placed_same_prio {
                                    self.state.sprite_order_seq =
                                        self.state.sprite_order_seq.wrapping_add(1);
                                    self.state.objs[i].sprite_order = self.state.sprite_order_seq;
                                }
                                let ob = &mut self.state.objs[i];
                                ob.placed_sprite = Some(crate::obj::ExtraSprite {
                                    x: ob.x,
                                    y: ob.y + y_extra,
                                    shapenum: ob.shapenum,
                                    priority: eff_prio,
                                });
                            } else {
                                let ob = &mut self.state.objs[i];
                                ob.placed_sprite = None;
                                ob.sprite_order = 0;
                            }
                        }
                    }
                }
            }
            cur = self.state.objs[i].next;
        }

        // Camera scroll
        if self.state.current_map != WORLD_MAP_INDEX && self.state.current_map != 17 {
            scroll_screen_side(ctx, &mut self.state, 0);
        } else {
            scroll_screen_world(ctx.assets, &mut self.state, 0);
        }
        if self.state.loaded_game {
            self.state.loaded_game = false;
        }
        crate::tile_anim::animate_tiles(ctx.assets, &mut self.state);

        if self.state.invuln_timer > 0 {
            self.state.invuln_timer = (self.state.invuln_timer - self.state.tics).max(0);
        }

        if self.state.slow_motion && !self.state.is_demo {
            self.state.slow_motion_wait = 14;
        }

        let mut open_debug_warp = false;
        if !self.state.is_demo && !self.state.is_screen_faded() && self.state.debug_keys_active {
            let resume_outcome = if self.state.current_map == WORLD_MAP_INDEX {
                DialogOutcome::ResumeWorldMap
            } else {
                DialogOutcome::ResumeLevel
            };
            let info_dialog = |msg: &str| {
                (
                    vec![DialogPage {
                        speaker: DialogSpeaker::None,
                        header: None,
                        body: msg.to_string(),
                        extra_pic: None,
                        wait_tics: 0,
                    }],
                    resume_outcome,
                    None,
                )
            };
            if input.debug_e {
                self.state.playstate = 2;
            } else if input.debug_g {
                ctx.cheats.god_mode = !ctx.cheats.god_mode;
                self.state.pending_dialog = Some(info_dialog(if ctx.cheats.god_mode {
                    "God mode ON"
                } else {
                    "God mode OFF"
                }));
            } else if input.debug_i {
                self.state.gems = [99; 4];
                self.state.ammo = 99;
                self.state.has_wetsuit = true;
                crate::keen::give_points(ctx, &mut self.state, 0xbb8);
                self.state.pending_dialog = Some(info_dialog("Free items!"));
            } else if input.debug_j {
                ctx.cheats.jump_cheat = !ctx.cheats.jump_cheat;
                self.state.pending_dialog = Some(info_dialog(if ctx.cheats.jump_cheat {
                    "Jump cheat ON"
                } else {
                    "Jump cheat OFF"
                }));
            } else if input.debug_n {
                ctx.cheats.no_clip = !ctx.cheats.no_clip;
                if !self.state.objs.is_empty() {
                    self.state.objs[0].clipping = if ctx.cheats.no_clip { 0 } else { 1 };
                }
                self.state.pending_dialog = Some(info_dialog(if ctx.cheats.no_clip {
                    "No clipping ON"
                } else {
                    "No clipping OFF"
                }));
            } else if input.debug_s {
                self.state.slow_motion = !self.state.slow_motion;
                if !self.state.slow_motion {
                    self.state.slow_motion_wait = 0;
                }
                self.state.pending_dialog = Some(info_dialog(if self.state.slow_motion {
                    "Slow motion ON"
                } else {
                    "Slow motion OFF"
                }));
            } else if input.debug_w {
                open_debug_warp = true;
            } else if input.debug_z {
                self.state.lives = 0;
                crate::keen::kill_keen(ctx, &mut self.state);
            }
        }

        // `K4_MOD04.C:1700-1704`: E+N+D runs at the end of PlayLoop (overrides death/exit, works in demos too).
        if input.cheat_end {
            self.state.council_rescued = 7;
            self.state.playstate = 3;
            self.state.pending_dialog = None;
            open_debug_warp = false;
        }

        // Check queued NPC dialog (`Lindsey`, `Janitor`, `Wetsuit`, `Can't Swim`, debug notices)
        if let Some((pages, mut outcome, music)) = self.state.pending_dialog.take() {
            if self.state.is_demo {
                let cycle_step = match self.state.mode {
                    GameMode::DemoPlayback { cycle_step, .. } => cycle_step,
                    GameMode::HighScores {
                        cycle_step: Some(cs),
                        ..
                    } => cs,
                    _ => 0,
                };
                if matches!(
                    outcome,
                    DialogOutcome::CompleteCurrentLevel { .. }
                        | DialogOutcome::TriggerEndingSequence
                        | DialogOutcome::ResumeLevel
                        | DialogOutcome::ResumeWorldMap
                ) {
                    outcome = DialogOutcome::AdvanceAttract { cycle_step };
                }
                self.state.playstate = 0;
            } else if matches!(
                outcome,
                DialogOutcome::CompleteCurrentLevel { .. } | DialogOutcome::TriggerEndingSequence
            ) {
                self.state.playstate = 0;
            }
            if let Some(first) = pages.first() {
                if music.is_some() {
                    ctx.set_music(music);
                }
                let w = first.wait_tics;
                self.state.mode = GameMode::NpcDialog {
                    pages,
                    page_idx: 0,
                    lock_ticks: w,
                    outcome,
                    music,
                };
                return;
            }
        }

        if open_debug_warp {
            self.state.mode = GameMode::DebugWarpPrompt {
                input: String::new(),
                return_to_world: self.state.current_map == WORLD_MAP_INDEX,
            };
            return;
        }

        if self.state.is_demo {
            return;
        }

        // Check PlayLoop exit conditions (`g_7af2`: 1=died, 2=complete, 3=council, 7=foot)
        if self.state.playstate != 0 {
            // Match `K4_MOD04.C:1709 Func91D4()` — stop music upon leaving PlayLoop.
            ctx.set_music(None);
        }
        match self.state.playstate {
            1 => {
                self.state.playstate = 0;
                self.state.gems = [0; 4];
                self.state.lives -= 1;
                if self.state.lives < 0 {
                    self.state.mode = GameMode::GameOver { timer: 0x118 };
                } else {
                    let m = self.state.current_map;
                    start_retry_menu(ctx, &mut self.state, m);
                    if self.state.sfx_tics_left > 0 {
                        self.state.waiting_for_sound = true;
                    }
                }
            }
            2 => {
                self.state.playstate = 0;
                let m = self.state.current_map;
                if m == WORLD_MAP_INDEX {
                    if let Some(target) = self.state.hovered_world_level {
                        if target > 0 && target < ctx.assets.maps.map_count() {
                            load_map(ctx.assets, &mut self.state, target, false, false);
                            reset_fade(&mut self.state);
                            self.state.mode = GameMode::LevelIntro {
                                map_idx: target,
                                timer: 70,
                                anim_step: 0,
                            };
                            ctx.set_music(song_for_map(target));
                        }
                    } else {
                        // `F10+E` on world map reloads world map (`K4_MOD03.C:731-740`).
                        load_map(ctx.assets, &mut self.state, WORLD_MAP_INDEX, false, true);
                        start_fade_in(&mut self.state);
                        self.state.mode = GameMode::WorldMap;
                        ctx.set_music(song_for_map(WORLD_MAP_INDEX));
                    }
                } else {
                    ctx.play_sfx(SFX_LEVEL_COMPLETE);
                    if m < self.state.completed_levels.len() {
                        self.state.completed_levels[m] = true;
                        self.state.just_completed = Some(m);
                    }
                    if self.state.council_rescued >= 8 {
                        start_help_viewer(ctx, &mut self.state, Some(0), true, true, None, false);
                    } else {
                        load_map(ctx.assets, &mut self.state, WORLD_MAP_INDEX, false, true);
                        start_fade_in(&mut self.state);
                        self.state.mode = GameMode::WorldMap;
                        ctx.set_music(song_for_map(WORLD_MAP_INDEX));
                    }
                    self.state.waiting_for_sound = true;
                }
            }
            3 => {
                self.state.playstate = 0;
                let m = self.state.current_map;
                if m != WORLD_MAP_INDEX {
                    ctx.play_sfx(SFX_LEVEL_COMPLETE);
                }
                if m < self.state.completed_levels.len() {
                    self.state.completed_levels[m] = true;
                }
                if m > 0 && m < self.state.completed_levels.len() {
                    self.state.just_completed = Some(m);
                }
                let idx = (self.state.council_rescued as usize).min(7);
                self.state.council_rescued = self.state.council_rescued.saturating_add(1);
                let intro = if m == 17 {
                    ctx.assets.exe.council_underwater.clone()
                } else {
                    ctx.assets.exe.council_normal.clone()
                };
                let reply = ctx.assets.exe.council_replies[idx].clone();
                let outcome = if self.state.council_rescued >= 8 {
                    DialogOutcome::TriggerEndingSequence
                } else {
                    DialogOutcome::CompleteCurrentLevel {
                        rescue_council: true,
                    }
                };
                ctx.set_music(Some(5));
                self.state.mode = GameMode::NpcDialog {
                    pages: vec![
                        DialogPage {
                            speaker: DialogSpeaker::CouncilElder,
                            header: None,
                            body: intro,
                            extra_pic: None,
                            wait_tics: 60,
                        },
                        DialogPage {
                            speaker: DialogSpeaker::KeenNormal,
                            header: None,
                            body: reply.clone(),
                            extra_pic: None,
                            wait_tics: 30,
                        },
                        DialogPage {
                            speaker: DialogSpeaker::KeenThumbsUp,
                            header: None,
                            body: reply,
                            extra_pic: None,
                            wait_tics: 30,
                        },
                    ],
                    page_idx: 0,
                    lock_ticks: 60,
                    outcome,
                    music: Some(5),
                };
            }
            7 => {
                let m = self.state.current_map;
                if m != WORLD_MAP_INDEX {
                    ctx.play_sfx(SFX_LEVEL_COMPLETE);
                }
                if m > 0 && m < self.state.completed_levels.len() {
                    self.state.completed_levels[m] = true;
                    self.state.just_completed = Some(m);
                }
                // Keep `playstate == 7` across `load_map` so `spawn_map_keen` enters Foot flight!
                load_map(ctx.assets, &mut self.state, WORLD_MAP_INDEX, false, true);
                start_fade_in(&mut self.state);
                self.state.mode = GameMode::WorldMap;
                ctx.set_music(song_for_map(WORLD_MAP_INDEX));
                if m != WORLD_MAP_INDEX {
                    self.state.waiting_for_sound = true;
                }
            }
            8 => {
                self.state.playstate = 0;
                start_title_screen(ctx, &mut self.state, 0);
            }
            _ => {}
        }
    }
}

pub(crate) fn any_user_input(input: &InputState, prev: &InputState) -> bool {
    input.any_key
        || (input.left && !prev.left)
        || (input.right && !prev.right)
        || (input.up && !prev.up)
        || (input.down && !prev.down)
        || (input.jump && !prev.jump)
        || (input.pogo && !prev.pogo)
        || (input.fire && !prev.fire)
        || (input.start_confirm && !prev.start_confirm)
        || (input.enter && !prev.enter)
        || (input.status && !prev.status)
        || (input.escape && !prev.escape)
        || (input.backspace && !prev.backspace)
        || (input.delete && !prev.delete)
        || (input.home && !prev.home)
        || (input.end && !prev.end)
        || (input.page_up && !prev.page_up)
        || (input.page_down && !prev.page_down)
}

/// Shared `ID_US_1.C:US_LineInput` editor supporting Left/Right/Home/End/Backspace/Delete
/// and pixel-width + character-count caps.
fn step_line_input(
    buf: &mut String,
    cursor: &mut usize,
    input: &InputState,
    prev: &InputState,
    font: Option<&FontAsset>,
    max_chars: usize,
    max_width: u16,
) -> bool {
    *cursor = (*cursor).min(buf.len());
    let mut changed = false;
    if input.left && !prev.left {
        *cursor = cursor.saturating_sub(1);
        changed = true;
    } else if input.right && !prev.right {
        *cursor = (*cursor + 1).min(buf.len());
        changed = true;
    } else if input.home && !prev.home {
        *cursor = 0;
        changed = true;
    } else if input.end && !prev.end {
        *cursor = buf.len();
        changed = true;
    } else if input.backspace && !prev.backspace {
        if *cursor > 0 {
            buf.remove(*cursor - 1);
            *cursor -= 1;
        }
        changed = true;
    } else if input.delete && !prev.delete {
        if *cursor < buf.len() {
            buf.remove(*cursor);
        }
        changed = true;
    }
    if let Some(ch) = input.typed_char {
        if ch.is_ascii_graphic() || ch == ' ' {
            let cur_w = font.map(|f| f.measure_str(buf).0).unwrap_or(0);
            if buf.len() < max_chars && (max_width == 0 || cur_w < max_width) {
                buf.insert(*cursor, ch);
                *cursor += 1;
                changed = true;
            }
        }
    }
    changed
}

pub fn validate_save_state(assets: &Keen4Assets, payload: &SaveStatePayload) -> Result<(), String> {
    if payload.version != SAVE_STATE_VERSION {
        return Err(format!(
            "Unsupported save version {}, expected {SAVE_STATE_VERSION}",
            payload.version
        ));
    }
    let st = &payload.state;
    let map_count = assets.maps.map_count();
    if st.current_map >= map_count {
        return Err(format!("Invalid current_map {}", st.current_map));
    }
    match &st.mode {
        GameMode::LevelIntro { map_idx, .. } | GameMode::RetryMenu { map_idx, .. } => {
            if *map_idx >= map_count {
                return Err(format!("Invalid mode map_idx {map_idx}"));
            }
        }
        GameMode::DemoPlayback { demo_idx, .. } => {
            if *demo_idx >= assets.ega.demos.len() {
                return Err(format!("Invalid demo_idx {demo_idx}"));
            }
        }
        GameMode::HighScores {
            entering_slot: Some(slot),
            ..
        } => {
            if *slot >= st.high_scores.len() {
                return Err(format!("Invalid high-score entering_slot {slot}"));
            }
        }
        GameMode::ControlPanel {
            editing_slot,
            dialog,
            ..
        } => {
            if let Some((slot, _)) = editing_slot {
                if *slot >= 6 {
                    return Err(format!("Invalid save editing_slot {slot}"));
                }
            }
            if let Some(ControlDialog::Confirm {
                action: ControlAction::LoadSlot(slot),
                ..
            }) = dialog
            {
                if *slot >= 6 {
                    return Err(format!("Invalid confirm LoadSlot {slot}"));
                }
            }
        }
        GameMode::HelpViewer {
            article: Some(article),
            ..
        } => {
            if *article >= 4 {
                return Err(format!("Invalid help article {article}"));
            }
        }
        _ => {}
    }
    if st.map_width == 0 || st.map_height == 0 {
        return Err("Invalid zero map dimensions".to_string());
    }
    let expected_len = st.map_width as usize * st.map_height as usize;
    if st.bg_plane.len() != expected_len
        || st.fg_plane.len() != expected_len
        || st.info_plane.len() != expected_len
    {
        return Err("Map plane length mismatch".to_string());
    }
    if st.objs.is_empty() || st.objs.len() > MAX_ACTORS {
        return Err(format!("Invalid objs count {}", st.objs.len()));
    }
    if let Some(lo) = st.last_obj {
        if lo >= st.objs.len() {
            return Err(format!("Invalid last_obj {lo}"));
        }
    }
    if let Some(fh) = st.obj_free_head {
        if fh >= st.objs.len() {
            return Err(format!("Invalid obj_free_head {fh}"));
        }
    }
    for (idx, ob) in st.objs.iter().enumerate() {
        if let Some(p) = ob.prev {
            if p >= st.objs.len() {
                return Err(format!("Invalid objs[{idx}].prev {p}"));
            }
        }
        if let Some(n) = ob.next {
            if n >= st.objs.len() {
                return Err(format!("Invalid objs[{idx}].next {n}"));
            }
        }
    }
    let mut seen = vec![false; st.objs.len()];
    let mut cur = Some(0usize);
    let mut steps = 0usize;
    while let Some(i) = cur {
        if steps >= st.objs.len() || seen[i] {
            return Err("Cycle or overflow in objs linked list".to_string());
        }
        seen[i] = true;
        steps += 1;
        cur = st.objs[i].next;
    }
    if let Some(ri) = st.riding_obj {
        if ri >= st.objs.len() {
            return Err(format!("Invalid riding_obj {ri}"));
        }
    }
    if st.next_extra_life == 0 {
        return Err("Invalid next_extra_life == 0".to_string());
    }
    let mw_fixed = (st.map_width as i32 + 16) * 256;
    let mh_fixed = (st.map_height as i32 + 16) * 256;
    let k = &st.objs[0];
    if k.x < -4096 || k.x > mw_fixed || k.y < -4096 || k.y > mh_fixed {
        return Err("Player coordinates out of map bounds".to_string());
    }
    let _ = CLASS_INERT;
    let _ = CLASS_KEEN;
    let _ = CLASSIC_W;
    Ok(())
}
