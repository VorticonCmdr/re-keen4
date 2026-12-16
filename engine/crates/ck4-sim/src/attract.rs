//! Non-blocking attract sequences, Control Panel menus, Help/EndText parser,
//! Status Screen, Retry Menu, High Scores (with Demo 4 & live name entry), and Paddle War (`ID_US_2.C`).

use crate::types::{
    ControlCard, ControlReturn, Difficulty, GameMode, GameState, InputState, SimCtx,
    TerminatorPhase,
};
use crate::world::{
    initial_terminator_phase, load_map, reset_fade, start_fade_in, start_fade_out,
    HIGH_SCORES_MAP_INDEX, WORLD_MAP_INDEX,
};

pub const HELP_ARTICLE_CHUNKS: [usize; 4] = [4739, 4741, 4740, 4742];
pub const ENDTEXT_CHUNK: usize = 4743;

pub const HELP_MENU_TITLES: [&str; 4] = [
    "Understanding Keen 4",
    "About ID Software",
    "Ordering Information",
    "The Game & Story",
];

// Paddle War & Control Panel constants (`ID_US_2.C:93-98, 1341-1348`)
pub const PADDLE_PANEL_SX: i32 = 74;
pub const PADDLE_PANEL_SY: i32 = 48;
pub const PADDLE_PANEL_EX: i32 = 234;
pub const PADDLE_PANEL_EY: i32 = 150;
pub const PADDLE_MIN_X: i32 = PADDLE_PANEL_SX + 4;
pub const PADDLE_MAX_X: i32 = PADDLE_PANEL_EX - 15;
pub const BALL_MIN_X: i32 = PADDLE_PANEL_SX + 4;
pub const BALL_MIN_Y: i32 = PADDLE_PANEL_SY + 14;
pub const BALL_MAX_X: i32 = PADDLE_PANEL_EX - 6;
pub const BALL_MAX_Y: i32 = PADDLE_PANEL_EY - 13;
pub const C_PADDLE_Y: i32 = BALL_MIN_Y + 4;
pub const K_PADDLE_Y: i32 = BALL_MAX_Y - 2;

#[derive(Debug, Clone)]
pub enum PanelItemKind {
    Folder(ControlCard),
    ReturnToGame,
    EndGame,
    PaddleWar,
    Quit,
    NewDifficulty(Difficulty),
    LoadSlot(usize),
    SaveSlot(usize),
    SoundRadio(u8),
    MusicRadio(u8),
    ToggleOption(u8),
    KeyDisplay,
}

#[derive(Debug, Clone)]
pub struct PanelItemMeta {
    pub label: String,
    pub hotkey: Option<char>,
    pub disabled: bool,
    pub is_radio: bool,
    pub pushed: bool,
    pub separated: bool,
    pub is_slot_box: bool,
    pub slot_empty: bool,
    pub slot_index: usize,
    pub kind: PanelItemKind,
}

#[derive(Debug, Clone)]
pub struct PanelCardMeta {
    pub card: ControlCard,
    pub title_chunk: usize,
    pub x: i32,
    pub y: i32,
    pub items: Vec<PanelItemMeta>,
}

