use crate::plugin::Keen4Plugin;
use crate::runtime::{
    install_runtime, set_global_audio_sample_rate, KeyBindings, ENGINE,
};
use bevy::prelude::*;
use bevy::window::WindowPlugin;
use ck4_formats::{Keen4Assets, OFFICIAL_SONG_NAMES};
use ck4_sim::{AssistSettings, CheatFlags, DebugOverlays, Difficulty, DisplayConfig};
use ck4_sim::hd::GfxMode;
use serde::{Deserialize, Serialize};
use std::sync::atomic::{AtomicBool, Ordering};
use wasm_bindgen::prelude::*;

static BEVY_STARTED: AtomicBool = AtomicBool::new(false);

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct InitMetadata {
    levels: Vec<ck4_formats::LevelTextEntry>,
    song_names: Vec<String>,
    intro_story: String,
    sprite_count: usize,
    tile16_count: usize,
    tile16m_count: usize,
}

#[wasm_bindgen]
pub fn init_engine(exe: &[u8], ega: &[u8], maps: &[u8], audio: &[u8]) -> Result<String, JsValue> {
    let assets = Keen4Assets::from_bytes(exe, ega, maps, audio)
        .map_err(|e| JsValue::from_str(&e.0))?;

    let meta = InitMetadata {
        levels: assets.strings.levels.clone(),
        song_names: OFFICIAL_SONG_NAMES.iter().map(|s| (*s).to_string()).collect(),
        intro_story: assets.strings.intro_story.clone(),
        sprite_count: assets.ega.sprites.len(),
        tile16_count: assets.ega.tile16.len(),
        tile16m_count: assets.ega.tile16m.len(),
    };

    install_runtime(assets).map_err(|e| JsValue::from_str(&e))?;

    serde_json::to_string(&meta).map_err(|e| JsValue::from_str(&e.to_string()))
}

#[wasm_bindgen]
pub fn start_bevy_app(canvas_selector: &str) {
    if BEVY_STARTED.swap(true, Ordering::SeqCst) {
        return;
    }
    App::new()
        .add_plugins(DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window {
                title: "ORACLE PLAY // CK4".to_string(),
                canvas: Some(canvas_selector.to_string()),
                fit_canvas_to_parent: true,
                prevent_default_event_handling: false,
                ..default()
            }),
            ..default()
        }))
        .add_plugins(Keen4Plugin)
        .run();
}

#[wasm_bindgen]
pub fn hot_swap_gamemaps(maps: &[u8]) -> Result<(), JsValue> {
    let mut guard = ENGINE
        .lock()
        .map_err(|_| JsValue::from_str("Engine lock failed"))?;
    let rt = guard
        .as_mut()
        .ok_or_else(|| JsValue::from_str("Engine not initialized"))?;
    rt.hot_swap_gamemaps(maps)
        .map_err(|e| JsValue::from_str(&e))
}

#[wasm_bindgen]
pub fn render_audio_samples(out: &mut [f32]) {
    if let Ok(mut guard) = ENGINE.try_lock() {
        if let Some(rt) = guard.as_mut() {
            rt.mixer.render_stereo(out);
            return;
        }
    }
    out.fill(0.0);
}

#[wasm_bindgen]
pub fn get_telemetry_json() -> String {
    let Ok(guard) = ENGINE.lock() else {
        return "{}".to_string();
    };
    match guard.as_ref() {
        Some(rt) => serde_json::to_string(&rt.telemetry()).unwrap_or_else(|_| "{}".to_string()),
        None => "{}".to_string(),
    }
}

#[wasm_bindgen]
pub fn set_virtual_input(mask: u16) {
    if let Ok(mut guard) = ENGINE.lock() {
        if let Some(rt) = guard.as_mut() {
            rt.set_virtual_input(mask);
        }
    }
}

#[wasm_bindgen]
pub fn set_keyboard_capture(enabled: bool) {
    if let Ok(mut guard) = ENGINE.lock() {
        if let Some(rt) = guard.as_mut() {
            rt.keyboard_capture = enabled;
        }
    }
}

#[wasm_bindgen]
pub fn set_key_bindings_json(json: &str) -> Result<(), JsValue> {
    let bindings: KeyBindings =
        serde_json::from_str(json).map_err(|e| JsValue::from_str(&e.to_string()))?;
    if let Ok(mut guard) = ENGINE.lock() {
        if let Some(rt) = guard.as_mut() {
            rt.bindings = bindings;
        }
    }
    Ok(())
}

