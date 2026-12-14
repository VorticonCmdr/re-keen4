use bevy::prelude::*;
use bevy::window::WindowPlugin;
use ck4_audio::SAMPLE_RATE;
use ck4_bevy::{EngineRuntime, Keen4Plugin, ENGINE};
use ck4_formats::Keen4Assets;
use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use std::path::PathBuf;

fn main() {
    let game_dir = std::env::args()
        .nth(1)
        .map(PathBuf::from)
        .unwrap_or_else(|| {
            let local = PathBuf::from("game");
            if local.exists() {
                local
            } else {
                PathBuf::from("../game")
            }
        });

    let exe = std::fs::read(game_dir.join("KEEN4.EXE")).expect("Missing KEEN4.EXE in game directory");
    let ega = std::fs::read(game_dir.join("EGAGRAPH.CK4")).expect("Missing EGAGRAPH.CK4");
    let maps = std::fs::read(game_dir.join("GAMEMAPS.CK4")).expect("Missing GAMEMAPS.CK4");
    let audio = std::fs::read(game_dir.join("AUDIO.CK4")).expect("Missing AUDIO.CK4");

    let assets = Keen4Assets::from_bytes(&exe, &ega, &maps, &audio).expect("Failed to parse Keen 4 assets");
    {
        let mut guard = ENGINE.lock().expect("lock ENGINE");
        *guard = Some(EngineRuntime::new(assets));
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
        .add_systems(Update, desktop_hotkeys)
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
