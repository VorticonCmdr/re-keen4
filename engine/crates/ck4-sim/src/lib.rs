pub mod renderer;
pub mod sim;
pub mod sprites;
pub mod types;
pub mod world;

pub use renderer::{frame_dimensions, render_frame};
pub use sim::{
    KeenSim, MAX_REWIND_SNAPSHOTS, SFX_BUMP, SFX_CANDY, SFX_COUNCIL_RESCUED, SFX_DIE,
    SFX_DOOR_OPEN, SFX_ENTER_LEVEL, SFX_EXTRA_LIFE, SFX_JUMP, SFX_KEYGEM, SFX_LAND,
    SFX_LEVEL_COMPLETE, SFX_POGO, SFX_SHOT_WALL, SFX_STUNNER_FIRE, SFX_STUNNER_HIT, SFX_SWIM,
    SFX_SWITCH, SFX_WALK1, SFX_WALK2, SFX_WORLD_STEP,
};
pub use types::*;

#[cfg(test)]
mod tests {
    use super::*;
    use ck4_formats::Keen4Assets;
    use std::path::Path;

    fn load_assets() -> Keen4Assets {
        let game_dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../game");
        let exe = std::fs::read(game_dir.join("KEEN4.EXE")).unwrap();
        let ega = std::fs::read(game_dir.join("EGAGRAPH.CK4")).unwrap();
        let maps = std::fs::read(game_dir.join("GAMEMAPS.CK4")).unwrap();
        let audio = std::fs::read(game_dir.join("AUDIO.CK4")).unwrap();
        Keen4Assets::from_bytes(&exe, &ega, &maps, &audio).unwrap()
    }

    #[test]
    fn renders_title_world_and_level_with_rewind_and_save() {
        let assets = load_assets();
        let mut sim = KeenSim::new(&assets);
        let mut fb = Vec::new();

        // Title screen renders non-black pixels in widescreen & classic
        let (w, h) = render_frame(&sim, &assets, &mut fb);
        assert_eq!((w, h), (WIDE_W, WIDE_H));
        assert!(fb.chunks_exact(4).any(|p| p[0] > 0 || p[1] > 0 || p[2] > 0));

        // Warp to Border Village (Map 1)
        sim.warp_to_level(&assets, 1, Difficulty::Normal);
        assert!(matches!(sim.state.mode, GameMode::LevelIntro { map_idx: 1, .. }));
        sim.step(&assets, InputState { start_confirm: true, ..Default::default() });
        assert!(matches!(sim.state.mode, GameMode::PlayingLevel));

        let start_x = sim.state.keen.x;
        // Walk left + jump + pogo + fire
        for _ in 0..30 {
            sim.step(&assets, InputState { left: true, ..Default::default() });
        }
        assert!(sim.state.keen.x < start_x, "Keen should walk left");
        assert!(sim.state.keen.on_ground, "Keen should stay flush on floor without clipping");

        sim.step(&assets, InputState { pogo: true, ..Default::default() });
        let pogo_chunk = sprites::keen_level_sprite(&sim.state.keen);
        assert!(
            (211..=214).contains(&pogo_chunk),
            "Pogo must use sprites 211..214, got {pogo_chunk}"
        );
        assert!(assets.ega.pic_by_chunk(109).is_some(), "Title Screen pic 109 must exist");
        assert!(assets.ega.sprite_by_chunk(sprites::SPR_SCOREBOX).is_some(), "Scorebox sprite 253 must exist");

        sim.step(&assets, InputState { jump: true, ..Default::default() });
        sim.step(&assets, InputState { fire: true, ..Default::default() });
        assert!(sim.state.ammo < 5);

        let saved = sim.save_state_json().expect("save state JSON");
        assert!(sim.rewind.len() >= 3);
        assert!(sim.step_rewind(&assets));
        sim.load_state_json(&assets, &saved).expect("load state JSON");

        let (cw, ch) = {
            sim.display.widescreen = false;
            render_frame(&sim, &assets, &mut fb)
        };
        assert_eq!((cw, ch), (CLASSIC_W, CLASSIC_H));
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
            ("current_map", mutate_save(&saved, |v| v["state"]["current_map"] = 500.into())),
            ("map_idx", mutate_save(&saved, |v| {
                v["state"]["mode"] = serde_json::json!({"level-intro": {"map_idx": 77, "timer": 5}})
            })),
            ("map_width zero", mutate_save(&saved, |v| v["state"]["map_width"] = 0.into())),
            ("plane length", mutate_save(&saved, |v| {
                v["state"]["fg_plane"].as_array_mut().unwrap().pop();
            })),
            ("plane size mismatch", mutate_save(&saved, |v| v["state"]["map_height"] = 1.into())),
            ("non-finite keen.x", mutate_save(&saved, |v| {
                v["state"]["keen"]["x"] = serde_json::from_str("1e39").unwrap()
            })),
            ("standing_platform", mutate_save(&saved, |v| {
                v["state"]["keen"]["standing_platform"] = 100_000.into()
            })),
            ("next_extra_life", mutate_save(&saved, |v| v["state"]["next_extra_life"] = 0.into())),
            ("garbage", "{not json".to_string()),
        ];
        for (name, json) in cases {
            let err = sim.load_state_json(&assets, &json);
            assert!(err.is_err(), "case {name} should be rejected");
            assert_eq!(sim.state.current_map, before.current_map, "case {name} must not modify state");
            assert_eq!(sim.state.fg_plane, before.fg_plane, "case {name} must not modify state");
        }

        // A valid save still loads, and level completion / stepping are safe afterwards.
        sim.load_state_json(&assets, &saved).expect("valid save loads");
        sim.complete_current_level(&assets);
        for _ in 0..10 {
            sim.step(&assets, InputState::default());
        }
    }

    #[test]
    fn award_points_terminates_with_degenerate_threshold() {
        let assets = load_assets();
        let mut sim = KeenSim::new(&assets);
        sim.warp_to_level(&assets, 1, Difficulty::Normal);
        sim.state.next_extra_life = 0x8000_0001;
        sim.state.score = u32::MAX - 10;
        sim.complete_current_level(&assets);
        assert_eq!(sim.state.score, u32::MAX);
    }
}
