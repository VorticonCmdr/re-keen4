//! Shared golden-case builders for the renderer tests (`render_golden`, `render_hd`).
//! See `render_golden.rs` for the recorder's environment variables.

#![allow(dead_code)]

use std::collections::{BTreeMap, HashMap, HashSet};
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::path::{Path, PathBuf};

use ck4_formats::{HighScoreEntry, Keen4Assets, PalettePreset, MASK_OR_FLAG, TRANSPARENT};
use ck4_sim::attract::{self, card_meta, parse_help_pages};
use ck4_sim::obj::{ExtraSprite, ACTIVE_NO, CLASS_BERKELOID};
use ck4_sim::{
    render_frame, CheatFlags, ControlAction, ControlCard, ControlDialog, ControlReturn,
    DebugOverlays, DialogOutcome, DialogPage, DialogSpeaker, Difficulty, GameMode, GameState,
    InputState, KeenSim, SimCtx, TerminatorPhase, WIDE_H, WIDE_W,
};

pub const GOLDEN_PATH: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/golden/render_golden.txt");
pub const PPM_DIR: &str = concat!(env!("CARGO_TARGET_TMPDIR"), "/render_golden");

/// Value every output byte is pre-filled with before a render, so a pixel the renderer
/// forgets to write shows up in the hash instead of inheriting the previous case's frame.
pub const SENTINEL: u8 = 0x5A;

// ---------------------------------------------------------------------------------------------
// Recorder
// ---------------------------------------------------------------------------------------------

pub fn fnv1a64(w: usize, h: usize, rgba: &[u8]) -> u64 {
    const OFFSET: u64 = 0xcbf2_9ce4_8422_2325;
    const PRIME: u64 = 0x0000_0100_0000_01b3;
    let mut hash = OFFSET;
    let mut eat = |b: u8| {
        hash ^= b as u64;
        hash = hash.wrapping_mul(PRIME);
    };
    for b in (w as u32).to_le_bytes() {
        eat(b);
    }
    for b in (h as u32).to_le_bytes() {
        eat(b);
    }
    for &b in rgba {
        eat(b);
    }
    hash
}

pub fn sanitise(name: &str) -> String {
    name.chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || matches!(c, '.' | '=' | '-' | '_') {
                c
            } else {
                '_'
            }
        })
        .collect()
}

pub fn write_ppm(name: &str, w: usize, h: usize, rgba: &[u8]) -> PathBuf {
    let dir = Path::new(PPM_DIR);
    std::fs::create_dir_all(dir).expect("create PPM directory");
    let path = dir.join(format!("{}.ppm", sanitise(name)));
    let mut data = format!("P6\n{w} {h}\n255\n").into_bytes();
    data.reserve(w * h * 3);
    for px in rgba.chunks_exact(4) {
        data.extend_from_slice(&px[..3]);
    }
    std::fs::write(&path, data).expect("write PPM");
    path
}

/// Called for every case instead of the golden comparison: `(case index, full name, sim, assets)`.
pub type Visitor<'v> = Box<dyn FnMut(usize, &str, &KeenSim, &Keen4Assets) + 'v>;

pub struct Rec<'v> {
    /// Visitor mode (see [`Rec::visitor`]): no golden file, no hashing.
    visit: Option<Visitor<'v>>,
    bless: bool,
    dump_all: bool,
    verbose: bool,
    expected: HashMap<String, String>,
    expected_order: Vec<String>,
    pub got: Vec<(String, String)>,
    seen: HashSet<String>,
    duplicates: Vec<String>,
    mismatched: Vec<(String, String, String)>,
    ppms: Vec<PathBuf>,
    buf: Vec<u8>,
}

impl<'v> Rec<'v> {
    pub fn new() -> Self {
        let bless = std::env::var_os("CK4_BLESS").is_some_and(|v| v == "1");
        let mut expected = HashMap::new();
        let mut expected_order = Vec::new();
        if !bless {
            let text = std::fs::read_to_string(GOLDEN_PATH).unwrap_or_else(|e| {
                panic!("cannot read {GOLDEN_PATH}: {e}\nrecord it with CK4_BLESS=1")
            });
            for line in text.lines() {
                if line.is_empty() {
                    continue;
                }
                let (name, value) = line
                    .split_once('\t')
                    .unwrap_or_else(|| panic!("malformed golden line: {line:?}"));
                expected.insert(name.to_string(), value.to_string());
                expected_order.push(name.to_string());
            }
        }
        Self {
            visit: None,
            bless,
            dump_all: std::env::var_os("CK4_GOLDEN_DUMP").is_some_and(|v| v == "1"),
            verbose: std::env::var_os("CK4_GOLDEN_VERBOSE").is_some_and(|v| v == "1"),
            expected,
            expected_order,
            got: Vec::new(),
            seen: HashSet::new(),
            duplicates: Vec::new(),
            mismatched: Vec::new(),
            ppms: Vec::new(),
            buf: Vec::new(),
        }
    }

    /// A recorder that calls `visit` for every case instead of rendering and comparing.
    pub fn visitor(visit: impl FnMut(usize, &str, &KeenSim, &Keen4Assets) + 'v) -> Self {
        Self {
            visit: Some(Box::new(visit)),
            bless: false,
            dump_all: false,
            verbose: false,
            expected: HashMap::new(),
            expected_order: Vec::new(),
            got: Vec::new(),
            seen: HashSet::new(),
            duplicates: Vec::new(),
            mismatched: Vec::new(),
            ppms: Vec::new(),
            buf: Vec::new(),
        }
    }

    pub fn note(&self, msg: impl FnOnce() -> String) {
        if self.verbose {
            eprintln!("[golden] {}", msg());
        }
    }

    /// Renders one frame. The case name gets `/classic` or `/wide` appended from the sim's
    /// display config, so every name states its viewport.
    pub fn shot(&mut self, name: &str, sim: &KeenSim, assets: &Keen4Assets) {
        let full = format!(
            "{name}/{}",
            if sim.display.widescreen { "wide" } else { "classic" }
        );
        assert!(!full.contains('\t') && !full.contains('\n'), "bad case name {full:?}");
        if let Some(visit) = self.visit.as_mut() {
            visit(self.got.len(), &full, sim, assets);
            if !self.seen.insert(full.clone()) {
                self.duplicates.push(full.clone());
            }
            self.got.push((full, String::new()));
            return;
        }
        self.buf.clear();
        self.buf.resize(WIDE_W * WIDE_H * 4, SENTINEL);
        let buf = &mut self.buf;
        let rendered = catch_unwind(AssertUnwindSafe(|| render_frame(sim, assets, buf)));
        let (value, dims) = match rendered {
            Ok((w, h)) => {
                if self.buf.len() == w * h * 4 {
                    (format!("{w}x{h}\t{:016x}", fnv1a64(w, h, &self.buf)), Some((w, h)))
                } else {
                    (format!("{w}x{h}\tBADLEN{}", self.buf.len()), None)
                }
            }
            Err(_) => ("0x0\tPANICKED".to_string(), None),
        };
        if !self.seen.insert(full.clone()) {
            self.duplicates.push(full.clone());
        }
        if !self.bless {
            if let Some(exp) = self.expected.get(&full) {
                if *exp != value {
                    if let Some((w, h)) = dims {
                        self.ppms.push(write_ppm(&full, w, h, &self.buf));
                    }
                    self.mismatched.push((full.clone(), exp.clone(), value.clone()));
                }
            }
        }
        if self.dump_all {
            if let Some((w, h)) = dims {
                write_ppm(&full, w, h, &self.buf);
            }
        }
        self.got.push((full, value));
    }

    /// Classic and widescreen. Leaves the sim in classic.
    pub fn both(&mut self, name: &str, sim: &mut KeenSim, assets: &Keen4Assets) {
        for ws in [false, true] {
            sim.display.widescreen = ws;
            self.shot(name, sim, assets);
        }
        sim.display.widescreen = false;
    }

    /// Fade levels `0..=5` at the sim's current viewport; restores the fade level.
    pub fn fades(&mut self, name: &str, sim: &mut KeenSim, assets: &Keen4Assets) {
        let old = sim.state.fade_level;
        for f in 0..=5u8 {
            sim.state.fade_level = f;
            self.shot(&format!("{name}/fade={f}"), sim, assets);
        }
        sim.state.fade_level = old;
    }

    pub fn finish(self) {
        if self.visit.is_some() {
            assert!(self.duplicates.is_empty(), "duplicate case names: {:#?}", self.duplicates);
            return;
        }
        let mut text = String::new();
        for (name, value) in &self.got {
            text.push_str(name);
            text.push('\t');
            text.push_str(value);
            text.push('\n');
        }

        let mut prefixes: BTreeMap<&str, usize> = BTreeMap::new();
        for (name, _) in &self.got {
            *prefixes.entry(name.split('/').next().unwrap_or("")).or_default() += 1;
        }
        eprintln!("[golden] {} cases", self.got.len());
        for (p, n) in &prefixes {
            eprintln!("[golden]   {p:<12} {n}");
        }

        assert!(
            self.duplicates.is_empty(),
            "duplicate case names (fix the test): {:#?}",
            self.duplicates
        );
        let broken: Vec<&str> = self
            .got
            .iter()
            .filter(|(_, v)| v.contains("PANICKED") || v.contains("BADLEN"))
            .map(|(n, _)| n.as_str())
            .collect();

        if self.bless {
            assert!(
                broken.is_empty(),
                "refusing to bless: render_frame panicked or returned a wrong-sized buffer for {broken:#?}"
            );
            let path = Path::new(GOLDEN_PATH);
            std::fs::create_dir_all(path.parent().unwrap()).expect("create golden directory");
            std::fs::write(path, text).expect("write golden file");
            eprintln!("[golden] blessed {GOLDEN_PATH}");
            return;
        }

        let missing: Vec<&String> = self
            .expected_order
            .iter()
            .filter(|n| !self.seen.contains(*n))
            .collect();
        let extra: Vec<&String> = self
            .got
            .iter()
            .map(|(n, _)| n)
            .filter(|n| !self.expected.contains_key(*n))
            .collect();
        let order_differs = missing.is_empty()
            && extra.is_empty()
            && self
                .got
                .iter()
                .map(|(n, _)| n)
                .ne(self.expected_order.iter());

        if self.mismatched.is_empty() && missing.is_empty() && extra.is_empty() && !order_differs {
            return;
        }

        let mut report = String::from("render golden comparison failed\n");
        if !self.mismatched.is_empty() {
            report.push_str(&format!("\n{} MISMATCHING case(s):\n", self.mismatched.len()));
            for (name, exp, got) in &self.mismatched {
                report.push_str(&format!(
                    "  {name}\n      expected {}\n      got      {}\n",
                    exp.replace('\t', " "),
                    got.replace('\t', " ")
                ));
            }
            report.push_str(&format!(
                "  {} mismatching frame(s) written as PPM to {PPM_DIR}\n",
                self.ppms.len()
            ));
        }
        if !missing.is_empty() {
            report.push_str(&format!(
                "\n{} MISSING case(s) (in the golden file, not produced):\n",
                missing.len()
            ));
            for n in &missing {
                report.push_str(&format!("  {n}\n"));
            }
        }
        if !extra.is_empty() {
            report.push_str(&format!(
                "\n{} EXTRA case(s) (produced, not in the golden file):\n",
                extra.len()
            ));
            for n in &extra {
                report.push_str(&format!("  {n}\n"));
            }
        }
        if order_differs {
            report.push_str("\ncase ORDER differs from the golden file\n");
        }
        report.push_str("\nif the change is intended, re-record with CK4_BLESS=1\n");
        panic!("{report}");
    }
}

// ---------------------------------------------------------------------------------------------
// Sim construction helpers
// ---------------------------------------------------------------------------------------------

pub fn load_assets() -> Keen4Assets {
    let base = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../game");
    let game_dir = ck4_formats::resolve_game_dir(&base);
    let exe = std::fs::read(ck4_formats::find_game_exe(&game_dir).unwrap()).unwrap();
    let ega = std::fs::read(game_dir.join("EGAGRAPH.CK4")).unwrap();
    let maps = std::fs::read(game_dir.join("GAMEMAPS.CK4")).unwrap();
    let audio = std::fs::read(game_dir.join("AUDIO.CK4")).unwrap();
    Keen4Assets::from_bytes(&exe, &ega, &maps, &audio).unwrap()
}

/// New sim with the RNG clock seed pinned and the classic viewport.
pub fn new_sim(a: &Keen4Assets) -> KeenSim {
    let mut s = KeenSim::new(a);
    s.state.wall_clock_hundredths = Some(42);
    s.display.widescreen = false;
    s
}

/// `KeenSim` is not `Clone`; this copies the parts that matter to the renderer.
pub fn fork(a: &Keen4Assets, src: &KeenSim) -> KeenSim {
    let mut s = new_sim(a);
    s.state = src.state.clone();
    s.display = src.display;
    s.debug = src.debug;
    s.save_slots = src.save_slots.clone();
    s
}

pub fn level_sim(a: &Keen4Assets, map: usize) -> KeenSim {
    let mut s = new_sim(a);
    s.warp_to_level(a, map, Difficulty::Normal);
    if map != 0 {
        s.state.mode = GameMode::PlayingLevel;
    }
    s.state.fade_level = 3;
    s
}

pub fn world_sim(a: &Keen4Assets) -> KeenSim {
    let mut s = new_sim(a);
    s.new_game(a, Difficulty::Normal);
    s.state.wall_clock_hundredths = Some(42);
    s.state.fade_level = 3;
    s
}

