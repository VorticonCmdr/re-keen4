use bevy::prelude::KeyCode;
use ck4_audio::{AudioConfig, AudioMixer};
use ck4_formats::Keen4Assets;
use ck4_sim::{
    render_frame, AspectMode, AssistSettings, CheatFlags, DebugOverlays, Difficulty, DisplayConfig,
    GameMode, InputState, KeenSim, SoundEvent, TelemetrySnapshot, MAX_REWIND_SNAPSHOTS,
};
use serde::{Deserialize, Serialize};
use std::sync::{Arc, Mutex};

pub static ENGINE: Mutex<Option<EngineRuntime>> = Mutex::new(None);

/// Upper bound on simulation ticks run per rendered frame.
const MAX_STEPS_PER_FRAME: u32 = 6;

/// The title screen's song (the sim requests it on the first title-screen tick).
const TITLE_SONG: usize = 5;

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
}

impl EngineRuntime {
    pub fn new(assets: Keen4Assets) -> Self {
        let mut sim = KeenSim::new(&assets);
        let mut mixer = AudioMixer::new(Arc::clone(&assets.audio));
        mixer.start_song(Some(TITLE_SONG));
        let mut last_fb = Vec::new();
        let (last_w, last_h) = render_frame(&sim, &assets, &mut last_fb);
        sim.sound_queue.clear();

        Self {
            assets,
            sim,
            mixer,
            bindings: KeyBindings::default(),
            virtual_input_mask: 0,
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
        }
    }

    pub fn step_and_render(&mut self, dt_secs: f32, input: InputState, want_rewind: bool) {
        if dt_secs > 0.0 {
            let inst_fps = (1.0 / dt_secs).clamp(1.0, 240.0);
            self.fps += (inst_fps - self.fps) * 0.1;
        }

        let rewind_active = self.rewinding || want_rewind;
        let clamped_dt = dt_secs.min(0.05);

        if rewind_active {
            self.tick_acc += clamped_dt * 32.0;
            while self.tick_acc >= 1.0 {
                self.tick_acc -= 1.0;
                self.sim.step_rewind(&self.assets);
                self.dirty_frame = true;
            }
            // step_rewind queues music changes when the restored snapshot is on another map.
            self.drain_audio();
        } else if self.paused {
            if self.single_step_pending {
                self.single_step_pending = false;
                self.sim.step(&self.assets, input);
                self.drain_audio();
                self.dirty_frame = true;
            }
        } else {
            let spd = self.speed.clamp(0.25, 4.0);
            self.tick_acc += clamped_dt * 70.0 * spd;
            let mut steps = 0;
            while self.tick_acc >= 1.0 && steps < MAX_STEPS_PER_FRAME {
                self.tick_acc -= 1.0;
                self.sim.step(&self.assets, input);
                steps += 1;
                self.dirty_frame = true;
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
                SoundEvent::SetMusic(song) => {
                    if self.force_song.is_none() {
                        self.mixer.start_song(song);
                    }
                }
            }
        }
    }

    /// Song the game itself wants right now (ignoring any forced song).
    fn desired_song(&self) -> Option<usize> {
        self.sim.current_song().or_else(|| {
            // Before the first title-screen tick the sim has not requested a song yet,
            // but the runtime already plays the title song (see `new`).
            matches!(self.sim.state.mode, GameMode::TitleScreen).then_some(TITLE_SONG)
        })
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
                self.mixer.start_song(want);
            }
        }
    }

    pub fn telemetry(&self) -> TelemetrySnapshot {
        let mode_str = match &self.sim.state.mode {
            GameMode::TitleScreen => "title-screen",
            GameMode::LevelIntro { .. } => "level-intro",
            GameMode::WorldMap => "world-map",
            GameMode::PlayingLevel => "playing-level",
            GameMode::LevelComplete { .. } => "level-complete",
            GameMode::PlayerDying { .. } => "player-dying",
            GameMode::Dialog { .. } => "dialog",
            GameMode::GameOver => "game-over",
        };
        let (dialog_title, dialog_body) = match &self.sim.state.mode {
            GameMode::Dialog { title, body, .. } => (Some(title.clone()), Some(body.clone())),
            _ => (None, None),
        };
        let map_index = self.sim.state.current_map;
        let map_name = self
            .assets
            .strings
            .levels
            .get(map_index)
            .map(|l| l.name.clone())
            .unwrap_or_else(|| format!("Map {map_index}"));
        let hovered_world_name = self.sim.state.hovered_world_level.and_then(|idx| {
            self.assets.strings.levels.get(idx).map(|l| l.name.clone())
        });

        TelemetrySnapshot {
            mode: mode_str.to_string(),
            difficulty: self.sim.state.difficulty,
            map_index,
            map_name,
            score: self.sim.state.score,
            lives: self.sim.state.lives,
            ammo: self.sim.state.ammo,
            drops: self.sim.state.drops,
            gems: self.sim.state.gems,
            council_rescued: self.sim.state.council_rescued,
            completed_levels: self.sim.state.completed_levels.to_vec(),
            has_wetsuit: self.sim.state.has_wetsuit,
            keen_x: if map_index == 0 { self.sim.state.world_x } else { self.sim.state.keen.x },
            keen_y: if map_index == 0 { self.sim.state.world_y } else { self.sim.state.keen.y },
            keen_action: self.sim.state.keen.action,
            active_actors: self.sim.state.actors.iter().filter(|a| a.active).count(),
            song_index: self.mixer.current_song(),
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

    pub fn set_audio(&mut self, cfg: AudioConfig) {
        self.mixer.set_config(cfg);
    }

    pub fn set_cheats(&mut self, cheats: CheatFlags) {
        self.sim.cheats = cheats;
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
        assert_eq!(rt.mixer.current_song(), Some(TITLE_SONG));

        // Clearing when nothing is forced changes nothing (title music keeps playing).
        rt.set_force_song(None);
        assert_eq!(rt.mixer.current_song(), Some(TITLE_SONG));

        rt.set_force_song(Some(2));
        assert_eq!(rt.mixer.current_song(), Some(2));
        advance_music(&mut rt);
        let pos = rt.mixer.music_position();
        assert!(pos > 1, "music should have advanced");
        // Re-applying the same force (as the web UI does after each volume change) must not restart.
        rt.set_force_song(Some(2));
        assert_eq!(rt.mixer.music_position(), pos, "same forced song must not restart");

        // Clearing on the title screen goes back to the title song, not the world-map song.
        rt.set_force_song(None);
        assert_eq!(rt.force_song, None);
        assert_eq!(rt.mixer.current_song(), Some(TITLE_SONG));

        // After the first title tick the sim's own song is used.
        rt.step_and_render(1.0 / 70.0, InputState::default(), false);
        assert_eq!(rt.sim.current_song(), Some(TITLE_SONG));
        rt.set_force_song(Some(0));
        rt.set_force_song(None);
        assert_eq!(rt.mixer.current_song(), Some(TITLE_SONG));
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
        // At 4x speed a clamped 50 ms frame needs 14 ticks, above the cap of 6.
        rt.speed = 4.0;
        // Many long frames in a row: each runs at most the cap and leaves < 1 tick behind.
        for _ in 0..20 {
            rt.step_and_render(1.0, InputState::default(), false);
            assert!(rt.tick_acc < 1.0, "tick_acc = {}", rt.tick_acc);
        }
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
}
