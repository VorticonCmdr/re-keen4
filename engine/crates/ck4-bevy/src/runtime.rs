use bevy::prelude::KeyCode;
use ck4_audio::{AudioConfig, AudioConfigPatch, AudioMixer, SfxMode};
use ck4_formats::Keen4Assets;
use ck4_sim::{
    render_frame, AspectMode, AssistSettings, CheatFlags, DebugOverlays, Difficulty, DisplayConfig,
    GameMode, InputState, KeenSim, SoundEvent, TelemetrySnapshot, MAX_REWIND_SNAPSHOTS,
};
use serde::{Deserialize, Serialize};
use std::collections::VecDeque;
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::{Arc, Mutex};

pub static ENGINE: Mutex<Option<EngineRuntime>> = Mutex::new(None);
static LAST_AUDIO_SAMPLE_RATE: AtomicU32 = AtomicU32::new(ck4_audio::SAMPLE_RATE);

/// Installs (or replaces) the global `EngineRuntime`, preserving any configured output sample rate.
pub fn install_runtime(assets: Keen4Assets) -> Result<(), String> {
    let mut guard = ENGINE
        .lock()
        .map_err(|_| "Engine mutex poisoned".to_string())?;
    let target_rate = guard
        .as_ref()
        .map(|rt| rt.mixer.sample_rate())
        .unwrap_or_else(|| LAST_AUDIO_SAMPLE_RATE.load(Ordering::Relaxed));
    LAST_AUDIO_SAMPLE_RATE.store(target_rate, Ordering::Relaxed);
    let mut rt = EngineRuntime::new(assets);
    rt.mixer.set_sample_rate(target_rate);
    *guard = Some(rt);
    Ok(())
}

/// Sets the audio mixer output rate globally and remembers it across `init_engine` reloads.
pub fn set_global_audio_sample_rate(rate: u32) {
    if (ck4_audio::MIN_SAMPLE_RATE..=ck4_audio::MAX_SAMPLE_RATE).contains(&rate) {
        LAST_AUDIO_SAMPLE_RATE.store(rate, Ordering::Relaxed);
    }
    if let Ok(mut guard) = ENGINE.lock() {
        if let Some(rt) = guard.as_mut() {
            rt.mixer.set_sample_rate(rate);
        }
    }
}

/// Upper bound on simulation ticks run per rendered frame.
const MAX_STEPS_PER_FRAME: u32 = 6;
/// Upper bound on queued typed characters to prevent unbounded replay bursts.
pub const MAX_PENDING_TYPED_CHARS: usize = 16;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct KeyBindings {
    pub left: String,
    pub right: String,
    pub up: String,
    pub down: String,
    pub jump: String,
    pub pogo: String,
    pub fire: String,
    pub rewind: String,
    pub pause: String,
}

impl Default for KeyBindings {
    fn default() -> Self {
        Self {
            left: "ArrowLeft".into(),
            right: "ArrowRight".into(),
            up: "ArrowUp".into(),
            down: "ArrowDown".into(),
            jump: "ControlLeft".into(),
            pogo: "AltLeft".into(),
            fire: "Space".into(),
            rewind: "Backspace".into(),
            pause: "Escape".into(),
        }
    }
}