pub fn with_ctx<R>(
    sim: &mut KeenSim,
    a: &Keen4Assets,
    f: impl FnOnce(&mut SimCtx<'_>, &mut GameState) -> R,
) -> R {
    let mut sounds = Vec::new();
    let mut ctx = SimCtx {
        assets: a,
        sounds: &mut sounds,
        cheats: sim.cheats,
        assist: sim.assist,
        display: sim.display,
    };
    f(&mut ctx, &mut sim.state)
}

/// Deterministic scripted input.
pub fn script(i: usize, kind: u8) -> InputState {
    let mut inp = InputState::default();
    match kind {
        // run right, jump and shoot
        0 => {
            inp.right = true;
            inp.jump = (i / 20) % 3 == 1;
            inp.fire = i % 37 < 3;
        }
        // pogo back and forth, shoot up and down
        1 => {
            inp.right = (i / 90) % 2 == 0;
            inp.left = !inp.right;
            inp.pogo = i % 50 < 3;
            inp.fire = i % 23 < 3;
            inp.up = (i / 45) % 4 == 3;
            inp.down = (i / 45) % 4 == 1;
        }
        // swim / wander in all directions
        2 => {
            inp.right = (i / 70) % 3 != 2;
            inp.left = (i / 70) % 3 == 2;
            inp.down = (i / 40) % 2 == 0;
            inp.up = !inp.down;
            inp.jump = i % 10 < 5;
            inp.fire = i % 31 < 3;
        }
        // run left, jump and shoot
        4 => {
            inp.left = true;
            inp.jump = (i / 20) % 3 == 1;
            inp.fire = i % 37 < 3;
        }
        // world map walk
        3 => {
            inp.right = (i / 60) % 4 == 0;
            inp.down = (i / 60) % 4 == 1;
            inp.left = (i / 60) % 4 == 2;
            inp.up = (i / 60) % 4 == 3;
        }
        _ => {}
    }
    inp
}

pub fn mode_tag(m: &GameMode) -> &'static str {
    match m {
        GameMode::TerminatorIntro { .. } => "TerminatorIntro",
        GameMode::TitleScreen { .. } => "TitleScreen",
        GameMode::StarWarsCrawl { .. } => "StarWarsCrawl",
        GameMode::DemoPlayback { .. } => "DemoPlayback",
        GameMode::HighScores { .. } => "HighScores",
        GameMode::ControlPanel { .. } => "ControlPanel",
        GameMode::LevelIntro { .. } => "LevelIntro",
        GameMode::WorldMap => "WorldMap",
        GameMode::PlayingLevel => "PlayingLevel",
        GameMode::StatusScreen { .. } => "StatusScreen",
        GameMode::NpcDialog { .. } => "NpcDialog",
        GameMode::RetryMenu { .. } => "RetryMenu",
        GameMode::GameOver { .. } => "GameOver",
        GameMode::HelpViewer { .. } => "HelpViewer",
        GameMode::PaddleWar { .. } => "PaddleWar",
        GameMode::DebugWarpPrompt { .. } => "DebugWarpPrompt",
    }
}

pub fn describe(sim: &KeenSim) -> String {
    let st = &sim.state;
    let used = st.objs.iter().filter(|o| o.used).count();
    let prio3 = st
        .objs
        .iter()
        .filter(|o| o.used && o.active != ACTIVE_NO && o.priority >= 3)
        .count();
    let shots = st
        .objs
        .iter()
        .filter(|o| o.used && o.obclass == ck4_sim::obj::CLASS_KEEN_SHOT)
        .count();
    let (kx, ky, ks) = st
        .objs
        .first()
        .map(|o| (o.x, o.y, o.shapenum))
        .unwrap_or((0, 0, 0));
    format!(
        "mode={} map={} fade={} origin=({:#x},{:#x}) objs={used} shots={shots} prio3={prio3} keen=({kx:#x},{ky:#x}) shape={ks} score={} lives={}",
        mode_tag(&st.mode),
        st.current_map,
        st.fade_level,
        st.origin_x,
        st.origin_y,
        st.score,
        st.lives
    )
}

/// Sets the EGA pel-pan (`(origin_x >> 4) & 6`) without moving the camera by more than 7 pixels.
pub fn set_pan(st: &mut GameState, pan: i32) {
    st.origin_x = (st.origin_x & !0x7f) | (pan << 4);
}

// --- mode builders ---------------------------------------------------------------------------

pub fn term(phase: TerminatorPhase) -> GameMode {
    GameMode::TerminatorIntro { phase, cycle_step: 0 }
}

#[derive(Clone)]
pub struct Panel {
    card: ControlCard,
    cursor: usize,
    ingame: bool,
    dialog: Option<ControlDialog>,
    editing_slot: Option<(usize, String)>,
    edit_cursor: Option<usize>,
    flash_tick: u16,
    sound_choice: u8,
    music_choice: u8,
    two_button_firing: bool,
    fix_jerky: bool,
    svga_compat: bool,
    empty_stack: bool,
}

impl Panel {
    pub fn new(card: ControlCard, cursor: usize, ingame: bool) -> Self {
        Self {
            card,
            cursor,
            ingame,
            dialog: None,
            editing_slot: None,
            edit_cursor: None,
            flash_tick: 0,
            sound_choice: 2,
            music_choice: 1,
            two_button_firing: false,
            fix_jerky: false,
            svga_compat: false,
            empty_stack: false,
        }
    }

    fn mode(&self) -> GameMode {
        let stack = if self.empty_stack {
            Vec::new()
        } else if self.card == ControlCard::Main {
            vec![(ControlCard::Main, self.cursor)]
        } else {
            vec![(ControlCard::Main, 0), (self.card, self.cursor)]
        };
        GameMode::ControlPanel {
            stack,
            ingame: self.ingame,
            dirty: false,
            return_to: ControlReturn::Attract { cycle_step: 0 },
            dialog: self.dialog.clone(),
            editing_slot: self.editing_slot.clone(),
            edit_cursor: self.edit_cursor,
            flash_tick: self.flash_tick,
            sound_choice: self.sound_choice,
            music_choice: self.music_choice,
            two_button_firing: self.two_button_firing,
            fix_jerky: self.fix_jerky,
            svga_compat: self.svga_compat,
        }
    }
}

pub const CARDS: [(ControlCard, &str); 11] = [
    (ControlCard::Main, "main"),
    (ControlCard::NewGame, "newgame"),
    (ControlCard::LoadGame, "loadgame"),
    (ControlCard::SaveGame, "savegame"),
    (ControlCard::Configure, "configure"),
    (ControlCard::Sound, "sound"),
    (ControlCard::Music, "music"),
    (ControlCard::Options, "options"),
    (ControlCard::Keyboard, "keyboard"),
    (ControlCard::KeyMovement, "keymovement"),
    (ControlCard::KeyButtons, "keybuttons"),
];

pub fn confirm_dialog() -> ControlDialog {
    ControlDialog::Confirm {
        line1: "Quit to DOS?".into(),
        line2: "Press Y to quit".into(),
        line3: "ESC to back out".into(),
        action: ControlAction::Quit,
    }
}

pub fn info_dialog() -> ControlDialog {
    ControlDialog::Info {
        line1: "Game saved".into(),
        line2: "Press any key".into(),
    }
}

pub fn help(article: Option<usize>, menu_cursor: usize, page_idx: usize, anim_tick: u16, is_endtext: bool) -> GameMode {
    GameMode::HelpViewer {
        article,
        menu_cursor,
        page_idx,
        anim_tick,
        is_endtext,
        return_to_world: false,
        from_attract: true,
        return_to_panel: false,
        attract_cycle_step: 0,
    }
}

pub fn status(scroll_y: i32, return_to_world: bool) -> GameMode {
    GameMode::StatusScreen {
        scroll_y,
        closing: false,
        return_to_world,
    }
}

#[allow(clippy::too_many_arguments)]
pub fn paddle(kx: i32, cx: i32, bx: i32, by: i32, ball: bool, kscore: u16, cscore: u16, result: Option<bool>) -> GameMode {
    GameMode::PaddleWar {
        kx,
        cx,
        bx,
        by,
        bdx: 1,
        bdy: 1,
        ball,
        killball: false,
        lastscore: false,
        balltime: 0,
        speedup: 10,
        cycle: 0,
        kscore,
        cscore,
        result,
        return_to_world: false,
        return_to_panel: false,
    }
}

pub fn page(speaker: DialogSpeaker, header: Option<&str>, body: &str, extra_pic: Option<u16>) -> DialogPage {
    DialogPage {
        speaker,
        header: header.map(str::to_string),
        body: body.to_string(),
        extra_pic,
        wait_tics: 30,
    }
}

pub fn dialog(pages: Vec<DialogPage>, page_idx: usize) -> GameMode {
    GameMode::NpcDialog {
        pages,
        page_idx,
        lock_ticks: 0,
        outcome: DialogOutcome::ResumeLevel,
        music: None,
    }
}

pub fn high_scores(entering_slot: Option<usize>, cursor_blink: u16, edit_cursor: Option<usize>) -> GameMode {
    GameMode::HighScores {
        entering_slot,
        cursor_blink,
        timer: 0,
        cycle_step: None,
        demo_offset: 0,
        count_left: 0,
        current_byte: 0,
        phase: 0,
        demo_done: false,
        edit_cursor,
        edit_original: String::new(),
    }
}

pub fn inventory(st: &mut GameState, k: usize) {
    match k {
        0 => {}
        1 => {
            st.gems = [1, 0, 1, 0];
            st.lives = 9;
            st.ammo = 42;
            st.score = 1_234_567;
            st.next_extra_life = 2_000_000;
            st.drops = 7;
            st.has_wetsuit = true;
            st.council_rescued = 3;
            st.difficulty = Difficulty::Easy;
        }
        2 => {
            st.gems = [99; 4];
            st.lives = 99;
            st.ammo = 999;
            st.score = 99_999_999;
            st.next_extra_life = 12_345_678;
            st.drops = 99;
            st.has_wetsuit = true;
            st.council_rescued = 8;
            st.difficulty = Difficulty::Hard;
        }
        3 => {
            st.gems = [0, 1, 0, 1];
            st.lives = -1;
            st.ammo = -1;
            st.score = 0;
            st.next_extra_life = 0;
            st.drops = 100;
            st.council_rescued = 12;
        }
        _ => {
            st.gems = [0, 0, 0, 7];
            st.lives = 100;
            st.ammo = 1000;
            st.score = 123_456_789;
            st.next_extra_life = 4_000_000_000;
            st.drops = -5;
            st.council_rescued = 1;
        }
    }
}

pub const PRESETS: [(PalettePreset, &str); 4] = [
    (PalettePreset::Ega, "ega"),
    (PalettePreset::Dimmed, "dimmed"),
    (PalettePreset::GreenCrt, "green-crt"),
    (PalettePreset::AmberCrt, "amber-crt"),
];

// ---------------------------------------------------------------------------------------------
// Cases: attract-mode screens
// ---------------------------------------------------------------------------------------------

pub fn cases_terminator(r: &mut Rec, a: &Keen4Assets) {
    let lim = match ck4_sim::world::initial_terminator_phase(a) {
        TerminatorPhase::Pan { lim, .. } => lim,
        _ => 1000,
    };
    r.note(|| format!("terminator pan lim={lim}"));
    let mut s = new_sim(a);

    // Forced pan positions, credit picture / step / y combinations.
    let steps: [i8; 5] = [-1, 0, 1, 2, 3];
    let ys = [100, 30, 199, 0, 240, -10];
    for (i, num) in [0, 1, 2, 4, 6, 8, 10, 12, 14, 16, 17].into_iter().enumerate() {
        let credit_idx = i % 5;
        let credit_step = steps[i % 5];
        let credit_y = ys[i % 6];
        s.state.mode = term(TerminatorPhase::Pan {
            acc: lim * num / 16,
            lim,
            credit_idx,
            credit_y,
            credit_step,
            credit_last_y: credit_y,
        });
        let name = format!("terminator/pan/acc={num}of16/credit={credit_idx}.{credit_step}@{credit_y}");
        if i % 2 == 0 {
            r.both(&name, &mut s, a);
        } else {
            r.shot(&name, &s, a);
        }
    }
    // Every credit picture at every visible credit step, mid-pan.
    for credit_idx in 0..4 {
        for credit_step in 0..3i8 {
            s.state.mode = term(TerminatorPhase::Pan {
                acc: lim / 3,
                lim,
                credit_idx,
                credit_y: 60 + 40 * credit_step as i32,
                credit_step,
                credit_last_y: 0,
            });
            r.shot(&format!("terminator/pan/credits/pic={credit_idx}/step={credit_step}"), &s, a);
        }
    }
    s.state.mode = term(TerminatorPhase::Pan {
        acc: 0,
        lim: 0,
        credit_idx: 0,
        credit_y: 100,
        credit_step: 0,
        credit_last_y: 100,
    });
    r.both("terminator/pan/lim=0", &mut s, a);

    for step in [0u16, 1, 2, 5, 10, 15, 20, 25, 29, 30, 31, 100] {
        s.state.mode = term(TerminatorPhase::ScaleUp { step });
        let name = format!("terminator/scaleup/step={step}");
        if step % 5 == 0 {
            r.both(&name, &mut s, a);
        } else {
            r.shot(&name, &s, a);
        }
    }
    for step in [0u16, 1, 2, 50, 100, 160, 161, 162, 200, 250, 320, 361, 400] {
        s.state.mode = term(TerminatorPhase::Dissolve { step, hold: 0 });
        let name = format!("terminator/dissolve/step={step}");
        if step % 50 == 0 {
            r.both(&name, &mut s, a);
        } else {
            r.shot(&name, &s, a);
        }
    }

    // The real sequence, sampled until it hands over to the next attract screen.
    let mut s = new_sim(a);
    s.play_intro_sequence(a);
    let mut shots = 0;
    for step in 0..=6000usize {
        if !matches!(s.state.mode, GameMode::TerminatorIntro { .. }) {
            r.note(|| format!("terminator run ended at step {step}: {}", describe(&s)));
            break;
        }
        let in_pan = matches!(
            s.state.mode,
            GameMode::TerminatorIntro {
                phase: TerminatorPhase::Pan { .. },
                ..
            }
        );
        if step % (if in_pan { 60 } else { 12 }) == 0 && shots < 140 {
            if let GameMode::TerminatorIntro { phase, .. } = &s.state.mode {
                let p = phase.clone();
                r.note(|| format!("terminator run step {step}: {p:?}"));
            }
            s.display.widescreen = shots % 3 == 2;
            r.shot(&format!("terminator/run/step={step:04}"), &s, a);
            s.display.widescreen = false;
            shots += 1;
        }
        s.step(a, InputState::default());
    }
}

pub fn cases_title_and_crawl(r: &mut Rec, a: &Keen4Assets) {
    let mut s = new_sim(a);
    s.state.mode = GameMode::TitleScreen {
        timer: 420,
        cycle_step: 0,
        wait_for_key: false,
    };
    s.state.fade_level = 3;
    r.both("title/normal", &mut s, a);
    s.state.mode = GameMode::TitleScreen {
        timer: 0,
        cycle_step: 3,
        wait_for_key: true,
    };
    r.both("title/wait_for_key", &mut s, a);

    let mut s = new_sim(a);
    with_ctx(&mut s, a, |ctx, st| attract::start_star_wars_crawl(ctx, st, 2));
    s.state.fade_level = 3;
    let max_rows = match s.state.mode {
        GameMode::StarWarsCrawl { max_rows, .. } => max_rows,
        _ => panic!("start_star_wars_crawl did not enter StarWarsCrawl"),
    };
    r.note(|| format!("star wars max_rows={max_rows}"));
    let crawl = |acc: i32| GameMode::StarWarsCrawl {
        scroll_acc: acc,
        max_rows,
        cycle_step: 2,
    };
    for acc in [-8, 0, 3, 4, 100, 200, 400, 800, 1200, 1600, 2000, 2400, 3200, 4000] {
        s.state.mode = crawl(acc);
        let name = format!("starwars/acc={acc}");
        if acc % 800 == 0 {
            r.both(&name, &mut s, a);
        } else {
            r.shot(&name, &s, a);
        }
    }
    for (label, acc) in [
        ("half", max_rows / 2),
        ("max-200", max_rows - 200),
        ("max-4", max_rows - 4),
        ("max", max_rows),
        ("max+400", max_rows + 400),
    ] {
        s.state.mode = crawl(acc);
        r.both(&format!("starwars/acc={label}"), &mut s, a);
    }
}