#[wasm_bindgen]
pub fn set_display_config_json(json: &str) -> Result<(), JsValue> {
    let cfg: DisplayConfig =
        serde_json::from_str(json).map_err(|e| JsValue::from_str(&e.to_string()))?;
    if let Ok(mut guard) = ENGINE.lock() {
        if let Some(rt) = guard.as_mut() {
            rt.set_display(cfg);
        }
    }
    Ok(())
}

#[wasm_bindgen]
pub fn set_audio_config_json(json: &str) -> Result<(), JsValue> {
    let patch: ck4_audio::AudioConfigPatch =
        serde_json::from_str(json).map_err(|e| JsValue::from_str(&e.to_string()))?;
    if let Ok(mut guard) = ENGINE.lock() {
        if let Some(rt) = guard.as_mut() {
            rt.apply_audio_patch(patch);
        }
    }
    Ok(())
}

/// `song >= 0` forces that song; `song < 0` clears the force and goes back to
/// the song the game currently wants. Repeating the current setting is a no-op
/// (the web UI re-applies it after every audio settings change).
#[wasm_bindgen]
pub fn set_force_song(song: i32) {
    if let Ok(mut guard) = ENGINE.lock() {
        if let Some(rt) = guard.as_mut() {
            let forced = usize::try_from(song).ok();
            rt.set_force_song(forced);
        }
    }
}

/// Sets the output sample rate of `render_audio_samples` to the browser
/// AudioContext's rate. Rates outside 8000..=192000 are ignored; an unchanged
/// rate is a no-op. Changing it restarts the current song.
#[wasm_bindgen]
pub fn set_audio_sample_rate(rate: u32) {
    set_global_audio_sample_rate(rate);
}

#[wasm_bindgen]
pub fn set_cheats_json(json: &str) -> Result<(), JsValue> {
    let cheats: CheatFlags =
        serde_json::from_str(json).map_err(|e| JsValue::from_str(&e.to_string()))?;
    if let Ok(mut guard) = ENGINE.lock() {
        if let Some(rt) = guard.as_mut() {
            rt.set_cheats(cheats);
        }
    }
    Ok(())
}

#[wasm_bindgen]
pub fn set_assist_json(json: &str) -> Result<(), JsValue> {
    let assist: AssistSettings =
        serde_json::from_str(json).map_err(|e| JsValue::from_str(&e.to_string()))?;
    if let Ok(mut guard) = ENGINE.lock() {
        if let Some(rt) = guard.as_mut() {
            rt.set_assist(assist);
        }
    }
    Ok(())
}

#[wasm_bindgen]
pub fn set_debug_json(json: &str) -> Result<(), JsValue> {
    let debug: DebugOverlays =
        serde_json::from_str(json).map_err(|e| JsValue::from_str(&e.to_string()))?;
    if let Ok(mut guard) = ENGINE.lock() {
        if let Some(rt) = guard.as_mut() {
            rt.set_debug(debug);
        }
    }
    Ok(())
}

#[wasm_bindgen]
pub fn set_playback_state(paused: bool, speed: f32, rewinding: bool) {
    if let Ok(mut guard) = ENGINE.lock() {
        if let Some(rt) = guard.as_mut() {
            rt.paused = paused;
            rt.set_speed(speed);
            rt.rewinding = rewinding;
        }
    }
}

#[wasm_bindgen]
pub fn step_single_frame() {
    if let Ok(mut guard) = ENGINE.lock() {
        if let Some(rt) = guard.as_mut() {
            rt.paused = true;
            rt.single_step_pending = true;
        }
    }
}

#[wasm_bindgen]
pub fn warp_to_level(map_idx: usize, difficulty: u8) {
    if let Ok(mut guard) = ENGINE.lock() {
        if let Some(rt) = guard.as_mut() {
            rt.warp(map_idx, Difficulty::from_u8(difficulty));
        }
    }
}

#[wasm_bindgen]
pub fn start_new_game(difficulty: u8) {
    if let Ok(mut guard) = ENGINE.lock() {
        if let Some(rt) = guard.as_mut() {
            rt.start_new_game(Difficulty::from_u8(difficulty));
        }
    }
}

#[wasm_bindgen]
pub fn return_to_world_map() {
    if let Ok(mut guard) = ENGINE.lock() {
        if let Some(rt) = guard.as_mut() {
            rt.sim.return_to_world_map(&rt.assets);
            rt.drain_audio();
            rt.dirty_frame = true;
        }
    }
}

#[wasm_bindgen]
pub fn grant_cheat_items() {
    if let Ok(mut guard) = ENGINE.lock() {
        if let Some(rt) = guard.as_mut() {
            rt.sim.grant_all_cheat_items();
            rt.drain_audio();
        }
    }
}

