//! Scripted scenes for `ck4-hdpack render` and `bench`: each builds a `KeenSim` in a fixed,
//! deterministic state (RNG clock pinned, scripted input), the way the renderer's golden tests
//! force states.

use ck4_formats::Keen4Assets;
use ck4_sim::{
    ControlCard, ControlDialog, ControlAction, ControlReturn, DialogOutcome, DialogPage, DialogSpeaker, Difficulty,
    GameMode, InputState, KeenSim,
};

/// Scene names with a one-line description.
pub const SCENES: &[(&str, &str)] = &[
    ("title", "title screen"),
    ("worldmap", "world map after a short walk"),
    ("level1", "level 1 (Border Village) a few seconds after the start"),
    ("levelintro", "the 'Keen enters' window over level 1"),
    ("status", "status screen over level 1"),
    ("help", "help viewer, first page of the first article"),
    ("helpmenu", "help viewer menu"),
    ("controlpanel", "control panel main card"),
    ("panel-dialog", "control panel with the quit confirmation"),
    ("dialog", "Princess Lindsey's dialog over level 1"),
    ("highscores", "high-score table"),
    ("gameover", "game over window over level 1"),
];

fn new_sim(a: &Keen4Assets) -> KeenSim {
    let mut s = KeenSim::new(a);
    s.state.wall_clock_hundredths = Some(42);
    s.display.widescreen = false;
    s
}

fn script_right(i: usize) -> InputState {
    InputState { right: true, jump: (i / 20) % 3 == 1, fire: i % 37 < 3, ..InputState::default() }
}

fn script_walk(i: usize) -> InputState {
    InputState {
        right: (i / 60) % 4 == 0,
        down: (i / 60) % 4 == 1,
        left: (i / 60) % 4 == 2,
        up: (i / 60) % 4 == 3,
        ..InputState::default()
    }
}

/// Level `map` after `steps` sim ticks of running right.
pub fn level_sim(a: &Keen4Assets, map: usize, steps: usize) -> KeenSim {
    let mut s = new_sim(a);
    s.warp_to_level(a, map, Difficulty::Normal);
    if map != 0 {
        s.state.mode = GameMode::PlayingLevel;
    }
    s.state.fade_level = 3;
    for i in 1..=steps {
        s.step(a, script_right(i));
    }
    s.state.fade_level = 3;
    s
}

fn world_sim(a: &Keen4Assets) -> KeenSim {
    let mut s = new_sim(a);
    s.new_game(a, Difficulty::Normal);
    s.state.wall_clock_hundredths = Some(42);
    s.state.fade_level = 3;
    for i in 1..=20 {
        s.step(a, script_walk(i));
    }
    s.state.fade_level = 3;
    // New games start on the right scroll limit; pull the camera into the map.
    s.state.origin_x -= 0x380;
    s
}

fn with_mode(a: &Keen4Assets, src: &KeenSim, mode: GameMode) -> KeenSim {
    let mut s = new_sim(a);
    s.state = src.state.clone();
    s.display = src.display;
    s.state.mode = mode;
    s.state.fade_level = 3;
    s
}

fn panel(dialog: Option<ControlDialog>) -> GameMode {
    GameMode::ControlPanel {
        stack: vec![(ControlCard::Main, 1)],
        ingame: dialog.is_some(),
        dirty: false,
        return_to: ControlReturn::Attract { cycle_step: 0 },
        dialog,
        editing_slot: None,
        edit_cursor: None,
        flash_tick: 0,
        sound_choice: 2,
        music_choice: 1,
        two_button_firing: false,
        fix_jerky: false,
        svga_compat: false,
    }
}

fn help(article: Option<usize>, menu_cursor: usize, page_idx: usize) -> GameMode {
    GameMode::HelpViewer {
        article,
        menu_cursor,
        page_idx,
        anim_tick: 0,
        is_endtext: false,
        return_to_world: false,
        from_attract: true,
        return_to_panel: false,
        attract_cycle_step: 0,
    }
}

/// Builds a scene by name (see [`SCENES`]); `wide` selects the 426x240 viewport.
pub fn build_scene(a: &Keen4Assets, name: &str, wide: bool) -> Result<KeenSim, String> {
    let blank = new_sim(a);
    let mut s = match name {
        "title" => with_mode(a, &blank, GameMode::TitleScreen { timer: 100, cycle_step: 0, wait_for_key: false }),
        "worldmap" => world_sim(a),
        "level1" | "level" => level_sim(a, 1, 260),
        "levelintro" => {
            with_mode(a, &level_sim(a, 1, 260), GameMode::LevelIntro { map_idx: 1, timer: 10, anim_step: 30 })
        }
        "status" => {
            let mut s = with_mode(
                a,
                &level_sim(a, 1, 260),
                GameMode::StatusScreen { scroll_y: 0, closing: false, return_to_world: false },
            );
            s.state.gems = [1, 0, 1, 0];
            s.state.ammo = 42;
            s.state.score = 1_234_567;
            s.state.drops = 7;
            s.state.has_wetsuit = true;
            s.state.council_rescued = 3;
            s
        }
        "help" => with_mode(a, &blank, help(Some(0), 0, 1)),
        "helpmenu" => with_mode(a, &blank, help(None, 2, 0)),
        "controlpanel" => with_mode(a, &blank, panel(None)),
        "panel-dialog" => with_mode(
            a,
            &blank,
            panel(Some(ControlDialog::Confirm {
                line1: "Quit to DOS?".into(),
                line2: "Press Y to quit".into(),
                line3: "ESC to back out".into(),
                action: ControlAction::Quit,
            })),
        ),
        "dialog" => with_mode(
            a,
            &level_sim(a, 1, 260),
            GameMode::NpcDialog {
                pages: vec![DialogPage {
                    speaker: DialogSpeaker::PrincessLindsey,
                    header: Some(a.exe.lindsey_header.clone()),
                    body: a.exe.lindsey_lines[0].clone(),
                    extra_pic: None,
                    wait_tics: 30,
                }],
                page_idx: 0,
                lock_ticks: 0,
                outcome: DialogOutcome::ResumeLevel,
                music: None,
            },
        ),
        "highscores" => {
            let mut s = new_sim(a);
            s.open_high_scores(a);
            for _ in 0..40 {
                s.step(a, InputState::default());
            }
            s.state.fade_level = 3;
            s
        }
        "gameover" => with_mode(a, &level_sim(a, 1, 260), GameMode::GameOver { timer: 10 }),
        other => {
            let names: Vec<&str> = SCENES.iter().map(|(n, _)| *n).collect();
            return Err(format!("unknown scene '{other}'; scenes: {}", names.join(", ")));
        }
    };
    s.display.widescreen = wide;
    Ok(s)
}

/// Advances a level scene one tick with the scripted "run right" input (used by `bench`).
pub fn step_level(a: &Keen4Assets, sim: &mut KeenSim, tick: usize) {
    sim.step(a, script_right(tick));
    sim.state.fade_level = 3;
}
