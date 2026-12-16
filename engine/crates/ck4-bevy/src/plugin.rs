use crate::runtime::{match_key_code, GfxRect, ENGINE};
use bevy::image::ImageSampler;
use bevy::input::gamepad::{Gamepad, GamepadAxis, GamepadButton};
use bevy::platform::time::Instant;
use bevy::prelude::*;
use bevy::asset::weak_handle;
use bevy::render::render_asset::{RenderAssetUsages, RenderAssets};
use bevy::render::render_resource::{
    Extent3d, Origin3d, TexelCopyBufferLayout, TexelCopyTextureInfo, TextureAspect,
    TextureDimension, TextureFormat, TextureId,
};
use bevy::render::renderer::RenderQueue;
use bevy::render::texture::GpuImage;
use bevy::render::{Render, RenderApp, RenderSet};
use bevy::sprite::Anchor;
use ck4_sim::hd::GfxMode;
use ck4_sim::{AspectMode, InputState, WIDE_H, WIDE_W};

pub struct Keen4Plugin;

/// Display height / width of one EGA 320x200 pixel on a 4:3 CRT (4/3 / (320/200)).
const CRT_PIXEL_ASPECT: f32 = 1.2;
/// Width of the split divider line in CSS px.
const DIVIDER_WIDTH: f32 = 2.0;
const Z_HD: f32 = 0.1;
const Z_DIVIDER: f32 = 0.2;

/// The HD frame's image. Its main-world asset holds no pixels and is replaced only when the
/// frame size changes; `write_hd_texture` writes each new frame straight into its texture.
const HD_IMAGE: Handle<Image> = weak_handle!("6b0c3f1e-6a52-4d5e-9a63-4f2d8c0e7a11");

#[derive(Resource)]
struct ScreenTarget {
    handle: Handle<Image>,
    width: usize,
    height: usize,
    hd_width: usize,
    hd_height: usize,
    /// Scale of the frame in the HD image; 0 until the first HD upload.
    hd_scale: usize,
    /// Frame serial last copied into the Bevy images.
    uploaded_serial: Option<u64>,
}

#[derive(Component)]
struct ScreenSprite;

#[derive(Component)]
struct HdScreenSprite;

#[derive(Component)]
struct DividerSprite;

impl Plugin for Keen4Plugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(ClearColor(Color::srgb(0.027, 0.035, 0.051)))
            .add_systems(Startup, setup_scene)
            .add_systems(Update, (step_simulation_and_upload, fit_viewport_system).chain());
        if let Some(render_app) = app.get_sub_app_mut(RenderApp) {
            render_app
                .init_resource::<HdTextureWritten>()
                .add_systems(Render, write_hd_texture.in_set(RenderSet::PrepareResources));
        }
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