#[allow(clippy::too_many_arguments)]
pub fn card_meta(
    card: ControlCard,
    ingame: bool,
    slot_names: &[Option<String>; 6],
    sound_choice: u8,
    music_choice: u8,
    show_scorebox: bool,
    two_button_firing: bool,
    fix_jerky: bool,
    svga_compat: bool,
) -> PanelCardMeta {
    let btn = |label: &str, hotkey: Option<char>, disabled: bool, kind: PanelItemKind| PanelItemMeta {
        label: label.to_string(),
        hotkey,
        disabled,
        is_radio: false,
        pushed: false,
        separated: false,
        is_slot_box: false,
        slot_empty: false,
        slot_index: 0,
        kind,
    };
    let rbtn = |label: &str, hotkey: char, pushed: bool, kind: PanelItemKind| PanelItemMeta {
        label: label.to_string(),
        hotkey: Some(hotkey),
        disabled: false,
        is_radio: true,
        pushed,
        separated: false,
        is_slot_box: false,
        slot_empty: false,
        slot_index: 0,
        kind,
    };

    match card {
        ControlCard::Main => PanelCardMeta {
            card,
            title_chunk: 88,
            x: 32,
            y: 4,
            items: vec![
                btn("NEW GAME", Some('N'), false, PanelItemKind::Folder(ControlCard::NewGame)),
                btn("LOAD GAME", Some('L'), false, PanelItemKind::Folder(ControlCard::LoadGame)),
                btn("SAVE GAME", Some('S'), !ingame, PanelItemKind::Folder(ControlCard::SaveGame)),
                btn("CONFIGURE", Some('C'), false, PanelItemKind::Folder(ControlCard::Configure)),
                btn(
                    if ingame { "RETURN TO GAME" } else { "RETURN TO DEMO" },
                    Some('R'),
                    false,
                    PanelItemKind::ReturnToGame,
                ),
                btn("END GAME", Some('E'), !ingame, PanelItemKind::EndGame),
                btn("PADDLE WAR", Some('P'), false, PanelItemKind::PaddleWar),
                btn("QUIT", Some('Q'), false, PanelItemKind::Quit),
            ],
        },
        ControlCard::NewGame => PanelCardMeta {
            card,
            title_chunk: 89,
            x: 8,
            y: 0,
            items: vec![
                btn("BEGIN EASY GAME", Some('E'), false, PanelItemKind::NewDifficulty(Difficulty::Easy)),
                btn("BEGIN NORMAL GAME", Some('N'), false, PanelItemKind::NewDifficulty(Difficulty::Normal)),
                btn("BEGIN HARD GAME", Some('H'), false, PanelItemKind::NewDifficulty(Difficulty::Hard)),
            ],
        },
        ControlCard::LoadGame => PanelCardMeta {
            card,
            title_chunk: 90,
            x: 4,
            y: 3,
            items: (0..6)
                .map(|i| {
                    let name = slot_names[i].clone();
                    let empty = name.is_none();
                    PanelItemMeta {
                        label: name.unwrap_or_else(|| "Empty".to_string()),
                        hotkey: char::from_digit((i + 1) as u32, 10),
                        disabled: empty,
                        is_radio: false,
                        pushed: false,
                        separated: false,
                        is_slot_box: true,
                        slot_empty: empty,
                        slot_index: i,
                        kind: PanelItemKind::LoadSlot(i),
                    }
                })
                .collect(),
        },
        ControlCard::SaveGame => PanelCardMeta {
            card,
            title_chunk: 91,
            x: 4,
            y: 3,
            items: (0..6)
                .map(|i| {
                    let name = slot_names[i].clone();
                    let empty = name.is_none();
                    PanelItemMeta {
                        label: name.unwrap_or_else(|| "Empty".to_string()),
                        hotkey: char::from_digit((i + 1) as u32, 10),
                        disabled: false,
                        is_radio: false,
                        pushed: false,
                        separated: false,
                        is_slot_box: true,
                        slot_empty: empty,
                        slot_index: i,
                        kind: PanelItemKind::SaveSlot(i),
                    }
                })
                .collect(),
        },
        ControlCard::Configure => PanelCardMeta {
            card,
            title_chunk: 92,
            x: 0,
            y: 0,
            items: vec![
                btn("SOUND", Some('S'), false, PanelItemKind::Folder(ControlCard::Sound)),
                btn("MUSIC", Some('M'), false, PanelItemKind::Folder(ControlCard::Music)),
                btn("OPTIONS", Some('O'), false, PanelItemKind::Folder(ControlCard::Options)),
                PanelItemMeta {
                    label: "USE KEYBOARD".to_string(),
                    hotkey: Some('K'),
                    disabled: false,
                    is_radio: false,
                    pushed: false,
                    separated: true,
                    is_slot_box: false,
                    slot_empty: false,
                    slot_index: 0,
                    kind: PanelItemKind::Folder(ControlCard::Keyboard),
                },
                btn("USE JOYSTICK #1", Some('1'), true, PanelItemKind::KeyDisplay),
                btn("USE JOYSTICK #2", Some('2'), true, PanelItemKind::KeyDisplay),
                btn("USE GRAVIS GAMEPAD (OFF)", Some('G'), true, PanelItemKind::KeyDisplay),
            ],
        },
        ControlCard::Sound => PanelCardMeta {
            card,
            title_chunk: 93,
            x: 8,
            y: 0,
            items: vec![
                rbtn("NO SOUND EFFECTS", 'N', sound_choice == 0, PanelItemKind::SoundRadio(0)),
                rbtn("PC SPEAKER", 'P', sound_choice == 1, PanelItemKind::SoundRadio(1)),
                rbtn("ADLIB/SOUNDBLASTER", 'A', sound_choice == 2, PanelItemKind::SoundRadio(2)),
                rbtn(
                    "QUIET ADLIB/SOUNDBLASTER",
                    'Q',
                    sound_choice == 3,
                    PanelItemKind::SoundRadio(3),
                ),
            ],
        },
        ControlCard::Music => PanelCardMeta {
            card,
            title_chunk: 94,
            x: 8,
            y: 0,
            items: vec![
                rbtn("NO MUSIC", 'N', music_choice == 0, PanelItemKind::MusicRadio(0)),
                rbtn("ADLIB/SOUNDBLASTER", 'A', music_choice == 1, PanelItemKind::MusicRadio(1)),
            ],
        },
        ControlCard::Options => PanelCardMeta {
            card,
            title_chunk: 99,
            x: 8,
            y: 0,
            items: vec![
                btn(
                    if show_scorebox { "SCORE BOX (ON)" } else { "SCORE BOX (OFF)" },
                    Some('S'),
                    false,
                    PanelItemKind::ToggleOption(0),
                ),
                btn(
                    if two_button_firing {
                        "TWO-BUTTON FIRING (ON)"
                    } else {
                        "TWO-BUTTON FIRING (OFF)"
                    },
                    Some('T'),
                    false,
                    PanelItemKind::ToggleOption(1),
                ),
                btn(
                    if fix_jerky {
                        "FIX JERKY MOTION (ON)"
                    } else {
                        "FIX JERKY MOTION (OFF)"
                    },
                    Some('M'),
                    false,
                    PanelItemKind::ToggleOption(2),
                ),
                btn(
                    if svga_compat {
                        "SVGA COMPATIBILITY (ON)"
                    } else {
                        "SVGA COMPATIBILITY (OFF)"
                    },
                    Some('C'),
                    false,
                    PanelItemKind::ToggleOption(3),
                ),
            ],
        },
        ControlCard::Keyboard => PanelCardMeta {
            card,
            title_chunk: 95,
            x: 8,
            y: 0,
            items: vec![
                btn("MOVEMENT", Some('M'), false, PanelItemKind::Folder(ControlCard::KeyMovement)),
                btn("BUTTONS", Some('B'), false, PanelItemKind::Folder(ControlCard::KeyButtons)),
            ],
        },
        ControlCard::KeyMovement => PanelCardMeta {
            card,
            title_chunk: 96,
            x: 0,
            y: 0,
            items: [
                "UP & LEFT",
                "UP",
                "UP & RIGHT",
                "RIGHT",
                "DOWN & RIGHT",
                "DOWN",
                "DOWN & LEFT",
                "LEFT",
            ]
            .into_iter()
            .map(|lbl| btn(lbl, None, false, PanelItemKind::KeyDisplay))
            .collect(),
        },
        ControlCard::KeyButtons => PanelCardMeta {
            card,
            title_chunk: 97,
            x: 0,
            y: 0,
            items: vec![
                btn("JUMP", Some('J'), false, PanelItemKind::KeyDisplay),
                btn("POGO", Some('P'), false, PanelItemKind::KeyDisplay),
                btn("FIRE", Some('F'), two_button_firing, PanelItemKind::KeyDisplay),
            ],
        },
    }
}