#[wasm_bindgen]
pub fn win_current_level() {
    if let Ok(mut guard) = ENGINE.lock() {
        if let Some(rt) = guard.as_mut() {
            rt.sim.complete_current_level(&rt.assets);
            rt.drain_audio();
            rt.dirty_frame = true;
        }
    }
}

#[wasm_bindgen]
pub fn open_status_screen() {
    if let Ok(mut guard) = ENGINE.lock() {
        if let Some(rt) = guard.as_mut() {
            rt.sim.open_status_screen();
            rt.drain_audio();
            rt.dirty_frame = true;
        }
    }
}

#[wasm_bindgen]
pub fn open_help_screens() {
    if let Ok(mut guard) = ENGINE.lock() {
        if let Some(rt) = guard.as_mut() {
            rt.sim.open_help_viewer(&rt.assets, None);
            rt.drain_audio();
            rt.dirty_frame = true;
        }
    }
}

#[wasm_bindgen]
pub fn open_paddle_war() {
    if let Ok(mut guard) = ENGINE.lock() {
        if let Some(rt) = guard.as_mut() {
            rt.sim.open_paddle_war();
            rt.drain_audio();
            rt.dirty_frame = true;
        }
    }
}

#[wasm_bindgen]
pub fn open_high_scores() {
    if let Ok(mut guard) = ENGINE.lock() {
        if let Some(rt) = guard.as_mut() {
            rt.sim.open_high_scores(&rt.assets);
            rt.drain_audio();
            rt.dirty_frame = true;
        }
    }
}

#[wasm_bindgen]
pub fn play_intro_sequence() {
    if let Ok(mut guard) = ENGINE.lock() {
        if let Some(rt) = guard.as_mut() {
            rt.sim.play_intro_sequence(&rt.assets);
            rt.drain_audio();
            rt.dirty_frame = true;
        }
    }
}

#[wasm_bindgen]
pub fn play_demo(demo_idx: usize) {
    if let Ok(mut guard) = ENGINE.lock() {
        if let Some(rt) = guard.as_mut() {
            rt.sim.play_demo(&rt.assets, demo_idx);
            rt.drain_audio();
            rt.dirty_frame = true;
        }
    }
}

#[wasm_bindgen]
pub fn save_state_json() -> Result<String, JsValue> {
    let guard = ENGINE
        .lock()
        .map_err(|_| JsValue::from_str("Engine lock failed"))?;
    let rt = guard
        .as_ref()
        .ok_or_else(|| JsValue::from_str("Engine not initialized"))?;
    rt.sim
        .save_state_json()
        .map_err(|e| JsValue::from_str(&e.to_string()))
}

#[wasm_bindgen]
pub fn load_state_json(json: &str) -> Result<(), JsValue> {
    let mut guard = ENGINE
        .lock()
        .map_err(|_| JsValue::from_str("Engine lock failed"))?;
    let rt = guard
        .as_mut()
        .ok_or_else(|| JsValue::from_str("Engine not initialized"))?;
    rt.load_state_json(json)
        .map_err(|e| JsValue::from_str(&e))?;
    Ok(())
}

/// Returns `[w_lo, w_hi, h_lo, h_hi, ...rgba]` for save-state PNG capture.
#[wasm_bindgen]
pub fn capture_thumbnail_rgba() -> Vec<u8> {
    let Ok(guard) = ENGINE.lock() else {
        return Vec::new();
    };
    let Some(rt) = guard.as_ref() else {
        return Vec::new();
    };
    let w = rt.last_w as u16;
    let h = rt.last_h as u16;
    let mut out = Vec::with_capacity(4 + rt.last_fb.len());
    out.extend_from_slice(&w.to_le_bytes());
    out.extend_from_slice(&h.to_le_bytes());
    out.extend_from_slice(&rt.last_fb);
    out
}

// ---------------------------------------------------------------------------------------------
// HD graphics
// ---------------------------------------------------------------------------------------------

/// Payload of `set_gfx_json`; a missing field keeps its current value.
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct GfxConfigJson {
    mode: Option<GfxMode>,
    /// Divider position as a fraction of the canvas width, 0..=1.
    split: Option<f32>,
    highlight_fallbacks: Option<bool>,
}

/// `{"mode":"ega"|"hd"|"split","split":0..1,"highlightFallbacks":bool}`.
#[wasm_bindgen]
pub fn set_gfx_json(json: &str) -> Result<(), JsValue> {
    let cfg: GfxConfigJson =
        serde_json::from_str(json).map_err(|e| JsValue::from_str(&e.to_string()))?;
    if let Ok(mut guard) = ENGINE.lock() {
        if let Some(rt) = guard.as_mut() {
            let mode = cfg.mode.unwrap_or(rt.hd.requested_mode);
            let split = cfg.split.unwrap_or(rt.hd.split);
            let highlight = cfg.highlight_fallbacks.unwrap_or(rt.hd.highlight_fallbacks);
            rt.set_gfx(mode, split, highlight);
        }
    }
    Ok(())
}

