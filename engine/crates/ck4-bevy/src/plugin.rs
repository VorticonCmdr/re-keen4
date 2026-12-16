use crate::runtime::{match_key_code, ENGINE};
use bevy::image::ImageSampler;
use bevy::input::gamepad::{Gamepad, GamepadAxis, GamepadButton};
use bevy::prelude::*;
use bevy::render::render_asset::RenderAssetUsages;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};
use ck4_sim::{AspectMode, InputState, WIDE_H, WIDE_W};

pub struct Keen4Plugin;

/// Display height / width of one EGA 320x200 pixel on a 4:3 CRT (4/3 / (320/200)).
const CRT_PIXEL_ASPECT: f32 = 1.2;

#[derive(Resource)]
struct ScreenTarget {
    handle: Handle<Image>,
    width: usize,
    height: usize,
}

#[derive(Component)]
struct ScreenSprite;

impl Plugin for Keen4Plugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(ClearColor(Color::srgb(0.027, 0.035, 0.051)))
            .add_systems(Startup, setup_scene)
            .add_systems(Update, (step_simulation_and_upload, fit_viewport_system).chain());
    }
}

fn make_screen_image(width: usize, height: usize) -> Image {
    let mut img = Image::new_fill(
        Extent3d {
            width: width as u32,
            height: height as u32,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        &[7, 9, 13, 255],
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::MAIN_WORLD | RenderAssetUsages::RENDER_WORLD,
    );
    img.sampler = ImageSampler::nearest();
    img
}

fn setup_scene(mut commands: Commands, mut images: ResMut<Assets<Image>>) {
    let image = make_screen_image(WIDE_W, WIDE_H);
    let handle = images.add(image);
    commands.insert_resource(ScreenTarget {
        handle: handle.clone(),
        width: WIDE_W,
        height: WIDE_H,
    });
    commands.spawn(Camera2d);
    commands.spawn((Sprite::from_image(handle), ScreenSprite));
}

fn step_simulation_and_upload(
    time: Res<Time>,
    keys: Res<ButtonInput<KeyCode>>,
    gamepads: Query<&Gamepad>,
    mut target: ResMut<ScreenTarget>,
    mut images: ResMut<Assets<Image>>,
) {
    let Ok(mut guard) = ENGINE.lock() else {
        return;
    };
    let Some(rt) = guard.as_mut() else {
        return;
    };

    let mut input = InputState::default();
    let mut want_rewind = false;

    if rt.keyboard_capture {
        let b = &rt.bindings;
        let pressed = |name: &str| {
            keys.get_pressed()
                .chain(keys.get_just_pressed())
                .any(|&k| match_key_code(k, name))
        };
        let key_down = |k: KeyCode| keys.pressed(k) || keys.just_pressed(k);
        input.left = pressed(&b.left);
        input.right = pressed(&b.right);
        input.up = pressed(&b.up);
        input.down = pressed(&b.down);
        input.jump = pressed(&b.jump);
        input.pogo = pressed(&b.pogo);
        input.fire = pressed(&b.fire);
        input.start_confirm =
            key_down(KeyCode::Enter) || key_down(KeyCode::NumpadEnter) || key_down(KeyCode::Space);
        input.enter = key_down(KeyCode::Enter) || key_down(KeyCode::NumpadEnter);
        input.status = key_down(KeyCode::Enter) || key_down(KeyCode::NumpadEnter);
        input.help = key_down(KeyCode::F1);
        input.escape = key_down(KeyCode::Escape);
        input.backspace = key_down(KeyCode::Backspace);
        input.delete = key_down(KeyCode::Delete);
        input.home = key_down(KeyCode::Home);
        input.end = key_down(KeyCode::End);
        input.page_up = key_down(KeyCode::PageUp);
        input.page_down = key_down(KeyCode::PageDown);
        input.cheat_bat =
            key_down(KeyCode::KeyB) && key_down(KeyCode::KeyA) && key_down(KeyCode::KeyT);
        input.cheat_bat_blocked = [
            KeyCode::KeyS,
            KeyCode::KeyD,
            KeyCode::KeyF,
            KeyCode::KeyG,
            KeyCode::KeyH,
            KeyCode::KeyJ,
            KeyCode::KeyK,
            KeyCode::KeyL,
            KeyCode::Semicolon,
            KeyCode::Quote,
            KeyCode::Backquote,
            KeyCode::ShiftLeft,
            KeyCode::Backslash,
            KeyCode::KeyZ,
        ]
        .iter()
        .any(|&kc| key_down(kc));
        input.cheat_end =
            key_down(KeyCode::KeyE) && key_down(KeyCode::KeyN) && key_down(KeyCode::KeyD);
        input.cheat_debug_unlock = key_down(KeyCode::KeyA)
            && key_down(KeyCode::Digit2)
            && (key_down(KeyCode::Enter) || key_down(KeyCode::NumpadEnter));
        if key_down(KeyCode::F10) {
            input.debug_e = key_down(KeyCode::KeyE);
            input.debug_g = key_down(KeyCode::KeyG);
            input.debug_i = key_down(KeyCode::KeyI);
            input.debug_j = key_down(KeyCode::KeyJ);
            input.debug_n = key_down(KeyCode::KeyN);
            input.debug_s = key_down(KeyCode::KeyS);
            input.debug_w = key_down(KeyCode::KeyW);
            input.debug_z = key_down(KeyCode::KeyZ);
        }
        input.any_key = keys.get_just_pressed().any(|k| {
            !matches!(
                k,
                KeyCode::ShiftLeft
                    | KeyCode::ShiftRight
                    | KeyCode::ControlLeft
                    | KeyCode::ControlRight
                    | KeyCode::AltLeft
                    | KeyCode::AltRight
                    | KeyCode::SuperLeft
                    | KeyCode::SuperRight
            )
        });
        want_rewind = pressed(&b.rewind);
        let shift = keys.pressed(KeyCode::ShiftLeft) || keys.pressed(KeyCode::ShiftRight);
        if !(want_rewind || rt.rewinding || (rt.paused && !rt.single_step_pending)) {
            let typed: Vec<char> = keys
                .get_just_pressed()
                .filter_map(|&kc| keycode_to_ascii(kc, shift))
                .collect();
            for ch in typed {
                rt.queue_typed_char(ch);
            }
        }
    }

    // Virtual input mask (touch controls / UI test buttons)
    let m = rt.virtual_input_mask | std::mem::take(&mut rt.virtual_input_latch);
    input.left |= (m & (1 << 0)) != 0;
    input.right |= (m & (1 << 1)) != 0;
    input.up |= (m & (1 << 2)) != 0;
    input.down |= (m & (1 << 3)) != 0;
    input.jump |= (m & (1 << 4)) != 0;
    input.pogo |= (m & (1 << 5)) != 0;
    input.fire |= (m & (1 << 6)) != 0;
    input.start_confirm |= (m & (1 << 7)) != 0;
    want_rewind |= (m & (1 << 8)) != 0;

    // Gamepad support (Bevy 0.16 Query<&Gamepad>)
    let mut any_gamepad = false;
    for gp in gamepads.iter() {
        any_gamepad = true;
        let lx = gp.get(GamepadAxis::LeftStickX).unwrap_or(0.0);
        let ly = gp.get(GamepadAxis::LeftStickY).unwrap_or(0.0);
        input.left |= gp.pressed(GamepadButton::DPadLeft) || lx < -0.35;
        input.right |= gp.pressed(GamepadButton::DPadRight) || lx > 0.35;
        input.up |= gp.pressed(GamepadButton::DPadUp) || ly > 0.35;
        input.down |= gp.pressed(GamepadButton::DPadDown) || ly < -0.35;
        input.jump |= gp.pressed(GamepadButton::South);
        input.pogo |= gp.pressed(GamepadButton::East) || gp.pressed(GamepadButton::West);
        input.fire |= gp.pressed(GamepadButton::North) || gp.pressed(GamepadButton::RightTrigger);
        input.start_confirm |= gp.pressed(GamepadButton::Start);
        want_rewind |= gp.pressed(GamepadButton::LeftTrigger) || gp.pressed(GamepadButton::Select);
    }
    rt.gamepad_connected = any_gamepad;

    #[cfg(target_arch = "wasm32")]
    if rt.sim.state.wall_clock_hundredths.is_none() {
        rt.sim.state.wall_clock_hundredths = Some(((js_sys::Date::now() as u64 / 10) % 100) as u8);
    }

    rt.step_and_render(time.delta_secs(), input, want_rewind);

    if rt.last_w == 0 || rt.last_h == 0 {
        return;
    }

    if rt.last_w != target.width || rt.last_h != target.height {
        target.width = rt.last_w;
        target.height = rt.last_h;
        if let Some(img) = images.get_mut(&target.handle) {
            *img = make_screen_image(rt.last_w, rt.last_h);
        }
    }

    if let Some(img) = images.get_mut(&target.handle) {
        if let Some(data) = img.data.as_mut() {
            if data.len() == rt.last_fb.len() {
                data.copy_from_slice(&rt.last_fb);
            }
        }
    }
}

fn fit_viewport_system(
    windows: Query<&Window>,
    target: Res<ScreenTarget>,
    mut sprites: Query<&mut Transform, With<ScreenSprite>>,
) {
    let Ok(win) = windows.single() else {
        return;
    };
    let win_w = win.width().max(1.0);
    let win_h = win.height().max(1.0);
    let aspect_mode = ENGINE
        .lock()
        .ok()
        .and_then(|g| g.as_ref().map(|rt| rt.aspect_mode()))
        .unwrap_or(AspectMode::Auto);

    let fw = target.width as f32;
    let fh = target.height as f32;

    let (scale_x, scale_y) = match aspect_mode {
        AspectMode::Integer => {
            let factor = (win_w / fw).min(win_h / fh).floor().max(1.0);
            (factor, factor)
        }
        AspectMode::Crt4x3 => {
            // DOS EGA pixels were displayed 1.2x taller than wide on a 4:3 CRT:
            // 320x200 becomes exactly 4:3. The 426x240 widescreen frame gets the
            // same per-pixel stretch (so art keeps its CRT proportions) rather
            // than being squeezed to 4:3.
            let target_h = fh * CRT_PIXEL_ASPECT;
            let s = (win_w / fw).min(win_h / target_h);
            (s, s * CRT_PIXEL_ASPECT)
        }
        AspectMode::Classic4x3 => {
            // Square pixels, uniform scale, letterboxed: 320x200 is shown at 16:10.
            let s = (win_w / fw).min(win_h / fh);
            (s, s)
        }
        AspectMode::Widescreen16x9 | AspectMode::Auto => {
            let s = (win_w / fw).min(win_h / fh);
            (s, s)
        }
    };

    for mut tf in &mut sprites {
        tf.scale = Vec3::new(scale_x, scale_y, 1.0);
    }
}

fn keycode_to_ascii(kc: KeyCode, shift: bool) -> Option<char> {
    let ch = match kc {
        KeyCode::KeyA => if shift { 'A' } else { 'a' },
        KeyCode::KeyB => if shift { 'B' } else { 'b' },
        KeyCode::KeyC => if shift { 'C' } else { 'c' },
        KeyCode::KeyD => if shift { 'D' } else { 'd' },
        KeyCode::KeyE => if shift { 'E' } else { 'e' },
        KeyCode::KeyF => if shift { 'F' } else { 'f' },
        KeyCode::KeyG => if shift { 'G' } else { 'g' },
        KeyCode::KeyH => if shift { 'H' } else { 'h' },
        KeyCode::KeyI => if shift { 'I' } else { 'i' },
        KeyCode::KeyJ => if shift { 'J' } else { 'j' },
        KeyCode::KeyK => if shift { 'K' } else { 'k' },
        KeyCode::KeyL => if shift { 'L' } else { 'l' },
        KeyCode::KeyM => if shift { 'M' } else { 'm' },
        KeyCode::KeyN => if shift { 'N' } else { 'n' },
        KeyCode::KeyO => if shift { 'O' } else { 'o' },
        KeyCode::KeyP => if shift { 'P' } else { 'p' },
        KeyCode::KeyQ => if shift { 'Q' } else { 'q' },
        KeyCode::KeyR => if shift { 'R' } else { 'r' },
        KeyCode::KeyS => if shift { 'S' } else { 's' },
        KeyCode::KeyT => if shift { 'T' } else { 't' },
        KeyCode::KeyU => if shift { 'U' } else { 'u' },
        KeyCode::KeyV => if shift { 'V' } else { 'v' },
        KeyCode::KeyW => if shift { 'W' } else { 'w' },
        KeyCode::KeyX => if shift { 'X' } else { 'x' },
        KeyCode::KeyY => if shift { 'Y' } else { 'y' },
        KeyCode::KeyZ => if shift { 'Z' } else { 'z' },
        KeyCode::Digit0 => '0',
        KeyCode::Digit1 => '1',
        KeyCode::Digit2 => '2',
        KeyCode::Digit3 => '3',
        KeyCode::Digit4 => '4',
        KeyCode::Digit5 => '5',
        KeyCode::Digit6 => '6',
        KeyCode::Digit7 => '7',
        KeyCode::Digit8 => '8',
        KeyCode::Digit9 => '9',
        KeyCode::Space => ' ',
        KeyCode::Minus => if shift { '_' } else { '-' },
        KeyCode::Period => '.',
        KeyCode::Comma => ',',
        KeyCode::Quote => if shift { '"' } else { '\'' },
        KeyCode::Slash => if shift { '?' } else { '/' },
        _ => return None,
    };
    Some(ch)
}