pub fn control_hotkey_match(meta: &PanelCardMeta, ch: char) -> Option<usize> {
    let up = ch.to_ascii_uppercase();
    meta.items.iter().position(|item| item.hotkey == Some(up))
}

/// Splits a raw `T_*` or `ENDTEXT` chunk into discrete `^P` page slices terminated at `^E`
/// (`K4_MOD05.C:CacheLayoutGraphics`).
pub fn parse_help_pages(bytes: &[u8]) -> Vec<Vec<u8>> {
    let mut pages = Vec::new();
    let mut i = 0usize;
    let mut page_start: Option<usize> = None;

    while i < bytes.len() {
        if bytes[i] == b'^' && i + 1 < bytes.len() {
            let cmd = (bytes[i + 1] as char).to_ascii_uppercase();
            if cmd == 'P' {
                if let Some(st) = page_start {
                    pages.push(bytes[st..i].to_vec());
                }
                page_start = Some(i);
                i += 2;
                continue;
            }
            if cmd == 'E' {
                if let Some(st) = page_start {
                    pages.push(bytes[st..i].to_vec());
                }
                page_start = None;
                break;
            }
        }
        i += 1;
    }
    if let Some(st) = page_start {
        pages.push(bytes[st..].to_vec());
    }
    if pages.is_empty() && bytes.iter().any(|&b| !b.is_ascii_whitespace()) {
        pages.push(bytes.to_vec());
    }
    pages
}

pub fn skip_to_eol(bytes: &[u8], mut idx: usize) -> usize {
    while idx < bytes.len() && bytes[idx] != b'\n' {
        idx += 1;
    }
    if idx < bytes.len() {
        idx + 1
    } else {
        idx
    }
}

pub fn scan_num(bytes: &[u8], mut idx: usize) -> (i32, usize) {
    while idx < bytes.len() && !bytes[idx].is_ascii_digit() {
        idx += 1;
    }
    let start = idx;
    while idx < bytes.len() && bytes[idx].is_ascii_digit() {
        idx += 1;
    }
    let val = std::str::from_utf8(&bytes[start..idx])
        .ok()
        .and_then(|s| s.parse::<i32>().ok())
        .unwrap_or(0);
    (val, idx)
}

pub fn scan_two_nums(bytes: &[u8], idx: usize) -> (i32, i32, usize) {
    let (a, i1) = scan_num(bytes, idx);
    let (b, i2) = scan_num(bytes, i1);
    (a, b, skip_to_eol(bytes, i2))
}

pub fn scan_three_nums(bytes: &[u8], idx: usize) -> (i32, i32, i32, usize) {
    let (a, i1) = scan_num(bytes, idx);
    let (b, i2) = scan_num(bytes, i1);
    let (c, i3) = scan_num(bytes, i2);
    (a, b, c, skip_to_eol(bytes, i3))
}

pub fn scan_four_nums(bytes: &[u8], idx: usize) -> (i32, i32, i32, i32, usize) {
    let (a, i1) = scan_num(bytes, idx);
    let (b, i2) = scan_num(bytes, i1);
    let (c, i3) = scan_num(bytes, i2);
    let (d, i4) = scan_num(bytes, i3);
    (a, b, c, d, skip_to_eol(bytes, i4))
}

/// Switches into `TerminatorIntro` (`DemoLoop` step 0).
pub fn start_terminator_intro(ctx: &mut SimCtx<'_>, state: &mut GameState, cycle_step: u8) {
    ctx.set_music(None);
    reset_fade(state);
    state.mode = GameMode::TerminatorIntro {
        phase: initial_terminator_phase(ctx.assets),
        cycle_step,
    };
}

/// Switches into `TitleScreen` (`DemoLoop` fallback after Terminator or Control Panel return).
pub fn start_title_screen(ctx: &mut SimCtx<'_>, state: &mut GameState, cycle_step: u8) {
    ctx.set_music(None);
    start_fade_in(state);
    state.mode = GameMode::TitleScreen {
        timer: 420, // ~6 sec (`0x1a4` tics in `K4_MOD02.C:1476`)
        cycle_step,
        wait_for_key: false,
    };
}