pub fn cases_attract_run(r: &mut Rec, a: &Keen4Assets) {
    // The natural attract loop from power-on: whatever follows the intro (title, demos, crawl,
    // high scores), including the fade-in/out frames the sim produces on its own.
    let mut s = new_sim(a);
    let mut last = "";
    let mut shots = 0usize;
    for step in 0..=24000usize {
        let tag = mode_tag(&s.state.mode);
        let changed = tag != last;
        if changed {
            r.note(|| format!("attract run step {step}: {}", describe(&s)));
            last = tag;
        }
        // Skip the intro itself (covered by terminator/run) except for its first frame.
        let in_intro = matches!(s.state.mode, GameMode::TerminatorIntro { .. });
        let every = if step < 9000 { 75 } else { 250 };
        if (changed || (!in_intro && step % every == 0)) && shots < 200 {
            s.display.widescreen = shots % 2 == 1;
            r.shot(&format!("attract/run/step={step:04}"), &s, a);
            s.display.widescreen = false;
            shots += 1;
        }
        s.step(a, InputState::default());
    }
    r.note(|| format!("attract run: {shots} shots, final {}", describe(&s)));
}

pub fn cases_demos(r: &mut Rec, a: &Keen4Assets) {
    for d in 0..4usize {
        let mut s = new_sim(a);
        s.play_demo(a, d);
        let mut step = 0usize;
        for target in [0usize, 3, 12, 30, 60, 120, 200, 300, 400, 550] {
            while step < target {
                s.step(a, InputState::default());
                step += 1;
            }
            if !matches!(s.state.mode, GameMode::DemoPlayback { .. }) {
                r.note(|| format!("demo {d} left DemoPlayback before step {target}: {}", describe(&s)));
                break;
            }
            r.note(|| format!("demo {d} step {target}: {}", describe(&s)));
            let name = format!("demo/{d}/step={target:03}");
            if d < 2 {
                r.both(&name, &mut s, a);
            } else {
                r.shot(&name, &s, a);
            }
        }
    }
}

pub fn cases_high_scores(r: &mut Rec, a: &Keen4Assets) {
    let mut s = new_sim(a);
    s.open_high_scores(a);
    s.state.fade_level = 3;
    r.both("highscores/view/initial", &mut s, a);
    for ws in [false, true] {
        s.display.widescreen = ws;
        r.fades("highscores/view", &mut s, a);
    }
    s.display.widescreen = false;

    // The demo that plays behind the table.
    let mut step = 0usize;
    for target in [30usize, 90, 180, 300] {
        while step < target {
            s.step(a, InputState::default());
            step += 1;
        }
        if !matches!(s.state.mode, GameMode::HighScores { .. }) {
            break;
        }
        r.note(|| format!("highscores run step {target}: {}", describe(&s)));
        r.both(&format!("highscores/run/step={target:03}"), &mut s, a);
    }

    // A hand-made table: all digit counts, council icon counts 0..=8 and beyond, Latin-1 and
    // non-Latin-1 characters in names.
    let mut s = new_sim(a);
    s.open_high_scores(a);
    s.state.fade_level = 3;
    let table: [(&str, u32, u16); 8] = [
        ("Commander Keen", u32::MAX, 12),
        ("Zo\u{eb} \u{20ac}uro", 999_999_999, 8),
        ("", 0, 0),
        ("Keen", 1_234_567, 3),
        ("A", 9, 1),
        ("Billy Blaze!", 100_000, 7),
        ("x_y-z", 42, 2),
        ("lowercase name", 20_000, 4),
    ];
    for (slot, (name, score, completed)) in table.into_iter().enumerate() {
        s.state.high_scores[slot] = HighScoreEntry {
            name: name.to_string(),
            score,
            completed,
        };
    }
    s.state.mode = high_scores(None, 0, None);
    r.both("highscores/custom/view", &mut s, a);
    for (slot, blink, cursor) in [
        (3usize, 0u16, None),
        (3, 34, None),
        (3, 35, None),
        (3, 69, None),
        (3, 70, None),
        (3, 0, Some(0usize)),
        (3, 0, Some(2)),
        (3, 0, Some(4)),
        (3, 0, Some(99)),
        (3, 35, Some(2)),
        (2, 0, None),
        (2, 0, Some(0)),
        (7, 0, Some(5)),
        (0, 70, Some(9)),
        (8, 0, None),
    ] {
        s.state.mode = high_scores(Some(slot), blink, cursor);
        let c = cursor.map(|c| c.to_string()).unwrap_or_else(|| "none".into());
        let name = format!("highscores/custom/enter/slot={slot}/blink={blink}/cursor={c}");
        if blink == 0 && cursor.is_none() {
            r.both(&name, &mut s, a);
        } else {
            r.shot(&name, &s, a);
        }
    }
    // A name far wider than the screen (clipped), being edited at its end.
    let saved = s.state.high_scores[5].name.clone();
    s.state.high_scores[5].name = "Commander Keen in Goodbye, Galaxy! ".repeat(3);
    s.state.mode = high_scores(Some(5), 0, None);
    r.both("highscores/custom/enter/long-name", &mut s, a);
    s.state.high_scores[5].name = saved;
    s.state.mode = high_scores(Some(3), 0, Some(2));
    for ws in [false, true] {
        s.display.widescreen = ws;
        r.fades("highscores/custom/enter", &mut s, a);
    }
    s.display.widescreen = false;

    // The table over a normal level (not map 19, score box enabled, no demo): the world behind
    // the table is drawn without the HUD.
    let mut s = played_level(a, 1, 260);
    s.state.mode = high_scores(None, 0, None);
    r.both("highscores/over-level", &mut s, a);

    // The real entry path: a new score inserted by the sim, then typed into.
    let mut s = new_sim(a);
    with_ctx(&mut s, a, |ctx, st| {
        attract::start_high_scores(ctx, st, Some((5_000_000, 3)), None)
    });
    s.state.fade_level = 3;
    r.note(|| format!("highscores entry: {:?}", s.state.mode));
    r.both("highscores/entry/empty", &mut s, a);
    for (i, ch) in "Keen4".chars().enumerate() {
        s.step(
            a,
            InputState {
                typed_char: Some(ch),
                ..Default::default()
            },
        );
        s.step(a, InputState::default());
        s.state.fade_level = 3;
        r.shot(&format!("highscores/entry/typed={}", i + 1), &s, a);
    }
}

pub fn cases_control_panel(r: &mut Rec, a: &Keen4Assets) {
    let mut s = new_sim(a);
    s.state.fade_level = 3;
    s.save_slots[0] = Some(("First save".to_string(), "{}".to_string()));
    s.save_slots[2] = Some(("Border Village 3".to_string(), "{}".to_string()));
    s.save_slots[5] = Some(("WWWWWWWWWWWWWWWWWWWWWWWWWWWWWWW".to_string(), "{}".to_string()));
    let slot_names: [Option<String>; 6] =
        std::array::from_fn(|i| s.save_slots[i].as_ref().map(|(n, _)| n.clone()));

    // Every card, in-game and not, cursor on the first / middle / last item, both blink states.
    for (card, cname) in CARDS {
        for ingame in [false, true] {
            let n = card_meta(card, ingame, &slot_names, 2, 1, true, false, false, false)
                .items
                .len();
            let mut cursors = vec![0usize, n / 2, n.saturating_sub(1)];
            cursors.dedup();
            let ig = if ingame { "ingame" } else { "attract" };
            for (ci, &cursor) in cursors.iter().enumerate() {
                s.state.mode = Panel::new(card, cursor, ingame).mode();
                let name = format!("panel/{cname}/{ig}/cursor={cursor}/flash=0");
                if ci == 0 {
                    r.both(&name, &mut s, a);
                } else {
                    r.shot(&name, &s, a);
                }
            }
            for flash in [34u16, 35, 70] {
                s.state.mode = Panel {
                    flash_tick: flash,
                    ..Panel::new(card, 0, ingame)
                }
                .mode();
                r.shot(&format!("panel/{cname}/{ig}/cursor=0/flash={flash}"), &s, a);
            }
        }
    }

    // Cursor on every item of the main menu and of the options card.
    for card in [ControlCard::Main, ControlCard::Options] {
        let cname = CARDS.iter().find(|(c, _)| *c == card).unwrap().1;
        let n = card_meta(card, true, &slot_names, 2, 1, true, false, false, false)
            .items
            .len();
        for cursor in 0..n + 1 {
            s.state.mode = Panel::new(card, cursor, true).mode();
            r.shot(&format!("panel/{cname}/each-item/cursor={cursor}"), &s, a);
        }
    }

    // Radio / toggle states.
    for sound in 0..=2u8 {
        s.state.mode = Panel {
            sound_choice: sound,
            ..Panel::new(ControlCard::Sound, sound as usize, false)
        }
        .mode();
        r.shot(&format!("panel/sound/choice={sound}"), &s, a);
    }
    for music in 0..=1u8 {
        s.state.mode = Panel {
            music_choice: music,
            ..Panel::new(ControlCard::Music, music as usize, false)
        }
        .mode();
        r.shot(&format!("panel/music/choice={music}"), &s, a);
    }
    for bits in 0..8u8 {
        s.state.mode = Panel {
            two_button_firing: bits & 1 != 0,
            fix_jerky: bits & 2 != 0,
            svga_compat: bits & 4 != 0,
            ..Panel::new(ControlCard::Options, (bits % 4) as usize, false)
        }
        .mode();
        s.display.show_scorebox = bits % 3 != 0;
        r.shot(&format!("panel/options/toggles={bits:03b}"), &s, a);
    }
    s.display.show_scorebox = true;

    // Empty stack falls back to the main card.
    s.state.mode = Panel {
        empty_stack: true,
        ..Panel::new(ControlCard::Main, 0, false)
    }
    .mode();
    r.both("panel/empty-stack", &mut s, a);

    // Save-slot name editing.
    for (label, cursor, slot, text, flash, edit_cursor) in [
        ("slot1", 1usize, 1usize, "MY SAVE", 0u16, None),
        ("slot1-blinkoff", 1, 1, "MY SAVE", 35, None),
        ("slot1-blinkon2", 1, 1, "MY SAVE", 70, None),
        ("slot1-editcursor", 1, 1, "MY SAVE", 0, Some(3usize)),
        ("slot1-editcursor-blinkoff", 1, 1, "MY SAVE", 35, Some(3)),
        ("slot0-overwrite", 0, 0, "First save", 0, Some(0)),
        ("slot4-cursor-elsewhere", 0, 4, "other", 0, None),
        ("slot4-cursor-elsewhere-blinkoff", 0, 4, "other", 35, None),
        ("slot3-empty-text", 3, 3, "", 0, Some(0)),
        ("slot5-long", 5, 5, "A very long save game name 1234", 0, Some(31)),
    ] {
        s.state.mode = Panel {
            editing_slot: Some((slot, text.to_string())),
            edit_cursor,
            flash_tick: flash,
            ..Panel::new(ControlCard::SaveGame, cursor, true)
        }
        .mode();
        let name = format!("panel/savegame/edit/{label}");
        if flash == 0 && edit_cursor.is_none() {
            r.both(&name, &mut s, a);
        } else {
            r.shot(&name, &s, a);
        }
    }

    // Load / save cards with no saved games at all.
    let mut empty = new_sim(a);
    empty.state.fade_level = 3;
    for (card, cname) in [(ControlCard::LoadGame, "loadgame"), (ControlCard::SaveGame, "savegame")] {
        empty.state.mode = Panel::new(card, 2, true).mode();
        r.both(&format!("panel/{cname}/no-slots"), &mut empty, a);
    }

    // Dialogs.
    let dialogs: [(&str, ControlDialog); 5] = [
        ("confirm", confirm_dialog()),
        ("info", info_dialog()),
        (
            "confirm-long",
            ControlDialog::Confirm {
                line1: "You have not saved your current game!".into(),
                line2: "Y".into(),
                line3: "".into(),
                action: ControlAction::NewNormal,
            },
        ),
        (
            "confirm-load",
            ControlDialog::Confirm {
                line1: "Load".into(),
                line2: "this game? (Y/N)".into(),
                line3: "ESC to back out of this dialog".into(),
                action: ControlAction::LoadSlot(2),
            },
        ),
        (
            "info-empty",
            ControlDialog::Info {
                line1: "".into(),
                line2: "".into(),
            },
        ),
    ];
    for (dname, dlg) in &dialogs {
        for (card, cname, ingame) in [
            (ControlCard::Main, "main", false),
            (ControlCard::LoadGame, "loadgame", true),
        ] {
            s.state.mode = Panel {
                dialog: Some(dlg.clone()),
                ..Panel::new(card, 1, ingame)
            }
            .mode();
            r.both(&format!("panel/dialog/{dname}/over={cname}"), &mut s, a);
        }
    }
    for (aname, action) in [
        ("new-easy", ControlAction::NewEasy),
        ("new-hard", ControlAction::NewHard),
        ("end-game", ControlAction::EndGame),
    ] {
        s.state.mode = Panel {
            dialog: Some(ControlDialog::Confirm {
                line1: format!("Really {aname}?"),
                line2: "PRESS Y".into(),
                line3: "ESC".into(),
                action,
            }),
            flash_tick: 35,
            ..Panel::new(ControlCard::NewGame, 0, true)
        }
        .mode();
        r.shot(&format!("panel/dialog/action={aname}"), &s, a);
    }
}

