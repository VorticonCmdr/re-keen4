use ck4_formats::PalettePreset;
use serde::{Deserialize, Serialize};

pub const CLASSIC_W: usize = 320;
pub const CLASSIC_H: usize = 200;
pub const WIDE_W: usize = 426;
pub const WIDE_H: usize = 240;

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

    pub fn level_threshold(self) -> u8 {
        match self {
            Self::Easy => 1,
            Self::Normal => 2,
            Self::Hard => 3,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum GameMode {
    TitleScreen,
    LevelIntro { map_idx: usize, timer: u16 },
    WorldMap,
    PlayingLevel,
    LevelComplete { map_idx: usize, timer: u16 },
    PlayerDying { timer: u16 },
    Dialog { title: String, body: String, resume_to_world: bool },
    GameOver,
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

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct KeenState {
    pub x: f32,
    pub y: f32,
    pub vx: f32,
    pub vy: f32,
    pub facing: i8,
    pub action: KeenAction,
    pub on_ground: bool,
    pub on_pole: bool,
    pub pole_x: i32,
    pub pogo_active: bool,
    pub coyote_timer: u8,
    pub jump_buffer: u8,
    pub shoot_timer: u8,
    pub shoot_cooldown: u8,
    pub invuln_timer: u16,
    pub anim_tick: u32,
    pub drop_through_timer: u8,
    pub standing_platform: Option<usize>,
    pub swimming: bool,
}

impl Default for KeenState {
    fn default() -> Self {
        Self {
            x: 64.0,
            y: 64.0,
            vx: 0.0,
            vy: 0.0,
            facing: 1,
            action: KeenAction::Stand,
            on_ground: false,
            on_pole: false,
            pole_x: 0,
            pogo_active: false,
            coyote_timer: 0,
            jump_buffer: 0,
            shoot_timer: 0,
            shoot_cooldown: 0,
            invuln_timer: 0,
            anim_tick: 0,
            drop_through_timer: 0,
            standing_platform: None,
            swimming: false,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ActorKind {
    PoisonSlug,
    MadMushroom,
    Bounder,
    Lick,
    Wormouth,
    Skypest,
    Inchworm,
    Arachnut,
    Mimrock,
    Berkeloid,
    BlueBird,
    BlueBirdEgg,
    CouncilMember,
    PrincessLindsey,
    TreasureEater,
    Dopefish,
    Schoolfish,
    WaterMine,
    SpriteEnemy,
    MovingPlatform,
    DroppingPlatform,
    DartShooter(u8), // 0=up, 1=right, 2=down, 3=left
    Dart,
    Collectible(u16), // infoplane item id 57..68
    Wetsuit,
    StunnerShot,
    Slime,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Actor {
    pub id: usize,
    pub kind: ActorKind,
    pub x: f32,
    pub y: f32,
    pub vx: f32,
    pub vy: f32,
    pub dir: i8,
    pub state_timer: u16,
    pub stunned_ticks: u16,
    pub active: bool,
    pub home_y: f32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FloatingPopup {
    pub x: f32,
    pub y: f32,
    pub text: String,
    pub color: u8,
    pub timer: u16,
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
            coyote_time: true,
            jump_buffer: true,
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
    SetMusic(Option<usize>),
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GameState {
    pub mode: GameMode,
    pub difficulty: Difficulty,
    pub current_map: usize,
    pub world_x: f32,
    pub world_y: f32,
    pub world_dir: u8,
    pub world_walk_ticks: u32,
    pub completed_levels: [bool; 20],
    pub council_rescued: u8,
    pub score: u32,
    pub next_extra_life: u32,
    pub lives: i32,
    pub ammo: i32,
    pub drops: u32,
    pub gems: [u8; 4],
    pub has_wetsuit: bool,
    pub tick: u64,
    pub anim_tick: u64,
    pub map_width: u16,
    pub map_height: u16,
    pub bg_plane: Vec<u16>,
    pub fg_plane: Vec<u16>,
    pub info_plane: Vec<u16>,
    pub keen: KeenState,
    pub cam_x: f32,
    pub cam_y: f32,
    pub actors: Vec<Actor>,
    pub next_actor_id: usize,
    pub popups: Vec<FloatingPopup>,
    pub hovered_world_level: Option<usize>,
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

/// The only save-state format version `load_state_json` accepts.
pub const SAVE_STATE_VERSION: u32 = 1;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SaveStatePayload {
    pub version: u32,
    pub state: GameState,
}