/// An HD image without pixels: render world only, so the main world never holds (or clones
/// for extraction) a copy of the frame.
fn make_hd_image(width: usize, height: usize) -> Image {
    let mut img = Image::new_uninit(
        Extent3d {
            width: width.max(1) as u32,
            height: height.max(1) as u32,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::RENDER_WORLD,
    );
    img.sampler = ImageSampler::linear();
    img
}

/// Texture and frame serial last written by `write_hd_texture`.
#[derive(Resource, Default)]
struct HdTextureWritten {
    texture: Option<TextureId>,
    serial: u64,
}

/// Render world: writes a new HD frame into the existing texture of `HD_IMAGE`. Going through
/// `Assets<Image>` instead would make Bevy clone the frame for extraction and create a new
/// texture, sampler and bind group for every frame (too slow at 6x). Also rewrites after the
/// texture was re-created (size change).
fn write_hd_texture(
    gpu_images: Res<RenderAssets<GpuImage>>,
    queue: Res<RenderQueue>,
    mut written: ResMut<HdTextureWritten>,
) {
    let Some(gpu) = gpu_images.get(HD_IMAGE.id()) else {
        return;
    };
    let Ok(mut guard) = ENGINE.lock() else {
        return;
    };
    let Some(rt) = guard.as_mut() else {
        return;
    };
    let texture = Some(gpu.texture.id());
    if written.texture == texture && written.serial == rt.hd.frame_serial {
        return;
    }
    let hd = &rt.hd;
    if rt.effective_mode() == GfxMode::Ega
        || hd.hd_w != gpu.size.width as usize
        || hd.hd_h != gpu.size.height as usize
        || hd.hd_fb.len() != hd.hd_w * hd.hd_h * 4
    {
        return;
    }
    let t0 = Instant::now();
    queue.write_texture(
        TexelCopyTextureInfo {
            texture: &gpu.texture,
            mip_level: 0,
            origin: Origin3d::ZERO,
            aspect: TextureAspect::All,
        },
        &hd.hd_fb,
        TexelCopyBufferLayout {
            offset: 0,
            bytes_per_row: Some(hd.hd_w as u32 * 4),
            rows_per_image: Some(hd.hd_h as u32),
        },
        gpu.size,
    );
    written.texture = texture;
    written.serial = hd.frame_serial;
    rt.hd.copy_ms += t0.elapsed().as_secs_f32() * 1000.0;
}

fn setup_scene(mut commands: Commands, mut images: ResMut<Assets<Image>>) {
    let image = make_screen_image(WIDE_W, WIDE_H);
    let handle = images.add(image);
    images.insert(HD_IMAGE.id(), make_hd_image(1, 1));
    commands.insert_resource(ScreenTarget {
        handle: handle.clone(),
        width: WIDE_W,
        height: WIDE_H,
        hd_width: 1,
        hd_height: 1,
        hd_scale: 0,
        uploaded_serial: None,
    });
    commands.spawn(Camera2d);
    commands.spawn((Sprite::from_image(handle), ScreenSprite));
    commands.spawn((
        Sprite {
            image: HD_IMAGE,
            anchor: Anchor::CenterRight,
            ..default()
        },
        Transform::from_xyz(0.0, 0.0, Z_HD),
        Visibility::Hidden,
        HdScreenSprite,
    ));
    commands.spawn((
        Sprite::from_color(Color::srgba(1.0, 1.0, 1.0, 0.8), Vec2::new(DIVIDER_WIDTH, 1.0)),
        Transform::from_xyz(0.0, 0.0, Z_DIVIDER),
        Visibility::Hidden,
        DividerSprite,
    ));
}

/// Per-axis display scale of the logical frame `fw x fh` in a `win_w x win_h` window.
pub fn fit_scale(win_w: f32, win_h: f32, fw: f32, fh: f32, aspect_mode: AspectMode) -> (f32, f32) {
    let win_w = win_w.max(1.0);
    let win_h = win_h.max(1.0);
    let fw = fw.max(1.0);
    let fh = fh.max(1.0);
    match aspect_mode {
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
    }
}

/// Geometry of the EGA/HD split for one frame.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SplitLayout {
    /// Divider column in logical pixels, `0..=W`. EGA shows `[0, c)`, HD shows `[c, W)`.
    pub column: usize,
    /// Region of the HD texture to show, texture pixels: `(c*S, 0)-(W*S, H*S)`.
    pub hd_rect: Rect,
    /// Size of the visible HD quad before the transform scale: `(W - c, H)`.
    pub hd_custom_size: Vec2,
    /// HD sprite x (anchor `CenterRight`): the picture's right edge, `W/2 * sx`.
    pub hd_translation_x: f32,
    /// Divider sprite x: `(c - W/2) * sx`.
    pub divider_translation_x: f32,
    pub hd_visible: bool,
    pub divider_visible: bool,
    /// Picture rectangle in window (CSS) pixels, top-left origin.
    pub frame: GfxRect,
    /// Divider x in window (CSS) pixels.
    pub divider_x: f32,
}