pub fn cases_help(r: &mut Rec, a: &Keen4Assets) {
    let mut s = new_sim(a);
    s.state.fade_level = 3;
    for cursor in [0usize, 1, 2, 3, 4, 6] {
        s.state.mode = help(None, cursor, 0, 0, false);
        r.both(&format!("help/menu/cursor={cursor}"), &mut s, a);
    }

    let has_timed = |p: &[u8]| p.windows(2).any(|w| w[0] == b'^' && (w[1] | 0x20) == b't');
    for art in 0..4usize {
        let pages = parse_help_pages(&a.ega.help_texts[art]);
        let n = pages.len();
        r.note(|| {
            let mut cmds: Vec<char> = a.ega.help_texts[art]
                .windows(2)
                .filter(|w| w[0] == b'^')
                .map(|w| (w[1] as char).to_ascii_uppercase())
                .collect();
            cmds.sort_unstable();
            cmds.dedup();
            format!("help article {art}: commands used {cmds:?}")
        });
        r.note(|| {
            format!(
                "help article {art}: {n} pages, timed pages {:?}",
                pages
                    .iter()
                    .enumerate()
                    .filter(|(_, p)| has_timed(p))
                    .map(|(i, _)| i)
                    .collect::<Vec<_>>()
            )
        });
        for (p, bytes) in pages.iter().enumerate() {
            for tick in [0u16, 60000] {
                s.state.mode = help(Some(art), art, p, tick, false);
                let name = format!("help/article={art}/page={p:02}/tick={tick}");
                if p == 0 || p + 1 == n {
                    r.both(&name, &mut s, a);
                } else {
                    r.shot(&name, &s, a);
                }
            }
            if has_timed(bytes) {
                for tick in [1u16, 20, 50, 100, 150, 200, 300, 500, 1000] {
                    s.state.mode = help(Some(art), art, p, tick, false);
                    r.shot(&format!("help/article={art}/page={p:02}/tick={tick}"), &s, a);
                }
            }
        }
        s.state.mode = help(Some(art), 0, n + 5, 0, false);
        r.shot(&format!("help/article={art}/page=past-end"), &s, a);
    }
    s.state.mode = help(Some(9), 0, 0, 0, false);
    r.both("help/article=9-clamped/page=00", &mut s, a);

    let end_pages = parse_help_pages(&a.ega.end_text);
    r.note(|| {
        let mut cmds: Vec<char> = a
            .ega
            .end_text
            .windows(2)
            .filter(|w| w[0] == b'^')
            .map(|w| (w[1] as char).to_ascii_uppercase())
            .collect();
        cmds.sort_unstable();
        cmds.dedup();
        format!("end text: {} pages, commands used {cmds:?}", end_pages.len())
    });
    for p in 0..end_pages.len() {
        for tick in [0u16, 0x45, 0x46, 0x8c, 60000] {
            s.state.mode = help(Some(0), 0, p, tick, true);
            let name = format!("help/endtext/page={p:02}/tick={tick}");
            if tick == 0 || tick == 0x46 {
                r.both(&name, &mut s, a);
            } else {
                r.shot(&name, &s, a);
            }
        }
    }
    s.state.mode = help(Some(0), 0, end_pages.len() + 3, 0x46, true);
    r.shot("help/endtext/page=past-end", &s, a);
}

/// Retail help texts never use the timed-picture command (`^T`) and stay inside the page, so
/// the page-layout arms they do not reach are driven with a synthetic text.
pub fn synthetic_help_text() -> Vec<u8> {
    let mut t = String::new();
    // Page 0: colours, positioned text, boxes, left / right pictures with margins, timed pictures.
    t.push_str("^P\n");
    t.push_str("^C7 Grey words ^cA then light green ^CZ odd colour\n");
    t.push_str("^G 30 16 45\n");
    t.push_str("^G 60 240 47\n");
    t.push_str("These words wrap around a picture on the left and another one on the right, ");
    t.push_str("so both margin tables are used over several rows of the page layout. ");
    t.push_str("More filler text follows to reach the rows below the pictures again.\n");
    t.push_str("^B 120 40 60 20\n");
    t.push_str("^L 124 48\nIn a box\n");
    t.push_str("^T 100 200 48 50\n");
    t.push_str("after the first timed picture\n");
    t.push_str("^T 140 96 45 100\n");
    t.push_str("after the second timed picture ^X unknown command\n");
    // Page 1: more than 18 rows, a word wider than the page, a picture near the bottom edge.
    t.push_str("^P\n");
    for i in 0..24 {
        t.push_str(&format!("row {i} of an overlong page\n"));
    }
    t.push_str("^P\n");
    t.push_str("^G 190 100 48\n^G 0 0 9999\n");
    t.push_str("WWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWW\n");
    t.push_str("short   spaced    words\n");
    // Page 3: nothing but whitespace. Page 4: no ^P line break, ends on a dangling caret.
    t.push_str("^P\n   \n\n");
    t.push_str("^Ptext right after the page marker\n^L 500 10\nclamped row\n^C");
    t.push_str("\n^L 20 300\nnear the right margin wraps ^");
    t.into_bytes()
}

pub fn synthetic_help_assets() -> Keen4Assets {
    let mut a = load_assets();
    let ega = std::sync::Arc::get_mut(&mut a.ega).expect("fresh assets are uniquely owned");
    ega.help_texts[0] = synthetic_help_text();
    ega.help_texts[1] = b"no page marker at all".to_vec();
    ega.help_texts[2] = Vec::new();
    ega.help_texts[3] = b"^P\nfirst\n^E\n^P\nnever shown\n".to_vec();
    ega.end_text = synthetic_help_text();
    a
}

pub fn cases_help_synthetic(r: &mut Rec, syn: &Keen4Assets) {
    let mut s = new_sim(syn);
    s.state.fade_level = 3;
    let n = parse_help_pages(&syn.ega.help_texts[0]).len();
    r.note(|| format!("synthetic help: {n} pages"));
    for p in 0..n {
        let ticks: &[u16] = if p == 0 { &[0, 49, 50, 149, 150, 1000] } else { &[0] };
        for &tick in ticks {
            for endtext in [false, true] {
                s.state.mode = help(Some(0), 0, p, tick, endtext);
                let kind = if endtext { "endtext" } else { "article" };
                let name = format!("help/synthetic/{kind}/page={p}/tick={tick}");
                if tick == 0 || tick == 1000 {
                    r.both(&name, &mut s, syn);
                } else {
                    r.shot(&name, &s, syn);
                }
            }
        }
    }
    for art in 1..4usize {
        for p in 0..2usize {
            s.state.mode = help(Some(art), 0, p, 0, false);
            r.shot(&format!("help/synthetic/article={art}/page={p}"), &s, syn);
        }
    }
    s.state.mode = help(Some(0), 0, 0, 1000, false);
    r.fades("help/synthetic/article/page=0", &mut s, syn);
}

pub fn cases_paddle_war(r: &mut Rec, a: &Keen4Assets) {
    use attract::{
        BALL_MAX_X, BALL_MAX_Y, BALL_MIN_X, BALL_MIN_Y, PADDLE_MAX_X, PADDLE_MIN_X,
    };
    let mut s = new_sim(a);
    s.state.fade_level = 3;
    attract::start_paddle_war(&mut s.state, false, false);
    s.state.fade_level = 3;
    r.both("paddle/start", &mut s, a);

    let mid_x = (BALL_MIN_X + BALL_MAX_X) / 2;
    let mid_y = (BALL_MIN_Y + BALL_MAX_Y) / 2;
    let mid_p = (PADDLE_MIN_X + PADDLE_MAX_X) / 2;
    for (label, kx, cx, x, y, ball, ks, cs, result) in [
        ("ball-even-x", mid_p, mid_p, mid_x & !1, mid_y, true, 0u16, 0u16, None),
        ("ball-odd-x", mid_p, mid_p, mid_x | 1, mid_y, true, 3, 7, None),
        ("ball-top-left", PADDLE_MIN_X, PADDLE_MAX_X, BALL_MIN_X, BALL_MIN_Y, true, 10, 9, None),
        ("ball-bottom-right", PADDLE_MAX_X, PADDLE_MIN_X, BALL_MAX_X, BALL_MAX_Y, true, 20, 20, None),
        ("ball-odd-bottom-right", PADDLE_MAX_X, PADDLE_MIN_X, BALL_MAX_X - 1, BALL_MAX_Y, true, 20, 20, None),
        ("no-ball", mid_p - 20, mid_p + 20, mid_x, mid_y, false, 1, 0, None),
        ("won", mid_p, mid_p, mid_x, mid_y, false, 21, 12, Some(true)),
        ("lost", mid_p, mid_p, mid_x, mid_y, false, 4, 21, Some(false)),
        ("won-with-ball", mid_p + 7, mid_p - 9, mid_x | 1, mid_y + 10, true, 21, 0, Some(true)),
        ("scores-max", mid_p, mid_p, mid_x, mid_y, true, 65535, 65535, None),
        ("ball-off-panel", mid_p, mid_p, -4, -4, true, 0, 0, None),
    ] {
        // `bx`/`by` are in quarter pixels; add a fractional part so the `>> 2` matters.
        s.state.mode = paddle(kx, cx, (x << 2) | 3, (y << 2) | 1, ball, ks, cs, result);
        r.both(&format!("paddle/{label}"), &mut s, a);
    }

    // A real game against the computer.
    let mut s = new_sim(a);
    s.open_paddle_war();
    let mut step = 0usize;
    for target in [1usize, 40, 80, 120, 160, 200, 260, 320, 400, 500] {
        while step < target {
            let mut inp = InputState::default();
            inp.left = (step / 25) % 2 == 0;
            inp.right = !inp.left;
            s.step(a, inp);
            step += 1;
        }
        if !matches!(s.state.mode, GameMode::PaddleWar { .. }) {
            break;
        }
        s.display.widescreen = target % 80 == 0;
        r.shot(&format!("paddle/run/step={target:03}"), &s, a);
        s.display.widescreen = false;
    }
    r.note(|| format!("paddle run final: {:?}", s.state.mode));
}

// ---------------------------------------------------------------------------------------------
// Cases: world view
// ---------------------------------------------------------------------------------------------

pub fn cases_first_frames(r: &mut Rec, a: &Keen4Assets) {
    for map in 0..a.maps.map_count() {
        if !a.maps.has_map(map) {
            r.note(|| format!("map {map} not present"));
            continue;
        }
        let mut s = level_sim(a, map);
        r.note(|| {
            format!(
                "map {map:02} {}x{} blocks_x={:?} blocks_y={:?} {}",
                s.state.map_width,
                s.state.map_height,
                s.state.scroll_blocks_x,
                s.state.scroll_blocks_y,
                describe(&s)
            )
        });
        r.both(&format!("world/first/map={map:02}"), &mut s, a);
        // Same level through the natural entry (level-intro window over the first frame).
        if map != 0 {
            let mut s = new_sim(a);
            s.warp_to_level(a, map, Difficulty::Normal);
            s.state.fade_level = 3;
            s.display.widescreen = map % 2 == 0;
            r.shot(&format!("levelintro/first/map={map:02}"), &s, a);
        }
    }
}

pub fn run_level(
    r: &mut Rec,
    a: &Keen4Assets,
    name: &str,
    map: usize,
    kind: u8,
    god: bool,
    steps: usize,
    every: usize,
) {
    let mut s = level_sim(a, map);
    if god {
        s.set_cheats(CheatFlags {
            god_mode: true,
            ..Default::default()
        });
    }
    for step in 1..=steps {
        s.step(a, script(step, kind));
        if step % every == 0 {
            r.note(|| format!("{name} step {step}: {}", describe(&s)));
            let n = format!("{name}/step={step:04}");
            if (step / every) % 2 == 0 {
                r.both(&n, &mut s, a);
            } else {
                r.shot(&n, &s, a);
            }
        }
    }
}

pub fn cases_level_runs(r: &mut Rec, a: &Keen4Assets) {
    run_level(r, a, "run/map=01/walk-left", 1, 4, false, 600, 40);
    run_level(r, a, "run/map=02/pogo-god", 2, 1, true, 600, 40);
    run_level(r, a, "run/map=03/walk-left-god", 3, 4, true, 480, 40);
    run_level(r, a, "run/map=04/walk-left-god", 4, 4, true, 400, 50);
    run_level(r, a, "run/map=07/pogo-god", 7, 1, true, 400, 50);
    run_level(r, a, "run/map=11/walk-god", 11, 0, true, 400, 50);
    run_level(r, a, "run/map=17/swim-god", 17, 2, true, 480, 40);
    run_level(r, a, "run/map=05/idle", 5, 9, false, 300, 60);

    // World map walk.
    let mut s = world_sim(a);
    for step in 1..=360usize {
        s.step(a, script(step, 3));
        if step % 30 == 0 {
            r.note(|| format!("worldmap run step {step}: {}", describe(&s)));
            let n = format!("run/worldmap/step={step:04}");
            if (step / 30) % 2 == 0 {
                r.both(&n, &mut s, a);
            } else {
                r.shot(&n, &s, a);
            }
        }
    }
    // World map with completed levels (flags).
    let mut s = world_sim(a);
    for lvl in [1usize, 2, 3, 5, 8, 13, 17] {
        s.state.completed_levels[lvl] = true;
    }
    s.return_to_world_map(a);
    s.state.fade_level = 3;
    r.both("world/worldmap/completed-flags", &mut s, a);
    for step in 1..=60usize {
        s.step(a, InputState::default());
        if step % 20 == 0 {
            r.shot(&format!("world/worldmap/completed-flags/step={step:02}"), &s, a);
        }
    }

    // Natural level entry: the intro window animates, then play starts.
    let mut s = new_sim(a);
    s.warp_to_level(a, 2, Difficulty::Normal);
    let mut last = "";
    for step in 0..=260usize {
        let tag = mode_tag(&s.state.mode);
        if step % 13 == 0 || tag != last {
            if tag != last {
                r.note(|| format!("levelintro run step {step}: {:?}", s.state.mode));
            }
            last = tag;
            s.display.widescreen = step % 2 == 1;
            r.shot(&format!("levelintro/run/step={step:03}"), &s, a);
            s.display.widescreen = false;
        }
        s.step(a, InputState::default());
    }

    // Death: suicide with no lives left, then whatever the sim shows (death arc, game over, ...).
    let mut s = level_sim(a, 1);
    for step in 1..=30usize {
        s.step(a, script(step, 0));
    }
    s.debug_suicide(a);
    let mut last = "";
    for step in 0..=700usize {
        let tag = mode_tag(&s.state.mode);
        if step % 35 == 0 || tag != last {
            if tag != last {
                r.note(|| format!("death run step {step}: {}", describe(&s)));
            }
            last = tag;
            s.display.widescreen = step % 2 == 1;
            r.shot(&format!("run/death-no-lives/step={step:03}"), &s, a);
            s.display.widescreen = false;
        }
        s.step(a, InputState::default());
    }

    // Death with lives left: leads to the retry menu.
    let mut s = level_sim(a, 4);
    for step in 1..=20usize {
        s.step(a, script(step, 0));
    }
    s.debug_suicide(a);
    s.state.lives = 2;
    let mut last = "";
    for step in 0..=420usize {
        let tag = mode_tag(&s.state.mode);
        if step % 35 == 0 || tag != last {
            if tag != last {
                r.note(|| format!("retry run step {step}: {}", describe(&s)));
            }
            last = tag;
            s.display.widescreen = step % 2 == 1;
            r.shot(&format!("run/death-with-lives/step={step:03}"), &s, a);
            s.display.widescreen = false;
        }
        let mut inp = InputState::default();
        // Move the retry selection down once it has been up for a while.
        inp.down = step % 70 == 69;
        s.step(a, inp);
    }

    // Status screen sliding in and out by itself.
    let mut s = level_sim(a, 1);
    for step in 1..=40usize {
        s.step(a, script(step, 0));
    }
    s.open_status_screen();
    for step in 0..=24usize {
        if let GameMode::StatusScreen { scroll_y, .. } = s.state.mode {
            r.note(|| format!("status run step {step}: scroll_y={scroll_y:#x}"));
        }
        s.display.widescreen = step % 3 == 0;
        r.shot(&format!("status/run/open/step={step:02}"), &s, a);
        s.display.widescreen = false;
        s.step(a, InputState::default());
    }
    s.step(
        a,
        InputState {
            status: true,
            ..Default::default()
        },
    );
    for step in 0..=24usize {
        if !matches!(s.state.mode, GameMode::StatusScreen { .. }) {
            r.note(|| format!("status run closed at step {step}"));
            break;
        }
        if step % 2 == 0 {
            r.shot(&format!("status/run/close/step={step:02}"), &s, a);
        }
        s.step(a, InputState::default());
    }
}

