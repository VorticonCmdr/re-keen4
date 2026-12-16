use bevy::platform::time::Instant;
use bevy::prelude::KeyCode;
use ck4_audio::{AudioConfig, AudioConfigPatch, AudioMixer, SfxMode};
use ck4_formats::Keen4Assets;
use ck4_sim::{
    render_frame, AspectMode, AssistSettings, CheatFlags, DebugOverlays, Difficulty, DisplayConfig,
    GameMode, InputState, KeenSim, SoundEvent, TelemetrySnapshot, MAX_REWIND_SNAPSHOTS,
};
use ck4_hd::loader::{canonical_file, chunk_of, ref_class, Message, PackLoader, Severity};
use ck4_hd::packdir::sheet_layout;
use ck4_sim::hd::{pick_frame, render_frame_hd, GfxMode, HdPack, HdRenderOpts, PickItem};
use serde::{Deserialize, Serialize};
use std::collections::VecDeque;
use std::sync::atomic::{AtomicU32, AtomicU64, Ordering};
use std::sync::{Arc, Mutex};

pub static ENGINE: Mutex<Option<EngineRuntime>> = Mutex::new(None);
static LAST_AUDIO_SAMPLE_RATE: AtomicU32 = AtomicU32::new(ck4_audio::SAMPLE_RATE);
/// Process-wide frame counter: every rendered frame gets a fresh serial, also across
/// `install_runtime`, so the plugin's upload gate never mistakes a new runtime's frame for
/// one it already uploaded.
static FRAME_SERIAL: AtomicU64 = AtomicU64::new(0);

fn next_frame_serial() -> u64 {
    FRAME_SERIAL.fetch_add(1, Ordering::Relaxed) + 1
}

/// Render-relevant summary of a sim state in which a tic may leave the picture unchanged, or
/// `None` when every tic must re-render.
///
/// In the play-loop modes (world map, level, demo) only the play loop draws: one frame every
/// `MINTICS`/`DEMOTICS` tics. The tics in between only count time, latch input and step the
/// palette fade; they can also switch mode (menus, dialogs, next demo). So a tic that did not
/// run the play loop and left this key (mode with the demo's tic phase blanked, which the
/// renderer does not read, plus the fade level) as it was leaves the picture unchanged.
/// Checked by `quiet_tics_render_identical_frames`.
fn quiet_key(state: &ck4_sim::GameState) -> Option<(GameMode, u8)> {
    let mode = match &state.mode {
        GameMode::WorldMap | GameMode::PlayingLevel => state.mode.clone(),
        GameMode::DemoPlayback {
            demo_idx,
            offset,
            count_left,
            current_byte,
            phase: _,
            demo_done,
            cycle_step,
        } => GameMode::DemoPlayback {
            demo_idx: *demo_idx,
            offset: *offset,
            count_left: *count_left,
            current_byte: *current_byte,
            phase: 0,
            demo_done: *demo_done,
            cycle_step: *cycle_step,
        },
        _ => return None,
    };
    Some((mode, state.fade_level))
}

/// `a == b`, a word at a time: the `memcmp` behind slice equality goes byte by byte in wasm,
/// which costs several ms on a 15 MB HD frame.
fn same_bytes(a: &[u8], b: &[u8]) -> bool {
    if a.len() != b.len() {
        return false;
    }
    let (ac, ar) = a.as_chunks::<64>();
    let (bc, br) = b.as_chunks::<64>();
    ar == br
        && ac.iter().zip(bc).all(|(x, y)| {
            let mut diff = 0u64;
            for k in 0..8 {
                let w = |c: &[u8; 64]| u64::from_ne_bytes(c[k * 8..k * 8 + 8].try_into().unwrap());
                diff |= w(x) ^ w(y);
            }
            diff == 0
        })
}

/// Installs (or replaces) the global `EngineRuntime`, preserving any configured output sample
/// rate and the graphics settings and HD pack of the runtime it replaces.
pub fn install_runtime(assets: Keen4Assets) -> Result<(), String> {
    let mut guard = ENGINE
        .lock()
        .map_err(|_| "Engine mutex poisoned".to_string())?;
    let old = guard.take();
    let target_rate = old
        .as_ref()
        .map(|rt| rt.mixer.sample_rate())
        .unwrap_or_else(|| LAST_AUDIO_SAMPLE_RATE.load(Ordering::Relaxed));
    LAST_AUDIO_SAMPLE_RATE.store(target_rate, Ordering::Relaxed);
    let mut rt = EngineRuntime::new(assets);
    rt.mixer.set_sample_rate(target_rate);
    if let Some(old) = old {
        rt.adopt_gfx(old.hd);
    }
    *guard = Some(rt);
    Ok(())
}

/// Checks that every image of `pack` has exactly the size `assets` expects for it.
pub fn pack_fits_assets(pack: &HdPack, assets: &Keen4Assets) -> Result<(), String> {
    for r in pack.refs() {
        if pack.image_for(assets, r).is_none() {
            let got = pack.get(r).map(|i| (i.w, i.h)).unwrap_or((0, 0));
            return Err(match pack.expected_size(assets, r) {
                Some((w, h)) => format!(
                    "HD pack \"{}\" dropped: {} {} is {}x{}, the loaded game data needs {}x{}",
                    pack.name,
                    r.class_name(),
                    r.index(),
                    got.0,
                    got.1,
                    w,
                    h
                ),
                None => format!(
                    "HD pack \"{}\" dropped: {} {} does not exist in the loaded game data",
                    pack.name,
                    r.class_name(),
                    r.index()
                ),
            });
        }
    }
    Ok(())
}

/// A rectangle in CSS pixels relative to the canvas.
#[derive(Debug, Clone, Copy, Default, PartialEq, Serialize)]
pub struct GfxRect {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
}

/// Where the committed HD pack comes from.
pub enum PackSource {
    None,
    /// A pack built in code (the debug pack); not editable file by file.
    Plain(HdPack),
    /// A pack loaded from files; its loader keeps accepting live edits.
    Loaded(Box<PackLoader>),
}

impl PackSource {
    pub fn pack(&self) -> Option<&HdPack> {
        match self {
            PackSource::None => None,
            PackSource::Plain(p) => Some(p),
            PackSource::Loaded(l) => Some(l.pack()),
        }
    }

    pub fn is_none(&self) -> bool {
        matches!(self, PackSource::None)
    }
}

/// The pack that is drawn: the committed one, else the one being loaded (so art shows up as
/// its files arrive).
fn drawn_pack<'a>(live: &'a PackSource, staging: &'a Option<PackLoader>) -> Option<&'a HdPack> {
    live.pack().or_else(|| staging.as_ref().map(|l| l.pack()))
}

/// The loader file edits go to: the one being loaded, else the committed one.
fn edit_target(hd: &mut HdState) -> Option<&mut PackLoader> {
    if let Some(l) = hd.staging.as_mut() {
        return Some(l);
    }
    match &mut hd.live {
        PackSource::Loaded(l) => Some(&mut **l),
        _ => None,
    }
}