/// Maps a DOM `KeyboardEvent.code` string to bevy's `KeyCode` (bevy 0.16).
pub fn key_code_from_name(name: &str) -> Option<KeyCode> {
    Some(match name {
        "ArrowLeft" => KeyCode::ArrowLeft,
        "ArrowRight" => KeyCode::ArrowRight,
        "ArrowUp" => KeyCode::ArrowUp,
        "ArrowDown" => KeyCode::ArrowDown,
        "Space" => KeyCode::Space,
        "Enter" => KeyCode::Enter,
        "Escape" => KeyCode::Escape,
        "Backspace" => KeyCode::Backspace,
        "Tab" => KeyCode::Tab,
        "ShiftLeft" => KeyCode::ShiftLeft,
        "ShiftRight" => KeyCode::ShiftRight,
        "ControlLeft" => KeyCode::ControlLeft,
        "ControlRight" => KeyCode::ControlRight,
        "AltLeft" => KeyCode::AltLeft,
        "AltRight" => KeyCode::AltRight,
        "KeyA" => KeyCode::KeyA,
        "KeyB" => KeyCode::KeyB,
        "KeyC" => KeyCode::KeyC,
        "KeyD" => KeyCode::KeyD,
        "KeyE" => KeyCode::KeyE,
        "KeyF" => KeyCode::KeyF,
        "KeyG" => KeyCode::KeyG,
        "KeyH" => KeyCode::KeyH,
        "KeyI" => KeyCode::KeyI,
        "KeyJ" => KeyCode::KeyJ,
        "KeyK" => KeyCode::KeyK,
        "KeyL" => KeyCode::KeyL,
        "KeyM" => KeyCode::KeyM,
        "KeyN" => KeyCode::KeyN,
        "KeyO" => KeyCode::KeyO,
        "KeyP" => KeyCode::KeyP,
        "KeyQ" => KeyCode::KeyQ,
        "KeyR" => KeyCode::KeyR,
        "KeyS" => KeyCode::KeyS,
        "KeyT" => KeyCode::KeyT,
        "KeyU" => KeyCode::KeyU,
        "KeyV" => KeyCode::KeyV,
        "KeyW" => KeyCode::KeyW,
        "KeyX" => KeyCode::KeyX,
        "KeyY" => KeyCode::KeyY,
        "KeyZ" => KeyCode::KeyZ,
        "Digit0" => KeyCode::Digit0,
        "Digit1" => KeyCode::Digit1,
        "Digit2" => KeyCode::Digit2,
        "Digit3" => KeyCode::Digit3,
        "Digit4" => KeyCode::Digit4,
        "Digit5" => KeyCode::Digit5,
        "Digit6" => KeyCode::Digit6,
        "Digit7" => KeyCode::Digit7,
        "Digit8" => KeyCode::Digit8,
        "Digit9" => KeyCode::Digit9,
        "F1" => KeyCode::F1,
        "F2" => KeyCode::F2,
        "F3" => KeyCode::F3,
        "F4" => KeyCode::F4,
        "F5" => KeyCode::F5,
        "F6" => KeyCode::F6,
        "F7" => KeyCode::F7,
        "F8" => KeyCode::F8,
        "F9" => KeyCode::F9,
        "F10" => KeyCode::F10,
        "F11" => KeyCode::F11,
        "F12" => KeyCode::F12,
        "Numpad0" => KeyCode::Numpad0,
        "Numpad1" => KeyCode::Numpad1,
        "Numpad2" => KeyCode::Numpad2,
        "Numpad3" => KeyCode::Numpad3,
        "Numpad4" => KeyCode::Numpad4,
        "Numpad5" => KeyCode::Numpad5,
        "Numpad6" => KeyCode::Numpad6,
        "Numpad7" => KeyCode::Numpad7,
        "Numpad8" => KeyCode::Numpad8,
        "Numpad9" => KeyCode::Numpad9,
        "NumpadAdd" => KeyCode::NumpadAdd,
        "NumpadSubtract" => KeyCode::NumpadSubtract,
        "NumpadMultiply" => KeyCode::NumpadMultiply,
        "NumpadDivide" => KeyCode::NumpadDivide,
        "NumpadEnter" => KeyCode::NumpadEnter,
        "NumpadDecimal" => KeyCode::NumpadDecimal,
        "NumpadEqual" => KeyCode::NumpadEqual,
        "NumpadComma" => KeyCode::NumpadComma,
        "Minus" => KeyCode::Minus,
        "Equal" => KeyCode::Equal,
        "BracketLeft" => KeyCode::BracketLeft,
        "BracketRight" => KeyCode::BracketRight,
        "Backslash" => KeyCode::Backslash,
        "Semicolon" => KeyCode::Semicolon,
        "Quote" => KeyCode::Quote,
        "Backquote" => KeyCode::Backquote,
        "Comma" => KeyCode::Comma,
        "Period" => KeyCode::Period,
        "Slash" => KeyCode::Slash,
        "IntlBackslash" => KeyCode::IntlBackslash,
        "CapsLock" => KeyCode::CapsLock,
        "NumLock" => KeyCode::NumLock,
        "ScrollLock" => KeyCode::ScrollLock,
        "Insert" => KeyCode::Insert,
        "Delete" => KeyCode::Delete,
        "Home" => KeyCode::Home,
        "End" => KeyCode::End,
        "PageUp" => KeyCode::PageUp,
        "PageDown" => KeyCode::PageDown,
        "ContextMenu" => KeyCode::ContextMenu,
        "Pause" => KeyCode::Pause,
        "PrintScreen" => KeyCode::PrintScreen,
        // The DOM calls the OS keys Meta (older browsers: OS); bevy/winit call them Super.
        "MetaLeft" | "OSLeft" | "SuperLeft" => KeyCode::SuperLeft,
        "MetaRight" | "OSRight" | "SuperRight" => KeyCode::SuperRight,
        _ => return None,
    })
}

pub fn match_key_code(code: KeyCode, name: &str) -> bool {
    key_code_from_name(name) == Some(code)
}

pub struct EngineRuntime {
    pub assets: Keen4Assets,
    pub sim: KeenSim,
    pub mixer: AudioMixer,
    pub bindings: KeyBindings,
    pub virtual_input_mask: u16,
    pub virtual_input_latch: u16,
    pub keyboard_capture: bool,
    pub paused: bool,
    pub speed: f32,
    pub rewinding: bool,
    pub single_step_pending: bool,
    pub force_song: Option<usize>,
    pub tick_acc: f32,
    pub last_fb: Vec<u8>,
    pub last_w: usize,
    pub last_h: usize,
    pub fps: f32,
    pub gamepad_connected: bool,
    pub dirty_frame: bool,
    pub pending_typed_chars: VecDeque<char>,
    pub pending_any_key: bool,
    pub pending_input_latch: InputState,
}

fn merge_input_latch(dst: &mut InputState, src: &InputState) {
    dst.left |= src.left;
    dst.right |= src.right;
    dst.up |= src.up;
    dst.down |= src.down;
    dst.jump |= src.jump;
    dst.pogo |= src.pogo;
    dst.fire |= src.fire;
    dst.start_confirm |= src.start_confirm;
    dst.enter |= src.enter;
    dst.status |= src.status;
    dst.help |= src.help;
    dst.escape |= src.escape;
    dst.backspace |= src.backspace;
    dst.delete |= src.delete;
    dst.home |= src.home;
    dst.end |= src.end;
    dst.page_up |= src.page_up;
    dst.page_down |= src.page_down;
    dst.cheat_bat |= src.cheat_bat;
    dst.cheat_bat_blocked |= src.cheat_bat_blocked;
    dst.cheat_end |= src.cheat_end;
    dst.cheat_debug_unlock |= src.cheat_debug_unlock;
    dst.debug_e |= src.debug_e;
    dst.debug_g |= src.debug_g;
    dst.debug_i |= src.debug_i;
    dst.debug_j |= src.debug_j;
    dst.debug_n |= src.debug_n;
    dst.debug_s |= src.debug_s;
    dst.debug_w |= src.debug_w;
    dst.debug_z |= src.debug_z;
}