/// Places the HD sprite and divider for `mode`. `split_fraction` is the divider position as a
/// fraction of the window width; it is snapped to a logical pixel column.
#[allow(clippy::too_many_arguments)]
pub fn split_layout(
    win_w: f32,
    win_h: f32,
    logical_w: usize,
    logical_h: usize,
    sx: f32,
    sy: f32,
    scale: usize,
    mode: GfxMode,
    split_fraction: f32,
) -> SplitLayout {
    let w = logical_w as f32;
    let h = logical_h as f32;
    let s = scale as f32;
    let sx = if sx.is_finite() && sx > 0.0 { sx } else { 1.0 };
    let sy = if sy.is_finite() && sy > 0.0 { sy } else { 1.0 };
    let frame = GfxRect {
        x: (win_w - w * sx) / 2.0,
        y: (win_h - h * sy) / 2.0,
        w: w * sx,
        h: h * sy,
    };
    let column = match mode {
        GfxMode::Ega => logical_w,
        GfxMode::Hd => 0,
        GfxMode::Split => {
            let f = if split_fraction.is_finite() {
                split_fraction.clamp(0.0, 1.0)
            } else {
                0.5
            };
            let c = ((f * win_w - frame.x) / sx).round();
            if c.is_finite() {
                c.clamp(0.0, w) as usize
            } else {
                logical_w / 2
            }
        }
    };
    let c = column as f32;
    SplitLayout {
        column,
        hd_rect: Rect::new(c * s, 0.0, w * s, h * s),
        hd_custom_size: Vec2::new(w - c, h),
        hd_translation_x: w / 2.0 * sx,
        divider_translation_x: (c - w / 2.0) * sx,
        hd_visible: mode != GfxMode::Ega && column < logical_w,
        divider_visible: mode == GfxMode::Split,
        frame,
        divider_x: frame.x + c * sx,
    }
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
                    // Host hotkeys (graphics toggle, quick save/load, fullscreen).
                    | KeyCode::F2
                    | KeyCode::F3
                    | KeyCode::F5
                    | KeyCode::F9
                    | KeyCode::F11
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

    let dt = time.delta_secs();
    rt.step_and_render(dt, input, want_rewind);
    if dt.is_finite() && dt > 0.0 {
        let ms = dt * 1000.0;
        rt.hd.frame_ms = if rt.hd.frame_ms > 0.0 {
            rt.hd.frame_ms + (ms - rt.hd.frame_ms) * 0.1
        } else {
            ms
        };
    }

    // Upload gate: touch the Bevy images only for a frame not uploaded yet. `get_mut` marks
    // the asset modified (a GPU re-upload) on every call, even when nothing changed.
    if rt.last_w == 0 || rt.last_h == 0 || target.uploaded_serial == Some(rt.hd.frame_serial) {
        return;
    }
    let t0 = Instant::now();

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

    let hd = &rt.hd;
    if rt.effective_mode() != GfxMode::Ega
        && hd.hd_w > 0
        && hd.hd_h > 0
        && hd.hd_fb.len() == hd.hd_w * hd.hd_h * 4
    {
        // The pixels go in from the render world (`write_hd_texture`), later this frame.
        if hd.hd_w != target.hd_width || hd.hd_h != target.hd_height {
            target.hd_width = hd.hd_w;
            target.hd_height = hd.hd_h;
            images.insert(HD_IMAGE.id(), make_hd_image(hd.hd_w, hd.hd_h));
        }
        target.hd_scale = hd.scale;
    }

    rt.hd.copy_ms = t0.elapsed().as_secs_f32() * 1000.0;
    target.uploaded_serial = Some(rt.hd.frame_serial);
}

type EgaSpriteFilter = (With<ScreenSprite>, Without<HdScreenSprite>, Without<DividerSprite>);
type HdSpriteFilter = (With<HdScreenSprite>, Without<ScreenSprite>, Without<DividerSprite>);
type DividerFilter = (With<DividerSprite>, Without<ScreenSprite>, Without<HdScreenSprite>);

fn set_visibility(vis: &mut Visibility, visible: bool) {
    let want = if visible {
        Visibility::Inherited
    } else {
        Visibility::Hidden
    };
    if *vis != want {
        *vis = want;
    }
}