/// Moves the split divider (fraction of the canvas width, 0..=1).
#[wasm_bindgen]
pub fn set_gfx_split(split: f32) {
    if let Ok(mut guard) = ENGINE.lock() {
        if let Some(rt) = guard.as_mut() {
            rt.set_gfx_split(split);
        }
    }
}

/// Effective and requested mode, pack, picture rectangle, snapped divider and timings.
#[wasm_bindgen]
pub fn get_gfx_state_json() -> String {
    let Ok(guard) = ENGINE.lock() else {
        return "{}".to_string();
    };
    match guard.as_ref() {
        Some(rt) => rt.gfx_state_json(),
        None => "{}".to_string(),
    }
}

/// Loads the built-in hue-shifted debug pack at `scale` (clamped to 2..=6).
#[wasm_bindgen]
pub fn hd_debug_pack(scale: u32) {
    if let Ok(mut guard) = ENGINE.lock() {
        if let Some(rt) = guard.as_mut() {
            rt.hd_debug_pack(scale as usize);
        }
    }
}

/// Unloads the HD pack; the picture goes back to EGA.
#[wasm_bindgen]
pub fn hd_pack_unload() {
    if let Ok(mut guard) = ENGINE.lock() {
        if let Some(rt) = guard.as_mut() {
            rt.hd_unload();
        }
    }
}

/// Runs `f` on the engine, or returns `none` when there is no engine.
fn with_engine<T>(none: T, f: impl FnOnce(&mut crate::runtime::EngineRuntime) -> T) -> T {
    match ENGINE.lock() {
        Ok(mut guard) => match guard.as_mut() {
            Some(rt) => f(rt),
            None => none,
        },
        Err(_) => none,
    }
}

const NO_ENGINE_MESSAGES: &str =
    r#"{"messages":[{"severity":"error","code":"no-engine","file":"","text":"the game is not loaded"}]}"#;

/// Starts loading a pack from the text of `pack.json` (empty when there is none), aborting any
/// load in progress. Returns `{"messages":[{"severity","code","file","text"}]}`.
#[wasm_bindgen]
pub fn hd_pack_begin(manifest_json: &str) -> String {
    with_engine(NO_ENGINE_MESSAGES.to_string(), |rt| rt.hd_pack_begin(manifest_json))
}

/// Adds or replaces one pack file (path relative to the pack root): in the pack being loaded,
/// else as a live edit of the committed pack. Returns `{"messages":[...]}`.
#[wasm_bindgen]
pub fn hd_pack_put_file(path: &str, bytes: &[u8]) -> String {
    with_engine(NO_ENGINE_MESSAGES.to_string(), |rt| rt.hd_pack_put_file(path, bytes))
}

/// Removes one pack file (same routing as `hd_pack_put_file`). Returns `{"messages":[...]}`.
#[wasm_bindgen]
pub fn hd_pack_remove_file(path: &str) -> String {
    with_engine(NO_ENGINE_MESSAGES.to_string(), |rt| rt.hd_pack_remove_file(path))
}

/// Makes the pack being loaded the shown pack. Returns the report:
/// `{"name","author","scale","coverage":{class:{"replaced","total"}},"decodedBytes","messages"}`.
#[wasm_bindgen]
pub fn hd_pack_commit() -> String {
    with_engine(NO_ENGINE_MESSAGES.to_string(), |rt| rt.hd_pack_commit())
}

/// Drops the pack being loaded; the shown pack stays.
#[wasm_bindgen]
pub fn hd_pack_abort() {
    with_engine((), |rt| rt.hd_pack_abort())
}

/// Report of the committed pack (shape as `hd_pack_commit`), or `null`.
#[wasm_bindgen]
pub fn hd_report_json() -> String {
    with_engine("null".to_string(), |rt| rt.hd_report_json())
}

/// Assets under a canvas point in CSS pixels, top-most first:
/// `{"items":[{"class","index","chunk","replaced","file","sheet":{"file","col","row"}|null,
/// "localX","localY"}],"x","y"}`.
#[wasm_bindgen]
pub fn hd_pick_json(x: f32, y: f32) -> String {
    with_engine(r#"{"items":[],"x":-1,"y":-1}"#.to_string(), |rt| rt.hd_pick_json(x, y))
}
