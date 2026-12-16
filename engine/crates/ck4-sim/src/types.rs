use ck4_formats::{HighScoreEntry, PalettePreset};
use serde::{Deserialize, Serialize};

use crate::obj::Obj;

pub const CLASSIC_W: usize = 320;
pub const CLASSIC_H: usize = 200;
pub const WIDE_W: usize = 426;
pub const WIDE_H: usize = 240;

pub const TILEGLOBAL: i32 = 256;
pub const PIXGLOBAL: i32 = 16;

#[derive(Debug, Clone, Copy, Default)]
pub struct InputState {
    pub left: bool,
    pub right: bool,
    pub up: bool,
    pub down: bool,
    pub jump: bool,
    pub pogo: bool,
    pub fire: bool,
    pub start_confirm: bool,
    pub enter: bool,
    pub status: bool,
    pub help: bool,
    pub escape: bool,
    pub backspace: bool,
    pub delete: bool,
    pub home: bool,
    pub end: bool,
    pub page_up: bool,
    pub page_down: bool,
    pub any_key: bool,
    pub typed_char: Option<char>,
    pub cheat_bat: bool,
    pub cheat_bat_blocked: bool,
    pub cheat_end: bool,
    pub cheat_debug_unlock: bool,
    pub debug_e: bool,
    pub debug_g: bool,
    pub debug_i: bool,
    pub debug_j: bool,
    pub debug_n: bool,
    pub debug_s: bool,
    pub debug_w: bool,
    pub debug_z: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Difficulty {
    Easy = 1,
    #[default]
    Normal = 2,
    Hard = 3,
}

impl Difficulty {
    pub fn from_u8(v: u8) -> Self {
        match v {
            1 => Self::Easy,
            3 => Self::Hard,
            _ => Self::Normal,
        }
    }