fn fit_viewport_system(
    windows: Query<&Window>,
    target: Res<ScreenTarget>,
    mut ega_sprites: Query<&mut Transform, EgaSpriteFilter>,
    mut hd_sprites: Query<(&mut Sprite, &mut Transform, &mut Visibility), HdSpriteFilter>,
    mut dividers: Query<(&mut Sprite, &mut Transform, &mut Visibility), DividerFilter>,
) {
    let Ok(win) = windows.single() else {
        return;
    };
    let win_w = win.width().max(1.0);
    let win_h = win.height().max(1.0);
    let mut guard = ENGINE.lock().ok();
    let mut rt = guard.as_mut().and_then(|g| g.as_mut());
    let aspect_mode = rt
        .as_ref()
        .map(|rt| rt.aspect_mode())
        .unwrap_or(AspectMode::Auto);
    let (mode, split) = rt
        .as_ref()
        .map(|rt| (rt.effective_mode(), rt.hd.split))
        .unwrap_or((GfxMode::Ega, 0.5));

    let (scale_x, scale_y) = fit_scale(
        win_w,
        win_h,
        target.width as f32,
        target.height as f32,
        aspect_mode,
    );
    for mut tf in &mut ega_sprites {
        tf.scale = Vec3::new(scale_x, scale_y, 1.0);
    }

    // The HD image must hold exactly this frame at its scale, or the EGA picture is shown.
    let hd_ready = target.hd_scale > 0
        && target.hd_width == target.width * target.hd_scale
        && target.hd_height == target.height * target.hd_scale;
    let mode = if hd_ready { mode } else { GfxMode::Ega };
    let layout = split_layout(
        win_w,
        win_h,
        target.width,
        target.height,
        scale_x,
        scale_y,
        target.hd_scale.max(1),
        mode,
        split,
    );

    if let Ok((mut sprite, mut tf, mut vis)) = hd_sprites.single_mut() {
        set_visibility(&mut vis, layout.hd_visible);
        if layout.hd_visible {
            if sprite.rect != Some(layout.hd_rect) {
                sprite.rect = Some(layout.hd_rect);
            }
            if sprite.custom_size != Some(layout.hd_custom_size) {
                sprite.custom_size = Some(layout.hd_custom_size);
            }
            tf.translation = Vec3::new(layout.hd_translation_x, 0.0, Z_HD);
            tf.scale = Vec3::new(scale_x, scale_y, 1.0);
        }
    }
    if let Ok((mut sprite, mut tf, mut vis)) = dividers.single_mut() {
        set_visibility(&mut vis, layout.divider_visible);
        if layout.divider_visible {
            let size = Vec2::new(DIVIDER_WIDTH, layout.frame.h);
            if sprite.custom_size != Some(size) {
                sprite.custom_size = Some(size);
            }
            tf.translation = Vec3::new(layout.divider_translation_x, 0.0, Z_DIVIDER);
        }
    }

    if let Some(rt) = rt.as_mut() {
        rt.set_gfx_layout(layout.frame, layout.divider_x);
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

#[cfg(test)]
mod tests {
    use super::*;

    fn close(a: f32, b: f32) -> bool {
        (a - b).abs() < 1e-4
    }

    #[test]
    fn fit_scale_all_aspect_modes() {
        // Auto / 16:9: uniform, limited by the tighter axis.
        assert_eq!(fit_scale(1280.0, 720.0, 426.0, 240.0, AspectMode::Auto), (3.0, 3.0));
        assert_eq!(fit_scale(1920.0, 1080.0, 426.0, 240.0, AspectMode::Widescreen16x9), (4.5, 4.5));
        // Classic: pillarboxed (height-limited) and letterboxed (width-limited).
        let (sx, sy) = fit_scale(1280.0, 720.0, 320.0, 200.0, AspectMode::Classic4x3);
        assert!(close(sx, 3.6) && close(sy, 3.6));
        assert_eq!(fit_scale(1280.0, 1024.0, 320.0, 200.0, AspectMode::Classic4x3), (4.0, 4.0));
        // Integer: floored, never below 1.
        assert_eq!(fit_scale(1280.0, 720.0, 320.0, 200.0, AspectMode::Integer), (3.0, 3.0));
        assert_eq!(fit_scale(200.0, 100.0, 320.0, 200.0, AspectMode::Integer), (1.0, 1.0));
        assert_eq!(fit_scale(1920.0, 1080.0, 426.0, 240.0, AspectMode::Integer), (4.0, 4.0));
        // CRT: pixels 1.2x taller; 320x200 shows as exactly 4:3.
        let (sx, sy) = fit_scale(1280.0, 720.0, 320.0, 200.0, AspectMode::Crt4x3);
        assert!(close(sx, 3.0) && close(sy, 3.6));
        assert!(close((320.0 * sx) / (200.0 * sy), 4.0 / 3.0));
        let (sx, sy) = fit_scale(1920.0, 1080.0, 426.0, 240.0, AspectMode::Crt4x3);
        assert!(close(sx, 3.75) && close(sy, 4.5));
        // Degenerate sizes do not divide by zero.
        let (sx, sy) = fit_scale(0.0, 0.0, 0.0, 0.0, AspectMode::Auto);
        assert!(sx.is_finite() && sy.is_finite());
    }

    #[test]
    fn split_layout_hd_and_ega_extremes() {
        for s in 2..=6usize {
            let sf = s as f32;
            let hd = split_layout(1280.0, 720.0, 320, 200, 3.6, 3.6, s, GfxMode::Hd, 0.3);
            assert_eq!(hd.column, 0);
            assert_eq!(hd.hd_rect, Rect::new(0.0, 0.0, 320.0 * sf, 200.0 * sf));
            assert_eq!(hd.hd_custom_size, Vec2::new(320.0, 200.0));
            assert!(hd.hd_visible && !hd.divider_visible);

            let ega = split_layout(1280.0, 720.0, 320, 200, 3.6, 3.6, s, GfxMode::Ega, 0.3);
            assert_eq!(ega.column, 320);
            assert!(!ega.hd_visible && !ega.divider_visible);
            assert_eq!(ega.hd_custom_size.x, 0.0);
        }
    }

    #[test]
    fn split_layout_middle_pillarboxed() {
        // 320x200 at 3.6 in 1280x720: picture 1152x720 at x = 64.
        let l = split_layout(1280.0, 720.0, 320, 200, 3.6, 3.6, 4, GfxMode::Split, 0.5);
        assert!(close(l.frame.x, 64.0) && close(l.frame.y, 0.0));
        assert!(close(l.frame.w, 1152.0) && close(l.frame.h, 720.0));
        assert_eq!(l.column, 160);
        assert_eq!(l.hd_rect, Rect::new(640.0, 0.0, 1280.0, 800.0));
        assert_eq!(l.hd_custom_size, Vec2::new(160.0, 200.0));
        assert!(close(l.hd_translation_x, 576.0));
        assert!(close(l.divider_translation_x, 0.0));
        assert!(close(l.divider_x, 640.0));
        assert!(l.hd_visible && l.divider_visible);
        // Fractions inside the side bars clamp to the picture edges.
        let left = split_layout(1280.0, 720.0, 320, 200, 3.6, 3.6, 4, GfxMode::Split, 0.01);
        assert_eq!(left.column, 0);
        assert!(close(left.divider_x, 64.0));
        let right = split_layout(1280.0, 720.0, 320, 200, 3.6, 3.6, 4, GfxMode::Split, 0.99);
        assert_eq!(right.column, 320);
        assert!(!right.hd_visible && right.divider_visible);
        assert!(close(right.divider_x, 1216.0));
        // NaN fraction behaves like the middle.
        let nan = split_layout(1280.0, 720.0, 320, 200, 3.6, 3.6, 4, GfxMode::Split, f32::NAN);
        assert_eq!(nan.column, 160);
    }

    #[test]
    fn split_layout_letterboxed_and_snapped() {
        // 320x200 at 4 in 1280x1024: picture 1280x800 at y = 112.
        let l = split_layout(1280.0, 1024.0, 320, 200, 4.0, 4.0, 3, GfxMode::Split, 0.25);
        assert!(close(l.frame.x, 0.0) && close(l.frame.y, 112.0));
        assert_eq!(l.column, 80);
        assert_eq!(l.hd_rect, Rect::new(240.0, 0.0, 960.0, 600.0));
        // 0.2501 * 1280 = 320.13 -> snapped to column 80 (divider exactly on a logical pixel).
        let snapped = split_layout(1280.0, 1024.0, 320, 200, 4.0, 4.0, 3, GfxMode::Split, 0.2501);
        assert_eq!(snapped.column, 80);
        assert!(close(snapped.divider_x, 320.0));
        // Just past half a logical pixel rounds to the next column.
        let next = split_layout(1280.0, 1024.0, 320, 200, 4.0, 4.0, 3, GfxMode::Split, 322.1 / 1280.0);
        assert_eq!(next.column, 81);
    }

    #[test]
    fn split_layout_quad_meets_divider_for_all_scales_and_sizes() {
        // The HD quad's left edge (anchor CenterRight, width (W - c) * sx) is the divider, its
        // right edge the picture's right edge, and the texture rect spans (W - c) * S pixels.
        let cases = [
            (1280.0, 720.0, 320usize, 200usize, AspectMode::Auto),
            (1280.0, 720.0, 426, 240, AspectMode::Auto),
            (1920.0, 1080.0, 426, 240, AspectMode::Crt4x3),
            (1000.0, 1000.0, 320, 200, AspectMode::Integer),
            (800.0, 1200.0, 426, 240, AspectMode::Classic4x3),
        ];
        for (ww, wh, w, h, aspect) in cases {
            let (sx, sy) = fit_scale(ww, wh, w as f32, h as f32, aspect);
            for s in 2..=6usize {
                for f in [0.0, 0.1, 0.33, 0.5, 0.77, 1.0] {
                    let l = split_layout(ww, wh, w, h, sx, sy, s, GfxMode::Split, f);
                    let c = l.column as f32;
                    assert!(l.column <= w);
                    let quad_left = l.hd_translation_x - l.hd_custom_size.x * sx;
                    assert!(close(quad_left, l.divider_translation_x), "{ww}x{wh} {w} s{s} f{f}");
                    assert!(close(l.hd_translation_x, w as f32 / 2.0 * sx));
                    assert!(close(l.hd_rect.width(), l.hd_custom_size.x * s as f32));
                    assert!(close(l.hd_rect.height(), (h * s) as f32));
                    assert!(close(l.hd_rect.min.x, c * s as f32));
                    assert!(close(l.hd_custom_size.y, h as f32));
                    // CSS divider = picture left + c * sx, and matches the world-space x.
                    assert!(close(l.divider_x, l.frame.x + c * sx));
                    assert!(close(l.divider_x - ww / 2.0, l.divider_translation_x));
                    assert!(close(l.frame.w, w as f32 * sx) && close(l.frame.h, h as f32 * sy));
                }
            }
        }
    }
}