/// A level that has been played for a moment, so Keen has a shape and actors are awake.
/// /// Maps 1..=4 start at their right edge, so Keen walks left there to get the camera off the
/// scroll limit; elsewhere he walks right.
pub fn played_level(a: &Keen4Assets, map: usize, steps: usize) -> KeenSim {
    let mut s = level_sim(a, map);
    let kind = if (1..=4).contains(&map) { 4 } else { 0 };
    for step in 1..=steps {
        s.step(a, script(step, kind));
    }
    s.state.fade_level = 3;
    s
}

pub fn cases_camera(r: &mut Rec, a: &Keen4Assets) {
    let base = played_level(a, 1, 260);
    let (ox0, oy0) = (base.state.origin_x, base.state.origin_y);
    let (mw, mh) = (base.state.map_width as i32, base.state.map_height as i32);
    r.note(|| format!("camera base: {}", describe(&base)));

    // Sub-tile camera positions (pixel offsets from a tile-aligned origin), with and without the
    // "no pan" flag that coarsens horizontal scrolling to 8 pixels.
    let ax = ox0 & !0xff;
    let ay = oy0 & !0xff;
    for (dx, dy) in [(0, 0), (1, 0), (2, 1), (3, 7), (5, 9), (8, 8), (9, 15), (15, 3), (16, 16), (23, 5)] {
        let mut s = fork(a, &base);
        s.state.origin_x = ax + dx * 16;
        s.state.origin_y = ay + dy * 16;
        r.both(&format!("world/camera/px={dx},{dy}"), &mut s, a);
        if dx % 2 == 1 {
            s.state.nopanflag = true;
            r.both(&format!("world/camera/px={dx},{dy}/nopan"), &mut s, a);
        }
    }
    // Sub-pixel origin (the low 4 bits are dropped by the renderer).
    let mut s = fork(a, &base);
    s.state.origin_x = ax + 5 * 16 + 9;
    s.state.origin_y = ay + 3 * 16 + 15;
    r.shot("world/camera/subpixel", &s, a);

    // Out-of-range and extreme origins: clamping to the scroll band on every side.
    for (label, x, y) in [
        ("top-left-negative", -0x800, -0x800),
        ("zero", 0, 0),
        ("far-right", (mw - 20) << 8, oy0),
        ("far-bottom", ox0, (mh - 12) << 8),
        ("bottom-right-corner", (mw - 22) << 8, (mh - 15) << 8),
        ("beyond-map", (mw + 40) << 8, (mh + 40) << 8),
        ("way-beyond-map", 1000 << 8, 1000 << 8),
    ] {
        let mut s = fork(a, &base);
        s.state.origin_x = x;
        s.state.origin_y = y;
        r.both(&format!("world/camera/{label}"), &mut s, a);
    }

    // Forced scroll blocks: narrow bands (narrower than the viewport -> centred), bands on one
    // side only, and blocks exactly on the centre tile.
    let ctx = ((ox0 >> 4) + 160) / 16;
    let cty = ((oy0 >> 4) + 100) / 16;
    let block_sets: [(&str, Vec<i32>, Vec<i32>); 7] = [
        ("narrow-x", vec![ctx - 4, ctx + 4], vec![]),
        ("narrow-y", vec![], vec![cty - 3, cty + 3]),
        ("narrow-both", vec![ctx - 5, ctx + 6], vec![cty - 4, cty + 4]),
        ("left-only", vec![ctx - 2], vec![]),
        ("right-only", vec![ctx + 2], vec![cty + 2]),
        ("on-centre", vec![ctx], vec![cty]),
        ("none", vec![], vec![]),
    ];
    for (label, bx, by) in block_sets {
        let mut s = fork(a, &base);
        s.state.scroll_blocks_x = bx;
        s.state.scroll_blocks_y = by;
        r.both(&format!("world/blocks/forced/{label}"), &mut s, a);
        s.debug = DebugOverlays {
            collision_grid: true,
            actor_hitboxes: true,
            fg_priority: true,
            infoplane_tags: true,
        };
        r.shot(&format!("world/blocks/forced/{label}/debug-all"), &s, a);
    }

    // Hit-box outlines that cross the whole frame through a narrow band: one horizontal line
    // through the band's rows (cut by the left / right masks at columns 0 and w-1) and one
    // vertical line through its columns (cut by the top / bottom row masks).
    {
        let mut s = fork(a, &base);
        s.state.scroll_blocks_x = vec![ctx - 5, ctx + 6];
        s.state.scroll_blocks_y = vec![cty - 4, cty + 4];
        s.debug.actor_hitboxes = true;
        assert!(s.state.objs.len() >= 3, "expected at least three object slots");
        s.state.objs[0].next = Some(2);
        s.state.objs[2].next = None;
        for (idx, left, top) in [(0usize, ctx * 16 - 600, cty * 16 + 3), (2, ctx * 16 - 3, cty * 16 - 600)] {
            let o = &mut s.state.objs[idx];
            o.used = true;
            o.active = 1;
            o.left = left << 4;
            o.top = top << 4;
            o.right = (left + 1200) << 4;
            o.bottom = (top + 1200) << 4;
        }
        r.both("world/blocks/forced/narrow-both/hitbox-cross", &mut s, a);
    }

    // Tiny maps (<= 4 tiles in a dimension) take the unbanded path, like map 19.
    for (label, w, h) in [("4x4", 4u16, 4u16), ("4xfull", 4, 0), ("fullx3", 0, 3)] {
        let mut s = fork(a, &base);
        let w = if w == 0 { s.state.map_width } else { w };
        let h = if h == 0 { s.state.map_height } else { h };
        let (ow, oh) = (s.state.map_width as usize, s.state.map_height as usize);
        let n = w as usize * h as usize;
        let cut = |plane: &Vec<u16>| -> Vec<u16> {
            (0..n)
                .map(|i| {
                    let (x, y) = (i % w as usize, i / w as usize);
                    plane[((y + 8) % oh) * ow + (x + 8) % ow]
                })
                .collect()
        };
        s.state.bg_plane = cut(&s.state.bg_plane);
        s.state.fg_plane = cut(&s.state.fg_plane);
        s.state.info_plane = cut(&s.state.info_plane);
        s.state.map_width = w;
        s.state.map_height = h;
        s.state.origin_x = 0;
        s.state.origin_y = 0;
        r.both(&format!("world/tinymap/{label}"), &mut s, a);
        s.state.origin_x = -(40 << 4);
        s.state.origin_y = -(24 << 4);
        r.both(&format!("world/tinymap/{label}/offset"), &mut s, a);
    }

    // Map 19 path (no band, no HUD) forced onto a normal level, and the reverse.
    let mut s = fork(a, &base);
    s.state.current_map = 19;
    r.both("world/forced-map19-on-level", &mut s, a);
    let mut s = level_sim(a, 19);
    s.state.current_map = 1;
    r.both("world/forced-level-on-map19", &mut s, a);
}

pub fn cases_scroll_block_levels(r: &mut Rec, a: &Keen4Assets) {
    // Levels whose info plane adds scroll blocks beyond the four map-border ones.
    let mut picked = 0;
    for map in 0..a.maps.map_count() {
        if !a.maps.has_map(map) || map == 19 {
            continue;
        }
        let base = level_sim(a, map);
        let bx = base.state.scroll_blocks_x.clone();
        let by = base.state.scroll_blocks_y.clone();
        if bx.len() <= 2 && by.len() <= 2 {
            continue;
        }
        picked += 1;
        let (mw, mh) = (base.state.map_width as i32, base.state.map_height as i32);
        let (ox0, oy0) = (base.state.origin_x, base.state.origin_y);
        let mut origins: Vec<(i32, i32)> = Vec::new();
        for &x in bx.iter().skip(2) {
            // Viewport centre just left of, just right of, and straddling the block.
            origins.push((((x - 14).max(0)) << 8, oy0));
            origins.push((((x - 9).max(0)) << 8, oy0));
            origins.push((((x + 1).min(mw - 1)) << 8, oy0));
        }
        for &y in by.iter().skip(2) {
            origins.push((ox0, ((y - 10).max(0)) << 8));
            origins.push((ox0, ((y - 6).max(0)) << 8));
            origins.push((ox0, ((y + 1).min(mh - 1)) << 8));
        }
        origins.dedup();
        origins.truncate(9);
        r.note(|| format!("scroll-block map {map}: bx={bx:?} by={by:?} origins={origins:x?}"));
        for (i, (x, y)) in origins.into_iter().enumerate() {
            let mut s = fork(a, &base);
            // Add a few pixels so the band edge is not tile-aligned on screen.
            s.state.origin_x = x + 0x50;
            s.state.origin_y = y + 0x30;
            let name = format!("world/blocks/map={map:02}/origin={i:02}");
            if bx.len() > 2 || i % 2 == 0 {
                r.both(&name, &mut s, a);
            } else {
                r.shot(&name, &s, a);
            }
        }
    }
    r.note(|| format!("scroll-block levels sampled: {picked}"));
}

pub fn find_fg_priority_tile(a: &Keen4Assets, s: &KeenSim) -> Option<(i32, i32)> {
    let (mw, mh) = (s.state.map_width as i32, s.state.map_height as i32);
    let intile = &a.maps.tile_info.fg_intile;
    let is_prio = |tx: i32, ty: i32| {
        let fg = s.get_fg(tx, ty) as usize;
        fg > 0 && intile.get(fg).copied().unwrap_or(0) & 0x80 != 0
    };
    // Prefer a spot with a second priority tile next to it, so a 2-tile-wide sprite overlaps.
    for pass in 0..2 {
        for ty in 10..mh - 10 {
            for tx in 14..mw - 14 {
                if is_prio(tx, ty) && (pass == 1 || (is_prio(tx + 1, ty) && is_prio(tx, ty + 1))) {
                    return Some((tx, ty));
                }
            }
        }
    }
    None
}