/// HD graphics state of the host. Lives here, not in the sim, so saves, rewind and demos never
/// see it.
pub struct HdState {
    /// Committed pack.
    pub live: PackSource,
    /// Pack being loaded file by file (`hd_pack_begin` .. `hd_pack_commit`).
    pub staging: Option<PackLoader>,
    pub requested_mode: GfxMode,
    /// Divider position as a fraction of the canvas width, 0..=1.
    pub split: f32,
    pub highlight_fallbacks: bool,
    /// HD frame, `hd_w x hd_h` RGBA. Only valid when the last render was an HD render.
    pub hd_fb: Vec<u8>,
    pub hd_w: usize,
    pub hd_h: usize,
    /// Scale of `hd_fb` (0 before the first HD render).
    pub scale: usize,
    /// Buffer the next HD render goes into, compared with `hd_fb` before it replaces it.
    hd_spare: Vec<u8>,
    /// Serial of the current frame (EGA and HD alike): bumped only when a render produced a
    /// picture that differs from the current one (see `EngineRuntime::render_now`).
    pub frame_serial: u64,
    /// The next render gets a new serial even if its pixels are unchanged (graphics settings
    /// or pack changed).
    force_new_frame: bool,
    /// Renders whose picture was byte-identical to the current one (no new serial, no upload).
    pub unchanged_renders: u64,
    pub render_ms: f32,
    pub copy_ms: f32,
    pub frame_ms: f32,
    /// Picture rectangle and snapped divider, written back by the plugin each frame.
    pub frame_rect: GfxRect,
    pub divider_x: f32,
    /// Human-readable notices (e.g. a pack dropped on re-init), newest last.
    pub notices: Vec<String>,
}

impl Default for HdState {
    fn default() -> Self {
        Self {
            live: PackSource::None,
            staging: None,
            requested_mode: GfxMode::Ega,
            split: 0.5,
            highlight_fallbacks: false,
            hd_fb: Vec::new(),
            hd_w: 0,
            hd_h: 0,
            scale: 0,
            hd_spare: Vec::new(),
            frame_serial: 0,
            force_new_frame: false,
            unchanged_renders: 0,
            render_ms: 0.0,
            copy_ms: 0.0,
            frame_ms: 0.0,
            frame_rect: GfxRect::default(),
            divider_x: 0.0,
            notices: Vec::new(),
        }
    }
}

impl HdState {
    /// The pack that is drawn (committed, else the one being loaded).
    pub fn pack(&self) -> Option<&HdPack> {
        drawn_pack(&self.live, &self.staging)
    }

    /// Whether a pack is being loaded.
    pub fn loading(&self) -> bool {
        self.staging.is_some()
    }
}

#[derive(Serialize)]
struct MessagesJson<'a> {
    messages: &'a [Message],
}

fn messages_json(messages: &[Message]) -> String {
    serde_json::to_string(&MessagesJson { messages }).unwrap_or_else(|_| "{\"messages\":[]}".into())
}

fn error_message(code: &str, text: &str) -> Message {
    Message::new(Severity::Error, code, "", text)
}

