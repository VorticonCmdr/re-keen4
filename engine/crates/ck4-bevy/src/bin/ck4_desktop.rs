use bevy::prelude::*;
use bevy::window::WindowPlugin;
use ck4_audio::SAMPLE_RATE;
use ck4_bevy::{EngineRuntime, Keen4Plugin, ENGINE};
use ck4_formats::Keen4Assets;
use ck4_hd::loader::load_dir;
use ck4_sim::hd::GfxMode;
use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use std::path::PathBuf;

/// `ck4-desktop [game_dir] [--hd-debug <scale>] [--hd <pack_dir>]`.
fn main() {
    let mut game_arg: Option<PathBuf> = None;
    let mut hd_debug: Option<usize> = None;
    let mut hd_dir: Option<PathBuf> = None;
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        if arg == "--hd-debug" {
            let scale = args.next().and_then(|v| v.parse().ok());
            hd_debug = Some(scale.expect("--hd-debug needs a scale 2..6"));
        } else if arg == "--hd" {
            hd_dir = Some(PathBuf::from(args.next().expect("--hd needs a pack folder")));
        } else {
            game_arg = Some(PathBuf::from(arg));
        }
    }
    let game_base = game_arg
        .unwrap_or_else(|| {
            let local = PathBuf::from("game");
            if local.exists() {
                local
            } else {
                PathBuf::from("../game")
            }
        });
    let game_dir = ck4_formats::resolve_game_dir(&game_base);

    let exe_path = ck4_formats::find_game_exe(&game_dir)
        .expect("Missing KEEN4.EXE or KEEN4E.EXE in game directory");
    let exe = std::fs::read(&exe_path).expect("Failed to read KEEN4 executable");
    let ega = std::fs::read(game_dir.join("EGAGRAPH.CK4")).expect("Missing EGAGRAPH.CK4");
    let maps = std::fs::read(game_dir.join("GAMEMAPS.CK4")).expect("Missing GAMEMAPS.CK4");
    let audio = std::fs::read(game_dir.join("AUDIO.CK4")).expect("Missing AUDIO.CK4");

    let assets = Keen4Assets::from_bytes(&exe, &ega, &maps, &audio).expect("Failed to parse Keen 4 assets");
    {
        let mut guard = ENGINE.lock().expect("lock ENGINE");
        let mut rt = EngineRuntime::new(assets);
        if let Some(scale) = hd_debug {
            rt.hd_debug_pack(scale);
            rt.set_gfx(GfxMode::Hd, rt.hd.split, false);
        }
        if let Some(dir) = hd_dir {
            let (loader, messages) = load_dir(&rt.assets, &dir);
            for m in &messages {
                let file = if m.file.is_empty() { String::new() } else { format!(" {}:", m.file) };
                eprintln!("[hd] {}{} {}", m.severity.name(), file, m.text);
            }
            let p = loader.pack();
            eprintln!("[hd] loaded \"{}\" at {}x: {} images", p.name, p.scale, p.len());
            rt.hd_set_loader(loader);
            rt.set_gfx(GfxMode::Hd, rt.hd.split, false);
        }
        *guard = Some(rt);
    }

    // Optional native cpal stereo OPL3 audio stream
    let _audio_stream = start_native_audio();

    App::new()
        .add_plugins(DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window {
                title: "ORACLE PLAY // Commander Keen 4".to_string(),
                resolution: (1280.0_f32, 720.0_f32).into(),
                ..default()
            }),
            ..default()
        }))
        .add_plugins(Keen4Plugin)
        .add_systems(Update, (desktop_hotkeys, gfx_hotkeys))
        .run();
}

fn desktop_hotkeys(keys: Res<ButtonInput<KeyCode>>) {
    let Ok(mut guard) = ENGINE.lock() else {
        return;
    };
    let Some(rt) = guard.as_mut() else {
        return;
    };
    if keys.just_pressed(KeyCode::Tab) {
        let mut d = rt.sim.display;
        d.widescreen = !d.widescreen;
        rt.set_display(d);
    }
    if keys.just_pressed(KeyCode::F5) {
        if let Ok(json) = rt.sim.save_state_json() {
            let _ = std::fs::write("quicksave.ck4save", json);
        }
    }
    if keys.just_pressed(KeyCode::F9) {
        if let Ok(json) = std::fs::read_to_string("quicksave.ck4save") {
            let _ = rt.sim.load_state_json(&rt.assets, &json);
            rt.dirty_frame = true;
        }
    }
}

/// F2 flips EGA/HD (from split it goes to HD); Shift+F2 enters split or leaves it back to the
/// last non-split mode. Same rules as the web player.
fn gfx_hotkeys(keys: Res<ButtonInput<KeyCode>>, mut previous: Local<Option<GfxMode>>) {
    if !keys.just_pressed(KeyCode::F2) {
        return;
    }
    let Ok(mut guard) = ENGINE.lock() else {
        return;
    };
    let Some(rt) = guard.as_mut() else {
        return;
    };
    let shift = keys.pressed(KeyCode::ShiftLeft) || keys.pressed(KeyCode::ShiftRight);
    let mode = rt.hd.requested_mode;
    let next = if shift {
        if mode != GfxMode::Split {
            *previous = Some(mode);
            GfxMode::Split
        } else {
            previous.unwrap_or(GfxMode::Hd)
        }
    } else if mode == GfxMode::Hd {
        GfxMode::Ega
    } else {
        GfxMode::Hd
    };
    let (split, highlight) = (rt.hd.split, rt.hd.highlight_fallbacks);
    rt.set_gfx(next, split, highlight);
}

fn start_native_audio() -> Option<cpal::Stream> {
    let host = cpal::default_host();
    let device = host.default_output_device()?;
    let config = cpal::StreamConfig {
        channels: 2,
        sample_rate: cpal::SampleRate(SAMPLE_RATE),
        buffer_size: cpal::BufferSize::Default,
    };
    let stream = device
        .build_output_stream(
            &config,
            |data: &mut [f32], _| {
                if let Ok(mut guard) = ENGINE.try_lock() {
                    if let Some(rt) = guard.as_mut() {
                        rt.mixer.render_stereo(data);
                        return;
                    }
                }
                data.fill(0.0);
            },
            |_| {},
            None,
        )
        .ok()?;
    stream.play().ok()?;
    Some(stream)
}