/// Switches into static `TitleScreen` waiting for a second key (`K4_MOD02.C:1119-1136`).
pub fn start_static_title_screen(ctx: &mut SimCtx<'_>, state: &mut GameState, cycle_step: u8) {
    ctx.set_music(None);
    reset_fade(state);
    state.mode = GameMode::TitleScreen {
        timer: 0,
        cycle_step,
        wait_for_key: true,
    };
}

/// Switches into `StarWarsCrawl` (`DemoLoop` case 2, level `0x0c` -> song 2).
pub fn start_star_wars_crawl(ctx: &mut SimCtx<'_>, state: &mut GameState, cycle_step: u8) {
    ctx.set_music(song_for_map(0x0C));
    start_fade_in(state);
    let font_h = ctx
        .assets
        .ega
        .fonts
        .get(2)
        .or_else(|| ctx.assets.ega.fonts.first())
        .map(|f| f.height as i32)
        .unwrap_or(16);
    let line_count = ctx.assets.strings.intro_story.lines().count() as i32;
    let page_h = 1 + line_count * font_h;
    // `K4_MOD02.C:1371, 1403-1404`: `acc += tics >> 2` (1 row per 4 tics) until `acc > page_h + 0x190`.
    let max_rows = (page_h + 0x190 + 1) * 4;
    state.mode = GameMode::StarWarsCrawl {
        scroll_acc: 0,
        max_rows,
        cycle_step,
    };
}

/// Switches into `DemoPlayback` for demo slot `0..=3` (`K4_MOD02.C:LoadLevelChunk`).
pub fn start_demo_playback(
    ctx: &mut SimCtx<'_>,
    state: &mut GameState,
    demo_idx: usize,
    cycle_step: u8,
) {
    let demo_slot = demo_idx.min(ctx.assets.ega.demos.len().saturating_sub(1));
    let (level, difficulty) = ctx
        .assets
        .ega
        .demos
        .get(demo_slot)
        .map(|d| (d.map_index as usize, Difficulty::Normal))
        .unwrap_or((1, Difficulty::Normal));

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
    load_map(ctx.assets, state, level, true, false);
    ctx.set_music(song_for_map(level));
    start_fade_in(state);
    state.mode = GameMode::DemoPlayback {
        demo_idx: demo_slot,
        offset: 0,
        count_left: 0,
        current_byte: 0,
        phase: 0,
        demo_done: false,
        cycle_step,
    };
}

/// Switches into `HighScores` on map 19 (`K4_MOD02.C:LoadLevelChunk(4)` / `Func5F59`), optionally entering name.
pub fn start_high_scores(
    ctx: &mut SimCtx<'_>,
    state: &mut GameState,
    entering: Option<(u32, u16)>,
    cycle_step: Option<u8>,
) {
    ctx.set_music(None);
    let mut entering_slot = None;
    if let Some((new_score, rescued)) = entering {
        for i in 0..8 {
            if state.high_scores[i].score < new_score
                || (state.high_scores[i].score == new_score
                    && state.high_scores[i].completed < rescued)
            {
                for j in (i + 1..8).rev() {
                    state.high_scores[j] = state.high_scores[j - 1].clone();
                }
                state.high_scores[i] = ck4_formats::HighScoreEntry {
                    name: String::new(),
                    score: new_score,
                    completed: rescued,
                };
                entering_slot = Some(i);
                break;
            }
        }
    }

    let map_idx = ctx
        .assets
        .ega
        .demos
        .get(4)
        .map(|d| d.map_index as usize)
        .unwrap_or(HIGH_SCORES_MAP_INDEX);
    state.difficulty = Difficulty::Normal;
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
    load_map(ctx.assets, state, map_idx, true, false);
    if state.origin_x != state.scroll_min_x || state.origin_y != state.scroll_min_y {
        state.origin_x = state.scroll_min_x;
        state.origin_y = state.scroll_min_y;
        crate::tile_anim::sync_anim_viewport(ctx.assets, state);
    }
    start_fade_in(state);
    state.mode = GameMode::HighScores {
        entering_slot,
        cursor_blink: 0,
        timer: 0,
        cycle_step,
        demo_offset: 0,
        count_left: 0,
        current_byte: 0,
        phase: 0,
        demo_done: false,
        edit_cursor: entering_slot.map(|_| 0),
        edit_original: String::new(),
    };
}

pub fn start_control_panel(
    _ctx: &mut SimCtx<'_>,
    state: &mut GameState,
    ingame: bool,
    return_to: ControlReturn,
    prefs: (u8, u8, bool, bool, bool),
) {
    reset_fade(state);
    let default_cursor = if ingame { 4 } else { 0 };
    state.panel_card_cursors[ControlCard::Main.index()] = default_cursor;
    state.panel_card_cursors[ControlCard::Sound.index()] = prefs.0 as usize;
    state.panel_card_cursors[ControlCard::Music.index()] = prefs.1 as usize;
    state.mode = GameMode::ControlPanel {
        stack: vec![(ControlCard::Main, default_cursor)],
        ingame,
        dirty: ingame,
        return_to,
        dialog: None,
        editing_slot: None,
        edit_cursor: None,
        flash_tick: 0,
        sound_choice: prefs.0,
        music_choice: prefs.1,
        two_button_firing: prefs.2,
        fix_jerky: prefs.3,
        svga_compat: prefs.4,
    };
}