#[derive(Serialize)]
struct PickSheetJson {
    file: String,
    col: usize,
    row: usize,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct PickItemJson {
    class: &'static str,
    index: usize,
    chunk: usize,
    replaced: bool,
    file: String,
    sheet: Option<PickSheetJson>,
    local_x: i32,
    local_y: i32,
}

#[derive(Serialize)]
struct PickJson {
    items: Vec<PickItemJson>,
    x: i32,
    y: i32,
}

fn pick_item_json(item: &PickItem) -> PickItemJson {
    let r = item.asset;
    let class = ref_class(r);
    let sheet = sheet_layout(class).map(|(cols, _, _)| PickSheetJson {
        file: format!("{}.png", class.name()),
        col: r.index() % cols as usize,
        row: r.index() / cols as usize,
    });
    PickItemJson {
        class: r.class_name(),
        index: r.index(),
        chunk: chunk_of(r),
        replaced: item.replaced,
        file: canonical_file(r),
        sheet,
        local_x: item.local_x,
        local_y: item.local_y,
    }
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct GfxStateJson<'a> {
    mode: GfxMode,
    requested_mode: GfxMode,
    pack_loaded: bool,
    loading: bool,
    pack_name: Option<&'a str>,
    scale: usize,
    frame: GfxRect,
    divider_x: f32,
    render_ms: f32,
    copy_ms: f32,
    frame_ms: f32,
    hd_bytes: usize,
}

fn clean_split(f: f32) -> f32 {
    if f.is_finite() {
        f.clamp(0.0, 1.0)
    } else {
        0.5
    }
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
    /// Buffer the next EGA render goes into (see `render_now`).
    ega_spare: Vec<u8>,
    pub last_w: usize,
    pub last_h: usize,
    pub fps: f32,
    pub gamepad_connected: bool,
    pub dirty_frame: bool,
    pub pending_typed_chars: VecDeque<char>,
    pub pending_any_key: bool,
    pub pending_input_latch: InputState,
    pub hd: HdState,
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
        let hd = HdState {
            frame_serial: next_frame_serial(),
            ..HdState::default()
        };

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
            ega_spare: Vec::new(),
            last_w,
            last_h,
            fps: 60.0,
            gamepad_connected: false,
            dirty_frame: true,
            pending_typed_chars: VecDeque::new(),
            pending_any_key: false,
            pending_input_latch: InputState::default(),
            hd,
        }
    }

    // ---------------------------------------------------------------------------------------
    // HD graphics
    // ---------------------------------------------------------------------------------------

    /// Mode actually shown: EGA whenever no pack is drawn.
    pub fn effective_mode(&self) -> GfxMode {
        if self.hd.pack().is_some() {
            self.hd.requested_mode
        } else {
            GfxMode::Ega
        }
    }

    pub fn set_gfx(&mut self, mode: GfxMode, split: f32, highlight_fallbacks: bool) {
        self.hd.requested_mode = mode;
        self.hd.split = clean_split(split);
        self.hd.highlight_fallbacks = highlight_fallbacks;
        self.hd.force_new_frame = true;
        self.dirty_frame = true;
    }

    pub fn set_gfx_split(&mut self, split: f32) {
        self.hd.split = clean_split(split);
        self.dirty_frame = true;
    }

    /// Marks the frame dirty after the drawn pack changed; frees the HD frame when nothing is
    /// drawn any more.
    fn pack_changed(&mut self) {
        if self.hd.pack().is_none() {
            self.hd.hd_fb = Vec::new();
            self.hd.hd_spare = Vec::new();
            self.hd.hd_w = 0;
            self.hd.hd_h = 0;
            self.hd.scale = 0;
        }
        self.hd.force_new_frame = true;
        self.dirty_frame = true;
    }

    /// Replaces the committed pack with a plain one. `None` unloads everything, including a
    /// pack that is being loaded; unloading frees the HD frame.
    pub fn hd_set_pack(&mut self, pack: Option<HdPack>) {
        match pack {
            Some(p) => self.hd.live = PackSource::Plain(p),
            None => {
                self.hd.live = PackSource::None;
                self.hd.staging = None;
            }
        }
        self.pack_changed();
    }

    /// Makes a loaded pack the committed one (desktop `--hd`, tests).
    pub fn hd_set_loader(&mut self, loader: PackLoader) {
        self.hd.live = PackSource::Loaded(Box::new(loader));
        self.pack_changed();
    }

    /// Loads the built-in hue-shifted debug pack (`scale` clamped to 2..=6).
    pub fn hd_debug_pack(&mut self, scale: usize) {
        let pack = HdPack::debug_tint(&self.assets, scale);
        self.hd_set_pack(Some(pack));
    }

    pub fn hd_unload(&mut self) {
        self.hd_set_pack(None);
    }

    /// Starts loading a pack from the text of `pack.json`, aborting any load in progress.
    /// Returns `{"messages":[...]}`.
    pub fn hd_pack_begin(&mut self, manifest_json: &str) -> String {
        let (loader, msgs) = PackLoader::begin(&self.assets, manifest_json);
        self.hd.staging = Some(loader);
        self.pack_changed();
        messages_json(&msgs)
    }

    /// Adds or replaces one pack file, in the pack being loaded or else (a live edit) in the
    /// committed one. Returns `{"messages":[...]}`.
    pub fn hd_pack_put_file(&mut self, path: &str, bytes: &[u8]) -> String {
        let assets = &self.assets;
        let Some(l) = edit_target(&mut self.hd) else {
            return messages_json(&[error_message("no-pack", "no pack is loaded")]);
        };
        let msgs = l.put_file(assets, path, bytes);
        self.pack_changed();
        messages_json(&msgs)
    }

    /// Removes one pack file (same routing as `hd_pack_put_file`).
    pub fn hd_pack_remove_file(&mut self, path: &str) -> String {
        let assets = &self.assets;
        let Some(l) = edit_target(&mut self.hd) else {
            return messages_json(&[error_message("no-pack", "no pack is loaded")]);
        };
        let msgs = l.remove_file(assets, path);
        self.pack_changed();
        messages_json(&msgs)
    }

    /// Makes the pack being loaded the committed one, replacing the old pack. Returns the
    /// report JSON, or `{"messages":[error]}` when no pack is being loaded.
    pub fn hd_pack_commit(&mut self) -> String {
        let Some(loader) = self.hd.staging.take() else {
            return messages_json(&[error_message("not-loading", "no pack is being loaded")]);
        };
        self.hd.live = PackSource::Loaded(Box::new(loader));
        self.pack_changed();
        self.hd_report_json()
    }

    /// Drops the pack being loaded; the committed pack (if any) stays.
    pub fn hd_pack_abort(&mut self) {
        if self.hd.staging.take().is_some() {
            self.pack_changed();
        }
    }

    /// Report of the committed loaded pack (`PackReport` as JSON), or `null`.
    pub fn hd_report_json(&self) -> String {
        match &self.hd.live {
            PackSource::Loaded(l) => serde_json::to_string(&l.report(&self.assets))
                .unwrap_or_else(|_| "null".to_string()),
            _ => "null".to_string(),
        }
    }

    /// Assets under a point given in CSS pixels relative to the canvas, top-most first:
    /// `{"items":[...],"x":lx,"y":ly}` with logical frame coordinates. Empty items outside the
    /// picture (and `x`/`y` -1 before the plugin has reported a picture rectangle).
    pub fn hd_pick_json(&self, x_css: f32, y_css: f32) -> String {
        let r = self.hd.frame_rect;
        let (lx, ly) = if r.w > 0.0 && r.h > 0.0 && x_css.is_finite() && y_css.is_finite() {
            (
                ((x_css - r.x) * self.last_w as f32 / r.w).floor() as i32,
                ((y_css - r.y) * self.last_h as f32 / r.h).floor() as i32,
            )
        } else {
            (-1, -1)
        };
        let items = pick_frame(&self.sim, &self.assets, self.hd.pack(), lx, ly)
            .iter()
            .map(pick_item_json)
            .collect();
        serde_json::to_string(&PickJson { items, x: lx, y: ly })
            .unwrap_or_else(|_| "{\"items\":[]}".to_string())
    }

    /// Takes over mode, split, highlight and packs from a replaced runtime. A pack is dropped
    /// (with a notice) when an image no longer fits this runtime's assets.
    pub fn adopt_gfx(&mut self, old: HdState) {
        self.hd.requested_mode = old.requested_mode;
        self.hd.split = old.split;
        self.hd.highlight_fallbacks = old.highlight_fallbacks;
        self.hd.notices = old.notices;
        let live = match old.live.pack().map(|p| pack_fits_assets(p, &self.assets)) {
            Some(Err(msg)) => {
                bevy::log::warn!("{msg}");
                self.hd.notices.push(msg);
                PackSource::None
            }
            _ => old.live,
        };
        let staging = match old.staging.as_ref().map(|l| pack_fits_assets(l.pack(), &self.assets)) {
            Some(Err(msg)) => {
                bevy::log::warn!("{msg}");
                self.hd.notices.push(msg);
                None
            }
            _ => old.staging,
        };
        self.hd.live = live;
        self.hd.staging = staging;
        self.pack_changed();
    }

    /// Picture rectangle and snapped divider in CSS px, from the plugin.
    pub fn set_gfx_layout(&mut self, frame: GfxRect, divider_x: f32) {
        self.hd.frame_rect = frame;
        self.hd.divider_x = divider_x;
    }

    pub fn gfx_state_json(&self) -> String {
        let pack = self.hd.pack();
        let state = GfxStateJson {
            mode: self.effective_mode(),
            requested_mode: self.hd.requested_mode,
            pack_loaded: pack.is_some(),
            loading: self.hd.loading(),
            pack_name: pack.map(|p| p.name.as_str()),
            scale: pack.map(|p| p.scale).unwrap_or(1),
            frame: self.hd.frame_rect,
            divider_x: self.hd.divider_x,
            render_ms: self.hd.render_ms,
            copy_ms: self.hd.copy_ms,
            frame_ms: self.hd.frame_ms,
            hd_bytes: pack.map(|p| p.decoded_bytes()).unwrap_or(0)
                + self.hd.hd_fb.len()
                + self.hd.hd_spare.len(),
        };
        serde_json::to_string(&state).unwrap_or_else(|_| "{}".to_string())
    }

    /// Renders the current frame: EGA only, or EGA plus HD when HD is shown.
    ///
    /// The new picture is rendered into spare buffers and replaces the current one (with a new
    /// `frame_serial`, which makes the plugin upload it) only when its bytes or size differ, or
    /// the graphics settings or pack changed. A byte-identical render keeps the current buffers
    /// and serial, so the GPU textures, which hold exactly those bytes, need no upload.
    fn render_now(&mut self) {
        let t0 = Instant::now();
        let mode = self.effective_mode();
        let hd = &mut self.hd;
        let mut ega = std::mem::take(&mut self.ega_spare);
        let changed = match drawn_pack(&hd.live, &hd.staging) {
            Some(pack) if mode != GfxMode::Ega => {
                let opts = HdRenderOpts {
                    highlight_fallbacks: hd.highlight_fallbacks,
                };
                let mut hd_new = std::mem::take(&mut hd.hd_spare);
                let info = render_frame_hd(&self.sim, &self.assets, pack, &opts, &mut ega, &mut hd_new);
                let (hd_w, hd_h) = (info.w * info.scale, info.h * info.scale);
                let changed = (info.w, info.h, hd_w, hd_h) != (self.last_w, self.last_h, hd.hd_w, hd.hd_h)
                    || !same_bytes(&ega, &self.last_fb)
                    || !same_bytes(&hd_new, &hd.hd_fb);
                if changed {
                    self.last_w = info.w;
                    self.last_h = info.h;
                    hd.scale = info.scale;
                    hd.hd_w = hd_w;
                    hd.hd_h = hd_h;
                    std::mem::swap(&mut hd.hd_fb, &mut hd_new);
                }
                hd.hd_spare = hd_new;
                changed
            }
            _ => {
                let (w, h) = render_frame(&self.sim, &self.assets, &mut ega);
                let changed = (w, h) != (self.last_w, self.last_h) || !same_bytes(&ega, &self.last_fb);
                if changed {
                    self.last_w = w;
                    self.last_h = h;
                }
                changed
            }
        };
        if changed {
            std::mem::swap(&mut self.last_fb, &mut ega);
        }
        self.ega_spare = ega;
        if changed || hd.force_new_frame {
            hd.frame_serial = next_frame_serial();
            hd.force_new_frame = false;
        } else {
            hd.unchanged_renders += 1;
        }
        hd.render_ms = t0.elapsed().as_secs_f32() * 1000.0;
        self.dirty_frame = false;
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

    /// Runs one 70 Hz sim tic; returns whether the picture can have changed (see `quiet_key`).
    fn tick(&mut self, input: InputState) -> bool {
        let before = quiet_key(&self.sim.state);
        self.sim.step(&self.assets, input);
        before.is_none()
            || self.sim.last_step_ran_play_loop
            || quiet_key(&self.sim.state) != before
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
                if self.tick(step_input) {
                    self.dirty_frame = true;
                }
                steps += 1;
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
            self.render_now();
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

    /// Serialises tests that touch the global `ENGINE`.
    static ENGINE_TEST_LOCK: Mutex<()> = Mutex::new(());

    fn engine_test_lock() -> std::sync::MutexGuard<'static, ()> {
        ENGINE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner())
    }

    fn load_assets() -> Keen4Assets {
        let game_dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../game");
        let read = |n: &str| std::fs::read(game_dir.join(n)).unwrap();
        Keen4Assets::from_bytes(
            &read("KEEN4.EXE"),
            &read("EGAGRAPH.CK4"),
            &read("GAMEMAPS.CK4"),
            &read("AUDIO.CK4"),
        )
        .unwrap()
    }

    fn runtime() -> EngineRuntime {
        EngineRuntime::new(load_assets())
    }

    fn paused_step(rt: &mut EngineRuntime) {
        rt.step_and_render(0.02, InputState::default(), false);
    }

    /// EGA frame and, with a pack, the HD frame of the current state, rendered from scratch.
    fn fresh_render(rt: &EngineRuntime, pack: Option<&HdPack>) -> (Vec<u8>, Vec<u8>) {
        let mut ega = Vec::new();
        let mut hd = Vec::new();
        match pack {
            Some(p) => {
                render_frame_hd(&rt.sim, &rt.assets, p, &HdRenderOpts::default(), &mut ega, &mut hd);
            }
            None => {
                render_frame(&rt.sim, &rt.assets, &mut ega);
            }
        }
        (ega, hd)
    }

    /// Runs `steps` tics; whenever `tick` reports an unchanged picture, a fresh render must
    /// equal the previous one. Returns (quiet tics, changed tics).
    fn walk_gate(
        rt: &mut EngineRuntime,
        pack: Option<&HdPack>,
        steps: usize,
        input: impl Fn(usize) -> InputState,
    ) -> (usize, usize) {
        let mut prev = fresh_render(rt, pack);
        let (mut quiet, mut changed) = (0, 0);
        for i in 0..steps {
            let mode_before = rt.sim.state.mode.clone();
            let now = if rt.tick(input(i)) {
                changed += 1;
                fresh_render(rt, pack)
            } else {
                quiet += 1;
                let now = fresh_render(rt, pack);
                assert!(
                    now == prev,
                    "tic {i}: gate said unchanged but the picture changed ({mode_before:?} -> {:?})",
                    rt.sim.state.mode
                );
                now
            };
            prev = now;
        }
        (quiet, changed)
    }

    #[test]
    fn quiet_tics_render_identical_frames() {
        let assets_rt = runtime();
        let pack = HdPack::debug_tint(&assets_rt.assets, 2);
        drop(assets_rt);
        let walk = |i: usize| InputState {
            right: (i / 140) % 2 == 0,
            left: (i / 140) % 2 == 1,
            jump: i % 50 < 10,
            up: (i / 70) % 4 == 3,
            ..InputState::default()
        };
        for p in [None, Some(&pack)] {
            // Level 1: level intro, fade-in, then walking and jumping.
            let mut rt = runtime();
            rt.warp(1, Difficulty::Normal);
            let (q, c) = walk_gate(&mut rt, p, 600, walk);
            assert!(matches!(rt.sim.state.mode, GameMode::PlayingLevel), "{:?}", rt.sim.state.mode);
            assert!(q >= 200 && c >= 200, "level: quiet {q}, changed {c}");

            // World map, walking about.
            let mut rt = runtime();
            rt.warp(0, Difficulty::Normal);
            let (q, c) = walk_gate(&mut rt, p, 400, |i| InputState {
                down: (i / 100) % 2 == 0,
                up: (i / 100) % 2 == 1,
                right: i % 120 < 40,
                ..InputState::default()
            });
            assert!(q >= 100 && c >= 100, "world map: quiet {q}, changed {c}");

            // Status screen opened and closed from the level (mode switches on quiet tics).
            let mut rt = runtime();
            rt.warp(1, Difficulty::Normal);
            walk_gate(&mut rt, p, 200, |_| InputState::default());
            walk_gate(&mut rt, p, 60, |i| InputState {
                status: i < 3,
                ..InputState::default()
            });
            assert!(
                matches!(rt.sim.state.mode, GameMode::StatusScreen { .. }),
                "{:?}",
                rt.sim.state.mode
            );
            walk_gate(&mut rt, p, 200, |i| InputState {
                start_confirm: i < 3,
                ..InputState::default()
            });
            assert!(matches!(rt.sim.state.mode, GameMode::PlayingLevel), "{:?}", rt.sim.state.mode);
        }

        // Attract sequence up to and through a demo (EGA only; the HD path is covered above).
        let mut rt = runtime();
        let mut n = 0;
        while !matches!(rt.sim.state.mode, GameMode::DemoPlayback { .. }) {
            rt.sim.step(&rt.assets, InputState::default());
            n += 1;
            assert!(n < 40_000, "no demo reached: {:?}", rt.sim.state.mode);
        }
        let (q, c) = walk_gate(&mut rt, None, 700, |_| InputState::default());
        assert!(q >= 200 && c >= 150, "demo: quiet {q}, changed {c}");
        let (q, c) = walk_gate(&mut rt, Some(&pack), 300, |_| InputState::default());
        assert!(q >= 50 && c >= 50, "demo HD: quiet {q}, changed {c}");
    }

    /// Runs `frames` host frames of about one tic each. After every frame the buffers the
    /// plugin uploads from must equal a from-scratch render of the current state, so a frame
    /// that kept its serial (no upload) shows exactly what a full render would. Returns
    /// (renders that kept the serial, frames with a new serial).
    fn walk_uploads(rt: &mut EngineRuntime, frames: usize, input: impl Fn(usize) -> InputState) -> (u64, usize) {
        let (mut kept, mut uploads) = (0, 0);
        for i in 0..frames {
            let serial = rt.hd.frame_serial;
            let unchanged = rt.hd.unchanged_renders;
            rt.step_and_render(1.0 / 70.0, input(i), false);
            kept += rt.hd.unchanged_renders - unchanged;
            if rt.hd.frame_serial != serial {
                uploads += 1;
            }
            let opts = HdRenderOpts {
                highlight_fallbacks: rt.hd.highlight_fallbacks,
            };
            let (mut ega, mut hd) = (Vec::new(), Vec::new());
            match rt.hd.pack() {
                Some(p) if rt.effective_mode() != GfxMode::Ega => {
                    let info = render_frame_hd(&rt.sim, &rt.assets, p, &opts, &mut ega, &mut hd);
                    assert_eq!((info.w * info.scale, info.h * info.scale), (rt.hd.hd_w, rt.hd.hd_h));
                    assert!(hd == rt.hd.hd_fb, "frame {i}: HD buffer is stale ({:?})", rt.sim.state.mode);
                }
                _ => {
                    render_frame(&rt.sim, &rt.assets, &mut ega);
                }
            }
            assert!(ega == rt.last_fb, "frame {i}: EGA buffer is stale ({:?})", rt.sim.state.mode);
        }
        (kept, uploads)
    }

    fn press(f: impl Fn(&mut InputState)) -> impl Fn(usize) -> InputState {
        move |i| {
            let mut inp = InputState::default();
            if i < 3 {
                f(&mut inp);
            }
            inp
        }
    }

    #[test]
    fn same_bytes_matches_slice_equality() {
        let a: Vec<u8> = (0..1000u32).map(|i| (i * 7) as u8).collect();
        assert!(same_bytes(&a, &a.clone()));
        assert!(!same_bytes(&a, &a[..999]));
        for i in [0, 63, 64, 500, 959, 960, 999] {
            let mut b = a.clone();
            b[i] ^= 1;
            assert!(!same_bytes(&a, &b), "byte {i}");
        }
    }

    #[test]
    fn unchanged_frames_skip_the_upload() {
        let idle = |_| InputState::default();
        let in_level = |rt: &mut EngineRuntime| {
            walk_uploads(rt, 300, idle);
            assert!(matches!(rt.sim.state.mode, GameMode::PlayingLevel), "{:?}", rt.sim.state.mode);
        };
        for mode in [GfxMode::Hd, GfxMode::Ega] {
            let mut rt = runtime();
            if mode != GfxMode::Ega {
                rt.hd_debug_pack(2);
            }
            rt.set_gfx(mode, 0.5, false);
            rt.warp(1, Difficulty::Normal);
            in_level(&mut rt);

            // Status screen: slides in, then stands still.
            walk_uploads(&mut rt, 3, press(|i| i.status = true));
            let (kept, up) = walk_uploads(&mut rt, 300, idle);
            assert!(matches!(rt.sim.state.mode, GameMode::StatusScreen { .. }), "{:?}", rt.sim.state.mode);
            assert!(kept >= 200 && up >= 1, "{mode:?} status: kept {kept}, uploads {up}");
            walk_uploads(&mut rt, 200, press(|i| i.start_confirm = true));
            in_level(&mut rt);

            // Control panel (cursor blinks).
            walk_uploads(&mut rt, 3, press(|i| i.escape = true));
            let (kept, up) = walk_uploads(&mut rt, 300, idle);
            assert!(matches!(rt.sim.state.mode, GameMode::ControlPanel { .. }), "{:?}", rt.sim.state.mode);
            assert!(kept >= 200 && up >= 1, "{mode:?} control panel: kept {kept}, uploads {up}");
            rt.warp(1, Difficulty::Normal);
            in_level(&mut rt);

            // Help.
            rt.sim.open_help_viewer(&rt.assets, None);
            rt.dirty_frame = true;
            let (kept, up) = walk_uploads(&mut rt, 300, idle);
            assert!(matches!(rt.sim.state.mode, GameMode::HelpViewer { .. }), "{:?}", rt.sim.state.mode);
            assert!(kept >= 200 && up >= 1, "{mode:?} help: kept {kept}, uploads {up}");

            // Dialog.
            rt.warp(1, Difficulty::Normal);
            in_level(&mut rt);
            rt.sim.state.mode = GameMode::NpcDialog {
                pages: vec![ck4_sim::DialogPage {
                    speaker: ck4_sim::DialogSpeaker::CouncilElder,
                    header: None,
                    body: "Thank you for\nrescuing me!".to_string(),
                    extra_pic: None,
                    wait_tics: 30,
                }],
                page_idx: 0,
                lock_ticks: 0,
                outcome: ck4_sim::DialogOutcome::ResumeLevel,
                music: None,
            };
            rt.dirty_frame = true;
            let (kept, up) = walk_uploads(&mut rt, 300, idle);
            assert!(matches!(rt.sim.state.mode, GameMode::NpcDialog { .. }), "{:?}", rt.sim.state.mode);
            assert!(kept >= 200 && up >= 1, "{mode:?} dialog: kept {kept}, uploads {up}");

            // High scores.
            rt.sim.open_high_scores(&rt.assets);
            rt.dirty_frame = true;
            let (kept, up) = walk_uploads(&mut rt, 300, idle);
            assert!(matches!(rt.sim.state.mode, GameMode::HighScores { .. }), "{:?}", rt.sim.state.mode);
            assert!(kept >= 100 && up >= 1, "{mode:?} high scores: kept {kept}, uploads {up}");
        }
    }

    #[test]
    fn gfx_and_pack_changes_upload_even_with_unchanged_pixels() {
        let mut rt = runtime();
        rt.warp(1, Difficulty::Normal);
        rt.set_gfx(GfxMode::Hd, 0.5, false);
        rt.hd_pack_begin(TEST_MANIFEST);
        rt.hd_pack_commit();
        walk_uploads(&mut rt, 300, |_| InputState::default());
        walk_uploads(&mut rt, 3, press(|i| i.status = true));
        walk_uploads(&mut rt, 300, |_| InputState::default());
        assert!(matches!(rt.sim.state.mode, GameMode::StatusScreen { .. }), "{:?}", rt.sim.state.mode);
        // Static now: a frame keeps its serial.
        let (kept, up) = walk_uploads(&mut rt, 10, |_| InputState::default());
        assert!(kept == 10 && up == 0, "kept {kept}, uploads {up}");

        let changes: [(&str, &mut dyn FnMut(&mut EngineRuntime)); 6] = [
            // Tile 0 (blank, not drawn on the status screen): a new frame all the same.
            ("live edit", &mut |rt| {
                rt.hd_pack_put_file("tile16/0000.png", &tile_png(MAGENTA));
            }),
            ("mode split", &mut |rt| rt.set_gfx(GfxMode::Split, 0.5, false)),
            ("mode hd", &mut |rt| rt.set_gfx(GfxMode::Hd, 0.5, false)),
            ("highlight on", &mut |rt| rt.set_gfx(GfxMode::Hd, 0.5, true)),
            ("highlight off", &mut |rt| rt.set_gfx(GfxMode::Hd, 0.5, false)),
            ("unload", &mut |rt| rt.hd_unload()),
        ];
        for (name, f) in changes {
            f(&mut rt);
            let (_, up) = walk_uploads(&mut rt, 1, |_| InputState::default());
            assert_eq!(up, 1, "{name}: no upload");
            let (kept, up) = walk_uploads(&mut rt, 5, |_| InputState::default());
            assert!(kept == 5 && up == 0, "{name} then static: kept {kept}, uploads {up}");
        }
        assert_eq!(rt.effective_mode(), GfxMode::Ega);
    }

    #[test]
    fn set_gfx_while_paused_rerenders_with_new_serial() {
        let mut rt = runtime();
        rt.paused = true;
        paused_step(&mut rt);
        let s0 = rt.hd.frame_serial;
        assert!(s0 > 0);
        // Paused and nothing changed: no re-render.
        paused_step(&mut rt);
        assert_eq!(rt.hd.frame_serial, s0);

        rt.set_gfx(GfxMode::Split, 0.25, true);
        assert!(rt.dirty_frame);
        assert_eq!(rt.hd.requested_mode, GfxMode::Split);
        assert_eq!(rt.hd.split, 0.25);
        assert!(rt.hd.highlight_fallbacks);
        paused_step(&mut rt);
        assert!(!rt.dirty_frame);
        let s1 = rt.hd.frame_serial;
        assert!(s1 > s0);

        // Moving the divider re-renders, but the pictures are unchanged: no new serial (the
        // plugin lays the divider out every frame).
        rt.set_gfx_split(0.7);
        assert!(rt.dirty_frame);
        paused_step(&mut rt);
        assert_eq!(rt.hd.frame_serial, s1);

        for f in [
            &mut |rt: &mut EngineRuntime| rt.hd_debug_pack(2),
            &mut |rt: &mut EngineRuntime| rt.hd_unload(),
            &mut |rt: &mut EngineRuntime| rt.hd_set_pack(None),
        ] as [&mut dyn FnMut(&mut EngineRuntime); 3]
        {
            let before = rt.hd.frame_serial;
            f(&mut rt);
            assert!(rt.dirty_frame);
            paused_step(&mut rt);
            assert!(rt.hd.frame_serial > before);
        }
        // Split is clamped; NaN falls back to the middle.
        rt.set_gfx_split(3.0);
        assert_eq!(rt.hd.split, 1.0);
        rt.set_gfx_split(f32::NAN);
        assert_eq!(rt.hd.split, 0.5);
    }

    #[test]
    fn hd_without_pack_is_effectively_ega() {
        let mut rt = runtime();
        rt.set_gfx(GfxMode::Hd, 0.5, false);
        assert_eq!(rt.effective_mode(), GfxMode::Ega);
        paused_step(&mut rt);
        assert!(rt.hd.hd_fb.is_empty());
        assert_eq!(rt.last_fb.len(), rt.last_w * rt.last_h * 4);
        let v: serde_json::Value = serde_json::from_str(&rt.gfx_state_json()).unwrap();
        assert_eq!(v["mode"], "ega");
        assert_eq!(v["requestedMode"], "hd");
        assert_eq!(v["packLoaded"], false);
        assert!(v["packName"].is_null());
        assert_eq!(v["scale"], 1);
        for k in ["frame", "dividerX", "renderMs", "copyMs", "frameMs", "hdBytes"] {
            assert!(!v[k].is_null(), "{k}");
        }
        for k in ["x", "y", "w", "h"] {
            assert!(v["frame"][k].is_number(), "frame.{k}");
        }
    }

    #[test]
    fn debug_pack_renders_hd_and_keeps_ega_1x() {
        let mut rt = runtime();
        rt.paused = true;
        paused_step(&mut rt);
        let ega_before = rt.last_fb.clone();
        let (w, h) = (rt.last_w, rt.last_h);

        rt.hd_debug_pack(3);
        rt.set_gfx(GfxMode::Hd, 0.5, false);
        assert_eq!(rt.effective_mode(), GfxMode::Hd);
        paused_step(&mut rt);
        assert_eq!((rt.last_w, rt.last_h), (w, h));
        assert_eq!(rt.last_fb.len(), w * h * 4, "last_fb must stay the 1x EGA frame");
        assert_eq!(rt.last_fb, ega_before, "HD rendering must not change the EGA frame");
        assert_eq!(rt.hd.scale, 3);
        assert_eq!((rt.hd.hd_w, rt.hd.hd_h), (w * 3, h * 3));
        assert_eq!(rt.hd.hd_fb.len(), w * 3 * h * 3 * 4);

        let v: serde_json::Value = serde_json::from_str(&rt.gfx_state_json()).unwrap();
        assert_eq!(v["mode"], "hd");
        assert_eq!(v["packLoaded"], true);
        assert_eq!(v["packName"], "Debug tint 3x");
        assert_eq!(v["scale"], 3);
        assert!(v["hdBytes"].as_u64().unwrap() as usize >= rt.hd.hd_fb.len());

        // Every scale gives (w*S, h*S).
        for s in [2usize, 6] {
            rt.hd_debug_pack(s);
            paused_step(&mut rt);
            assert_eq!(rt.hd.hd_fb.len(), w * s * h * s * 4, "scale {s}");
        }

        // Back to EGA mode with the pack kept: plain EGA render, pack stays.
        rt.set_gfx(GfxMode::Ega, 0.5, false);
        paused_step(&mut rt);
        assert_eq!(rt.last_fb, ega_before);
        assert!(rt.hd.pack().is_some());
    }

    #[test]
    fn unload_returns_to_ega() {
        let mut rt = runtime();
        rt.hd_debug_pack(2);
        rt.set_gfx(GfxMode::Split, 0.4, false);
        paused_step(&mut rt);
        assert_eq!(rt.effective_mode(), GfxMode::Split);
        assert!(!rt.hd.hd_fb.is_empty());

        rt.hd_unload();
        assert_eq!(rt.effective_mode(), GfxMode::Ega);
        assert_eq!(rt.hd.requested_mode, GfxMode::Split, "the request survives unload");
        assert!(rt.hd.hd_fb.is_empty());
        let before = rt.hd.frame_serial;
        paused_step(&mut rt);
        assert!(rt.hd.frame_serial > before);
        assert!(rt.hd.hd_fb.is_empty());
        let v: serde_json::Value = serde_json::from_str(&rt.gfx_state_json()).unwrap();
        assert_eq!(v["mode"], "ega");
        assert_eq!(v["packLoaded"], false);
        assert_eq!(v["hdBytes"], 0);
    }

    #[test]
    fn install_runtime_carries_gfx_settings_and_pack() {
        let _lock = engine_test_lock();
        let assets = load_assets();
        install_runtime(assets.clone()).unwrap();
        let serial_a = {
            let mut guard = ENGINE.lock().unwrap();
            let rt = guard.as_mut().unwrap();
            rt.hd_debug_pack(4);
            rt.set_gfx(GfxMode::Split, 0.3, true);
            rt.hd.frame_serial
        };
        install_runtime(assets.clone()).unwrap();
        {
            let mut guard = ENGINE.lock().unwrap();
            let rt = guard.as_mut().unwrap();
            assert!(rt.hd.frame_serial > serial_a, "the new runtime's frame has a new serial");
            assert_eq!(rt.hd.requested_mode, GfxMode::Split);
            assert_eq!(rt.hd.split, 0.3);
            assert!(rt.hd.highlight_fallbacks);
            assert_eq!(rt.hd.pack().map(|p| p.scale), Some(4));
            assert_eq!(rt.effective_mode(), GfxMode::Split);
            assert!(rt.dirty_frame);
            paused_step(rt);
            assert_eq!(rt.hd.hd_fb.len(), rt.last_w * 4 * rt.last_h * 4 * 4);
            assert!(rt.hd.notices.is_empty());

            // A pack whose image no longer fits the assets is dropped with a notice.
            let mut bad = HdPack::new(2);
            bad.name = "bad".into();
            bad.put(
                ck4_sim::hd::AssetRef::Tile16(0),
                ck4_sim::hd::HdImage::from_straight_rgba(4, 4, vec![255; 64]),
            );
            rt.hd_set_pack(Some(bad));
        }
        install_runtime(assets).unwrap();
        {
            let guard = ENGINE.lock().unwrap();
            let rt = guard.as_ref().unwrap();
            assert!(rt.hd.pack().is_none());
            assert_eq!(rt.effective_mode(), GfxMode::Ega);
            assert_eq!(rt.hd.requested_mode, GfxMode::Split, "settings still carried");
            assert_eq!(rt.hd.notices.len(), 1);
            assert!(rt.hd.notices[0].contains("bad"), "{}", rt.hd.notices[0]);
            assert!(rt.hd.notices[0].contains("32x32"), "{}", rt.hd.notices[0]);
        }
        *ENGINE.lock().unwrap() = None;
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
        let _lock = engine_test_lock();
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

    // --- pack files ---------------------------------------------------------------------------

    const TEST_MANIFEST: &str = r#"{ "format": 1, "name": "Test pack", "author": "T", "scale": 2 }"#;
    const MAGENTA: [u8; 4] = [255, 0, 255, 255];
    const GREEN: [u8; 4] = [0, 255, 0, 255];

    fn json(s: &str) -> serde_json::Value {
        serde_json::from_str(s).unwrap_or_else(|e| panic!("{e}: {s}"))
    }

    /// A solid 16x16 tile at scale 2, as PNG bytes.
    fn tile_png(color: [u8; 4]) -> Vec<u8> {
        let mut img = ck4_hd::RgbaImage::new(32, 32);
        for px in img.rgba.as_chunks_mut::<4>().0 {
            *px = color;
        }
        ck4_hd::packdir::encode_png(&img).unwrap()
    }

    /// A paused runtime in level 1, showing HD.
    fn level_rt() -> EngineRuntime {
        let mut rt = runtime();
        rt.warp(1, Difficulty::Normal);
        rt.sim.state.mode = GameMode::PlayingLevel;
        rt.paused = true;
        rt.set_gfx(GfxMode::Hd, 0.5, false);
        paused_step(&mut rt);
        rt
    }

    /// A logical point whose top-most asset is a 16x16 tile: (x, y, tile index).
    fn find_tile16_point(rt: &EngineRuntime) -> (i32, i32, usize) {
        for y in (4..rt.last_h as i32 - 4).step_by(7) {
            for x in (4..rt.last_w as i32 - 4).step_by(7) {
                let items = pick_frame(&rt.sim, &rt.assets, None, x, y);
                if let Some(ck4_sim::hd::AssetRef::Tile16(i)) = items.first().map(|it| it.asset) {
                    return (x, y, i as usize);
                }
            }
        }
        panic!("no 16x16 tile on screen");
    }

    fn hd_px(rt: &EngineRuntime, lx: i32, ly: i32) -> [u8; 4] {
        assert_eq!(rt.hd.scale, 2);
        let i = ((ly as usize * 2) * rt.hd.hd_w + lx as usize * 2) * 4;
        rt.hd.hd_fb[i..i + 4].try_into().unwrap()
    }

    fn assert_report_shape(v: &serde_json::Value) {
        assert!(v["name"].is_string(), "{v}");
        assert!(v["author"].is_string(), "{v}");
        assert!(v["scale"].is_u64(), "{v}");
        assert!(v["decodedBytes"].is_u64(), "{v}");
        assert!(v["messages"].is_array(), "{v}");
        for c in ["tile16", "tile16m", "tile8", "tile8m", "sprites", "pics", "picm", "fonts"] {
            assert!(v["coverage"][c]["replaced"].is_u64(), "coverage.{c}: {v}");
            assert!(v["coverage"][c]["total"].as_u64().unwrap() > 0, "coverage.{c}: {v}");
        }
    }

    #[test]
    fn pack_files_stage_commit_and_live_edit() {
        let mut rt = level_rt();
        let (lx, ly, idx) = find_tile16_point(&rt);
        let file = format!("tile16/{idx:04}.png");
        assert_eq!(rt.hd_report_json(), "null");
        assert!(rt.hd_pack_put_file(&file, &tile_png(MAGENTA)).contains("no pack is loaded"));

        let v = json(&rt.hd_pack_begin(TEST_MANIFEST));
        assert!(v["messages"].is_array(), "{v}");
        assert!(rt.dirty_frame);
        let g = json(&rt.gfx_state_json());
        assert_eq!(g["loading"], true);
        assert_eq!(g["packLoaded"], true);
        assert_eq!(g["packName"], "Test pack");
        assert_eq!(g["scale"], 2);
        assert_eq!(rt.effective_mode(), GfxMode::Hd);
        paused_step(&mut rt);
        let fallback = hd_px(&rt, lx, ly);
        assert_ne!(fallback, MAGENTA);

        // Staging art shows before the commit.
        let v = json(&rt.hd_pack_put_file(&file, &tile_png(MAGENTA)));
        assert!(v["messages"].is_array(), "{v}");
        assert!(rt.dirty_frame);
        paused_step(&mut rt);
        assert_eq!(hd_px(&rt, lx, ly), MAGENTA);
        assert_eq!(rt.hd_report_json(), "null", "nothing committed yet");

        let rep = json(&rt.hd_pack_commit());
        assert_report_shape(&rep);
        assert_eq!(rep["name"], "Test pack");
        assert_eq!(rep["scale"], 2);
        assert_eq!(rep["coverage"]["tile16"]["replaced"], 1);
        assert_eq!(rep["decodedBytes"], 32 * 32 * 4);
        assert_eq!(json(&rt.hd_report_json()), rep);
        let g = json(&rt.gfx_state_json());
        assert_eq!(g["loading"], false);
        assert_eq!(g["packName"], "Test pack");
        paused_step(&mut rt);
        assert_eq!(hd_px(&rt, lx, ly), MAGENTA);

        // Live edit of the committed pack, then removing the file restores the fallback.
        json(&rt.hd_pack_put_file(&file, &tile_png(GREEN)));
        assert!(rt.dirty_frame);
        paused_step(&mut rt);
        assert_eq!(hd_px(&rt, lx, ly), GREEN);
        let v = json(&rt.hd_pack_remove_file(&file));
        assert!(v["messages"].is_array(), "{v}");
        assert!(rt.dirty_frame);
        paused_step(&mut rt);
        assert_eq!(hd_px(&rt, lx, ly), fallback);
        assert_eq!(json(&rt.hd_report_json())["coverage"]["tile16"]["replaced"], 0);

        // Commit without a load in progress is an error, not a report.
        let v = json(&rt.hd_pack_commit());
        assert_eq!(v["messages"][0]["severity"], "error");
    }

    #[test]
    fn abort_keeps_the_live_pack_and_live_pack_shows_until_commit() {
        let mut rt = level_rt();
        let (lx, ly, idx) = find_tile16_point(&rt);
        let file = format!("tile16/{idx:04}.png");
        rt.hd_pack_begin(TEST_MANIFEST);
        rt.hd_pack_put_file(&file, &tile_png(MAGENTA));
        rt.hd_pack_commit();

        rt.hd_pack_begin(r#"{ "format": 1, "name": "Second", "author": "T", "scale": 2 }"#);
        rt.hd_pack_put_file(&file, &tile_png(GREEN));
        paused_step(&mut rt);
        assert_eq!(hd_px(&rt, lx, ly), MAGENTA, "the live pack stays until commit");
        let g = json(&rt.gfx_state_json());
        assert_eq!(g["loading"], true);
        assert_eq!(g["packName"], "Test pack");

        rt.hd_pack_abort();
        assert!(rt.dirty_frame);
        paused_step(&mut rt);
        assert_eq!(hd_px(&rt, lx, ly), MAGENTA);
        let g = json(&rt.gfx_state_json());
        assert_eq!(g["loading"], false);
        assert_eq!(g["packName"], "Test pack");
        assert_eq!(json(&rt.hd_report_json())["name"], "Test pack");

        // A new load committed replaces the old pack.
        rt.hd_pack_begin(r#"{ "format": 1, "name": "Third", "author": "T", "scale": 2 }"#);
        rt.hd_pack_put_file(&file, &tile_png(GREEN));
        rt.hd_pack_commit();
        paused_step(&mut rt);
        assert_eq!(hd_px(&rt, lx, ly), GREEN);
        assert_eq!(json(&rt.gfx_state_json())["packName"], "Third");

        // Unload drops everything.
        rt.hd_pack_begin(TEST_MANIFEST);
        rt.hd_unload();
        assert!(rt.hd.pack().is_none());
        assert!(!rt.hd.loading());
        assert_eq!(rt.hd_report_json(), "null");
    }

    #[test]
    fn pick_json_reports_the_tile_under_a_point() {
        let mut rt = level_rt();
        let (lx, ly, idx) = find_tile16_point(&rt);
        rt.hd_pack_begin(TEST_MANIFEST);
        rt.hd_pack_put_file(&format!("tile16/{idx:04}.png"), &tile_png(MAGENTA));
        rt.hd_pack_commit();
        paused_step(&mut rt);
        rt.set_gfx_layout(
            GfxRect { x: 10.0, y: 20.0, w: rt.last_w as f32 * 2.0, h: rt.last_h as f32 * 2.0 },
            0.0,
        );
        let v = json(&rt.hd_pick_json(10.0 + lx as f32 * 2.0 + 1.0, 20.0 + ly as f32 * 2.0 + 1.0));
        assert_eq!(v["x"], lx);
        assert_eq!(v["y"], ly);
        let it = &v["items"][0];
        assert_eq!(it["class"], "tile16", "{v}");
        assert_eq!(it["index"], idx);
        assert_eq!(it["chunk"], ck4_formats::egagraph::START_TILE16 + idx);
        assert_eq!(it["replaced"], true);
        assert_eq!(it["file"], format!("tile16/{idx:04}.png"));
        assert_eq!(it["sheet"]["file"], "tile16.png");
        assert_eq!(it["sheet"]["col"], idx % 18);
        assert_eq!(it["sheet"]["row"], idx / 18);
        assert!(it["localX"].as_i64().unwrap() < 16 && it["localY"].as_i64().unwrap() < 16);

        // Outside the picture: no items.
        let v = json(&rt.hd_pick_json(5.0, 5.0));
        assert_eq!(v["items"].as_array().unwrap().len(), 0, "{v}");
        let v = json(&rt.hd_pick_json(10.0 + rt.last_w as f32 * 2.0 + 1.0, 30.0));
        assert_eq!(v["items"].as_array().unwrap().len(), 0, "{v}");
    }

    #[test]
    fn install_runtime_carries_a_loaded_pack() {
        let _lock = engine_test_lock();
        let assets = load_assets();
        let idx = (0..ck4_formats::egagraph::NUM_TILE16)
            .find(|&i| ck4_hd::loader::is_present(&assets, ck4_sim::hd::AssetRef::Tile16(i as u16)))
            .unwrap();
        install_runtime(assets.clone()).unwrap();
        let rep = {
            let mut guard = ENGINE.lock().unwrap();
            let rt = guard.as_mut().unwrap();
            rt.hd_pack_begin(TEST_MANIFEST);
            rt.hd_pack_put_file(&format!("tile16/{idx:04}.png"), &tile_png(MAGENTA));
            let rep = rt.hd_pack_commit();
            rt.hd_pack_begin(r#"{ "format": 1, "name": "Next", "author": "T", "scale": 2 }"#);
            rep
        };
        install_runtime(assets).unwrap();
        {
            let mut guard = ENGINE.lock().unwrap();
            let rt = guard.as_mut().unwrap();
            assert_eq!(json(&rt.hd_report_json()), json(&rep));
            assert!(rt.hd.loading(), "a load in progress is carried too");
            assert!(rt.hd.notices.is_empty());
            // Live edits keep working on the carried pack.
            let v = json(&rt.hd_pack_commit());
            assert_eq!(v["name"], "Next");
            json(&rt.hd_pack_put_file(&format!("tile16/{idx:04}.png"), &tile_png(GREEN)));
            assert_eq!(json(&rt.hd_report_json())["coverage"]["tile16"]["replaced"], 1);
        }
        *ENGINE.lock().unwrap() = None;
    }
}