pub fn cases_sprites(r: &mut Rec, a: &Keen4Assets) {
    // Find a level with foreground-priority tiles and park the camera and Keen on them.
    let mut found = None;
    for map in [1usize, 2, 3, 4, 5, 6, 7, 8] {
        let s = played_level(a, map, 30);
        if let Some(t) = find_fg_priority_tile(a, &s) {
            found = Some((map, s, t));
            break;
        }
    }
    let Some((map, mut base, (tx, ty))) = found else {
        r.note(|| "NO foreground-priority tile found in maps 1..=8".to_string());
        return;
    };
    base.state.origin_x = (tx - 10) << 8;
    base.state.origin_y = (ty - 6) << 8;
    let keen_shape = base.state.objs[0].shapenum;
    r.note(|| format!("sprites: map {map}, fg-priority tile ({tx},{ty}), keen shape {keen_shape}"));
    assert!(keen_shape > 0, "Keen has no shape after stepping; sprite cases would be empty");
    {
        let k = &mut base.state.objs[0];
        k.x = (tx << 8) - 0x40;
        k.y = (ty << 8) - 0x100;
    }

    // Keen at every priority over the foreground-priority tiles (3 draws on top, 0..=2 behind).
    for prio in [-1i16, 0, 1, 2, 3, 7] {
        let mut s = fork(a, &base);
        s.state.objs[0].priority = prio;
        r.both(&format!("sprites/keen-over-fg/priority={prio}"), &mut s, a);
    }
    let mut s = fork(a, &base);
    s.state.objs[0].priority = 3;
    s.debug.fg_priority = true;
    r.both("sprites/keen-over-fg/priority=3/debug-fg", &mut s, a);

    // Sprites with each `shifts` quantisation, at an odd pixel x, as extra sprites.
    let by_shift = |sh: i16| {
        a.ega
            .sprites
            .iter()
            .flatten()
            .find(|sp| sp.meta.shifts == sh && sp.bitmap.width >= 16)
            .map(|sp| sp.chunk_id as i16)
    };
    let other = a
        .ega
        .sprites
        .iter()
        .flatten()
        .find(|sp| !matches!(sp.meta.shifts, 1 | 2) && sp.bitmap.width >= 16)
        .map(|sp| sp.chunk_id as i16);
    let shift_ids = [("1", by_shift(1)), ("2", by_shift(2)), ("other", other)];
    r.note(|| format!("sprite chunks by shifts: {shift_ids:?}"));
    for (label, id) in shift_ids {
        let Some(id) = id else { continue };
        for px in [1, 3, 5, 6] {
            let mut s = fork(a, &base);
            s.state.objs[0].extra_sprite = Some(ExtraSprite {
                x: ((tx - 3) << 8) + px * 16,
                y: (ty - 2) << 8,
                shapenum: id,
                priority: 3,
            });
            r.shot(&format!("sprites/extra/shifts={label}/px={px}"), &s, a);
        }
    }
    // Extra sprites at each priority, both slots, plus invalid shapes.
    let star = shift_ids.iter().find_map(|(_, id)| *id).unwrap_or(keen_shape);
    for prio in [-2i16, 0, 1, 2, 3, 9] {
        let mut s = fork(a, &base);
        s.state.objs[0].extra_sprite = Some(ExtraSprite {
            x: (tx << 8) + 0x30,
            y: (ty << 8) - 0x80,
            shapenum: star,
            priority: prio,
        });
        s.state.objs[0].extra_sprite2 = Some(ExtraSprite {
            x: ((tx + 1) << 8) + 0x70,
            y: ty << 8,
            shapenum: keen_shape,
            priority: 3 - prio.clamp(0, 3),
        });
        r.both(&format!("sprites/extra/priority={prio}"), &mut s, a);
    }
    for (label, shape) in [("zero", 0i16), ("negative", -5), ("missing-chunk", 9999), ("below-sprites", 50)] {
        let mut s = fork(a, &base);
        s.state.objs[0].extra_sprite = Some(ExtraSprite {
            x: tx << 8,
            y: ty << 8,
            shapenum: shape,
            priority: 3,
        });
        s.state.objs[0].shapenum = shape;
        r.shot(&format!("sprites/invalid-shape/{label}"), &s, a);
    }

    // Objects whose state has no react routine draw their `placed_sprite` instead.
    let no_react = a.exe.states.iter().find(|(_, st)| st.react_addr == 0).map(|(o, _)| *o);
    let berk = a
        .exe
        .states
        .iter()
        .find(|(_, st)| matches!(st.react_addr, 0x11307 | 0x11362))
        .map(|(o, _)| *o);
    let unknown = (1u16..).find(|o| a.exe.state(*o).is_none()).unwrap();
    r.note(|| format!("states: no_react={no_react:x?} berkeloid={berk:x?} unknown={unknown:#x}"));
    if let Some(off) = no_react {
        for prio in [0i16, 1, 2, 3, 5] {
            let mut s = fork(a, &base);
            let k = &mut s.state.objs[0];
            k.state = off;
            k.placed_sprite = Some(ExtraSprite {
                x: (tx << 8) + 0x50,
                y: (ty << 8) - 0xc0,
                shapenum: keen_shape,
                priority: prio,
            });
            r.shot(&format!("sprites/placed/priority={prio}"), &s, a);
        }
        let mut s = fork(a, &base);
        s.state.objs[0].state = off;
        s.state.objs[0].placed_sprite = None;
        r.shot("sprites/placed/none", &s, a);
        let mut s = fork(a, &base);
        s.state.objs[0].state = off;
        s.state.objs[0].placed_sprite = Some(ExtraSprite {
            x: tx << 8,
            y: ty << 8,
            shapenum: 0,
            priority: 3,
        });
        r.shot("sprites/placed/shape-zero", &s, a);
    }
    // Berkeloid bodies always draw at priority 0 with a `temp1` y offset.
    if let Some(off) = berk {
        for temp1 in [0, 0x80, -0x180] {
            let mut s = fork(a, &base);
            let k = &mut s.state.objs[0];
            k.state = off;
            k.priority = 3;
            k.temp1 = temp1;
            r.shot(&format!("sprites/berkeloid-state/temp1={temp1}"), &s, a);
        }
    }
    for (label, class) in [("berkeloid-class", CLASS_BERKELOID), ("keen-class", base.state.objs[0].obclass)] {
        let mut s = fork(a, &base);
        let k = &mut s.state.objs[0];
        k.state = unknown;
        k.obclass = class;
        k.priority = 3;
        k.temp1 = -0x200;
        r.shot(&format!("sprites/unknown-state/{label}"), &s, a);
    }

    // Hidden objects.
    let mut s = fork(a, &base);
    s.state.objs[0].used = false;
    r.shot("sprites/keen-unused", &s, a);
    let mut s = fork(a, &base);
    s.state.objs[0].active = ACTIVE_NO;
    s.debug.actor_hitboxes = true;
    r.shot("sprites/keen-inactive/debug-hitboxes", &s, a);
    let mut s = fork(a, &base);
    s.state.objs.clear();
    s.debug.actor_hitboxes = true;
    r.both("sprites/no-objects/debug-hitboxes", &mut s, a);

    // Broken object chains: a cycle (stopped by the renderer's guard) and a dangling link.
    for (label, next) in [("cycle", Some(0usize)), ("dangling", Some(9999)), ("cut", None)] {
        let mut s = fork(a, &base);
        s.state.objs[0].next = next;
        s.state.objs[0].priority = 3;
        s.debug.actor_hitboxes = true;
        r.shot(&format!("sprites/chain/{label}"), &s, a);
    }

    // Draw order between overlapping objects is decided by `sprite_order`.
    if base.state.objs.len() > 2 {
        let other_idx = (2..base.state.objs.len()).find(|&i| base.state.objs[i].used);
        if let Some(oi) = other_idx {
            for (label, keen_order, other_order) in [("keen-first", 1u64, 2u64), ("keen-last", 2, 1), ("tie", 5, 5)] {
                let mut s = fork(a, &base);
                let (kx, ky) = (s.state.objs[0].x, s.state.objs[0].y);
                s.state.objs[0].sprite_order = keen_order;
                s.state.objs[0].priority = 1;
                let o = &mut s.state.objs[oi];
                o.x = kx + 0x60;
                o.y = ky + 0x40;
                o.shapenum = keen_shape + 1;
                o.priority = 1;
                o.active = 1;
                o.sprite_order = other_order;
                r.shot(&format!("sprites/order/{label}"), &s, a);
            }
        }
    }

    // Sprites clipped by each viewport edge.
    for (label, dx, dy) in [
        ("left", -8, 80),
        ("right", 320 - 8, 80),
        ("top", 150, -12),
        ("bottom", 150, 200 - 12),
        ("corner", -10, -14),
        ("outside", -200, -200),
    ] {
        let mut s = fork(a, &base);
        // Classic-viewport edges; in widescreen the same positions are inside the frame.
        let (ox, oy) = (s.state.origin_x, s.state.origin_y);
        let k = &mut s.state.objs[0];
        k.priority = 3;
        k.x = ox + dx * 16;
        k.y = oy + dy * 16;
        r.both(&format!("sprites/clip/{label}"), &mut s, a);
    }
}

pub fn cases_hud_and_overlays(r: &mut Rec, a: &Keen4Assets) {
    let level = played_level(a, 1, 260);
    let world = {
        let mut s = world_sim(a);
        for step in 1..=20usize {
            s.step(a, script(step, 3));
        }
        s.state.fade_level = 3;
        s
    };

    // Score box edge values.
    for (label, score, lives, ammo) in [
        ("zero", 0u32, 0i32, 0i32),
        ("typical", 12_300, 3, 8),
        ("nine-digits", 123_456_789, 99, 99),
        ("ten-digits", 1_234_567_890, 100, 100),
        ("score-as-negative", u32::MAX, -1, -1),
        ("score-i32-min", 0x8000_0000, -10, -32768),
        ("lives-1000", 999_999_999, 1000, 65536 + 7),
        ("one", 1, 1, 1),
    ] {
        let mut s = fork(a, &level);
        s.state.score = score;
        s.state.lives = lives;
        s.state.ammo = ammo;
        r.both(&format!("hud/scorebox/{label}"), &mut s, a);
    }
    let mut s = fork(a, &level);
    s.display.show_scorebox = false;
    r.both("hud/scorebox-hidden/level", &mut s, a);
    let mut s = fork(a, &world);
    s.display.show_scorebox = false;
    r.both("hud/scorebox-hidden/worldmap", &mut s, a);
    let mut s = fork(a, &world);
    s.state.lives = -1;
    r.both("hud/scorebox/worldmap-lives=-1", &mut s, a);

    // Demo sign forced onto a level and the world map (also with the score box disabled, which
    // must not hide the sign).
    for (label, src) in [("level", &level), ("worldmap", &world)] {
        let mut s = fork(a, src);
        s.state.is_demo = true;
        r.both(&format!("hud/demo-sign/{label}"), &mut s, a);
        s.display.show_scorebox = false;
        r.shot(&format!("hud/demo-sign/{label}/scorebox-hidden"), &s, a);
        s.state.origin_x += 0x35;
        s.state.origin_y += 0x57;
        r.shot(&format!("hud/demo-sign/{label}/odd-origin"), &s, a);
    }

    // Debug overlays, one flag at a time and all together.
    let flags: [(&str, DebugOverlays); 5] = [
        ("collision_grid", DebugOverlays { collision_grid: true, ..Default::default() }),
        ("actor_hitboxes", DebugOverlays { actor_hitboxes: true, ..Default::default() }),
        ("fg_priority", DebugOverlays { fg_priority: true, ..Default::default() }),
        ("infoplane_tags", DebugOverlays { infoplane_tags: true, ..Default::default() }),
        (
            "all",
            DebugOverlays {
                collision_grid: true,
                actor_hitboxes: true,
                fg_priority: true,
                infoplane_tags: true,
            },
        ),
    ];
    // Hit boxes with a forced object chain 0 -> 1 -> 2: slot 1 (the score object) is skipped,
    // slot 2 is drawn, and Keen's box is thinner than the 4-pixel minimum in both directions.
    {
        let mut s = fork(a, &level);
        s.debug.actor_hitboxes = true;
        assert!(s.state.objs.len() >= 3, "expected at least three object slots");
        let (l, t) = (s.state.objs[0].left, s.state.objs[0].top);
        s.state.objs[0].right = l + 0x10;
        s.state.objs[0].bottom = t + 0x20;
        s.state.objs[0].next = Some(1);
        s.state.objs[1].next = Some(2);
        s.state.objs[2].next = None;
        for (idx, dx) in [(1usize, -0x300), (2, 0x300)] {
            let o = &mut s.state.objs[idx];
            o.used = true;
            o.active = 1;
            o.shapenum = 0;
            o.left = l + dx;
            o.top = t - 0x100;
            o.right = l + dx + 0x180;
            o.bottom = t + 0x100;
        }
        r.both("debug/actor_hitboxes/forced-chain", &mut s, a);
    }

    let map19 = level_sim(a, 19);
    let level7 = played_level(a, 7, 40);
    for (fname, dbg) in flags {
        for (label, src) in [("level01", &level), ("level07", &level7), ("worldmap", &world), ("map19", &map19)] {
            let mut s = fork(a, src);
            s.debug = dbg;
            r.both(&format!("debug/{fname}/{label}"), &mut s, a);
        }
    }
}

// ---------------------------------------------------------------------------------------------
// Cases: windows over the world view
// ---------------------------------------------------------------------------------------------

pub fn cases_status(r: &mut Rec, a: &Keen4Assets) {
    let level = played_level(a, 1, 260);
    let world = world_sim(a);

    // Scroll positions around the two clip thresholds the renderer uses
    // (`scroll_y + 0xa8 >= 0x48` and `> 0x98`), from fully closed to fully open and beyond.
    for scroll_y in [
        -0xa8, -0x98, -0x90, -0x80, -0x68, -0x61, -0x60, -0x5f, -0x58, -0x40, -0x20, -0x11, -0x10,
        -0x0f, -0x08, -0x01, 0, 8, 0x20,
    ] {
        let mut s = fork(a, &level);
        s.state.mode = status(scroll_y, false);
        // The threshold named in the case is `scroll_y + 0xa8`, the value renderer.rs compares.
        r.both(&format!("status/scroll_y={scroll_y}/edge={:#x}", scroll_y + 0xa8), &mut s, a);
    }
    for inv in 0..5usize {
        for (label, src, rtw) in [("level", &level, false), ("worldmap", &world, true)] {
            let mut s = fork(a, src);
            inventory(&mut s.state, inv);
            s.state.mode = status(0, rtw);
            r.both(&format!("status/open/{label}/inventory={inv}"), &mut s, a);
            if inv >= 3 {
                s.state.mode = status(-0x30, rtw);
                r.shot(&format!("status/half/{label}/inventory={inv}"), &s, a);
            }
        }
    }
    // Individual fields.
    for gems in 0..16u8 {
        let mut s = fork(a, &level);
        s.state.gems = std::array::from_fn(|i| (gems >> i) & 1);
        s.state.mode = status(0, false);
        r.shot(&format!("status/open/gems={gems:04b}"), &s, a);
    }
    for rescued in 0..=9u8 {
        let mut s = fork(a, &level);
        s.state.council_rescued = rescued;
        s.state.lives = rescued as i32 * 11;
        s.state.drops = 99 - rescued as i32 * 11;
        s.state.ammo = rescued as i32 * 111;
        s.state.mode = status(0, false);
        r.shot(&format!("status/open/rescued={rescued}"), &s, a);
    }
    for (label, d) in [("easy", Difficulty::Easy), ("normal", Difficulty::Normal), ("hard", Difficulty::Hard)] {
        let mut s = fork(a, &level);
        s.state.difficulty = d;
        s.state.has_wetsuit = d != Difficulty::Normal;
        s.state.mode = status(0, false);
        r.shot(&format!("status/open/difficulty={label}"), &s, a);
    }
    // Location name of every level, and an out-of-range map index (fallback name).
    for map in 0..a.maps.map_count() {
        if !a.maps.has_map(map) {
            continue;
        }
        let mut s = level_sim(a, map);
        s.state.mode = status(0, map == 0);
        s.display.widescreen = map % 2 == 1;
        r.shot(&format!("status/open/location/map={map:02}"), &s, a);
    }
    let mut s = fork(a, &level);
    s.state.current_map = 99;
    s.state.mode = status(0, false);
    r.both("status/open/location/map=99-fallback", &mut s, a);
}

