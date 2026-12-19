pub mod actors_mod10;
pub mod actors_mod11;
pub mod actors_mod12;
pub mod attract;
pub mod canvas;
pub mod hd;
pub mod keen;
pub mod obj;
pub mod physics;
pub mod renderer;
pub mod rng;
pub mod sim;
pub mod state_machine;
pub mod tile_anim;
pub mod types;
pub mod world;
pub mod worldmap;

pub use renderer::{frame_dimensions, render_frame};
pub use sim::{
    KeenSim, RewindSnapshot, MAX_REWIND_SNAPSHOTS, SFX_BIG_SCORE, SFX_BUMP, SFX_CANDY,
    SFX_COUNCIL_RESCUED, SFX_DIE, SFX_DOOR_OPEN, SFX_ENTER_LEVEL, SFX_EXTRA_LIFE, SFX_JUMP,
    SFX_KEYGEM, SFX_LAND, SFX_LEVEL_COMPLETE, SFX_POGO, SFX_SHOT_WALL, SFX_STUNNER_FIRE,
    SFX_STUNNER_HIT, SFX_SWIM, SFX_SWITCH, SFX_WALK1, SFX_WALK2, SFX_WORLD_STEP,
};
pub use types::*;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::state_machine::{has_contact_handler, has_react_handler, has_think_handler};
    use ck4_formats::Keen4Assets;
    use std::path::Path;

    fn load_assets() -> Keen4Assets {
        let base = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../game");
        let game_dir = ck4_formats::resolve_game_dir(&base);
        let exe = std::fs::read(ck4_formats::find_game_exe(&game_dir).unwrap()).unwrap();
        let ega = std::fs::read(game_dir.join("EGAGRAPH.CK4")).unwrap();
        let maps = std::fs::read(game_dir.join("GAMEMAPS.CK4")).unwrap();
        let audio = std::fs::read(game_dir.join("AUDIO.CK4")).unwrap();
        Keen4Assets::from_bytes(&exe, &ega, &maps, &audio).unwrap()
    }

    #[test]
    fn all_reachable_states_have_implemented_handlers() {
        let assets = load_assets();
        let mut missing_think = Vec::new();
        let mut missing_contact = Vec::new();
        let mut missing_react = Vec::new();

        for (&off, st) in &assets.exe.states {
            if st.think_addr != 0 && !has_think_handler(st.think_addr) {
                missing_think.push((off, st.think_addr));
            }
            if st.contact_addr != 0 && !has_contact_handler(st.contact_addr) {
                missing_contact.push((off, st.contact_addr));
            }
            if st.react_addr != 0 && !has_react_handler(st.react_addr) {
                missing_react.push((off, st.react_addr));
            }
        }

        assert!(
            missing_think.is_empty(),
            "Unmapped think addresses: {missing_think:05X?}"
        );
        assert!(
            missing_contact.is_empty(),
            "Unmapped contact addresses: {missing_contact:05X?}"
        );
        assert!(
            missing_react.is_empty(),
            "Unmapped react addresses: {missing_react:05X?}"
        );
    }

    #[test]
    fn apogee_v10_smoke_title_worldmap_level1() {
        let game_dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../game/apogee");
        if !game_dir.is_dir() {
            return;
        }
        let exe = std::fs::read(game_dir.join("KEEN4E.EXE")).unwrap();
        let ega = std::fs::read(game_dir.join("EGAGRAPH.CK4")).unwrap();
        let maps = std::fs::read(game_dir.join("GAMEMAPS.CK4")).unwrap();
        let audio = std::fs::read(game_dir.join("AUDIO.CK4")).unwrap();
        let assets = Keen4Assets::from_bytes(&exe, &ega, &maps, &audio).unwrap();

        // All normalized Apogee v1.0 states must map cleanly to implemented handlers
        for (&off, st) in &assets.exe.states {
            assert!(st.think_addr == 0 || has_think_handler(st.think_addr), "state 0x{off:04x} think 0x{:05x}", st.think_addr);
            assert!(st.contact_addr == 0 || has_contact_handler(st.contact_addr), "state 0x{off:04x} contact 0x{:05x}", st.contact_addr);
            assert!(st.react_addr == 0 || has_react_handler(st.react_addr), "state 0x{off:04x} react 0x{:05x}", st.react_addr);
        }

        let mut sim = KeenSim::new(&assets);
        let mut fb = Vec::new();

        // Title intro
        for _ in 0..30 {
            sim.step(&assets, InputState::default());
        }
        let (w, h) = render_frame(&sim, &assets, &mut fb);
        assert_eq!((w, h), (WIDE_W, WIDE_H));
        assert!(fb.chunks_exact(4).any(|p| p[0] > 0 || p[1] > 0 || p[2] > 0));

        // World map
        sim.warp_to_level(&assets, 0, Difficulty::Normal);
        for _ in 0..10 {
            sim.step(&assets, InputState::default());
        }
        render_frame(&sim, &assets, &mut fb);
        assert!(fb.chunks_exact(4).any(|p| p[0] > 0 || p[1] > 0 || p[2] > 0));

        // Level 1 (Border Village)
        sim.warp_to_level(&assets, 1, Difficulty::Normal);
        for _ in 0..10 {
            sim.step(&assets, InputState::default());
        }
        render_frame(&sim, &assets, &mut fb);
        assert!(fb.chunks_exact(4).any(|p| p[0] > 0 || p[1] > 0 || p[2] > 0));
    }

    #[test]
    fn apogee_v14_smoke_title_worldmap_level1() {
        let game_dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../game/apogee-1.4");
        if !game_dir.is_dir() {
            return;
        }
        let exe = std::fs::read(game_dir.join("KEEN4E.EXE")).unwrap();
        let ega = std::fs::read(game_dir.join("EGAGRAPH.CK4")).unwrap();
        let maps = std::fs::read(game_dir.join("GAMEMAPS.CK4")).unwrap();
        let audio = std::fs::read(game_dir.join("AUDIO.CK4")).unwrap();
        let assets = Keen4Assets::from_bytes(&exe, &ega, &maps, &audio).unwrap();

        // All normalized Apogee v1.4 states must map cleanly to implemented handlers
        for (&off, st) in &assets.exe.states {
            assert!(st.think_addr == 0 || has_think_handler(st.think_addr), "state 0x{off:04x} think 0x{:05x}", st.think_addr);
            assert!(st.contact_addr == 0 || has_contact_handler(st.contact_addr), "state 0x{off:04x} contact 0x{:05x}", st.contact_addr);
            assert!(st.react_addr == 0 || has_react_handler(st.react_addr), "state 0x{off:04x} react 0x{:05x}", st.react_addr);
        }

        let mut sim = KeenSim::new(&assets);
        let mut fb = Vec::new();

        // Title intro
        for _ in 0..30 {
            sim.step(&assets, InputState::default());
        }
        let (w, h) = render_frame(&sim, &assets, &mut fb);
        assert_eq!((w, h), (WIDE_W, WIDE_H));
        assert!(fb.chunks_exact(4).any(|p| p[0] > 0 || p[1] > 0 || p[2] > 0));

        // World map
        sim.warp_to_level(&assets, 0, Difficulty::Normal);
        for _ in 0..10 {
            sim.step(&assets, InputState::default());
        }
        render_frame(&sim, &assets, &mut fb);
        assert!(fb.chunks_exact(4).any(|p| p[0] > 0 || p[1] > 0 || p[2] > 0));

        // Level 1 (Border Village)
        sim.warp_to_level(&assets, 1, Difficulty::Normal);
        for _ in 0..10 {
            sim.step(&assets, InputState::default());
        }
        render_frame(&sim, &assets, &mut fb);
        assert!(fb.chunks_exact(4).any(|p| p[0] > 0 || p[1] > 0 || p[2] > 0));
    }

    #[test]
    fn plays_all_four_retail_demos_and_highscores_demo() {
        let assets = load_assets();
        let mut sim = KeenSim::new(&assets);
        let mut fb = Vec::new();

        // Initial TerminatorIntro frame at acc=0 is empty; after panning into view it renders non-black
        for _ in 0..30 {
            sim.step(&assets, InputState::default());
        }
        let (w, h) = render_frame(&sim, &assets, &mut fb);
        assert_eq!((w, h), (WIDE_W, WIDE_H));
        assert!(fb.chunks_exact(4).any(|p| p[0] > 0 || p[1] > 0 || p[2] > 0));

        // High scores map 19
        sim.open_high_scores(&assets);
        assert!(matches!(sim.state.mode, GameMode::HighScores { .. }));
        sim.step(&assets, InputState::default());
        render_frame(&sim, &assets, &mut fb);
        assert!(fb.chunks_exact(4).any(|p| p[0] > 0 || p[1] > 0 || p[2] > 0));

        // All retail demos (4 attract demos + 5th chunk in EGAGRAPH)
        assert_eq!(assets.ega.demos.len(), 5);
        for d in 0..4 {
            sim.play_demo(&assets, d);
            assert!(matches!(
                sim.state.mode,
                GameMode::DemoPlayback { demo_idx, .. } if demo_idx == d
            ));
            let start_x = sim.state.objs[0].x;
            let start_y = sim.state.objs[0].y;
            let mut moved = false;
            for _ in 0..240 {
                sim.step(&assets, InputState::default());
                if sim.state.objs[0].x != start_x || sim.state.objs[0].y != start_y {
                    moved = true;
                }
            }
            assert!(moved, "Demo {d} should move Keen during playback");
            render_frame(&sim, &assets, &mut fb);
            assert!(fb.chunks_exact(4).any(|p| p[0] > 0 || p[1] > 0 || p[2] > 0));
        }
    }

    #[test]
    fn all_20_maps_load_and_simulate_cleanly_at_all_difficulties() {
        let assets = load_assets();
        let mut sim = KeenSim::new(&assets);
        let mut fb = Vec::new();

        for diff in [Difficulty::Easy, Difficulty::Normal, Difficulty::Hard] {
            for map_idx in 0..assets.maps.map_count() {
                sim.warp_to_level(&assets, map_idx, diff);
                if map_idx > 0 {
                    sim.step(
                        &assets,
                        InputState {
                            start_confirm: true,
                            ..Default::default()
                        },
                    );
                }
                for t in 0..20 {
                    let inp = if t % 2 == 0 {
                        InputState {
                            right: true,
                            ..Default::default()
                        }
                    } else {
                        InputState::default()
                    };
                    sim.step(&assets, inp);
                }
                if map_idx == 0 {
                    sim.display.widescreen = true;
                    let (ww, wh) = render_frame(&sim, &assets, &mut fb);
                    assert_eq!((ww, wh), (WIDE_W, WIDE_H));
                    sim.display.widescreen = false;
                    let (cw, ch) = render_frame(&sim, &assets, &mut fb);
                    assert_eq!((cw, ch), (CLASSIC_W, CLASSIC_H));
                }
            }
        }
    }

    #[test]
    fn keen_mechanics_pogo_shoot_save_load_help_status_and_paddle_war() {
        let assets = load_assets();
        let mut sim = KeenSim::new(&assets);
        let mut fb = Vec::new();

        // Warp to Border Village (Map 1)
        sim.warp_to_level(&assets, 1, Difficulty::Normal);
        assert!(matches!(
            sim.state.mode,
            GameMode::LevelIntro { map_idx: 1, .. }
        ));
        sim.step(
            &assets,
            InputState {
                start_confirm: true,
                ..Default::default()
            },
        );
        assert!(matches!(sim.state.mode, GameMode::PlayingLevel));

        let start_x = sim.state.objs[0].x;
        for _ in 0..40 {
            sim.step(
                &assets,
                InputState {
                    left: true,
                    ..Default::default()
                },
            );
        }
        assert!(sim.state.objs[0].x < start_x, "Keen should walk left");
        assert!(
            sim.state.objs[0].hitnorth != 0,
            "Keen should stand cleanly on floor"
        );

        // Pogo should transition Keen into pogo sprites (211..=214)
        sim.step(
            &assets,
            InputState {
                pogo: true,
                ..Default::default()
            },
        );
        for _ in 0..4 {
            sim.step(&assets, InputState::default());
        }
        let pogo_spr = sim.state.objs[0].shapenum as usize;
        assert!(
            (211..=214).contains(&pogo_spr),
            "Expected pogo sprite in 211..=214, got {pogo_spr}"
        );
        assert_eq!(sim.keen_action_for_telemetry(), KeenAction::Pogo);

        // Shoot stunner (air-shoot state windup takes ~10-16 tics before spawning shot)
        sim.step(
            &assets,
            InputState {
                fire: true,
                ..Default::default()
            },
        );
        for _ in 0..24 {
            sim.step(&assets, InputState::default());
        }
        assert!(sim.state.ammo < 5, "Shooting should consume ammo (ammo={})", sim.state.ammo);

        // Rewind & Save/Load v2
        let saved = sim.save_state_json().expect("save JSON");
        assert!(!sim.rewind.is_empty());
        assert!(sim.step_rewind(&assets));
        sim.load_state_json(&assets, &saved).expect("load JSON");

        // Status screen
        sim.open_status_screen();
        assert!(matches!(sim.state.mode, GameMode::StatusScreen { .. }));
        for _ in 0..15 {
            sim.step(&assets, InputState::default());
        }
        render_frame(&sim, &assets, &mut fb);

        // Help viewer
        sim.open_help_viewer(&assets, Some(0));
        assert!(matches!(sim.state.mode, GameMode::HelpViewer { .. }));
        sim.step(
            &assets,
            InputState {
                right: true,
                ..Default::default()
            },
        );
        render_frame(&sim, &assets, &mut fb);

        // Paddle War
        sim.open_paddle_war();
        assert!(matches!(sim.state.mode, GameMode::PaddleWar { .. }));
        for _ in 0..90 {
            sim.step(
                &assets,
                InputState {
                    right: true,
                    ..Default::default()
                },
            );
        }
        render_frame(&sim, &assets, &mut fb);
    }

    #[test]
    fn world_map_enter_level_by_shoot_and_no_block_border_tiles() {
        let assets = load_assets();
        let mut sim = KeenSim::new(&assets);
        sim.new_game(&assets, Difficulty::Normal);
        assert!(matches!(sim.state.mode, GameMode::WorldMap));
        assert_eq!(sim.state.current_map, 0);

        // Idle on world map must not walk indefinitely (`ctrl.dir == 8`)
        let x0 = sim.state.objs[0].x;
        let y0 = sim.state.objs[0].y;
        for _ in 0..10 {
            sim.step(&assets, InputState::default());
        }
        assert_eq!(sim.state.ctrl.dir, 8);
        assert_eq!(sim.state.objs[0].x, x0);
        assert_eq!(sim.state.objs[0].y, y0);

        // Locate a Border Village (0xC001) trigger tile on map 0 and walk Keen onto it
        let mw = sim.state.map_width as usize;
        let (tx, ty) = sim
            .state
            .info_plane
            .iter()
            .enumerate()
            .find(|(_, &v)| v == 0xC001)
            .map(|(idx, _)| ((idx % mw) as i32, (idx / mw) as i32))
            .expect("Map 0 must contain Border Village entry 0xC001");
        sim.state.objs[0].x = tx << 8;
        sim.state.objs[0].y = ty << 8;
        sim.state.objs[0].recompute_bounds(&assets);

        // Pressing fire ("shooting") enters Border Village without skipping LevelIntro while held
        sim.step(
            &assets,
            InputState {
                fire: true,
                ..Default::default()
            },
        );
        assert_eq!(sim.state.current_map, 1);
        assert!(matches!(
            sim.state.mode,
            GameMode::LevelIntro { map_idx: 1, .. }
        ));
        sim.step(
            &assets,
            InputState {
                fire: true,
                ..Default::default()
            },
        );
        assert!(
            matches!(sim.state.mode, GameMode::LevelIntro { map_idx: 1, .. }),
            "Holding fire must not immediately skip LevelIntro"
        );
        sim.step(&assets, InputState::default());
        sim.step(
            &assets,
            InputState {
                fire: true,
                ..Default::default()
            },
        );
        assert!(matches!(sim.state.mode, GameMode::PlayingLevel));

        // Verify widescreen clamps away from TED5 BLOCK border columns (mw - 2 .. mw)
        sim.return_to_world_map(&assets);
        sim.display.widescreen = true;
        sim.state.origin_x = sim.state.scroll_max_x;
        let mut fb = Vec::new();
        let (w, h) = render_frame(&sim, &assets, &mut fb);
        assert_eq!((w, h), (WIDE_W, WIDE_H));

        // Compare right-edge pixels against a shifted borderless view; the rightmost 32px must not draw BLOCK tile art
        let mw_i = sim.state.map_width as i32;
        let border_fg = sim.get_fg(mw_i - 1, 10) as usize;
        let border_bg = sim.get_bg(mw_i - 1, 10) as usize;
        let pal = sim.display.palette.rgba_table();
        let expected_tile = if border_fg != 0 {
            assets.ega.tile16m.get(border_fg)
        } else {
            assets.ega.tile16.get(border_bg)
        };
        if let Some(bt) = expected_tile {
            let mut tile_px = vec![0u8; 16 * 16 * 4];
            for i in 0..256 {
                tile_px[i * 4..i * 4 + 4].copy_from_slice(&pal[(bt[i] as usize) & 0x0f]);
            }
            // Check right 2 columns of framebuffer at row y=160..176 cannot equal a tiled border row
            let row_start = (160 * w + (w - 16)) * 4;
            assert_ne!(&fb[row_start..row_start + 64], &tile_px[0..64]);
        }
    }

    #[test]
    fn zero_speed_tiles_never_flicker_and_house_door_does_not_blink_keen() {
        let assets = load_assets();
        let mut saw_zero_speed = false;
        let mut saw_auto_anim = false;

        for (tid, (&anim, &spd)) in assets
            .maps
            .tile_info
            .fg_anim
            .iter()
            .zip(assets.maps.tile_info.fg_speed.iter())
            .enumerate()
        {
            if anim != 0 && spd == 0 {
                saw_zero_speed = true;
                for tick in 0..=200 {
                    assert_eq!(
                        tile_anim::animated_tile_id(
                            tid,
                            &assets.maps.tile_info.fg_anim,
                            &assets.maps.tile_info.fg_speed,
                            tick,
                        ),
                        tid,
                        "Tile {tid} has speed==0 and must never auto-animate"
                    );
                }
            } else if anim != 0 && spd > 0 {
                saw_auto_anim = true;
                let mut distinct = std::collections::HashSet::new();
                for tick in 0..=320 {
                    distinct.insert(tile_anim::animated_tile_id(
                        tid,
                        &assets.maps.tile_info.fg_anim,
                        &assets.maps.tile_info.fg_speed,
                        tick,
                    ));
                }
                assert!(distinct.len() > 1, "Auto-animated tile {tid} should cycle");
            }
        }
        assert!(saw_zero_speed, "Expected tiles with anim != 0 and speed == 0");
        assert!(saw_auto_anim, "Expected auto-animated tiles with speed > 0");

        // Entering a house sets `invuln_timer = 0x6e`; Keen must remain visible every tick
        let mut sim = KeenSim::new(&assets);
        sim.warp_to_level(&assets, 1, Difficulty::Normal);
        sim.state.mode = GameMode::PlayingLevel;
        let mut ref_fb = Vec::new();
        sim.state.invuln_timer = 0x6e;
        render_frame(&sim, &assets, &mut ref_fb);

        let mut cmp_fb = Vec::new();
        for t in [0x6c, 0x6a, 0x68, 0] {
            sim.state.invuln_timer = t;
            render_frame(&sim, &assets, &mut cmp_fb);
            assert_eq!(cmp_fb, ref_fb, "Keen must not blink during doorway invuln_timer={t}");
        }
    }

    fn mutate_save(saved: &str, f: impl FnOnce(&mut serde_json::Value)) -> String {
        let mut v: serde_json::Value = serde_json::from_str(saved).unwrap();
        f(&mut v);
        v.to_string()
    }

    #[test]
    fn load_state_rejects_invalid_payloads_without_panicking() {
        let assets = load_assets();
        let mut sim = KeenSim::new(&assets);
        sim.warp_to_level(&assets, 1, Difficulty::Normal);
        let saved = sim.save_state_json().unwrap();
        let before = sim.state.clone();

        let cases: Vec<(&str, String)> = vec![
            ("version", mutate_save(&saved, |v| v["version"] = 99.into())),
            (
                "current_map",
                mutate_save(&saved, |v| v["state"]["current_map"] = 500.into()),
            ),
            (
                "map_idx",
                mutate_save(&saved, |v| {
                    v["state"]["mode"] =
                        serde_json::json!({"level-intro": {"map_idx": 77, "timer": 5, "anim_step": 0}})
                }),
            ),
            (
                "map_width zero",
                mutate_save(&saved, |v| v["state"]["map_width"] = 0.into()),
            ),
            (
                "plane length",
                mutate_save(&saved, |v| {
                    v["state"]["fg_plane"].as_array_mut().unwrap().pop();
                }),
            ),
            (
                "plane size mismatch",
                mutate_save(&saved, |v| v["state"]["map_height"] = 1.into()),
            ),
            (
                "empty objs",
                mutate_save(&saved, |v| v["state"]["objs"] = serde_json::json!([])),
            ),
            (
                "riding_obj out of bounds",
                mutate_save(&saved, |v| v["state"]["riding_obj"] = 100_000.into()),
            ),
            (
                "next_extra_life",
                mutate_save(&saved, |v| v["state"]["next_extra_life"] = 0.into()),
            ),
            ("garbage", "{not json".to_string()),
        ];

        for (name, json) in cases {
            let err = sim.load_state_json(&assets, &json);
            assert!(err.is_err(), "case {name} should be rejected");
            assert_eq!(
                sim.state.current_map, before.current_map,
                "case {name} must not modify state"
            );
            assert_eq!(
                sim.state.fg_plane, before.fg_plane,
                "case {name} must not modify state"
            );
        }
    }

    #[test]
    fn widescreen_respects_scroll_blocks_hides_top_brown_row() {
        let assets = load_assets();
        let mut sim = KeenSim::new(&assets);
        sim.display.widescreen = true;
        sim.display.show_scorebox = false;
        sim.warp_to_level(&assets, 1, Difficulty::Normal);
        sim.state.mode = GameMode::PlayingLevel;

        // Upper surface band of Border Village: scroll_block_y at row 3 hides brown bg=0 rows 2..=3.
        sim.state.origin_y = 4 << 8;
        let mut fb = Vec::new();
        let (w, h) = render_frame(&sim, &assets, &mut fb);
        assert_eq!((w, h), (WIDE_W, WIDE_H));

        // Tile 0 (bg=0 at y=2..3) is solid EGA brown (`[170, 85, 0, 255]`).
        let brown_tile = &assets.ega.tile16[0];
        let pal = sim.display.palette.rgba_table();
        let mut brown_row = vec![0u8; 16 * 4];
        for i in 0..16 {
            brown_row[i * 4..i * 4 + 4].copy_from_slice(&pal[(brown_tile[i] as usize) & 0x0f]);
        }
        assert!(
            !(0..w - 16).step_by(16).all(|x| &fb[x * 4..(x + 16) * 4] == &brown_row[..]),
            "Top row of Border Village must not render the solid brown y=2..3 ceiling band"
        );

        // House interior band of Border Village: y=[23..=35] (208px < 240px viewport).
        // Scroll blocks at y=22 and y=36 must clamp tiles and letterbox the 16px top/bottom margins.
        sim.state.origin_y = 23 << 8;
        render_frame(&sim, &assets, &mut fb);
        let black = pal[0];
        for py in (0..16).chain((h - 16)..h) {
            for px in 0..w {
                let di = (py * w + px) * 4;
                assert_eq!(
                    &fb[di..di + 4],
                    &black,
                    "Letterbox margin pixel ({px}, {py}) leaked past scroll block"
                );
            }
        }
    }

    #[test]
    fn normal_jump_lands_and_walks_on_moving_platform() {
        let assets = load_assets();
        let mut sim = KeenSim::new(&assets);
        sim.warp_to_level(&assets, 3, Difficulty::Normal); // Perilous Pit
        sim.state.mode = GameMode::PlayingLevel;

        let plat_idx = sim
            .state
            .objs
            .iter()
            .position(|o| {
                o.used
                    && o.obclass == crate::obj::CLASS_PLATFORM
                    && o.x == (22 << 8)
                    && o.y >= (38 << 8)
            })
            .expect("Map 3 should contain moving platform at (22, 40)");

        // Settle Keen standing on flat tile (27, 43) right of platform (22, 40).
        sim.state.objs[0].x = 27 << 8;
        sim.state.objs[0].y = (43 << 8) - 497;
        sim.state.objs[0].recompute_bounds(&assets);
        sim.state.objs[0].hitnorth = 1;
        sim.state.riding_obj = None;
        crate::worldmap::update_camera_center(&assets, &mut sim.state, 0);

        for _ in 0..5 {
            sim.step(&assets, InputState::default());
        }

        // Initiate a real normal jump (NOT pogo) to the left toward platform (22, 40).
        let mut landed = false;
        let mut min_bot = i32::MAX;
        for tick in 0..90 {
            let kleft = sim.state.objs[0].left;
            let pleft = sim.state.objs[plat_idx].left;
            let go_left = kleft > pleft + 0x80 && tick < 55;
            let inp = InputState {
                left: go_left && !landed,
                jump: tick < 25,
                ..Default::default()
            };
            sim.step(&assets, inp);
            min_bot = min_bot.min(sim.state.objs[0].bottom);
            if sim.state.riding_obj == Some(plat_idx) {
                landed = true;
                break;
            }
        }
        assert!(
            landed,
            "Normal jump must land Keen on moving platform (final state={:#06x}, min_bot={}, bottom={}, plat.top={})",
            sim.state.objs[0].state,
            min_bot,
            sim.state.objs[0].bottom,
            sim.state.objs[plat_idx].top
        );

        // Stand on the moving platform for 60 ticks without sinking through.
        for t in 0..60 {
            sim.step(&assets, InputState::default());
            assert_eq!(
                sim.state.riding_obj,
                Some(plat_idx),
                "Keen fell/sank off moving platform on standing tick {t} (state={:#06x})",
                sim.state.objs[0].state
            );
            let diff = (sim.state.objs[0].bottom - (sim.state.objs[plat_idx].top - 0x10)).abs();
            assert!(
                diff <= 0x20,
                "Keen drifted vertically on platform (bottom={}, plat.top={})",
                sim.state.objs[0].bottom,
                sim.state.objs[plat_idx].top
            );
        }

        // Walk right smoothly on the platform (no `& !0x7f` wipeout).
        let x_before = sim.state.objs[0].x;
        for _ in 0..10 {
            sim.step(
                &assets,
                InputState {
                    right: true,
                    ..Default::default()
                },
            );
        }
        assert!(
            sim.state.objs[0].x > x_before + 0x40,
            "Keen must walk smoothly on platform (x_before={x_before}, x_after={})",
            sim.state.objs[0].x
        );
        assert_eq!(sim.state.riding_obj, Some(plat_idx));

        // Normal jump off the moving platform.
        for _ in 0..4 {
            sim.step(
                &assets,
                InputState {
                    jump: true,
                    ..Default::default()
                },
            );
        }
        assert_eq!(
            sim.state.riding_obj, None,
            "Normal jump while standing on platform must release riding_obj"
        );
        assert!(
            sim.state.objs[0].yspeed < 0,
            "Normal jump off platform must give upward yspeed (got {})",
            sim.state.objs[0].yspeed
        );
    }

    #[test]
    fn play_start_reseeds_rng_resets_time_and_demo_is_title_duration_independent() {
        let assets = load_assets();

        let mut sim_a = KeenSim::new(&assets);
        sim_a.display.widescreen = true;
        for _ in 0..17 {
            sim_a.step(&assets, InputState::default());
        }
        sim_a.play_demo(&assets, 0);

        let mut sim_b = KeenSim::new(&assets);
        sim_b.display.widescreen = false;
        for _ in 0..101 {
            sim_b.step(&assets, InputState::default());
        }
        sim_b.play_demo(&assets, 0);

        assert_eq!(sim_a.state.rnd_index, 0);
        assert_eq!(sim_b.state.rnd_index, 0);
        assert_eq!(sim_a.state.lasttimecount, 3);
        assert_eq!(sim_b.state.lasttimecount, 3);
        assert_eq!(sim_a.state.tics, 3);
        assert_eq!(sim_b.state.tics, 3);

        for t in 0..300 {
            sim_a.step(&assets, InputState::default());
            sim_b.step(&assets, InputState::default());
            assert_eq!(
                (
                    sim_a.state.objs[0].x,
                    sim_a.state.objs[0].y,
                    sim_a.state.objs[0].state,
                    sim_a.state.rnd_index,
                    sim_a.state.lasttimecount,
                ),
                (
                    sim_b.state.objs[0].x,
                    sim_b.state.objs[0].y,
                    sim_b.state.objs[0].state,
                    sim_b.state.rnd_index,
                    sim_b.state.lasttimecount,
                ),
                "Demo 0 diverged on tick {t} due to title duration or widescreen"
            );
        }

        // Entering a level from LevelIntro must also reset RNG & lasttimecount (from clock seed when non-demo)
        let mut sim_lvl = KeenSim::new(&assets);
        sim_lvl.warp_to_level(&assets, 1, Difficulty::Normal);
        sim_lvl.state.rnd_index = 123;
        sim_lvl.state.lasttimecount = 999;
        sim_lvl.state.wall_clock_hundredths = Some(42);
        sim_lvl.step(
            &assets,
            InputState {
                start_confirm: true,
                ..Default::default()
            },
        );
        assert!(matches!(sim_lvl.state.mode, GameMode::PlayingLevel));
        assert_eq!(sim_lvl.state.rnd_index, 42);
        assert_eq!(sim_lvl.state.lasttimecount, 3);
        assert_eq!(sim_lvl.state.tics, 3);
    }

    #[test]
    fn objects_iterate_in_creation_order_and_new_spawns_run_same_frame() {
        let assets = load_assets();
        let mut sim = KeenSim::new(&assets);
        sim.warp_to_level(&assets, 1, Difficulty::Normal);
        sim.state.mode = GameMode::PlayingLevel;

        let a = crate::obj::get_new_obj(&mut sim.state).unwrap();
        let b = crate::obj::get_new_obj(&mut sim.state).unwrap();
        crate::obj::remove_obj(&mut sim.state, a);
        let c = crate::obj::get_new_obj(&mut sim.state).unwrap();
        assert_eq!(c, a, "Slot index may be reused from free pool");
        assert_eq!(
            sim.state.objs[b].next,
            Some(c),
            "Live list must append reused slot to the tail in creation order"
        );
        assert_eq!(sim.state.objs[c].prev, Some(b));
        assert_eq!(sim.state.objs[c].next, None);
        assert_eq!(sim.state.last_obj, Some(c));

        // Firing a stunner shot inside Pass 1 (do_actor(0)) appends the shot to the tail,
        // and Pass 1 must run the newly spawned shot in that same spawn frame.
        sim.state.ammo = 5;
        let mut shot_idx = None;
        for t in 0..20 {
            sim.step(
                &assets,
                InputState {
                    fire: t == 0,
                    ..Default::default()
                },
            );
            if let Some(sidx) = sim
                .state
                .objs
                .iter()
                .position(|o| o.used && o.obclass == crate::obj::CLASS_KEEN_SHOT)
            {
                shot_idx = Some(sidx);
                break;
            }
        }
        let sidx = shot_idx.expect("Keen should spawn a stunner shot");
        assert!(
            sim.state.objs[sidx].xmove != 0 || sim.state.objs[sidx].ticcount > 0,
            "Newly spawned shot must execute Pass 1 in its spawn frame (xmove={}, ticcount={})",
            sim.state.objs[sidx].xmove,
            sim.state.objs[sidx].ticcount
        );
    }

    #[test]
    fn new_state_and_change_state_zero_caller_accumulated_move() {
        let assets = load_assets();

        // 1. Poison Slug calling new_state on poo must not drift by +-64 in its poo-spawn tick.
        let mut sim = KeenSim::new(&assets);
        sim.warp_to_level(&assets, 2, Difficulty::Normal); // Slug Village
        sim.state.mode = GameMode::PlayingLevel;
        let slug_idx = sim
            .state
            .objs
            .iter()
            .position(|o| o.used && o.obclass == crate::obj::CLASS_POISON_SLUG)
            .expect("Slug Village should contain Poison Slugs");
        sim.state.objs[slug_idx].active = crate::obj::ACTIVE_ALWAYS;
        sim.state.objs[slug_idx].state = 0x204E; // tictime=60, xmove=64, think=t_slug_poo
        sim.state.objs[slug_idx].ticcount = 59;
        sim.state.objs[slug_idx].xdir = 1;
        let slug_x_before = sim.state.objs[slug_idx].x;
        // Run do_actor directly via one simulation step with Keen far/invulnerable
        sim.state.invuln_timer = 100;
        sim.step(&assets, InputState::default());
        assert_eq!(
            sim.state.objs[slug_idx].x, slug_x_before,
            "Slug must not drift on the tick t_slug_poo calls new_state"
        );

        // 2. Dopefish calling change_state on Keen when swallowing must not apply its swoop step.
        let mut sim2 = KeenSim::new(&assets);
        sim2.warp_to_level(&assets, 17, Difficulty::Normal); // Well of Wishes
        let didx = sim2
            .state
            .objs
            .iter()
            .position(|o| o.used && o.obclass == crate::obj::CLASS_DOPEFISH)
            .expect("Well of Wishes should contain a Dopefish");
        {
            sim2.state.mode = GameMode::PlayingLevel;
            sim2.state.objs[didx].active = crate::obj::ACTIVE_ALWAYS;
            sim2.state.objs[didx].clipping = 0;
            sim2.state.objs[didx].xdir = 1;
            sim2.state.objs[didx].state = 0x35FC; // t_dopefish_eat
            sim2.state.objs[didx].temp4 = 0; // target Keen
            // Put Dopefish right-edge 20 globals left of Keen right+0x20, y 16 globals off
            let (kx, ky, kright) = (
                sim2.state.objs[0].x,
                sim2.state.objs[0].y,
                sim2.state.objs[0].right,
            );
            let target_oright = kright + 0x20 - 20;
            let dx = target_oright - sim2.state.objs[didx].right;
            sim2.state.objs[didx].x += dx;
            sim2.state.objs[didx].y = ky - 0x100 + 16;
            sim2.state.objs[didx].recompute_bounds(&assets);
            let dope_x_before = sim2.state.objs[didx].x;
            let dope_y_before = sim2.state.objs[didx].y;
            let _ = kx;
            sim2.step(&assets, InputState::default());
            assert_eq!(sim2.state.objs[0].state, 0x36CE);
            assert_eq!(
                (sim2.state.objs[didx].x, sim2.state.objs[didx].y),
                (dope_x_before, dope_y_before),
                "Dopefish must not apply last swoop step on swallow tick"
            );
        }
    }

    #[test]
    fn walk_to_pogo_zeroes_xmove_not_ymove() {
        let assets = load_assets();
        let mut sim = KeenSim::new(&assets);
        sim.warp_to_level(&assets, 1, Difficulty::Normal);
        sim.state.mode = GameMode::PlayingLevel;

        // Place Keen grounded in Walk right state (`0x1094`, tictime=6, xmove=24) with ticcount=3
        // so that on Frame 0 (`tics=3`) the state machine completes `0x1094` (+3*24 xmove before think)
        // and then `t_walk` handles pogo press -> must zero `clip_xmove`, leaving Keen's x unchanged.
        sim.state.objs[0].state = 0x1094;
        sim.state.objs[0].xdir = 1;
        sim.state.objs[0].hitnorth = 1;
        sim.state.objs[0].ticcount = 3;
        let x_before = sim.state.objs[0].x;
        sim.step(
            &assets,
            InputState {
                right: true,
                pogo: true,
                ..Default::default()
            },
        );
        assert_eq!(sim.state.objs[0].state, 0x110c);
        assert_eq!(
            sim.state.objs[0].xmove, 0,
            "Walk->pogo must zero accumulated xmove on launch tick (x_before={x_before}, x_after={})",
            sim.state.objs[0].x
        );
    }

    #[test]
    fn pit_death_clears_god_mode_and_does_not_freeze_under_door_invuln() {
        let assets = load_assets();

        // Case A: god mode clears on pit death and triggers death state (`0x0cf2` or `0x0d10`), not state 0
        let mut sim_god = KeenSim::new(&assets);
        sim_god.warp_to_level(&assets, 1, Difficulty::Normal);
        sim_god.state.mode = GameMode::PlayingLevel;
        sim_god.cheats.god_mode = true;
        sim_god.state.invuln_timer = 0;
        let pit_y = sim_god.state.scroll_max_y + 0xe00;
        sim_god.state.objs[0].state = 0x11a2;
        sim_god.state.objs[0].y = pit_y;
        sim_god.state.objs[0].recompute_bounds(&assets);
        sim_god.step(&assets, InputState::default());
        assert!(
            !sim_god.cheats.god_mode,
            "Pit death must clear god mode (g_c6ab = 0)"
        );
        assert!(
            sim_god.state.objs[0].state == 0x0cf2 || sim_god.state.objs[0].state == 0x0d10,
            "Pit death must put Keen into death state, got {:#06x}",
            sim_god.state.objs[0].state
        );
        assert!(sim_god.state.scroll_lock);

        // Case B: door invulnerability timer must NOT leave Keen frozen in state 0
        let mut sim_door = KeenSim::new(&assets);
        sim_door.warp_to_level(&assets, 1, Difficulty::Normal);
        sim_door.state.mode = GameMode::PlayingLevel;
        sim_door.state.invuln_timer = 0x6e;
        let pit_y2 = sim_door.state.scroll_max_y + 0xe00;
        sim_door.state.objs[0].state = 0x11a2;
        sim_door.state.objs[0].y = pit_y2;
        sim_door.state.objs[0].recompute_bounds(&assets);
        sim_door.step(&assets, InputState::default());
        assert_ne!(
            sim_door.state.objs[0].state, 0,
            "Pit death while invuln_timer > 0 must not overwrite Keen state with 0"
        );
    }

    #[test]
    fn mine_and_dart_gun_spawns_match_info_values() {
        let assets = load_assets();

        // Find a retail map containing dart guns (53..=56 / 79..=86) and one containing mines (69..=72)
        let dart_map = (0..assets.maps.map_count())
            .find(|&i| {
                assets
                    .maps
                    .get_map(i)
                    .unwrap()
                    .info_plane
                    .iter()
                    .any(|&v| (53..=56).contains(&v) || (79..=86).contains(&v))
            })
            .expect("Retail maps should contain dart gun info tiles");
        let mine_map = (0..assets.maps.map_count())
            .find(|&i| {
                assets
                    .maps
                    .get_map(i)
                    .unwrap()
                    .info_plane
                    .iter()
                    .any(|&v| (69..=72).contains(&v))
            })
            .expect("Retail maps should contain mine info tiles");

        let mut sim = KeenSim::new(&assets);
        sim.warp_to_level(&assets, dart_map, Difficulty::Hard);
        let expected_darts = assets
            .maps
            .get_map(dart_map)
            .unwrap()
            .info_plane
            .iter()
            .filter(|&&v| (53..=56).contains(&v) || (79..=86).contains(&v))
            .count();
        let actual_darts = sim
            .state
            .objs
            .iter()
            .filter(|o| o.used && o.obclass == crate::obj::CLASS_INERT && o.state == 0x3962)
            .count();
        assert_eq!(
            actual_darts, expected_darts,
            "Map {dart_map}: info tiles 53..=56/79..=86 must spawn dart guns (0x3962)"
        );

        sim.warp_to_level(&assets, mine_map, Difficulty::Hard);
        let expected_mines = assets
            .maps
            .get_map(mine_map)
            .unwrap()
            .info_plane
            .iter()
            .filter(|&&v| (69..=72).contains(&v))
            .count();
        let actual_mines = sim
            .state
            .objs
            .iter()
            .filter(|o| o.used && o.obclass == crate::obj::CLASS_MINE && o.state == 0x3890)
            .count();
        assert_eq!(
            actual_mines, expected_mines,
            "Map {mine_map}: info tiles 69..=72 must spawn underwater mines (0x3890)"
        );
    }

    #[test]
    fn skypest_short_circuits_rng_draws() {
        let assets = load_assets();
        let mut sim = KeenSim::new(&assets);
        sim.warp_to_level(&assets, 1, Difficulty::Normal);
        sim.state.mode = GameMode::PlayingLevel;

        let sky_idx = crate::obj::get_new_obj(&mut sim.state).unwrap();
        sim.state.objs[sky_idx].obclass = crate::obj::CLASS_SKYPEST;
        sim.state.objs[sky_idx].xdir = 1;
        sim.state.tics = 1;
        sim.state.lasttimecount = 0;

        // Find a starting rnd_index whose next 2 draws are >= 2 (so neither flip triggers)
        let safe_idx = (0u8..=255)
            .find(|&i| {
                let mut r = i;
                let d0 = crate::rng::next_rnd(&assets, &mut r);
                let d1 = crate::rng::next_rnd(&assets, &mut r);
                d0 >= 2 && d1 >= 2
            })
            .expect("RNG table must have two consecutive values >= 2");

        // Find a starting rnd_index where draw 0 >= 1 and draw 1 == 0 (< tics=1)
        let flip_idx = (0u8..=255)
            .find(|&i| {
                let mut r = i;
                let d0 = crate::rng::next_rnd(&assets, &mut r);
                let d1 = crate::rng::next_rnd(&assets, &mut r);
                d0 >= 1 && d1 < 1
            })
            .expect("RNG table must have a 0 preceded by a non-zero value");

        let mut sounds = Vec::new();

        // 1. ydir == 1: skips ydir==-1 branch, draws 2 values total
        sim.state.objs[sky_idx].ydir = 1;
        sim.state.rnd_index = safe_idx;
        {
            let mut ctx = SimCtx {
                assets: &assets,
                sounds: &mut sounds,
                cheats: sim.cheats,
                assist: sim.assist,
                display: sim.display,
            };
            crate::actors_mod10::t_skypest_fly(&mut ctx, &mut sim.state, sky_idx);
        }
        assert_eq!(sim.state.rnd_index, safe_idx.wrapping_add(2));

        // 2. ydir == -1 and 2nd draw >= tics: stays -1, skips ydir==1 branch, draws 2 values total
        sim.state.objs[sky_idx].ydir = -1;
        sim.state.rnd_index = safe_idx;
        {
            let mut ctx = SimCtx {
                assets: &assets,
                sounds: &mut sounds,
                cheats: sim.cheats,
                assist: sim.assist,
                display: sim.display,
            };
            crate::actors_mod10::t_skypest_fly(&mut ctx, &mut sim.state, sky_idx);
        }
        assert_eq!(sim.state.objs[sky_idx].ydir, -1);
        assert_eq!(sim.state.rnd_index, safe_idx.wrapping_add(2));

        // 3. ydir == -1 and 2nd draw < tics: flips ydir to 1, enters ydir==1 branch, draws 3 values total
        sim.state.objs[sky_idx].ydir = -1;
        sim.state.rnd_index = flip_idx;
        {
            let mut ctx = SimCtx {
                assets: &assets,
                sounds: &mut sounds,
                cheats: sim.cheats,
                assist: sim.assist,
                display: sim.display,
            };
            crate::actors_mod10::t_skypest_fly(&mut ctx, &mut sim.state, sky_idx);
        }
        assert_eq!(sim.state.rnd_index, flip_idx.wrapping_add(3));
    }

    #[test]
    fn mad_mushroom_uses_weak_gravity_plus_3() {
        let assets = load_assets();
        let mut sim = KeenSim::new(&assets);
        sim.warp_to_level(&assets, 1, Difficulty::Normal);
        let m_idx = crate::obj::get_new_obj(&mut sim.state).unwrap();
        sim.state.objs[m_idx].obclass = crate::obj::CLASS_MAD_MUSHROOM;
        sim.state.objs[m_idx].yspeed = 0;
        sim.state.lasttimecount = 0;
        sim.state.tics = 2; // 1 odd tic (tic 1)

        let mut sounds = Vec::new();
        let mut ctx = SimCtx {
            assets: &assets,
            sounds: &mut sounds,
            cheats: sim.cheats,
            assist: sim.assist,
            display: sim.display,
        };
        crate::actors_mod10::t_mushroom(&mut ctx, &mut sim.state, m_idx);
        assert_eq!(
            sim.state.objs[m_idx].yspeed, 3,
            "Mad Mushroom must use do_weak_gravity (+3 per odd tic), not +4"
        );
    }

    #[test]
    fn stunner_shot_pole_holes_check_walls_and_snap_x() {
        let assets = load_assets();
        let north_hole_tile = assets
            .maps
            .tile_info
            .north_wall
            .iter()
            .position(|&w| w == 0x11)
            .expect("TileInfo north_wall must contain a 0x11 pole-hole tile")
            as u16;
        let south_hole_tile = assets
            .maps
            .tile_info
            .south_wall
            .iter()
            .position(|&w| w == 0x11)
            .expect("TileInfo south_wall must contain a 0x11 pole-hole tile")
            as u16;

        let mut sim = KeenSim::new(&assets);
        sim.warp_to_level(&assets, 1, Difficulty::Normal);
        sim.state.tics = 1;
        let mw = sim.state.map_width as usize;

        // North wall == 0x11 at (tr=11, tt-1=9) when hitnorth == 1 snaps x up and advances y
        let s_idx = crate::obj::get_new_obj(&mut sim.state).unwrap();
        sim.state.fg_plane[9 * mw + 11] = north_hole_tile;
        {
            let ob = &mut sim.state.objs[s_idx];
            ob.obclass = crate::obj::CLASS_KEEN_SHOT;
            ob.state = 0x1544; // s_keen_shot
            ob.ydir = 1;
            ob.x = 0x0A40;
            ob.y = 0x0A20;
            ob.top = 0x0A20;
            ob.bottom = 0x0AA0;
            ob.tileleft = 10;
            ob.tileright = 11;
            ob.tiletop = 10;
            ob.tilebottom = 10;
            ob.hitnorth = 1;
            ob.hitsouth = 0;
        }
        let expected_y_after = {
            let speed = assets
                .exe
                .state(sim.state.objs[s_idx].state)
                .map(|s| s.ymove as i32)
                .unwrap_or(64);
            0x0A20 + speed
        };

        let mut sounds = Vec::new();
        {
            let mut ctx = SimCtx {
                assets: &assets,
                sounds: &mut sounds,
                cheats: sim.cheats,
                assist: sim.assist,
                display: sim.display,
            };
            crate::worldmap::r_stunner_shot(&mut ctx, &mut sim.state, s_idx);
        }
        assert_eq!(sim.state.objs[s_idx].hitnorth, 0x11);
        assert_eq!(sim.state.objs[s_idx].x, 0x0B00, "x must snap up on hitnorth==1 pole hole");
        assert_eq!(sim.state.objs[s_idx].y, expected_y_after, "y must not snap on pole hole");

        // hitnorth == 0x11 with tl != tr masks x low byte
        sim.state.objs[s_idx].x = 0x0B48;
        {
            let mut ctx = SimCtx {
                assets: &assets,
                sounds: &mut sounds,
                cheats: sim.cheats,
                assist: sim.assist,
                display: sim.display,
            };
            crate::worldmap::r_stunner_shot(&mut ctx, &mut sim.state, s_idx);
        }
        assert_eq!(sim.state.objs[s_idx].x, 0x0B00);

        // South wall == 0x11 at (tr=11, tb+1=11) when hitsouth == 1 snaps x up
        sim.state.fg_plane[11 * mw + 11] = south_hole_tile;
        {
            let ob = &mut sim.state.objs[s_idx];
            ob.state = 0x1544;
            ob.x = 0x0A30;
            ob.y = 0x0A20;
            ob.top = 0x0A20;
            ob.bottom = 0x0AA0;
            ob.tiletop = 10;
            ob.tilebottom = 10;
            ob.hitnorth = 0;
            ob.hitsouth = 1;
        }
        {
            let mut ctx = SimCtx {
                assets: &assets,
                sounds: &mut sounds,
                cheats: sim.cheats,
                assist: sim.assist,
                display: sim.display,
            };
            crate::worldmap::r_stunner_shot(&mut ctx, &mut sim.state, s_idx);
        }
        assert_eq!(sim.state.objs[s_idx].hitsouth, 0x11);
        assert_eq!(sim.state.objs[s_idx].x, 0x0B00, "x must snap up on hitsouth==1 pole hole");
    }

    #[test]
    fn stun_stars_offset_x_and_y_on_correct_axes() {
        let assets = load_assets();
        let mut sim = KeenSim::new(&assets);
        sim.warp_to_level(&assets, 1, Difficulty::Normal);
        let idx = crate::obj::get_new_obj(&mut sim.state).unwrap();
        sim.state.objs[idx].x = 0x1000;
        sim.state.objs[idx].y = 0x2000;
        sim.state.objs[idx].state = 0;
        sim.state.tics = 1;

        for (temp4, expected_dx, expected_dy) in [
            (19, 0, -64),
            (8, 0x80, -128),
            (12, 0x40, -350),
            (16, -64, -128),
            (26, 0x80, 0),
        ] {
            sim.state.objs[idx].temp4 = temp4;
            sim.state.objs[idx].extra_sprite = None;
            crate::physics::r_stunned(&assets, &mut sim.state, idx);
            let es = sim.state.objs[idx]
                .extra_sprite
                .expect("r_stunned must attach extra_sprite stars");
            assert_eq!(
                (es.x - 0x1000, es.y - 0x2000),
                (expected_dx, expected_dy),
                "Wrong stun-star offset for temp4={temp4}"
            );
        }
    }

    #[test]
    fn story_crawl_music_speed_duration_and_font2_remapping() {
        let assets = load_assets();
        let mut sim = KeenSim::new(&assets);
        let mut sounds = Vec::new();
        {
            let mut ctx = SimCtx {
                assets: &assets,
                sounds: &mut sounds,
                cheats: sim.cheats,
                assist: sim.assist,
                display: sim.display,
            };
            crate::attract::start_star_wars_crawl(&mut ctx, &mut sim.state, 2);
        }
        assert!(
            sounds.contains(&SoundEvent::SetMusic(Some(2))),
            "Story crawl must start level 0x0c song (song 2), got {sounds:?}"
        );
        let expected_h = 1
            + assets.strings.intro_story.lines().count() as i32
                * assets.ega.fonts.get(2).map(|f| f.height as i32).unwrap_or(16);
        let expected_max_rows = (expected_h + 0x190 + 1) * 4;
        match sim.state.mode {
            GameMode::StarWarsCrawl { max_rows, .. } => {
                assert_eq!(max_rows, expected_max_rows);
                assert!(max_rows > 3000, "Duration must be 4x tics (~3500+ tics), got {max_rows}");
            }
            _ => panic!("Expected StarWarsCrawl mode"),
        }

        // Exact RemapStringToTiles mapping
        for (ch, code) in [
            (b'A', 0x20u8),
            (b'Z', 0x39),
            (b'a', 0x3a),
            (b'z', 0x53),
            (b'.', 0x54),
            (b',', 0x55),
            (b'-', 0x56),
            (b'"', 0x57),
            (b' ', 0x58),
            (b'!', 0x59),
            (b'\'', 0x5a),
        ] {
            assert_eq!(crate::renderer::remap_story_char(ch), code, "char {ch:?}");
        }

        // Advance well into scroll and ensure story trapezoid renders
        for _ in 0..400 {
            sim.step(&assets, InputState::default());
        }
        let mut fb = Vec::new();
        let (_, _) = render_frame(&sim, &assets, &mut fb);
        assert!(fb.chunks_exact(4).any(|p| p[0] > 0 || p[1] > 0 || p[2] > 0));

        // EndText uses level 7 song (song 3)
        sounds.clear();
        {
            let mut ctx = SimCtx {
                assets: &assets,
                sounds: &mut sounds,
                cheats: sim.cheats,
                assist: sim.assist,
                display: sim.display,
            };
            crate::attract::start_help_viewer(&mut ctx, &mut sim.state, Some(0), true, true, None, false);
        }
        assert!(
            sounds.contains(&SoundEvent::SetMusic(Some(3))),
            "EndText must start level 7 song (song 3), got {sounds:?}"
        );
    }

    #[test]
    fn terminator_intro_pan_scaleup_and_dissolve_match_c() {
        let assets = load_assets();
        let mut sim = KeenSim::new(&assets);
        let keen_w = assets.ega.terminator_keen.as_ref().unwrap().width as i32;
        match &sim.state.mode {
            GameMode::TerminatorIntro {
                phase:
                    TerminatorPhase::Pan {
                        acc,
                        lim,
                        credit_y,
                        credit_step,
                        ..
                    },
                ..
            } => {
                assert_eq!(*acc, 0);
                assert_eq!(*lim, keen_w + 200);
                assert_eq!(*credit_y, 0xf0);
                assert_eq!(*credit_step, -1);
            }
            _ => panic!("Expected initial TerminatorIntro::Pan"),
        }

        // Step until credit pauses at 0x64
        for _ in 0..80 {
            sim.step(&assets, InputState::default());
        }
        if let GameMode::TerminatorIntro {
            phase: TerminatorPhase::Pan { credit_y, credit_step, .. },
            ..
        } = &sim.state.mode
        {
            assert_eq!(*credit_y, 0x64);
            assert_eq!(*credit_step, 1);
        } else {
            panic!("Expected Pan with paused credit at y=0x64");
        }

        // Step across Pan end -> ScaleUp -> Dissolve -> DemoPlayback(0)
        let mut saw_scaleup = false;
        let mut saw_dissolve = false;
        let mut scaleup_steps = 0;
        let mut dissolve_tics = 0;
        for _ in 0..4000 {
            sim.step(&assets, InputState::default());
            match &sim.state.mode {
                GameMode::TerminatorIntro {
                    phase: TerminatorPhase::ScaleUp { .. },
                    ..
                } => {
                    saw_scaleup = true;
                    scaleup_steps += 1;
                }
                GameMode::TerminatorIntro {
                    phase: TerminatorPhase::Dissolve { .. },
                    ..
                } => {
                    saw_dissolve = true;
                    dissolve_tics += 1;
                }
                GameMode::DemoPlayback { demo_idx: 0, .. } => break,
                _ => {}
            }
        }
        assert!(saw_scaleup && saw_dissolve);
        assert_eq!(scaleup_steps, 30);
        assert_eq!(dissolve_tics, 0x168 + 0x1a4);
        assert!(matches!(sim.state.mode, GameMode::DemoPlayback { demo_idx: 0, .. }));
    }

    #[test]
    fn control_panel_full_menu_new_game_save_load_options_and_paddle_war() {
        let assets = load_assets();
        let mut sim = KeenSim::new(&assets);

        // Any key during TerminatorIntro::Pan opens static TitleScreen; second key opens ControlPanel
        sim.step(
            &assets,
            InputState {
                any_key: true,
                ..Default::default()
            },
        );
        assert!(matches!(
            sim.state.mode,
            GameMode::TitleScreen {
                wait_for_key: true,
                ..
            }
        ));
        sim.step(&assets, InputState::default());
        sim.step(
            &assets,
            InputState {
                any_key: true,
                ..Default::default()
            },
        );
        assert!(matches!(
            sim.state.mode,
            GameMode::ControlPanel { ingame: false, .. }
        ));

        // Main cursor=0 is NEW GAME -> Enter opens NewGame (cursor=1 Normal) -> Down -> Hard -> Enter starts Hard
        sim.step(&assets, InputState { enter: true, ..Default::default() });
        sim.step(&assets, InputState::default());
        sim.step(&assets, InputState { down: true, ..Default::default() });
        sim.step(&assets, InputState::default());
        sim.step(&assets, InputState { enter: true, ..Default::default() });
        assert!(matches!(sim.state.mode, GameMode::WorldMap));
        assert_eq!(sim.state.difficulty, Difficulty::Hard);

        // Escape in game opens ControlPanel(ingame=true)
        sim.step(&assets, InputState { escape: true, ..Default::default() });
        sim.step(&assets, InputState::default());
        assert!(matches!(
            sim.state.mode,
            GameMode::ControlPanel { ingame: true, .. }
        ));

        // Navigate up from cursor 4 (RETURN TO GAME) -> 3 (CONFIGURE) -> Enter -> cursor 2 (OPTIONS) -> Score Box toggle
        sim.step(&assets, InputState { up: true, ..Default::default() });
        sim.step(&assets, InputState::default());
        sim.step(&assets, InputState { enter: true, ..Default::default() });
        sim.step(&assets, InputState::default());
        sim.step(&assets, InputState { down: true, ..Default::default() });
        sim.step(&assets, InputState::default());
        sim.step(&assets, InputState { down: true, ..Default::default() });
        sim.step(&assets, InputState::default());
        sim.step(&assets, InputState { enter: true, ..Default::default() }); // enter Options
        sim.step(&assets, InputState::default());
        assert!(sim.display.show_scorebox);
        sim.step(&assets, InputState { enter: true, ..Default::default() }); // toggle Score Box off
        assert!(!sim.display.show_scorebox);
        sim.step(&assets, InputState::default());
        sim.step(&assets, InputState { any_key: true, ..Default::default() }); // dismiss Info
        sim.step(&assets, InputState::default());

        // Esc twice back to Main (Options -> Configure -> Main)
        sim.step(&assets, InputState { escape: true, ..Default::default() });
        sim.step(&assets, InputState::default());
        sim.step(&assets, InputState { escape: true, ..Default::default() });
        sim.step(&assets, InputState::default());

        // Move to SAVE GAME (index 2): currently at 3, press Up -> Enter -> slot 0 -> type "A" + Enter -> save!
        sim.step(&assets, InputState { up: true, ..Default::default() });
        sim.step(&assets, InputState::default());
        sim.step(&assets, InputState { enter: true, ..Default::default() });
        sim.step(&assets, InputState::default());
        sim.step(&assets, InputState { enter: true, ..Default::default() });
        sim.step(&assets, InputState::default());
        sim.step(&assets, InputState { typed_char: Some('A'), ..Default::default() });
        sim.step(&assets, InputState { enter: true, ..Default::default() });
        sim.step(&assets, InputState::default());
        assert_eq!(
            sim.save_slots[0].as_ref().map(|(n, _)| n.as_str()),
            Some("A")
        );
        assert!(matches!(
            sim.state.mode,
            GameMode::ControlPanel {
                dialog: None,
                editing_slot: None,
                ..
            }
        ));
        sim.step(&assets, InputState { escape: true, ..Default::default() }); // back to Main (index 2)
        sim.step(&assets, InputState::default());

        // Navigate down to PADDLE WAR (index 6) -> launch -> Esc restores ControlPanel!
        for _ in 0..4 {
            sim.step(&assets, InputState { down: true, ..Default::default() });
            sim.step(&assets, InputState::default());
        }
        sim.step(&assets, InputState { enter: true, ..Default::default() });
        assert!(matches!(
            sim.state.mode,
            GameMode::PaddleWar {
                return_to_panel: true,
                ..
            }
        ));
        sim.step(&assets, InputState::default());
        sim.step(&assets, InputState { escape: true, ..Default::default() });
        assert!(matches!(
            sim.state.mode,
            GameMode::ControlPanel { ingame: true, .. }
        ));
    }

    #[test]
    fn high_scores_demo4_alignment_and_tile_0x47() {
        let assets = load_assets();
        assert!(assets.ega.tile8.get(0x47).is_some(), "tile8[0x47] must exist");
        let mut sim = KeenSim::new(&assets);
        sim.open_high_scores(&assets);
        assert_eq!(sim.state.origin_x, 512);
        assert_eq!(sim.state.origin_y, 512);

        for _ in 0..10 {
            sim.step(&assets, InputState::default());
        }
        assert_eq!(sim.state.origin_x, 512);
        assert_eq!(sim.state.origin_y, 512);
        match sim.state.mode {
            GameMode::HighScores { demo_offset, .. } => {
                assert!(demo_offset > 0, "HighScores must step Demo 4");
            }
            _ => panic!("Expected HighScores"),
        }
    }

    #[test]
    fn help_viewer_and_endtext_match_mod05() {
        let assets = load_assets();
        let mut sim = KeenSim::new(&assets);
        sim.open_help_viewer(&assets, None);
        assert!(
            !sim.sound_queue
                .iter()
                .any(|e| matches!(e, SoundEvent::PlaySfx(_))),
            "HelpViewer must not play menu SFX"
        );
        sim.sound_queue.clear();

        // Down clamps at 3 without wrap
        for _ in 0..6 {
            sim.step(&assets, InputState { down: true, ..Default::default() });
            sim.step(&assets, InputState::default());
        }
        assert!(matches!(
            sim.state.mode,
            GameMode::HelpViewer { menu_cursor: 3, .. }
        ));
        assert!(sim.sound_queue.is_empty());

        // Enter article 3 -> Enter must NOT turn page; page_down turns page and resets anim_tick
        sim.step(&assets, InputState { start_confirm: true, ..Default::default() });
        sim.step(&assets, InputState::default());
        sim.step(&assets, InputState { start_confirm: true, ..Default::default() });
        sim.step(&assets, InputState::default());
        assert!(matches!(
            sim.state.mode,
            GameMode::HelpViewer {
                article: Some(3),
                page_idx: 0,
                ..
            }
        ));
        sim.step(&assets, InputState { page_down: true, ..Default::default() });
        assert!(matches!(
            sim.state.mode,
            GameMode::HelpViewer {
                article: Some(3),
                page_idx: 1,
                anim_tick: 0,
                ..
            }
        ));
        assert!(sim.sound_queue.is_empty(), "Help page turn must be silent");

        // Help page layout parses ^C color without XOR-4 flip and without line breaks
        let raw = b"^P\n^CFHello ^C0World\n^E";
        let pages = crate::attract::parse_help_pages(raw);
        assert_eq!(pages.len(), 1);
    }

    #[test]
    fn dialog_portraits_use_exact_chunks_and_sides() {
        use crate::renderer::{dialog_portrait_spec, PortraitSide};
        assert_eq!(
            dialog_portrait_spec(DialogSpeaker::CouncilElder),
            (0x6E, PortraitSide::Left, None)
        );
        assert_eq!(
            dialog_portrait_spec(DialogSpeaker::PrincessLindsey),
            (0x72, PortraitSide::Left, None)
        );
        assert_eq!(
            dialog_portrait_spec(DialogSpeaker::KeenNormal),
            (0x6F, PortraitSide::Right, None)
        );
        assert_eq!(
            dialog_portrait_spec(DialogSpeaker::KeenThumbsUp),
            (0x70, PortraitSide::Right, None)
        );
        assert_eq!(
            dialog_portrait_spec(DialogSpeaker::KeenShocked),
            (0x6F, PortraitSide::Right, Some(0x71))
        );

        let assets = load_assets();
        let mut sim = KeenSim::new(&assets);
        sim.warp_to_level(&assets, 1, Difficulty::Normal);
        let mut fb = Vec::new();
        for sp in [
            DialogSpeaker::CouncilElder,
            DialogSpeaker::PrincessLindsey,
            DialogSpeaker::KeenNormal,
            DialogSpeaker::KeenThumbsUp,
            DialogSpeaker::KeenShocked,
        ] {
            sim.state.mode = GameMode::NpcDialog {
                pages: vec![DialogPage {
                    speaker: sp,
                    header: Some("Header".into()),
                    body: "Line 1\nLine 2".into(),
                    extra_pic: None,
                    wait_tics: 0,
                }],
                page_idx: 0,
                lock_ticks: 0,
                outcome: DialogOutcome::ResumeLevel,
                music: None,
            };
            let (w, h) = render_frame(&sim, &assets, &mut fb);
            assert_eq!(fb.len(), w * h * 4);
        }
    }

    #[test]
    fn corner_snap_still_runs_while_riding_platform() {
        let assets = load_assets();
        let mut sim = KeenSim::new(&assets);
        sim.warp_to_level(&assets, 1, Difficulty::Normal);
        let mw = sim.state.map_width as usize;
        for ty in 9..15 {
            for tx in 9..15 {
                sim.state.fg_plane[ty * mw + tx] = 0;
            }
        }
        let floor_tile = (0..assets.maps.tile_info.north_wall.len())
            .find(|&t| {
                assets.maps.tile_info.north_wall[t] == 1
                    && assets.maps.tile_info.south_wall[t] == 0
                    && assets.maps.tile_info.east_wall[t] == 0
                    && assets.maps.tile_info.west_wall[t] == 0
            })
            .expect("Must find flat floor tile") as u16;
        sim.state.fg_plane[12 * mw + 11] = floor_tile;

        let shape = sim.state.objs[0].shapenum;
        let meta = assets
            .ega
            .sprite_by_chunk(shape as usize)
            .expect("Keen sprite metadata must exist")
            .meta;
        let start_x = (11 << 8) - meta.xh as i32 + 16;
        let start_y = (12 << 8) - meta.yh as i32 - 1;
        {
            let ob = &mut sim.state.objs[0];
            ob.xdir = 1;
            ob.clipping = 1;
            ob.x = start_x;
            ob.y = start_y;
            ob.recompute_bounds(&assets);
            assert_eq!(ob.tilemidx, 10);
            assert_eq!(ob.tileright, 11);
            assert_eq!(ob.tilebottom, 11);
        }
        sim.state.riding_obj = Some(2);

        sim.state.clip_xmove = 0;
        sim.state.clip_ymove = 0x20;
        crate::physics::clip_to_walls(&assets, &mut sim.state, 0);
        let ob = &sim.state.objs[0];
        assert_eq!(ob.hitnorth, 1, "Corner snap must still run while riding_obj is set");
        assert!(ob.x > start_x, "Corner snap must pull Keen horizontally onto corner");
        assert_eq!(ob.bottom, (12 << 8) - 1);
    }

    #[test]
    fn clip_to_sprite_top_uses_stale_clip_xmove() {
        let assets = load_assets();
        let mut sim = KeenSim::new(&assets);
        sim.warp_to_level(&assets, 1, Difficulty::Normal);
        let mw = sim.state.map_width as usize;
        for ty in 8..16 {
            for tx in 8..16 {
                sim.state.fg_plane[ty * mw + tx] = 0;
            }
        }
        let pidx = crate::obj::get_new_obj(&mut sim.state).unwrap();
        {
            let ob = &mut sim.state.objs[0];
            ob.x = 12 << 8;
            ob.y = 12 << 8;
            ob.ymove = 16;
            ob.clipping = 1;
            ob.recompute_bounds(&assets);
        }
        let keen_bottom = sim.state.objs[0].bottom;
        let keen_x = sim.state.objs[0].x;
        {
            let plat = &mut sim.state.objs[pidx];
            plat.x = 12 << 8;
            plat.y = 12 << 8;
            plat.top = keen_bottom - 4;
            plat.left = (12 << 8) - 0x100;
            plat.right = (12 << 8) + 0x400;
            plat.ymove = 0;
        }
        sim.state.clip_xmove = 32;
        crate::physics::clip_to_sprite_top(&assets, &mut sim.state, 0, pidx);
        assert_eq!(sim.state.objs[0].x, keen_x + 32, "clip_to_sprite_top must reuse stale global g_c9a5");
        assert_eq!(sim.state.objs[0].hitnorth, 0x19);
        assert_eq!(sim.state.riding_obj, Some(pidx));
    }

    #[test]
    fn clip_horiz_walls_clears_stale_hiteast_hitwest_via_noclamp() {
        let assets = load_assets();
        let mut sim = KeenSim::new(&assets);
        sim.warp_to_level(&assets, 1, Difficulty::Normal);
        let mw = sim.state.map_width as usize;
        for ty in 10..15 {
            for tx in 10..15 {
                sim.state.fg_plane[ty * mw + tx] = 0;
            }
        }
        {
            let ob = &mut sim.state.objs[0];
            ob.x = 12 << 8;
            ob.y = 12 << 8;
            ob.clipping = 1;
            ob.recompute_bounds(&assets);
            ob.hiteast = 1;
            ob.hitwest = 1;
        }
        sim.state.clip_xmove = 0;
        sim.state.clip_ymove = 0;
        crate::physics::clip_to_walls_noclamp(&assets, &mut sim.state, 0);
        assert_eq!(sim.state.objs[0].hiteast, 0);
        assert_eq!(sim.state.objs[0].hitwest, 0);
    }

    #[test]
    fn horiz_wall_push_leaves_midx_stale() {
        let assets = load_assets();
        let mut sim = KeenSim::new(&assets);
        sim.warp_to_level(&assets, 1, Difficulty::Normal);
        let mw = sim.state.map_width as usize;
        for ty in 9..15 {
            for tx in 9..15 {
                sim.state.fg_plane[ty * mw + tx] = 0;
            }
        }
        let wall_tile = (0..assets.maps.tile_info.west_wall.len())
            .find(|&t| assets.maps.tile_info.west_wall[t] == 1 && assets.maps.tile_info.north_wall[t] == 0)
            .or_else(|| assets.maps.tile_info.west_wall.iter().position(|&w| w == 1))
            .expect("Must find west_wall tile") as u16;
        for ty in 10..14 {
            sim.state.fg_plane[ty * mw + 12] = wall_tile;
        }

        let shape = sim.state.objs[0].shapenum;
        let meta = assets
            .ega
            .sprite_by_chunk(shape as usize)
            .expect("Keen sprite metadata must exist")
            .meta;
        {
            let ob = &mut sim.state.objs[0];
            ob.state = 0;
            ob.clipping = 1;
            ob.x = (12 << 8) - meta.xh as i32 - 8;
            ob.y = 11 << 8;
            ob.recompute_bounds(&assets);
        }
        sim.state.clip_xmove = 24;
        sim.state.clip_ymove = 0;
        crate::physics::clip_to_walls(&assets, &mut sim.state, 0);
        let ob = &sim.state.objs[0];
        assert_eq!(ob.hitwest, 1);
        assert_eq!(ob.right, (12 << 8) - 1);
        let fresh_midx = ob.left + ((ob.right - ob.left) >> 1);
        assert_ne!(ob.midx, fresh_midx, "midx must remain stale after horizontal wall push");
    }

    #[test]
    fn full_clip_to_walls_preserves_fixed_box_tile_bounds() {
        let assets = load_assets();
        let mut sim = KeenSim::new(&assets);
        sim.warp_to_level(&assets, 1, Difficulty::Normal);
        let mw = sim.state.map_width as usize;
        for ty in 10..20 {
            for tx in 10..20 {
                sim.state.fg_plane[ty * mw + tx] = 0;
            }
        }
        let didx = crate::obj::get_new_obj(&mut sim.state).unwrap();
        let st = assets.exe.state(0x35c0).expect("Dopefish swim state must exist");
        let shape = if st.right_shape > 0 { st.right_shape } else { sim.state.objs[0].shapenum };
        {
            let ob = &mut sim.state.objs[didx];
            ob.obclass = crate::obj::CLASS_DOPEFISH;
            ob.clipping = 2;
            ob.shapenum = shape;
            ob.x = 12 << 8;
            ob.y = 12 << 8;
            ob.recompute_bounds(&assets);
        }
        sim.state.clip_xmove = 16;
        sim.state.clip_ymove = 0;
        crate::physics::full_clip_to_walls(&assets, &mut sim.state, didx);
        let ob = &sim.state.objs[didx];
        let meta = assets.ega.sprite_by_chunk(shape as usize).unwrap().meta;
        assert_eq!(ob.left, ob.x + meta.xl as i32);
        assert_eq!(ob.right, ob.x + meta.xh as i32);
        assert_eq!(ob.top, ob.y + meta.yl as i32);
        assert_eq!(ob.bottom, ob.y + meta.yh as i32);
        assert_eq!(ob.tileleft, ob.x >> 8);
        assert_eq!(ob.tileright, (ob.x + 0x580) >> 8);
        assert_eq!(ob.tiletop, ob.y >> 8);
        assert_eq!(ob.tilebottom, (ob.y + 0x400) >> 8);
    }

    #[test]
    fn check_position_mutates_object_shape_and_bounds_even_on_failure() {
        let assets = load_assets();
        let mut sim = KeenSim::new(&assets);
        sim.warp_to_level(&assets, 1, Difficulty::Normal);
        let mw = sim.state.map_width as usize;
        let solid_tile = assets
            .maps
            .tile_info
            .north_wall
            .iter()
            .position(|&w| w == 1)
            .expect("Solid tile must exist") as u16;
        for ty in 11..15 {
            for tx in 11..15 {
                sim.state.fg_plane[ty * mw + tx] = solid_tile;
            }
        }
        let bidx = crate::obj::get_new_obj(&mut sim.state).unwrap();
        {
            let ob = &mut sim.state.objs[bidx];
            ob.x = 12 << 8;
            ob.y = 12 << 8;
            ob.xdir = 1;
            ob.shapenum = 0;
            ob.recompute_bounds(&assets);
        }
        let expected_shape = assets.exe.state(0x224C).unwrap().right_shape;
        let ok = crate::physics::check_position(&assets, &mut sim.state, bidx, 0x224C);
        assert!(!ok);
        assert_eq!(sim.state.objs[bidx].shapenum, expected_shape);
        let meta = assets.ega.sprite_by_chunk(expected_shape as usize).unwrap().meta;
        assert_eq!(sim.state.objs[bidx].right, (12 << 8) + meta.xh as i32);
    }

    #[test]
    fn foot_contact_0x1162b_is_noop_while_dying_or_on_pole() {
        let assets = load_assets();
        let mut sim = KeenSim::new(&assets);
        sim.warp_to_level(&assets, 1, Difficulty::Normal);
        let fidx = crate::obj::get_new_obj(&mut sim.state).unwrap();
        sim.state.objs[fidx].obclass = crate::obj::CLASS_FOOT;
        sim.state.playstate = 0;

        let mut sounds = Vec::new();
        {
            let mut ctx = SimCtx {
                assets: &assets,
                sounds: &mut sounds,
                cheats: sim.cheats,
                assist: sim.assist,
                display: sim.display,
            };
            // Foot contact handler 0x1162B must be a no-op (e.g. Keen on pole/dying)
            crate::state_machine::dispatch_contact(&mut ctx, &mut sim.state, fidx, 0, 0x1162B);
            assert_eq!(sim.state.playstate, 0);

            // Normal c_keen contact against Foot triggers level exit (playstate = 7)
            crate::state_machine::dispatch_contact(&mut ctx, &mut sim.state, 0, fidx, 0x0D219);
            assert_eq!(sim.state.playstate, 7);
        }
    }

    #[test]
    fn default_obj_priority_is_zero_matching_get_new_obj() {
        assert_eq!(crate::obj::Obj::default().priority, 0);
        let assets = load_assets();
        let mut sim = KeenSim::new(&assets);
        sim.warp_to_level(&assets, 1, Difficulty::Normal);
        let idx = crate::obj::get_new_obj(&mut sim.state).unwrap();
        assert_eq!(sim.state.objs[idx].priority, 0);

        let before = sim.state.objs.len();
        crate::actors_mod12::spawn_wetsuit(&assets, &mut sim.state, 10, 10);
        if sim.state.objs.len() > before {
            assert_eq!(sim.state.objs[before].priority, 0);
        }
        let before_dg = sim.state.objs.len();
        crate::actors_mod12::spawn_dart_gun(&assets, &mut sim.state, 12, 12, 0);
        if sim.state.objs.len() > before_dg {
            assert_eq!(sim.state.objs[before_dg].priority, 0);
        }
    }

    #[test]
    fn non_demo_rng_seeds_from_clock_not_constant_one() {
        let mut idx = 99u8;
        crate::rng::init_rnd_t(&mut idx, false, Some(77), 15);
        assert_eq!(idx, 0);

        crate::rng::init_rnd_t(&mut idx, true, Some(77), 15);
        assert_eq!(idx, 77);

        let sys_seed = crate::rng::system_clock_hundredths(5);
        assert!(sys_seed < 100);
    }

    #[test]
    fn opposing_directions_prefer_left_and_up() {
        let assets = load_assets();
        let mut sim = KeenSim::new(&assets);
        sim.warp_to_level(&assets, 1, Difficulty::Normal);
        sim.state.mode = GameMode::PlayingLevel;

        sim.step(
            &assets,
            InputState {
                left: true,
                right: true,
                up: true,
                down: true,
                ..Default::default()
            },
        );
        assert_eq!(sim.state.ctrl.xaxis, -1, "Left must win over right");
        assert_eq!(sim.state.ctrl.yaxis, -1, "Up must win over down");
    }

    #[test]
    fn contact_pass_calls_partner_even_when_object_removed() {
        let assets = load_assets();
        let mut sim = KeenSim::new(&assets);
        sim.warp_to_level(&assets, 1, Difficulty::Normal);
        sim.state.mode = GameMode::PlayingLevel;

        let kill_state = assets
            .exe
            .states
            .values()
            .find(|s| s.contact_addr == 0x0BA82 && s.think_addr == 0 && s.xmove == 0 && s.ymove == 0)
            .or_else(|| assets.exe.states.values().find(|s| s.contact_addr == 0x0BA82))
            .expect("Must find kill-keen contact state")
            .offset;

        let pidx = crate::obj::get_new_obj(&mut sim.state).unwrap();
        let (kx, ky, kshape, kl, kr, kt, kb) = {
            let k = &mut sim.state.objs[0];
            k.state = 0x098c; // c_keen contact
            k.next = Some(pidx);
            (k.x, k.y, k.shapenum, k.left, k.right, k.top, k.bottom)
        };
        {
            let partner = &mut sim.state.objs[pidx];
            partner.obclass = crate::obj::CLASS_PRINCESS_LINDSEY;
            partner.active = crate::obj::ACTIVE_ALWAYS;
            partner.clipping = 0;
            partner.state = kill_state;
            partner.shapenum = kshape;
            partner.temp4 = 0;
            partner.x = kx;
            partner.y = ky;
            partner.left = kl;
            partner.right = kr;
            partner.top = kt;
            partner.bottom = kb;
            partner.tileleft = kl >> 8;
            partner.tileright = kr >> 8;
            partner.tiletop = kt >> 8;
            partner.tilebottom = kb >> 8;
            partner.next = None;
        }
        sim.state.last_obj = Some(pidx);

        sim.step(&assets, InputState::default());
        assert!(!sim.state.objs[pidx].used, "c_keen must remove CLASS_BONUS_ITEM");
        assert!(
            sim.sound_queue.contains(&SoundEvent::PlaySfx(0x17)),
            "Partner contact 0x0BA82 must still fire after removal (sounds={:?})",
            sim.sound_queue
        );
    }

    #[test]
    fn needtoredraw_stays_pending_when_state_has_no_react() {
        let assets = load_assets();
        let mut sim = KeenSim::new(&assets);
        sim.warp_to_level(&assets, 1, Difficulty::Normal);
        sim.state.mode = GameMode::PlayingLevel;

        let no_react_state = assets
            .exe
            .states
            .values()
            .find(|s| s.react_addr == 0 && s.tictime == 0 && s.think_addr == 0)
            .expect("Must find state with no react handler")
            .offset;

        let idx = crate::obj::get_new_obj(&mut sim.state).unwrap();
        {
            let ob = &mut sim.state.objs[idx];
            ob.obclass = crate::obj::CLASS_INERT;
            ob.active = crate::obj::ACTIVE_ALWAYS;
            ob.state = no_react_state;
            ob.x = 0x1000;
            ob.y = 0x1000;
            ob.recompute_bounds(&assets);
            ob.needtoredraw = 1;
        }

        sim.step(&assets, InputState::default());
        assert_eq!(
            sim.state.objs[idx].needtoredraw, 1,
            "needtoredraw must stay pending when react_addr == 0"
        );
    }

    #[test]
    fn vertical_scroll_max_uses_13_tiles_matching_id_rf() {
        let assets = load_assets();
        let mut sim = KeenSim::new(&assets);
        sim.warp_to_level(&assets, 1, Difficulty::Normal);
        let mh = sim.state.map_height as i32;
        assert_eq!(sim.state.scroll_max_y, (mh - 2 - 13) << 8);
    }

    #[test]
    fn end_cheat_increments_council_unconditionally_and_triggers_ending() {
        let assets = load_assets();

        // Already completed level still increments 7 -> 8
        let mut sim = KeenSim::new(&assets);
        sim.warp_to_level(&assets, 1, Difficulty::Normal);
        sim.state.mode = GameMode::PlayingLevel;
        sim.state.completed_levels[1] = true;
        sim.step(&assets, InputState { cheat_end: true, ..Default::default() });
        assert_eq!(sim.state.council_rescued, 8);
        assert!(matches!(
            sim.state.mode,
            GameMode::NpcDialog {
                outcome: DialogOutcome::TriggerEndingSequence,
                ..
            }
        ));

        // World map also increments 7 -> 8
        let mut sim_w = KeenSim::new(&assets);
        sim_w.new_game(&assets, Difficulty::Normal);
        sim_w.step(&assets, InputState { cheat_end: true, ..Default::default() });
        assert_eq!(sim_w.state.council_rescued, 8);
        assert!(matches!(
            sim_w.state.mode,
            GameMode::NpcDialog {
                outcome: DialogOutcome::TriggerEndingSequence,
                ..
            }
        ));
    }

    #[test]
    fn bat_cheat_dialog_items_and_key_guard() {
        let assets = load_assets();
        let mut sim = KeenSim::new(&assets);
        sim.warp_to_level(&assets, 1, Difficulty::Normal);
        sim.state.mode = GameMode::PlayingLevel;

        // Blocked when extra keys held in scan range 0x1F..=0x2C
        sim.step(
            &assets,
            InputState {
                cheat_bat: true,
                cheat_bat_blocked: true,
                ..Default::default()
            },
        );
        assert!(matches!(sim.state.mode, GameMode::PlayingLevel));
        assert_eq!(sim.state.ammo, 5);
        assert_eq!(sim.state.lives, 3);
        sim.step(&assets, InputState::default());

        sim.sound_queue.clear();
        sim.step(
            &assets,
            InputState {
                cheat_bat: true,
                cheat_bat_blocked: false,
                ..Default::default()
            },
        );
        assert_eq!(sim.state.ammo, 99);
        assert_eq!(sim.state.lives, 4);
        assert_eq!(sim.state.gems, [1, 1, 1, 1]);
        assert!(!sim.state.has_wetsuit);
        assert!(
            !sim.sound_queue.contains(&SoundEvent::PlaySfx(crate::sim::SFX_EXTRA_LIFE)),
            "B-A-T cheat must not play extra-life sound"
        );
        match &sim.state.mode {
            GameMode::NpcDialog { pages, outcome, .. } => {
                assert_eq!(pages.len(), 1);
                assert_eq!(pages[0].speaker, DialogSpeaker::None);
                assert!(pages[0].body.contains("99 shots"));
                assert_eq!(*outcome, DialogOutcome::ResumeLevel);
            }
            other => panic!("Expected NpcDialog for B-A-T cheat, got {other:?}"),
        }

        let mut fb = Vec::new();
        let (w, h) = render_frame(&sim, &assets, &mut fb);
        assert_eq!(fb.len(), w * h * 4);

        sim.step(&assets, InputState { any_key: true, ..Default::default() });
        assert!(matches!(sim.state.mode, GameMode::PlayingLevel));
    }

    #[test]
    fn demo_two_button_hold_saved_rewound_and_reset_per_demo() {
        let assets = load_assets();
        let mut sim = KeenSim::new(&assets);
        sim.warp_to_level(&assets, 1, Difficulty::Normal);
        sim.state.mode = GameMode::PlayingLevel;
        sim.state.demo_two_button_hold = 7;

        let json = sim.save_state_json().unwrap();
        let saved_payload: SaveStatePayload = serde_json::from_str(&json).unwrap();
        assert_eq!(saved_payload.state.demo_two_button_hold, 7);

        let mut sim2 = KeenSim::new(&assets);
        sim2.load_state_json(&assets, &json).unwrap();
        assert_eq!(
            sim2.state.demo_two_button_hold, 0,
            "load_state_json resets g_a873 on PlayLoop entry (K4_MOD04.C:1559)"
        );

        sim.push_rewind_snapshot();
        sim.state.demo_two_button_hold = 0;
        assert!(sim.step_rewind(&assets));
        assert_eq!(sim.state.demo_two_button_hold, 7);

        sim.play_demo(&assets, 0);
        assert_eq!(sim.state.demo_two_button_hold, 0);
    }

    #[test]
    fn music_restored_on_rewind_and_load_into_paused_modes() {
        let assets = load_assets();
        let mut sim = KeenSim::new(&assets);
        sim.warp_to_level(&assets, 1, Difficulty::Normal);
        sim.state.mode = GameMode::PlayingLevel;
        sim.push_rewind_snapshot();

        sim.state.mode = GameMode::GameOver { timer: 100 };
        sim.load_state_json(&assets, &sim.save_state_json().unwrap()).unwrap();
        assert_eq!(sim.current_song(), None);

        sim.warp_to_level(&assets, 1, Difficulty::Normal);
        sim.state.mode = GameMode::PlayingLevel;
        sim.push_rewind_snapshot();
        // Transition into GameOver (which clears music to None) without clearing rewind
        sim.state.lives = 0;
        sim.state.playstate = 1;
        sim.step(&assets, InputState::default());
        assert!(matches!(sim.state.mode, GameMode::GameOver { .. }));
        assert_eq!(sim.current_song(), None);
        sim.sound_queue.clear();
        assert!(sim.step_rewind(&assets));
        let expected_song = crate::attract::song_for_map(1);
        assert_eq!(sim.current_song(), expected_song);
        assert!(sim.sound_queue.contains(&SoundEvent::SetMusic(expected_song)));

        for (paused_mode, mode_expected_song) in [
            (
                GameMode::StatusScreen {
                    scroll_y: 0,
                    closing: false,
                    return_to_world: false,
                },
                expected_song,
            ),
            (
                GameMode::NpcDialog {
                    pages: vec![DialogPage {
                        speaker: DialogSpeaker::KeenNormal,
                        header: None,
                        body: "Test".into(),
                        extra_pic: None,
                        wait_tics: 0,
                    }],
                    page_idx: 0,
                    lock_ticks: 0,
                    outcome: DialogOutcome::ResumeLevel,
                    music: None,
                },
                expected_song,
            ),
            (
                GameMode::NpcDialog {
                    pages: vec![DialogPage {
                        speaker: DialogSpeaker::CouncilElder,
                        header: None,
                        body: "Janitor".into(),
                        extra_pic: None,
                        wait_tics: 0,
                    }],
                    page_idx: 0,
                    lock_ticks: 0,
                    outcome: DialogOutcome::ResumeLevel,
                    music: Some(5),
                },
                Some(5),
            ),
            (
                GameMode::RetryMenu {
                    map_idx: 1,
                    selected: 0,
                    blink_tick: 0,
                },
                None,
            ),
            (
                GameMode::ControlPanel {
                    stack: vec![],
                    ingame: true,
                    dirty: false,
                    return_to: crate::types::ControlReturn::PlayingLevel,
                    dialog: None,
                    editing_slot: None,
                    edit_cursor: None,
                    flash_tick: 0,
                    sound_choice: 2,
                    music_choice: 1,
                    two_button_firing: false,
                    fix_jerky: false,
                    svga_compat: false,
                },
                expected_song,
            ),
            (
                GameMode::HelpViewer {
                    article: None,
                    menu_cursor: 0,
                    page_idx: 0,
                    anim_tick: 0,
                    is_endtext: false,
                    return_to_world: false,
                    from_attract: false,
                    return_to_panel: false,
                    attract_cycle_step: 0,
                },
                expected_song,
            ),
        ] {
            sim.warp_to_level(&assets, 1, Difficulty::Normal);
            sim.state.mode = paused_mode;
            let json = sim.save_state_json().unwrap();
            let mut sim_loaded = KeenSim::new(&assets);
            sim_loaded.sound_queue.clear();
            sim_loaded.load_state_json(&assets, &json).unwrap();
            assert_eq!(sim_loaded.current_song(), mode_expected_song);
            assert!(sim_loaded
                .sound_queue
                .contains(&SoundEvent::SetMusic(mode_expected_song)));
        }
    }

    #[test]
    fn assists_default_off_and_coyote_works_when_enabled() {
        let def = AssistSettings::default();
        assert!(!def.coyote_time);
        assert!(!def.jump_buffer);

        let assets = load_assets();
        let mut sim = KeenSim::new(&assets);
        sim.warp_to_level(&assets, 1, Difficulty::Normal);
        sim.state.mode = GameMode::PlayingLevel;

        let mut sounds = Vec::new();
        {
            let mut ctx = SimCtx {
                assets: &assets,
                sounds: &mut sounds,
                cheats: sim.cheats,
                assist: AssistSettings::default(),
                display: sim.display,
            };
            sim.state.objs[0].hitnorth = 0;
            crate::keen::r_keen_walk(&mut ctx, &mut sim.state, 0);
            assert_eq!(sim.state.coyote_timer, 0);
        }

        {
            let mut ctx = SimCtx {
                assets: &assets,
                sounds: &mut sounds,
                cheats: sim.cheats,
                assist: AssistSettings {
                    coyote_time: true,
                    jump_buffer: true,
                },
                display: sim.display,
            };
            sim.state.objs[0].hitnorth = 0;
            crate::keen::r_keen_walk(&mut ctx, &mut sim.state, 0);
            assert_eq!(sim.state.coyote_timer, 5);

            sim.state.ctrl.button0_jump = true;
            sim.state.ctrl.jump_held = false;
            sim.state.clip_xmove = 0;
            sim.state.clip_ymove = 0;
            crate::keen::t_air(&mut ctx, &mut sim.state, 0);
            assert_eq!(sim.state.objs[0].yspeed, -0x28);
            assert!(sounds.contains(&SoundEvent::PlaySfx(2)));
        }
    }

    #[test]
    fn level_exit_plays_sound_0x0d() {
        assert_eq!(crate::sim::SFX_LEVEL_COMPLETE, 0x0D);
        let assets = load_assets();
        for ps in [2i16, 3, 7] {
            let mut sim = KeenSim::new(&assets);
            sim.warp_to_level(&assets, 1, Difficulty::Normal);
            sim.state.mode = GameMode::PlayingLevel;
            sim.state.playstate = ps;
            sim.sound_queue.clear();
            sim.step(&assets, InputState::default());
            assert!(
                sim.sound_queue.contains(&SoundEvent::PlaySfx(0x0D)),
                "playstate {ps} on level 1 must play sound 0x0D (sounds={:?})",
                sim.sound_queue
            );
        }

        // World map playstate=2 (entering level) must NOT play level-complete 0x0D
        let mut sim_w = KeenSim::new(&assets);
        sim_w.new_game(&assets, Difficulty::Normal);
        sim_w.state.hovered_world_level = Some(1);
        sim_w.state.playstate = 2;
        sim_w.sound_queue.clear();
        sim_w.step(&assets, InputState::default());
        assert!(!sim_w.sound_queue.contains(&SoundEvent::PlaySfx(0x0D)));
    }

    #[test]
    fn walk_think_returns_early_on_up_held_latch() {
        let assets = load_assets();
        let mut sim = KeenSim::new(&assets);
        sim.warp_to_level(&assets, 1, Difficulty::Normal);
        sim.state.mode = GameMode::PlayingLevel;

        sim.state.objs[0].state = 0x1094;
        sim.state.switch_used_hold = true;
        sim.state.ctrl.xaxis = 1;
        sim.state.ctrl.yaxis = -1;
        sim.state.ctrl.button0_jump = true;
        sim.state.ctrl.button2_fire = true;
        sim.state.ctrl.jump_held = false;
        sim.state.ctrl.fire_held = false;

        let mut sounds = Vec::new();
        sim.state.clip_xmove = 0;
        sim.state.clip_ymove = 0;
        {
            let mut ctx = SimCtx {
                assets: &assets,
                sounds: &mut sounds,
                cheats: sim.cheats,
                assist: sim.assist,
                display: sim.display,
            };
            crate::keen::t_walk(&mut ctx, &mut sim.state, 0);
        }
        assert_eq!(
            sim.state.objs[0].state, 0x1094,
            "With switch_used_hold latched and yaxis==-1, t_walk must return early without jumping or shooting"
        );
        assert_eq!(sim.state.clip_xmove, 0);
    }

    #[test]
    fn ledge_climb_priority_checks_foreground_bit_above() {
        let assets = load_assets();
        let mut sim = KeenSim::new(&assets);
        sim.warp_to_level(&assets, 1, Difficulty::Normal);
        let mw = sim.state.map_width as usize;

        let no_fg_tile = assets
            .maps
            .tile_info
            .fg_intile
            .iter()
            .position(|&v| (v & 0x80) == 0)
            .expect("Must find non-foreground tile") as u16;
        let fg_tile = assets
            .maps
            .tile_info
            .fg_intile
            .iter()
            .position(|&v| (v & 0x80) != 0)
            .expect("Must find foreground tile") as u16;

        // Case 1: tile above lacks 0x80 -> priority becomes 3
        sim.state.fg_plane[9 * mw + 11] = no_fg_tile;
        {
            let ob = &mut sim.state.objs[0];
            ob.xdir = 1;
            ob.tileright = 11;
            ob.tiletop = 10;
            ob.priority = 1;
        }
        sim.state.ctrl.yaxis = -1;
        crate::keen::t_ledge_hang(&assets, &mut sim.state, 0);
        assert_eq!(sim.state.objs[0].priority, 3);

        // Case 2: tile above has 0x80 -> priority stays 1
        sim.state.fg_plane[9 * mw + 11] = fg_tile;
        sim.state.objs[0].priority = 1;
        crate::keen::t_ledge_hang(&assets, &mut sim.state, 0);
        assert_eq!(sim.state.objs[0].priority, 1);
    }

    #[test]
    fn offscreen_shot_culled_by_unsigned_wraparound_near_top_left() {
        let assets = load_assets();
        let mut sim = KeenSim::new(&assets);
        sim.warp_to_level(&assets, 1, Difficulty::Normal);
        sim.state.mode = GameMode::PlayingLevel;
        sim.state.origin_x = 12 << 8;
        sim.state.origin_y = 8 << 8;

        // Place shot at tile x=1 -> tileleft=1, wrapping_sub(10) = 65527 > 12+20=32
        let sidx = crate::obj::get_new_obj(&mut sim.state).unwrap();
        {
            let ob = &mut sim.state.objs[sidx];
            ob.obclass = crate::obj::CLASS_KEEN_SHOT;
            ob.active = crate::obj::ACTIVE_ALWAYS;
            ob.tileleft = 1;
            ob.tileright = 1;
            ob.tiletop = 10;
            ob.tilebottom = 10;
        }
        let mut sounds = Vec::new();
        {
            let mut ctx = SimCtx {
                assets: &assets,
                sounds: &mut sounds,
                cheats: sim.cheats,
                assist: sim.assist,
                display: sim.display,
            };
            crate::worldmap::t_stunner_shot(&mut ctx, &mut sim.state, sidx);
        }
        assert!(
            !sim.state.objs[sidx].used,
            "Off-screen shot near left map edge must be culled via 16-bit unsigned wraparound"
        );
    }

    #[test]
    fn scuba_bubble_offsets_horizontal_x_when_facing_right() {
        let assets = load_assets();
        let mut sim = KeenSim::new(&assets);
        sim.warp_to_level(&assets, 17, Difficulty::Normal);
        sim.state.mode = GameMode::PlayingLevel;

        let kx = sim.state.objs[0].x;
        let ky = sim.state.objs[0].y;
        sim.state.objs[0].xdir = 1;
        sim.state.objs[0].temp4 = 0x3d;
        let before = sim.state.objs.len();
        let mut sounds = Vec::new();
        sim.state.clip_xmove = 0;
        sim.state.clip_ymove = 0;
        {
            let mut ctx = SimCtx {
                assets: &assets,
                sounds: &mut sounds,
                cheats: sim.cheats,
                assist: sim.assist,
                display: sim.display,
            };
            crate::worldmap::t_scuba_idle(&mut ctx, &mut sim.state, 0);
        }
        assert!(sim.state.objs.len() > before, "Must spawn a scuba bubble");
        let b_right = &sim.state.objs[before];
        assert_eq!(b_right.x, kx + 0x180, "Right-facing bubble must offset X by +0x180");
        assert_eq!(b_right.y, ky, "Right-facing bubble Y must equal Keen Y");

        sim.state.objs[0].xdir = -1;
        sim.state.objs[0].temp4 = 0x3d;
        let before_l = sim.state.objs.len();
        {
            let mut ctx = SimCtx {
                assets: &assets,
                sounds: &mut sounds,
                cheats: sim.cheats,
                assist: sim.assist,
                display: sim.display,
            };
            crate::worldmap::t_scuba_idle(&mut ctx, &mut sim.state, 0);
        }
        assert!(sim.state.objs.len() > before_l);
        let b_left = &sim.state.objs[before_l];
        assert_eq!(b_left.x, kx);
        assert_eq!(b_left.y, ky);
    }

    #[test]
    fn animated_tiles_update_map_planes_reset_on_load_and_pause_in_menus() {
        let assets = load_assets();
        let mut sim = KeenSim::new(&assets);

        // Advance tick beforehand in menus, then warp_to_level -> anim_tick must reset to 0
        sim.step(&assets, InputState::default());
        sim.warp_to_level(&assets, 1, Difficulty::Normal);
        assert_eq!(sim.state.anim_tick, 0);

        // Pick a foreground auto-animated tile (anim != 0 && speed > 0)
        let (base_tid, speed, next_tid) = (1..assets.maps.tile_info.fg_anim.len())
            .find_map(|tid| {
                let d = assets.maps.tile_info.fg_anim[tid];
                let s = assets.maps.tile_info.fg_speed[tid];
                if d != 0 && s > 0 {
                    let nxt = (tid as isize + d as isize) as usize;
                    Some((tid as u16, s as usize, nxt as u16))
                } else {
                    None
                }
            })
            .expect("Must find auto-animated foreground tile");

        // Place it in fg_plane inside the 21x14 viewport and re-init tile anims
        let tx = (sim.state.origin_x >> 8) + 2;
        let ty = (sim.state.origin_y >> 8) + 2;
        let cell_idx = (ty as usize) * sim.state.map_width as usize + (tx as usize);
        sim.state.fg_plane[cell_idx] = base_tid;
        crate::tile_anim::init_tile_anims(&assets, &mut sim.state);
        assert_eq!(sim.state.anim_tick, 0);

        // Menu mode (e.g. StatusScreen) must NOT advance anim_tick or mutate fg_plane
        sim.state.mode = GameMode::StatusScreen {
            scroll_y: 0,
            closing: false,
            return_to_world: false,
        };
        for _ in 0..(speed + 5) {
            sim.step(&assets, InputState::default());
        }
        assert_eq!(sim.state.anim_tick, 0, "anim_tick must pause in menus");
        assert_eq!(sim.state.fg_plane[cell_idx], base_tid);

        // Stepping PlayingLevel for `speed` tics must mutate fg_plane in place
        sim.state.mode = GameMode::PlayingLevel;
        for _ in 0..speed {
            sim.step(&assets, InputState::default());
        }
        assert!(sim.state.anim_tick >= speed as u64);
        assert_eq!(
            sim.state.fg_plane[cell_idx], next_tid,
            "fg_plane must update in place so collision reads animated tiles"
        );

        // Overwriting via mem_to_map removes animation tracking so tile stays overwritten
        crate::tile_anim::mem_to_map(&assets, &mut sim.state, 1, tx, ty, 1, 1, &[0]);
        for _ in 0..(speed + 5) {
            sim.step(&assets, InputState::default());
        }
        assert_eq!(sim.state.fg_plane[cell_idx], 0);
    }

    #[test]
    fn miragia_keen_in_way_requires_vertical_containment() {
        let assets = load_assets();
        let mut sim = KeenSim::new(&assets);
        sim.new_game(&assets, Difficulty::Normal);
        let midx = crate::obj::get_new_obj(&mut sim.state).unwrap();
        {
            let m = &mut sim.state.objs[midx];
            m.obclass = crate::obj::CLASS_INERT;
            m.x = 20;
            m.y = 20;
            m.state = 0x1DFC;
        }
        // Partial vertical overlap (tiletop=19 < 20): C does NOT trigger wait state 0x1ECE
        {
            let p = &mut sim.state.objs[0];
            p.tileleft = 20;
            p.tileright = 21;
            p.tiletop = 19;
            p.tilebottom = 22;
        }
        crate::actors_mod10::t_miragia_copy(&assets, &mut sim.state, midx, 0);
        assert_ne!(sim.state.objs[midx].state, 0x1ECE);

        // Full vertical containment (tiletop >= 20 && tilebottom <= 24): pauses at 0x1ECE
        sim.state.objs[0].tiletop = 20;
        sim.state.objs[0].tilebottom = 23;
        crate::actors_mod10::t_miragia_copy(&assets, &mut sim.state, midx, 0);
        assert_eq!(sim.state.objs[midx].state, 0x1ECE);
    }

    #[test]
    fn r_bird_walk_samples_hitnorth_after_turn_change_state() {
        let assets = load_assets();
        let mut sim = KeenSim::new(&assets);
        sim.warp_to_level(&assets, 1, Difficulty::Normal);
        let mw = sim.state.map_width as usize;
        for ty in 9..16 {
            for tx in 9..16 {
                sim.state.fg_plane[ty * mw + tx] = 0;
            }
        }
        let floor_tile = (0..assets.maps.tile_info.north_wall.len())
            .find(|&t| assets.maps.tile_info.north_wall[t] == 1 && assets.maps.tile_info.east_wall[t] == 0)
            .expect("Must find floor tile") as u16;
        // Solid floor at tx=10..=11, empty at tx=12
        sim.state.fg_plane[13 * mw + 10] = floor_tile;
        sim.state.fg_plane[13 * mw + 11] = floor_tile;

        let walk_state = assets
            .exe
            .states
            .values()
            .find(|s| s.react_addr == 0x10873)
            .expect("Must find bird walk state")
            .offset;
        let shape = assets.exe.state(walk_state).unwrap().right_shape;
        let meta = assets.ega.sprite_by_chunk(shape as usize).unwrap().meta;
        let mid_off = (meta.xl as i32 + ((meta.xh as i32 - meta.xl as i32) >> 1)).max(0);

        let bidx = crate::obj::get_new_obj(&mut sim.state).unwrap();
        {
            let b = &mut sim.state.objs[bidx];
            b.obclass = crate::obj::CLASS_BLUE_BIRD;
            b.clipping = 1;
            b.state = walk_state;
            b.shapenum = shape;
            b.xdir = 1;
            b.hitwest = 1;
            b.hitnorth = 0; // stale off-ledge before backing up
            b.xmove = 0x100;
            // After x -= 0x100, midx lands squarely inside tile 11 (above floor at 13)
            b.x = (12 << 8) + 0x80 - mid_off;
            b.y = (13 << 8) - meta.yh as i32 - 1;
            b.recompute_bounds(&assets);
        }
        let mut sounds = Vec::new();
        {
            let mut ctx = SimCtx {
                assets: &assets,
                sounds: &mut sounds,
                cheats: sim.cheats,
                assist: sim.assist,
                display: sim.display,
            };
            crate::actors_mod10::r_bird_walk(&mut ctx, &mut sim.state, bidx);
        }
        assert_eq!(sim.state.objs[bidx].xdir, -1);
        assert_ne!(
            sim.state.objs[bidx].state, 0x224C,
            "Blue bird must sample hitnorth AFTER turn change_state"
        );
    }

    #[test]
    fn r_skypest_fly_checks_wall_hits_after_landing_change_state() {
        let assets = load_assets();
        let mut sim = KeenSim::new(&assets);
        sim.warp_to_level(&assets, 1, Difficulty::Normal);
        let mw = sim.state.map_width as usize;
        for ty in 9..16 {
            for tx in 9..16 {
                sim.state.fg_plane[ty * mw + tx] = 0;
            }
        }
        let west_wall_tile = (0..assets.maps.tile_info.west_wall.len())
            .find(|&t| assets.maps.tile_info.west_wall[t] == 1)
            .expect("Must find west_wall tile") as u16;
        // Row 11 is open, Row 12 col 13 has a west_wall hit at landing y + 0x80
        sim.state.fg_plane[12 * mw + 13] = west_wall_tile;

        let shape = assets.exe.state(0x24E0).unwrap().right_shape;
        let meta = assets.ega.sprite_by_chunk(shape as usize).unwrap().meta;

        let sidx = crate::obj::get_new_obj(&mut sim.state).unwrap();
        {
            let s = &mut sim.state.objs[sidx];
            s.obclass = crate::obj::CLASS_SKYPEST;
            s.clipping = 1;
            s.state = 0x24A4;
            s.shapenum = shape;
            s.xdir = 1;
            s.xspeed = 12;
            s.hitnorth = 1;
            s.hitwest = 0;
            s.hiteast = 0;
            s.x = (13 << 8) - meta.xh as i32 + 0x10;
            // Before +0x80: bottom in row 11 (open); after +0x80: top/bottom overlap row 12 (west_wall)
            s.y = (12 << 8) - 0x40 - meta.yl as i32;
            s.recompute_bounds(&assets);
        }
        crate::actors_mod10::r_skypest_fly(&assets, &mut sim.state, sidx);
        assert_eq!(sim.state.objs[sidx].state, 0x24E0);
        assert_eq!(
            sim.state.objs[sidx].xdir, -1,
            "Wall hits must be evaluated AFTER landing change_state"
        );
        assert_eq!(sim.state.objs[sidx].xspeed, 0);
    }

    #[test]
    fn mimrock_first_landing_plays_sound_0x0f() {
        let assets = load_assets();
        let mut sim = KeenSim::new(&assets);
        sim.warp_to_level(&assets, 1, Difficulty::Normal);
        let midx = crate::obj::get_new_obj(&mut sim.state).unwrap();
        sim.state.objs[midx].obclass = crate::obj::CLASS_MIMROCK;
        sim.state.objs[midx].hitnorth = 1;
        sim.state.objs[midx].state = 0x350C;

        let mut sounds = Vec::new();
        {
            let mut ctx = SimCtx {
                assets: &assets,
                sounds: &mut sounds,
                cheats: sim.cheats,
                assist: sim.assist,
                display: sim.display,
            };
            crate::actors_mod12::r_mimrock_walk(&mut ctx, &mut sim.state, midx);
        }
        assert_eq!(sim.state.objs[midx].state, 0x3566);
        assert!(sounds.contains(&SoundEvent::PlaySfx(0x0F)));
    }

    #[test]
    fn smirky_tile_scan_reproduces_c_pointer_shift_after_hit() {
        let assets = load_assets();
        let mut sim = KeenSim::new(&assets);
        sim.warp_to_level(&assets, 1, Difficulty::Normal);
        let mw = sim.state.map_width as usize;
        for ty in 9..14 {
            for tx in 5..15 {
                sim.state.fg_plane[ty * mw + tx] = 0;
            }
        }
        let drop_tile = assets
            .maps
            .tile_info
            .fg_intile
            .iter()
            .position(|&v| (v & 0x7F) == 4)
            .expect("Must find drop bonus tile") as u16;

        // First row hit at x=10 breaks 3 columns early (10..=12), shifting row 11 reads left by 3 -> col 7!
        sim.state.fg_plane[10 * mw + 10] = drop_tile;
        sim.state.fg_plane[11 * mw + 7] = drop_tile;

        let sidx = crate::obj::get_new_obj(&mut sim.state).unwrap();
        {
            let s = &mut sim.state.objs[sidx];
            s.obclass = crate::obj::CLASS_TREASURE_EATER;
            s.tileleft = 10;
            s.tileright = 12;
            s.tiletop = 10;
            s.tilebottom = 11;
        }
        let before = sim.state.objs.len();
        crate::actors_mod12::r_smirky(&assets, &mut sim.state, sidx);
        assert_eq!(
            sim.state.objs.len(),
            before + 2,
            "Shifted C pointer read on row 11 must detect bonus tile at (7,11) and spawn 2 sparkles"
        );
    }

    #[test]
    fn dart_gun_is_not_rendered_because_state_0x3962_has_no_react() {
        let assets = load_assets();
        let mut sim = KeenSim::new(&assets);
        sim.warp_to_level(&assets, 1, Difficulty::Normal);
        sim.state.mode = GameMode::PlayingLevel;
        let mw = sim.state.map_width as usize;
        for ty in 8..18 {
            for tx in 8..22 {
                sim.state.fg_plane[ty * mw + tx] = 0;
                sim.state.bg_plane[ty * mw + tx] = 0;
            }
        }
        crate::tile_anim::init_tile_anims(&assets, &mut sim.state);
        sim.state.origin_x = 10 << 8;
        sim.state.origin_y = 10 << 8;
        sim.state.objs[0].used = false;
        sim.state.objs[0].next = None;
        sim.state.last_obj = Some(0);

        let mut fb_without = Vec::new();
        render_frame(&sim, &assets, &mut fb_without);

        crate::actors_mod12::spawn_dart_gun(&assets, &mut sim.state, 13, 13, 1);
        let mut fb_with = Vec::new();
        render_frame(&sim, &assets, &mut fb_with);

        assert_eq!(
            fb_without, fb_with,
            "Dart gun (state 0x3962, react==0) must not draw a sprite"
        );
    }

    #[test]
    fn song_5_plays_only_in_janitor_and_council_dialogs_not_intro_or_title() {
        let assets = load_assets();
        let mut sim = KeenSim::new(&assets);
        assert_eq!(sim.current_song(), None, "TerminatorIntro must be silent");

        // Switch to TitleScreen -> still silent
        sim.state.mode = GameMode::TitleScreen {
            timer: 420,
            cycle_step: 0,
            wait_for_key: false,
        };
        sim.step(&assets, InputState::default());
        assert_eq!(sim.current_song(), None, "TitleScreen must be silent");

        // Trigger Janitor dialog on map 0x0E -> plays song 5, closing restores level song
        sim.warp_to_level(&assets, 0x0e, Difficulty::Normal);
        sim.state.mode = GameMode::PlayingLevel;
        let council_idx = sim
            .state
            .objs
            .iter()
            .position(|o| o.used && o.obclass == crate::obj::CLASS_COUNCIL_MEMBER)
            .expect("Map 14 must contain Janitor");
        sim.state.objs[0].hitnorth = 1;
        {
            let mut sounds = Vec::new();
            let mut ctx = SimCtx {
                assets: &assets,
                sounds: &mut sounds,
                cheats: sim.cheats,
                assist: sim.assist,
                display: sim.display,
            };
            crate::keen::c_keen(&mut ctx, &mut sim.state, 0, council_idx);
        }
        sim.step(&assets, InputState::default());
        assert_eq!(sim.current_song(), Some(5), "Janitor dialog must start song 5");
        assert!(sim.sound_queue.contains(&SoundEvent::SetMusic(Some(5))));

        // Advance through all 5 Janitor dialog pages -> restores map 0x0e song
        sim.sound_queue.clear();
        for _ in 0..5 {
            if let GameMode::NpcDialog { ref mut lock_ticks, .. } = sim.state.mode {
                *lock_ticks = 0;
            }
            sim.step(&assets, InputState { start_confirm: true, ..Default::default() });
            sim.step(&assets, InputState::default());
        }
        assert!(matches!(sim.state.mode, GameMode::PlayingLevel));
        assert_eq!(sim.current_song(), crate::attract::song_for_map(0x0e));

        // Trigger Council Member rescue (playstate = 3) -> plays song 5 during dialog
        sim.warp_to_level(&assets, 1, Difficulty::Normal);
        sim.state.mode = GameMode::PlayingLevel;
        sim.state.playstate = 3;
        sim.sound_queue.clear();
        sim.step(&assets, InputState::default());
        assert_eq!(sim.current_song(), Some(5), "Council rescue dialog must start song 5");
    }

    #[test]
    fn playloop_exit_stops_music_and_retry_restarts_song() {
        let assets = load_assets();
        let mut sim = KeenSim::new(&assets);
        sim.warp_to_level(&assets, 1, Difficulty::Normal);
        sim.state.mode = GameMode::PlayingLevel;
        sim.state.playstate = 1; // died
        sim.sound_queue.clear();
        sim.step(&assets, InputState::default());

        assert!(matches!(sim.state.mode, GameMode::RetryMenu { .. }));
        assert_eq!(sim.current_song(), None, "PlayLoop exit must stop music before RetryMenu");
        assert!(sim.sound_queue.contains(&SoundEvent::SetMusic(None)));

        // Choose Try Again -> restarts level song
        sim.sound_queue.clear();
        sim.step(&assets, InputState { start_confirm: true, ..Default::default() });
        assert!(matches!(sim.state.mode, GameMode::LevelIntro { .. }));
        assert_eq!(sim.current_song(), crate::attract::song_for_map(1));
        assert!(sim.sound_queue.contains(&SoundEvent::SetMusic(crate::attract::song_for_map(1))));
    }

    #[test]
    fn wait_sound_done_blocks_until_sound_finishes_and_stop_sound_clears() {
        let assets = load_assets();
        let mut sim = KeenSim::new(&assets);
        sim.warp_to_level(&assets, 1, Difficulty::Normal);
        sim.state.mode = GameMode::PlayingLevel;
        sim.state.playstate = 2; // exit level -> plays SFX_LEVEL_COMPLETE + sets waiting_for_sound
        sim.step(&assets, InputState::default());

        assert_eq!(sim.sound_playing(), Some(crate::sim::SFX_LEVEL_COMPLETE));
        assert!(sim.state.waiting_for_sound);
        let tics_needed = sim.state.sfx_tics_left;
        assert!(tics_needed > 1);

        // Next tick decrements sound countdown without moving WorldMap Keen
        let kx = sim.state.objs[0].x;
        sim.step(&assets, InputState { right: true, ..Default::default() });
        assert_eq!(sim.state.objs[0].x, kx, "WorldMap must wait until sound finishes");

        // Explicit stop_sound clears active sound and emits StopSfx
        sim.sound_queue.clear();
        sim.stop_sound();
        assert_eq!(sim.sound_playing(), None);
        assert!(!sim.state.waiting_for_sound);
        assert!(sim.sound_queue.contains(&SoundEvent::StopSfx));
    }

    #[test]
    fn crafted_save_state_with_oob_entering_slot_is_rejected_without_panic() {
        let assets = load_assets();
        let mut sim = KeenSim::new(&assets);
        sim.open_high_scores(&assets);
        let valid_json = sim.save_state_json().unwrap();
        let mut v: serde_json::Value = serde_json::from_str(&valid_json).unwrap();
        v["state"]["mode"]["high-scores"]["entering_slot"] = serde_json::json!(8);
        let crafted = serde_json::to_string(&v).unwrap();

        assert!(
            sim.load_state_json(&assets, &crafted).is_err(),
            "Save state with entering_slot >= 8 must be rejected"
        );

        // Even if entering_slot >= 8 is set directly in memory, stepping does not panic
        if let GameMode::HighScores {
            ref mut entering_slot,
            ..
        } = sim.state.mode
        {
            *entering_slot = Some(9);
        }
        sim.step(
            &assets,
            InputState {
                typed_char: Some('X'),
                backspace: true,
                enter: true,
                ..Default::default()
            },
        );
        assert!(matches!(
            sim.state.mode,
            GameMode::HighScores {
                entering_slot: None,
                ..
            }
        ));
    }

    fn px_at(fb: &[u8], w: usize, x: i32, y: i32) -> [u8; 4] {
        let di = ((y as usize) * w + (x as usize)) * 4;
        [fb[di], fb[di + 1], fb[di + 2], fb[di + 3]]
    }

    #[test]
    fn paddle_war_ai_phase_and_visual_spec() {
        let assets = load_assets();
        let mut sim = KeenSim::new(&assets);
        sim.display.widescreen = false;
        let pal = sim.display.palette.rgba_table();

        sim.open_paddle_war();
        if let GameMode::PaddleWar {
            ref mut ball,
            ref mut killball,
            ref mut cx,
            ref mut bx,
            ref mut by,
            ref mut cycle,
            ..
        } = sim.state.mode
        {
            *ball = true;
            *killball = false;
            *cx = 80;
            *bx = 160 << 2;
            *by = 100 << 2;
            *cycle = 0;
        }

        // ID_US_2.C:1419 `if (ball && (cycle++ % 3))` -> skips tic 0, moves tics 1 and 2, skips tic 3
        let mut cxs = Vec::new();
        for _ in 0..4 {
            sim.step(&assets, InputState::default());
            if let GameMode::PaddleWar { cx, .. } = sim.state.mode {
                cxs.push(cx);
            }
        }
        assert_eq!(cxs, vec![80, 81, 82, 82], "AI cycle phase must skip tic 0 and tic 3");

        // Render active Paddle War playfield at 320x200
        let mut fb = Vec::new();
        let (w, h) = render_frame(&sim, &assets, &mut fb);
        let pw = crate::attract::PADDLE_PANEL_EX - crate::attract::PADDLE_PANEL_SX;
        let sx = crate::attract::PADDLE_PANEL_SX;
        let sy = crate::attract::PADDLE_PANEL_SY;
        let ey = crate::attract::PADDLE_PANEL_EY;
        // Divider lines use pal[10] and inclusive width pw - 5
        for dx in 0..(pw - 5) {
            assert_eq!(px_at(&fb, w, sx + 3 + dx, sy + 12), pal[10]);
            assert_eq!(px_at(&fb, w, sx + 3 + dx, ey - 7), pal[10]);
        }
        // Corner of CP_MENUSCREENPIC is not overwritten by flat pal[8] / pal[2]
        if let Some(bg) = assets.ega.pic_by_chunk(103) {
            let expected = pal[(bg.pixels[sy as usize * bg.width as usize + sx as usize] as usize) & 0x0f];
            assert_eq!(px_at(&fb, w, sx, sy), expected);
        }

        // Result box: held jump key must not dismiss immediately, and uses USL_CtlDialog (pal[8] + pal[10], not white)
        sim.step(&assets, InputState { jump: true, ..Default::default() });
        if let GameMode::PaddleWar { ref mut result, .. } = sim.state.mode {
            *result = Some(true);
        }
        sim.step(&assets, InputState { jump: true, ..Default::default() });
        assert!(
            matches!(sim.state.mode, GameMode::PaddleWar { result: Some(true), .. }),
            "Held jump key must not dismiss Paddle War result dialog"
        );
        let mut fb_win = Vec::new();
        render_frame(&sim, &assets, &mut fb_win);
        let center_px = px_at(&fb_win, w, w as i32 / 2, h as i32 / 2);
        assert_ne!(center_px, pal[15], "Paddle War result box must not use white tile8 window");

        // Releasing and re-pressing jump dismisses dialog
        sim.step(&assets, InputState::default());
        sim.step(&assets, InputState { jump: true, ..Default::default() });
        assert!(!matches!(sim.state.mode, GameMode::PaddleWar { .. }));
    }

    #[test]
    fn status_screen_sounds_speed_masked_pics_labels_and_close_keys() {
        let assets = load_assets();
        let mut sim = KeenSim::new(&assets);
        sim.display.widescreen = false;
        let pal = sim.display.palette.rgba_table();
        sim.warp_to_level(&assets, 1, Difficulty::Normal);
        sim.state.mode = GameMode::PlayingLevel;
        sim.sound_queue.clear();

        sim.open_status_screen();
        assert!(sim.sound_queue.contains(&SoundEvent::PlaySfx(0x22)));
        assert!(matches!(
            sim.state.mode,
            GameMode::StatusScreen {
                scroll_y: -0x98,
                closing: false,
                ..
            }
        ));

        // Scrolls at 8 px/tic
        sim.step(&assets, InputState::default());
        assert!(matches!(
            sim.state.mode,
            GameMode::StatusScreen {
                scroll_y: -0x90,
                closing: false,
                ..
            }
        ));

        // Finish scrolling down to scroll_y = 0
        for _ in 0..25 {
            sim.step(&assets, InputState::default());
        }
        assert!(matches!(
            sim.state.mode,
            GameMode::StatusScreen {
                scroll_y: 0,
                closing: false,
                ..
            }
        ));

        let mut fb = Vec::new();
        let (w, _h) = render_frame(&sim, &assets, &mut fb);
        // "LOCATION" label on pal[7] gray background must use pal[8] dark gray
        let mut saw_dark_gray_label = false;
        for y in 0x1c..0x24 {
            for x in 0x50..0xf0 {
                if px_at(&fb, w, x, y) == pal[8] {
                    saw_dark_gray_label = true;
                }
            }
        }
        assert!(saw_dark_gray_label, "Status screen labels must render in dark gray pal[8]");

        // Both masked pictures 0x7a (at 0x28, 0) and 0x7b (at 0x88, 0) must be drawn
        for (chunk, px0) in [(0x7ausize, 0x28i32), (0x7busize, 0x88i32)] {
            let pic = assets.ega.picm_by_chunk(chunk).expect("masked pic must exist");
            let mut matched = false;
            for r in 0..pic.height as usize {
                for c in 0..pic.width as usize {
                    let v = pic.pixels[r * pic.width as usize + c];
                    if v != ck4_formats::TRANSPARENT {
                        assert_eq!(px_at(&fb, w, px0 + c as i32, r as i32), pal[(v as usize) & 0x0f]);
                        matched = true;
                        break;
                    }
                }
                if matched {
                    break;
                }
            }
            assert!(matched, "Masked pic 0x{chunk:x} must have visible pixels");
        }

        // Closes on any_key and plays 0x23
        sim.sound_queue.clear();
        sim.step(&assets, InputState { any_key: true, ..Default::default() });
        assert!(sim.sound_queue.contains(&SoundEvent::PlaySfx(0x23)));
        assert!(matches!(
            sim.state.mode,
            GameMode::StatusScreen {
                closing: true,
                scroll_y: -0x10,
                ..
            }
        ));
    }

    #[test]
    fn retail_level_names_preserve_newlines_in_menus() {
        let assets = load_assets();
        let mut sim = KeenSim::new(&assets);
        sim.display.widescreen = false;
        let pal = sim.display.palette.rgba_table();

        for map_idx in [13usize, 18usize] {
            assert!(assets.strings.levels[map_idx].name.contains('\n'));
            sim.warp_to_level(&assets, map_idx, Difficulty::Normal);
            sim.state.mode = GameMode::StatusScreen {
                scroll_y: 0,
                closing: false,
                return_to_world: false,
            };
            let mut fb = Vec::new();
            let (w, _) = render_frame(&sim, &assets, &mut fb);
            let mut active_rows = 0;
            for y in 0x26..0x3a {
                if (0x4f..0xf1).any(|x| px_at(&fb, w, x, y) == pal[0]) {
                    active_rows += 1;
                }
            }
            assert!(
                active_rows >= 12,
                "StatusScreen map {map_idx} multiline name should span two text lines"
            );

            sim.state.mode = GameMode::RetryMenu {
                map_idx,
                selected: 0,
                blink_tick: 0,
            };
            render_frame(&sim, &assets, &mut fb);
            assert_eq!(fb.len(), w * 200 * 4);
        }
    }

    #[test]
    fn high_score_name_entry_cursor_keys_esc_discards_empty_allowed_and_width_limit() {
        let assets = load_assets();
        let mut sim = KeenSim::new(&assets);

        // Empty name stays empty on Enter (must NOT become "Commander Keen")
        {
            let mut sounds = Vec::new();
            let mut ctx = SimCtx {
                assets: &assets,
                sounds: &mut sounds,
                cheats: sim.cheats,
                assist: sim.assist,
                display: sim.display,
            };
            crate::attract::start_high_scores(&mut ctx, &mut sim.state, Some((999_999, 8)), None);
        }
        assert!(matches!(sim.state.mode, GameMode::HighScores { entering_slot: Some(0), .. }));
        sim.step(&assets, InputState { enter: true, ..Default::default() });
        assert!(matches!(sim.state.mode, GameMode::HighScores { entering_slot: None, .. }));
        assert_eq!(sim.state.high_scores[0].name, "");

        // Cursor movement keys (Left, Right, Home, End, Delete, Backspace) + Esc discard
        {
            let mut sounds = Vec::new();
            let mut ctx = SimCtx {
                assets: &assets,
                sounds: &mut sounds,
                cheats: sim.cheats,
                assist: sim.assist,
                display: sim.display,
            };
            crate::attract::start_high_scores(&mut ctx, &mut sim.state, Some((1_000_000, 8)), None);
        }
        for ch in ['A', 'C'] {
            sim.step(&assets, InputState { typed_char: Some(ch), ..Default::default() });
            sim.step(&assets, InputState::default());
        }
        sim.step(&assets, InputState { left: true, ..Default::default() });
        sim.step(&assets, InputState::default());
        sim.step(&assets, InputState { typed_char: Some('B'), ..Default::default() });
        sim.step(&assets, InputState::default());
        assert_eq!(sim.state.high_scores[0].name, "ABC");

        sim.step(&assets, InputState { home: true, ..Default::default() });
        sim.step(&assets, InputState::default());
        sim.step(&assets, InputState { typed_char: Some('Z'), ..Default::default() });
        sim.step(&assets, InputState::default());
        assert_eq!(sim.state.high_scores[0].name, "ZABC");

        sim.step(&assets, InputState { right: true, ..Default::default() });
        sim.step(&assets, InputState::default());
        sim.step(&assets, InputState { delete: true, ..Default::default() });
        sim.step(&assets, InputState::default());
        assert_eq!(sim.state.high_scores[0].name, "ZAC");

        sim.step(&assets, InputState { end: true, ..Default::default() });
        sim.step(&assets, InputState::default());
        sim.step(&assets, InputState { backspace: true, ..Default::default() });
        sim.step(&assets, InputState::default());
        assert_eq!(sim.state.high_scores[0].name, "ZA");

        // Escape discards back to original empty string
        sim.step(&assets, InputState { escape: true, ..Default::default() });
        assert!(matches!(sim.state.mode, GameMode::HighScores { entering_slot: None, .. }));
        assert_eq!(sim.state.high_scores[0].name, "");

        // Pixel width limit (0x70 = 112 px) caps before 57 chars for wide glyphs like 'W'
        if let GameMode::HighScores {
            ref mut entering_slot,
            ref mut edit_cursor,
            ..
        } = sim.state.mode
        {
            *entering_slot = Some(0);
            *edit_cursor = Some(0);
        }
        for _ in 0..30 {
            sim.step(&assets, InputState { typed_char: Some('W'), ..Default::default() });
            sim.step(&assets, InputState::default());
        }
        let f = assets.ega.fonts.first().unwrap();
        let name = &sim.state.high_scores[0].name;
        assert!(name.len() < 30, "Wide chars must stop at 0x70 px width cap");
        assert!(name.len() <= 0x39);
        assert!(f.measure_str(name).0 <= 0x70 + 16);
    }

    #[test]
    fn sprite_x_quantized_by_shifts_and_keen_draws_on_top_within_priority() {
        assert_eq!(crate::renderer::quantize_sprite_x(13, 1), 8);
        assert_eq!(crate::renderer::quantize_sprite_x(13, 2), 12);
        assert_eq!(crate::renderer::quantize_sprite_x(13, 4), 12);
        assert_eq!(crate::renderer::quantize_sprite_x(15, 4), 14);

        let assets = load_assets();
        let mut sim = KeenSim::new(&assets);
        sim.display.widescreen = false;
        let pal = sim.display.palette.rgba_table();
        sim.warp_to_level(&assets, 1, Difficulty::Normal);
        sim.state.mode = GameMode::PlayingLevel;

        // Place Keen (objs[0]) and an enemy (objs[2]) at same priority=1 and exact same pixel
        let spr0 = assets.ega.sprite_by_chunk(sim.state.objs[0].shapenum as usize).unwrap();
        // Find another valid drawable state with different sprite chunk
        let (&other_state, _) = assets
            .exe
            .states
            .iter()
            .find(|&(_, s)| {
                s.react_addr != 0
                    && s.left_shape >= 124
                    && s.left_shape != sim.state.objs[0].shapenum as i16
                    && assets.ega.sprite_by_chunk(s.left_shape as usize).is_some()
            })
            .unwrap();
        let other_shape = assets.exe.state(other_state).unwrap().left_shape;
        let spr2 = assets.ega.sprite_by_chunk(other_shape as usize).unwrap();

        sim.state.objs[0].priority = 1;
        sim.state.objs[0].active = crate::obj::ACTIVE_YES;
        sim.state.objs[2].used = true;
        sim.state.objs[2].active = crate::obj::ACTIVE_YES;
        sim.state.objs[2].priority = 1;
        sim.state.objs[2].state = other_state;
        sim.state.objs[2].shapenum = other_shape;

        let target_x = (sim.state.origin_x >> 4) + 128;
        let target_y = (sim.state.origin_y >> 4) + 96;
        sim.state.objs[0].x = (target_x - spr0.meta.orgx as i32) << 4;
        sim.state.objs[0].y = (target_y - spr0.meta.orgy as i32) << 4;
        sim.state.objs[2].x = (target_x - spr2.meta.orgx as i32) << 4;
        sim.state.objs[2].y = (target_y - spr2.meta.orgy as i32) << 4;

        let mut fb = Vec::new();
        let (w, _) = render_frame(&sim, &assets, &mut fb);

        // Find an overlapping pixel where spr0 and spr2 have different non-transparent colors
        let mut checked = false;
        let max_r = spr0.bitmap.height.min(spr2.bitmap.height) as usize;
        let max_c = spr0.bitmap.width.min(spr2.bitmap.width) as usize;
        for r in 0..max_r {
            for c in 0..max_c {
                let c0 = spr0.bitmap.pixels[r * spr0.bitmap.width as usize + c];
                let c2 = spr2.bitmap.pixels[r * spr2.bitmap.width as usize + c];
                if c0 != ck4_formats::TRANSPARENT && c2 != ck4_formats::TRANSPARENT && c0 != c2 {
                    let sx = target_x + c as i32 - (sim.state.origin_x >> 4);
                    let sy = target_y + r as i32 - (sim.state.origin_y >> 4);
                    assert_eq!(
                        px_at(&fb, w, sx, sy),
                        pal[(c0 as usize) & 0x0f],
                        "Keen (objs[0]) must draw on top of same-priority sprite (objs[2])"
                    );
                    checked = true;
                    break;
                }
            }
            if checked {
                break;
            }
        }
        assert!(checked, "Expected overlapping differing pixel between Keen and spr2");
    }

    #[test]
    fn retry_menu_layout_blink_16_tics_no_nav_sound_and_masked_window() {
        let assets = load_assets();
        let mut sim = KeenSim::new(&assets);
        sim.display.widescreen = false;
        let pal = sim.display.palette.rgba_table();
        sim.warp_to_level(&assets, 1, Difficulty::Normal);
        sim.state.mode = GameMode::RetryMenu {
            map_idx: 1,
            selected: 0,
            blink_tick: 14,
        };
        sim.sound_queue.clear();

        // Down / Up must NOT emit 0x0B menu sound
        sim.step(&assets, InputState { down: true, ..Default::default() });
        assert!(
            !sim.sound_queue.contains(&SoundEvent::PlaySfx(0x0B)),
            "Retry menu must not play 0x0B on Up/Down"
        );
        // After step from 14, blink_tick is 15 -> color 1; next step -> 16 -> color 12
        let mut fb15 = Vec::new();
        let (w, _) = render_frame(&sim, &assets, &mut fb15);
        sim.step(&assets, InputState { up: true, ..Default::default() });
        assert!(!sim.sound_queue.contains(&SoundEvent::PlaySfx(0x0B)));
        let mut fb16 = Vec::new();
        render_frame(&sim, &assets, &mut fb16);

        // Centered 20x8 window: wx = 80, wy = 64 -> border TL tile8m[0] at (72, 56)
        assert_ne!(fb15, fb16, "Blink color must flip at tic 16");
        let t8m = &assets.ega.tile8m[0];
        let (mut mrow, mut mcol) = (0usize, 0usize);
        for r in 0..8usize {
            for c in 0..8usize {
                if t8m[r * 8 + c] != ck4_formats::TRANSPARENT {
                    mrow = r;
                    mcol = c;
                    break;
                }
            }
        }
        assert_eq!(
            px_at(&fb16, w, 72 + mcol as i32, 56 + mrow as i32),
            pal[(t8m[mrow * 8 + mcol] as usize) & 0x0f]
        );
    }

    #[test]
    fn game_over_overlay_text_duration_and_masked_window() {
        let assets = load_assets();
        let mut sim = KeenSim::new(&assets);
        sim.display.widescreen = false;
        let pal = sim.display.palette.rgba_table();
        sim.warp_to_level(&assets, 1, Difficulty::Normal);
        sim.state.mode = GameMode::PlayingLevel;
        sim.state.lives = 0;
        sim.state.playstate = 1;

        sim.step(&assets, InputState::default());
        assert!(matches!(sim.state.mode, GameMode::GameOver { timer: 0x118 }));

        let mut fb = Vec::new();
        let (w, h) = render_frame(&sim, &assets, &mut fb);
        // Not a solid black background: world tiles render behind the 16x3 masked window
        let non_black_outside = (0..32)
            .flat_map(|y| (0..32).map(move |x| (x, y)))
            .any(|(x, y)| px_at(&fb, w, x, y) != pal[0]);
        assert!(non_black_outside, "GameOver must render over the live world, not solid black");

        // 16x3 centered window -> wx=96, wy=88, ww=128, wh=24 -> white fill with black "Game Over!" text
        let tx = (40 - 0x10) / 2 * 8;
        let ty = (25 - 3) / 2 * 8;
        let mut saw_white = false;
        let mut saw_black = false;
        for y in ty..(ty + 24) {
            for x in tx..(tx + 128) {
                let p = px_at(&fb, w, x, y);
                if p == pal[15] {
                    saw_white = true;
                } else if p == pal[0] {
                    saw_black = true;
                }
            }
        }
        assert!(saw_white && saw_black, "GameOver box must have white fill and black text");
        let _ = h;
    }

    #[test]
    fn level_intro_uses_0x73_and_countdown_0x74_to_0x78_never_lindsey() {
        let assets = load_assets();
        let mut sim = KeenSim::new(&assets);
        sim.display.widescreen = false;
        let pal = sim.display.palette.rgba_table();
        sim.warp_to_level(&assets, 1, Difficulty::Normal);

        // Compare top-left portrait area (wx, wy) across anim_step = 0 and 15: must always be 0x73, never 0x72
        let pic73 = assets.ega.pic_by_chunk(0x73).unwrap();
        let wx = ((40 - 0x1a) / 2) * 8;
        let wy = ((25 - 8) / 2) * 8;
        for step in [0u8, 15u8] {
            sim.state.mode = GameMode::LevelIntro {
                map_idx: 1,
                timer: 60,
                anim_step: step,
            };
            let mut fb = Vec::new();
            let (w, _) = render_frame(&sim, &assets, &mut fb);
            for r in 0..8 {
                for c in 0..8 {
                    let idx = pic73.pixels[r * pic73.width as usize + c] as usize;
                    assert_eq!(px_at(&fb, w, wx + c as i32, wy + r as i32), pal[idx & 0x0f]);
                }
            }
        }

        // At anim_step = 10 -> 0x74; at anim_step = 50 -> 0x78 drawn at (wx + 0x18, wy + 0x28)
        sim.state.mode = GameMode::LevelIntro {
            map_idx: 1,
            timer: 60,
            anim_step: 10,
        };
        let mut fb10 = Vec::new();
        let (w, _) = render_frame(&sim, &assets, &mut fb10);
        sim.state.mode = GameMode::LevelIntro {
            map_idx: 1,
            timer: 20,
            anim_step: 50,
        };
        let mut fb50 = Vec::new();
        render_frame(&sim, &assets, &mut fb50);

        let pic78 = assets.ega.pic_by_chunk(0x78).unwrap();
        let mut diffs = 0usize;
        for r in 0..pic78.height as i32 {
            for c in 0..pic78.width as i32 {
                let p10 = px_at(&fb10, w, wx + 0x18 + c, wy + 0x28 + r);
                let p50 = px_at(&fb50, w, wx + 0x18 + c, wy + 0x28 + r);
                if p10 != p50 {
                    diffs += 1;
                }
                let idx = pic78.pixels[r as usize * pic78.width as usize + c as usize] as usize;
                assert_eq!(p50, pal[idx & 0x0f]);
            }
        }
        assert!(diffs > 0, "Countdown frame 0x74 must differ from 0x78");
    }

    #[test]
    fn demo_decode_zero_count_wraps_256_simulates_final_frame_and_any_key_aborts() {
        let mut assets = load_assets();
        // Zero count byte wraps 0 -> 256 DOS frames (768 sub-tics)
        std::sync::Arc::get_mut(&mut assets.ega).unwrap().demos[0] = ck4_formats::DemoChunk {
            map_index: 1,
            data: vec![0, 0x04],
        };
        let mut sim = KeenSim::new(&assets);
        sim.play_demo(&assets, 0);
        assert!(matches!(sim.state.mode, GameMode::DemoPlayback { .. }));
        sim.step(&assets, InputState::default());
        assert_eq!((sim.state.tics, sim.state.lasttimecount), (3, 3));
        assert!(
            matches!(
                sim.state.mode,
                GameMode::DemoPlayback {
                    count_left: 255,
                    phase: 1,
                    demo_done: false,
                    ..
                }
            ),
            "Zero count byte must wrap to 256 and execute 1st frame leaving 255, got {:?}",
            sim.state.mode
        );

        // Single-frame demo [1, 0x09] simulates all 3 sub-tics (moves right: mx=(8>>2)&3-1=1) before advancing
        std::sync::Arc::get_mut(&mut assets.ega).unwrap().demos[0] = ck4_formats::DemoChunk {
            map_index: 1,
            data: vec![1, 0x09], // my=0, mx=+1, buttons=0
        };
        sim.play_demo(&assets, 0);
        for _ in 0..3 {
            sim.step(&assets, InputState::default());
        }
        assert!(
            !matches!(sim.state.mode, GameMode::DemoPlayback { demo_idx: 0, .. }),
            "1-frame demo must finish after 3 sub-tics"
        );
        assert!(sim.state.tick >= 3, "Final frame sub-tics must simulate");

        // Any user key (e.g. pogo) aborts DemoPlayback to ControlPanel
        sim.play_demo(&assets, 0);
        sim.step(&assets, InputState { pogo: true, ..Default::default() });
        assert!(matches!(sim.state.mode, GameMode::ControlPanel { ingame: false, .. }));

        // Large demo_idx does not overflow u8 in play_demo
        sim.play_demo(&assets, 200);
        assert!(matches!(sim.state.mode, GameMode::DemoPlayback { .. }));
    }

    #[test]
    fn give_points_single_if_with_signed_32bit_wrap() {
        let assets = load_assets();
        let mut sim = KeenSim::new(&assets);
        sim.warp_to_level(&assets, 1, Difficulty::Normal);
        sim.state.mode = GameMode::PlayingLevel;
        sim.state.lives = 3;
        sim.state.score = 0;
        sim.state.next_extra_life = 20_000;

        {
            let mut sounds = Vec::new();
            let mut ctx = SimCtx {
                assets: &assets,
                sounds: &mut sounds,
                cheats: sim.cheats,
                assist: sim.assist,
                display: sim.display,
            };
            // Adding 100,000 awards only ONE extra life (single `if`, not a loop)
            crate::keen::give_points(&mut ctx, &mut sim.state, 100_000);
        }
        assert_eq!(sim.state.score, 100_000);
        assert_eq!(sim.state.lives, 4);
        assert_eq!(sim.state.next_extra_life, 40_000);

        // Signed 32-bit overflow wraps negative without granting life
        sim.state.score = i32::MAX as u32;
        sim.state.next_extra_life = 40_000;
        {
            let mut sounds = Vec::new();
            let mut ctx = SimCtx {
                assets: &assets,
                sounds: &mut sounds,
                cheats: sim.cheats,
                assist: sim.assist,
                display: sim.display,
            };
            crate::keen::give_points(&mut ctx, &mut sim.state, 100);
        }
        assert!((sim.state.score as i32) < 0);
        assert_eq!(sim.state.lives, 4);
    }

    #[test]
    fn sfx_constants_match_c_audiock4_numbering() {
        assert_eq!(SFX_EXTRA_LIFE, 0x11);
        assert_eq!(SFX_DIE, 0x17);
        assert_eq!(SFX_KEYGEM, 0x13);
        assert_eq!(SFX_SWITCH, 0x15);
        assert_eq!(SFX_DOOR_OPEN, 0x12);
        assert_eq!(SFX_SHOT_WALL, 0x19);
        assert_eq!(SFX_BUMP, 0x0F);
        assert_eq!(SFX_WORLD_STEP, 0x00);
        assert_eq!(SFX_ENTER_LEVEL, 0x0C);
        assert_eq!(SFX_COUNCIL_RESCUED, 0x0D);
        assert_eq!(SFX_SWIM, 0x2B);
    }

    #[test]
    fn help_menu_remembers_cursor_and_endtext_anim_byte_aligned() {
        let assets = load_assets();
        let mut sim = KeenSim::new(&assets);
        sim.display.widescreen = false;
        sim.warp_to_level(&assets, 0, Difficulty::Normal);

        sim.open_help_viewer(&assets, None);
        for _ in 0..2 {
            sim.step(&assets, InputState { down: true, ..Default::default() });
            sim.step(&assets, InputState::default());
        }
        assert!(matches!(sim.state.mode, GameMode::HelpViewer { menu_cursor: 2, .. }));
        sim.step(&assets, InputState { escape: true, ..Default::default() });
        sim.step(&assets, InputState::default());
        assert!(matches!(sim.state.mode, GameMode::WorldMap));

        // Reopening HelpViewer remembers cursor position 2
        sim.open_help_viewer(&assets, None);
        assert!(matches!(sim.state.mode, GameMode::HelpViewer { menu_cursor: 2, .. }));

        // EndText renders animation sprite at byte-aligned ox + 0x128, oy + 0xb8, and Esc advances 1 page (no skip all)
        sim.state.mode = GameMode::HelpViewer {
            article: Some(0),
            menu_cursor: 0,
            page_idx: 0,
            anim_tick: 0,
            is_endtext: true,
            return_to_world: true,
            from_attract: false,
            return_to_panel: false,
            attract_cycle_step: 0,
        };
        let total_pages = crate::attract::parse_help_pages(&assets.ega.end_text).len();
        if total_pages > 1 {
            sim.step(&assets, InputState { escape: true, ..Default::default() });
            assert!(matches!(
                sim.state.mode,
                GameMode::HelpViewer {
                    is_endtext: true,
                    page_idx: 1,
                    ..
                }
            ));
        }
        let mut fb = Vec::new();
        let (w, _h) = render_frame(&sim, &assets, &mut fb);
        let pic = assets.ega.pic_by_chunk(0x2F).unwrap();
        let pal = sim.display.palette.rgba_table();
        let mut saw_aligned = false;
        for r in 0..pic.height as usize {
            for c in 0..pic.width as usize {
                let v = pic.pixels[r * pic.width as usize + c];
                if v != ck4_formats::TRANSPARENT {
                    assert_eq!(px_at(&fb, w, 0x128 + c as i32, 0xb8 + r as i32), pal[(v as usize) & 0x0f]);
                    saw_aligned = true;
                    break;
                }
            }
            if saw_aligned {
                break;
            }
        }
        assert!(saw_aligned);
    }

    #[test]
    fn retry_menu_accepts_pogo_and_world_map_death_shows_retry() {
        let assets = load_assets();
        let mut sim = KeenSim::new(&assets);
        sim.warp_to_level(&assets, 0, Difficulty::Normal);
        sim.state.lives = 2;
        sim.state.playstate = 1;
        sim.step(&assets, InputState::default());

        assert!(
            matches!(sim.state.mode, GameMode::RetryMenu { map_idx: 0, .. }),
            "World map death must show RetryMenu, got {:?}",
            sim.state.mode
        );

        // Pogo button confirms Retry Menu ("Try Again") back to WorldMap
        sim.step(&assets, InputState { pogo: true, ..Default::default() });
        assert!(matches!(sim.state.mode, GameMode::WorldMap));

        // On normal level, release pogo then press pogo to confirm Retry Menu into LevelIntro
        sim.step(&assets, InputState::default());
        sim.warp_to_level(&assets, 1, Difficulty::Normal);
        sim.state.mode = GameMode::RetryMenu {
            map_idx: 1,
            selected: 0,
            blink_tick: 0,
        };
        sim.step(&assets, InputState { pogo: true, ..Default::default() });
        assert!(matches!(sim.state.mode, GameMode::LevelIntro { map_idx: 1, .. }));
    }

    #[test]
    fn council_dialog_three_stages_60_30_30_tics() {
        let assets = load_assets();
        let mut sim = KeenSim::new(&assets);
        sim.warp_to_level(&assets, 1, Difficulty::Normal);
        sim.state.mode = GameMode::PlayingLevel;
        sim.state.playstate = 3;
        sim.step(&assets, InputState::default());

        match &sim.state.mode {
            GameMode::NpcDialog {
                pages,
                lock_ticks,
                ..
            } => {
                assert_eq!(pages.len(), 3);
                assert_eq!(pages[0].wait_tics, 60);
                assert_eq!(pages[1].wait_tics, 30);
                assert_eq!(pages[2].wait_tics, 30);
                assert_eq!(*lock_ticks, 60);
            }
            other => panic!("Expected 3-page Council NpcDialog, got {other:?}"),
        }
    }

    #[test]
    fn scroll_speed_preserves_16bit_shift_wrap() {
        let assets = load_assets();
        let mut sim = KeenSim::new(&assets);
        sim.warp_to_level(&assets, 1, Difficulty::Normal);
        sim.state.mode = GameMode::PlayingLevel;
        sim.state.tics = 3;
        sim.state.origin_y = 0x1000;
        sim.state.scroll_min_y = 0;
        sim.state.scroll_max_y = 0x4000;
        sim.state.camera_lead_y = 0xb0;
        sim.state.objs[0].hitnorth = 1;
        sim.state.objs[0].state = 0x098c;
        sim.state.objs[0].ymove = 0;
        // d8 = origin_y + (0xb0 << 4) = 0x1b00; bottom = 0x1300 gives d4 = 0x800 without hitting bounds clamp
        sim.state.objs[0].bottom = 0x1300;
        sim.state.objs[0].left = sim.state.scroll_min_x + 0x100;
        sim.state.objs[0].right = sim.state.objs[0].left + 0x100;
        sim.state.objs[0].x = sim.state.origin_x + 0xa00;

        let y0 = sim.state.origin_y;
        {
            let mut sounds = Vec::new();
            let mut ctx = SimCtx {
                assets: &assets,
                sounds: &mut sounds,
                cheats: sim.cheats,
                assist: sim.assist,
                display: sim.display,
            };
            crate::worldmap::scroll_screen_side(&mut ctx, &mut sim.state, 0);
        }
        // Without 16-bit wrap, d6 would be 0x30 * 3 = 0x90; with 16-bit wrap, d6 = 0x10
        assert_eq!(y0 - sim.state.origin_y, 0x10);
    }

    #[test]
    fn remove_obj_only_unlinks_without_clearing_active_or_riding_obj() {
        let mut state = crate::world::initial_game_state(&load_assets());
        let idx = crate::obj::get_new_obj(&mut state).expect("free obj");
        state.objs[idx].active = crate::obj::ACTIVE_YES;
        state.riding_obj = Some(idx);

        crate::obj::remove_obj(&mut state, idx);

        assert!(!state.objs[idx].used);
        assert_eq!(state.objs[idx].active, crate::obj::ACTIVE_YES);
        assert_eq!(state.riding_obj, Some(idx));
        assert_ne!(state.objs[1].next, Some(idx));
    }

    #[test]
    fn cheat_helpers_match_c_and_no_clip_disables_wall_clipping() {
        let assets = load_assets();
        let mut sim = KeenSim::new(&assets);
        sim.warp_to_level(&assets, 1, Difficulty::Normal);
        sim.state.mode = GameMode::PlayingLevel;
        sim.state.lives = 3;
        sim.state.score = 0;

        sim.grant_all_cheat_items();
        assert_eq!(sim.state.gems, [99, 99, 99, 99]);
        assert_eq!(sim.state.ammo, 99);
        assert!(sim.state.has_wetsuit);
        assert_eq!(sim.state.score, 3000);
        assert_eq!(sim.state.lives, 3, "F10+I must not force lives = 9");
        assert!(!sim.sound_queue.contains(&SoundEvent::PlaySfx(SFX_EXTRA_LIFE)));

        // F10+E completes current level onto WorldMap WITHOUT incrementing council_rescued
        sim.state.council_rescued = 7;
        sim.complete_current_level(&assets);
        assert_eq!(sim.state.council_rescued, 7);
        assert!(sim.state.completed_levels[1]);
        assert!(matches!(sim.state.mode, GameMode::WorldMap));

        // no_clip sets clipping = 0 and lets Keen move through solid tiles
        sim.warp_to_level(&assets, 1, Difficulty::Normal);
        sim.state.mode = GameMode::PlayingLevel;
        sim.set_cheats(CheatFlags {
            no_clip: true,
            ..Default::default()
        });
        assert_eq!(sim.state.objs[0].clipping, 0);
        sim.step(&assets, InputState::default());
        assert_eq!(sim.state.objs[0].clipping, 0);
    }

    #[test]
    fn high_byte_text_renders_and_measures_as_single_glyph() {
        let assets = load_assets();
        let font = &assets.ega.fonts[0];
        // A Latin-1 char U+0080 (which encodes to 2 UTF-8 bytes 0xC2 0x80 inside &str)
        // must measure identically to single raw byte [0x80].
        assert_eq!(font.measure_str("\u{0080}"), font.measure_bytes(&[0x80]));
        assert_eq!(font.measure_str("\u{00ff}"), font.measure_bytes(&[0xff]));

        // Raw help-page chunks preserve high bytes cleanly as single bytes, never UTF-8 expanded.
        let pages = crate::attract::parse_help_pages(b"^P\n\x80\xff\n^E");
        assert_eq!(pages, vec![b"^P\n\x80\xff\n".to_vec()]);
    }

    #[test]
    fn clip_code_preserves_unsigned_16bit_wrap_semantics() {
        let assets = load_assets();
        let mut sim = KeenSim::new(&assets);
        sim.warp_to_level(&assets, 1, Difficulty::Normal);
        let mut ob = sim.state.objs[0].clone();
        ob.x = 0xfff0;
        ob.left = 0xfff0;
        ob.right = 0x0010;
        ob.y = 0xff80;
        ob.top = 0xff80;
        ob.bottom = 0xff90;
        crate::physics::move_obj_horiz(&mut ob, 0x20);
        assert_eq!(ob.x, 0x0010);
        assert_eq!(ob.left, 0x0010);
        assert_eq!(ob.right, 0x0030);
        assert_eq!(ob.tileleft, 0);

        crate::physics::move_obj_vert(&mut ob, 0x90);
        assert_eq!(ob.y, 0x0010);
        assert_eq!(ob.tiletop, 0);

        // recompute_bounds wraps x/y as u16 so negative offsets wrap to 0xff.. tiles
        ob.x = 0x0010;
        ob.y = 0x0010;
        ob.shapenum = ck4_formats::egagraph::START_SPRITES as i16;
        ob.recompute_bounds(&assets);
        let meta = &assets.ega.sprite_table[0];
        let exp_left = (ob.x as u16).wrapping_add(meta.xl as u16);
        assert_eq!(ob.left, exp_left as i32);
        assert_eq!(ob.tileleft, (exp_left >> 8) as i32);

        // on_screen uses u16 tile comparisons
        sim.state.origin_x = 0x0100;
        sim.state.origin_y = 0x0100;
        ob.tileleft = 0xffff;
        ob.tileright = 0xffff;
        ob.tiletop = 1;
        ob.tilebottom = 1;
        assert!(!crate::physics::on_screen(&sim.state, &ob));
    }

    #[test]
    fn fatal_quit_conditions_record_error_and_halt_instead_of_continuing() {
        let assets = load_assets();

        // 1. get_new_obj when full
        let mut sim = KeenSim::new(&assets);
        sim.warp_to_level(&assets, 1, Difficulty::Normal);
        fn fill_all(state: &mut GameState) {
            while state.objs.len() < crate::obj::MAX_ACTORS {
                crate::obj::get_new_obj(state);
            }
            for o in state.objs.iter_mut().skip(2) {
                o.used = true;
            }
        }
        fill_all(&mut sim.state);
        assert!(crate::obj::get_new_obj(&mut sim.state).is_none());
        assert_eq!(
            sim.fatal_error(),
            Some("GetNewObj: No free spots in objarray!")
        );
        let t_before = sim.state.tick;
        sim.step(&assets, InputState::default());
        assert_eq!(sim.state.tick, t_before, "fatal_error must halt step()");

        // 2. full_clip_to_walls bad obclass
        let mut sim = KeenSim::new(&assets);
        sim.warp_to_level(&assets, 1, Difficulty::Normal);
        sim.state.objs[0].obclass = 999;
        sim.state.clip_xmove = 0;
        sim.state.clip_ymove = 0;
        crate::physics::full_clip_to_walls(&assets, &mut sim.state, 0);
        assert_eq!(sim.fatal_error(), Some("FullClipToWalls: Bad obclass"));

        // 3. bad state 0x0BC32
        let mut sim = KeenSim::new(&assets);
        let mut sounds = Vec::new();
        let mut ctx = SimCtx {
            assets: &assets,
            sounds: &mut sounds,
            cheats: CheatFlags::default(),
            assist: AssistSettings::default(),
            display: DisplayConfig::default(),
        };
        crate::state_machine::dispatch_react(&mut ctx, &mut sim.state, 0, 0x0BC32);
        assert_eq!(sim.fatal_error(), Some("Object with bad state!"));

        // 4. bad keyholder target
        let mut sim = KeenSim::new(&assets);
        sim.warp_to_level(&assets, 1, Difficulty::Normal);
        sim.state.objs[0].tilemidx = 4;
        sim.state.objs[0].tilebottom = 4;
        crate::tile_anim::set_info_at(&mut sim.state, 4, 4, 0x0101); // door (1, 1) < 2
        let mut sounds = Vec::new();
        let mut ctx = SimCtx {
            assets: &assets,
            sounds: &mut sounds,
            cheats: CheatFlags::default(),
            assist: AssistSettings::default(),
            display: DisplayConfig::default(),
        };
        crate::keen::t_place_gem(&mut ctx, &mut sim.state, 0);
        assert_eq!(sim.fatal_error(), Some("Keyholder points to a bad spot!"));

        // 5. remove_obj(0)
        let mut sim = KeenSim::new(&assets);
        crate::obj::remove_obj(&mut sim.state, 0);
        assert_eq!(sim.fatal_error(), Some("RemoveObj: Tried to remove the player!"));

        // 6. spawn_shot bad dir
        let mut sim = KeenSim::new(&assets);
        sim.warp_to_level(&assets, 1, Difficulty::Normal);
        let mut sounds = Vec::new();
        let mut ctx = SimCtx {
            assets: &assets,
            sounds: &mut sounds,
            cheats: CheatFlags::default(),
            assist: AssistSettings::default(),
            display: DisplayConfig::default(),
        };
        crate::worldmap::spawn_shot(&mut ctx, &mut sim.state, 0x1000, 0x1000, 3);
        assert_eq!(sim.fatal_error(), Some("SpawnShot: Bad dir!"));
    }

    #[test]
    fn recompute_bounds_does_not_fabricate_16x16_for_missing_shape() {
        let assets = load_assets();
        let mut ob = crate::obj::Obj::default();
        ob.x = 0x1200;
        ob.y = 0x1400;
        ob.left = 111;
        ob.top = 222;
        ob.right = 333;
        ob.bottom = 444;
        ob.midx = 222;
        ob.tileleft = 5;
        ob.tiletop = 6;
        ob.tileright = 7;
        ob.tilebottom = 8;
        ob.tilemidx = 6;

        ob.shapenum = 0;
        ob.recompute_bounds(&assets);
        assert_eq!((ob.left, ob.top, ob.right, ob.bottom), (111, 222, 333, 444));
        assert_eq!((ob.tileleft, ob.tiletop, ob.tileright, ob.tilebottom), (5, 6, 7, 8));

        ob.shapenum = 9999;
        ob.recompute_sprite_box_only(&assets);
        assert_eq!((ob.left, ob.top, ob.right, ob.bottom, ob.midx), (111, 222, 333, 444, 222));
    }

    #[test]
    fn check_in_tiles_rereads_tile_bounds_mid_scan() {
        let assets = load_assets();
        let mut sim = KeenSim::new(&assets);
        sim.warp_to_level(&assets, 1, Difficulty::Normal);
        sim.state.mode = GameMode::PlayingLevel;

        // Place Keen across (10..=11, 10..=11). Put hazard intile=3 at (10,10) so kill_keen fires
        // on the first cell, shrinking/shifting tilebottom to row 10 so row 11 is NOT visited!
        let mw = sim.state.map_width as usize;
        let hazard_fg = assets
            .maps
            .tile_info
            .fg_intile
            .iter()
            .position(|&v| (v & 0x7f) == 3)
            .unwrap() as u16;
        let drop_fg = assets
            .maps
            .tile_info
            .fg_intile
            .iter()
            .position(|&v| (v & 0x7f) == 4)
            .unwrap() as u16;
        sim.state.fg_plane[10 * mw + 10] = hazard_fg;
        sim.state.fg_plane[11 * mw + 10] = drop_fg;

        sim.state.objs[0].tileleft = 10;
        sim.state.objs[0].tileright = 11;
        sim.state.objs[0].tiletop = 10;
        sim.state.objs[0].tilebottom = 11;
        sim.state.objs[0].x = 10 << 8;
        sim.state.objs[0].y = (9 << 8) + 0x10; // dying sprite puts bottom <= 10 on kill_keen

        let drops_before = sim.state.drops;
        let mut sounds = Vec::new();
        let mut ctx = SimCtx {
            assets: &assets,
            sounds: &mut sounds,
            cheats: CheatFlags::default(),
            assist: AssistSettings::default(),
            display: DisplayConfig::default(),
        };
        crate::keen::check_in_tiles(&mut ctx, &mut sim.state, 0);
        // Death state moved Keen's tilebottom up to 9 or 10 (< 11), so row 11's drop was skipped
        if sim.state.objs[0].tilebottom < 11 {
            assert_eq!(sim.state.drops, drops_before);
        }
    }

    #[test]
    fn out_of_range_bonus_type_is_ignored_in_keen_and_scuba_contact() {
        let assets = load_assets();
        let mut sim = KeenSim::new(&assets);
        sim.warp_to_level(&assets, 1, Difficulty::Normal);
        let bidx = crate::obj::get_new_obj(&mut sim.state).unwrap();
        sim.state.objs[bidx].obclass = crate::obj::CLASS_BONUS_ITEM;

        for bad_temp1 in [-1, 12, 99] {
            sim.state.objs[bidx].obclass = crate::obj::CLASS_BONUS_ITEM;
            sim.state.objs[bidx].temp1 = bad_temp1;
            let score_before = sim.state.score;
            let mut sounds = Vec::new();
            let mut ctx = SimCtx {
                assets: &assets,
                sounds: &mut sounds,
                cheats: CheatFlags::default(),
                assist: AssistSettings::default(),
                display: DisplayConfig::default(),
            };
            crate::keen::c_keen(&mut ctx, &mut sim.state, 0, bidx);
            assert_eq!(sim.state.score, score_before);
            assert!(ctx.sounds.is_empty());
            assert_eq!(sim.state.objs[bidx].obclass, crate::obj::CLASS_BONUS_ITEM);

            crate::worldmap::c_scuba_keen(&mut ctx, &mut sim.state, 0, bidx);
            assert_eq!(sim.state.score, score_before);
            assert!(ctx.sounds.is_empty());
            assert_eq!(sim.state.objs[bidx].obclass, crate::obj::CLASS_BONUS_ITEM);
        }
    }

    #[test]
    fn storedemo_read_think_sets_playstate_8_and_exits_to_title() {
        let assets = load_assets();
        let mut sim = KeenSim::new(&assets);
        sim.warp_to_level(&assets, 1, Difficulty::Normal);
        sim.state.mode = GameMode::PlayingLevel;
        sim.state.storedemo = true;
        let read_state = assets
            .exe
            .states
            .values()
            .find(|s| s.think_addr == 0x0C1CC && s.progress >= 2)
            .expect("KeenReadThink state in EXE")
            .offset;
        sim.state.objs[0].state = read_state;
        sim.state.objs[0].ticcount = 0;
        sim.step(&assets, InputState::default());
        assert!(matches!(sim.state.mode, GameMode::TitleScreen { .. }));
    }

    #[test]
    fn border_scroll_blocks_registered_and_update_camera_center_has_no_final_clamp() {
        let assets = load_assets();
        let mut sim = KeenSim::new(&assets);
        sim.warp_to_level(&assets, 1, Difficulty::Normal);
        let mw = sim.state.map_width as i32;
        let mh = sim.state.map_height as i32;
        assert_eq!(&sim.state.scroll_blocks_y[..2], &[1, mh - 2]);
        assert_eq!(&sim.state.scroll_blocks_x[..2], &[1, mw - 2]);

        // If a scroll block adjusts ox past scroll_max_x on a tiny/block-tight map, update_camera_center keeps it
        sim.state.scroll_min_x = 2 << 8;
        sim.state.scroll_max_x = 10 << 8;
        sim.state.scroll_blocks_x = vec![15];
        sim.state.objs[0].x = 18 << 8;
        crate::worldmap::update_camera_center(&assets, &mut sim.state, 0);
        // ox starts clamped to 10<<8; edge=15 is in [10..=20] (specifically 10..=10+10), so ox=(15+1)<<8=16<<8
        assert_eq!(sim.state.origin_x, 16 << 8);
    }

    #[test]
    fn spawn_flag_uses_active_yes_not_active_always() {
        let assets = load_assets();
        let mut sim = KeenSim::new(&assets);
        sim.warp_to_level(&assets, 0, Difficulty::Normal);
        crate::worldmap::spawn_flag(&assets, &mut sim.state, 10, 10);
        let flag = sim.state.objs.last().unwrap();
        assert_eq!(flag.obclass, crate::obj::CLASS_WORLD_FLAG);
        assert_eq!(flag.active, crate::obj::ACTIVE_YES);
    }

    #[test]
    fn check_enter_level_last_matching_tile_wins() {
        let assets = load_assets();
        let mut sim = KeenSim::new(&assets);
        sim.warp_to_level(&assets, 0, Difficulty::Normal);
        let mw = sim.state.map_width as usize;
        sim.state.info_plane[10 * mw + 10] = 0xc001;
        sim.state.info_plane[10 * mw + 11] = 0xc002;
        sim.state.objs[0].tileleft = 10;
        sim.state.objs[0].tileright = 11;
        sim.state.objs[0].tiletop = 10;
        sim.state.objs[0].tilebottom = 10;
        sim.state.ctrl.button0_jump = true;
        let mut sounds = Vec::new();
        let mut ctx = SimCtx {
            assets: &assets,
            sounds: &mut sounds,
            cheats: CheatFlags::default(),
            assist: AssistSettings::default(),
            display: DisplayConfig::default(),
        };
        crate::worldmap::check_enter_level(&mut ctx, &mut sim.state, 0);
        assert_eq!(sim.state.hovered_world_level, Some(2));
        assert_eq!(sim.state.playstate, 2);
        assert!(sounds.contains(&SoundEvent::PlaySfx(12)));
    }

    #[test]
    fn c_scuba_keen_council_contact_does_not_play_extra_0x1f() {
        let assets = load_assets();
        let mut sim = KeenSim::new(&assets);
        sim.warp_to_level(&assets, 17, Difficulty::Normal);
        let cidx = crate::obj::get_new_obj(&mut sim.state).unwrap();
        sim.state.objs[cidx].obclass = crate::obj::CLASS_COUNCIL_MEMBER;
        let mut sounds = Vec::new();
        let mut ctx = SimCtx {
            assets: &assets,
            sounds: &mut sounds,
            cheats: CheatFlags::default(),
            assist: AssistSettings::default(),
            display: DisplayConfig::default(),
        };
        crate::worldmap::c_scuba_keen(&mut ctx, &mut sim.state, 0, cidx);
        assert_eq!(sim.state.playstate, 3);
        assert!(!sounds.contains(&SoundEvent::PlaySfx(0x1f)));
    }

    #[test]
    fn god_mode_still_requires_wetsuit_and_consumes_ammo() {
        let assets = load_assets();
        let mut sim = KeenSim::new(&assets);
        sim.warp_to_level(&assets, 0, Difficulty::Normal);
        sim.state.has_wetsuit = false;
        sim.state.ammo = 5;
        let water_fg = assets
            .maps
            .tile_info
            .fg_intile
            .iter()
            .position(|&v| (0x0b..=0x0e).contains(&v))
            .unwrap() as u16;
        let mw = sim.state.map_width as usize;
        sim.state.fg_plane[10 * mw + 10] = water_fg;
        sim.state.objs[0].tilemidx = 10;
        sim.state.objs[0].top = 10 << 8;
        sim.state.objs[0].bottom = 10 << 8;
        sim.state.objs[0].temp3 = 0;

        let mut sounds = Vec::new();
        let mut ctx = SimCtx {
            assets: &assets,
            sounds: &mut sounds,
            cheats: CheatFlags {
                god_mode: true,
                ..Default::default()
            },
            assist: AssistSettings::default(),
            display: DisplayConfig::default(),
        };
        crate::worldmap::check_map_water(&mut ctx, &mut sim.state, 0);
        assert!(sim.state.pending_dialog.is_some());

        crate::worldmap::spawn_shot(&mut ctx, &mut sim.state, 0x1000, 0x1000, 2);
        assert_eq!(sim.state.ammo, 4);
    }

    #[test]
    fn shot_and_bubble_on_full_table_still_play_sfx_and_advance_rng() {
        let assets = load_assets();
        let mut sim = KeenSim::new(&assets);
        sim.warp_to_level(&assets, 1, Difficulty::Normal);
        while sim.state.objs.len() < crate::obj::MAX_ACTORS {
            crate::obj::get_new_obj(&mut sim.state);
        }
        for o in sim.state.objs.iter_mut().skip(2) {
            o.used = true;
        }
        sim.state.ammo = 5;
        let mut sounds = Vec::new();
        let mut ctx = SimCtx {
            assets: &assets,
            sounds: &mut sounds,
            cheats: CheatFlags::default(),
            assist: AssistSettings::default(),
            display: DisplayConfig::default(),
        };
        crate::worldmap::spawn_shot(&mut ctx, &mut sim.state, 0x1000, 0x1000, 2);
        assert!(sim.fatal_error().is_none());
        assert_eq!(sim.state.ammo, 4);
        assert!(ctx.sounds.contains(&SoundEvent::PlaySfx(4)));

        ctx.sounds.clear();
        let rnd_before = sim.state.rnd_index;
        sim.state.objs[0].temp4 = 0x40;
        sim.state.clip_xmove = 0;
        sim.state.clip_ymove = 0;
        crate::worldmap::t_scuba_idle(&mut ctx, &mut sim.state, 0);
        assert!(sim.fatal_error().is_none());
        assert_ne!(sim.state.rnd_index, rnd_before);
        assert!(ctx.sounds.contains(&SoundEvent::PlaySfx(0x24)));
    }

    #[test]
    fn demo_world_map_runs_scan_world_flags_and_water_check() {
        let assets = load_assets();
        let mut sim = KeenSim::new(&assets);
        sim.state.completed_levels[1] = true;
        crate::world::load_map(&assets, &mut sim.state, 0, true, false);
        assert!(sim
            .state
            .objs
            .iter()
            .any(|o| o.used && o.obclass == crate::obj::CLASS_WORLD_FLAG));

        // Stepping a demo on world map over a water tile invokes check_map_water
        sim.state.mode = GameMode::DemoPlayback {
            demo_idx: 0,
            offset: 0,
            count_left: 0,
            current_byte: 0,
            phase: 0,
            demo_done: false,
            cycle_step: 1,
        };
        let water_fg = assets
            .maps
            .tile_info
            .fg_intile
            .iter()
            .position(|&v| (0x0b..=0x0e).contains(&v))
            .unwrap() as u16;
        let mw = sim.state.map_width as usize;
        let ob = &sim.state.objs[0];
        let tx = ob.tilemidx as usize;
        let ty = ((ob.top + ((ob.bottom - ob.top) >> 1)) >> 8) as usize;
        sim.state.fg_plane[ty * mw + tx] = water_fg;
        sim.state.objs[0].temp3 = 0;
        sim.state.has_wetsuit = false;
        let mut sounds = Vec::new();
        let mut ctx = SimCtx {
            assets: &assets,
            sounds: &mut sounds,
            cheats: CheatFlags::default(),
            assist: AssistSettings::default(),
            display: DisplayConfig::default(),
        };
        sim.step_play_loop(&mut ctx);
        assert!(sounds.contains(&SoundEvent::PlaySfx(0x0e)));
    }

    #[test]
    fn t_flag_arc_checks_temp1_not_temp3() {
        let assets = load_assets();
        let mut sim = KeenSim::new(&assets);
        sim.warp_to_level(&assets, 0, Difficulty::Normal);
        let fidx = crate::obj::get_new_obj(&mut sim.state).unwrap();
        sim.state.objs[fidx].temp3 = 4;
        sim.state.objs[fidx].temp1 = 0;
        let mut sounds = Vec::new();
        let mut ctx = SimCtx {
            assets: &assets,
            sounds: &mut sounds,
            cheats: CheatFlags::default(),
            assist: AssistSettings::default(),
            display: DisplayConfig::default(),
        };
        crate::worldmap::t_flag_arc(&mut ctx, &mut sim.state, fidx);
        assert!(ctx.sounds.contains(&SoundEvent::PlaySfx(0x2b)));

        ctx.sounds.clear();
        sim.state.objs[fidx].temp1 = 10;
        crate::worldmap::t_flag_arc(&mut ctx, &mut sim.state, fidx);
        assert!(ctx.sounds.is_empty());
    }

    #[test]
    fn spawn_map_keen_uses_unsigned_division_below_0x1400() {
        let assets = load_assets();
        let mut sim = KeenSim::new(&assets);
        sim.warp_to_level(&assets, 0, Difficulty::Normal);
        sim.state.playstate = 7;
        sim.state.world_x = 0x1000;
        sim.state.world_y = 0x3800; // > 0x3700 wraps to 0xff00 unsigned
        crate::worldmap::spawn_map_keen(&assets, &mut sim.state, 0, 0);
        let expected_yspeed =
            ((0x3700u16.wrapping_sub(0x3800u16) / 0x118u16).wrapping_add(1)) as i16 as i32;
        assert_eq!(sim.state.objs[0].yspeed, expected_yspeed);
        assert!(expected_yspeed > 0);
    }

    #[test]
    fn bird_dopefish_and_schoolfish_never_rewrite_xdir_via_accelerate_xv() {
        let assets = load_assets();
        let mut sim = KeenSim::new(&assets);
        sim.warp_to_level(&assets, 1, Difficulty::Normal);
        sim.state.lasttimecount = 2;
        sim.state.tics = 2;

        // With `xdir = 2` and `xspeed` crossing 0 (`-1 -> +1`), `accelerate_x` would
        // rewrite `xdir` to `1`, whereas `accelerate_xv` never touches `xdir`.
        let bidx = crate::obj::get_new_obj(&mut sim.state).unwrap();
        sim.state.objs[bidx].temp1 = 1;
        sim.state.objs[bidx].xdir = 2;
        sim.state.objs[bidx].xspeed = -1;
        sim.state.clip_xmove = 0;
        sim.state.clip_ymove = 0;
        crate::actors_mod10::t_bird_fly(&mut sim.state, bidx);
        assert_eq!(sim.state.objs[bidx].xspeed, 1);
        assert_eq!(
            sim.state.objs[bidx].xdir, 2,
            "t_bird_fly must use accelerate_xv and never rewrite xdir"
        );

        let didx = crate::obj::get_new_obj(&mut sim.state).unwrap();
        sim.state.objs[didx].temp1 = 1;
        sim.state.objs[didx].xdir = 2;
        sim.state.objs[didx].xspeed = -1;
        sim.state.clip_xmove = 0;
        sim.state.clip_ymove = 0;
        crate::actors_mod12::t_dopefish_swim(&mut sim.state, didx);
        assert_eq!(sim.state.objs[didx].xdir, 2);

        let sidx = crate::obj::get_new_obj(&mut sim.state).unwrap();
        sim.state.objs[sidx].temp1 = 1;
        sim.state.objs[sidx].xdir = 2;
        sim.state.objs[sidx].xspeed = -1;
        sim.state.clip_xmove = 0;
        sim.state.clip_ymove = 0;
        crate::actors_mod12::t_schoolfish_swim(&mut sim.state, sidx);
        assert_eq!(sim.state.objs[sidx].xdir, 2);
    }

    #[test]
    fn bubble_think_assigns_move_instead_of_accumulating() {
        let assets = load_assets();
        let mut sim = KeenSim::new(&assets);
        sim.warp_to_level(&assets, 1, Difficulty::Normal);
        sim.state.tics = 3;
        let idx = crate::obj::get_new_obj(&mut sim.state).unwrap();
        sim.state.objs[idx].y = 0x500;
        sim.state.objs[idx].xspeed = 4;
        sim.state.objs[idx].yspeed = -20;
        sim.state.clip_xmove = 99;
        sim.state.clip_ymove = -77;
        crate::actors_mod12::t_keen_eaten(&assets, &mut sim.state, idx);
        assert_eq!(sim.state.clip_xmove, 12);
        assert_eq!(sim.state.clip_ymove, -60);
    }

    #[test]
    fn platform_mine_and_dart_spawns_have_no_default_arm() {
        let assets = load_assets();
        let mut sim = KeenSim::new(&assets);
        sim.warp_to_level(&assets, 1, Difficulty::Normal);

        crate::actors_mod11::spawn_moving_platform(&assets, &mut sim.state, 5, 6, 3);
        let p3 = sim.state.last_obj.unwrap();
        assert_eq!((sim.state.objs[p3].xdir, sim.state.objs[p3].ydir), (-1, 0));

        crate::actors_mod11::spawn_moving_platform(&assets, &mut sim.state, 5, 6, 99);
        let p99 = sim.state.last_obj.unwrap();
        assert_eq!((sim.state.objs[p99].xdir, sim.state.objs[p99].ydir), (0, 0));

        crate::actors_mod12::spawn_mine(&assets, &mut sim.state, 5, 6, 3);
        let m3 = sim.state.last_obj.unwrap();
        assert_eq!((sim.state.objs[m3].xdir, sim.state.objs[m3].ydir), (-1, 0));

        crate::actors_mod12::spawn_mine(&assets, &mut sim.state, 5, 6, 99);
        let m99 = sim.state.last_obj.unwrap();
        assert_eq!((sim.state.objs[m99].xdir, sim.state.objs[m99].ydir), (0, 0));

        crate::actors_mod12::spawn_dart_gun(&assets, &mut sim.state, 5, 6, 3);
        let dg3 = sim.state.last_obj.unwrap();
        assert_eq!(sim.state.objs[dg3].x, (5 << 8) - 0x30);
        assert_eq!(sim.state.objs[dg3].y, (6 << 8) + 0x70);
        assert_eq!(sim.state.objs[dg3].shapenum, 0x182);

        crate::actors_mod12::spawn_dart_gun(&assets, &mut sim.state, 5, 6, 99);
        let dg99 = sim.state.last_obj.unwrap();
        assert_eq!(sim.state.objs[dg99].x, 5 << 8);
        assert_eq!(sim.state.objs[dg99].y, 6 << 8);
        assert_eq!(sim.state.objs[dg99].shapenum, 0);

        let mut sounds = Vec::new();
        let mut ctx = SimCtx {
            assets: &assets,
            sounds: &mut sounds,
            cheats: CheatFlags::default(),
            assist: AssistSettings::default(),
            display: DisplayConfig::default(),
        };
        crate::actors_mod12::t_dart_gun(&mut ctx, &mut sim.state, dg99);
        let d99 = sim.state.last_obj.unwrap();
        assert_eq!(sim.state.objs[d99].state, 0);
        assert!(sounds.contains(&SoundEvent::PlaySfx(0x29)));
    }

    #[test]
    fn r_platform_move_leaves_exhaust_sprites_alone_when_stationary() {
        let assets = load_assets();
        let mut sim = KeenSim::new(&assets);
        sim.warp_to_level(&assets, 1, Difficulty::Normal);
        let idx = crate::obj::get_new_obj(&mut sim.state).unwrap();
        sim.state.lasttimecount = 0; // blink == 0
        sim.state.objs[idx].xdir = 0;
        sim.state.objs[idx].ydir = 0;
        let sentinel = crate::obj::ExtraSprite {
            x: 123,
            y: 456,
            shapenum: 0x1E5,
            priority: 1,
        };
        sim.state.objs[idx].extra_sprite = Some(sentinel);
        sim.state.objs[idx].extra_sprite2 = Some(sentinel);

        crate::actors_mod11::r_platform_move(&mut sim.state, idx);
        assert_eq!(
            sim.state.objs[idx].extra_sprite.map(|e| (e.x, e.y, e.shapenum, e.priority)),
            Some((123, 456, 0x1E5, 1))
        );
        assert_eq!(
            sim.state.objs[idx].extra_sprite2.map(|e| (e.x, e.y, e.shapenum, e.priority)),
            Some((123, 456, 0x1E5, 1))
        );

        sim.state.objs[idx].ydir = 1;
        crate::actors_mod11::r_platform_move(&mut sim.state, idx);
        assert!(sim.state.objs[idx].extra_sprite.is_none());
        assert!(sim.state.objs[idx].extra_sprite2.is_none());
    }

    #[test]
    fn drop_platform_uses_unsigned_16bit_comparisons() {
        let assets = load_assets();
        let mut sim = KeenSim::new(&assets);
        sim.warp_to_level(&assets, 1, Difficulty::Normal);
        sim.state.tics = 1;
        let idx = crate::obj::get_new_obj(&mut sim.state).unwrap();
        sim.state.objs[idx].state = 0x3188;
        sim.state.objs[idx].y = 0x1000;
        sim.state.objs[idx].temp1 = 0x1100; // ob.y + 0x10 - temp1 wraps to 0xFF10u16 >= 0x80
        sim.state.riding_obj = Some(idx);
        sim.state.clip_xmove = 0;
        sim.state.clip_ymove = 0;
        crate::actors_mod11::t_drop_plat_wait(&mut sim.state, idx);
        assert_eq!(sim.state.objs[idx].state, 0x31A6);

        sim.state.riding_obj = None;
        sim.state.objs[idx].state = 0x31C4;
        sim.state.objs[idx].y = 0x9000; // > 0x7FFF (negative in i16), > 0x1000 in u16
        sim.state.objs[idx].temp1 = 0x1000;
        sim.state.clip_xmove = 0;
        sim.state.clip_ymove = 0;
        crate::actors_mod11::t_drop_plat_rise(&mut sim.state, idx);
        assert_eq!(sim.state.objs[idx].state, 0x31C4);
    }

    #[test]
    fn c_inchworm_compares_low_16_bits_of_lasttimecount() {
        let assets = load_assets();
        let mut sim = KeenSim::new(&assets);
        sim.warp_to_level(&assets, 1, Difficulty::Normal);
        let a = crate::obj::get_new_obj(&mut sim.state).unwrap();
        let b = crate::obj::get_new_obj(&mut sim.state).unwrap();
        sim.state.objs[a].obclass = crate::obj::CLASS_INCHWORM;
        sim.state.objs[b].obclass = crate::obj::CLASS_INCHWORM;
        sim.state.objs[a].temp1 = 5;
        sim.state.objs[a].temp2 = 4;
        sim.state.lasttimecount = 0x0001_0005;
        let mut sounds = Vec::new();
        let mut ctx = SimCtx {
            assets: &assets,
            sounds: &mut sounds,
            cheats: CheatFlags::default(),
            assist: AssistSettings::default(),
            display: DisplayConfig::default(),
        };
        crate::actors_mod11::c_inchworm(&mut ctx, &mut sim.state, a, b);
        assert_eq!(sim.state.objs[a].temp2, 5);
    }

    #[test]
    fn berkeloid_body_draws_at_literal_priority_0() {
        let assets = load_assets();
        let mut sim = KeenSim::new(&assets);
        sim.display.widescreen = false;
        let pal = sim.display.palette.rgba_table();
        sim.warp_to_level(&assets, 1, Difficulty::Normal);
        sim.state.mode = GameMode::PlayingLevel;

        // Clear all objs except Keen, then spawn a Berkeloid body (state 0x2AF8 has priority=2, react=0x11362)
        // and place Keen at priority=1 at the exact same pixel. Because Berkeloid body draws at literal
        // priority 0, Keen (priority 1) must draw on top of Berkeloid.
        crate::actors_mod11::spawn_berkeloid(&assets, &mut sim.state, 12, 12);
        let bidx = sim.state.last_obj.unwrap();
        assert_eq!(sim.state.objs[bidx].priority, 2);

        let bshape = sim.state.objs[bidx].shapenum;
        let bspr = assets.ega.sprite_by_chunk(bshape as usize).unwrap();
        let kshape = sim.state.objs[0].shapenum;
        let kspr = assets.ega.sprite_by_chunk(kshape as usize).unwrap();

        sim.state.objs[0].priority = 1;
        sim.state.objs[0].active = crate::obj::ACTIVE_YES;
        sim.state.objs[bidx].active = crate::obj::ACTIVE_YES;
        sim.state.objs[bidx].temp1 = 0;

        let target_x = (sim.state.origin_x >> 4) + 128;
        let target_y = (sim.state.origin_y >> 4) + 96;
        sim.state.objs[0].x = (target_x - kspr.meta.orgx as i32) << 4;
        sim.state.objs[0].y = (target_y - kspr.meta.orgy as i32) << 4;
        sim.state.objs[bidx].x = (target_x - bspr.meta.orgx as i32) << 4;
        sim.state.objs[bidx].y = (target_y - bspr.meta.orgy as i32) << 4;

        let mut fb = Vec::new();
        let (w, _) = render_frame(&sim, &assets, &mut fb);

        let mut checked = false;
        let max_r = kspr.bitmap.height.min(bspr.bitmap.height) as usize;
        let max_c = kspr.bitmap.width.min(bspr.bitmap.width) as usize;
        for r in 0..max_r {
            for c in 0..max_c {
                let ck = kspr.bitmap.pixels[r * kspr.bitmap.width as usize + c];
                let cb = bspr.bitmap.pixels[r * bspr.bitmap.width as usize + c];
                if ck != ck4_formats::TRANSPARENT && cb != ck4_formats::TRANSPARENT && ck != cb {
                    let sx = target_x + c as i32 - (sim.state.origin_x >> 4);
                    let sy = target_y + r as i32 - (sim.state.origin_y >> 4);
                    assert_eq!(
                        px_at(&fb, w, sx, sy),
                        pal[(ck as usize) & 0x0f],
                        "Priority-1 Keen must draw over Berkeloid body (literal priority 0)"
                    );
                    checked = true;
                    break;
                }
            }
            if checked {
                break;
            }
        }
        assert!(checked, "Expected overlapping differing pixel between Keen and Berkeloid");
    }

    #[test]
    fn t_dopefish_eat_tracks_unlinked_target_without_stale_guard() {
        let assets = load_assets();
        let mut sim = KeenSim::new(&assets);
        sim.warp_to_level(&assets, 1, Difficulty::Normal);
        sim.state.tics = 1;
        let didx = crate::obj::get_new_obj(&mut sim.state).unwrap();
        let fidx = crate::obj::get_new_obj(&mut sim.state).unwrap();

        sim.state.objs[fidx].y = 0x1000;
        sim.state.objs[fidx].right = 0x1200;
        sim.state.objs[fidx].used = false; // unlinked stale slot

        sim.state.objs[didx].state = 0x35FC;
        sim.state.objs[didx].temp4 = fidx as i32;
        sim.state.objs[didx].xdir = 1;
        sim.state.objs[didx].y = 0x0E00;
        sim.state.objs[didx].right = 0x1000;

        let mut sounds = Vec::new();
        let mut ctx = SimCtx {
            assets: &assets,
            sounds: &mut sounds,
            cheats: CheatFlags::default(),
            assist: AssistSettings::default(),
            display: DisplayConfig::default(),
        };
        sim.state.clip_xmove = 0;
        sim.state.clip_ymove = 0;
        crate::actors_mod12::t_dopefish_eat(&mut ctx, &mut sim.state, didx);
        assert_eq!(sim.state.objs[didx].state, 0x35FC);
        assert_eq!(sim.state.clip_xmove, 0x20);
        assert_eq!(sim.state.clip_ymove, 0x20);
    }

    #[test]
    fn c_wetsuit_completes_demo_and_shows_thumbs_up_in_game() {
        let assets = load_assets();
        let mut sim = KeenSim::new(&assets);
        sim.warp_to_level(&assets, 17, Difficulty::Normal);
        sim.state.objs[0].hitnorth = 1;
        sim.state.is_demo = true;
        sim.state.mode = GameMode::DemoPlayback {
            demo_idx: 0,
            offset: 0,
            count_left: 1,
            current_byte: 0,
            phase: 1,
            demo_done: false,
            cycle_step: 1,
        };
        sim.state.playstate = 0;

        let widx = crate::obj::get_new_obj(&mut sim.state).unwrap();
        let mut sounds = Vec::new();
        {
            let mut ctx = SimCtx {
                assets: &assets,
                sounds: &mut sounds,
                cheats: CheatFlags::default(),
                assist: AssistSettings::default(),
                display: DisplayConfig::default(),
            };
            crate::actors_mod12::c_wetsuit(&mut ctx, &mut sim.state, widx, 0);
            assert!(sim.state.has_wetsuit);
            assert_eq!(sim.state.playstate, 2);
            assert!(
                sim.state.pending_dialog.is_some(),
                "C shows wetsuit dialog unconditionally even in demo mode"
            );

            sim.step_play_loop(&mut ctx);
            assert_eq!(sim.state.playstate, 0);
            assert!(matches!(
                sim.state.mode,
                GameMode::NpcDialog {
                    outcome: DialogOutcome::AdvanceAttract { cycle_step: 1 },
                    ..
                }
            ));
        }

        // Dismissing both pages in demo mode advances the attract cycle (cycle_step 1 -> StarWarsCrawl)
        for _ in 0..35 {
            sim.step(&assets, InputState::default());
        }
        sim.step(&assets, InputState { enter: true, any_key: true, ..Default::default() });
        for _ in 0..35 {
            sim.step(&assets, InputState::default());
        }
        sim.step(&assets, InputState { enter: true, any_key: true, ..Default::default() });
        assert!(matches!(sim.state.mode, GameMode::StarWarsCrawl { .. }));

        // Non-demo: queues 2-page dialog even when panel_two_button_firing is enabled
        sim.warp_to_level(&assets, 17, Difficulty::Normal);
        sim.state.objs[0].hitnorth = 1;
        sim.state.is_demo = false;
        sim.panel_two_button_firing = true;
        sim.state.playstate = 0;
        sim.state.mode = GameMode::PlayingLevel;
        let widx2 = crate::obj::get_new_obj(&mut sim.state).unwrap();
        let mut sounds2 = Vec::new();
        let mut ctx2 = SimCtx {
            assets: &assets,
            sounds: &mut sounds2,
            cheats: CheatFlags::default(),
            assist: AssistSettings::default(),
            display: DisplayConfig::default(),
        };
        crate::actors_mod12::c_wetsuit(&mut ctx2, &mut sim.state, widx2, 0);
        assert_eq!(sim.state.playstate, 2);
        let pages = &sim.state.pending_dialog.as_ref().unwrap().0;
        assert_eq!(pages.len(), 2);
        assert_eq!(pages[0].speaker, DialogSpeaker::KeenNormal);
        assert_eq!(pages[1].speaker, DialogSpeaker::KeenThumbsUp);

        sim.step_play_loop(&mut ctx2);
        assert_eq!(sim.state.playstate, 0);
        assert!(matches!(sim.state.mode, GameMode::NpcDialog { .. }));
    }

    #[test]
    fn spawn_bonus_leaves_active_yes_and_does_not_clamp_kind() {
        let assets = load_assets();
        let mut sim = KeenSim::new(&assets);
        sim.warp_to_level(&assets, 1, Difficulty::Normal);

        crate::actors_mod10::spawn_bonus(&assets, &mut sim.state, 5, 6, 0);
        let b0 = sim.state.last_obj.unwrap();
        assert_eq!(sim.state.objs[b0].active, crate::obj::ACTIVE_YES);

        crate::actors_mod10::spawn_bonus(&assets, &mut sim.state, 5, 6, 999);
        let b999 = sim.state.last_obj.unwrap();
        assert_eq!(sim.state.objs[b999].active, crate::obj::ACTIVE_YES);
        assert_ne!(sim.state.objs[b999].temp2, *assets.exe.bonus_base_spr.last().unwrap() as i32);
    }

    #[test]
    fn status_screen_number_overflow_prints_last_n_digits() {
        let assets = load_assets();
        let mut sim = KeenSim::new(&assets);
        sim.display.widescreen = false;
        let pal = sim.display.palette.rgba_table();
        sim.warp_to_level(&assets, 1, Difficulty::Normal);
        sim.state.ammo = 1234; // width 3 -> "234"
        sim.state.lives = 123; // width 2 -> "23"
        sim.state.mode = GameMode::StatusScreen {
            scroll_y: 0,
            closing: false,
            return_to_world: false,
        };

        let mut fb = Vec::new();
        let (w, _) = render_frame(&sim, &assets, &mut fb);

        for (slot, expected_digit) in [(0usize, 2usize), (1, 3), (2, 4)] {
            let t = &assets.ega.tile8[0x2A + expected_digit];
            let dx = 0xD8 + (slot as i32) * 8;
            let dy = 0x70;
            for row in 0..8 {
                for col in 0..8 {
                    let c = t[row * 8 + col] as usize;
                    assert_eq!(
                        px_at(&fb, w, dx + col as i32, dy + row as i32),
                        pal[c & 0x0f],
                        "AMMO overflow slot {slot} should match last-3 digit {expected_digit}"
                    );
                }
            }
        }

        for (slot, expected_digit) in [(0usize, 2usize), (1, 3)] {
            let t = &assets.ega.tile8[0x2A + expected_digit];
            let dx = 0x80 + (slot as i32) * 8;
            let dy = 0x80;
            for row in 0..8 {
                for col in 0..8 {
                    let c = t[row * 8 + col] as usize;
                    assert_eq!(
                        px_at(&fb, w, dx + col as i32, dy + row as i32),
                        pal[c & 0x0f],
                        "KEENS overflow slot {slot} should match last-2 digit {expected_digit}"
                    );
                }
            }
        }
    }

    #[test]
    fn high_scores_text_is_xored_onto_background() {
        let assets = load_assets();
        let mut sim = KeenSim::new(&assets);
        sim.display.widescreen = false;
        let pal = sim.display.palette.rgba_table();
        sim.open_high_scores(&assets);

        // Pick a non-empty background tile so pixels behind row 0's name at (0x18, 0x33) are non-black.
        let bg_tile_id = assets
            .ega
            .tile16
            .iter()
            .position(|t| t.iter().all(|&c| c != 0))
            .unwrap_or_else(|| {
                assets
                    .ega
                    .tile16
                    .iter()
                    .position(|t| t.iter().filter(|&&c| c != 0).count() > 200)
                    .unwrap()
            }) as u16;
        sim.state.bg_plane.fill(bg_tile_id);
        sim.state.fg_plane.fill(0);
        for ob in &mut sim.state.objs {
            ob.used = false;
        }
        for e in &mut sim.state.high_scores {
            e.name.clear();
            e.completed = 0;
        }

        let mut fb_bg = Vec::new();
        let (w, _) = render_frame(&sim, &assets, &mut fb_bg);

        sim.state.high_scores[0].name = "A".to_string();
        let mut fb_text = Vec::new();
        render_frame(&sim, &assets, &mut fb_text);

        let font = assets.ega.fonts.first().unwrap();
        let code = b'A' as usize;
        let gw = font.widths[code] as usize;
        let loc = font.locations[code] as usize;
        let rb = gw.div_ceil(8);
        let mut checked = false;
        'outer: for row in 0..font.height as usize {
            for s in 0..rb {
                let b = font.raw_data[loc + row * rb + s];
                let max_bit = 8.min(gw.saturating_sub(s * 8));
                for bit in 0..max_bit {
                    if (b & (0x80 >> bit)) != 0 {
                        let px = 0x18 + (s * 8 + bit) as i32;
                        let py = 0x33 + row as i32;
                        let bg_px = px_at(&fb_bg, w, px, py);
                        let bg_idx = pal.iter().position(|c| *c == bg_px).unwrap();
                        if bg_idx != 0 && bg_idx != 15 {
                            assert_eq!(
                                px_at(&fb_text, w, px, py),
                                pal[bg_idx ^ 0x0f],
                                "High-score glyph pixel must XOR onto background index {bg_idx}"
                            );
                            checked = true;
                            break 'outer;
                        }
                    }
                }
            }
        }
        assert!(checked, "Expected non-black/non-white pixel under glyph 'A'");
    }

    #[test]
    fn palette_fades_follow_id_vw_four_level_ega_tables() {
        let base = ck4_formats::PalettePreset::Ega.rgba_table();
        let l0 = crate::renderer::fade_palette(ck4_formats::PalettePreset::Ega, 0);
        let l1 = crate::renderer::fade_palette(ck4_formats::PalettePreset::Ega, 1);
        let l2 = crate::renderer::fade_palette(ck4_formats::PalettePreset::Ega, 2);
        let l3 = crate::renderer::fade_palette(ck4_formats::PalettePreset::Ega, 3);

        for i in 0..16 {
            assert_eq!(l0[i], base[0]);
            if i <= 8 {
                assert_eq!(l1[i], base[0]);
            } else {
                assert_eq!(l1[i], base[i - 8]);
            }
            if i <= 7 {
                assert_eq!(l2[i], base[0]);
            } else {
                assert_eq!(l2[i], base[i]);
            }
            assert_eq!(l3[i], base[i]);
        }

        let assets = load_assets();
        let mut sim = KeenSim::new(&assets);
        sim.warp_to_level(&assets, 1, Difficulty::Normal);
        assert_eq!(sim.state.fade_level, 3);

        // Skipping LevelIntro triggers fade-in (0 -> 1 -> 2 -> 3 across 18 tics)
        sim.step(
            &assets,
            InputState {
                start_confirm: true,
                ..Default::default()
            },
        );
        assert!(matches!(sim.state.mode, GameMode::PlayingLevel));
        assert_eq!(sim.state.fade_level, 0);
        let mut fb0 = Vec::new();
        render_frame(&sim, &assets, &mut fb0);
        assert!(
            fb0.chunks_exact(4).all(|p| p == base[0]),
            "fade_level 0 must render all black"
        );

        for _ in 0..6 {
            sim.step(&assets, InputState::default());
        }
        assert_eq!(sim.state.fade_level, 1);
        for _ in 0..6 {
            sim.step(&assets, InputState::default());
        }
        assert_eq!(sim.state.fade_level, 2);
        for _ in 0..6 {
            sim.step(&assets, InputState::default());
        }
        assert_eq!(sim.state.fade_level, 3);
        assert_eq!(sim.state.fade_dir, 0);

        // LevelIntro fades out over its final 18 tics
        sim.warp_to_level(&assets, 1, Difficulty::Normal);
        for _ in 0..52 {
            sim.step(&assets, InputState::default());
        }
        assert_eq!(sim.state.fade_level, 2);
        for _ in 0..12 {
            sim.step(&assets, InputState::default());
        }
        assert_eq!(sim.state.fade_level, 0);
    }

    #[test]
    fn terminator_dissolve_uses_fill_color_0_not_3() {
        let assets = load_assets();
        let mut sim = KeenSim::new(&assets);
        sim.display.widescreen = true;
        let pal = sim.display.palette.rgba_table();
        sim.state.mode = GameMode::TerminatorIntro {
            phase: TerminatorPhase::Dissolve { step: 0, hold: 0 },
            cycle_step: 0,
        };
        let mut fb = Vec::new();
        let (w, _) = render_frame(&sim, &assets, &mut fb);
        assert_eq!(px_at(&fb, w, 0, 0), pal[0]);
        assert_ne!(px_at(&fb, w, 0, 0), pal[3]);
    }

    #[test]
    fn play_loop_uses_dos_multi_tic_cadence_for_demos_and_live_play() {
        let assets = load_assets();

        // 1. DemoPlayback executes PlayLoop on PIT tics 1, 4, 7 (`DEMOTICS = 3`) with lasttimecount = 3, 6, 9
        let mut sim = KeenSim::new(&assets);
        sim.play_demo(&assets, 0);
        assert_eq!((sim.state.tics, sim.state.lasttimecount), (3, 3));
        let mut trace = Vec::new();
        for _ in 0..7 {
            sim.step(&assets, InputState::default());
            trace.push((
                sim.last_step_ran_play_loop,
                sim.state.tics,
                sim.state.lasttimecount,
            ));
        }
        assert_eq!(
            trace,
            vec![
                (true, 3, 3),
                (false, 3, 3),
                (false, 3, 3),
                (true, 3, 6),
                (false, 3, 6),
                (false, 3, 6),
                (true, 3, 9),
            ]
        );

        // 2. HighScores demo 4 follows the same DEMOTICS = 3 cadence
        sim.open_high_scores(&assets);
        let mut hs_trace = Vec::new();
        for _ in 0..7 {
            sim.step(&assets, InputState::default());
            hs_trace.push((
                sim.last_step_ran_play_loop,
                sim.state.tics,
                sim.state.lasttimecount,
            ));
        }
        assert_eq!(
            hs_trace,
            vec![
                (true, 3, 3),
                (false, 3, 3),
                (false, 3, 3),
                (true, 3, 6),
                (false, 3, 6),
                (false, 3, 6),
                (true, 3, 9),
            ]
        );

        // 3. Live PlayingLevel starts with (3, 3) on tick 1, then steps every MINTICS = 2: (2, 5), (2, 7)
        sim.warp_to_level(&assets, 1, Difficulty::Normal);
        sim.state.mode = GameMode::PlayingLevel;
        let mut live_trace = Vec::new();
        for _ in 0..5 {
            sim.step(&assets, InputState::default());
            live_trace.push((
                sim.last_step_ran_play_loop,
                sim.state.tics,
                sim.state.lasttimecount,
            ));
        }
        assert_eq!(
            live_trace,
            vec![
                (true, 3, 3),
                (false, 3, 3),
                (true, 2, 5),
                (false, 2, 5),
                (true, 2, 7),
            ]
        );

        // 4. Off-screen culling draws 1 RNG per PlayLoop frame (with threshold tics*2) & nothink decrements once per frame
        let mut sim_cull = KeenSim::new(&assets);
        sim_cull.play_demo(&assets, 0);
        // Disable other actors so only our test actor draws culling RNG
        while let Some(i) = sim_cull.state.objs[1].next {
            crate::obj::remove_obj(&mut sim_cull.state, i);
        }
        let test_idx = crate::obj::get_new_obj(&mut sim_cull.state).unwrap();
        let st_with_nothink = assets
            .exe
            .states
            .values()
            .find(|s| s.progress == 2 && s.think_addr != 0)
            .unwrap()
            .offset;
        {
            let ob = &mut sim_cull.state.objs[test_idx];
            ob.obclass = crate::obj::CLASS_INERT;
            ob.active = crate::obj::ACTIVE_YES;
            ob.state = st_with_nothink;
            ob.nothink = 2;
            ob.tileleft = 0;
            ob.tileright = 0;
            ob.tiletop = 0;
            ob.tilebottom = 0;
        }
        sim_cull.state.origin_x = 40 << 8; // put (0, 0) off-screen
        sim_cull.state.origin_y = 40 << 8;
        // Find RNG index that produces >= 6 (= 3*2) so actor stays ACTIVE_YES across the first check
        let safe_rnd = (0u8..=255)
            .find(|&r| {
                let mut idx = r;
                crate::rng::next_rnd(&assets, &mut idx) >= 6
            })
            .unwrap();
        sim_cull.state.rnd_index = safe_rnd;
        sim_cull.state.fade_level = 3;
        sim_cull.state.fade_dir = 0;
        sim_cull.step(&assets, InputState::default()); // tick 1 (runs PlayLoop)
        let rnd_after_f1 = sim_cull.state.rnd_index;
        let nt_after_f1 = sim_cull.state.objs[test_idx].nothink;
        assert_eq!(nt_after_f1, 1);
        sim_cull.step(&assets, InputState::default()); // tick 2 (waits)
        sim_cull.step(&assets, InputState::default()); // tick 3 (waits)
        assert_eq!(sim_cull.state.rnd_index, rnd_after_f1, "Wait tics must not draw culling RNG");
        assert_eq!(sim_cull.state.objs[test_idx].nothink, nt_after_f1, "Wait tics must not decrement nothink");

        // 5. Two-button pogo release pulse lasts 1 full demo frame (3 PIT tics)
        let mut custom_assets = load_assets();
        std::sync::Arc::get_mut(&mut custom_assets.ega).unwrap().demos[0] =
            ck4_formats::DemoChunk {
                map_index: 1,
                data: vec![1, 0x20, 1, 0x00, 1, 0x00], // hold b1 (pogo), then release b1
            };
        let mut sim_pogo = KeenSim::new(&custom_assets);
        sim_pogo.play_demo(&custom_assets, 0);
        sim_pogo.step(&custom_assets, InputState::default()); // frame 0: b1=1 -> demo_two_button_hold = 3
        assert_eq!(sim_pogo.state.demo_two_button_hold, 3);
        sim_pogo.step(&custom_assets, InputState::default()); // wait
        sim_pogo.step(&custom_assets, InputState::default()); // wait
        sim_pogo.step(&custom_assets, InputState::default()); // frame 1: b1=0 -> button1_pogo pulse lasts whole frame
        assert!(sim_pogo.state.ctrl.button1_pogo, "Release frame must pulse button1_pogo");
        sim_pogo.step(&custom_assets, InputState::default()); // wait tic 2
        assert!(sim_pogo.state.ctrl.button1_pogo, "Pulse must remain active across the 3-tic frame");
        sim_pogo.step(&custom_assets, InputState::default()); // wait tic 3
        assert!(sim_pogo.state.ctrl.button1_pogo);
        sim_pogo.step(&custom_assets, InputState::default()); // frame 2: clears
        assert!(!sim_pogo.state.ctrl.button1_pogo);

        // 6. All 4 retail demos simulate 600 tics cleanly without fatal errors
        for d in 0..4 {
            sim.play_demo(&assets, d);
            for _ in 0..600 {
                sim.step(&assets, InputState::default());
                assert!(
                    sim.fatal_error().is_none(),
                    "Demo {d} hit fatal error: {:?}",
                    sim.fatal_error()
                );
            }
        }
    }

    #[test]
    fn scuba_keen_keeps_movement_when_emitting_bubble() {
        let assets = load_assets();
        let mut sim = KeenSim::new(&assets);
        sim.warp_to_level(&assets, 17, Difficulty::Normal); // Well of Wishes
        sim.state.mode = GameMode::PlayingLevel;
        sim.state.tics = 3;
        sim.state.lasttimecount = 3;

        // Place Keen in open space so clipping doesn't block movement
        let mw = sim.state.map_width as usize;
        for ty in 10..20 {
            for tx in 10..20 {
                sim.state.fg_plane[ty * mw + tx] = 0;
            }
        }

        // Case 1: t_scuba_idle (0x19ec) spawns bubble (temp4 + 3 > 0x3c) AND still applies velocity on the same frame
        {
            let ob = &mut sim.state.objs[0];
            ob.x = 14 << 8;
            ob.y = 14 << 8;
            ob.state = 0x19ec;
            ob.ticcount = 0;
            ob.temp4 = 0x3b;
            ob.xspeed = 18;
            ob.yspeed = 0;
            ob.clipping = 0;
            ob.recompute_bounds(&assets);
        }
        let objs_before = sim.state.objs.iter().filter(|o| o.used).count();
        let x0 = sim.state.objs[0].x;
        let mut sounds = Vec::new();
        {
            let mut ctx = SimCtx {
                assets: &assets,
                sounds: &mut sounds,
                cheats: sim.cheats,
                assist: sim.assist,
                display: sim.display,
            };
            crate::state_machine::do_actor(&mut ctx, &mut sim.state, 0);
        }
        let objs_after = sim.state.objs.iter().filter(|o| o.used).count();
        assert!(objs_after > objs_before, "t_scuba_idle must spawn bubble");
        assert_ne!(
            sim.state.objs[0].x, x0,
            "t_scuba_idle must keep horizontal movement on bubble-spawn frame"
        );

        // Case 2: t_scuba_move (0x1a28) spawns bubble AND still applies xspeed/yspeed + sink on the same frame
        {
            let ob = &mut sim.state.objs[0];
            ob.x = 14 << 8;
            ob.y = 14 << 8;
            ob.state = 0x1a28;
            ob.ticcount = 0;
            ob.temp4 = 0x3b;
            ob.xspeed = 18;
            ob.yspeed = -12;
            ob.clipping = 0;
            ob.recompute_bounds(&assets);
        }
        let objs_before2 = sim.state.objs.iter().filter(|o| o.used).count();
        let x1 = sim.state.objs[0].x;
        let y1 = sim.state.objs[0].y;
        {
            let mut ctx = SimCtx {
                assets: &assets,
                sounds: &mut sounds,
                cheats: sim.cheats,
                assist: sim.assist,
                display: sim.display,
            };
            crate::state_machine::do_actor(&mut ctx, &mut sim.state, 0);
        }
        let objs_after2 = sim.state.objs.iter().filter(|o| o.used).count();
        assert!(objs_after2 > objs_before2, "t_scuba_move must spawn bubble");
        assert_eq!(sim.state.objs[0].x, x1 + 54);
        assert_eq!(sim.state.objs[0].y, y1 - 24);
    }

    #[test]
    fn control_panel_end_game_aborts_without_inserting_high_score() {
        let assets = load_assets();
        let mut sim = KeenSim::new(&assets);
        sim.new_game(&assets, Difficulty::Normal);
        sim.state.score = 999_999;
        sim.state.council_rescued = 7;
        sim.push_rewind_snapshot();
        let snapshot: Vec<(String, u32, u16)> = sim
            .state
            .high_scores
            .iter()
            .map(|e| (e.name.clone(), e.score, e.completed))
            .collect();

        // Open Control Panel with Escape -> starts on item 4 ("RETURN TO GAME")
        sim.step(&assets, InputState { escape: true, ..Default::default() });
        sim.step(&assets, InputState::default());
        // Down to item 5 ("END GAME"), Enter to open confirmation dialog, 'y' to confirm
        sim.step(&assets, InputState { down: true, ..Default::default() });
        sim.step(&assets, InputState::default());
        sim.step(&assets, InputState { enter: true, ..Default::default() });
        sim.step(&assets, InputState::default());
        sim.step(
            &assets,
            InputState {
                typed_char: Some('y'),
                any_key: true,
                ..Default::default()
            },
        );

        assert!(
            matches!(
                sim.state.mode,
                GameMode::HighScores {
                    entering_slot: None,
                    ..
                }
            ),
            "END GAME must abort to HighScores without name entry, got {:?}",
            sim.state.mode
        );
        let actual: Vec<(String, u32, u16)> = sim
            .state
            .high_scores
            .iter()
            .map(|e| (e.name.clone(), e.score, e.completed))
            .collect();
        assert_eq!(
            actual, snapshot,
            "END GAME must not insert the player's score into high_scores"
        );
        assert!(sim.rewind.is_empty());
    }

    #[test]
    fn intro_credits_use_planes_0_and_1_shifted_to_screen_planes_2_and_3() {
        let assets = load_assets();
        let mut sim = KeenSim::new(&assets);
        sim.display.widescreen = false;
        let pal = sim.display.palette.remap_ega_registers(
            &assets.exe.terminator_pal2[..16]
                .try_into()
                .unwrap_or([0; 16]),
        );

        sim.state.mode = GameMode::TerminatorIntro {
            phase: TerminatorPhase::Pan {
                acc: 0,
                lim: 1000,
                credit_idx: 0,
                credit_y: 0x64,
                credit_step: 1,
                credit_last_y: 0,
            },
            cycle_step: 0,
        };

        let mut fb = Vec::new();
        let (w, h) = render_frame(&sim, &assets, &mut fb);
        let credit_colors = [pal[4], pal[8], pal[12]];
        let mut count_credit_px = 0usize;
        for y in 64..136 {
            for x in 120..200 {
                let p = px_at(&fb, w, x as i32, y as i32);
                if credit_colors.contains(&p) {
                    count_credit_px += 1;
                }
            }
        }
        assert_eq!((w, h), (CLASSIC_W, CLASSIC_H));
        assert!(
            count_credit_px > 100,
            "Intro credit pic planes 0..1 must shift by <<2 onto screen planes 2..3 (found {count_credit_px} credit pixels)"
        );
    }

    #[test]
    fn smirky_teleport_uses_new_state_without_clipping_intervening_floor() {
        let assets = load_assets();
        let mut sim = KeenSim::new(&assets);
        sim.warp_to_level(&assets, 1, Difficulty::Normal);
        let mw = sim.state.map_width as usize;
        for ty in 6..20 {
            for tx in 6..20 {
                sim.state.fg_plane[ty * mw + tx] = 0;
            }
        }
        let solid_floor = (1..assets.maps.tile_info.north_wall.len())
            .find(|&t| assets.maps.tile_info.north_wall[t] == 1)
            .expect("Must find solid north-wall floor tile") as u16;
        // Put a solid wall/floor row at y = 12 between Smirky (y = 8) and bonus item (y = 16)
        for tx in 6..20 {
            sim.state.fg_plane[12 * mw + tx] = solid_floor;
        }

        // Clear pre-existing level actors so our target bonus item is the first CLASS_BONUS_ITEM
        crate::obj::init_obj_array(&mut sim.state);
        sim.state.objs[0].used = true;
        crate::actors_mod12::spawn_smirky(&assets, &mut sim.state, 10, 8);
        let smirky_idx = sim.state.last_obj.unwrap();
        crate::actors_mod10::spawn_bonus(&assets, &mut sim.state, 10, 16, 0);
        let bonus_idx = sim.state.last_obj.unwrap();
        let (bx, by) = (sim.state.objs[bonus_idx].x, sim.state.objs[bonus_idx].y);

        let mut sounds = Vec::new();
        let mut ctx = SimCtx {
            assets: &assets,
            sounds: &mut sounds,
            cheats: CheatFlags::default(),
            assist: AssistSettings::default(),
            display: DisplayConfig::default(),
        };
        crate::actors_mod12::t_smirky_teleport(&mut ctx, &mut sim.state, smirky_idx);

        assert_eq!(sim.state.objs[smirky_idx].state, 0x3296);
        assert_eq!(sim.state.objs[smirky_idx].x, bx - 0x80);
        assert_eq!(sim.state.objs[smirky_idx].y, by);
    }

    #[test]
    fn two_button_firing_option_works_in_live_play() {
        let assets = load_assets();
        let mut sim = KeenSim::new(&assets);
        sim.warp_to_level(&assets, 1, Difficulty::Normal);
        sim.state.mode = GameMode::PlayingLevel;

        // With two-button firing enabled, Jump+Pogo triggers button2_fire (and suppresses jump/pogo)
        sim.panel_two_button_firing = true;
        sim.apply_two_button_controls(0, 0, true, true, false);
        assert!(sim.state.ctrl.button2_fire);
        assert!(!sim.state.ctrl.button0_jump);
        assert!(!sim.state.ctrl.button1_pogo);

        // Direct fire button is ignored in two-button firing mode unless both jump+pogo are held
        sim.apply_two_button_controls(0, 0, false, false, true);
        assert!(!sim.state.ctrl.button2_fire);

        // Tapping Pogo alone accumulates demo_two_button_hold and fires a release pulse on release
        sim.state.tics = 2;
        sim.apply_two_button_controls(0, 0, false, true, false);
        assert_eq!(sim.state.demo_two_button_hold, 2);
        assert!(!sim.state.ctrl.button1_pogo);
        sim.apply_two_button_controls(0, 0, false, false, false);
        assert!(sim.state.ctrl.button1_pogo);
        assert_eq!(sim.state.demo_two_button_hold, 0);

        // When disabled, direct fire works and Jump+Pogo remain independent
        sim.panel_two_button_firing = false;
        sim.apply_two_button_controls(0, 0, true, true, true);
        assert!(sim.state.ctrl.button0_jump);
        assert!(sim.state.ctrl.button1_pogo);
        assert!(sim.state.ctrl.button2_fire);
    }

    #[test]
    fn camera_interior_horizontal_scroll_block_stops_at_13_tiles_0xd00() {
        let assets = load_assets();
        let mut sim = KeenSim::new(&assets);
        sim.warp_to_level(&assets, 1, Difficulty::Normal);
        sim.state.scroll_min_x = 2 << 8;
        sim.state.scroll_min_y = 2 << 8;
        sim.state.scroll_max_x = 40 << 8;
        sim.state.scroll_max_y = 40 << 8;
        sim.state.scroll_blocks_x.clear();
        // Interior horizontal scroll block row (type 26) at tile row 25
        sim.state.scroll_blocks_y = vec![25];
        sim.state.origin_x = 10 << 8;
        sim.state.origin_y = (12 << 8) - 0x40;
        sim.state.objs[0].left = 10 << 8;
        sim.state.objs[0].right = 11 << 8;
        sim.state.objs[0].top = 19 << 8;
        sim.state.objs[0].bottom = (25 << 8) + 0x100;

        let mut sounds = Vec::new();
        let mut ctx = SimCtx {
            assets: &assets,
            sounds: &mut sounds,
            cheats: CheatFlags::default(),
            assist: AssistSettings::default(),
            display: DisplayConfig::default(),
        };
        crate::worldmap::scroll_screen_side(&mut ctx, &mut sim.state, 0);
        // origin_y + 0xD00 == 25 << 8 => origin_y == 12 << 8 (0xC00, NOT 0xC80)
        assert_eq!(sim.state.origin_y, (25 << 8) - 0xd00);
    }

    #[test]
    fn wetsuit_dialog_completion_plays_level_complete_sfx_and_waits_for_sound() {
        let assets = load_assets();
        let mut sim = KeenSim::new(&assets);
        sim.warp_to_level(&assets, 17, Difficulty::Normal);
        sim.state.mode = GameMode::PlayingLevel;
        sim.state.sfx_device = 2; // AdLib metadata gives non-zero duration for SFX_LEVEL_COMPLETE
        sim.state.objs[0].hitnorth = 1;

        let widx = crate::obj::get_new_obj(&mut sim.state).unwrap();
        {
            let mut sounds = Vec::new();
            let mut ctx = SimCtx {
                assets: &assets,
                sounds: &mut sounds,
                cheats: CheatFlags::default(),
                assist: AssistSettings::default(),
                display: DisplayConfig::default(),
            };
            crate::actors_mod12::c_wetsuit(&mut ctx, &mut sim.state, widx, 0);
            sim.step_play_loop(&mut ctx);
        }
        assert!(matches!(sim.state.mode, GameMode::NpcDialog { .. }));

        // Step past page 0 lock (30 tics) and dismiss page 0 -> page 1 -> complete level
        for _ in 0..32 {
            sim.step(&assets, InputState::default());
        }
        sim.step(
            &assets,
            InputState {
                start_confirm: true,
                ..Default::default()
            },
        );
        for _ in 0..32 {
            sim.step(&assets, InputState::default());
        }
        sim.sound_queue.clear();
        sim.step(
            &assets,
            InputState {
                start_confirm: true,
                ..Default::default()
            },
        );

        assert!(matches!(sim.state.mode, GameMode::WorldMap));
        assert!(sim.state.completed_levels[17]);
        assert_eq!(sim.sound_playing(), Some(SFX_LEVEL_COMPLETE));
        assert!(sim.sound_queue.contains(&SoundEvent::PlaySfx(SFX_LEVEL_COMPLETE)));
        assert!(sim.state.waiting_for_sound);
        assert!(sim.state.sfx_tics_left > 0);
    }

    #[test]
    fn high_score_demo_resets_difficulty_ammo_and_game_state() {
        let assets = load_assets();
        let mut sim = KeenSim::new(&assets);
        sim.new_game(&assets, Difficulty::Hard);
        sim.state.ammo = 99;
        sim.state.score = 123_456;
        sim.state.lives = 9;
        sim.state.drops = 42;
        sim.state.has_wetsuit = true;
        sim.state.council_rescued = 5;
        sim.state.gems = [1, 2, 1, 0];
        sim.state.completed_levels[1] = true;

        {
            let mut sounds = Vec::new();
            let mut ctx = SimCtx {
                assets: &assets,
                sounds: &mut sounds,
                cheats: CheatFlags::default(),
                assist: AssistSettings::default(),
                display: DisplayConfig::default(),
            };
            crate::attract::start_high_scores(&mut ctx, &mut sim.state, Some((90_000, 3)), None);
        }

        assert_eq!(sim.state.difficulty, Difficulty::Normal);
        assert_eq!(sim.state.ammo, 5);
        assert_eq!(sim.state.score, 0);
        assert_eq!(sim.state.lives, 3);
        assert_eq!(sim.state.drops, 0);
        assert!(!sim.state.has_wetsuit);
        assert_eq!(sim.state.council_rescued, 0);
        assert_eq!(sim.state.gems, [0; 4]);
        assert!(!sim.state.completed_levels[1]);
        assert_eq!(sim.state.high_scores[0].score, 90_000);
        assert_eq!(sim.state.high_scores[0].completed, 3);
    }

    #[test]
    fn animated_tiles_scope_to_21x14_viewport_and_write_info_plane_chains() {
        let assets = load_assets();
        let mut sim = KeenSim::new(&assets);
        sim.warp_to_level(&assets, 1, Difficulty::Normal);

        let (base_tid, speed, next_tid) = (1..assets.maps.tile_info.fg_anim.len())
            .find_map(|tid| {
                let d = assets.maps.tile_info.fg_anim[tid];
                let s = assets.maps.tile_info.fg_speed[tid];
                if d != 0 && s > 0 {
                    let nxt = (tid as isize + d as isize) as usize;
                    Some((tid as u16, s as usize, nxt as u16))
                } else {
                    None
                }
            })
            .expect("Must find auto-animated foreground tile");

        let mw = sim.state.map_width as usize;
        sim.state.scroll_lock = true;
        let ox = sim.state.origin_x >> 8;
        let oy = sim.state.origin_y >> 8;
        let in_tx = (ox + 2) as usize;
        let in_ty = (oy + 2) as usize;
        let out_tx = if ox >= 5 {
            2usize
        } else {
            (ox + crate::tile_anim::PORTTILESWIDE + 3) as usize
        };
        assert!(
            (out_tx as i32) < ox || (out_tx as i32) >= ox + crate::tile_anim::PORTTILESWIDE,
            "out_tx={out_tx} must sit outside viewport [{ox}..{})",
            ox + crate::tile_anim::PORTTILESWIDE
        );
        let out_ty = in_ty;
        let in_idx = in_ty * mw + in_tx;
        let out_idx = out_ty * mw + out_tx;

        sim.state.fg_plane[in_idx] = base_tid;
        sim.state.fg_plane[out_idx] = base_tid;
        sim.state.info_plane[in_idx] = 0;
        sim.state.info_plane[out_idx] = 0;
        crate::tile_anim::init_tile_anims(&assets, &mut sim.state);

        // Both cells must have chain pointers stored into info_plane
        assert!(sim.state.info_plane[in_idx] >= crate::tile_anim::ANIM_CHAIN_INFO_BASE);
        assert!(sim.state.info_plane[out_idx] >= crate::tile_anim::ANIM_CHAIN_INFO_BASE);
        assert_eq!(sim.state.info_plane[in_idx], sim.state.info_plane[out_idx]);

        sim.state.mode = GameMode::PlayingLevel;
        for _ in 0..speed {
            sim.step(&assets, InputState::default());
        }
        assert_eq!(sim.state.fg_plane[in_idx], next_tid);
        assert_eq!(
            sim.state.fg_plane[out_idx], base_tid,
            "Off-viewport animated cell must remain frozen while outside 21x14 viewport"
        );

        // Scrolling viewport over out_idx registers it and catches it up to the chain tile
        sim.state.origin_x = (out_tx as i32 - 2).max(2) << 8;
        crate::tile_anim::sync_anim_viewport(&assets, &mut sim.state);
        sim.state.tics = 1;
        crate::tile_anim::animate_tiles(&assets, &mut sim.state);
        assert_eq!(sim.state.fg_plane[out_idx], next_tid);
    }

    #[test]
    fn mem_to_map_reregisters_animated_tiles_in_viewport() {
        let assets = load_assets();
        let mut sim = KeenSim::new(&assets);
        sim.warp_to_level(&assets, 1, Difficulty::Normal);
        sim.state.mode = GameMode::PlayingLevel;

        let (bg_base, bg_speed, bg_next) = (1..assets.maps.tile_info.bg_anim.len())
            .find_map(|tid| {
                let d = assets.maps.tile_info.bg_anim[tid];
                let s = assets.maps.tile_info.bg_speed[tid];
                if d != 0 && s > 0 {
                    let nxt = (tid as isize + d as isize) as usize;
                    Some((tid as u16, s as usize, nxt as u16))
                } else {
                    None
                }
            })
            .expect("Must find auto-animated background tile");

        let mw = sim.state.map_width as usize;
        let tx = (sim.state.origin_x >> 8) + 3;
        let ty = (sim.state.origin_y >> 8) + 3;
        let cell_idx = (ty as usize) * mw + (tx as usize);

        // Place animated background tile under a non-animated foreground tile 0
        sim.state.bg_plane[cell_idx] = bg_base;
        sim.state.fg_plane[cell_idx] = 0;
        crate::tile_anim::init_tile_anims(&assets, &mut sim.state);

        // Clearing foreground tile via mem_to_map removes then re-registers the viewport cell
        crate::tile_anim::mem_to_map(&assets, &mut sim.state, 1, tx, ty, 1, 1, &[0]);
        for _ in 0..bg_speed {
            sim.step(&assets, InputState::default());
        }
        assert_eq!(
            sim.state.bg_plane[cell_idx], bg_next,
            "mem_to_map must re-register animating background tile at cleared foreground cell"
        );

        // Placing a newly animated foreground tile via mem_to_map animates it too
        let (fg_base, fg_speed, fg_next) = (1..assets.maps.tile_info.fg_anim.len())
            .find_map(|tid| {
                let d = assets.maps.tile_info.fg_anim[tid];
                let s = assets.maps.tile_info.fg_speed[tid];
                if d != 0 && s > 0 {
                    let nxt = (tid as isize + d as isize) as usize;
                    Some((tid as u16, s as usize, nxt as u16))
                } else {
                    None
                }
            })
            .expect("Must find auto-animated foreground tile");

        sim.state.info_plane[cell_idx] = 0;
        crate::tile_anim::mem_to_map(&assets, &mut sim.state, 1, tx, ty, 1, 1, &[fg_base]);
        for _ in 0..fg_speed {
            sim.step(&assets, InputState::default());
        }
        assert_eq!(sim.state.fg_plane[cell_idx], fg_next);
    }

    #[test]
    fn spawn_bird_silently_drops_when_obj_pool_full() {
        let assets = load_assets();
        let mut sim = KeenSim::new(&assets);
        sim.warp_to_level(&assets, 1, Difficulty::Normal);
        while crate::obj::get_new_obj_or_dummy(&mut sim.state).is_some() {}
        assert_eq!(sim.state.objs.len(), crate::obj::MAX_ACTORS);
        assert!(sim.state.fatal_error.is_none());

        crate::actors_mod10::spawn_bird(&assets, &mut sim.state, 10, 10);
        assert!(
            sim.state.fatal_error.is_none(),
            "spawn_bird must use GetNewObj(1) and silently drop when full"
        );
    }

    #[test]
    fn intro_pan_and_scaleup_key_shows_static_title_until_second_key() {
        let assets = load_assets();
        // 1. Key during Pan -> static TitleScreen waiting for second key
        let mut sim = KeenSim::new(&assets);
        sim.step(
            &assets,
            InputState {
                any_key: true,
                ..Default::default()
            },
        );
        assert!(matches!(
            sim.state.mode,
            GameMode::TitleScreen {
                wait_for_key: true,
                ..
            }
        ));
        // Even held key / many idle ticks must keep static TitleScreen
        for _ in 0..500 {
            sim.step(
                &assets,
                InputState {
                    any_key: true,
                    ..Default::default()
                },
            );
            assert!(matches!(
                sim.state.mode,
                GameMode::TitleScreen {
                    wait_for_key: true,
                    ..
                }
            ));
        }
        sim.step(&assets, InputState::default());
        sim.step(
            &assets,
            InputState {
                any_key: true,
                ..Default::default()
            },
        );
        assert!(matches!(
            sim.state.mode,
            GameMode::ControlPanel { ingame: false, .. }
        ));

        // 2. Key during ScaleUp -> static TitleScreen
        sim.state.mode = GameMode::TerminatorIntro {
            phase: TerminatorPhase::ScaleUp { step: 5 },
            cycle_step: 0,
        };
        sim.step(&assets, InputState::default());
        sim.step(
            &assets,
            InputState {
                any_key: true,
                ..Default::default()
            },
        );
        assert!(matches!(
            sim.state.mode,
            GameMode::TitleScreen {
                wait_for_key: true,
                ..
            }
        ));

        // 3. Key during Dissolve -> ControlPanel directly
        sim.state.mode = GameMode::TerminatorIntro {
            phase: TerminatorPhase::Dissolve { step: 10, hold: 0 },
            cycle_step: 0,
        };
        sim.step(&assets, InputState::default());
        sim.step(
            &assets,
            InputState {
                any_key: true,
                ..Default::default()
            },
        );
        assert!(matches!(
            sim.state.mode,
            GameMode::ControlPanel { ingame: false, .. }
        ));
    }

    #[test]
    fn leaving_control_panel_or_help_during_attract_advances_cycle() {
        let assets = load_assets();
        let mut sim = KeenSim::new(&assets);

        // Interrupting Demo 0 (cycle_step=1) -> ControlPanel (cursor 4 = RETURN TO DEMO) -> Enter advances to StarWarsCrawl (step 2)
        {
            let mut sounds = Vec::new();
            let mut ctx = SimCtx {
                assets: &assets,
                sounds: &mut sounds,
                cheats: sim.cheats,
                assist: sim.assist,
                display: sim.display,
            };
            crate::attract::start_demo_playback(&mut ctx, &mut sim.state, 0, 1);
        }
        sim.step(&assets, InputState { escape: true, ..Default::default() });
        assert!(matches!(sim.state.mode, GameMode::ControlPanel { .. }));
        sim.step(&assets, InputState::default());
        for _ in 0..4 {
            sim.step(&assets, InputState { down: true, ..Default::default() });
            sim.step(&assets, InputState::default());
        }
        sim.step(&assets, InputState { enter: true, ..Default::default() });
        assert!(
            matches!(sim.state.mode, GameMode::StarWarsCrawl { cycle_step: 2, .. }),
            "Returning to demo from attract step 1 must advance to StarWarsCrawl (step 2), got {:?}",
            sim.state.mode
        );

        // Opening Help via F1 during Demo 1 (cycle_step=3) and exiting with Esc advances to HighScores (step 4)
        {
            let mut sounds = Vec::new();
            let mut ctx = SimCtx {
                assets: &assets,
                sounds: &mut sounds,
                cheats: sim.cheats,
                assist: sim.assist,
                display: sim.display,
            };
            crate::attract::start_demo_playback(&mut ctx, &mut sim.state, 1, 3);
        }
        sim.step(&assets, InputState { help: true, ..Default::default() });
        assert!(matches!(sim.state.mode, GameMode::HelpViewer { .. }));
        sim.step(&assets, InputState::default());
        sim.step(&assets, InputState { escape: true, ..Default::default() });
        assert!(
            matches!(
                sim.state.mode,
                GameMode::HighScores {
                    cycle_step: Some(4),
                    ..
                }
            ),
            "Exiting Help from attract step 3 must advance to HighScores (step 4), got {:?}",
            sim.state.mode
        );
    }

    #[test]
    fn title_screen_has_no_blinking_press_space_overlay() {
        let assets = load_assets();
        let mut sim = KeenSim::new(&assets);
        sim.display.widescreen = false;
        let pal = sim.display.palette.rgba_table();
        let title = assets.ega.pic_by_chunk(109).unwrap();

        for tick in [0u64, 28] {
            sim.state.tick = tick;
            sim.state.fade_level = 3;
            sim.state.mode = GameMode::TitleScreen {
                timer: 420,
                cycle_step: 0,
                wait_for_key: false,
            };
            let mut fb = Vec::new();
            let (w, h) = render_frame(&sim, &assets, &mut fb);
            assert_eq!((w, h), (CLASSIC_W, CLASSIC_H));
            // Pixels below the title pic (if any) must be backdrop pal[3], never the deleted dark-blue prompt box pal[1]
            let y = h as i32 - 14;
            let expected_px = if title.height as i32 > y {
                let raw = title.pixels[(y as usize) * title.width as usize + (w / 2)];
                if raw == ck4_formats::TRANSPARENT { pal[3] } else { pal[(raw & 0x0f) as usize] }
            } else {
                pal[3]
            };
            assert_eq!(px_at(&fb, w, (w / 2) as i32, y), expected_px);
            assert_ne!(px_at(&fb, w, (w / 2) as i32, y), pal[1]);
        }
    }

    #[test]
    fn terminator_dissolve_uses_default_white_palette_for_zoomed_logo() {
        let assets = load_assets();
        let mut sim = KeenSim::new(&assets);
        sim.display.widescreen = false;
        let base_pal = sim.display.palette.rgba_table();
        let pal3 = sim.display.palette.remap_ega_registers(
            &assets.exe.terminator_pal3[..16]
                .try_into()
                .unwrap_or([0; 16]),
        );
        assert_ne!(base_pal[15], pal3[15]);

        sim.state.mode = GameMode::TerminatorIntro {
            phase: TerminatorPhase::Dissolve { step: 0, hold: 0 },
            cycle_step: 0,
        };
        let mut fb = Vec::new();
        render_frame(&sim, &assets, &mut fb);
        let white_count = fb.chunks_exact(4).filter(|p| *p == base_pal[15]).count();
        assert!(
            white_count > 100,
            "Zoomed logo during Dissolve must render in default white base_pal[15], found {white_count}"
        );
    }

    #[test]
    fn control_panel_dialog_uses_color_10_rule_width_and_byte_aligned_mask() {
        use crate::attract::{PADDLE_PANEL_EX, PADDLE_PANEL_EY, PADDLE_PANEL_SX, PADDLE_PANEL_SY};
        let assets = load_assets();
        let mut sim = KeenSim::new(&assets);
        sim.display.widescreen = false;
        sim.state.fade_level = 3;
        let pal = sim.display.palette.rgba_table();

        // Open ControlPanel and press Esc to show Confirm dialog ("REALLY QUIT?")
        sim.state.mode = GameMode::TitleScreen {
            timer: 420,
            cycle_step: 0,
            wait_for_key: false,
        };
        sim.step(&assets, InputState { any_key: true, ..Default::default() });
        sim.step(&assets, InputState::default());
        sim.step(&assets, InputState { escape: true, ..Default::default() });

        let mut fb = Vec::new();
        let (w, _) = render_frame(&sim, &assets, &mut fb);

        let font = assets.ega.fonts.get(1).or(assets.ega.fonts.first()).unwrap();
        let w1 = font.measure_str("REALLY QUIT?").0 as i32;
        let w2 = font.measure_str("PRESS Y TO QUIT").0 as i32;
        let w3 = font.measure_str("ESC TO BACK OUT").0 as i32;
        let dw = w1.max(w2).max(w3) + 7;
        let sh = font.height as i32;
        let dh = sh * 5;
        let pw = PADDLE_PANEL_EX - PADDLE_PANEL_SX;
        let ph = PADDLE_PANEL_EY - PADDLE_PANEL_SY;
        let dx = PADDLE_PANEL_SX + (pw - dw) / 2;
        let dy = PADDLE_PANEL_SY + (ph - dh) / 2;

        // Outline and horizontal rule use bright green pal[10], and rule includes dx + dw - 3
        assert_eq!(px_at(&fb, w, dx - 1, dy - 1), pal[10]);
        assert_eq!(px_at(&fb, w, dx + 3, dy + sh * 3), pal[10]);
        assert_eq!(px_at(&fb, w, dx + dw - 3, dy + sh * 3), pal[10]);

        // Byte-aligned mask pic at (72, 48): find an opaque pixel near top-left outside dialog box
        let mask = assets.ega.picm_by_chunk(121).unwrap();
        let (row, col, col_color) = (0..mask.height as usize)
            .find_map(|r| {
                (0..mask.width as usize).find_map(|c| {
                    let px = PADDLE_PANEL_SX / 8 * 8 + c as i32;
                    let py = PADDLE_PANEL_SY + r as i32;
                    let v = mask.pixels[r * mask.width as usize + c];
                    if v != ck4_formats::TRANSPARENT && (px < dx - 1 || px > dx + dw + 1 || py < dy - 1 || py > dy + dh + 1) {
                        Some((r, c, pal[(v & 0x0f) as usize]))
                    } else {
                        None
                    }
                })
            })
            .expect("Mask pic must have opaque pixel outside dialog rect");
        assert_eq!(
            px_at(&fb, w, (PADDLE_PANEL_SX & !7) + col as i32, PADDLE_PANEL_SY + row as i32),
            col_color
        );
    }

    #[test]
    fn lindsey_header_is_black_and_draw_cprint_ignores_trailing_newline() {
        let assets = load_assets();
        let mut sim = KeenSim::new(&assets);
        sim.display.widescreen = false;
        sim.warp_to_level(&assets, 7, Difficulty::Normal);
        let pal = sim.display.palette.rgba_table();

        // Single trailing newline renders same pixels as without trailing newline
        sim.state.mode = GameMode::NpcDialog {
            pages: vec![DialogPage {
                speaker: DialogSpeaker::PrincessLindsey,
                header: Some("Header".into()),
                body: "Hello".into(),
                extra_pic: None,
                wait_tics: 0,
            }],
            page_idx: 0,
            lock_ticks: 0,
            outcome: DialogOutcome::ResumeLevel,
            music: None,
        };
        let mut fb_no_nl = Vec::new();
        let (w, h) = render_frame(&sim, &assets, &mut fb_no_nl);

        if let GameMode::NpcDialog { ref mut pages, .. } = sim.state.mode {
            pages[0].header = Some("Header\n".into());
        }
        let mut fb_with_nl = Vec::new();
        render_frame(&sim, &assets, &mut fb_with_nl);
        assert_eq!(fb_no_nl, fb_with_nl);

        // Lindsey header must be drawn in black pal[0], never red pal[4] in the text region (right of portrait)
        let _spec = crate::renderer::dialog_portrait_spec(DialogSpeaker::PrincessLindsey);
        let red_text_pixels = (70..90)
            .flat_map(|y| {
                let fb = &fb_no_nl;
                (128..248).map(move |x| px_at(fb, w, x, y))
            })
            .filter(|p| *p == pal[4])
            .count();
        assert_eq!(red_text_pixels, 0, "Lindsey dialog text must have no red header pixels");
        assert_eq!(fb_no_nl.len(), w * h * 4);
    }

    #[test]
    fn score_box_stays_visible_under_status_screen_and_retry_menu() {
        let assets = load_assets();
        let mut sim = KeenSim::new(&assets);
        sim.display.widescreen = false;
        sim.display.show_scorebox = true;
        sim.warp_to_level(&assets, 1, Difficulty::Normal);
        let spr253 = assets.ega.sprite_by_chunk(253).unwrap();
        let pal = sim.display.palette.rgba_table();
        let (sx, sy, scol) = (0..spr253.bitmap.height as usize)
            .find_map(|r| {
                (0..spr253.bitmap.width as usize).find_map(|c| {
                    let v = spr253.bitmap.pixels[r * spr253.bitmap.width as usize + c];
                    if v != ck4_formats::TRANSPARENT {
                        Some((4 + c as i32, 4 + r as i32, pal[(v & 0x0f) as usize]))
                    } else {
                        None
                    }
                })
            })
            .expect("Scorebox sprite 253 must have opaque pixel");

        sim.state.mode = GameMode::StatusScreen {
            scroll_y: 0,
            closing: false,
            return_to_world: false,
        };
        let mut fb_status = Vec::new();
        let (w, _) = render_frame(&sim, &assets, &mut fb_status);
        assert_eq!(px_at(&fb_status, w, sx, sy), scol);

        sim.state.mode = GameMode::RetryMenu {
            map_idx: 1,
            selected: 0,
            blink_tick: 0,
        };
        let mut fb_retry = Vec::new();
        let (wr, _) = render_frame(&sim, &assets, &mut fb_retry);
        assert_eq!(px_at(&fb_retry, wr, sx, sy), scol);
    }

    #[test]
    fn no_react_state_keeps_last_placed_sprite_while_never_placed_stays_hidden() {
        let assets = load_assets();
        let mut sim = KeenSim::new(&assets);
        sim.display.widescreen = false;
        sim.warp_to_level(&assets, 1, Difficulty::Normal);
        sim.state.mode = GameMode::PlayingLevel;

        let mw = sim.state.map_width as usize;
        for ty in 8..18 {
            for tx in 8..22 {
                sim.state.fg_plane[ty * mw + tx] = 0;
                sim.state.bg_plane[ty * mw + tx] = 0;
            }
        }
        crate::tile_anim::init_tile_anims(&assets, &mut sim.state);
        sim.state.origin_x = 10 << 8;
        sim.state.origin_y = 10 << 8;
        sim.state.objs[0].used = false;
        sim.state.objs[0].next = None;
        sim.state.last_obj = Some(0);

        let (&no_react_state, _) = assets
            .exe
            .states
            .iter()
            .find(|&(_, s)| s.react_addr == 0 && s.left_shape > 0)
            .expect("Must find react_addr == 0 state");
        let (&react_state, st) = assets
            .exe
            .states
            .iter()
            .find(|&(_, s)| {
                s.react_addr != 0
                    && s.left_shape >= 124
                    && assets.ega.sprite_by_chunk(s.left_shape as usize).is_some()
            })
            .expect("Must find react_addr != 0 drawable state");

        let mut fb_empty = Vec::new();
        render_frame(&sim, &assets, &mut fb_empty);

        // Fresh actor placed in a state with no react and no placed_sprite -> invisible (like Dart Gun)
        let fresh_idx = crate::obj::get_new_obj(&mut sim.state).unwrap();
        {
            let ob = &mut sim.state.objs[fresh_idx];
            ob.obclass = crate::obj::CLASS_INERT;
            ob.active = crate::obj::ACTIVE_YES;
            ob.priority = 1;
            ob.x = 14 << 8;
            ob.y = 14 << 8;
            ob.state = no_react_state;
            ob.shapenum = st.left_shape;
            ob.placed_sprite = None;
        }
        let mut fb_fresh = Vec::new();
        render_frame(&sim, &assets, &mut fb_fresh);
        assert_eq!(fb_empty, fb_fresh);

        // Actor whose react placed a sprite, then enters a react_addr == 0 state -> keeps placed_sprite
        {
            let ob = &mut sim.state.objs[fresh_idx];
            ob.state = react_state;
            ob.placed_sprite = Some(crate::obj::ExtraSprite {
                x: ob.x,
                y: ob.y,
                shapenum: st.left_shape,
                priority: 1,
            });
            ob.state = no_react_state;
        }
        let mut fb_kept = Vec::new();
        render_frame(&sim, &assets, &mut fb_kept);
        assert_ne!(fb_empty, fb_kept);
    }

    #[test]
    fn control_panel_draws_key_boxes_configure_control_line_and_rule_under_title() {
        use crate::attract::{PADDLE_PANEL_EX, PADDLE_PANEL_EY, PADDLE_PANEL_SX, PADDLE_PANEL_SY};
        let assets = load_assets();
        let mut sim = KeenSim::new(&assets);
        sim.display.widescreen = false;
        sim.state.fade_level = 3;
        let pal = sim.display.palette.rgba_table();

        // 1. Title rule drawn under title pic (check Main card title pic 88 at CtlPanelSX + 6)
        sim.state.mode = GameMode::TitleScreen {
            timer: 420,
            cycle_step: 0,
            wait_for_key: false,
        };
        sim.step(&assets, InputState { any_key: true, ..Default::default() });
        let mut fb_main = Vec::new();
        let (w, _) = render_frame(&sim, &assets, &mut fb_main);
        let title_pic = assets.ega.pic_by_chunk(88).unwrap();
        let tx = (0..title_pic.width as usize)
            .find(|&c| {
                let p = title_pic.pixels[7 * title_pic.width as usize + c];
                p != ck4_formats::TRANSPARENT && pal[(p & 0x0f) as usize] != pal[10]
            })
            .expect("Title pic row 7 must have non-pal[10] pixel");
        let expected_pic_px = pal[(title_pic.pixels[7 * title_pic.width as usize + tx] & 0x0f) as usize];
        assert_eq!(
            px_at(&fb_main, w, PADDLE_PANEL_SX + 6 + tx as i32, PADDLE_PANEL_SY + 7),
            expected_pic_px,
            "Title pic must sit on top of the CtlPanelSY + 7 rule"
        );
        // Rule endpoints outside title pic use pal[10]
        assert_eq!(px_at(&fb_main, w, PADDLE_PANEL_EX - 3, PADDLE_PANEL_SY + 7), pal[10]);

        // 2. Configure card draws "CONTROL: KEYBOARD" at bottom above legend
        sim.step(&assets, InputState::default());
        for _ in 0..3 {
            sim.step(&assets, InputState { down: true, ..Default::default() });
            sim.step(&assets, InputState::default());
        }
        sim.step(&assets, InputState { enter: true, ..Default::default() });
        let mut fb_cfg = Vec::new();
        let (w, _) = render_frame(&sim, &assets, &mut fb_cfg);
        let font = assets.ega.fonts.get(1).or(assets.ega.fonts.first()).unwrap();
        let cy = PADDLE_PANEL_EY - 18 - font.height as i32;
        let has_ctrl_line = (PADDLE_PANEL_SX..PADDLE_PANEL_EX)
            .any(|x| (cy..cy + font.height as i32).any(|y| px_at(&fb_cfg, w, x, y) == pal[2]));
        assert!(has_ctrl_line, "Configure card must draw CONTROL: KEYBOARD");

        // 3. KeyButtons card draws 40x8 scan-name boxes at (ix + 90, iy)
        sim.step(&assets, InputState::default());
        sim.step(&assets, InputState { down: true, ..Default::default() });
        sim.step(&assets, InputState::default());
        sim.step(&assets, InputState { down: true, ..Default::default() });
        sim.step(&assets, InputState::default());
        sim.step(&assets, InputState { down: true, ..Default::default() });
        sim.step(&assets, InputState::default());
        sim.step(&assets, InputState { enter: true, ..Default::default() }); // -> Keyboard
        sim.step(&assets, InputState::default());
        sim.step(&assets, InputState { down: true, ..Default::default() });
        sim.step(&assets, InputState::default());
        sim.step(&assets, InputState { enter: true, ..Default::default() }); // -> KeyButtons
        let mut fb_keys = Vec::new();
        let (w, _) = render_frame(&sim, &assets, &mut fb_keys);
        // KeyButtons card draws 40x8 scan-name boxes at (ix + 90, iy) where ix is byte-aligned (80)
        assert_eq!(px_at(&fb_keys, w, 80 + 90, PADDLE_PANEL_SY + 12), pal[10]);
        assert_eq!(px_at(&fb_keys, w, 80 + 129, PADDLE_PANEL_SY + 19), pal[10]);
    }

    #[test]
    fn save_naming_uses_untitled_max_32_no_modal_saved_and_editing_legend() {
        use crate::attract::{PADDLE_PANEL_EY, PADDLE_PANEL_SX};
        let assets = load_assets();
        let mut sim = KeenSim::new(&assets);
        sim.display.widescreen = false;
        sim.warp_to_level(&assets, 1, Difficulty::Normal);
        sim.state.mode = GameMode::PlayingLevel;
        sim.state.fade_level = 3;
        let pal = sim.display.palette.rgba_table();

        // Enter ControlPanel -> SAVE GAME (cursor 2) -> slot 0 edit
        sim.step(&assets, InputState { escape: true, ..Default::default() });
        sim.step(&assets, InputState::default());
        sim.step(&assets, InputState { up: true, ..Default::default() });
        sim.step(&assets, InputState::default());
        sim.step(&assets, InputState { up: true, ..Default::default() });
        sim.step(&assets, InputState::default());
        sim.step(&assets, InputState { enter: true, ..Default::default() });
        sim.step(&assets, InputState::default());
        sim.step(&assets, InputState { enter: true, ..Default::default() });
        sim.step(&assets, InputState::default());

        // Compare legend pixels while editing_slot is active vs non-editing Save card
        let mut fb_edit = Vec::new();
        let (w, _) = render_frame(&sim, &assets, &mut fb_edit);
        let saved_mode = sim.state.mode.clone();
        if let GameMode::ControlPanel {
            ref mut editing_slot,
            ..
        } = sim.state.mode
        {
            *editing_slot = None;
        }
        let mut fb_normal = Vec::new();
        render_frame(&sim, &assets, &mut fb_normal);
        sim.state.mode = saved_mode;

        let font = assets.ega.fonts.get(1).or(assets.ega.fonts.first()).unwrap();
        let ly = PADDLE_PANEL_EY - 15;
        let legend_edit: Vec<[u8; 4]> = (ly..ly + font.height as i32)
            .flat_map(|y| {
                let fb = &fb_edit;
                (PADDLE_PANEL_SX + 4..PADDLE_PANEL_SX + 60).map(move |x| px_at(fb, w, x, y))
            })
            .collect();
        let legend_norm: Vec<[u8; 4]> = (ly..ly + font.height as i32)
            .flat_map(|y| {
                let fb = &fb_normal;
                (PADDLE_PANEL_SX + 4..PADDLE_PANEL_SX + 60).map(move |x| px_at(fb, w, x, y))
            })
            .collect();
        assert_ne!(legend_edit, legend_norm);
        assert!(legend_edit.contains(&pal[2]));

        // Empty name -> "Untitled" with no modal Saved dialog
        sim.step(&assets, InputState { enter: true, ..Default::default() });
        assert_eq!(
            sim.save_slots[0].as_ref().map(|(n, _)| n.as_str()),
            Some("Untitled")
        );
        assert!(matches!(
            sim.state.mode,
            GameMode::ControlPanel { dialog: None, .. }
        ));

        // Up to 32 narrow characters allowed (using '.' for narrow width fit)
        sim.step(&assets, InputState::default());
        sim.step(&assets, InputState { down: true, ..Default::default() });
        sim.step(&assets, InputState::default());
        sim.step(&assets, InputState { enter: true, ..Default::default() });
        for _ in 0..33 {
            sim.step(&assets, InputState { typed_char: Some('.'), ..Default::default() });
            sim.step(&assets, InputState::default());
        }
        sim.step(&assets, InputState { enter: true, ..Default::default() });
        assert_eq!(
            sim.save_slots[1].as_ref().map(|(n, _)| n.len()),
            Some(32)
        );
    }

    #[test]
    fn help_layout_handles_delay_caret_high_bytes_unknown_cmd_nonhex_color_and_xor_page_num() {
        let mut custom_assets = load_assets();
        let pal = ck4_formats::PalettePreset::Ega.rgba_table();

        // Find two fonts/chars & test synthetic page rendered via GameMode::HelpViewer (ENDTEXT)
        // Test:
        // 1. ^T stops text & page number before delay (anim_tick < 20), then draws both at anim_tick >= 20
        // 2. foo^bar keeps ^ inside word; ^Z unknown command prints Z
        // 3. ^CZ non-hex XORs fontcolor (0xA ^ 4 = 0xE), NOT 15
        // 4. bytes >= 0x80 are skipped as controls, not drawn
        let script = b"^P\n^T10,10,55,20\nAFTER\n^E";
        std::sync::Arc::get_mut(&mut custom_assets.ega)
            .unwrap()
            .end_text = script.to_vec();

        let mut sim = KeenSim::new(&custom_assets);
        sim.display.widescreen = false;
        sim.state.fade_level = 3;
        sim.state.mode = GameMode::HelpViewer {
            article: Some(0),
            menu_cursor: 0,
            page_idx: 0,
            anim_tick: 5,
            is_endtext: true,
            return_to_world: false,
            from_attract: false,
            return_to_panel: false,
            attract_cycle_step: 0,
        };
        let mut fb_before = Vec::new();
        let (w, _) = render_frame(&sim, &custom_assets, &mut fb_before);

        if let GameMode::HelpViewer { ref mut anim_tick, .. } = sim.state.mode {
            *anim_tick = 25;
        }
        let mut fb_after = Vec::new();
        render_frame(&sim, &custom_assets, &mut fb_after);

        // With shownumber=false backdrop at row 1 (y=10..18) is red pal[4]; text AFTER (pal[14] = 4^10) appears only after delay
        let row_diff = (10..20).any(|y| (10..80).any(|x| px_at(&fb_before, w, x, y) != px_at(&fb_after, w, x, y)));
        assert!(row_diff, "^T must halt both pic and following text until anim_tick >= delay");
        let has_after_before = (10..18).any(|y| (10..80).any(|x| px_at(&fb_before, w, x, y) == pal[14]));
        assert!(!has_after_before, "Text after ^T must not draw before delay expires");

        // Test ^CZ, unknown ^Z, inline ^, and >= 0x80 bytes
        let script2 = b"^P\n^CZ^Z foo^bar \x80\xFF\n^E";
        std::sync::Arc::get_mut(&mut custom_assets.ega)
            .unwrap()
            .end_text = script2.to_vec();
        let mut fb2 = Vec::new();
        render_frame(&sim, &custom_assets, &mut fb2);
        // fontcolor starts 0xA; ^CZ ignores Z and XORs by 4 -> 0xE; drawn over pal[4] via XOR -> 0x4 ^ 0xE = 0xA (pal[10])
        let fb2_ref = &fb2;
        let color10_pixels = (10..18)
            .flat_map(|y| (10..120).map(move |x| px_at(fb2_ref, w, x, y)))
            .filter(|p| *p == pal[10])
            .count();
        let color11_pixels = (10..18)
            .flat_map(|y| (10..120).map(move |x| px_at(fb2_ref, w, x, y)))
            .filter(|p| *p == pal[11])
            .count();
        assert!(color10_pixels > 0, "^CZ must keep 0xA^4=14 XOR pal[4] = pal[10]");
        assert_eq!(color11_pixels, 0, "^CZ must not force color 15 (15^4=11)");

        // Test help page footer ("pg 1 of N") uses XOR 8 onto pic 0x53 (not solid color 12)
        std::sync::Arc::get_mut(&mut custom_assets.ega)
            .unwrap()
            .help_texts[0] = b"^P\nhello\n^E".to_vec();
        sim.state.mode = GameMode::HelpViewer {
            article: Some(0),
            menu_cursor: 0,
            page_idx: 0,
            anim_tick: 0,
            is_endtext: false,
            return_to_world: false,
            from_attract: false,
            return_to_panel: false,
            attract_cycle_step: 0,
        };
        let mut fb_help = Vec::new();
        render_frame(&sim, &custom_assets, &mut fb_help);
        let fb_help_ref = &fb_help;
        let pic53 = custom_assets.ega.pic_by_chunk(0x53).unwrap();
        let footer_region_diffs = (0xbausize..0xc2)
            .flat_map(|y| (0xdausize..0x120).map(move |x| {
                let p53 = pic53.pixels[(y - 0xb0) * pic53.width as usize + (x - 8)];
                let out_px = px_at(fb_help_ref, w, x as i32, y as i32);
                out_px == pal[((p53 & 0x0f) ^ 8) as usize] && out_px != pal[(p53 & 0x0f) as usize]
            }))
            .filter(|&b| b)
            .count();
        assert!(footer_region_diffs > 0, "Page footer must XOR fontcolor=8 onto pic 0x53");
    }

    #[test]
    fn load_and_rewind_preserve_active_sfx_device() {
        let assets = load_assets();
        let mut sim = KeenSim::new(&assets);
        sim.warp_to_level(&assets, 1, Difficulty::Normal);
        sim.state.mode = GameMode::PlayingLevel;

        // Take a save snapshot and rewind snapshots while sfx_device == 2 (AdLib)
        let saved_json = sim.save_state_json().unwrap();
        for _ in 0..8 {
            sim.step(&assets, InputState::default());
        }
        assert!(!sim.rewind.is_empty());

        // Switch user device to PC Speaker (1), then rewind & load save taken at AdLib (2)
        sim.set_sfx_device(1);
        assert!(sim.step_rewind(&assets));
        assert_eq!(
            sim.state.sfx_device, 1,
            "Rewinding must preserve live sfx_device"
        );

        sim.load_state_json(&assets, &saved_json).unwrap();
        assert_eq!(
            sim.state.sfx_device, 1,
            "Loading save state must preserve live sfx_device"
        );
    }

    #[test]
    fn end_cheat_runs_after_frame_overrides_death_and_works_in_demos() {
        let assets = load_assets();

        // 1. Live play: same-frame pit death (playstate = 1) must be overridden by E+N+D
        let mut sim = KeenSim::new(&assets);
        sim.warp_to_level(&assets, 1, Difficulty::Normal);
        sim.state.mode = GameMode::PlayingLevel;
        let mh = sim.state.map_height as i32;
        sim.state.objs[0].tilebottom = mh - 1;
        sim.state.objs[0].y = (mh - 1) << 8;
        sim.step(
            &assets,
            InputState {
                cheat_end: true,
                any_key: true,
                ..Default::default()
            },
        );
        assert_eq!(sim.state.council_rescued, 8);
        assert!(matches!(
            sim.state.mode,
            GameMode::NpcDialog {
                outcome: DialogOutcome::TriggerEndingSequence,
                ..
            }
        ));

        // 2. Demo playback: E+N+D sets council_rescued = 7, playstate = 3, and exits demo
        let mut sim_d = KeenSim::new(&assets);
        sim_d.play_demo(&assets, 0); // cycle_step = 1 -> advances to StarWarsCrawl
        sim_d.step(
            &assets,
            InputState {
                cheat_end: true,
                any_key: true,
                ..Default::default()
            },
        );
        assert_eq!(sim_d.state.council_rescued, 7);
        assert_eq!(sim_d.state.playstate, 3);
        assert!(matches!(sim_d.state.mode, GameMode::StarWarsCrawl { .. }));
    }

    #[test]
    fn culling_scratches_offscreen_actors_when_screenfaded_or_loadedgame() {
        let assets = load_assets();
        let mut sim = KeenSim::new(&assets);
        sim.warp_to_level(&assets, 1, Difficulty::Normal);
        sim.state.mode = GameMode::PlayingLevel;

        let idx = crate::obj::get_new_obj(&mut sim.state).unwrap();
        let safe_rnd = (0u8..=255)
            .find(|&r| {
                let mut ri = r;
                crate::rng::next_rnd(&assets, &mut ri) >= 64
            })
            .unwrap();

        let dummy_spr = crate::obj::ExtraSprite {
            x: 0,
            y: 0,
            shapenum: 1,
            priority: 1,
        };
        {
            let ob = &mut sim.state.objs[idx];
            ob.obclass = crate::obj::CLASS_STUNNED;
            ob.active = crate::obj::ACTIVE_YES;
            ob.tileleft = 0;
            ob.tileright = 0;
            ob.tiletop = 0;
            ob.tilebottom = 0;
            ob.placed_sprite = Some(dummy_spr);
            ob.extra_sprite = Some(dummy_spr);
        }
        sim.state.origin_x = 40 << 8;
        sim.state.origin_y = 40 << 8;
        sim.state.fade_level = 2; // screenfaded != 0
        sim.state.rnd_index = safe_rnd;

        let mut sounds = Vec::new();
        {
            let mut ctx = SimCtx {
                assets: &assets,
                sounds: &mut sounds,
                cheats: CheatFlags::default(),
                assist: AssistSettings::default(),
                display: DisplayConfig::default(),
            };
            sim.step_play_loop(&mut ctx);
        }
        assert_ne!(
            sim.state.rnd_index, safe_rnd,
            "Off-screen culling still draws US_RndT before checking screenfaded"
        );
        assert_eq!(sim.state.objs[idx].active, crate::obj::ACTIVE_NO);
        assert!(sim.state.objs[idx].placed_sprite.is_none());
        assert!(
            sim.state.objs[idx].extra_sprite.is_none(),
            "Scratching CLASS_STUNNED (0x21) must clear extra_sprite"
        );

        // Save/load sets loaded_game = true, scratching off-screen actor on frame 1 and clearing loaded_game
        let saved = sim.save_state_json().unwrap();
        sim.load_state_json(&assets, &saved).unwrap();
        assert!(sim.state.loaded_game);
        sim.state.fade_level = 3;
        sim.state.rnd_index = safe_rnd;
        {
            let ob = &mut sim.state.objs[idx];
            ob.active = crate::obj::ACTIVE_YES;
            ob.placed_sprite = Some(dummy_spr);
        }
        let mut sounds2 = Vec::new();
        let mut ctx2 = SimCtx {
            assets: &assets,
            sounds: &mut sounds2,
            cheats: CheatFlags::default(),
            assist: AssistSettings::default(),
            display: DisplayConfig::default(),
        };
        sim.step_play_loop(&mut ctx2);
        assert_eq!(sim.state.objs[idx].active, crate::obj::ACTIVE_NO);
        assert!(!sim.state.loaded_game);
    }

    #[test]
    fn load_map_carries_riding_jump_moon_and_pole_cooldown_across_levels() {
        let assets = load_assets();
        let mut sim = KeenSim::new(&assets);
        sim.warp_to_level(&assets, 1, Difficulty::Normal);
        sim.state.riding_obj = Some(2);
        sim.state.jump_time = 7;
        sim.state.moon_state = 2;
        sim.state.pole_cooldown_until = 50;

        crate::world::load_map(&assets, &mut sim.state, 2, false, false);
        assert_eq!(sim.state.riding_obj, Some(2));
        assert_eq!(sim.state.jump_time, 7);
        assert_eq!(sim.state.moon_state, 2);
        assert_eq!(sim.state.pole_cooldown_until, 50);

        // Starting a level with pole_cooldown_until == 0 and lasttimecount == 3 blocks pole grab for first 0x13 tics
        crate::world::start_new_game(&assets, &mut sim.state, Difficulty::Normal, 1);
        assert!(sim.state.riding_obj.is_none());
        sim.state.lasttimecount = 3;
        sim.state.pole_cooldown_until = 0;
        assert!(!crate::keen::check_grab_pole(&assets, &mut sim.state, 0));

        // Carried-over pole_cooldown_until > lasttimecount resets to 0 on first check
        sim.state.pole_cooldown_until = 50;
        let _ = crate::keen::check_grab_pole(&assets, &mut sim.state, 0);
        assert_eq!(sim.state.pole_cooldown_until, 0);
    }

    #[test]
    fn flag_throw_waits_for_fade_in_before_sfx_and_arc() {
        let assets = load_assets();
        let mut sim = KeenSim::new(&assets);
        sim.warp_to_level(&assets, 0, Difficulty::Normal);
        sim.state.mode = GameMode::WorldMap;
        crate::worldmap::spawn_flip_flag(&assets, &mut sim.state, 10, 10);
        let fidx = sim.state.last_obj.unwrap();
        let initial_state = sim.state.objs[fidx].state;

        let mut sounds = Vec::new();
        {
            let mut ctx = SimCtx {
                assets: &assets,
                sounds: &mut sounds,
                cheats: CheatFlags::default(),
                assist: AssistSettings::default(),
                display: DisplayConfig::default(),
            };
            sim.state.fade_level = 1; // still faded
            crate::worldmap::t_flag_throw(&mut ctx, &mut sim.state, fidx);
        }
        assert!(sounds.is_empty());
        assert_eq!(sim.state.objs[fidx].state, initial_state);

        let mut ctx2 = SimCtx {
            assets: &assets,
            sounds: &mut sounds,
            cheats: CheatFlags::default(),
            assist: AssistSettings::default(),
            display: DisplayConfig::default(),
        };
        sim.state.fade_level = 3; // fade complete
        crate::worldmap::t_flag_throw(&mut ctx2, &mut sim.state, fidx);
        assert!(sounds.contains(&SoundEvent::PlaySfx(0x2b)));
        assert_ne!(sim.state.objs[fidx].state, initial_state);
    }

    #[test]
    fn move_with_platform_supports_nopanflag_branch() {
        let assets = load_assets();
        let mut sim = KeenSim::new(&assets);
        sim.warp_to_level(&assets, 1, Difficulty::Normal);
        sim.state.mode = GameMode::PlayingLevel;

        let pidx = crate::obj::get_new_obj(&mut sim.state).unwrap();
        let base_x = 0x1000;
        let base_y = 0x1000;
        {
            let k = &mut sim.state.objs[0];
            k.x = base_x + 0x10;
            k.y = base_y;
            k.ymove = 0;
            k.clipping = 0;
            k.left = k.x;
            k.right = k.x + 0x80;
            k.top = k.y;
            k.bottom = k.y + 0x100;
        }
        {
            let p = &mut sim.state.objs[pidx];
            p.x = base_x + 0x64;
            p.xmove = 0;
            p.left = base_x;
            p.right = base_x + 0x200;
            p.top = base_y + 0x110;
            p.bottom = base_y + 0x200;
        }
        sim.state.riding_obj = Some(pidx);

        let mut sounds = Vec::new();
        {
            let mut ctx = SimCtx {
                assets: &assets,
                sounds: &mut sounds,
                cheats: CheatFlags::default(),
                assist: AssistSettings::default(),
                display: DisplayConfig::default(),
            };
            sim.state.nopanflag = false;
            crate::keen::move_with_platform(&mut ctx, &mut sim.state, 0);
            assert_eq!(sim.state.objs[0].x, base_x + 0x14);
        }

        sim.state.objs[0].x = base_x + 0x10;
        sim.state.objs[0].y = base_y;
        sim.state.objs[0].bottom = base_y + 0x100;
        sim.state.riding_obj = Some(pidx);
        let mut ctx2 = SimCtx {
            assets: &assets,
            sounds: &mut sounds,
            cheats: CheatFlags::default(),
            assist: AssistSettings::default(),
            display: DisplayConfig::default(),
        };
        sim.state.nopanflag = true;
        crate::keen::move_with_platform(&mut ctx2, &mut sim.state, 0);
        assert_eq!(sim.state.objs[0].x, base_x + 0x64);
    }

    #[test]
    fn tile_anim_reproduces_fg_over_bg_bug_zero_speed_bridge_and_zero_termination() {
        let mut custom = load_assets();
        let ((bg_base, bg_spd, _), (fg_base, fg_spd, fg_next)) = {
            let ti = &custom.maps.tile_info;
            let bg = (1..ti.bg_anim.len())
                .find_map(|tid| {
                    let d = ti.bg_anim[tid];
                    let s = ti.bg_speed[tid];
                    if d != 0 && s > 0 {
                        Some((tid as u16, s, (tid as isize + d as isize) as u16))
                    } else {
                        None
                    }
                })
                .unwrap();
            let fg = (1..ti.fg_anim.len())
                .find_map(|tid| {
                    let d = ti.fg_anim[tid];
                    let s = ti.fg_speed[tid];
                    if d != 0 && s > 0 {
                        Some((tid as u16, s, (tid as isize + d as isize) as u16))
                    } else {
                        None
                    }
                })
                .unwrap();
            (bg, fg)
        };

        // 1. C shipped bug: both animated bg and fg on the same cell overwrites info_plane with fg chain,
        // so animating writes the fg tile into bg_plane too.
        let mut sim = KeenSim::new(&custom);
        sim.warp_to_level(&custom, 1, Difficulty::Normal);
        let mw = sim.state.map_width as usize;
        let tx = (sim.state.origin_x >> 8) + 2;
        let ty = (sim.state.origin_y >> 8) + 2;
        let cidx = (ty as usize) * mw + (tx as usize);
        sim.state.bg_plane.fill(0);
        sim.state.fg_plane.fill(0);
        sim.state.info_plane.fill(0);
        sim.state.bg_plane[cidx] = bg_base;
        sim.state.fg_plane[cidx] = fg_base;
        crate::tile_anim::init_tile_anims(&custom, &mut sim.state);
        assert_ne!(bg_spd, 0);
        sim.state.tics = fg_spd as i32;
        crate::tile_anim::animate_tiles(&custom, &mut sim.state);
        assert_eq!(sim.state.fg_plane[cidx], fg_next);
        assert_eq!(sim.state.bg_plane[cidx], fg_next);

        // 2. Termination at chain.current == 0 stops subsequent chains
        sim.state.tile_anim_chains = vec![
            TileAnimChain {
                current: (fg_base | 0x8000),
                count: 1,
            },
            TileAnimChain {
                current: 0,
                count: 1,
            },
            TileAnimChain {
                current: (fg_base | 0x8000),
                count: 1,
            },
        ];
        sim.state.anim_tile_cells.clear();
        sim.state.tics = 1;
        crate::tile_anim::animate_tiles(&custom, &mut sim.state);
        assert_eq!(sim.state.tile_anim_chains[0].current & 0x7fff, fg_next);
        assert_eq!(sim.state.tile_anim_chains[2].current & 0x7fff, fg_base);

        // 3. Zero-speed bridge tile steps through immediately in the same tic without clamping count = 1
        custom.maps.tile_info.fg_anim[10] = 1;
        custom.maps.tile_info.fg_speed[10] = 1;
        custom.maps.tile_info.fg_anim[11] = 1;
        custom.maps.tile_info.fg_speed[11] = 0;
        custom.maps.tile_info.fg_anim[12] = -2;
        custom.maps.tile_info.fg_speed[12] = 4;
        sim.state.tile_anim_chains = vec![TileAnimChain {
            current: 10 | 0x8000,
            count: 1,
        }];
        sim.state.tics = 1;
        crate::tile_anim::animate_tiles(&custom, &mut sim.state);
        assert_eq!(sim.state.tile_anim_chains[0].current & 0x7fff, 12);
        assert_eq!(sim.state.tile_anim_chains[0].count, 4);
    }

    #[test]
    fn rf_limits_quit_on_65_anim_chains_90_anim_tiles_and_6_scroll_blocks() {
        let mut custom = load_assets();
        let mut sim = KeenSim::new(&custom);
        sim.warp_to_level(&custom, 1, Difficulty::Normal);

        // 1. Scroll blocks limit: MAXSCROLLEDGES = 6
        sim.state.scroll_blocks_x.clear();
        for i in 0..6 {
            crate::world::set_scroll_block(&mut sim.state, i + 1, 0, false);
        }
        assert!(sim.state.fatal_error.is_none());
        crate::world::set_scroll_block(&mut sim.state, 99, 0, false);
        assert!(sim
            .state
            .fatal_error
            .as_deref()
            .unwrap_or("")
            .contains("RF_SetScrollBlock: Too many vertical scroll blocks"));

        // 2. MAXANIMTYPES = 65
        {
            let ti = &mut custom.maps.tile_info;
            for k in 0..70 {
                let t = 10 + k * 2;
                ti.bg_anim[t] = 1;
                ti.bg_speed[t] = 2;
                ti.bg_anim[t + 1] = -1;
                ti.bg_speed[t + 1] = 2;
            }
        }
        let mut sim_types = KeenSim::new(&custom);
        sim_types.warp_to_level(&custom, 1, Difficulty::Normal);
        sim_types.state.fatal_error = None;
        sim_types.state.bg_plane.fill(0);
        sim_types.state.fg_plane.fill(0);
        for k in 0..66 {
            sim_types.state.bg_plane[k] = (10 + k * 2) as u16;
        }
        crate::tile_anim::init_tile_anims(&custom, &mut sim_types.state);
        assert_eq!(
            sim_types.state.fatal_error.as_deref(),
            Some("RF_MarkTileGraphics: Too many unique animated tiles!")
        );

        // 3. MAXANIMTILES = 90 in viewport
        let mut sim_cells = KeenSim::new(&custom);
        sim_cells.warp_to_level(&custom, 1, Difficulty::Normal);
        sim_cells.state.fatal_error = None;
        sim_cells.state.bg_plane.fill(0);
        sim_cells.state.fg_plane.fill(0);
        let mw = sim_cells.state.map_width as usize;
        let ox = sim_cells.state.origin_x >> 8;
        let oy = sim_cells.state.origin_y >> 8;
        for dy in 0..crate::tile_anim::PORTTILESHIGH {
            for dx in 0..crate::tile_anim::PORTTILESWIDE {
                let idx = ((oy + dy) as usize) * mw + ((ox + dx) as usize);
                sim_cells.state.bg_plane[idx] = 10;
            }
        }
        crate::tile_anim::init_tile_anims(&custom, &mut sim_cells.state);
        assert_eq!(
            sim_cells.state.fatal_error.as_deref(),
            Some("RF_CheckForAnimTile: No free spots in tilearray!")
        );
    }

    #[test]
    fn debug_paths_f10_e_world_f10_w_bounds_f10_z_and_slow_motion() {
        let assets = load_assets();
        let mut sim = KeenSim::new(&assets);

        // F10+W fails while not in-game or out of 1..=18 range
        assert!(!sim.debug_warp_to_level(&assets, 1));
        sim.new_game(&assets, Difficulty::Normal);
        assert!(!sim.debug_warp_to_level(&assets, 0));
        assert!(!sim.debug_warp_to_level(&assets, 19));

        // Unlock debug keys with A+2+Enter (cheat_debug_unlock)
        sim.step(
            &assets,
            InputState {
                cheat_debug_unlock: true,
                status: true,
                enter: true,
                ..Default::default()
            },
        );
        assert!(sim.state.debug_keys_active);
        assert!(matches!(sim.state.mode, GameMode::NpcDialog { .. }));
        sim.step(
            &assets,
            InputState {
                enter: true,
                any_key: true,
                ..Default::default()
            },
        );
        assert!(matches!(sim.state.mode, GameMode::WorldMap));

        // Wait until fade-in finishes so ServiceDebugKeys is active
        sim.state.fade_level = 3;
        sim.state.fade_dir = 0;

        // F10+E on WorldMap sets playstate = 2 and reloads WorldMap cleanly
        sim.step(&assets, InputState::default());
        sim.state.play_first_frame = true;
        sim.step(
            &assets,
            InputState {
                debug_e: true,
                ..Default::default()
            },
        );
        assert!(matches!(sim.state.mode, GameMode::WorldMap));
        assert_eq!(sim.state.fade_dir, 1);

        // F10+W interactive prompt accepts 1..=18 and warps cleanly
        sim.state.fade_level = 3;
        sim.state.fade_dir = 0;
        sim.state.play_first_frame = true;
        sim.step(
            &assets,
            InputState {
                debug_w: true,
                ..Default::default()
            },
        );
        assert!(matches!(sim.state.mode, GameMode::DebugWarpPrompt { .. }));
        sim.step(
            &assets,
            InputState {
                typed_char: Some('1'),
                ..Default::default()
            },
        );
        sim.step(
            &assets,
            InputState {
                typed_char: Some('2'),
                ..Default::default()
            },
        );
        sim.step(
            &assets,
            InputState {
                enter: true,
                ..Default::default()
            },
        );
        assert!(matches!(
            sim.state.mode,
            GameMode::LevelIntro { map_idx: 12, .. }
        ));

        // F10+S slow motion inserts a 14-tic wait between PlayLoop frames
        sim.warp_to_level(&assets, 1, Difficulty::Normal);
        sim.state.mode = GameMode::PlayingLevel;
        sim.state.debug_keys_active = true;
        sim.step(
            &assets,
            InputState {
                debug_s: true,
                ..Default::default()
            },
        );
        assert!(sim.state.slow_motion);
        assert!(matches!(sim.state.mode, GameMode::NpcDialog { .. }));
        sim.step(
            &assets,
            InputState {
                enter: true,
                any_key: true,
                ..Default::default()
            },
        );
        sim.state.play_tic_acc = crate::world::MINTICS;
        sim.step(&assets, InputState::default());
        assert!(sim.last_step_ran_play_loop);
        assert_eq!(sim.state.slow_motion_wait, 14);
        for _ in 0..14 {
            sim.step(&assets, InputState::default());
            assert!(!sim.last_step_ran_play_loop);
        }

        // F10+Z zeroes lives and triggers kill_keen
        sim.state.lives = 5;
        sim.state.invuln_timer = 0;
        sim.state.slow_motion = false;
        sim.state.slow_motion_wait = 0;
        sim.state.play_tic_acc = crate::world::MINTICS;
        sim.step(
            &assets,
            InputState {
                debug_z: true,
                ..Default::default()
            },
        );
        assert_eq!(sim.state.lives, 0);
        assert_eq!(sim.state.invuln_timer, 0x1e);
        assert!(sim.state.objs[0].state == 0x0cf2 || sim.state.objs[0].state == 0x0d10);
    }

    #[test]
    fn full_obj_array_dummy_clears_pending_move_plays_water_sprite_sfx4_and_stops_place_gem() {
        let assets = load_assets();
        let mut sim = KeenSim::new(&assets);
        sim.warp_to_level(&assets, 1, Difficulty::Normal);
        sim.state.mode = GameMode::PlayingLevel;

        // Fill all 100 object slots
        while crate::obj::get_new_obj_or_dummy(&mut sim.state).is_some() {}
        assert_eq!(sim.state.objs.len(), crate::obj::MAX_ACTORS);

        let mut sounds = Vec::new();
        {
            let mut ctx = SimCtx {
                assets: &assets,
                sounds: &mut sounds,
                cheats: CheatFlags::default(),
                assist: AssistSettings::default(),
                display: DisplayConfig::default(),
            };

            // 1. Dummy-object spawns clear clip_xmove/clip_ymove (matching NewState(&dummy, ...))
            sim.state.clip_xmove = 0x33;
            sim.state.clip_ymove = -0x22;
            crate::actors_mod10::t_slug_poo(&mut ctx, &mut sim.state, 0);
            assert_eq!((sim.state.clip_xmove, sim.state.clip_ymove), (0, 0));

            sim.state.clip_xmove = 0x11;
            sim.state.clip_ymove = 0x44;
            sim.state.ammo = 5;
            crate::worldmap::spawn_shot(&mut ctx, &mut sim.state, 0x1000, 0x1000, 2);
            assert_eq!((sim.state.clip_xmove, sim.state.clip_ymove), (0, 0));

            sim.state.clip_xmove = -0x10;
            sim.state.clip_ymove = 0x20;
            crate::actors_mod10::spawn_drop_splash(ctx.assets, &mut sim.state, 5, 5);
            assert_eq!((sim.state.clip_xmove, sim.state.clip_ymove), (0, 0));

            // 2. Water Sprite shot still plays SFX 4 + 0x26 and zeroes pending move when full
            ctx.sounds.clear();
            sim.state.clip_xmove = 0x12;
            sim.state.clip_ymove = -0x34;
            crate::actors_mod12::t_sprite_shoot(&mut ctx, &mut sim.state, 0);
            assert_eq!((sim.state.clip_xmove, sim.state.clip_ymove), (0, 0));
            assert_eq!(
                *ctx.sounds,
                vec![SoundEvent::PlaySfx(4), SoundEvent::PlaySfx(0x26)],
                "t_sprite_shoot must emit SFX 4 before 0x26 even when objarray is full"
            );

            // 3. t_place_gem stops at get_new_obj Quit without continuing to keyholder validation
            sim.state.fatal_error = None;
            sim.state.objs[0].tilemidx = 4;
            sim.state.objs[0].tilebottom = 4;
            crate::tile_anim::set_info_at(&mut sim.state, 4, 4, 0x0101); // bad spot if continued
            crate::keen::t_place_gem(&mut ctx, &mut sim.state, 0);
            assert_eq!(
                sim.fatal_error(),
                Some("GetNewObj: No free spots in objarray!")
            );
        }
    }

    #[test]
    fn wraparound_16bit_deltas_bounder_platform_mod10_rwalk_and_slope_scan() {
        let assets = load_assets();
        let mut sim = KeenSim::new(&assets);
        sim.warp_to_level(&assets, 1, Difficulty::Normal);
        sim.state.tics = 2;

        let idx = crate::obj::get_new_obj(&mut sim.state).unwrap();
        let mut sounds = Vec::new();

        // 1. Keen-distance deltas wrap as signed 16-bit at 128+ tiles apart (0x8100 -> -0x7F00)
        // Wormouth: px = 0x100, ox = 0x8200 -> dx wraps positive? Wait: 0x0100 - 0x8200 = 0x7F00 > 0x300 (burrows on rnd < 6)
        // Conversely px = 0x8200, ox = 0x0100 -> dx = 0x8100 = -0x7F00 (< -768)
        sim.state.objs[0].x = 0x8200;
        sim.state.objs[0].y = 0x1000;
        sim.state.objs[0].bottom = 0x1000;
        sim.state.objs[idx].x = 0x0100;
        sim.state.objs[idx].bottom = 0x1000;
        sim.state.objs[idx].xdir = 1;
        sim.state.objs[idx].state = 0x26DE;
        sim.state.rnd_index = (0u8..=255)
            .find(|&r| {
                let mut ri = r;
                crate::rng::next_rnd(&assets, &mut ri) < 6
            })
            .unwrap();
        {
            let mut ctx = SimCtx {
                assets: &assets,
                sounds: &mut sounds,
                cheats: CheatFlags::default(),
                assist: AssistSettings::default(),
                display: DisplayConfig::default(),
            };
            crate::actors_mod11::t_worm_wait(&mut ctx, &mut sim.state, idx);
        }
        assert_eq!(
            sim.state.objs[idx].state, 0x26FC,
            "Wormouth must see wrapped negative dx < -768 at 129 tiles apart"
        );

        // Thundercloud: ptop = 0x0050, ob.bottom = 0x8500 -> u16 sub wraps positive 0x7B50 > 0x400, returns without attacking
        sim.state.objs[0].left = 0x0000;
        sim.state.objs[0].right = 0x0200;
        sim.state.objs[0].top = 0x0050;
        sim.state.objs[0].bottom = 0x9000;
        sim.state.objs[idx].left = 0x0000;
        sim.state.objs[idx].right = 0x0200;
        sim.state.objs[idx].bottom = 0x8500;
        sim.state.objs[idx].state = 0x28A0;
        sim.state.rnd_index = 200;
        {
            let ctx = SimCtx {
                assets: &assets,
                sounds: &mut sounds,
                cheats: CheatFlags::default(),
                assist: AssistSettings::default(),
                display: DisplayConfig::default(),
            };
            crate::actors_mod11::t_cloud_float(&ctx, &mut sim.state, idx);
        }
        assert_eq!(sim.state.objs[idx].state, 0x28A0);

        // Berkeloid: facing right (1), px = 0x9000, ox = 0x0100 -> wrapped dx = 0x8F00 (i16 negative), so does NOT throw
        sim.state.objs[0].x = 0x9000;
        sim.state.objs[0].y = 0x1000;
        sim.state.objs[idx].x = 0x0100;
        sim.state.objs[idx].y = 0x1000;
        sim.state.objs[idx].xdir = 1;
        sim.state.objs[idx].state = 0x2AF8;
        let safe_rnds = (0u8..=255)
            .find(|&r| {
                let mut ri = r;
                let a = crate::rng::next_rnd(&assets, &mut ri);
                let b = crate::rng::next_rnd(&assets, &mut ri);
                let c = crate::rng::next_rnd(&assets, &mut ri);
                a >= 0x20 && b >= 8 && c <= 0x40
            })
            .unwrap();
        sim.state.rnd_index = safe_rnds;
        {
            let mut ctx = SimCtx {
                assets: &assets,
                sounds: &mut sounds,
                cheats: CheatFlags::default(),
                assist: AssistSettings::default(),
                display: DisplayConfig::default(),
            };
            crate::actors_mod11::t_berkeloid_float(&mut ctx, &mut sim.state, idx);
        }
        assert_eq!(sim.state.objs[idx].state, 0x2AF8);

        // Lick: px = 0x8200, ob.x = 0x0100 -> wrapped dx = -0x7F00 (dx.wrapping_abs() == 0x7F00 > 0x300)
        sim.state.objs[0].x = 0x8200;
        sim.state.objs[0].y = 0x1000;
        sim.state.objs[idx].x = 0x0100;
        sim.state.objs[idx].y = 0x1000;
        sim.state.objs[idx].state = 0x3002;
        {
            let mut ctx = SimCtx {
                assets: &assets,
                sounds: &mut sounds,
                cheats: CheatFlags::default(),
                assist: AssistSettings::default(),
                display: DisplayConfig::default(),
            };
            crate::actors_mod11::t_lick_hop(&mut ctx, &mut sim.state, idx);
        }
        assert_eq!(sim.state.objs[idx].xspeed.abs(), 0x20);

        // 2. Bounder near col 0: ob.left = 0x20 -> (0x20u16).wrapping_sub(0x40) = 0xFFE0, so pleft = 0x30 < 0xFFE0 -> xdir = -1
        sim.state.objs[0].left = 0x0030;
        sim.state.objs[0].right = 0x0040;
        sim.state.objs[idx].left = 0x0020;
        sim.state.objs[idx].right = 0x0100;
        sim.state.objs[idx].hitnorth = 1;
        sim.state.objs[idx].hitsouth = 0;
        sim.state.objs[idx].hiteast = 0;
        sim.state.objs[idx].hitwest = 0;
        sim.state.objs[idx].clipping = 0;
        sim.state.objs[idx].shapenum = 0;
        sim.state.objs[idx].x = 0x0020;
        sim.state.objs[idx].y = 0x0100;
        sim.state.objs[idx].state = 0x2F12;
        sim.state.riding_obj = Some(idx);
        {
            let mut ctx = SimCtx {
                assets: &assets,
                sounds: &mut sounds,
                cheats: CheatFlags::default(),
                assist: AssistSettings::default(),
                display: DisplayConfig::default(),
            };
            crate::actors_mod11::r_bounder(&mut ctx, &mut sim.state, idx);
        }
        assert_eq!(sim.state.objs[idx].xdir, -1);
        sim.state.riding_obj = None;

        // 3. Moving platform wrapping near col 0
        sim.state.objs[idx].xdir = -1;
        sim.state.objs[idx].ydir = 0;
        sim.state.objs[idx].left = 0x0008;
        sim.state.objs[idx].tileleft = 0;
        sim.state.objs[idx].tiletop = 1;
        sim.state.tics = 2; // clip_xmove = -24 -> (8u16).wrapping_add((-24i16) as u16) = 0xFFF0 -> tile 0xFF
        crate::actors_mod11::t_platform_move(&mut sim.state, idx);
        assert_eq!(sim.state.clip_xmove, -24);

        // 4. actors_mod10 spawn near row 0 wraps u16 y & r_walk wraps x near col 0
        crate::actors_mod10::spawn_council(&assets, &mut sim.state, 0, 0);
        let cidx = sim.state.last_obj.unwrap();
        assert_eq!(sim.state.objs[cidx].y, 0xFE8F);

        sim.state.objs[idx].xdir = 1;
        sim.state.objs[idx].hitwest = 1;
        sim.state.objs[idx].x = 0x0008;
        sim.state.objs[idx].xmove = 0x0020;
        sim.state.objs[idx].state = 0x2012;
        crate::physics::r_walk(&assets, &mut sim.state, idx, false);
        assert_eq!(sim.state.objs[idx].x, 0xFFE8);

        // 5. clip_vert_slopes downward scan when old_tilebottom == 0 skips loop (0xFFFFu16 > tilebottom)
        let mut s_sim = KeenSim::new(&assets);
        s_sim.warp_to_level(&assets, 1, Difficulty::Normal);
        let sobj = crate::obj::get_new_obj(&mut s_sim.state).unwrap();
        s_sim.state.objs[sobj].y = 0x0020;
        s_sim.state.objs[sobj].top = 0x0020;
        s_sim.state.objs[sobj].bottom = 0x00F0;
        s_sim.state.objs[sobj].tiletop = 0;
        s_sim.state.objs[sobj].tilebottom = 0;
        s_sim.state.objs[sobj].tilemidx = 4;
        s_sim.state.objs[sobj].midx = 0x0480;
        s_sim.state.objs[sobj].clipping = 1;
        s_sim.state.objs[sobj].state = 0x1FB8;
        s_sim.state.objs[sobj].shapenum = assets.exe.state(0x1FB8).unwrap().right_shape;
        s_sim.state.clip_xmove = 0;
        s_sim.state.clip_ymove = 0;
        crate::physics::clip_to_walls(&assets, &mut s_sim.state, sobj);
        assert!(s_sim.state.fatal_error.is_none());
    }

    #[test]
    fn object_list_lifo_reuse_stale_contact_links_and_remove_idx1_or_double() {
        let assets = load_assets();
        let mut sim = KeenSim::new(&assets);
        sim.warp_to_level(&assets, 1, Difficulty::Normal);

        // Clear all spawned actors so we know exact free-list order
        while let Some(i) = sim.state.objs[1].next {
            crate::obj::remove_obj(&mut sim.state, i);
        }
        let a = crate::obj::get_new_obj(&mut sim.state).unwrap();
        let b = crate::obj::get_new_obj(&mut sim.state).unwrap();
        // Free a then b -> LIFO reuses b first, then a
        crate::obj::remove_obj(&mut sim.state, a);
        crate::obj::remove_obj(&mut sim.state, b);
        assert_eq!(crate::obj::get_new_obj(&mut sim.state), Some(b));
        assert_eq!(crate::obj::get_new_obj(&mut sim.state), Some(a));

        // remove_obj(1) unlinks index 1 cleanly and returns it to free list
        crate::obj::remove_obj(&mut sim.state, 1);
        assert!(!sim.state.objs[1].used);
        assert_eq!(sim.state.objs[0].next, Some(b));
        // Double removal pushes again without panicking; LIFO returns 1 next
        crate::obj::remove_obj(&mut sim.state, a);
        crate::obj::remove_obj(&mut sim.state, 1);
        assert_eq!(crate::obj::get_new_obj(&mut sim.state), Some(1));

        // Stale contact links: when objs[i] is removed during contact with objs[j] (keeping obclass != 0),
        // Pass 2 still traverses stale cur_j to objs[k] and invokes contact there too.
        let mut c_sim = KeenSim::new(&assets);
        c_sim.warp_to_level(&assets, 1, Difficulty::Normal);
        c_sim.state.mode = GameMode::PlayingLevel;
        c_sim.state.fade_level = 3;
        while let Some(i) = c_sim.state.objs[1].next {
            crate::obj::remove_obj(&mut c_sim.state, i);
        }
        // Keep objs[0] far away and inactive so only i, j, k overlap inside viewport
        c_sim.state.origin_x = 0x0E << 8;
        c_sim.state.origin_y = 0x0E << 8;
        c_sim.state.objs[0].active = crate::obj::ACTIVE_NO;
        c_sim.state.objs[0].left = 0x5000;
        c_sim.state.objs[0].right = 0x5100;
        c_sim.state.objs[0].top = 0x5000;
        c_sim.state.objs[0].bottom = 0x5100;

        let li = crate::obj::get_new_obj(&mut c_sim.state).unwrap();
        let kj1 = crate::obj::get_new_obj(&mut c_sim.state).unwrap();
        let kj2 = crate::obj::get_new_obj(&mut c_sim.state).unwrap();
        for &slot in &[li, kj1, kj2] {
            let ob = &mut c_sim.state.objs[slot];
            ob.active = crate::obj::ACTIVE_YES;
            ob.shapenum = 0;
            ob.clipping = 0;
            ob.nothink = 10;
            ob.ticcount = 10;
            ob.left = 0x1000;
            ob.right = 0x1200;
            ob.top = 0x1000;
            ob.bottom = 0x1200;
            ob.tileleft = 0x10;
            ob.tileright = 0x12;
            ob.tiletop = 0x10;
            ob.tilebottom = 0x12;
        }
        c_sim.state.objs[li].obclass = crate::obj::CLASS_PRINCESS_LINDSEY;
        c_sim.state.objs[li].state = 0x1FB8; // no contact handler
        c_sim.state.objs[kj1].obclass = crate::obj::CLASS_KEEN;
        c_sim.state.objs[kj1].state = 0x098C; // c_keen -> removes li + plays sfx 0x2d
        c_sim.state.objs[kj2].obclass = crate::obj::CLASS_KEEN;
        c_sim.state.objs[kj2].state = 0x098C; // c_keen -> still hits unlinked li, playing sfx 0x2d a second time

        let mut sounds = Vec::new();
        let mut ctx = SimCtx {
            assets: &assets,
            sounds: &mut sounds,
            cheats: CheatFlags::default(),
            assist: AssistSettings::default(),
            display: DisplayConfig::default(),
        };
        c_sim.step_play_loop(&mut ctx);
        let sfx_2d_count = sounds
            .iter()
            .filter(|ev| matches!(ev, SoundEvent::PlaySfx(0x2d)))
            .count();
        assert_eq!(
            sfx_2d_count, 2,
            "Pass 2 must keep following stale next link to kj2 even after kj1 removed li"
        );
    }

    #[test]
    fn crafted_save_with_oob_confirm_load_slot_rejected_without_panic() {
        let assets = load_assets();
        let mut sim = KeenSim::new(&assets);
        sim.warp_to_level(&assets, 1, Difficulty::Normal);
        sim.state.mode = GameMode::PlayingLevel;
        sim.step(
            &assets,
            InputState {
                escape: true,
                ..Default::default()
            },
        );
        sim.step(&assets, InputState::default());
        assert!(matches!(sim.state.mode, GameMode::ControlPanel { .. }));

        let valid_json = sim.save_state_json().unwrap();
        let mut v: serde_json::Value = serde_json::from_str(&valid_json).unwrap();
        v["state"]["mode"]["control-panel"]["editing_slot"] = serde_json::Value::Null;
        v["state"]["mode"]["control-panel"]["dialog"] = serde_json::json!({
            "confirm": {
                "line1": "TEST",
                "line2": "TEST",
                "line3": "TEST",
                "action": { "load-slot": 9 }
            }
        });
        let crafted = serde_json::to_string(&v).unwrap();
        assert!(
            sim.load_state_json(&assets, &crafted).is_err(),
            "Save state with Confirm LoadSlot >= 6 must be rejected"
        );

        // Even if set directly in memory, stepping with 'y' must not panic
        if let GameMode::ControlPanel { ref mut dialog, .. } = sim.state.mode {
            *dialog = Some(ControlDialog::Confirm {
                line1: "TEST".to_string(),
                line2: "TEST".to_string(),
                line3: "TEST".to_string(),
                action: ControlAction::LoadSlot(9),
            });
        }
        sim.step(
            &assets,
            InputState {
                typed_char: Some('y'),
                ..Default::default()
            },
        );
    }

    #[test]
    fn rewind_restores_cheats_and_prev_input() {
        let assets = load_assets();
        let mut sim = KeenSim::new(&assets);
        sim.warp_to_level(&assets, 1, Difficulty::Normal);
        sim.state.mode = GameMode::PlayingLevel;
        sim.cheats.god_mode = true;

        // Prime prev_input.escape = true on the snapshot
        sim.step(
            &assets,
            InputState {
                escape: true,
                ..Default::default()
            },
        );
        assert!(matches!(sim.state.mode, GameMode::ControlPanel { .. }));
        sim.state.mode = GameMode::PlayingLevel;
        sim.push_rewind_snapshot();

        // Trigger pit death (clears god_mode) and clear prev_input.escape
        let pit_y = sim.state.scroll_max_y + 0xe00;
        sim.state.objs[0].state = 0x11a2;
        sim.state.objs[0].y = pit_y;
        sim.state.objs[0].recompute_bounds(&assets);
        sim.step(&assets, InputState::default());
        assert!(!sim.cheats.god_mode, "Pit death must clear god_mode");

        assert!(sim.step_rewind(&assets));
        assert!(
            sim.cheats.god_mode,
            "Rewind must restore KeenSim.cheats.god_mode"
        );

        // Stepping with escape held must NOT re-open ControlPanel if prev_input.escape was restored
        sim.step(
            &assets,
            InputState {
                escape: true,
                ..Default::default()
            },
        );
        assert!(
            matches!(sim.state.mode, GameMode::PlayingLevel),
            "Rewind must restore prev_input.escape so a still-held Escape does not trigger a rising edge"
        );
    }

    #[test]
    fn wall_clock_hundredths_serialized_and_level_load_replay_is_deterministic() {
        let assets = load_assets();
        let mut sim_a = KeenSim::new(&assets);
        sim_a.new_game(&assets, Difficulty::Normal);
        sim_a.state.wall_clock_hundredths = Some(57);

        let json = sim_a.save_state_json().unwrap();
        let mut sim_b = KeenSim::new(&assets);
        sim_b.load_state_json(&assets, &json).unwrap();
        assert_eq!(sim_b.state.wall_clock_hundredths, Some(57));

        // Transition LevelIntro -> PlayingLevel must produce identical deterministic RNG
        for (label, clock_seed) in [("Some(57)", Some(57)), ("None", None)] {
            let mut s1 = KeenSim::new(&assets);
            let mut s2 = KeenSim::new(&assets);
            s1.warp_to_level(&assets, 1, Difficulty::Normal);
            s2.warp_to_level(&assets, 1, Difficulty::Normal);
            s1.state.wall_clock_hundredths = clock_seed;
            s2.state.wall_clock_hundredths = clock_seed;

            let confirm = InputState {
                start_confirm: true,
                ..Default::default()
            };
            s1.step(&assets, confirm);
            s2.step(&assets, confirm);
            assert!(matches!(s1.state.mode, GameMode::PlayingLevel));
            assert_eq!(
                (s1.state.rnd_index, s1.state.objs[0].x, s1.state.objs[0].y),
                (s2.state.rnd_index, s2.state.objs[0].x, s2.state.objs[0].y),
                "Replay across level load ({label}) must be deterministic"
            );
        }
    }

    #[test]
    fn load_state_json_applies_c_load_fixups() {
        let assets = load_assets();
        let mut sim = KeenSim::new(&assets);
        sim.warp_to_level(&assets, 1, Difficulty::Normal);
        sim.state.mode = GameMode::PlayingLevel;

        // Compute expected recentered camera around Keen
        let mut expected_cam = sim.state.clone();
        expected_cam.origin_x = 0;
        expected_cam.origin_y = 0;
        crate::worldmap::update_camera_center(&assets, &mut expected_cam, 0);

        // Pollute camera, timers, latches, RNG, and object draw handles before saving
        sim.state.origin_x = 0;
        sim.state.origin_y = 0;
        sim.state.invuln_timer = 110;
        sim.state.scroll_lock = true;
        sim.state.switch_used_hold = true;
        sim.state.ctrl.jump_held = true;
        sim.state.ctrl.pogo_held = true;
        sim.state.ctrl.fire_held = true;
        sim.state.demo_two_button_hold = 5;
        sim.state.wall_clock_hundredths = Some(33);
        sim.state.rnd_index = 250;
        sim.state.lasttimecount = 999;
        sim.state.tics = 5;
        sim.state.objs[0].needtoredraw = 0;
        sim.state.objs[0].placed_sprite = Some(crate::obj::ExtraSprite {
            x: 1,
            y: 2,
            shapenum: 3,
            priority: 1,
        });

        let stunned_idx = crate::obj::get_new_obj(&mut sim.state).unwrap();
        sim.state.objs[stunned_idx].obclass = crate::obj::CLASS_STUNNED;
        sim.state.objs[stunned_idx].extra_sprite = Some(crate::obj::ExtraSprite {
            x: 10,
            y: 20,
            shapenum: 30,
            priority: 2,
        });
        let plat_idx = crate::obj::get_new_obj(&mut sim.state).unwrap();
        sim.state.objs[plat_idx].obclass = crate::obj::CLASS_PLATFORM;
        sim.state.objs[plat_idx].extra_sprite = Some(crate::obj::ExtraSprite::default());
        sim.state.objs[plat_idx].extra_sprite2 = Some(crate::obj::ExtraSprite::default());

        let json = sim.save_state_json().unwrap();
        let mut sim2 = KeenSim::new(&assets);
        sim2.load_state_json(&assets, &json).unwrap();

        assert_eq!(sim2.state.origin_x, expected_cam.origin_x);
        assert_eq!(sim2.state.origin_y, expected_cam.origin_y);
        assert_eq!(sim2.state.invuln_timer, 0);
        assert!(!sim2.state.scroll_lock);
        assert!(!sim2.state.switch_used_hold);
        assert!(!sim2.state.ctrl.jump_held);
        assert!(!sim2.state.ctrl.pogo_held);
        assert!(!sim2.state.ctrl.fire_held);
        assert_eq!(sim2.state.demo_two_button_hold, 0);
        assert_eq!(sim2.state.rnd_index, 33);
        assert_eq!(sim2.state.lasttimecount, crate::world::DEMOTICS);
        assert_eq!(sim2.state.tics, crate::world::DEMOTICS);
        assert_eq!(sim2.state.objs[0].needtoredraw, 1);
        assert!(sim2.state.objs[0].placed_sprite.is_none());
        assert!(sim2.state.objs[stunned_idx].extra_sprite.is_none());
        assert!(sim2.state.objs[plat_idx].extra_sprite.is_none());
        assert!(sim2.state.objs[plat_idx].extra_sprite2.is_none());
    }

    #[test]
    fn portrait_dialogs_and_cheat_window_y_offsets() {
        let assets = load_assets();
        let mut sim = KeenSim::new(&assets);
        sim.display.widescreen = false;
        sim.warp_to_level(&assets, 1, Difficulty::Normal);
        sim.state.origin_x = 0x200; // pelpan == 0
        sim.state.fade_level = 3;
        let pal = sim.display.palette.rgba_table();

        // 1. None speaker (B-A-T cheat): 20x7 centered window -> wy = ((25 - 7) / 2) * 8 = 72; text starts at wy + 2 = 74
        sim.state.mode = GameMode::NpcDialog {
            pages: vec![DialogPage {
                speaker: DialogSpeaker::None,
                header: None,
                body: "MMMM".into(),
                extra_pic: None,
                wait_tics: 0,
            }],
            page_idx: 0,
            lock_ticks: 0,
            outcome: DialogOutcome::ResumeLevel,
            music: None,
        };
        let mut fb_none = Vec::new();
        let (w, _) = render_frame(&sim, &assets, &mut fb_none);
        let wy_none = ((25 - 7) / 2) * 8;
        let top_black_none = (wy_none..wy_none + 16)
            .find(|&y| (80..240).any(|x| px_at(&fb_none, w, x, y) == pal[0]))
            .expect("Must draw text in plain dialog");
        assert!(
            top_black_none >= wy_none + 2 && top_black_none < wy_none + 4,
            "Plain dialog text must start at wy + 2 (found top black pixel at {top_black_none}, wy={wy_none})"
        );

        // 2. PortraitSide::Left (Council Elder): 26x8 centered -> wy = ((25 - 8) / 2) * 8 = 64; text starts at wy + 6 = 70
        sim.state.mode = GameMode::NpcDialog {
            pages: vec![DialogPage {
                speaker: DialogSpeaker::CouncilElder,
                header: None,
                body: "MMMM".into(),
                extra_pic: None,
                wait_tics: 0,
            }],
            page_idx: 0,
            lock_ticks: 0,
            outcome: DialogOutcome::ResumeLevel,
            music: None,
        };
        let mut fb_left = Vec::new();
        render_frame(&sim, &assets, &mut fb_left);
        let wy_port = ((25 - 8) / 2) * 8;
        let wx_port = ((40 - 26) / 2) * 8;
        let top_black_left = (wy_port..wy_port + 20)
            .find(|&y| (wx_port + 0x30..wx_port + 26 * 8).any(|x| px_at(&fb_left, w, x, y) == pal[0]))
            .expect("Must draw text in left portrait dialog");
        assert!(
            top_black_left >= wy_port + 6,
            "Left portrait text must start at wy + 6 (found {top_black_left}, wy={wy_port})"
        );

        // 3. PortraitSide::Right (KeenNormal): text starts at wy + 12 = 76
        sim.state.mode = GameMode::NpcDialog {
            pages: vec![DialogPage {
                speaker: DialogSpeaker::KeenNormal,
                header: None,
                body: "MMMM".into(),
                extra_pic: None,
                wait_tics: 0,
            }],
            page_idx: 0,
            lock_ticks: 0,
            outcome: DialogOutcome::ResumeLevel,
            music: None,
        };
        let mut fb_right = Vec::new();
        render_frame(&sim, &assets, &mut fb_right);
        let top_black_right = (wy_port..wy_port + 24)
            .find(|&y| (wx_port..wx_port + 26 * 8 - 0x30).any(|x| px_at(&fb_right, w, x, y) == pal[0]))
            .expect("Must draw text in right portrait dialog");
        assert!(
            top_black_right >= wy_port + 12,
            "Right portrait text must start at wy + 12 (found {top_black_right}, wy={wy_port})"
        );
    }

    #[test]
    fn paddle_war_odd_x_ball_quantization_and_ball_advance_after_point() {
        let assets = load_assets();
        let mut sim = KeenSim::new(&assets);
        sim.display.widescreen = false;
        sim.state.fade_level = 3;
        let pal = sim.display.palette.rgba_table();

        // 1. Odd x ball uses sprite 126 at (x & !1), matching EGA VWB_DrawSprite byte/even quantization
        let spr126 = assets.ega.sprite_by_chunk(126).unwrap();
        sim.state.mode = GameMode::PaddleWar {
            kx: 150,
            cx: 150,
            bx: 151 << 2,
            by: 100 << 2,
            bdx: 0,
            bdy: 3,
            ball: true,
            killball: false,
            lastscore: false,
            balltime: 0,
            speedup: 10,
            cycle: 0,
            kscore: 0,
            cscore: 0,
            result: None,
            return_to_world: false,
            return_to_panel: true,
        };
        let mut fb = Vec::new();
        let (w, _) = render_frame(&sim, &assets, &mut fb);
        let (brow, bcol, bcolor) = (0..spr126.bitmap.height as usize)
            .find_map(|r| {
                (0..spr126.bitmap.width as usize).find_map(|c| {
                    let v = spr126.bitmap.pixels[r * spr126.bitmap.width as usize + c];
                    (v != ck4_formats::TRANSPARENT).then_some((r, c, pal[(v & 0x0f) as usize]))
                })
            })
            .unwrap();
        let expected_x = (151 & !1) + (spr126.meta.orgx >> 4) as i32 + bcol as i32;
        let expected_y = 100 + (spr126.meta.orgy >> 4) as i32 + brow as i32;
        assert_eq!(px_at(&fb, w, expected_x, expected_y), bcolor);

        // 2. Non-winning point still executes `by += bdy` on the scoring tic
        let by_start = (crate::attract::BALL_MAX_Y << 2) - 1;
        sim.state.mode = GameMode::PaddleWar {
            kx: 150,
            cx: 150,
            bx: 150 << 2,
            by: by_start,
            bdx: 0,
            bdy: 6,
            ball: true,
            killball: false,
            lastscore: false,
            balltime: 0,
            speedup: 10,
            cycle: 0,
            kscore: 0,
            cscore: 0,
            result: None,
            return_to_world: false,
            return_to_panel: true,
        };
        sim.state.tics = 1;
        let mut sounds = Vec::new();
        let mut ctx = SimCtx {
            assets: &assets,
            sounds: &mut sounds,
            cheats: CheatFlags::default(),
            assist: AssistSettings::default(),
            display: DisplayConfig::default(),
        };
        crate::attract::step_paddle_war(&mut ctx, &mut sim.state, &InputState::default(), &InputState::default());
        if let GameMode::PaddleWar { by, killball, cscore, .. } = sim.state.mode {
            assert!(killball);
            assert_eq!(cscore, 1);
            assert_eq!(by, by_start + 6, "C still executes by += bdy after a non-winning point");
        } else {
            panic!("Expected PaddleWar");
        }
    }

    #[test]
    fn ega_pel_pan_shifts_windows_and_limits_scroll_to_even_pixels() {
        let assets = load_assets();
        let mut sim = KeenSim::new(&assets);
        sim.display.widescreen = false;
        sim.warp_to_level(&assets, 1, Difficulty::Normal);
        sim.state.mode = GameMode::PlayingLevel;

        // Odd pixel scroll_x (origin_x = 0x210 => pixel 33) must match even pixel 32
        sim.state.origin_x = 0x200;
        let mut fb_even = Vec::new();
        render_frame(&sim, &assets, &mut fb_even);

        sim.state.origin_x = 0x210;
        let mut fb_odd = Vec::new();
        render_frame(&sim, &assets, &mut fb_odd);
        assert_eq!(fb_even, fb_odd, "EGA scrolling must quantize to even pixels");

        // nopanflag quantizes scroll to 8-px multiples and yields ega_pel_pan == 0
        sim.state.nopanflag = true;
        assert_eq!(crate::renderer::ega_pel_pan(&sim.state), 0);
        sim.state.origin_x = 0x240; // pixel 36 -> quantized to 32
        let mut fb_nopan = Vec::new();
        render_frame(&sim, &assets, &mut fb_nopan);
        assert_eq!(fb_nopan, fb_even, "nopanflag must quantize scroll to 8-px boundary");

        // Non-zero pelpan shifts centered windows left by (origin_x >> 4) & 6
        sim.state.nopanflag = false;
        sim.state.origin_x = 0x260; // pixel 38 => pelpan = 6
        assert_eq!(crate::renderer::ega_pel_pan(&sim.state), 6);
        sim.state.mode = GameMode::GameOver { timer: 100 };
        let mut fb_go = Vec::new();
        let (w, _) = render_frame(&sim, &assets, &mut fb_go);
        let pal = sim.display.palette.rgba_table();
        let wy = ((25 - 3) / 2) * 8;
        let wx_pel = ((40 - 16) / 2) * 8 - 6; // 96 - 6 = 90
        // Left edge of tile8m[3] inside window border is at wx_pel - 8 = 82, right of window fill stops at 90 + 128 = 218
        assert_eq!(px_at(&fb_go, w, wx_pel, wy), pal[15]);
        assert_ne!(px_at(&fb_go, w, 96 + 127, wy), pal[15], "Window right edge must shift left by pelpan=6");
    }

    #[test]
    fn sprite_draw_order_within_priority_changes_after_reactivation() {
        let assets = load_assets();
        let mut sim = KeenSim::new(&assets);
        sim.display.widescreen = false;
        let pal = sim.display.palette.rgba_table();
        sim.warp_to_level(&assets, 1, Difficulty::Normal);
        sim.state.mode = GameMode::PlayingLevel;
        // Clear other actors except player
        for i in 2..sim.state.objs.len() {
            if sim.state.objs[i].used {
                crate::obj::remove_obj(&mut sim.state, i);
            }
        }

        let a = crate::obj::get_new_obj(&mut sim.state).unwrap();
        let b = crate::obj::get_new_obj(&mut sim.state).unwrap();
        let target_x = ((sim.state.origin_x >> 4) + 120) & !7;
        let target_y = (sim.state.origin_y >> 4) + 90;

        // Pick two static drawable states (tictime == 0, think_addr == 0, react_addr != 0)
        // so stepping doesn't mutate their shape/state while testing Pass-3 placement order.
        let mut static_states = assets
            .exe
            .states
            .iter()
            .filter(|&(_, s)| {
                s.tictime == 0
                    && s.think_addr == 0
                    && s.react_addr != 0
                    && s.left_shape >= 124
                    && assets.ega.sprite_by_chunk(s.left_shape as usize).is_some()
            })
            .map(|(&addr, s)| (addr, s.left_shape));
        let (state_a, shape_a) = static_states.next().unwrap();
        let (state_b, shape_b) = static_states
            .find(|&(_, sh)| sh != shape_a)
            .unwrap();
        let spr_a = assets.ega.sprite_by_chunk(shape_a as usize).unwrap();
        let spr_b = assets.ega.sprite_by_chunk(shape_b as usize).unwrap();

        for (idx, st, sh, spr) in [(a, state_a, shape_a, spr_a), (b, state_b, shape_b, spr_b)] {
            let ob = &mut sim.state.objs[idx];
            ob.used = true;
            ob.active = crate::obj::ACTIVE_ALWAYS;
            ob.clipping = 0;
            ob.priority = 1;
            ob.state = st;
            ob.shapenum = sh;
            ob.needtoredraw = 1;
            ob.x = (target_x << 4) - spr.meta.orgx as i32;
            ob.y = (target_y << 4) - spr.meta.orgy as i32;
            ob.recompute_bounds(&assets);
        }

        // Lock scroll and keep Keen (objs[0]) invisible so camera and foreground priority don't obscure target
        sim.state.scroll_lock = true;
        sim.state.objs[0].shapenum = 0;

        // Find overlapping pixel with differing non-transparent colors
        let (ov_r, ov_c, col_a, col_b) = (0..spr_a.bitmap.height.min(spr_b.bitmap.height) as usize)
            .find_map(|r| {
                (0..spr_a.bitmap.width.min(spr_b.bitmap.width) as usize).find_map(|c| {
                    let ca = spr_a.bitmap.pixels[r * spr_a.bitmap.width as usize + c];
                    let cb = spr_b.bitmap.pixels[r * spr_b.bitmap.width as usize + c];
                    if ca != ck4_formats::TRANSPARENT && cb != ck4_formats::TRANSPARENT && ca != cb {
                        Some((r, c, pal[(ca as usize) & 0x0f], pal[(cb as usize) & 0x0f]))
                    } else {
                        None
                    }
                })
            })
            .unwrap();
        let px_x = target_x + ov_c as i32 - ((sim.state.origin_x >> 4) & !1);
        let px_y = target_y + ov_r as i32 - (sim.state.origin_y >> 4);

        // Clear any pre-existing foreground-priority tiles under our probe pixel cleanly
        let probe_tx = (target_x + ov_c as i32) / 16;
        let probe_ty = (target_y + ov_r as i32) / 16;
        let mw = sim.state.map_width as usize;
        sim.state.fg_plane[probe_ty as usize * mw + probe_tx as usize] = 0;

        // Run a frame so A places first (sprite_order 1), then B places second (sprite_order 2, at head -> underneath A)
        sim.state.play_first_frame = true;
        sim.step(&assets, InputState::default());
        let mut fb1 = Vec::new();
        let (w, _) = render_frame(&sim, &assets, &mut fb1);
        assert_eq!(px_at(&fb1, w, px_x, px_y), col_a, "Older sprite A must draw on top of newer sprite B");

        // Scratch A (e.g. offscreen cull) and reactivate it: A gets newer sprite_order (at head) -> B draws on top of A
        sim.state.objs[a].placed_sprite = None;
        sim.state.objs[a].sprite_order = 0;
        sim.state.objs[a].needtoredraw = 1;
        for _ in 0..3 {
            sim.step(&assets, InputState::default());
        }
        let mut fb2 = Vec::new();
        render_frame(&sim, &assets, &mut fb2);
        assert!(sim.state.objs[a].sprite_order > sim.state.objs[b].sprite_order);
        assert_eq!(px_at(&fb2, w, px_x, px_y), col_b, "Reactivated sprite A moves to head of priority list (underneath B)");
    }

    #[test]
    fn control_panel_slot_frame_width_flash_option_text_subcard_cursors_and_exit_audio() {
        use crate::attract::{PADDLE_PANEL_EX, PADDLE_PANEL_SX, PADDLE_PANEL_SY};
        let assets = load_assets();
        let mut sim = KeenSim::new(&assets);
        sim.display.widescreen = false;
        sim.warp_to_level(&assets, 1, Difficulty::Normal);
        sim.state.mode = GameMode::PlayingLevel;
        let pal = sim.display.palette.rgba_table();

        // Open Control Panel -> Save Game card (cursor 2)
        sim.step(&assets, InputState { escape: true, ..Default::default() });
        sim.step(&assets, InputState::default());
        sim.step(&assets, InputState { up: true, ..Default::default() });
        sim.step(&assets, InputState::default());
        sim.step(&assets, InputState { up: true, ..Default::default() });
        sim.step(&assets, InputState::default());
        sim.step(&assets, InputState { enter: true, ..Default::default() });
        sim.step(&assets, InputState::default());

        let ix = (PADDLE_PANEL_SX + 4 + 7) & !7; // 80
        let box_y = PADDLE_PANEL_SY + 3 + 12;
        let bw = PADDLE_PANEL_EX - PADDLE_PANEL_SX - 12; // 148
        let right_edge_x = ix + bw; // inclusive right edge ix + (CtlPanelW - 12) = 228

        if let GameMode::ControlPanel { ref mut flash_tick, .. } = sim.state.mode {
            *flash_tick = 0; // blink_on = true
        }
        let mut fb_on = Vec::new();
        let (w, _) = render_frame(&sim, &assets, &mut fb_on);
        assert_eq!(
            px_at(&fb_on, w, right_edge_x, box_y),
            pal[10],
            "Slot frame right edge at ix + bw must be pal[10] when blink_on"
        );

        if let GameMode::ControlPanel { ref mut flash_tick, .. } = sim.state.mode {
            *flash_tick = 35; // blink_on = false
        }
        let mut fb_off = Vec::new();
        render_frame(&sim, &assets, &mut fb_off);
        assert_eq!(
            px_at(&fb_off, w, right_edge_x, box_y),
            pal[2],
            "Selected slot frame must flash between pal[10] and pal[2]"
        );

        // Move down to slot 1, press Esc -> return to Main; re-enter Save Game -> cursor still at 1!
        sim.step(&assets, InputState { down: true, ..Default::default() });
        sim.step(&assets, InputState::default());
        sim.step(&assets, InputState { escape: true, ..Default::default() });
        sim.step(&assets, InputState::default());
        sim.step(&assets, InputState { enter: true, ..Default::default() });
        sim.step(&assets, InputState::default());
        if let GameMode::ControlPanel { ref stack, .. } = sim.state.mode {
            assert_eq!(stack.last(), Some(&(ControlCard::SaveGame, 1)), "Sub-card cursor must persist");
        } else {
            panic!("Expected ControlPanel");
        }

        // Back to Main -> Configure -> Sound: opens at panel_sound_choice (2), select PC Speaker (1) -> no immediate SetSfxDevice
        sim.step(&assets, InputState { escape: true, ..Default::default() });
        sim.step(&assets, InputState::default());
        sim.step(&assets, InputState { down: true, ..Default::default() }); // Main: 2 -> 3 Configure
        sim.step(&assets, InputState::default());
        sim.step(&assets, InputState { enter: true, ..Default::default() });
        sim.step(&assets, InputState::default());
        sim.step(&assets, InputState { enter: true, ..Default::default() }); // Configure[0] = Sound
        sim.step(&assets, InputState::default());
        if let GameMode::ControlPanel { ref stack, .. } = sim.state.mode {
            assert_eq!(stack.last(), Some(&(ControlCard::Sound, 2)), "Sound card must open at active choice");
        }
        sim.sound_queue.clear();
        sim.step(&assets, InputState { up: true, ..Default::default() });
        sim.step(&assets, InputState::default());
        sim.step(&assets, InputState { enter: true, ..Default::default() }); // Pick PC Speaker (1)
        assert!(
            !sim.sound_queue.iter().any(|e| matches!(e, SoundEvent::SetSfxDevice(_))),
            "SoundRadio must defer SetSfxDevice until exiting ControlPanel"
        );
        assert_eq!(sim.state.sfx_device, 2);

        // Esc -> Configure -> Down to Music (1) -> Enter: opens at 1, select No Music (0) -> deferred!
        sim.step(&assets, InputState { escape: true, ..Default::default() });
        sim.step(&assets, InputState::default());
        sim.step(&assets, InputState { down: true, ..Default::default() });
        sim.step(&assets, InputState::default());
        sim.step(&assets, InputState { enter: true, ..Default::default() });
        sim.step(&assets, InputState::default());
        if let GameMode::ControlPanel { ref stack, .. } = sim.state.mode {
            assert_eq!(stack.last(), Some(&(ControlCard::Music, 1)));
        }
        sim.step(&assets, InputState { up: true, ..Default::default() });
        sim.step(&assets, InputState::default());
        sim.step(&assets, InputState { enter: true, ..Default::default() });
        assert!(
            !sim.sound_queue.iter().any(|e| matches!(e, SoundEvent::SetMusicEnabled(_))),
            "MusicRadio must defer SetMusicEnabled until exiting ControlPanel"
        );

        // Esc -> Configure -> Down to Options (2) -> Enter -> check "Two-button firing now on/off" and "SVGA compatibility now on/off"
        sim.step(&assets, InputState { escape: true, ..Default::default() });
        sim.step(&assets, InputState::default());
        sim.step(&assets, InputState { down: true, ..Default::default() });
        sim.step(&assets, InputState::default());
        sim.step(&assets, InputState { enter: true, ..Default::default() }); // Options
        sim.step(&assets, InputState::default());
        sim.step(&assets, InputState { down: true, ..Default::default() }); // Two-button firing
        sim.step(&assets, InputState::default());
        sim.step(&assets, InputState { enter: true, ..Default::default() });
        if let GameMode::ControlPanel { dialog: Some(ControlDialog::Info { ref line1, .. }), .. } = sim.state.mode {
            assert_eq!(line1, "Two-button firing now on");
        } else {
            panic!("Expected Two-button firing Info dialog");
        }
        sim.step(&assets, InputState { any_key: true, ..Default::default() });
        sim.step(&assets, InputState::default());
        sim.step(&assets, InputState { down: true, ..Default::default() }); // Fix jerky
        sim.step(&assets, InputState::default());
        sim.step(&assets, InputState { down: true, ..Default::default() }); // SVGA compat
        sim.step(&assets, InputState::default());
        sim.step(&assets, InputState { enter: true, ..Default::default() });
        if let GameMode::ControlPanel { dialog: Some(ControlDialog::Info { ref line1, .. }), .. } = sim.state.mode {
            assert_eq!(line1, "SVGA compatibility now on");
        } else {
            panic!("Expected SVGA compatibility Info dialog");
        }
        sim.step(&assets, InputState { any_key: true, ..Default::default() });
        sim.step(&assets, InputState::default());

        // Esc twice to Main -> Down to Return to Game (cursor 4) -> Enter exits and applies both audio choices
        sim.step(&assets, InputState { escape: true, ..Default::default() });
        sim.step(&assets, InputState::default());
        sim.step(&assets, InputState { escape: true, ..Default::default() });
        sim.step(&assets, InputState::default());
        sim.step(&assets, InputState { down: true, ..Default::default() });
        sim.step(&assets, InputState::default());
        sim.sound_queue.clear();
        sim.step(&assets, InputState { enter: true, ..Default::default() });
        assert_eq!(sim.panel_sound_choice, 1);
        assert_eq!(sim.panel_music_choice, 0);
        assert_eq!(sim.state.sfx_device, 1);
        assert!(sim.sound_queue.contains(&SoundEvent::SetSfxDevice(1)));
        assert!(sim.sound_queue.contains(&SoundEvent::SetMusicEnabled(false)));
    }

    #[test]
    fn blink_timers_count_tics_not_steps() {
        let assets = load_assets();
        let mut sim = KeenSim::new(&assets);
        sim.warp_to_level(&assets, 1, Difficulty::Normal);
        sim.state.mode = GameMode::ControlPanel {
            stack: vec![(ControlCard::Main, 0)],
            ingame: false,
            dirty: false,
            return_to: ControlReturn::Attract { cycle_step: 0 },
            dialog: None,
            editing_slot: None,
            edit_cursor: None,
            flash_tick: 10,
            sound_choice: 2,
            music_choice: 1,
            two_button_firing: false,
            fix_jerky: false,
            svga_compat: false,
        };
        sim.state.tics = 3;
        let mut sounds = Vec::new();
        {
            let mut ctx = SimCtx {
                assets: &assets,
                sounds: &mut sounds,
                cheats: CheatFlags::default(),
                assist: AssistSettings::default(),
                display: DisplayConfig::default(),
            };
            sim.step_control_panel(&mut ctx, &InputState::default(), &InputState::default());
        }
        if let GameMode::ControlPanel { flash_tick, .. } = sim.state.mode {
            assert_eq!(flash_tick, 13, "ControlPanel flash_tick must advance by state.tics");
        } else {
            panic!("Expected ControlPanel");
        }

        sim.open_high_scores(&assets);
        if let GameMode::HighScores {
            ref mut entering_slot,
            ref mut cursor_blink,
            ..
        } = sim.state.mode
        {
            *entering_slot = Some(0);
            *cursor_blink = 20;
        }
        sim.state.tics = 4;
        {
            let mut ctx = SimCtx {
                assets: &assets,
                sounds: &mut sounds,
                cheats: CheatFlags::default(),
                assist: AssistSettings::default(),
                display: DisplayConfig::default(),
            };
            sim.step_high_scores(&mut ctx, &InputState::default(), &InputState::default());
        }
        if let GameMode::HighScores { cursor_blink, .. } = sim.state.mode {
            assert_eq!(cursor_blink, 24, "HighScores cursor_blink must advance by state.tics");
        } else {
            panic!("Expected HighScores");
        }
    }

    #[test]
    fn credit_pic_odd_byte_width_demo_sign_origin_negative_numbers_zero_outline_and_white_flash() {
        let mut custom_assets = load_assets();
        let mut sim = KeenSim::new(&custom_assets);
        sim.display.widescreen = false;
        let pal = sim.display.palette.rgba_table();

        // 1. White-flash fade levels 4 and 5 + start_fade_up / start_fade_down
        assert_eq!(crate::renderer::EGA_FADE_PALETTES[5], [0x1f; 16]);
        let pal5 = crate::renderer::fade_palette(sim.display.palette, 5);
        assert!(pal5.iter().all(|c| *c == pal[15]), "Fade level 5 must remap all 16 colors to bright white");
        crate::world::start_fade_up(&mut sim.state);
        assert!(sim.state.is_screen_faded() || sim.state.fade_level == 3);
        for _ in 0..12 {
            crate::world::step_palette_fade(&mut sim.state, 1);
        }
        assert_eq!(sim.state.fade_level, 5);
        assert!(sim.state.is_screen_faded());
        crate::world::start_fade_down(&mut sim.state);
        for _ in 0..12 {
            crate::world::step_palette_fade(&mut sim.state, 1);
        }
        assert_eq!(sim.state.fade_level, 3);
        assert!(!sim.state.is_screen_faded());

        // 2. Demo sign draws at fixed F_E310 origin (origin_x + 0x800, origin_y + 0x80), not centered on widescreen
        sim.display.widescreen = true;
        sim.warp_to_level(&custom_assets, 1, Difficulty::Normal);
        // Set origin well inside map interior so widescreen cam_x/cam_y aren't edge-clamped
        sim.state.origin_x = 0x1000;
        sim.state.origin_y = 0x0600;
        sim.state.is_demo = true;
        sim.state.mode = GameMode::DemoPlayback {
            demo_idx: 0,
            offset: 0,
            count_left: 1,
            current_byte: 0,
            phase: 0,
            demo_done: false,
            cycle_step: 0,
        };
        let demo_spr = custom_assets.ega.sprite_by_chunk(0x81).unwrap();
        let mut fb_demo = Vec::new();
        let (w_wide, _) = render_frame(&sim, &custom_assets, &mut fb_demo);
        let cam_x = ((sim.state.origin_x >> 4) & !1) - ((WIDE_W as i32 - CLASSIC_W as i32) / 2);
        let cam_y = (sim.state.origin_y >> 4) - ((WIDE_H as i32 - CLASSIC_H as i32) / 2);
        let expected_dx = crate::renderer::quantize_sprite_x(
            (sim.state.origin_x + 0x800 + demo_spr.meta.orgx as i32) >> 4,
            demo_spr.meta.shifts,
        ) - cam_x;
        let expected_dy = ((sim.state.origin_y + 0x80 + demo_spr.meta.orgy as i32) >> 4) - cam_y;
        let (dr, dc, dcol) = (0..demo_spr.bitmap.height as usize)
            .find_map(|r| {
                (0..demo_spr.bitmap.width as usize).find_map(|c| {
                    let v = demo_spr.bitmap.pixels[r * demo_spr.bitmap.width as usize + c];
                    (v != ck4_formats::TRANSPARENT).then_some((r, c, pal[(v & 0x0f) as usize]))
                })
            })
            .unwrap();
        assert_eq!(
            px_at(&fb_demo, w_wide, expected_dx + dc as i32, expected_dy + dr as i32),
            dcol,
            "Demo sign 0x81 must draw at F_E310 world origin"
        );

        // 3. Negative lives on StatusScreen and ScoreBox render TILE8[0x27] ('-') instead of clamping to 0
        sim.display.widescreen = false;
        sim.state.is_demo = false;
        sim.state.lives = -1;
        sim.state.mode = GameMode::StatusScreen {
            scroll_y: 0,
            closing: false,
            return_to_world: false,
        };
        let mut fb_neg = Vec::new();
        let (w_cls, _) = render_frame(&sim, &custom_assets, &mut fb_neg);
        let minus_tile = &custom_assets.ega.tile8[0x27];
        for r in 0..8usize {
            for c in 0..8usize {
                assert_eq!(
                    px_at(&fb_neg, w_cls, 0x80 + c as i32, 0x80 + r as i32),
                    pal[(minus_tile[r * 8 + c] as usize) & 0x0f],
                    "Negative lives on StatusScreen must draw '-' tile"
                );
            }
        }

        // 4. Credit pic X formula (0x14 - (byte_w >> 1)) * 8 matches 0x6B odd byte width (e.g., byte_w=5 -> cx=144, not 140)
        sim.state.mode = GameMode::TerminatorIntro {
            phase: TerminatorPhase::Pan {
                acc: 0,
                lim: 1000,
                credit_idx: 3, // pic 0x6B or check formula against all 4 credit pics
                credit_y: 0x64,
                credit_step: 1,
                credit_last_y: 0,
            },
            cycle_step: 0,
        };
        let credit_chunk = custom_assets.exe.terminator_credit_pics[3] as usize;
        if let Some(cpic) = custom_assets.ega.pic_by_chunk(credit_chunk) {
            let expected_cx = (0x14 - ((cpic.width as i32 >> 3) >> 1)) * 8;
            let mut fb_cred = Vec::new();
            let (w_c, _) = render_frame(&sim, &custom_assets, &mut fb_cred);
            let cred_pal = sim.display.palette.remap_ega_registers(
                &custom_assets.exe.terminator_pal2[..16].try_into().unwrap_or([0; 16]),
            );
            let (cr, cc, c_exp) = (0..cpic.height as usize)
                .find_map(|r| {
                    (0..cpic.width as usize).find_map(|c| {
                        let v = cpic.pixels[r * cpic.width as usize + c];
                        ((v & 0x03) != 0).then_some((r, c, cred_pal[((v & 0x03) << 2) as usize]))
                    })
                })
                .unwrap();
            assert_eq!(
                px_at(&fb_cred, w_c, expected_cx + cc as i32, 0x64 - (cpic.height as i32 / 2) + cr as i32),
                c_exp
            );
        }

        // 5. render_terminator_scale_up does not panic on zero-height terminator_keen outline
        if let Some(ref mut tk) = std::sync::Arc::get_mut(&mut custom_assets.ega).unwrap().terminator_keen {
            tk.row_spans.clear();
        }
        sim.state.mode = GameMode::TerminatorIntro {
            phase: TerminatorPhase::ScaleUp { step: 5 },
            cycle_step: 0,
        };
        let mut fb_empty = Vec::new();
        render_frame(&sim, &custom_assets, &mut fb_empty);
    }

    #[test]
    fn sim_sound_playing_ignores_sound_0_and_masked_or_pixel_blits_with_bitwise_or() {
        let mut custom_assets = load_assets();
        let mut sim = KeenSim::new(&custom_assets);
        sim.display.widescreen = false;
        sim.warp_to_level(&custom_assets, 1, Difficulty::Normal);
        sim.state.mode = GameMode::PlayingLevel;

        // 1. KeenSim::sound_playing() returns None for sound 0 and waiting_for_sound does not stall on sound 0
        sim.state.active_sfx_id = Some(0);
        sim.state.sfx_tics_left = 10;
        sim.state.waiting_for_sound = true;
        assert_eq!(sim.sound_playing(), None);
        let kx = sim.state.objs[0].x;
        sim.step(
            &custom_assets,
            InputState {
                right: true,
                ..Default::default()
            },
        );
        assert!(!sim.state.waiting_for_sound);
        assert!(sim.state.objs[0].x != kx || sim.state.tick > 0);

        // 2. Masked pixel with MASK_OR_FLAG | c ORs colour bits onto existing background pixel
        let mut sim_or = KeenSim::new(&custom_assets);
        sim_or.display.widescreen = false;
        let pal = sim_or.display.palette.rgba_table();
        // Inject a 1x1 picm into slot 0 (chunk 121) with (MASK_OR_FLAG | 4) at pixel (0, 0)
        if let Some(ref mut slot0) = std::sync::Arc::get_mut(&mut custom_assets.ega).unwrap().picms[0] {
            slot0.width = 1;
            slot0.height = 1;
            slot0.pixels = vec![ck4_formats::MASK_OR_FLAG | 4];
        }
        // ControlPanel draws picm 121 at (PADDLE_PANEL_SX & !7, PADDLE_PANEL_SY) = (72, 48).
        // Under ControlPanel, backdrop pixels at (72, 48) come from TitleScreen pic (not pal[0]);
        // pick a Dialog Confirm over ControlPanel where bg is drawn first, or check OR with known bg color!
        sim_or.state.mode = GameMode::ControlPanel {
            stack: vec![(ControlCard::Main, 0)],
            ingame: false,
            dirty: false,
            return_to: ControlReturn::Attract { cycle_step: 0 },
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
        let mut fb_bg = Vec::new();
        let (w, _) = render_frame(&sim_or, &custom_assets, &mut fb_bg);
        let bg_px = px_at(&fb_bg, w, 72, 48);
        let bg_idx = pal.iter().position(|c| *c == bg_px).unwrap();

        if let GameMode::ControlPanel { ref mut dialog, .. } = sim_or.state.mode {
            *dialog = Some(ControlDialog::Info {
                line1: "X".into(),
                line2: "Y".into(),
            });
        }
        let mut fb_or = Vec::new();
        render_frame(&sim_or, &custom_assets, &mut fb_or);
        assert_eq!(
            px_at(&fb_or, w, 72, 48),
            pal[(bg_idx | 4) & 0x0f],
            "Masked pixel with MASK_OR_FLAG | 4 must bitwise-OR colour 4 onto background pixel"
        );
    }
}