    pub fn level_threshold(self) -> u16 {
        match self {
            Self::Easy => 1,
            Self::Normal => 2,
            Self::Hard => 3,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum KeenAction {
    #[default]
    Stand,
    Walk,
    Jump,
    Fall,
    Pogo,
    Pole,
    Duck,
    LookUp,
    Shoot,
    Swim,
    Dead,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum DialogSpeaker {
    None,
    KeenNormal,
    KeenThumbsUp,
    KeenShocked,
    CouncilElder,
    PrincessLindsey,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DialogPage {
    pub speaker: DialogSpeaker,
    pub header: Option<String>,
    pub body: String,
    pub extra_pic: Option<u16>,
    pub wait_tics: u16,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum DialogOutcome {
    ResumeLevel,
    ResumeWorldMap,
    CompleteCurrentLevel { rescue_council: bool },
    TriggerEndingSequence,
    AdvanceAttract { cycle_step: u8 },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum TerminatorPhase {
    Pan {
        acc: i32,
        lim: i32,
        credit_idx: usize,
        credit_y: i32,
        credit_step: i8,
        credit_last_y: i32,
    },
    ScaleUp {
        step: u16,
    },
    Dissolve {
        step: u16,
        hold: u16,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum ControlCard {
    Main,
    NewGame,
    LoadGame,
    SaveGame,
    Configure,
    Sound,
    Music,
    Options,
    Keyboard,
    KeyMovement,
    KeyButtons,
}

impl ControlCard {
    pub fn index(self) -> usize {
        match self {
            ControlCard::Main => 0,
            ControlCard::NewGame => 1,
            ControlCard::LoadGame => 2,
            ControlCard::SaveGame => 3,
            ControlCard::Configure => 4,
            ControlCard::Sound => 5,
            ControlCard::Music => 6,
            ControlCard::Options => 7,
            ControlCard::Keyboard => 8,
            ControlCard::KeyMovement => 9,
            ControlCard::KeyButtons => 10,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum ControlAction {
    NewEasy,
    NewNormal,
    NewHard,
    LoadSlot(usize),
    EndGame,
    Quit,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum ControlDialog {
    Confirm {
        line1: String,
        line2: String,
        line3: String,
        action: ControlAction,
    },
    Info {
        line1: String,
        line2: String,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum ControlReturn {
    Attract { cycle_step: u8 },
    WorldMap,
    PlayingLevel,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum GameMode {
    TerminatorIntro {
        phase: TerminatorPhase,
        cycle_step: u8,
    },
    TitleScreen {
        timer: u16,
        cycle_step: u8,
        #[serde(default)]
        wait_for_key: bool,
    },
    StarWarsCrawl {
        scroll_acc: i32,
        max_rows: i32,
        cycle_step: u8,
    },
    DemoPlayback {
        demo_idx: usize,
        offset: usize,
        count_left: u16,
        current_byte: u8,
        #[serde(default)]
        phase: u8,
        #[serde(default)]
        demo_done: bool,
        cycle_step: u8,
    },
    HighScores {
        entering_slot: Option<usize>,
        cursor_blink: u16,
        timer: u16,
        cycle_step: Option<u8>,
        #[serde(default)]
        demo_offset: usize,
        #[serde(default)]
        count_left: u16,
        #[serde(default)]
        current_byte: u8,
        #[serde(default)]
        phase: u8,
        #[serde(default)]
        demo_done: bool,
        #[serde(default)]
        edit_cursor: Option<usize>,
        #[serde(default)]
        edit_original: String,
    },
    ControlPanel {
        stack: Vec<(ControlCard, usize)>,
        ingame: bool,
        dirty: bool,
        return_to: ControlReturn,
        dialog: Option<ControlDialog>,
        editing_slot: Option<(usize, String)>,
        #[serde(default)]
        edit_cursor: Option<usize>,
        flash_tick: u16,
        sound_choice: u8,
        music_choice: u8,
        two_button_firing: bool,
        fix_jerky: bool,
        svga_compat: bool,
    },
    LevelIntro {
        map_idx: usize,
        timer: i32,
        anim_step: u8,
    },
    WorldMap,
    PlayingLevel,
    StatusScreen {
        scroll_y: i32,
        closing: bool,
        return_to_world: bool,
    },
    NpcDialog {
        pages: Vec<DialogPage>,
        page_idx: usize,
        lock_ticks: u16,
        outcome: DialogOutcome,
        #[serde(default)]
        music: Option<usize>,
    },
    RetryMenu {
        map_idx: usize,
        selected: u8,
        blink_tick: u16,
    },
    GameOver {
        timer: u16,
    },
    HelpViewer {
        article: Option<usize>,
        menu_cursor: usize,
        page_idx: usize,
        anim_tick: u16,
        is_endtext: bool,
        return_to_world: bool,
        from_attract: bool,
        #[serde(default)]
        return_to_panel: bool,
        #[serde(default)]
        attract_cycle_step: u8,
    },
    PaddleWar {
        kx: i32,
        cx: i32,
        bx: i32,
        by: i32,
        bdx: i32,
        bdy: i32,
        ball: bool,
        killball: bool,
        lastscore: bool,
        balltime: u16,
        speedup: u16,
        cycle: u16,
        kscore: u16,
        cscore: u16,
        result: Option<bool>,
        return_to_world: bool,
        #[serde(default)]
        return_to_panel: bool,
    },
    DebugWarpPrompt {
        input: String,
        return_to_world: bool,
    },
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AssistSettings {
    pub coyote_time: bool,
    pub jump_buffer: bool,
}

impl Default for AssistSettings {
    fn default() -> Self {
        Self {
            coyote_time: false,
            jump_buffer: false,
        }
    }
}

#[derive(Debug, Clone, Copy, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CheatFlags {
    pub god_mode: bool,
    pub jump_cheat: bool,
    pub no_clip: bool,
}

#[derive(Debug, Clone, Copy, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DebugOverlays {
    pub collision_grid: bool,
    pub actor_hitboxes: bool,
    pub fg_priority: bool,
    pub infoplane_tags: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum AspectMode {
    #[default]
    #[serde(rename = "auto")]
    Auto,
    #[serde(rename = "widescreen16x9", alias = "widescreen-16x9")]
    Widescreen16x9,
    #[serde(rename = "classic4x3", alias = "classic-4x3")]
    Classic4x3,
    #[serde(rename = "crt4x3", alias = "crt-4x3")]
    Crt4x3,
    #[serde(rename = "integer")]
    Integer,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DisplayConfig {
    pub widescreen: bool,
    pub palette: PalettePreset,
    pub aspect_mode: AspectMode,
    pub show_scorebox: bool,
}

impl Default for DisplayConfig {
    fn default() -> Self {
        Self {
            widescreen: true,
            palette: PalettePreset::Ega,
            aspect_mode: AspectMode::Auto,
            show_scorebox: true,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SoundEvent {
    PlaySfx(usize),
    StopSfx,
    SetMusic(Option<usize>),
    SetSfxDevice(u8),
    SetMusicEnabled(bool),
}

/// Non-serialized per-step context passed through simulation & actor callbacks.
pub struct SimCtx<'a> {
    pub assets: &'a ck4_formats::Keen4Assets,
    pub sounds: &'a mut Vec<SoundEvent>,
    pub cheats: CheatFlags,
    pub assist: AssistSettings,
    pub display: DisplayConfig,
}

impl<'a> SimCtx<'a> {
    pub fn play_sfx(&mut self, id: usize) {
        self.sounds.push(SoundEvent::PlaySfx(id));
    }

    pub fn stop_sfx(&mut self) {
        self.sounds.push(SoundEvent::StopSfx);
    }

    pub fn set_music(&mut self, song: Option<usize>) {
        self.sounds.push(SoundEvent::SetMusic(song));
    }
}

/// Control state extracted by `poll_controls` (`Func9089`).
#[derive(Debug, Clone, Copy, Default, Serialize, Deserialize)]
pub struct ControlFrame {
    pub xaxis: i16,
    pub yaxis: i16,
    pub dir: u8,
    pub button0_jump: bool,
    pub button1_pogo: bool,
    pub button2_fire: bool,
    pub jump_held: bool,
    pub pogo_held: bool,
    pub fire_held: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct TileAnimChain {
    pub current: u16,
    pub count: i16,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct TileAnimCell {
    pub index: usize,
    pub is_fg: bool,
    pub chain: u16,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GameState {
    pub mode: GameMode,
    pub difficulty: Difficulty,
    pub current_map: usize,
    pub world_x: i32,
    pub world_y: i32,
    pub completed_levels: [bool; 25],
    pub just_completed: Option<usize>,
    pub score: u32,
    pub next_extra_life: u32,
    pub ammo: i32,
    pub drops: i32,
    pub has_wetsuit: bool,
    pub council_rescued: u8,
    pub gems: [u8; 4],
    pub lives: i32,

    /// PlayLoop transition signal (`g_7af2`: 0=playing, 1=died, 2=complete, 3=rescued, 7=foot).
    pub playstate: i16,
    pub is_demo: bool,

    pub tick: u64,
    pub anim_tick: u64,
    pub tics: i32,
    pub lasttimecount: i32,
    #[serde(default = "default_play_tic_acc")]
    pub play_tic_acc: i32,
    #[serde(default)]
    pub play_first_frame: bool,
    pub rnd_index: u8,

    pub map_width: u16,
    pub map_height: u16,
    pub bg_plane: Vec<u16>,
    pub fg_plane: Vec<u16>,
    pub info_plane: Vec<u16>,
    #[serde(default)]
    pub tile_anim_chains: Vec<TileAnimChain>,
    #[serde(default)]
    pub anim_tile_cells: Vec<TileAnimCell>,

    /// Authentic object pool (`objs[0] = player`, `objs[1] = scoreobj`, max 100).
    pub objs: Vec<Obj>,
    #[serde(default)]
    pub last_obj: Option<usize>,
    #[serde(default)]
    pub obj_free_head: Option<usize>,
    pub riding_obj: Option<usize>,
    #[serde(default)]
    pub demo_two_button_hold: i32,
    #[serde(default)]
    pub wall_clock_hundredths: Option<u8>,
    #[serde(default)]
    pub clip_xmove: i32,
    #[serde(default)]
    pub clip_ymove: i32,

    /// Camera globals (`originxglobal`, `originyglobal` in 1/256 tile units).
    pub origin_x: i32,
    pub origin_y: i32,
    pub scroll_lock: bool,
    pub camera_lead_y: i32, // g_c63b (default 0x8c)
    pub scroll_min_x: i32,
    pub scroll_max_x: i32,
    pub scroll_min_y: i32,
    pub scroll_max_y: i32,
    pub scroll_blocks_x: Vec<i32>,
    pub scroll_blocks_y: Vec<i32>,

    /// Keen per-level gameplay counters (`g_cb3d`, `g_c653`, `g_cb37`, `g_c63f`, `g_cb39`).
    pub jump_time: i32,
    pub invuln_timer: i32,
    pub moon_state: i16,
    pub switch_used_hold: bool,
    pub pole_cooldown_until: i32,
    pub coyote_timer: u8,
    pub jump_buffer: u8,

    /// Edge-latch flags (`g_c649`, `g_c645`, `g_c641`) & current frame controls.
    pub ctrl: ControlFrame,

    /// Pending NPC dialog triggered inside actor callbacks (Princess Lindsey, Janitor, Wetsuit, Can't Swim), with optional override song.
    pub pending_dialog: Option<(Vec<DialogPage>, DialogOutcome, Option<usize>)>,

    #[serde(default)]
    pub active_sfx_id: Option<usize>,
    #[serde(default)]
    pub active_sfx_priority: u16,
    #[serde(default)]
    pub sfx_tics_left: i32,
    #[serde(default)]
    pub waiting_for_sound: bool,
    #[serde(default = "default_sfx_device")]
    pub sfx_device: u8,

    pub high_scores: [HighScoreEntry; 8],
    pub dissolve_seed: u32,
    pub hovered_world_level: Option<usize>,
    #[serde(default)]
    pub help_menu_cursor: usize,
    #[serde(default)]
    pub storedemo: bool,
    #[serde(default)]
    pub fatal_error: Option<String>,
    /// Authentic EGA palette fade level (`0` = black .. `3` = full brightness, `ID_VW.C:colors[0..4]`).
    #[serde(default = "default_fade_level")]
    pub fade_level: u8,
    /// Palette fade direction: `-1` = fading out (`3 -> 0`), `+1` = fading in (`0 -> 3`), `0` = steady.
    #[serde(default)]
    pub fade_dir: i8,
    /// Remaining 70 Hz tics in the current fade step (`6` tics per step, `ID_VW.C:VW_WaitVBL(6)`).
    #[serde(default)]
    pub fade_timer: u8,
    #[serde(default)]
    pub loaded_game: bool,
    #[serde(default)]
    pub nopanflag: bool,
    #[serde(default)]
    pub debug_keys_active: bool,
    #[serde(default)]
    pub slow_motion: bool,
    #[serde(default)]
    pub slow_motion_wait: i32,
    #[serde(default = "default_panel_card_cursors")]
    pub panel_card_cursors: [usize; 11],
    #[serde(default)]
    pub sprite_order_seq: u64,
}

impl GameState {
    #[inline]
    pub fn is_screen_faded(&self) -> bool {
        self.fade_level != 3
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TelemetrySnapshot {
    pub mode: String,
    pub difficulty: Difficulty,
    pub map_index: usize,
    pub map_name: String,
    pub score: u32,
    pub lives: i32,
    pub ammo: i32,
    pub drops: u32,
    pub gems: [u8; 4],
    pub council_rescued: u8,
    pub completed_levels: Vec<bool>,
    pub has_wetsuit: bool,
    pub keen_x: f32,
    pub keen_y: f32,
    pub keen_action: KeenAction,
    pub active_actors: usize,
    pub song_index: Option<usize>,
    pub sfx_mode: String,
    pub music_enabled: bool,
    pub hovered_world_level: Option<usize>,
    pub hovered_world_name: Option<String>,
    pub dialog_title: Option<String>,
    pub dialog_body: Option<String>,
    pub rewind_depth: usize,
    pub rewind_max: usize,
    pub paused: bool,
    pub speed: f32,
    pub fps: f32,
    pub gamepad_connected: bool,
    pub frame_width: usize,
    pub frame_height: usize,
}

/// Save-state format version (`2` stores full fixed-point `Obj` pool & DOS simulation state).
pub const SAVE_STATE_VERSION: u32 = 2;

fn default_sfx_device() -> u8 {
    2
}

fn default_panel_card_cursors() -> [usize; 11] {
    [0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0]
}

fn default_fade_level() -> u8 {
    3
}

fn default_play_tic_acc() -> i32 {
    2
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SaveStatePayload {
    pub version: u32,
    pub state: GameState,
}