pub fn cases_windows(r: &mut Rec, a: &Keen4Assets) {
    let level = played_level(a, 1, 260);
    let world = world_sim(a);

    // Retry menu.
    for map in [1usize, 4, 10, 17, 18, 99] {
        for selected in [0u8, 1] {
            for blink in [0u16, 16] {
                let mut s = fork(a, &level);
                s.state.mode = GameMode::RetryMenu {
                    map_idx: map,
                    selected,
                    blink_tick: blink,
                };
                let name = format!("retry/map={map:02}/selected={selected}/blink={blink}");
                if map == 1 {
                    r.both(&name, &mut s, a);
                } else {
                    r.shot(&name, &s, a);
                }
            }
        }
    }
    for blink in [15u16, 31, 32, 48, 65535] {
        let mut s = fork(a, &level);
        s.state.mode = GameMode::RetryMenu {
            map_idx: 2,
            selected: 1,
            blink_tick: blink,
        };
        r.shot(&format!("retry/map=02/selected=1/blink={blink}"), &s, a);
    }
    let mut s = fork(a, &level);
    s.state.mode = GameMode::RetryMenu {
        map_idx: 3,
        selected: 7,
        blink_tick: 0,
    };
    r.shot("retry/map=03/selected=7", &s, a);

    // Level intro: every level's entry text, every countdown step.
    for map in 0..=20usize {
        let mut s = fork(a, &level);
        s.state.mode = GameMode::LevelIntro {
            map_idx: map,
            timer: 70,
            anim_step: 0,
        };
        s.display.widescreen = map % 2 == 1;
        r.shot(&format!("levelintro/text/map={map:02}"), &s, a);
    }
    for anim in [0u8, 1, 9, 10, 15, 19, 20, 29, 30, 39, 40, 49, 50, 59, 60, 100, 255] {
        let mut s = fork(a, &level);
        s.state.mode = GameMode::LevelIntro {
            map_idx: 1,
            timer: 1,
            anim_step: anim,
        };
        let name = format!("levelintro/anim={anim:03}");
        if anim % 10 == 0 {
            r.both(&name, &mut s, a);
        } else {
            r.shot(&name, &s, a);
        }
    }

    // NPC dialogs: every speaker / layout, with and without header and extra picture.
    let speakers: [(&str, DialogSpeaker); 6] = [
        ("none", DialogSpeaker::None),
        ("keen-normal", DialogSpeaker::KeenNormal),
        ("keen-thumbsup", DialogSpeaker::KeenThumbsUp),
        ("keen-shocked", DialogSpeaker::KeenShocked),
        ("council-elder", DialogSpeaker::CouncilElder),
        ("princess-lindsey", DialogSpeaker::PrincessLindsey),
    ];
    let body = "No sweat, oh\nguardian of wisdom!";
    for (sname, sp) in &speakers {
        for (hname, header) in [("plain", None), ("header", Some("Princess Lindsey says:"))] {
            for (xname, extra) in [("nopic", None), ("pic", Some(0x70u16))] {
                let mut s = fork(a, &level);
                s.state.mode = dialog(vec![page(sp.clone(), header, body, extra)], 0);
                let name = format!("dialog/{sname}/{hname}/{xname}");
                if extra.is_none() {
                    r.both(&name, &mut s, a);
                } else {
                    r.shot(&name, &s, a);
                }
            }
        }
        // Empty body, as the "shocked" janitor page uses.
        let mut s = fork(a, &level);
        s.state.mode = dialog(vec![page(sp.clone(), None, "", None)], 0);
        r.shot(&format!("dialog/{sname}/empty-body"), &s, a);
    }
    // Real texts from the executable.
    let mut real: Vec<(String, DialogPage)> = Vec::new();
    for (i, t) in a.exe.janitor_pages.iter().enumerate() {
        let sp = if i == 2 { DialogSpeaker::KeenNormal } else { DialogSpeaker::CouncilElder };
        real.push((format!("janitor={i}"), page(sp, None, t, None)));
    }
    for (i, t) in a.exe.lindsey_lines.iter().enumerate() {
        let (sp, hdr) = if i < 2 {
            (DialogSpeaker::PrincessLindsey, Some(a.exe.lindsey_header.as_str()))
        } else {
            (DialogSpeaker::KeenNormal, None)
        };
        real.push((format!("lindsey={i}"), page(sp, hdr, t, None)));
    }
    real.push(("wetsuit-normal".into(), page(DialogSpeaker::KeenNormal, None, &a.exe.got_wetsuit, None)));
    real.push(("wetsuit-thumbsup".into(), page(DialogSpeaker::KeenThumbsUp, None, &a.exe.got_wetsuit, None)));
    real.push(("cant-swim".into(), page(DialogSpeaker::KeenNormal, None, &a.exe.cant_swim, None)));
    real.push(("debug-keys".into(), page(DialogSpeaker::None, None, "Debug keys active", None)));
    real.push((
        "cheat-option".into(),
        page(
            DialogSpeaker::None,
            None,
            "Cheat Option!\n\nYou just got all\nthe keys, 99 shots,\nand an extra keen!",
            None,
        ),
    ));
    for (i, (name, p)) in real.into_iter().enumerate() {
        let src = if name == "cant-swim" { &world } else { &level };
        let mut s = fork(a, src);
        s.state.mode = dialog(vec![p], 0);
        s.display.widescreen = i % 2 == 1;
        r.shot(&format!("dialog/real/{name}"), &s, a);
    }
    // Page selection: second page, and an index past the end (no window at all).
    let pages = vec![
        page(DialogSpeaker::CouncilElder, None, "first page", None),
        page(DialogSpeaker::KeenThumbsUp, None, "second page", None),
    ];
    for idx in [0usize, 1, 2] {
        let mut s = fork(a, &level);
        s.state.mode = dialog(pages.clone(), idx);
        r.both(&format!("dialog/pages/index={idx}"), &mut s, a);
    }
    let mut s = fork(a, &level);
    s.state.mode = dialog(Vec::new(), 0);
    r.shot("dialog/pages/empty", &s, a);
    // Text clipped by every frame edge, non-Latin-1 and control characters, blank lines.
    let wide_line = "This single line is much wider than the whole screen, so it is clipped on both sides. ".repeat(3);
    let tall = format!(
        "{wide_line}\n\n\u{20ac}uro \u{e9}t\u{e9} \u{1}\u{7f}\u{ff}\n{}trailing newline\n",
        "line\n".repeat(30)
    );
    for (sname, sp) in [("none", DialogSpeaker::None), ("council-elder", DialogSpeaker::CouncilElder), ("keen-normal", DialogSpeaker::KeenNormal)] {
        let mut s = fork(a, &level);
        s.state.mode = dialog(vec![page(sp, Some(&wide_line), &tall, None)], 0);
        r.both(&format!("dialog/{sname}/overflowing-text"), &mut s, a);
    }

    // Game over and the debug warp prompt.
    for (label, src) in [("level", &level), ("worldmap", &world)] {
        let mut s = fork(a, src);
        s.state.mode = GameMode::GameOver { timer: 100 };
        r.both(&format!("gameover/{label}"), &mut s, a);
        let long_input = "1234567890".repeat(8);
        for input in ["", "1", "18", "999", long_input.as_str()] {
            let mut s = fork(a, src);
            s.state.mode = GameMode::DebugWarpPrompt {
                input: input.to_string(),
                return_to_world: label == "worldmap",
            };
            let shown = if input.len() > 8 { "80-digits" } else { input };
            r.both(&format!("warp/{label}/input={shown:?}"), &mut s, a);
        }
    }
}

// ---------------------------------------------------------------------------------------------
// Cases: cross-cutting matrices over one representative frame per screen category
// ---------------------------------------------------------------------------------------------