impl EngineRuntime {
    pub fn new(assets: Keen4Assets) -> Self {
        let mut sim = KeenSim::new(&assets);
        #[cfg(not(target_arch = "wasm32"))]
        if sim.state.wall_clock_hundredths.is_none() {
            sim.state.wall_clock_hundredths = Some(ck4_sim::rng::system_clock_hundredths(0));
        }
        let mixer = AudioMixer::new(Arc::clone(&assets.audio));
        let mut last_fb = Vec::new();
        let (last_w, last_h) = render_frame(&sim, &assets, &mut last_fb);
        sim.sound_queue.clear();

        Self {
            assets,
            sim,
            mixer,
            bindings: KeyBindings::default(),
            virtual_input_mask: 0,
            virtual_input_latch: 0,
            keyboard_capture: true,
            paused: false,
            speed: 1.0,
            rewinding: false,
            single_step_pending: false,
            force_song: None,
            tick_acc: 0.0,
            last_fb,
            last_w,
            last_h,
            fps: 60.0,
            gamepad_connected: false,
            dirty_frame: true,
            pending_typed_chars: VecDeque::new(),
            pending_any_key: false,
            pending_input_latch: InputState::default(),
        }
    }

    pub fn set_virtual_input(&mut self, mask: u16) {
        self.virtual_input_latch |= mask & !self.virtual_input_mask;
        self.virtual_input_mask = mask;
    }

    pub fn set_speed(&mut self, speed: f32) {
        self.speed = if speed.is_finite() {
            speed.clamp(0.25, 4.0)
        } else {
            1.0
        };
    }

    pub fn queue_typed_char(&mut self, ch: char) {
        if (self.paused && !self.single_step_pending)
            || self.rewinding
            || self.pending_typed_chars.len() >= MAX_PENDING_TYPED_CHARS
        {
            return;
        }
        self.pending_typed_chars.push_back(ch);
    }

    pub fn step_and_render(&mut self, dt_secs: f32, input: InputState, want_rewind: bool) {
        let clean_dt = if dt_secs.is_finite() && dt_secs > 0.0 {
            dt_secs
        } else {
            0.0
        };
        if clean_dt > 0.0 {
            let inst_fps = (1.0 / clean_dt).clamp(1.0, 240.0);
            self.fps += (inst_fps - self.fps) * 0.1;
        }

        let rewind_active =
            !self.sim.is_text_entry_active() && (self.rewinding || want_rewind);
        // Match C `MAXTICS = 5` at 70 Hz (tolerates down to 14 fps without slowdown).
        let clamped_dt = clean_dt.min(5.0 / 70.0);
        if !self.tick_acc.is_finite() || self.tick_acc < 0.0 {
            self.tick_acc = 0.0;
        }

        if rewind_active {
            self.pending_input_latch = InputState::default();
            self.pending_typed_chars.clear();
            self.pending_any_key = false;
            self.tick_acc += clamped_dt * 32.0;
            while self.tick_acc >= 1.0 {
                self.tick_acc -= 1.0;
                self.sim.step_rewind(&self.assets);
                self.dirty_frame = true;
            }
            self.sync_sim_audio_from_mixer();
            // step_rewind queues music changes when the restored snapshot is on another map.
            self.drain_audio();
        } else if self.paused {
            if self.single_step_pending {
                self.single_step_pending = false;
                if let Some(ch) = input.typed_char {
                    self.queue_typed_char(ch);
                }
                self.pending_any_key |= input.any_key;
                let mut step_input = input;
                merge_input_latch(&mut step_input, &std::mem::take(&mut self.pending_input_latch));
                step_input.typed_char = self.pending_typed_chars.pop_front();
                step_input.any_key = std::mem::take(&mut self.pending_any_key);
                let is_playloop_mode = matches!(
                    self.sim.state.mode,
                    GameMode::WorldMap
                        | GameMode::PlayingLevel
                        | GameMode::DemoPlayback { .. }
                        | GameMode::HighScores {
                            entering_slot: None,
                            ..
                        }
                );
                if is_playloop_mode {
                    for attempt in 0..3 {
                        let inp = if attempt == 0 {
                            step_input
                        } else {
                            let mut cont = input;
                            cont.typed_char = None;
                            cont.any_key = false;
                            cont
                        };
                        self.sim.step(&self.assets, inp);
                        if self.sim.last_step_ran_play_loop {
                            break;
                        }
                    }
                } else {
                    self.sim.step(&self.assets, step_input);
                }
                self.pending_typed_chars.clear();
                self.pending_any_key = false;
                self.drain_audio();
                self.dirty_frame = true;
            } else {
                self.pending_typed_chars.clear();
                self.pending_any_key = false;
                self.pending_input_latch = InputState::default();
            }
        } else {
            if let Some(ch) = input.typed_char {
                self.queue_typed_char(ch);
            }
            self.pending_any_key |= input.any_key;
            let spd = if self.speed.is_finite() {
                self.speed.clamp(0.25, 4.0)
            } else {
                1.0
            };
            self.tick_acc += clamped_dt * 70.0 * spd;
            let max_steps = ((MAX_STEPS_PER_FRAME as f32) * spd.max(1.0)).ceil() as u32;
            let mut steps = 0;
            while self.tick_acc >= 1.0 && steps < max_steps {
                self.tick_acc -= 1.0;
                let mut step_input = input;
                if steps == 0 {
                    merge_input_latch(&mut step_input, &std::mem::take(&mut self.pending_input_latch));
                }
                step_input.typed_char = self.pending_typed_chars.pop_front();
                step_input.any_key = std::mem::take(&mut self.pending_any_key);
                self.sim.step(&self.assets, step_input);
                steps += 1;
                self.dirty_frame = true;
            }
            if steps == 0 {
                merge_input_latch(&mut self.pending_input_latch, &input);
            }
            // When the step cap was hit, drop the backlog instead of carrying it into
            // later frames (which would cause a burst of catch-up ticks). Keep only the
            // fractional part so normal pacing stays smooth.
            if self.tick_acc >= 1.0 {
                self.tick_acc = self.tick_acc.fract();
            }
            self.drain_audio();
        }

        if self.dirty_frame {
            let (w, h) = render_frame(&self.sim, &self.assets, &mut self.last_fb);
            self.last_w = w;
            self.last_h = h;
            self.dirty_frame = false;
        }
    }