pub fn start_help_viewer(
    ctx: &mut SimCtx<'_>,
    state: &mut GameState,
    article: Option<usize>,
    is_endtext: bool,
    return_to_world: bool,
    attract_cycle: Option<u8>,
    return_to_panel: bool,
) {
    if is_endtext {
        ctx.set_music(song_for_map(7));
    } else {
        ctx.set_music(None);
    }
    reset_fade(state);
    let mc = article.unwrap_or(state.help_menu_cursor).min(3);
    state.help_menu_cursor = mc;
    state.mode = GameMode::HelpViewer {
        article: if is_endtext { Some(0) } else { article },
        menu_cursor: mc,
        page_idx: 0,
        anim_tick: 0,
        is_endtext,
        return_to_world,
        from_attract: attract_cycle.is_some(),
        return_to_panel,
        attract_cycle_step: attract_cycle.unwrap_or(0),
    };
}

pub fn start_paddle_war(state: &mut GameState, return_to_world: bool, return_to_panel: bool) {
    reset_fade(state);
    let start_x = PADDLE_MIN_X + ((PADDLE_MAX_X - PADDLE_MIN_X) / 2);
    state.mode = GameMode::PaddleWar {
        kx: start_x,
        cx: start_x,
        bx: (BALL_MIN_X + (BALL_MAX_X - BALL_MIN_X) / 2) << 2,
        by: (BALL_MIN_Y + (BALL_MAX_Y - BALL_MIN_Y) / 2) << 2,
        bdx: 0,
        bdy: 0,
        ball: false,
        killball: true,
        lastscore: false,
        balltime: 70,
        speedup: 10,
        cycle: 0,
        kscore: 0,
        cscore: 0,
        result: None,
        return_to_world,
        return_to_panel,
    };
}

pub fn start_status_screen(ctx: &mut SimCtx<'_>, state: &mut GameState, return_to_world: bool) {
    reset_fade(state);
    ctx.play_sfx(0x22);
    state.mode = GameMode::StatusScreen {
        scroll_y: -0x98,
        closing: false,
        return_to_world,
    };
}

pub fn start_retry_menu(ctx: &mut SimCtx<'_>, state: &mut GameState, map_idx: usize) {
    reset_fade(state);
    ctx.set_music(None);
    state.mode = GameMode::RetryMenu {
        map_idx,
        selected: 0,
        blink_tick: 0,
    };
}

pub fn advance_attract_cycle(ctx: &mut SimCtx<'_>, state: &mut GameState, prev_step: u8) {
    let next = (prev_step + 1) % 7;
    match next {
        0 => start_terminator_intro(ctx, state, 0),
        1 => start_demo_playback(ctx, state, 0, 1),
        2 => start_star_wars_crawl(ctx, state, 2),
        3 => start_demo_playback(ctx, state, 1, 3),
        4 => start_high_scores(ctx, state, None, Some(4)),
        5 => start_demo_playback(ctx, state, 2, 5),
        _ => start_demo_playback(ctx, state, 3, 6),
    }
}

pub fn step_terminator_intro(
    ctx: &mut SimCtx<'_>,
    state: &mut GameState,
    input: &InputState,
    prev: &InputState,
    panel_prefs: (u8, u8, bool, bool, bool),
) {
    let GameMode::TerminatorIntro { phase, cycle_step } = state.mode.clone() else {
        return;
    };

    if input.help && !prev.help {
        start_help_viewer(ctx, state, None, false, false, Some(cycle_step), false);
        return;
    }

    let any_action = input.any_key
        || (input.start_confirm && !prev.start_confirm)
        || (input.jump && !prev.jump)
        || (input.fire && !prev.fire)
        || (input.escape && !prev.escape);
    if any_action {
        match phase {
            TerminatorPhase::Pan { .. } | TerminatorPhase::ScaleUp { .. } => {
                start_static_title_screen(ctx, state, cycle_step);
            }
            TerminatorPhase::Dissolve { .. } => {
                start_control_panel(
                    ctx,
                    state,
                    false,
                    ControlReturn::Attract { cycle_step },
                    panel_prefs,
                );
            }
        }
        return;
    }

    let next_phase = match phase {
        TerminatorPhase::Pan {
            mut acc,
            lim,
            mut credit_idx,
            mut credit_y,
            mut credit_step,
            mut credit_last_y,
        } => {
            acc += state.tics;
            // Exact `K4_MOD02.C:ScaleSprite(acc)`:
            if credit_step == -1 {
                credit_step = 0;
                credit_last_y = acc;
                credit_y = 0xf0;
            }
            if credit_step == 0 {
                credit_y -= (acc - credit_last_y) * 2;
                if credit_y < 0x64 {
                    credit_y = 0x64;
                    credit_step = 1;
                }
                credit_last_y = acc;
            } else if credit_step == 1 {
                if acc - credit_last_y > 0xc8 {
                    credit_step = 2;
                    credit_last_y = acc;
                }
            } else if credit_step == 2 {
                credit_y -= (acc - credit_last_y) * 2;
                if credit_y < -0x28 {
                    credit_y = -0x28;
                    credit_idx += 1;
                    if credit_idx < 4 {
                        credit_step = -1;
                    } else {
                        credit_step = 3;
                    }
                }
                credit_last_y = acc;
            }
            if acc > lim {
                TerminatorPhase::ScaleUp { step: 1 }
            } else {
                TerminatorPhase::Pan {
                    acc,
                    lim,
                    credit_idx,
                    credit_y,
                    credit_step,
                    credit_last_y,
                }
            }
        }
        TerminatorPhase::ScaleUp { step } => {
            if step >= 0x1e {
                TerminatorPhase::Dissolve { step: 0, hold: 0 }
            } else {
                TerminatorPhase::ScaleUp {
                    step: step + state.tics.max(1) as u16,
                }
            }
        }
        TerminatorPhase::Dissolve { step, hold } => {
            if step < 0x168 {
                TerminatorPhase::Dissolve {
                    step: step + state.tics.max(1) as u16,
                    hold: 0,
                }
            } else {
                let next_hold = hold + state.tics.max(1) as u16;
                if next_hold < 0x1a4 {
                    TerminatorPhase::Dissolve {
                        step,
                        hold: next_hold,
                    }
                } else {
                    advance_attract_cycle(ctx, state, cycle_step);
                    return;
                }
            }
        }
    };

    state.mode = GameMode::TerminatorIntro {
        phase: next_phase,
        cycle_step,
    };
}