pub fn representatives(a: &Keen4Assets) -> Vec<(&'static str, KeenSim)> {
    let mut out: Vec<(&'static str, KeenSim)> = Vec::new();
    let lim = match ck4_sim::world::initial_terminator_phase(a) {
        TerminatorPhase::Pan { lim, .. } => lim,
        _ => 1000,
    };
    let level = played_level(a, 1, 260);
    let world = {
        let mut s = world_sim(a);
        for step in 1..=20usize {
            s.step(a, script(step, 3));
        }
        s.state.fade_level = 3;
        // New games start with the camera on the right scroll limit, where pel-pan changes
        // nothing; pull it three and a half tiles into the map.
        s.state.origin_x -= 0x380;
        s
    };
    let with_mode = |src: &KeenSim, mode: GameMode| {
        let mut s = fork(a, src);
        s.state.mode = mode;
        s.state.fade_level = 3;
        s
    };
    let blank = new_sim(a);

    out.push((
        "terminator-pan",
        with_mode(
            &blank,
            term(TerminatorPhase::Pan {
                acc: lim / 2,
                lim,
                credit_idx: 1,
                credit_y: 100,
                credit_step: 1,
                credit_last_y: 100,
            }),
        ),
    ));
    out.push(("terminator-scaleup", with_mode(&blank, term(TerminatorPhase::ScaleUp { step: 12 }))));
    out.push((
        "terminator-dissolve",
        with_mode(&blank, term(TerminatorPhase::Dissolve { step: 120, hold: 0 })),
    ));
    out.push((
        "title",
        with_mode(
            &blank,
            GameMode::TitleScreen {
                timer: 100,
                cycle_step: 0,
                wait_for_key: false,
            },
        ),
    ));
    out.push((
        "starwars",
        with_mode(
            &blank,
            GameMode::StarWarsCrawl {
                scroll_acc: 900,
                max_rows: 10000,
                cycle_step: 2,
            },
        ),
    ));
    {
        let mut s = new_sim(a);
        s.play_demo(a, 0);
        // Far enough for the camera to have left the scroll limit.
        for _ in 0..300 {
            s.step(a, InputState::default());
        }
        s.state.fade_level = 3;
        out.push(("demo", s));
    }
    {
        let mut s = new_sim(a);
        s.open_high_scores(a);
        for _ in 0..40 {
            s.step(a, InputState::default());
        }
        s.state.fade_level = 3;
        out.push(("highscores-view", s));
        let mut s = new_sim(a);
        s.open_high_scores(a);
        s.state.high_scores[2].name = "Keen".to_string();
        s.state.mode = high_scores(Some(2), 0, Some(2));
        s.state.fade_level = 3;
        out.push(("highscores-enter", s));
    }
    {
        let mut s = with_mode(&blank, Panel::new(ControlCard::Main, 1, false).mode());
        s.save_slots[1] = Some(("Slot".to_string(), "{}".to_string()));
        out.push(("panel-main", s));
        let s = with_mode(
            &blank,
            Panel {
                dialog: Some(confirm_dialog()),
                ..Panel::new(ControlCard::Main, 1, true)
            }
            .mode(),
        );
        out.push(("panel-dialog", s));
        let mut s = with_mode(
            &blank,
            Panel {
                editing_slot: Some((1, "NAME".to_string())),
                ..Panel::new(ControlCard::SaveGame, 1, true)
            }
            .mode(),
        );
        s.save_slots[0] = Some(("Slot".to_string(), "{}".to_string()));
        out.push(("panel-savegame-edit", s));
        out.push(("panel-keymovement", with_mode(&blank, Panel::new(ControlCard::KeyMovement, 2, false).mode())));
    }
    out.push(("help-menu", with_mode(&blank, help(None, 2, 0, 0, false))));
    out.push(("help-page", with_mode(&blank, help(Some(0), 0, 1, 60000, false))));
    out.push(("help-endtext", with_mode(&blank, help(Some(0), 0, 0, 0x46, true))));
    {
        let mut s = with_mode(&level, status(0, false));
        inventory(&mut s.state, 1);
        out.push(("status-level", s));
        let mut s = with_mode(&world, status(-0x30, true));
        inventory(&mut s.state, 2);
        out.push(("status-worldmap", s));
    }
    out.push((
        "retry",
        with_mode(
            &level,
            GameMode::RetryMenu {
                map_idx: 1,
                selected: 1,
                blink_tick: 16,
            },
        ),
    ));
    out.push((
        "paddle",
        with_mode(&blank, paddle(100, 180, (151 << 2) | 2, 100 << 2, true, 5, 21, Some(false))),
    ));
    out.push((
        "paddle-over-level",
        with_mode(&level, paddle(90, 200, 140 << 2, 90 << 2, true, 2, 3, None)),
    ));
    out.push((
        "levelintro",
        with_mode(
            &level,
            GameMode::LevelIntro {
                map_idx: 1,
                timer: 10,
                anim_step: 30,
            },
        ),
    ));
    out.push((
        "dialog-none",
        with_mode(
            &level,
            dialog(vec![page(DialogSpeaker::None, None, "Debug keys active", None)], 0),
        ),
    ));
    out.push((
        "dialog-left-portrait",
        with_mode(
            &level,
            dialog(
                vec![page(
                    DialogSpeaker::PrincessLindsey,
                    Some(&a.exe.lindsey_header),
                    &a.exe.lindsey_lines[0],
                    None,
                )],
                0,
            ),
        ),
    ));
    out.push((
        "dialog-right-portrait",
        with_mode(
            &world,
            dialog(vec![page(DialogSpeaker::KeenShocked, None, "", Some(0x70))], 0),
        ),
    ));
    out.push(("gameover", with_mode(&level, GameMode::GameOver { timer: 10 })));
    out.push((
        "warp",
        with_mode(
            &level,
            GameMode::DebugWarpPrompt {
                input: "12".to_string(),
                return_to_world: false,
            },
        ),
    ));
    out.push(("worldmap", fork(a, &world)));
    out.push(("level", fork(a, &level)));
    out
}

/// Categories whose window position subtracts the EGA pel-pan, plus the plain world views.
pub const PAN_CATEGORIES: [&str; 12] = [
    "status-level",
    "status-worldmap",
    "retry",
    "levelintro",
    "dialog-none",
    "dialog-left-portrait",
    "dialog-right-portrait",
    "gameover",
    "warp",
    "worldmap",
    "level",
    "demo",
];

pub fn cases_matrices(r: &mut Rec, a: &Keen4Assets, variants: &[(&str, &Keen4Assets)]) {
    let mut reps = representatives(a);

    // Baseline + all four palette presets + fade levels 0..=5, in both viewports.
    for (cat, s) in reps.iter_mut() {
        r.both(&format!("rep/{cat}/base"), s, a);
        for ws in [false, true] {
            s.display.widescreen = ws;
            r.fades(&format!("rep/{cat}"), s, a);
        }
        s.display.widescreen = false;
        for (preset, pname) in PRESETS.into_iter().skip(1) {
            s.display.palette = preset;
            r.shot(&format!("rep/{cat}/palette={pname}"), s, a);
            // Presets crossed with partial fades (grey CRT presets have duplicate colours, which
            // the high-score remap and the OR-mask lookup are sensitive to).
            for f in [1u8, 2, 4] {
                s.state.fade_level = f;
                r.shot(&format!("rep/{cat}/palette={pname}/fade={f}"), s, a);
            }
            s.state.fade_level = 3;
        }
        s.display.palette = PalettePreset::Ega;
        s.display.widescreen = true;
        s.display.palette = PalettePreset::AmberCrt;
        r.shot(&format!("rep/{cat}/palette=amber-crt"), s, a);
        s.display.palette = PalettePreset::Ega;
        s.display.widescreen = false;
    }

    // EGA pel-pan 0 / 2 / 4 / 6 and the no-pan flag under every window-style screen.
    for (cat, s) in reps.iter_mut() {
        if !PAN_CATEGORIES.contains(cat) {
            continue;
        }
        let ox = s.state.origin_x;
        for pan in [0, 2, 4, 6] {
            set_pan(&mut s.state, pan);
            r.both(&format!("pan/{cat}/pelpan={pan}"), s, a);
        }
        // Odd pixel: pel-pan is `& 6`, the camera itself is `& !1`.
        s.state.origin_x = (ox & !0x7f) | (5 << 4);
        r.shot(&format!("pan/{cat}/pixel=5"), s, a);
        set_pan(&mut s.state, 6);
        s.state.nopanflag = true;
        r.both(&format!("pan/{cat}/pelpan=6/nopan"), s, a);
        set_pan(&mut s.state, 2);
        r.shot(&format!("pan/{cat}/pelpan=2/nopan"), s, a);
        s.state.nopanflag = false;
        // Pel-pan together with a partial fade.
        set_pan(&mut s.state, 4);
        s.state.fade_level = 2;
        r.shot(&format!("pan/{cat}/pelpan=4/fade=2"), s, a);
        s.state.fade_level = 3;
        s.state.origin_x = ox;
    }

    // Modified asset sets rendered against the same sim states: injected OR-mask pixels, missing
    // pictures / sprites (fallback drawing), no fonts at all, and the "quirk" set.
    for (vname, va) in variants {
        for (cat, s) in reps.iter_mut() {
            for f in [3u8, 1, 2] {
                s.state.fade_level = f;
                r.shot(&format!("{vname}/{cat}/fade={f}"), s, va);
            }
            s.state.fade_level = 3;
            s.display.widescreen = true;
            r.shot(&format!("{vname}/{cat}/fade=3"), s, va);
            s.display.widescreen = false;
        }
    }
    // OR-mask pixels under the remaining fade levels and a duplicate-colour preset.
    if let Some((vname, va)) = variants.first() {
        for (cat, s) in reps.iter_mut() {
            for f in [0u8, 4, 5] {
                s.state.fade_level = f;
                r.shot(&format!("{vname}/{cat}/fade={f}"), s, va);
            }
            s.state.fade_level = 3;
            s.display.palette = PalettePreset::GreenCrt;
            r.shot(&format!("{vname}/{cat}/palette=green-crt"), s, va);
            s.display.palette = PalettePreset::Ega;
        }
    }
}

// ---------------------------------------------------------------------------------------------
// Modified asset sets
// ---------------------------------------------------------------------------------------------

/// Retail data has no OR-mask pixels in anything that gets drawn, so inject them: every third
/// opaque pixel of every masked tile, masked picture, picture and sprite gets `MASK_OR_FLAG`.
pub fn or_mask_assets() -> (Keen4Assets, usize) {
    let mut a = load_assets();
    let ega = std::sync::Arc::get_mut(&mut a.ega).expect("fresh assets are uniquely owned");
    let mut injected = 0usize;
    let mut flag = |pixels: &mut [u8], stride: usize| {
        for (i, c) in pixels.iter_mut().enumerate() {
            let (x, y) = (i % stride.max(1), i / stride.max(1));
            if *c != TRANSPARENT && *c & MASK_OR_FLAG == 0 && (x + 2 * y) % 3 == 0 {
                *c |= MASK_OR_FLAG;
                injected += 1;
            }
        }
    };
    for t in ega.tile8m.iter_mut() {
        flag(t, 8);
    }
    for t in ega.tile16m.iter_mut() {
        flag(t, 16);
    }
    for p in ega.picms.iter_mut().flatten() {
        let w = p.width as usize;
        flag(&mut p.pixels, w);
    }
    for p in ega.pics.iter_mut().flatten() {
        let w = p.width as usize;
        flag(&mut p.pixels, w);
    }
    for sp in ega.sprites.iter_mut().flatten() {
        let w = sp.bitmap.width as usize;
        flag(&mut sp.bitmap.pixels, w);
    }
    (a, injected)
}

/// Pictures and sprites the renderer has explicit fallbacks for are removed.
pub fn missing_assets() -> Keen4Assets {
    use ck4_formats::egagraph::{START_PICM, START_PICS, START_SPRITES};
    let mut a = load_assets();
    let ega = std::sync::Arc::get_mut(&mut a.ega).expect("fresh assets are uniquely owned");
    // control-panel backdrop, help menu, title, crawl backdrop, help frame, paddle-war title,
    // portraits, level-intro pictures
    for chunk in [103usize, 6, 109, 0x6C, 0x50, 0x51, 0x52, 0x53, 0x54, 100, 0x2d, 0x2f, 0x30, 0x6E, 0x6F, 0x70, 0x71, 0x72, 0x73, 0x74, 0x75, 0x76, 0x77] {
        ega.pics[chunk - START_PICS] = None;
    }
    for chunk in [121usize, 0x7a, 0x7b] {
        ega.picms[chunk - START_PICM] = None;
    }
    // paddle, balls, demo sign, score box
    for chunk in [124usize, 125, 126, 0x81, 253] {
        ega.sprites[chunk - START_SPRITES] = None;
    }
    ega.end_text.clear();
    ega.terminator_commander = None;
    // No dedicated cursor glyph: the high-score name cursor falls back to '_'.
    if let Some(f) = ega.fonts.first_mut() {
        f.widths[0x80] = 0;
    }
    a
}

/// No fonts, empty terminator outline, no 8x8 tiles: every "asset not there" early-out. The
/// title picture is cropped to 300x150 so the title centring and the dissolve's bounds checks
/// see a picture smaller than the screen.
pub fn bare_assets() -> Keen4Assets {
    use ck4_formats::egagraph::START_PICS;
    let mut a = load_assets();
    let ega = std::sync::Arc::get_mut(&mut a.ega).expect("fresh assets are uniquely owned");
    ega.fonts.clear();
    if let Some(title) = ega.pics[109 - START_PICS].as_mut() {
        let (ow, nw, nh) = (title.width as usize, 300usize, 150usize);
        assert!(ow >= nw && title.height as usize >= nh, "title picture smaller than expected");
        let mut px = Vec::with_capacity(nw * nh);
        for y in 0..nh {
            px.extend_from_slice(&title.pixels[y * ow..y * ow + nw]);
        }
        title.pixels = px;
        title.width = nw as u16;
        title.height = nh as u16;
    }
    if let Some(tk) = ega.terminator_keen.as_mut() {
        tk.row_spans.clear();
    }
    ega.tile8.clear();
    ega.tile8m.clear();
    a
}

/// Makes call-site parameters observable that retail data hides:
/// * unmasked 8x8 / 16x16 tiles get `TRANSPARENT` and OR-flagged pixels, so a tile blit with the
///   wrong `masked` flag differs;
/// * the two status-screen side pictures become tall and wide enough to overlap each other and
///   to reach both clip bounds and both scroll thresholds;
/// * the three terminator / crawl palettes get 16 distinct registers (retail ones repeat);
/// * every foreground tile gets a north-wall value `id % 19`, so the collision overlay meets
///   every wall class including 16 and 17;
/// * help article 0 erases parts of a full-screen picture with `^B` boxes;
/// * the help-menu cursor picture is wide enough to reach under the menu picture, so their
///   draw order shows.
pub fn quirk_assets() -> Keen4Assets {
    use ck4_formats::egagraph::{START_PICM, START_PICS};
    use ck4_formats::IndexedBitmap;
    let mut a = load_assets();
    let ega = std::sync::Arc::get_mut(&mut a.ega).expect("fresh assets are uniquely owned");
    let holes = |pixels: &mut [u8], stride: usize| {
        for (i, c) in pixels.iter_mut().enumerate() {
            let (x, y) = (i % stride, i / stride);
            if (x + y) % 5 == 0 {
                *c = TRANSPARENT;
            } else if (x + 2 * y) % 7 == 3 {
                *c |= MASK_OR_FLAG;
            }
        }
    };
    for t in ega.tile8.iter_mut() {
        holes(t, 8);
    }
    for t in ega.tile16.iter_mut() {
        holes(t, 16);
    }
    for chunk in [0x7ausize, 0x7b] {
        let (w, h) = (0x70usize, 0x110usize);
        let pixels = (0..w * h)
            .map(|i| {
                let (x, y) = (i % w, i / w);
                if (x / 4 + y / 4) % 3 == 0 {
                    TRANSPARENT
                } else {
                    ((x / 8 + y / 8 + chunk) % 16) as u8
                }
            })
            .collect();
        ega.picms[chunk - START_PICM] = Some(IndexedBitmap {
            width: w as u16,
            height: h as u16,
            pixels,
        });
    }
    {
        let (w, h) = (0x50usize, 0x18usize);
        ega.pics[0x2d - START_PICS] = Some(IndexedBitmap {
            width: w as u16,
            height: h as u16,
            pixels: (0..w * h).map(|i| ((i % w + i / w) % 16) as u8).collect(),
        });
    }
    ega.help_texts[0] = b"^P\n^G 10 0 109\n^B 60 88 40 24\n^B 130 200 33 17\n^L 64 92\nbox\n^E".to_vec();

    let exe = std::sync::Arc::get_mut(&mut a.exe).expect("fresh assets are uniquely owned");
    let distinct: [u8; 16] = [0, 1, 2, 3, 4, 5, 6, 7, 0x18, 0x19, 0x1a, 0x1b, 0x1c, 0x1d, 0x1e, 0x1f];
    for i in 0..16 {
        exe.terminator_pal1[i] = distinct[i];
        exe.terminator_pal2[i] = distinct[15 - i];
        exe.terminator_pal3[i] = distinct[(i + 3) % 16];
    }

    for (id, n) in a.maps.tile_info.north_wall.iter_mut().enumerate() {
        *n = (id % 19) as u8;
    }
    a
}

/// Cases that only make sense with [`quirk_assets`]; the sim states come from the retail data.
pub fn cases_quirks(r: &mut Rec, a: &Keen4Assets, q: &Keen4Assets) {
    let level = played_level(a, 1, 260);

    // Status-screen side pictures around both scroll thresholds and against both clip bounds.
    for scroll_y in [-0x61, -0x60, -0x5f, -0x11, -0x10, -0x0f, 0, 0x20] {
        let mut s = fork(a, &level);
        inventory(&mut s.state, 1);
        s.state.mode = status(scroll_y, false);
        r.both(&format!("quirks/status/scroll_y={scroll_y}"), &mut s, q);
    }

    // Council icons in the high-score table (unmasked 8x8 tiles).
    let mut s = new_sim(a);
    s.open_high_scores(a);
    s.state.fade_level = 3;
    for (slot, e) in s.state.high_scores.iter_mut().enumerate() {
        e.completed = slot as u16 + 1;
    }
    s.state.mode = high_scores(None, 0, None);
    r.both("quirks/highscores/council-icons", &mut s, q);

    // Collision overlay over every north-wall class.
    let mut s = fork(a, &level);
    s.debug.collision_grid = true;
    r.both("quirks/debug/collision_grid", &mut s, q);

    // `^B` boxes over a picture.
    let mut s = new_sim(a);
    s.state.fade_level = 3;
    s.state.mode = help(Some(0), 0, 0, 0, false);
    r.both("quirks/help/boxes-over-picture", &mut s, q);

    // Crawl text colour with a 16-colour palette, at a scroll position with text on screen.
    let mut s = new_sim(a);
    s.state.fade_level = 3;
    for acc in [400, 1600] {
        s.state.mode = GameMode::StarWarsCrawl {
            scroll_acc: acc,
            max_rows: 10000,
            cycle_step: 2,
        };
        r.both(&format!("quirks/starwars/acc={acc}"), &mut s, q);
    }
}

// ---------------------------------------------------------------------------------------------
// Case list
// ---------------------------------------------------------------------------------------------

/// Base assets plus the modified sets the cases render against.
pub struct AssetSet {
    pub a: Keen4Assets,
    pub or_assets: Keen4Assets,
    pub injected: usize,
    pub missing: Keen4Assets,
    pub bare: Keen4Assets,
    pub synthetic_help: Keen4Assets,
    pub quirks: Keen4Assets,
}

pub fn load_asset_set() -> AssetSet {
    let a = load_assets();
    let (or_assets, injected) = or_mask_assets();
    AssetSet {
        a,
        or_assets,
        injected,
        missing: missing_assets(),
        bare: bare_assets(),
        synthetic_help: synthetic_help_assets(),
        quirks: quirk_assets(),
    }
}

/// A named group of cases.
pub type Section<'x> = (&'static str, Box<dyn Fn(&mut Rec) + 'x>);

/// Every golden case, in recorded order, grouped into sections.
pub fn all_sections(set: &AssetSet) -> Vec<Section<'_>> {
    let a = &set.a;
    vec![
        ("terminator", Box::new(move |r: &mut Rec| cases_terminator(r, a))),
        ("title+crawl", Box::new(move |r: &mut Rec| cases_title_and_crawl(r, a))),
        ("attract-run", Box::new(move |r: &mut Rec| cases_attract_run(r, a))),
        ("demos", Box::new(move |r: &mut Rec| cases_demos(r, a))),
        ("highscores", Box::new(move |r: &mut Rec| cases_high_scores(r, a))),
        ("panel", Box::new(move |r: &mut Rec| cases_control_panel(r, a))),
        ("help", Box::new(move |r: &mut Rec| cases_help(r, a))),
        ("help-synthetic", Box::new(move |r: &mut Rec| cases_help_synthetic(r, &set.synthetic_help))),
        ("paddle", Box::new(move |r: &mut Rec| cases_paddle_war(r, a))),
        ("first-frames", Box::new(move |r: &mut Rec| cases_first_frames(r, a))),
        ("level-runs", Box::new(move |r: &mut Rec| cases_level_runs(r, a))),
        ("camera", Box::new(move |r: &mut Rec| cases_camera(r, a))),
        ("scroll-blocks", Box::new(move |r: &mut Rec| cases_scroll_block_levels(r, a))),
        ("sprites", Box::new(move |r: &mut Rec| cases_sprites(r, a))),
        ("hud+debug", Box::new(move |r: &mut Rec| cases_hud_and_overlays(r, a))),
        ("status", Box::new(move |r: &mut Rec| cases_status(r, a))),
        ("windows", Box::new(move |r: &mut Rec| cases_windows(r, a))),
        (
            "matrices",
            Box::new(move |r: &mut Rec| {
                cases_matrices(
                    r,
                    a,
                    &[
                        ("ormask", &set.or_assets),
                        ("missing", &set.missing),
                        ("bare", &set.bare),
                        ("quirks", &set.quirks),
                    ],
                )
            }),
        ),
        ("quirks", Box::new(move |r: &mut Rec| cases_quirks(r, a, &set.quirks))),
    ]
}

/// Calls `f(index, full case name, sim, assets)` for every golden case, in recorded order.
/// Returns the number of cases.
pub fn for_each_case(set: &AssetSet, f: impl FnMut(usize, &str, &KeenSim, &Keen4Assets)) -> usize {
    let mut r = Rec::visitor(f);
    for (_, sec) in all_sections(set) {
        sec(&mut r);
    }
    let n = r.got.len();
    r.finish();
    n
}