    pub fn drain_audio(&mut self) {
        for ev in self.sim.sound_queue.drain(..) {
            match ev {
                SoundEvent::PlaySfx(idx) => self.mixer.play_sfx(idx),
                SoundEvent::StopSfx => self.mixer.stop_sound(),
                SoundEvent::SetMusic(song) => {
                    if self.force_song.is_none() {
                        self.mixer.start_song(song);
                    }
                }
                SoundEvent::SetSfxDevice(dev) => {
                    let mut cfg = self.mixer.config();
                    cfg.sfx_mode = match dev {
                        0 => SfxMode::Off,
                        1 => SfxMode::PcSpeaker,
                        _ => SfxMode::AdLib,
                    };
                    self.mixer.set_config(cfg);
                }
                SoundEvent::SetMusicEnabled(enabled) => {
                    let mut cfg = self.mixer.config();
                    cfg.music_enabled = enabled;
                    self.mixer.set_config(cfg);
                }
            }
        }
    }

    /// Song the game itself wants right now (ignoring any forced song).
    fn desired_song(&self) -> Option<usize> {
        self.sim.current_song()
    }

    /// `Some(song)` forces that song; `None` clears the force and returns to the
    /// song the game wants. Calling it again with the current value is a no-op, so
    /// callers may re-apply it after every settings change without restarting music.
    pub fn set_force_song(&mut self, song: Option<usize>) {
        if song == self.force_song {
            return;
        }
        self.force_song = song;
        match song {
            Some(s) => self.mixer.restart_song(Some(s)),
            // start_song is a no-op if the wanted song is already playing.
            None => {
                let want = self.desired_song();
                if self.mixer.current_song() != want {
                    self.mixer.start_song(want);
                }
            }
        }
    }

    pub fn telemetry(&self) -> TelemetrySnapshot {
        let mode_str = match &self.sim.state.mode {
            GameMode::TerminatorIntro { .. } => "terminator-intro",
            GameMode::TitleScreen { .. } => "title-screen",
            GameMode::StarWarsCrawl { .. } => "star-wars",
            GameMode::DemoPlayback { .. } => "demo-playback",
            GameMode::HighScores { .. } => "high-scores",
            GameMode::ControlPanel { .. } => "control-panel",
            GameMode::LevelIntro { .. } => "level-intro",
            GameMode::WorldMap => "world-map",
            GameMode::PlayingLevel => "playing-level",
            GameMode::StatusScreen { .. } => "status-screen",
            GameMode::NpcDialog { .. } => "dialog",
            GameMode::RetryMenu { .. } => "retry-menu",
            GameMode::GameOver { .. } => "game-over",
            GameMode::HelpViewer {
                is_endtext: true, ..
            } => "end-text",
            GameMode::HelpViewer { .. } => "help-viewer",
            GameMode::PaddleWar { .. } => "paddle-war",
            GameMode::DebugWarpPrompt { .. } => "debug-warp",
        };
        let (dialog_title, dialog_body) = match &self.sim.state.mode {
            GameMode::NpcDialog { pages, page_idx, .. } => pages
                .get(*page_idx)
                .map(|p| (p.header.clone(), Some(p.body.clone())))
                .unwrap_or((None, None)),
            _ => (None, None),
        };
        let map_index = self.sim.state.current_map;
        let map_name = self
            .assets
            .strings
            .levels
            .get(map_index)
            .map(|l| l.name.replace('\n', " "))
            .unwrap_or_else(|| format!("Map {map_index}"));
        let hovered_world_name = self.sim.state.hovered_world_level.and_then(|idx| {
            self.assets
                .strings
                .levels
                .get(idx)
                .map(|l| l.name.replace('\n', " "))
        });
        let (keen_x, keen_y) = self
            .sim
            .state
            .objs
            .first()
            .map(|k| (k.x as f32 / 16.0, k.y as f32 / 16.0))
            .unwrap_or((0.0, 0.0));
        let active_actors = self
            .sim
            .state
            .objs
            .iter()
            .skip(2)
            .filter(|a| a.used && a.active != ck4_sim::obj::ACTIVE_NO)
            .count();

        let audio_cfg = self.mixer.config();
        TelemetrySnapshot {
            mode: mode_str.to_string(),
            difficulty: self.sim.state.difficulty,
            map_index,
            map_name,
            score: self.sim.state.score,
            lives: self.sim.state.lives,
            ammo: self.sim.state.ammo,
            drops: self.sim.state.drops.max(0) as u32,
            gems: self.sim.state.gems,
            council_rescued: self.sim.state.council_rescued,
            completed_levels: self.sim.state.completed_levels.to_vec(),
            has_wetsuit: self.sim.state.has_wetsuit,
            keen_x,
            keen_y,
            keen_action: self.sim.keen_action_for_telemetry(),
            active_actors,
            song_index: self.mixer.current_song(),
            sfx_mode: match audio_cfg.sfx_mode {
                SfxMode::Off => "off",
                SfxMode::PcSpeaker => "pc-speaker",
                SfxMode::AdLib => "adlib",
            }
            .to_string(),
            music_enabled: audio_cfg.music_enabled,
            hovered_world_level: self.sim.state.hovered_world_level,
            hovered_world_name,
            dialog_title,
            dialog_body,
            rewind_depth: self.sim.rewind.len(),
            rewind_max: MAX_REWIND_SNAPSHOTS,
            paused: self.paused,
            speed: self.speed,
            fps: self.fps,
            gamepad_connected: self.gamepad_connected,
            frame_width: self.last_w,
            frame_height: self.last_h,
        }
    }

    pub fn set_display(&mut self, cfg: DisplayConfig) {
        self.sim.display = cfg;
        self.dirty_frame = true;
    }

    fn sync_sim_audio_from_mixer(&mut self) {
        let cfg = self.mixer.config();
        self.sim.set_sfx_device(match cfg.sfx_mode {
            SfxMode::Off => 0,
            SfxMode::PcSpeaker => 1,
            SfxMode::AdLib => 2,
        });
        self.sim.set_music_enabled(cfg.music_enabled);
    }