pub fn step_title_screen(
    ctx: &mut SimCtx<'_>,
    state: &mut GameState,
    input: &InputState,
    prev: &InputState,
    panel_prefs: (u8, u8, bool, bool, bool),
) {
    let GameMode::TitleScreen {
        timer,
        cycle_step,
        wait_for_key,
    } = state.mode
    else {
        return;
    };
    if input.help && !prev.help {
        start_help_viewer(ctx, state, None, false, false, Some(cycle_step), false);
        return;
    }
    let any_action = (input.any_key && !prev.any_key)
        || (input.start_confirm && !prev.start_confirm)
        || (input.jump && !prev.jump)
        || (input.fire && !prev.fire)
        || (input.escape && !prev.escape);
    if any_action {
        start_control_panel(
            ctx,
            state,
            false,
            ControlReturn::Attract { cycle_step },
            panel_prefs,
        );
        return;
    }
    if wait_for_key {
        return;
    }
    if timer <= state.tics as u16 {
        advance_attract_cycle(ctx, state, cycle_step);
    } else {
        let next_timer = timer - state.tics as u16;
        if next_timer <= 18 && state.fade_dir == 0 && state.fade_level == 3 {
            start_fade_out(state);
        }
        state.mode = GameMode::TitleScreen {
            timer: next_timer,
            cycle_step,
            wait_for_key: false,
        };
    }
}

pub fn step_star_wars_crawl(
    ctx: &mut SimCtx<'_>,
    state: &mut GameState,
    input: &InputState,
    prev: &InputState,
    panel_prefs: (u8, u8, bool, bool, bool),
) {
    let GameMode::StarWarsCrawl {
        mut scroll_acc,
        max_rows,
        cycle_step,
    } = state.mode
    else {
        return;
    };
    if input.help && !prev.help {
        start_help_viewer(ctx, state, None, false, false, Some(cycle_step), false);
        return;
    }
    let any_action = input.any_key
        || (input.start_confirm && !prev.start_confirm)
        || (input.jump && !prev.jump)
        || (input.fire && !prev.fire)
        || (input.escape && !prev.escape);
    if any_action {
        start_control_panel(
            ctx,
            state,
            false,
            ControlReturn::Attract { cycle_step },
            panel_prefs,
        );
        return;
    }
    scroll_acc += state.tics;
    if scroll_acc >= max_rows {
        advance_attract_cycle(ctx, state, cycle_step);
    } else {
        state.mode = GameMode::StarWarsCrawl {
            scroll_acc,
            max_rows,
            cycle_step,
        };
    }
}

/// Steps `HelpViewer` / `EndText` (`K4_MOD05.C`). Returns `true` when exiting back to Control Panel.
pub fn step_help_viewer(
    ctx: &mut SimCtx<'_>,
    state: &mut GameState,
    input: &InputState,
    prev: &InputState,
) -> bool {
    let GameMode::HelpViewer {
        mut article,
        mut menu_cursor,
        mut page_idx,
        mut anim_tick,
        is_endtext,
        return_to_world,
        from_attract,
        return_to_panel,
        attract_cycle_step,
    } = state.mode
    else {
        return false;
    };

    anim_tick = anim_tick.wrapping_add(state.tics.max(1) as u16);

    let exit_viewer = |ctx: &mut SimCtx<'_>, state: &mut GameState| -> bool {
        if is_endtext {
            let final_score = state.score;
            let rescued = state.council_rescued as u16;
            start_high_scores(ctx, state, Some((final_score, rescued)), None);
            false
        } else if return_to_panel {
            true
        } else if from_attract {
            advance_attract_cycle(ctx, state, attract_cycle_step);
            false
        } else if return_to_world {
            ctx.set_music(song_for_map(state.current_map));
            state.mode = GameMode::WorldMap;
            false
        } else {
            ctx.set_music(song_for_map(state.current_map));
            state.mode = GameMode::PlayingLevel;
            false
        }
    };

    if is_endtext {
        let raw: &[u8] = if ctx.assets.ega.end_text.is_empty() {
            b"Commander Keen Saved the Oracle!"
        } else {
            &ctx.assets.ega.end_text
        };
        let page_count = parse_help_pages(raw).len().max(1);
        if crate::sim::any_user_input(input, prev) {
            if page_idx + 1 < page_count {
                page_idx += 1;
                anim_tick = 0;
            } else {
                return exit_viewer(ctx, state);
            }
        }
    } else if input.escape && !prev.escape {
        if article.is_some() {
            article = None;
            page_idx = 0;
            anim_tick = 0;
        } else {
            return exit_viewer(ctx, state);
        }
    } else if let Some(art_idx) = article {
        let raw: &[u8] = ctx
            .assets
            .ega
            .help_texts
            .get(art_idx.min(3))
            .map(|v| v.as_slice())
            .unwrap_or(b"");
        let page_count = parse_help_pages(raw).len().max(1);

        let want_prev = (input.up && !prev.up)
            || (input.left && !prev.left)
            || (input.page_up && !prev.page_up);
        let want_next = (input.down && !prev.down)
            || (input.right && !prev.right)
            || (input.page_down && !prev.page_down);

        if want_prev {
            if page_idx > 0 {
                page_idx -= 1;
                anim_tick = 0;
            }
        } else if want_next && page_idx + 1 < page_count {
            page_idx += 1;
            anim_tick = 0;
        }
    } else {
        if input.up && !prev.up {
            menu_cursor = menu_cursor.saturating_sub(1);
            state.help_menu_cursor = menu_cursor;
        } else if input.down && !prev.down {
            menu_cursor = (menu_cursor + 1).min(3);
            state.help_menu_cursor = menu_cursor;
        } else if (input.enter && !prev.enter)
            || (input.start_confirm && !prev.start_confirm)
            || (input.jump && !prev.jump)
            || (input.pogo && !prev.pogo)
            || (input.fire && !prev.fire)
        {
            state.help_menu_cursor = menu_cursor;
            article = Some(menu_cursor);
            page_idx = 0;
            anim_tick = 0;
        }
    }

    state.mode = GameMode::HelpViewer {
        article,
        menu_cursor,
        page_idx,
        anim_tick,
        is_endtext,
        return_to_world,
        from_attract,
        return_to_panel,
        attract_cycle_step,
    };
    false
}

