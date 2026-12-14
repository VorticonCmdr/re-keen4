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
        let pressed = |name: &str| keys.get_pressed().any(|&k| match_key_code(k, name));
        input.left = pressed(&b.left);
        input.right = pressed(&b.right);
        input.up = pressed(&b.up);
        input.down = pressed(&b.down);
        input.jump = pressed(&b.jump);
        input.pogo = pressed(&b.pogo);
        input.fire = pressed(&b.fire);
        input.start_confirm = keys.pressed(KeyCode::Enter) || keys.pressed(KeyCode::Space);
        want_rewind = pressed(&b.rewind);
    }

    // Virtual input mask (touch controls / UI test buttons)
    let m = rt.virtual_input_mask;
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