    pub fn apply_audio_patch(&mut self, patch: AudioConfigPatch) {
        self.mixer.apply_patch(patch);
        if let Some(sfx_mode) = patch.sfx_mode {
            self.sim.set_sfx_device(match sfx_mode {
                SfxMode::Off => 0,
                SfxMode::PcSpeaker => 1,
                SfxMode::AdLib => 2,
            });
            self.dirty_frame = true;
        }
        if let Some(music_enabled) = patch.music_enabled {
            self.sim.set_music_enabled(music_enabled);
            self.dirty_frame = true;
        }
    }

    pub fn set_audio(&mut self, cfg: AudioConfig) {
        self.apply_audio_patch(AudioConfigPatch {
            master_volume: Some(cfg.master_volume),
            music_volume: Some(cfg.music_volume),
            sfx_volume: Some(cfg.sfx_volume),
            muted: Some(cfg.muted),
            sfx_mode: Some(cfg.sfx_mode),
            music_enabled: Some(cfg.music_enabled),
        });
    }

    pub fn load_state_json(&mut self, json: &str) -> Result<(), String> {
        self.sim.load_state_json(&self.assets, json)?;
        self.sync_sim_audio_from_mixer();
        self.drain_audio();
        self.dirty_frame = true;
        Ok(())
    }

    pub fn set_cheats(&mut self, cheats: CheatFlags) {
        self.sim.set_cheats(cheats);
    }

    pub fn set_assist(&mut self, assist: AssistSettings) {
        self.sim.assist = assist;
    }

    pub fn set_debug(&mut self, debug: DebugOverlays) {
        self.sim.debug = debug;
        self.dirty_frame = true;
    }

    pub fn warp(&mut self, map_idx: usize, difficulty: Difficulty) {
        self.sim.warp_to_level(&self.assets, map_idx, difficulty);
        self.drain_audio();
        self.dirty_frame = true;
    }

    pub fn start_new_game(&mut self, difficulty: Difficulty) {
        self.sim.new_game(&self.assets, difficulty);
        self.drain_audio();
        self.dirty_frame = true;
    }

    pub fn hot_swap_gamemaps(&mut self, maps: &[u8]) -> Result<(), String> {
        self.assets.reload_gamemaps(maps).map_err(|e| e.0)?;
        let diff = self.sim.state.difficulty;
        match self.sim.state.mode.clone() {
            GameMode::TitleScreen { .. } | GameMode::TerminatorIntro { .. } => {
                self.sim.state = ck4_sim::world::initial_game_state(&self.assets);
                self.sim.state.difficulty = diff;
                self.sim.rewind.clear();
                self.dirty_frame = true;
            }
            GameMode::DemoPlayback {
                demo_idx,
                cycle_step,
                ..
            } => {
                self.sim.restart_demo(&self.assets, demo_idx, cycle_step);
                self.sim.rewind.clear();
                self.drain_audio();
                self.dirty_frame = true;
            }
            GameMode::HighScores {
                entering_slot,
                cursor_blink,
                cycle_step,
                edit_cursor,
                edit_original,
                ..
            } => {
                let hs_map = self
                    .assets
                    .ega
                    .demos
                    .get(4)
                    .map(|d| d.map_index as usize)
                    .unwrap_or(ck4_sim::world::HIGH_SCORES_MAP_INDEX);
                ck4_sim::world::load_map(&self.assets, &mut self.sim.state, hs_map, true, false);
                self.sim.state.origin_x = self.sim.state.scroll_min_x;
                self.sim.state.origin_y = self.sim.state.scroll_min_y;
                self.sim.state.mode = GameMode::HighScores {
                    entering_slot,
                    cursor_blink,
                    timer: 0,
                    cycle_step,
                    demo_offset: 0,
                    count_left: 0,
                    current_byte: 0,
                    phase: 0,
                    demo_done: false,
                    edit_cursor,
                    edit_original,
                };
                self.sim.rewind.clear();
                self.dirty_frame = true;
            }
            GameMode::StarWarsCrawl { .. }
            | GameMode::ControlPanel { ingame: false, .. }
            | GameMode::HelpViewer {
                from_attract: true,
                ..
            } => {
                self.sim.rewind.clear();
                self.dirty_frame = true;
            }
            _ => {
                let cur = self
                    .sim
                    .state
                    .current_map
                    .min(self.assets.maps.map_count().saturating_sub(1));
                self.warp(cur, diff);
            }
        }
        self.sync_sim_audio_from_mixer();
        self.drain_audio();
        Ok(())
    }