pub fn step_status_screen(
    ctx: &mut SimCtx<'_>,
    state: &mut GameState,
    input: &InputState,
    prev: &InputState,
) {
    let GameMode::StatusScreen {
        mut scroll_y,
        mut closing,
        return_to_world,
    } = state.mode
    else {
        return;
    };

    let want_close = input.any_key
        || (input.status && !prev.status)
        || (input.start_confirm && !prev.start_confirm)
        || (input.escape && !prev.escape)
        || (input.jump && !prev.jump)
        || (input.fire && !prev.fire)
        || (input.pogo && !prev.pogo);

    if !closing {
        if scroll_y < 0 {
            scroll_y = (scroll_y + 8 * state.tics).min(0);
        } else if want_close {
            closing = true;
            scroll_y = -0x10;
            ctx.play_sfx(0x23);
        }
    } else {
        scroll_y -= 8 * state.tics;
        if scroll_y <= -0xa8 {
            state.mode = if return_to_world {
                GameMode::WorldMap
            } else {
                GameMode::PlayingLevel
            };
            return;
        }
    }

    state.mode = GameMode::StatusScreen {
        scroll_y,
        closing,
        return_to_world,
    };
}

pub fn step_retry_menu(
    ctx: &mut SimCtx<'_>,
    state: &mut GameState,
    input: &InputState,
    prev: &InputState,
) {
    let GameMode::RetryMenu {
        map_idx,
        mut selected,
        mut blink_tick,
    } = state.mode
    else {
        return;
    };
    blink_tick = blink_tick.wrapping_add(state.tics as u16);

    if input.up && !prev.up {
        selected = 0;
    } else if input.down && !prev.down {
        selected = 1;
    }

    if input.escape && !prev.escape {
        load_map(ctx.assets, state, 0, false, true);
        start_fade_in(state);
        state.mode = GameMode::WorldMap;
        ctx.set_music(song_for_map(0));
        return;
    }

    if (input.start_confirm && !prev.start_confirm)
        || (input.jump && !prev.jump)
        || (input.pogo && !prev.pogo)
        || (input.fire && !prev.fire)
    {
        if selected == 0 {
            if map_idx == WORLD_MAP_INDEX {
                load_map(ctx.assets, state, WORLD_MAP_INDEX, false, false);
                start_fade_in(state);
                state.mode = GameMode::WorldMap;
                ctx.set_music(song_for_map(WORLD_MAP_INDEX));
            } else {
                load_map(ctx.assets, state, map_idx, false, false);
                reset_fade(state);
                state.mode = GameMode::LevelIntro {
                    map_idx,
                    timer: 60,
                    anim_step: 0,
                };
                ctx.set_music(song_for_map(map_idx));
            }
        } else {
            load_map(ctx.assets, state, WORLD_MAP_INDEX, false, true);
            start_fade_in(state);
            state.mode = GameMode::WorldMap;
            ctx.set_music(song_for_map(WORLD_MAP_INDEX));
        }
        return;
    }

    state.mode = GameMode::RetryMenu {
        map_idx,
        selected,
        blink_tick,
    };
}