    pub fn aspect_mode(&self) -> AspectMode {
        self.sim.display.aspect_mode
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::Path;

    fn runtime() -> EngineRuntime {
        let game_dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../game");
        let read = |n: &str| std::fs::read(game_dir.join(n)).unwrap();
        let assets = Keen4Assets::from_bytes(
            &read("KEEN4.EXE"),
            &read("EGAGRAPH.CK4"),
            &read("GAMEMAPS.CK4"),
            &read("AUDIO.CK4"),
        )
        .unwrap();
        EngineRuntime::new(assets)
    }

    /// Renders some audio so the music position moves away from the song start.
    fn advance_music(rt: &mut EngineRuntime) {
        let mut buf = vec![0.0f32; 8192];
        rt.mixer.render_stereo(&mut buf);
    }

    #[test]
    fn force_song_repeat_is_noop_and_clear_restores_title_song() {
        let mut rt = runtime();
        assert_eq!(rt.mixer.current_song(), None, "Intro/title must start silent");

        // Clearing when nothing is forced changes nothing (intro remains silent).
        rt.set_force_song(None);
        assert_eq!(rt.mixer.current_song(), None);

        rt.set_force_song(Some(2));
        assert_eq!(rt.mixer.current_song(), Some(2));
        advance_music(&mut rt);
        let pos = rt.mixer.music_position();
        assert!(pos > 1, "music should have advanced");
        // Re-applying the same force (as the web UI does after each volume change) must not restart.
        rt.set_force_song(Some(2));
        assert_eq!(rt.mixer.music_position(), pos, "same forced song must not restart");

        // Clearing on the title screen goes back to silence (sim.current_song() == None).
        rt.set_force_song(None);
        assert_eq!(rt.force_song, None);
        assert_eq!(rt.mixer.current_song(), None);

        // After entering the world map, the sim's world song is used.
        rt.sim.new_game(&rt.assets, Difficulty::Normal);
        rt.drain_audio();
        let ws = rt.sim.current_song();
        assert_eq!(rt.mixer.current_song(), ws);
        rt.set_force_song(Some(2));
        rt.set_force_song(None);
        assert_eq!(rt.mixer.current_song(), ws);
    }

    #[test]
    fn force_song_clear_restores_level_song() {
        let mut rt = runtime();
        rt.warp(1, Difficulty::Normal);
        let level_song = rt.sim.current_song();
        assert_eq!(rt.mixer.current_song(), level_song);
        rt.set_force_song(Some(5));
        assert_eq!(rt.mixer.current_song(), Some(5));
        rt.set_force_song(None);
        assert_eq!(rt.mixer.current_song(), level_song);
    }

    #[test]
    fn step_cap_drops_backlog() {
        let mut rt = runtime();
        rt.warp(1, Difficulty::Normal);
        // At 4x speed a clamped 50 ms frame needs 14 ticks (cap scales with speed to 24);
        // dt=1.0 clamps to ~71.4 ms (5 * 4 = 20 ticks <= 24), while a second Backlog test at speed=1.0
        // with dt=1.0 clamps to 5 ticks and drops fractional backlog < 1.0.
        rt.speed = 4.0;
        for _ in 0..20 {
            rt.step_and_render(1.0, InputState::default(), false);
            assert!(rt.tick_acc < 1.0, "tick_acc = {}", rt.tick_acc);
        }
    }

    #[test]
    fn speed_setting_not_capped_at_6_ticks_per_frame_at_low_fps() {
        let mut rt = runtime();
        rt.warp(1, Difficulty::Normal);
        rt.sim.state.mode = GameMode::PlayingLevel;
        rt.set_speed(4.0);
        // At 14 fps (~71.4 ms), 1x would be 5 ticks; at 4x, speed scaling allows 20 ticks rather than 6
        rt.step_and_render(1.0 / 14.0, InputState::default(), false);
        assert_eq!(rt.sim.state.tick, 20, "4x speed at 14 fps must advance 20 tics, not cap at 6");
    }

    #[test]
    fn reinitializing_engine_preserves_audio_sample_rate() {
        let game_dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../game");
        let read = |n: &str| std::fs::read(game_dir.join(n)).unwrap();
        let assets1 = Keen4Assets::from_bytes(
            &read("KEEN4.EXE"),
            &read("EGAGRAPH.CK4"),
            &read("GAMEMAPS.CK4"),
            &read("AUDIO.CK4"),
        )
        .unwrap();
        let assets2 = assets1.clone();

        set_global_audio_sample_rate(48_000);
        install_runtime(assets1).unwrap();
        {
            let guard = ENGINE.lock().unwrap();
            assert_eq!(guard.as_ref().unwrap().mixer.sample_rate(), 48_000);
        }
        install_runtime(assets2).unwrap();
        {
            let guard = ENGINE.lock().unwrap();
            assert_eq!(
                guard.as_ref().unwrap().mixer.sample_rate(),
                48_000,
                "Re-calling install_runtime (init_engine) must preserve 48000 Hz sample rate"
            );
        }

        // Clean up global state
        set_global_audio_sample_rate(ck4_audio::SAMPLE_RATE);
        *ENGINE.lock().unwrap() = None;
    }

    #[test]
    fn key_names_cover_standard_codes() {
        for (name, code) in [
            ("Digit7", KeyCode::Digit7),
            ("F11", KeyCode::F11),
            ("Numpad4", KeyCode::Numpad4),
            ("NumpadEnter", KeyCode::NumpadEnter),
            ("BracketLeft", KeyCode::BracketLeft),
            ("Quote", KeyCode::Quote),
            ("PageDown", KeyCode::PageDown),
            ("MetaLeft", KeyCode::SuperLeft),
            ("MetaRight", KeyCode::SuperRight),
            ("KeyQ", KeyCode::KeyQ),
        ] {
            assert!(match_key_code(code, name), "{name}");
        }
        assert!(!match_key_code(KeyCode::KeyA, "KeyB"));
        assert!(!match_key_code(KeyCode::KeyA, "NotAKey"));
    }

    #[test]
    fn typed_char_not_doubled_or_dropped_across_substeps() {
        let mut rt = runtime();
        rt.sim.open_high_scores(&rt.assets);
        if let GameMode::HighScores {
            ref mut entering_slot,
            ..
        } = rt.sim.state.mode
        {
            *entering_slot = Some(0);
        }
        rt.sim.state.high_scores[0].name.clear();

        // 0-substep frame (dt = 0.005 -> acc = 0.35 < 1.0): typed char must queue, not drop
        rt.step_and_render(
            0.005,
            InputState {
                typed_char: Some('A'),
                ..Default::default()
            },
            false,
        );
        // Multi-substep frame (dt = 0.030 -> acc >= 2.0): queued 'A' delivered once
        rt.step_and_render(0.030, InputState::default(), false);
        assert_eq!(rt.sim.state.high_scores[0].name, "A");

        // Multi-substep frame with typed_char 'B': must not double to "ABB"
        rt.step_and_render(
            0.030,
            InputState {
                typed_char: Some('B'),
                ..Default::default()
            },
            false,
        );
        assert_eq!(rt.sim.state.high_scores[0].name, "AB");

        // Space must insert ' ', NOT finish entry
        rt.step_and_render(
            0.020,
            InputState {
                typed_char: Some(' '),
                start_confirm: true,
                ..Default::default()
            },
            false,
        );
        assert_eq!(rt.sim.state.high_scores[0].name, "AB ");
        assert!(matches!(
            rt.sim.state.mode,
            GameMode::HighScores {
                entering_slot: Some(0),
                ..
            }
        ));

        // Enter confirms entry
        rt.step_and_render(
            0.020,
            InputState {
                enter: true,
                start_confirm: true,
                ..Default::default()
            },
            false,
        );
        assert_eq!(rt.sim.state.high_scores[0].name, "AB ");
        assert!(
            matches!(
                rt.sim.state.mode,
                GameMode::HighScores {
                    entering_slot: None,
                    ..
                }
            ),
            "Expected HighScores with entering_slot=None, got {:?}",
            rt.sim.state.mode
        );
    }

    #[test]
    fn backspace_deletes_character_during_name_entry_instead_of_rewinding() {
        let mut rt = runtime();
        rt.warp(1, Difficulty::Normal);
        rt.sim.push_rewind_snapshot();

        rt.sim.open_high_scores(&rt.assets);
        if let GameMode::HighScores {
            ref mut entering_slot,
            ..
        } = rt.sim.state.mode
        {
            *entering_slot = Some(0);
        }
        rt.sim.state.high_scores[0].name = "AB".to_string();

        // Backspace is default rewind key AND name-entry delete (`want_rewind = true`)
        rt.step_and_render(
            0.020,
            InputState {
                backspace: true,
                ..Default::default()
            },
            true,
        );
        assert_eq!(rt.sim.state.high_scores[0].name, "A");
        assert!(
            matches!(
                rt.sim.state.mode,
                GameMode::HighScores {
                    entering_slot: Some(0),
                    ..
                }
            ),
            "Backspace during text entry must NOT rewind out of HighScores"
        );
    }

    #[test]
    fn nan_speed_does_not_freeze_and_14fps_keeps_realtime() {
        let mut rt = runtime();
        rt.warp(1, Difficulty::Normal);
        rt.sim.state.mode = GameMode::PlayingLevel;

        // NaN playback speed must fall back to 1.0 and keep advancing simulation ticks
        rt.set_speed(f32::NAN);
        let t0 = rt.sim.state.tick;
        rt.step_and_render(0.020, InputState::default(), false);
        assert!(rt.sim.state.tick > t0, "NaN speed must not freeze game");
        assert!(!rt.tick_acc.is_nan());

        // Even raw NaN assigned directly to rt.speed must not freeze
        rt.speed = f32::NAN;
        let t1 = rt.sim.state.tick;
        rt.step_and_render(0.020, InputState::default(), false);
        assert!(rt.sim.state.tick > t1);

        // 14 fps (~71.4 ms frame) runs 5 ticks (matching MAXTICS = 5 at 70 Hz), not capped at 50 ms (3 ticks)
        let mut rt14 = runtime();
        rt14.warp(1, Difficulty::Normal);
        rt14.sim.state.mode = GameMode::PlayingLevel;
        rt14.step_and_render(1.0 / 14.0, InputState::default(), false);
        assert_eq!(rt14.sim.state.tick, 5, "14 fps frame must execute 5 simulation tics");
    }

    #[test]
    fn subframe_touch_and_0substep_key_taps_are_not_lost() {
        let mut rt = runtime();
        rt.warp(1, Difficulty::Normal);
        rt.sim.state.mode = GameMode::PlayingLevel;

        // Touch tap pressed & released before next Bevy frame stays latched until consumed
        rt.set_virtual_input(1 << 4);
        rt.set_virtual_input(0);
        assert_eq!(rt.virtual_input_latch & (1 << 4), 1 << 4);

        // Keyboard tap arriving during a 0-substep high-refresh frame is latched and delivered on the next tick
        rt.sim.state.mode = GameMode::ControlPanel {
            stack: vec![(ck4_sim::types::ControlCard::Main, 0)],
            ingame: false,
            dirty: false,
            return_to: ck4_sim::types::ControlReturn::Attract { cycle_step: 0 },
            dialog: None,
            editing_slot: None,
            edit_cursor: None,
            flash_tick: 0,
            sound_choice: 2,
            music_choice: 1,
            two_button_firing: false,
            fix_jerky: false,
            svga_compat: false,
        };
        // 0-substep frame with down = true
        rt.step_and_render(
            0.005,
            InputState {
                down: true,
                ..Default::default()
            },
            false,
        );
        // Next frame crosses 1 tick with down = false: latched tap moves cursor 0 -> 1
        rt.step_and_render(0.015, InputState::default(), false);
        match &rt.sim.state.mode {
            GameMode::ControlPanel { stack, .. } => {
                assert_eq!(stack.last().map(|(_, c)| *c), Some(1));
            }
            other => panic!("Expected ControlPanel, got {other:?}"),
        }
    }

    #[test]
    fn hot_swap_gamemaps_preserves_demo_and_high_scores_modes() {
        let game_dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../game");
        let maps_bytes = std::fs::read(game_dir.join("GAMEMAPS.CK4")).unwrap();

        let mut rt = runtime();
        rt.sim.play_demo(&rt.assets, 0);
        assert!(matches!(rt.sim.state.mode, GameMode::DemoPlayback { demo_idx: 0, .. }));
        rt.hot_swap_gamemaps(&maps_bytes).unwrap();
        assert!(
            matches!(rt.sim.state.mode, GameMode::DemoPlayback { demo_idx: 0, .. }),
            "hot_swap_gamemaps during DemoPlayback must keep DemoPlayback, got {:?}",
            rt.sim.state.mode
        );

        rt.sim.open_high_scores(&rt.assets);
        assert!(matches!(rt.sim.state.mode, GameMode::HighScores { .. }));
        rt.hot_swap_gamemaps(&maps_bytes).unwrap();
        assert!(
            matches!(rt.sim.state.mode, GameMode::HighScores { .. }),
            "hot_swap_gamemaps during HighScores must keep HighScores, got {:?}",
            rt.sim.state.mode
        );
    }

    #[test]
    fn audio_patch_preserves_panel_choices_and_updates_panel_radio_buttons() {
        let mut rt = runtime();
        rt.sim.play_intro_sequence(&rt.assets);
        // Set in-game control panel selections to PC Speaker + No Music
        rt.sim.set_sfx_device(1);
        rt.sim.set_music_enabled(false);
        rt.mixer.apply_patch(AudioConfigPatch {
            sfx_mode: Some(SfxMode::PcSpeaker),
            music_enabled: Some(false),
            ..Default::default()
        });

        // A volume-only patch from web UI must NOT overwrite sfx_mode or music_enabled!
        rt.apply_audio_patch(AudioConfigPatch {
            master_volume: Some(0.5),
            music_volume: Some(0.25),
            ..Default::default()
        });
        assert_eq!(rt.mixer.config().sfx_mode, SfxMode::PcSpeaker);
        assert!(!rt.mixer.config().music_enabled);
        assert_eq!(rt.sim.state.sfx_device, 1);
        assert_eq!(rt.sim.panel_sound_choice, 1);
        assert_eq!(rt.sim.panel_music_choice, 0);

        // Open ControlPanel and apply a web UI device/music patch -> panel radio buttons + telemetry update
        rt.sim.state.mode = GameMode::ControlPanel {
            stack: vec![(ck4_sim::types::ControlCard::Main, 0)],
            ingame: false,
            dirty: false,
            return_to: ck4_sim::types::ControlReturn::Attract { cycle_step: 0 },
            dialog: None,
            editing_slot: None,
            edit_cursor: None,
            flash_tick: 0,
            sound_choice: 1,
            music_choice: 0,
            two_button_firing: false,
            fix_jerky: false,
            svga_compat: false,
        };
        rt.apply_audio_patch(AudioConfigPatch {
            sfx_mode: Some(SfxMode::AdLib),
            music_enabled: Some(true),
            ..Default::default()
        });
        assert_eq!(rt.sim.panel_sound_choice, 2);
        assert_eq!(rt.sim.panel_music_choice, 1);
        match rt.sim.state.mode {
            GameMode::ControlPanel {
                sound_choice,
                music_choice,
                ..
            } => {
                assert_eq!(sound_choice, 2);
                assert_eq!(music_choice, 1);
            }
            ref other => panic!("Expected ControlPanel, got {other:?}"),
        }
        let tel = rt.telemetry();
        assert_eq!(tel.sfx_mode, "adlib");
        assert!(tel.music_enabled);
    }

    #[test]
    fn typed_chars_dropped_while_paused_or_rewinding_and_bounded() {
        let mut rt = runtime();
        rt.paused = true;
        for ch in ['a', 'b', 'c'] {
            rt.queue_typed_char(ch);
            rt.step_and_render(
                0.02,
                InputState {
                    typed_char: Some(ch),
                    any_key: true,
                    ..Default::default()
                },
                false,
            );
        }
        assert!(
            rt.pending_typed_chars.is_empty() && !rt.pending_any_key,
            "Paused runtime must drop typed keys and any_key"
        );

        // Resume into HighScores name entry with pre-filled typing -> queued chars must not replay stale pause keys
        rt.paused = false;
        rt.rewinding = true;
        for ch in ['x', 'y', 'z'] {
            rt.queue_typed_char(ch);
            rt.step_and_render(
                0.02,
                InputState {
                    typed_char: Some(ch),
                    any_key: true,
                    ..Default::default()
                },
                true,
            );
        }
        assert!(
            rt.pending_typed_chars.is_empty() && !rt.pending_any_key,
            "Rewinding runtime must drop typed keys and any_key"
        );

        // Queue capacity must be bounded by MAX_PENDING_TYPED_CHARS while running
        rt.rewinding = false;
        for i in 0..100 {
            rt.queue_typed_char((b'A' + (i % 26) as u8) as char);
        }
        assert_eq!(rt.pending_typed_chars.len(), MAX_PENDING_TYPED_CHARS);
    }

    #[test]
    fn sim_and_mixer_stay_synced_after_load_rewind_and_hot_swap() {
        let game_dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../game");
        let maps_bytes = std::fs::read(game_dir.join("GAMEMAPS.CK4")).unwrap();

        let mut rt = runtime();
        rt.warp(1, Difficulty::Normal);
        rt.sim.state.mode = GameMode::PlayingLevel;
        let saved_json = rt.sim.save_state_json().unwrap();
        for _ in 0..8 {
            rt.sim.step(&rt.assets, InputState::default());
        }
        assert!(!rt.sim.rewind.is_empty());

        // Switch audio device to PC Speaker
        rt.apply_audio_patch(AudioConfigPatch {
            sfx_mode: Some(SfxMode::PcSpeaker),
            ..Default::default()
        });
        assert_eq!(rt.sim.state.sfx_device, 1);

        // Rewind through step_and_render keeps sim.sfx_device == 1
        rt.step_and_render(0.05, InputState::default(), true);
        assert_eq!(rt.mixer.config().sfx_mode, SfxMode::PcSpeaker);
        assert_eq!(rt.sim.state.sfx_device, 1);

        // Load saved JSON created under AdLib -> sim & mixer stay PC Speaker (1)
        rt.load_state_json(&saved_json).unwrap();
        assert_eq!(rt.mixer.config().sfx_mode, SfxMode::PcSpeaker);
        assert_eq!(rt.sim.state.sfx_device, 1);

        // hot_swap_gamemaps while in TitleScreen re-inits GameState -> still resyncs sfx_device == 1!
        rt.sim.play_intro_sequence(&rt.assets);
        rt.hot_swap_gamemaps(&maps_bytes).unwrap();
        assert_eq!(rt.mixer.config().sfx_mode, SfxMode::PcSpeaker);
        assert_eq!(rt.sim.state.sfx_device, 1);
    }
}