/// Faithful port of `ID_US_2.C:USL_PlayPong` (1/4-px ball coordinates).
/// Returns `true` when exiting back to the Control Panel.
pub fn step_paddle_war(
    ctx: &mut SimCtx<'_>,
    state: &mut GameState,
    input: &InputState,
    prev: &InputState,
) -> bool {
    let GameMode::PaddleWar {
        mut kx,
        mut cx,
        mut bx,
        mut by,
        mut bdx,
        mut bdy,
        mut ball,
        mut killball,
        mut lastscore,
        mut balltime,
        mut speedup,
        mut cycle,
        mut kscore,
        mut cscore,
        mut result,
        return_to_world,
        return_to_panel,
    } = state.mode
    else {
        return false;
    };

    if (input.escape && !prev.escape)
        || (result.is_some()
            && (input.any_key
                || (input.start_confirm && !prev.start_confirm)
                || (input.jump && !prev.jump)
                || (input.fire && !prev.fire)
                || (input.escape && !prev.escape)))
    {
        if return_to_panel {
            return true;
        }
        state.mode = if return_to_world {
            GameMode::WorldMap
        } else {
            GameMode::PlayingLevel
        };
        return false;
    }

    if result.is_none() {
        let sub_tics = state.tics.clamp(1, 4);
        for _ in 0..sub_tics {
            if input.left && kx > PADDLE_MIN_X {
                kx -= 2;
            } else if input.right && kx < PADDLE_MAX_X {
                kx += 2;
            }

            if killball {
                ball = false;
                balltime = 70;
                speedup = 10;
                killball = false;
            }

            if ball {
                let cur_cycle = cycle;
                cycle = cycle.wrapping_add(1);
                if (cur_cycle % 3) != 0 {
                    let mut x = bx >> 2;
                    if (x & 1) == 0 {
                        x += crate::rng::next_rnd(ctx.assets, &mut state.rnd_index) & 1;
                    }
                    if cx + 6 < x && cx < PADDLE_MAX_X {
                        cx += 1;
                    } else if cx + 6 > x && cx > PADDLE_MIN_X {
                        cx -= 1;
                    }
                }
            }

            if !ball {
                if balltime <= 1 {
                    ball = true;
                    bdx = 1 - (crate::rng::next_rnd(ctx.assets, &mut state.rnd_index) % 3);
                    bdy = if lastscore { -3 } else { 3 };
                    bx = (BALL_MIN_X + (BALL_MAX_X - BALL_MIN_X) / 2) << 2;
                    by = (BALL_MIN_Y + (BALL_MAX_Y - BALL_MIN_Y) / 2) << 2;
                } else {
                    balltime -= 1;
                }
            }

            if !ball {
                continue;
            }

            let nx = (bx + bdx) >> 2;
            if nx > BALL_MAX_X || nx < BALL_MIN_X {
                ctx.play_sfx(0x30);
                bdx = -bdx;
            }
            bx += bdx;

            let ny = (by + bdy) >> 2;
            if ny > BALL_MAX_Y {
                killball = true;
                lastscore = false;
                cscore += 1;
                ctx.play_sfx(0x32);
                if cscore >= 21 {
                    result = Some(false);
                    break;
                }
            } else if ny < BALL_MIN_Y {
                killball = true;
                lastscore = true;
                kscore += 1;
                ctx.play_sfx(0x33);
                if kscore >= 21 {
                    result = Some(true);
                    break;
                }
            }
            by += bdy;

            if !killball {
                let x = bx >> 2;
                let y = by >> 2;
                let mut rx = None;
                if bdy < 0 && y >= C_PADDLE_Y && y < C_PADDLE_Y + 3 && x >= (cx - 5) && x < (cx + 11) {
                    rx = Some(cx);
                    ctx.play_sfx(0x31);
                } else if bdy > 0
                    && y >= (K_PADDLE_Y - 3)
                    && y < K_PADDLE_Y
                    && x >= (kx - 5)
                    && x < (kx + 11)
                {
                    if (bdy >> 2) < 3 {
                        if speedup <= 1 {
                            bdy += 1;
                            speedup = 10;
                        } else {
                            speedup -= 1;
                        }
                    }
                    rx = Some(kx);
                    ctx.play_sfx(0x2F);
                }
                if let Some(paddle_x) = rx {
                    bdy = -bdy;
                    bdx = ((x + 5 - paddle_x) >> 1) - 4;
                    if bdx == 0 {
                        bdx = -1;
                    }
                }
            }
        }
    }

    state.mode = GameMode::PaddleWar {
        kx,
        cx,
        bx,
        by,
        bdx,
        bdy,
        ball,
        killball,
        lastscore,
        balltime,
        speedup,
        cycle,
        kscore,
        cscore,
        result,
        return_to_world,
        return_to_panel,
    };
    false
}

/// Music table `g_396[20]` from `K4_MOD04.C:StartMusic` (`Func91EE`).
pub fn song_for_map(map_idx: usize) -> Option<usize> {
    const SONGS: [i8; 20] = [
        0,  // 0: Shadowlands
        4,  // 1: Border Village
        3,  // 2: Slug Village
        3,  // 3: The Perilous Pit
        2,  // 4: Cave of the Descendents
        2,  // 5: Chasm of Chills
        4,  // 6: Crystalus
        3,  // 7: Hillville
        1,  // 8: Sand Yego
        1,  // 9: Miragia
        1,  // 10: Lifewater Oasis
        2,  // 11: Pyramid of the Moons
        2,  // 12: Pyramid of the Shadows
        2,  // 13: Pyramid of the Gnosticene Ancients
        2,  // 14: Pyramid of the Forbidden
        2,  // 15: Isle of Tar
        2,  // 16: Isle of Fire
        1,  // 17: Well of Wishes
        3,  // 18: Bean-with-Bacon Megarocket
        -1, // 19: High Scores
    ];
    SONGS.get(map_idx).copied().filter(|&s| s >= 0).map(|s| s as usize)
}
