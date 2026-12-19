//! HD graphics packs: asset references, premultiplied images, packs, HD colour tables and the
//! HD rasteriser that repeats every EGA draw at `scale` times the logical coordinates.
//!
//! The EGA frame stays the authority. Every HD primitive here works in LOGICAL (EGA pixel)
//! coordinates and writes a `(w * scale) x (h * scale)` RGBA buffer. Asset blits either blend the
//! pack's image or fall back to the EGA asset's own pixels drawn as `scale x scale` blocks.

use std::collections::BTreeMap;

use ck4_formats::palette::BASE_EGA_RGB;
use ck4_formats::{FontAsset, Keen4Assets, PalettePreset, MASK_OR_FLAG, TRANSPARENT};
use serde::{Deserialize, Serialize};

use crate::canvas::{Canvas, Recorder};
use crate::renderer::{fade_palette, frame_dimensions, render_canvas, EGA_FADE_PALETTES};
#[cfg(doc)]
use crate::renderer::render_frame;
use crate::sim::KeenSim;

pub const HD_MIN_SCALE: usize = 2;
pub const HD_MAX_SCALE: usize = 6;
/// `egagraph.rs` declares 108 8x8 tiles, but only the first 104 hold data.
pub const HD_TILE8_COUNT: usize = 104;
/// `egagraph.rs` declares 36 masked 8x8 tiles, but only the first 20 hold data.
pub const HD_TILE8M_COUNT: usize = 20;
/// Largest `spriteMargin` (logical pixels) a pack may declare.
pub const HD_MAX_SPRITE_MARGIN: u32 = 16;

/// Tag plane value: procedural fill, text or mirrored EGA pixels.
pub const TAG_PROCEDURAL: u8 = 0;
/// Tag plane value: an asset drawn from its EGA pixels because the pack lacks it.
pub const TAG_FALLBACK: u8 = 1;
/// Tag plane value: an asset drawn from the pack's HD image.
pub const TAG_HD: u8 = 2;

/// Default tint for [`HdTarget::highlight`] (straight RGBA; alpha is the strength).
pub const HIGHLIGHT_TINT: [u8; 4] = [255, 0, 255, 110];

const CHUNK_PIC0: usize = ck4_formats::egagraph::START_PICS;
const CHUNK_PICM0: usize = ck4_formats::egagraph::START_PICM;
const CHUNK_SPRITE0: usize = ck4_formats::egagraph::START_SPRITES;

/// One replaceable asset, by class index (pic = chunk - 6, picm = chunk - 121, sprite = chunk - 124).
#[derive(Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Debug)]
pub enum AssetRef {
    Tile16(u16),
    Tile16M(u16),
    Tile8(u16),
    Tile8M(u16),
    Pic(u16),
    PicM(u16),
    Sprite(u16),
    Font(u8),
}

impl AssetRef {
    /// Class name as used in pack folders and coverage reports.
    pub fn class_name(self) -> &'static str {
        match self {
            AssetRef::Tile16(_) => "tile16",
            AssetRef::Tile16M(_) => "tile16m",
            AssetRef::Tile8(_) => "tile8",
            AssetRef::Tile8M(_) => "tile8m",
            AssetRef::Pic(_) => "pics",
            AssetRef::PicM(_) => "picm",
            AssetRef::Sprite(_) => "sprites",
            AssetRef::Font(_) => "fonts",
        }
    }

    pub fn index(self) -> usize {
        match self {
            AssetRef::Tile16(i)
            | AssetRef::Tile16M(i)
            | AssetRef::Tile8(i)
            | AssetRef::Tile8M(i)
            | AssetRef::Pic(i)
            | AssetRef::PicM(i)
            | AssetRef::Sprite(i) => i as usize,
            AssetRef::Font(i) => i as usize,
        }
    }

    /// `false` for the unmasked tile classes, whose every pixel is opaque (`c & 0x0f`).
    pub fn is_masked(self) -> bool {
        !matches!(self, AssetRef::Tile16(_) | AssetRef::Tile8(_))
    }

    /// Pic, masked pic or sprite for an EGAGRAPH chunk number.
    pub fn from_chunk(chunk: usize) -> Option<AssetRef> {
        use ck4_formats::egagraph::{NUM_PICM, NUM_PICS, NUM_SPRITES};
        if (CHUNK_PIC0..CHUNK_PIC0 + NUM_PICS).contains(&chunk) {
            Some(AssetRef::Pic((chunk - CHUNK_PIC0) as u16))
        } else if (CHUNK_PICM0..CHUNK_PICM0 + NUM_PICM).contains(&chunk) {
            Some(AssetRef::PicM((chunk - CHUNK_PICM0) as u16))
        } else if (CHUNK_SPRITE0..CHUNK_SPRITE0 + NUM_SPRITES).contains(&chunk) {
            Some(AssetRef::Sprite((chunk - CHUNK_SPRITE0) as u16))
        } else {
            None
        }
    }
}

/// A premultiplied RGBA8 image.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HdImage {
    pub w: u32,
    pub h: u32,
    /// Premultiplied RGBA8, `w * h * 4` bytes.
    pub rgba: Vec<u8>,
    /// Every pixel has alpha 255.
    pub opaque: bool,
}

#[inline]
fn mul255(a: u32, b: u32) -> u32 {
    (a * b + 127) / 255
}

impl HdImage {
    /// Builds an image from straight (non-premultiplied) RGBA8, premultiplying it.
    pub fn from_straight_rgba(w: u32, h: u32, mut rgba: Vec<u8>) -> HdImage {
        rgba.resize((w as usize) * (h as usize) * 4, 0);
        let mut opaque = true;
        for px in rgba.chunks_exact_mut(4) {
            let a = px[3] as u32;
            if a != 255 {
                opaque = false;
                px[0] = mul255(px[0] as u32, a) as u8;
                px[1] = mul255(px[1] as u32, a) as u8;
                px[2] = mul255(px[2] as u32, a) as u8;
            }
        }
        HdImage { w, h, rgba, opaque }
    }

    /// Wraps already premultiplied RGBA8 and computes `opaque`.
    pub fn from_premultiplied(w: u32, h: u32, mut rgba: Vec<u8>) -> HdImage {
        rgba.resize((w as usize) * (h as usize) * 4, 0);
        let opaque = rgba.chunks_exact(4).all(|p| p[3] == 255);
        HdImage { w, h, rgba, opaque }
    }
}

/// A borrowed EGA asset: indexed pixels (`0..=15`, `| MASK_OR_FLAG`, or `TRANSPARENT`).
#[derive(Clone, Copy, Debug)]
pub struct EgaAsset<'a> {
    pub w: u32,
    pub h: u32,
    pub pixels: &'a [u8],
    /// Masked assets skip `TRANSPARENT` and OR `MASK_OR_FLAG` pixels into the background;
    /// unmasked ones (16x16 and 8x8 background tiles) draw every pixel as `c & 0x0f`.
    pub masked: bool,
}

impl<'a> EgaAsset<'a> {
    /// The EGA pixels of `r`, if the asset exists. `None` for fonts.
    pub fn of(assets: &'a Keen4Assets, r: AssetRef) -> Option<EgaAsset<'a>> {
        let g = &*assets.ega;
        let masked = r.is_masked();
        let i = r.index();
        let (w, h, pixels): (u32, u32, &'a [u8]) = match r {
            AssetRef::Tile16(_) => (16, 16, g.tile16.get(i)?.as_slice()),
            AssetRef::Tile16M(_) => (16, 16, g.tile16m.get(i)?.as_slice()),
            AssetRef::Tile8(_) if i < HD_TILE8_COUNT => (8, 8, g.tile8.get(i)?.as_slice()),
            AssetRef::Tile8M(_) if i < HD_TILE8M_COUNT => (8, 8, g.tile8m.get(i)?.as_slice()),
            AssetRef::Pic(_) => {
                let b = g.pics.get(i)?.as_ref()?;
                (b.width as u32, b.height as u32, b.pixels.as_slice())
            }
            AssetRef::PicM(_) => {
                let b = g.picms.get(i)?.as_ref()?;
                (b.width as u32, b.height as u32, b.pixels.as_slice())
            }
            AssetRef::Sprite(_) => {
                let b = &g.sprites.get(i)?.as_ref()?.bitmap;
                (b.width as u32, b.height as u32, b.pixels.as_slice())
            }
            _ => return None,
        };
        if w == 0 || h == 0 || pixels.len() < (w * h) as usize {
            return None;
        }
        Some(EgaAsset { w, h, pixels, masked })
    }
}

/// A set of HD images at one whole-number scale.
#[derive(Clone, Debug)]
pub struct HdPack {
    pub name: String,
    pub author: String,
    pub scale: usize,
    /// Optional replacement for the 16 base EGA colours (flat fills, text and fallback art).
    pub palette: Option<[[u8; 3]; 16]>,
    /// `spriteMargin` (logical pixels, `0..=HD_MAX_SPRITE_MARGIN`; larger values act as 0). With
    /// `M > 0` a sprite image may also be `(w + 2M) x (h + 2M)` times scale, drawn at
    /// `(x - M, y - M)` and clipped only by the frame.
    pub sprite_margin: u32,
    images: BTreeMap<AssetRef, HdImage>,
}

impl HdPack {
    /// An empty pack. `scale` is clamped to `HD_MIN_SCALE..=HD_MAX_SCALE`.
    pub fn new(scale: usize) -> HdPack {
        HdPack {
            name: String::new(),
            author: String::new(),
            scale: scale.clamp(HD_MIN_SCALE, HD_MAX_SCALE),
            palette: None,
            sprite_margin: 0,
            images: BTreeMap::new(),
        }
    }

    pub fn get(&self, r: AssetRef) -> Option<&HdImage> {
        self.images.get(&r)
    }

    pub fn put(&mut self, r: AssetRef, img: HdImage) {
        self.images.insert(r, img);
    }

    pub fn remove(&mut self, r: AssetRef) -> bool {
        self.images.remove(&r).is_some()
    }

    pub fn len(&self) -> usize {
        self.images.len()
    }

    pub fn is_empty(&self) -> bool {
        self.images.is_empty()
    }

    /// Bytes of decoded RGBA held by the pack.
    pub fn decoded_bytes(&self) -> usize {
        self.images.values().map(|i| i.rgba.len()).sum()
    }

    pub fn refs(&self) -> impl Iterator<Item = AssetRef> + '_ {
        self.images.keys().copied()
    }

    /// Logical (EGA pixel) size of an existing asset. `Font(n)` is `(256, 16 * height)`: a 16x16
    /// grid of cells 16 wide and one font height tall, glyph `row * 16 + col`, left-aligned.
    pub fn ega_size(assets: &Keen4Assets, r: AssetRef) -> Option<(u32, u32)> {
        match r {
            AssetRef::Font(n) => {
                let f = assets.ega.fonts.get(n as usize)?;
                (f.height > 0).then_some((256, 16 * f.height as u32))
            }
            _ => EgaAsset::of(assets, r).map(|a| (a.w, a.h)),
        }
    }

    /// `ega_size * scale`.
    pub fn expected_size(&self, assets: &Keen4Assets, r: AssetRef) -> Option<(u32, u32)> {
        let s = self.scale as u32;
        Self::ega_size(assets, r).map(|(w, h)| (w * s, h * s))
    }

    /// The sprite margin in effect: `sprite_margin`, or 0 when it exceeds
    /// [`HD_MAX_SPRITE_MARGIN`].
    pub fn effective_sprite_margin(&self) -> u32 {
        if self.sprite_margin <= HD_MAX_SPRITE_MARGIN {
            self.sprite_margin
        } else {
            0
        }
    }

    /// The margin form of a sprite: `(ega_w + 2M, ega_h + 2M) * scale`. `None` unless `r` is a
    /// sprite and the effective margin is non-zero.
    pub fn sprite_size_with_margin(&self, assets: &Keen4Assets, r: AssetRef) -> Option<(u32, u32)> {
        let (w, h) = Self::ega_size(assets, r)?;
        self.margin_size(r, w, h)
    }

    fn margin_size(&self, r: AssetRef, w: u32, h: u32) -> Option<(u32, u32)> {
        let m = self.effective_sprite_margin();
        if m == 0 || !matches!(r, AssetRef::Sprite(_)) {
            return None;
        }
        let s = self.scale as u32;
        Some(((w + 2 * m) * s, (h + 2 * m) * s))
    }

    /// Logical margin `img` is drawn with for asset `r` of EGA size `(w, h)`: `Some(0)` for the
    /// plain size, `Some(M)` for a sprite's margin form, `None` for any other size.
    pub fn image_margin(&self, r: AssetRef, w: u32, h: u32, img: &HdImage) -> Option<u32> {
        let s = self.scale as u32;
        if (img.w, img.h) == (w * s, h * s) {
            Some(0)
        } else if self.margin_size(r, w, h) == Some((img.w, img.h)) {
            Some(self.effective_sprite_margin())
        } else {
            None
        }
    }

    /// The pack image for `r` if it has the expected size (or, for a sprite, the margin size).
    pub fn image_for(&self, assets: &Keen4Assets, r: AssetRef) -> Option<&HdImage> {
        self.image_and_margin(assets, r).map(|(i, _)| i)
    }

    /// As [`image_for`](Self::image_for), with the image's logical margin.
    pub fn image_and_margin(&self, assets: &Keen4Assets, r: AssetRef) -> Option<(&HdImage, u32)> {
        let (w, h) = Self::ega_size(assets, r)?;
        let img = self.get(r)?;
        self.image_margin(r, w, h, img).map(|m| (img, m))
    }

    /// The upscaled original padded with a transparent margin of `margin` logical pixels.
    pub fn upscaled_ega_with_margin(assets: &Keen4Assets, r: AssetRef, scale: usize, margin: u32) -> Option<HdImage> {
        let img = Self::upscaled_ega(assets, r, scale)?;
        if margin == 0 {
            return Some(img);
        }
        let p = (margin as usize) * scale.max(1);
        let (w, h) = (img.w as usize, img.h as usize);
        let (pw, ph) = (w + 2 * p, h + 2 * p);
        let mut rgba = vec![0u8; pw * ph * 4];
        for y in 0..h {
            let d = ((y + p) * pw + p) * 4;
            rgba[d..d + w * 4].copy_from_slice(&img.rgba[y * w * 4..(y + 1) * w * 4]);
        }
        Some(HdImage::from_premultiplied(pw as u32, ph as u32, rgba))
    }

    /// Every asset that exists in `assets`, in class order.
    pub fn all_refs(assets: &Keen4Assets) -> Vec<AssetRef> {
        let g = &*assets.ega;
        let mut out = Vec::new();
        out.extend((0..g.tile16.len()).map(|i| AssetRef::Tile16(i as u16)));
        out.extend((0..g.tile16m.len()).map(|i| AssetRef::Tile16M(i as u16)));
        out.extend((0..g.tile8.len().min(HD_TILE8_COUNT)).map(|i| AssetRef::Tile8(i as u16)));
        out.extend((0..g.tile8m.len().min(HD_TILE8M_COUNT)).map(|i| AssetRef::Tile8M(i as u16)));
        out.extend((0..g.pics.len()).map(|i| AssetRef::Pic(i as u16)));
        out.extend((0..g.picms.len()).map(|i| AssetRef::PicM(i as u16)));
        out.extend((0..g.sprites.len()).map(|i| AssetRef::Sprite(i as u16)));
        out.extend((0..g.fonts.len()).map(|i| AssetRef::Font(i as u8)));
        out.retain(|&r| Self::ega_size(assets, r).is_some());
        out
    }

    /// Nearest upscale of the EGA asset through `PalettePreset::Ega`. Transparent pixels get
    /// alpha 0; `MASK_OR_FLAG` pixels (OR into the background) are approximated as opaque
    /// `c & 0x0f`. Fonts: white ink with alpha 255, everything else alpha 0.
    pub fn upscaled_ega(assets: &Keen4Assets, r: AssetRef, scale: usize) -> Option<HdImage> {
        let s = scale.max(1);
        let pal = PalettePreset::Ega.rgba_table();
        let (lw, lh) = Self::ega_size(assets, r)?;
        let (lw, lh) = (lw as usize, lh as usize);
        // Logical premultiplied RGBA first, then nearest upscale.
        let mut logical = vec![0u8; lw * lh * 4];
        match r {
            AssetRef::Font(n) => {
                let f = assets.ega.fonts.get(n as usize)?;
                let fh = f.height as i32;
                for code in 0..256usize {
                    let gw = f.widths[code] as i32;
                    if gw <= 0 {
                        continue;
                    }
                    let cell_x = (code % 16) as i32 * 16;
                    let cell_y = (code / 16) as i32 * fh;
                    walk_glyph_ink(f, code, 0, gw as usize, 0, |px, py| {
                        if px < 16 {
                            let di = (((cell_y + py) as usize) * lw + (cell_x + px) as usize) * 4;
                            logical[di..di + 4].copy_from_slice(&[255, 255, 255, 255]);
                        }
                    });
                }
            }
            _ => {
                let a = EgaAsset::of(assets, r)?;
                for (i, &c) in a.pixels[..lw * lh].iter().enumerate() {
                    if a.masked && c == TRANSPARENT {
                        continue;
                    }
                    logical[i * 4..i * 4 + 4].copy_from_slice(&pal[(c & 0x0f) as usize]);
                }
            }
        }
        Some(upscale_rgba(&logical, lw, lh, s))
    }

    /// Identity pack: every existing asset replaced by its own upscaled EGA image.
    pub fn from_upscaled_ega(assets: &Keen4Assets, scale: usize) -> HdPack {
        let mut pack = HdPack::new(scale);
        pack.name = format!("Upscaled EGA {}x", pack.scale);
        for r in Self::all_refs(assets) {
            if let Some(img) = Self::upscaled_ega(assets, r, pack.scale) {
                pack.put(r, img);
            }
        }
        pack
    }

    /// Built-in debug pack: hue-shifted upscales with a 1-HD-pixel grey line on the top and left
    /// tile edges. Tiles and sprites only.
    pub fn debug_tint(assets: &Keen4Assets, scale: usize) -> HdPack {
        let mut pack = HdPack::new(scale);
        pack.name = format!("Debug tint {}x", pack.scale);
        pack.author = "built-in".into();
        let s = pack.scale;
        for r in Self::all_refs(assets) {
            let is_tile = matches!(
                r,
                AssetRef::Tile16(_) | AssetRef::Tile16M(_) | AssetRef::Tile8(_) | AssetRef::Tile8M(_)
            );
            if !is_tile && !matches!(r, AssetRef::Sprite(_)) {
                continue;
            }
            let Some(mut img) = Self::upscaled_ega(assets, r, s) else {
                continue;
            };
            for px in img.rgba.chunks_exact_mut(4) {
                // Rotate channels: a 120 degree hue shift that keeps premultiplication valid.
                let (r0, g0, b0) = (px[0], px[1], px[2]);
                px[0] = g0;
                px[1] = b0;
                px[2] = r0;
            }
            if is_tile {
                let w = img.w as usize;
                let h = img.h as usize;
                for y in 0..h {
                    for x in 0..w {
                        if x != 0 && y != 0 {
                            continue;
                        }
                        let di = (y * w + x) * 4;
                        let a = img.rgba[di + 3] as u32;
                        let g = mul255(128, a) as u8;
                        img.rgba[di..di + 3].copy_from_slice(&[g, g, g]);
                    }
                }
            }
            pack.put(r, img);
        }
        pack
    }
}

/// Nearest upscale of a logical RGBA buffer by `s`; `opaque` computed.
fn upscale_rgba(logical: &[u8], lw: usize, lh: usize, s: usize) -> HdImage {
    let hw = lw * s;
    let mut rgba = vec![0u8; hw * lh * s * 4];
    for ly in 0..lh {
        let row0 = ly * s * hw * 4;
        expand_row(&logical[ly * lw * 4..(ly + 1) * lw * 4], s, &mut rgba[row0..row0 + hw * 4]);
        for k in 1..s {
            rgba.copy_within(row0..row0 + hw * 4, row0 + k * hw * 4);
        }
    }
    HdImage::from_premultiplied((hw) as u32, (lh * s) as u32, rgba)
}

/// Expands each RGBA pixel of `src` into `s` copies in `dst`.
#[inline]
fn expand_row(src: &[u8], s: usize, dst: &mut [u8]) {
    for (i, px) in src.chunks_exact(4).enumerate() {
        for k in 0..s {
            let d = (i * s + k) * 4;
            dst[d..d + 4].copy_from_slice(px);
        }
    }
}

/// Graphics mode requested by the host.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum GfxMode {
    #[default]
    Ega,
    Hd,
    Split,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct HdRenderOpts {
    /// Tint every logical pixel drawn from EGA fallback art.
    pub highlight_fallbacks: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FrameInfo {
    /// Logical frame size.
    pub w: usize,
    pub h: usize,
    pub scale: usize,
    /// `mirror_all` ran: the whole HD frame is a copy of the EGA frame (except, in the intro's
    /// dissolve, the revealed title picture pixels, taken from the pack's HD title when it has one).
    pub mirrored_all: bool,
}

// ---------------------------------------------------------------------------------------------
// Colours
// ---------------------------------------------------------------------------------------------

/// The 16-colour index an EGA palette register selects (bits 0..2 = B/G/R, bit 4 = intensity).
#[inline]
pub fn ega_register_index(reg: u8) -> usize {
    ((reg & 0x07) | if (reg & 0x10) != 0 { 8 } else { 0 }) as usize
}

/// HD palette for a frame drawn through EGA palette registers `regs`.
/// Without a pack palette this is exactly `preset.remap_ega_registers(regs)`; with one, entry
/// `i` is the preset-mapped `pack_palette[f(i)]`, `f` being the same register remap.
pub fn hd_palette_for_regs(
    preset: PalettePreset,
    regs: &[u8; 16],
    pack_palette: Option<&[[u8; 3]; 16]>,
) -> [[u8; 4]; 16] {
    match pack_palette {
        None => preset.remap_ega_registers(regs),
        Some(p) => {
            let x = ColorXform::new(preset, 3);
            let mut out = [[0u8; 4]; 16];
            for (i, &r) in regs.iter().enumerate() {
                let [cr, cg, cb] = p[ega_register_index(r)];
                out[i] = x.apply_always([cr, cg, cb, 255]);
            }
            out
        }
    }
}

/// HD palette at a fade level (`0..=5`); see [`hd_palette_for_regs`].
pub fn hd_palette(
    preset: PalettePreset,
    fade_level: u8,
    pack_palette: Option<&[[u8; 3]; 16]>,
) -> [[u8; 4]; 16] {
    hd_palette_for_regs(preset, &EGA_FADE_PALETTES[(fade_level as usize).min(5)], pack_palette)
}

const Q: i32 = 4096;

/// Per-frame colour transform for HD art: approximates the palette preset and the EGA fade level
/// with an integer 3x3 matrix plus a white offset on premultiplied pixels. Opaque pixels equal to
/// one of the 16 base EGA colours map exactly to `fade_palette(preset, fade_level)`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ColorXform {
    identity: bool,
    /// Q12 matrix, rows = output channel.
    m: [[i32; 3]; 3],
    /// Straight white added in proportion to alpha.
    white: [i32; 3],
    exact: [[u8; 4]; 16],
}

impl Default for ColorXform {
    fn default() -> Self {
        Self::identity()
    }
}

impl ColorXform {
    pub fn identity() -> ColorXform {
        ColorXform {
            identity: true,
            m: [[Q, 0, 0], [0, Q, 0], [0, 0, Q]],
            white: [0; 3],
            exact: PalettePreset::Ega.rgba_table(),
        }
    }

    pub fn new(preset: PalettePreset, fade_level: u8) -> ColorXform {
        let level = fade_level.min(5);
        if preset == PalettePreset::Ega && level == 3 {
            return Self::identity();
        }
        let qf = |v: f32| (v * Q as f32).round() as i32;
        let lum = |k: [f32; 3]| -> [[i32; 3]; 3] {
            let l = [0.299f32, 0.587, 0.114];
            let mut m = [[0i32; 3]; 3];
            for c in 0..3 {
                for j in 0..3 {
                    m[c][j] = qf(l[j] * k[c] / 255.0);
                }
            }
            m
        };
        let base = match preset {
            PalettePreset::Ega => [[Q, 0, 0], [0, Q, 0], [0, 0, Q]],
            PalettePreset::Dimmed => [[qf(0.35), 0, 0], [0, qf(0.35), 0], [0, 0, qf(0.45)]],
            PalettePreset::GreenCrt => lum([36.0, 255.0, 84.0]),
            PalettePreset::AmberCrt => lum([255.0, 176.0, 32.0]),
        };
        let wt = preset.rgba_table()[15];
        let (num, den, white_part) = match level {
            0 => (0, 1, 0),
            1 => (1, 3, 0),
            2 => (2, 3, 0),
            3 => (1, 1, 0),
            4 => (1, 2, 1),
            _ => (0, 1, 2),
        };
        let mut m = base;
        for row in m.iter_mut() {
            for v in row.iter_mut() {
                *v = *v * num / den;
            }
        }
        let white = [
            wt[0] as i32 * white_part / 2,
            wt[1] as i32 * white_part / 2,
            wt[2] as i32 * white_part / 2,
        ];
        ColorXform {
            identity: false,
            m,
            white,
            exact: fade_palette(preset, level),
        }
    }

    #[inline]
    pub fn is_identity(&self) -> bool {
        self.identity
    }

    /// Transforms one premultiplied pixel.
    #[inline]
    pub fn apply(&self, px: [u8; 4]) -> [u8; 4] {
        if self.identity {
            px
        } else {
            self.apply_always(px)
        }
    }

    fn apply_always(&self, px: [u8; 4]) -> [u8; 4] {
        if px[3] == 255 && px[..3].iter().all(|&c| c % 0x55 == 0) {
            if let Some(i) = BASE_EGA_RGB.iter().position(|c| c[..] == px[..3]) {
                return self.exact[i];
            }
        }
        self.formula(px)
    }

    fn formula(&self, px: [u8; 4]) -> [u8; 4] {
        let a = px[3] as i32;
        let mut out = [0u8; 4];
        for c in 0..3 {
            let lin = (self.m[c][0] * px[0] as i32
                + self.m[c][1] * px[1] as i32
                + self.m[c][2] * px[2] as i32
                + Q / 2)
                >> 12;
            let v = lin + (self.white[c] * a + 127) / 255;
            out[c] = v.clamp(0, a) as u8;
        }
        out[3] = a as u8;
        out
    }
}

// ---------------------------------------------------------------------------------------------
// Glyph walk
// ---------------------------------------------------------------------------------------------

/// Glyph codes `draw_keen_text` uses for a string: chars above 0xff become `'?'`.
pub fn str_codes(text: &str) -> impl Iterator<Item = usize> + '_ {
    text.chars().map(|ch| if (ch as u32) <= 0xff { ch as usize } else { b'?' as usize })
}

/// Visits each glyph with a positive width as `(code, x, width)`, advancing by the signed font
/// width exactly as `draw_keen_text` / `draw_keen_bytes_xor` do.
pub fn walk_glyphs(
    font: &FontAsset,
    x: i32,
    codes: impl IntoIterator<Item = usize>,
    mut f: impl FnMut(usize, i32, usize),
) {
    let mut cx = x;
    for code in codes {
        let code = code & 0xff;
        let gw = font.widths[code] as i32;
        if gw > 0 {
            f(code, cx, gw as usize);
        }
        cx += gw;
    }
}

/// Visits the (unclipped) ink pixels of one glyph in drawing order: rows, then row bytes
/// (`ceil(width / 8)` per row), then bits; missing data reads as 0.
pub fn walk_glyph_ink(
    font: &FontAsset,
    code: usize,
    cx: i32,
    gw: usize,
    y: i32,
    mut f: impl FnMut(i32, i32),
) {
    let loc = font.locations[code & 0xff] as usize;
    let rb = gw.div_ceil(8);
    for row in 0..font.height as usize {
        let py = y + row as i32;
        for s in 0..rb {
            let b = font.raw_data.get(loc + row * rb + s).copied().unwrap_or(0);
            let max_bit = 8.min(gw.saturating_sub(s * 8));
            for bit in 0..max_bit {
                if (b & (0x80 >> bit)) != 0 {
                    f(cx + (s * 8 + bit) as i32, py);
                }
            }
        }
    }
}

/// Visits every (unclipped) ink pixel of a text run in the order the EGA helpers draw them.
pub fn walk_text_ink(
    font: &FontAsset,
    x: i32,
    y: i32,
    codes: impl IntoIterator<Item = usize>,
    mut f: impl FnMut(i32, i32),
) {
    walk_glyphs(font, x, codes, |code, cx, gw| walk_glyph_ink(font, code, cx, gw, y, &mut f));
}

/// A pack font image if it has the size `font` needs at `scale`.
pub fn font_image<'p>(pack: &'p HdPack, n: u8, font: &FontAsset, scale: usize) -> Option<&'p HdImage> {
    if pack.scale != scale {
        return None;
    }
    let img = pack.get(AssetRef::Font(n))?;
    (img.w as usize == 256 * scale && img.h as usize == 16 * font.height as usize * scale).then_some(img)
}

// ---------------------------------------------------------------------------------------------
// Rasteriser
// ---------------------------------------------------------------------------------------------

/// The HD frame: a `(w * scale) x (h * scale)` RGBA buffer plus a per-logical-pixel tag plane,
/// drawn in logical coordinates alongside the EGA frame.
#[derive(Clone, Debug)]
pub struct HdTarget {
    w: usize,
    h: usize,
    scale: usize,
    buf: Vec<u8>,
    tags: Vec<u8>,
    ega_pal: [[u8; 4]; 16],
    hd_pal: [[u8; 4]; 16],
    xform: ColorXform,
    row: Vec<u8>,
    present: Vec<bool>,
    xor_scratch: Vec<u32>,
}

impl HdTarget {
    pub fn new(w: usize, h: usize, scale: usize) -> HdTarget {
        Self::with_buffer(w, h, scale, Vec::new())
    }

    /// Reuses `buf`'s allocation; it is resized to the HD frame size (contents kept up to that).
    pub fn with_buffer(w: usize, h: usize, scale: usize, mut buf: Vec<u8>) -> HdTarget {
        let scale = scale.max(1);
        buf.resize(w * h * scale * scale * 4, 0);
        let ega = PalettePreset::Ega.rgba_table();
        HdTarget {
            w,
            h,
            scale,
            buf,
            tags: vec![TAG_PROCEDURAL; w * h],
            ega_pal: ega,
            hd_pal: ega,
            xform: ColorXform::identity(),
            row: Vec::new(),
            present: Vec::new(),
            xor_scratch: Vec::new(),
        }
    }

    pub fn width(&self) -> usize {
        self.w
    }
    pub fn height(&self) -> usize {
        self.h
    }
    pub fn scale(&self) -> usize {
        self.scale
    }
    pub fn hd_width(&self) -> usize {
        self.w * self.scale
    }
    pub fn hd_height(&self) -> usize {
        self.h * self.scale
    }
    pub fn pixels(&self) -> &[u8] {
        &self.buf
    }
    pub fn pixels_mut(&mut self) -> &mut [u8] {
        &mut self.buf
    }
    pub fn into_pixels(self) -> Vec<u8> {
        self.buf
    }
    /// Takes the HD buffer out, leaving an empty one (the target must not be drawn to after).
    pub fn take_pixels(&mut self) -> Vec<u8> {
        std::mem::take(&mut self.buf)
    }
    pub fn tags(&self) -> &[u8] {
        &self.tags
    }
    pub fn ega_pal(&self) -> &[[u8; 4]; 16] {
        &self.ega_pal
    }
    pub fn hd_pal(&self) -> &[[u8; 4]; 16] {
        &self.hd_pal
    }
    pub fn xform(&self) -> &ColorXform {
        &self.xform
    }

    /// `ega_pal`: the table the EGA helpers draw with. `hd_pal`: what HD writes for each index.
    pub fn set_palettes(&mut self, ega_pal: [[u8; 4]; 16], hd_pal: [[u8; 4]; 16]) {
        self.ega_pal = ega_pal;
        self.hd_pal = hd_pal;
    }

    pub fn set_xform(&mut self, xform: ColorXform) {
        self.xform = xform;
    }

    /// Clips a logical rectangle to the frame: `(x0, y0, x1, y1)` or `None` if empty.
    fn clip(&self, x: i32, y: i32, w: i32, h: i32) -> Option<(usize, usize, usize, usize)> {
        let x0 = x.max(0);
        let y0 = y.max(0);
        let x1 = x.saturating_add(w).min(self.w as i32);
        let y1 = y.saturating_add(h).min(self.h as i32);
        (x0 < x1 && y0 < y1).then_some((x0 as usize, y0 as usize, x1 as usize, y1 as usize))
    }

    fn fill_hd_rect(&mut self, x0: usize, y0: usize, x1: usize, y1: usize, color: [u8; 4]) {
        let s = self.scale;
        let hw = self.w * s;
        let (hx0, hx1) = (x0 * s, x1 * s);
        let first = (y0 * s * hw + hx0) * 4;
        let n = (hx1 - hx0) * 4;
        for px in self.buf[first..first + n].chunks_exact_mut(4) {
            px.copy_from_slice(&color);
        }
        for hy in y0 * s + 1..y1 * s {
            let d = (hy * hw + hx0) * 4;
            self.buf.copy_within(first..first + n, d);
        }
        for ly in y0..y1 {
            self.tags[ly * self.w + x0..ly * self.w + x1].fill(TAG_PROCEDURAL);
        }
    }

    /// Fills the whole frame with palette index `index`.
    pub fn fill(&mut self, index: usize) {
        let c = self.hd_pal[index & 0x0f];
        for px in self.buf.chunks_exact_mut(4) {
            px.copy_from_slice(&c);
        }
        self.tags.fill(TAG_PROCEDURAL);
    }

    /// Fills a logical rectangle with palette index `index` (clipped like `draw_rect`).
    pub fn rect(&mut self, x: i32, y: i32, w: i32, h: i32, index: usize) {
        let c = self.hd_pal[index & 0x0f];
        self.rect_rgba(x, y, w, h, c);
    }

    /// Fills a logical rectangle with a raw colour (debug overlays).
    pub fn rect_rgba(&mut self, x: i32, y: i32, w: i32, h: i32, rgba: [u8; 4]) {
        if let Some((x0, y0, x1, y1)) = self.clip(x, y, w, h) {
            self.fill_hd_rect(x0, y0, x1, y1, rgba);
        }
    }

    /// Draws asset `r` at logical `(x, y)`: the pack's image if it has one of the expected size
    /// (`src` size times scale, and the pack's scale equals the target's), else the fallback.
    /// A sprite image in the pack's margin form is drawn at `(x - M, y - M)`.
    /// Call it after the EGA helper drew the same asset into `ega`.
    #[allow(clippy::too_many_arguments)]
    pub fn blit_asset(
        &mut self,
        pack: Option<&HdPack>,
        r: AssetRef,
        src: &EgaAsset,
        x: i32,
        y: i32,
        clip_y: Option<(i32, i32)>,
        ega: &[u8],
    ) {
        let found = pack
            .filter(|p| p.scale == self.scale)
            .and_then(|p| p.get(r).and_then(|img| p.image_margin(r, src.w, src.h, img).map(|m| (img, m))));
        match found {
            Some((img, m)) => self.blit_image_margin_or_fallback(Some(img), m, src, x, y, clip_y, ega),
            None => self.blit_image_margin_or_fallback(None, 0, src, x, y, clip_y, ega),
        }
    }

    /// As [`blit_asset`](Self::blit_asset) with the image already looked up. An image of the
    /// wrong size is ignored (fallback).
    ///
    /// Fallback: each EGA pixel becomes an S x S block of `hd_pal[c & 0x0f]`; a masked pixel with
    /// `MASK_OR_FLAG` instead takes the post-draw EGA pixel at that place, looked up in `ega_pal`
    /// and written as the `hd_pal` entry of the same index (raw colour if not found).
    #[allow(clippy::too_many_arguments)]
    pub fn blit_image_or_fallback(
        &mut self,
        img: Option<&HdImage>,
        src: &EgaAsset,
        x: i32,
        y: i32,
        clip_y: Option<(i32, i32)>,
        ega: &[u8],
    ) {
        self.blit_image_margin_or_fallback(img, 0, src, x, y, clip_y, ega);
    }

    /// As [`blit_image_or_fallback`](Self::blit_image_or_fallback) for an image that carries a
    /// margin of `margin` logical pixels on every side: it must be `(w + 2 * margin) * scale` by
    /// `(h + 2 * margin) * scale` and is drawn at `(x - margin, y - margin)`, clipped by the frame
    /// (and `clip_y`) but not by the asset's box. Tags follow the EGA mask.
    #[allow(clippy::too_many_arguments)]
    pub fn blit_image_margin_or_fallback(
        &mut self,
        img: Option<&HdImage>,
        margin: u32,
        src: &EgaAsset,
        x: i32,
        y: i32,
        clip_y: Option<(i32, i32)>,
        ega: &[u8],
    ) {
        let s = self.scale;
        let (aw, ah) = (src.w as usize, src.h as usize);
        if src.pixels.len() < aw * ah {
            return;
        }
        let (cy0, cy1) = match clip_y {
            Some((a, b)) => (a.max(0), b.min(self.h as i32)),
            None => (0, self.h as i32),
        };
        let m = margin as usize;
        let img = img.filter(|i| i.w as usize == (aw + 2 * m) * s && i.h as usize == (ah + 2 * m) * s);

        // The EGA box: tags (and the fallback) cover only it.
        let x0 = x.max(0);
        let x1 = x.saturating_add(aw as i32).min(self.w as i32);
        let y0 = y.max(cy0);
        let y1 = y.saturating_add(ah as i32).min(cy1);
        if x0 < x1 && y0 < y1 {
            let (x0, x1, y0, y1) = (x0 as usize, x1 as usize, y0 as usize, y1 as usize);
            let tag = if img.is_some() { TAG_HD } else { TAG_FALLBACK };
            let sx0 = (x0 as i32 - x) as usize;
            let sy0 = (y0 as i32 - y) as usize;
            let n = x1 - x0;
            for ly in y0..y1 {
                let srow = &src.pixels[(sy0 + ly - y0) * aw + sx0..][..n];
                let trow = &mut self.tags[ly * self.w + x0..ly * self.w + x1];
                for (t, &c) in trow.iter_mut().zip(srow) {
                    if !src.masked || c != TRANSPARENT {
                        *t = tag;
                    }
                }
            }
            if img.is_none() {
                self.fallback_rows(src, x, y, x0, x1, y0, y1, ega);
                return;
            }
        }
        let Some(img) = img else { return };

        // The image box: the EGA box grown by the margin.
        let (ix, iy) = (x - margin as i32, y - margin as i32);
        let x0 = ix.max(0);
        let x1 = ix.saturating_add((aw + 2 * m) as i32).min(self.w as i32);
        let y0 = iy.max(cy0);
        let y1 = iy.saturating_add((ah + 2 * m) as i32).min(cy1);
        if x0 >= x1 || y0 >= y1 {
            return;
        }
        let (x0, x1, y0, y1) = (x0 as usize, x1 as usize, y0 as usize, y1 as usize);
        let sx0 = (x0 as i32 - ix) as usize;
        let hw = self.w * s;
        let iw = img.w as usize;
        let hn = (x1 - x0) * s;
        for hy in y0 * s..y1 * s {
            let sy = (hy as i32 - iy * s as i32) as usize;
            let so = (sy * iw + sx0 * s) * 4;
            let srow = &img.rgba[so..so + hn * 4];
            let d = (hy * hw + x0 * s) * 4;
            let drow = &mut self.buf[d..d + hn * 4];
            blend_row(srow, drow, img.opaque, &self.xform);
        }
    }

    /// Fallback rows of an asset blit (visible box `x0..x1`, `y0..y1`): expands one logical row
    /// into a scratch row, then copies it S times.
    #[allow(clippy::too_many_arguments)]
    fn fallback_rows(
        &mut self,
        src: &EgaAsset,
        x: i32,
        y: i32,
        x0: usize,
        x1: usize,
        y0: usize,
        y1: usize,
        ega: &[u8],
    ) {
        let s = self.scale;
        let aw = src.w as usize;
        let sx0 = (x0 as i32 - x) as usize;
        let sy0 = (y0 as i32 - y) as usize;
        let n = x1 - x0;
        let hw = self.w * s;
        let hn = n * s;
        self.row.resize(hn * 4, 0);
        self.present.resize(n, false);
        for ly in y0..y1 {
            let srow = &src.pixels[(sy0 + ly - y0) * aw + sx0..][..n];
            let mut all = true;
            for (i, &c) in srow.iter().enumerate() {
                let color = if src.masked && c == TRANSPARENT {
                    self.present[i] = false;
                    all = false;
                    continue;
                } else if src.masked && (c & MASK_OR_FLAG) != 0 {
                    let ei = (ly * self.w + x0 + i) * 4;
                    match ega.get(ei..ei + 4) {
                        Some(e) => match self.ega_pal.iter().position(|p| p[..] == *e) {
                            Some(idx) => self.hd_pal[idx],
                            None => [e[0], e[1], e[2], e[3]],
                        },
                        None => self.hd_pal[(c & 0x0f) as usize],
                    }
                } else {
                    self.hd_pal[(c & 0x0f) as usize]
                };
                self.present[i] = true;
                for k in 0..s {
                    let o = (i * s + k) * 4;
                    self.row[o..o + 4].copy_from_slice(&color);
                }
            }
            for hy in ly * s..(ly + 1) * s {
                let d = (hy * hw + x0 * s) * 4;
                let drow = &mut self.buf[d..d + hn * 4];
                if all {
                    drow.copy_from_slice(&self.row[..hn * 4]);
                } else {
                    copy_present_runs(&self.row, &self.present[..n], s, drow);
                }
            }
        }
    }

    /// Source-over blends the `S x S` block of `img` for each image-local logical pixel
    /// `(col, row)` in `pixels` onto the frame, `img`'s top-left at logical `(x, y)` (through the
    /// frame's colour transform). Pixels outside the frame or the image are skipped; the blocks
    /// written are tagged [`TAG_HD`].
    pub fn reveal_image_pixels(
        &mut self,
        img: &HdImage,
        x: i32,
        y: i32,
        pixels: impl IntoIterator<Item = (usize, usize)>,
    ) {
        let s = self.scale;
        let hw = self.w * s;
        let iw = img.w as usize;
        let (lw, lh) = (iw / s, img.h as usize / s);
        for (col, row) in pixels {
            if col >= lw || row >= lh {
                continue;
            }
            let (px, py) = (x + col as i32, y + row as i32);
            if !self.in_frame(px, py) {
                continue;
            }
            let (px, py) = (px as usize, py as usize);
            for k in 0..s {
                let so = ((row * s + k) * iw + col * s) * 4;
                let d = ((py * s + k) * hw + px * s) * 4;
                blend_row(&img.rgba[so..so + s * 4], &mut self.buf[d..d + s * 4], img.opaque, &self.xform);
            }
            self.tags[py * self.w + px] = TAG_HD;
        }
    }

    /// Writes one logical pixel as an S x S block (no clipping; caller ensures in frame).
    fn put_block(&mut self, lx: usize, ly: usize, color: [u8; 4]) {
        let s = self.scale;
        let hw = self.w * s;
        for hy in ly * s..(ly + 1) * s {
            let d = (hy * hw + lx * s) * 4;
            for px in self.buf[d..d + s * 4].chunks_exact_mut(4) {
                px.copy_from_slice(&color);
            }
        }
    }

    #[inline]
    fn in_frame(&self, px: i32, py: i32) -> bool {
        px >= 0 && py >= 0 && (px as usize) < self.w && (py as usize) < self.h
    }

    /// Text in palette colour `fg` (with optional 1-pixel shadow), mirroring `draw_keen_text`.
    /// With `font_img` (see [`font_image`]) the glyph cell's alpha is the coverage of `hd_pal[fg]`;
    /// otherwise each ink pixel is an S x S block.
    #[allow(clippy::too_many_arguments)]
    pub fn text(
        &mut self,
        font_img: Option<&HdImage>,
        font: &FontAsset,
        x: i32,
        y: i32,
        text: &str,
        fg: usize,
        shadow: Option<usize>,
    ) {
        self.text_codes(font_img, font, x, y, str_codes(text), fg, shadow);
    }

    /// As [`text`](Self::text) for raw glyph codes.
    #[allow(clippy::too_many_arguments)]
    pub fn text_codes(
        &mut self,
        font_img: Option<&HdImage>,
        font: &FontAsset,
        x: i32,
        y: i32,
        codes: impl IntoIterator<Item = usize>,
        fg: usize,
        shadow: Option<usize>,
    ) {
        let fgc = self.hd_pal[fg & 0x0f];
        let shc = shadow.map(|i| self.hd_pal[i & 0x0f]);
        let font_img = font_img.filter(|i| {
            i.w as usize == 256 * self.scale && i.h as usize == 16 * font.height as usize * self.scale
        });
        let codes: Vec<usize> = codes.into_iter().collect();
        match font_img {
            None => {
                walk_text_ink(font, x, y, codes.iter().copied(), |px, py| {
                    if let Some(sh) = shc {
                        if self.in_frame(px + 1, py + 1) {
                            self.put_block((px + 1) as usize, (py + 1) as usize, sh);
                            self.tags[(py + 1) as usize * self.w + (px + 1) as usize] = TAG_PROCEDURAL;
                        }
                    }
                    if self.in_frame(px, py) {
                        self.put_block(px as usize, py as usize, fgc);
                        self.tags[py as usize * self.w + px as usize] = TAG_PROCEDURAL;
                    }
                });
            }
            Some(img) => {
                walk_glyphs(font, x, codes.iter().copied(), |code, cx, gw| {
                    if let Some(sh) = shc {
                        self.font_cell(img, font, code, cx + 1, y + 1, gw, |_, _| sh);
                    }
                    self.font_cell(img, font, code, cx, y, gw, |_, _| fgc);
                    walk_glyph_ink(font, code, cx, gw, y, |px, py| {
                        if self.in_frame(px, py) {
                            self.tags[py as usize * self.w + px as usize] = TAG_PROCEDURAL;
                        }
                    });
                });
            }
        }
    }

    /// Blends one font cell (glyph `code`, logical width `gw` capped at 16) at logical `(cx, y)`,
    /// with ink colour `ink(lx, ly)` per logical pixel and the cell alpha as coverage.
    #[allow(clippy::too_many_arguments)]
    fn font_cell(
        &mut self,
        img: &HdImage,
        font: &FontAsset,
        code: usize,
        cx: i32,
        y: i32,
        gw: usize,
        mut ink: impl FnMut(usize, usize) -> [u8; 4],
    ) {
        let s = self.scale;
        let fh = font.height as usize;
        let lw = gw.min(16) as i32;
        let Some((x0, y0, x1, y1)) = self.clip(cx, y, lw, fh as i32) else {
            return;
        };
        let iw = img.w as usize;
        let cell_x = (code % 16) * 16 * s;
        let cell_y = (code / 16) * fh * s;
        let hw = self.w * s;
        for ly in y0..y1 {
            for hy in ly * s..(ly + 1) * s {
                let sy = cell_y + (hy as i32 - y * s as i32) as usize;
                for lx in x0..x1 {
                    let c = ink(lx, ly);
                    for hx in lx * s..(lx + 1) * s {
                        let sx = cell_x + (hx as i32 - cx * s as i32) as usize;
                        let cov = img.rgba[(sy * iw + sx) * 4 + 3] as u32;
                        if cov == 0 {
                            continue;
                        }
                        let d = (hy * hw + hx) * 4;
                        let dst = &mut self.buf[d..d + 4];
                        if cov == 255 {
                            dst.copy_from_slice(&c);
                        } else {
                            for k in 0..4 {
                                dst[k] = ((c[k] as u32 * cov + dst[k] as u32 * (255 - cov) + 127) / 255) as u8;
                            }
                        }
                    }
                }
            }
        }
    }

    /// XOR text, mirroring `draw_keen_bytes_xor`. Must run BEFORE the EGA helper: each covered
    /// pixel's index is the first position of the EGA pixel in `ega_pal` (0 if absent), and the
    /// ink is `hd_pal[(idx ^ mask) & 15]`. Pixels covered an even number of times stay as they are.
    #[allow(clippy::too_many_arguments)]
    pub fn text_xor(
        &mut self,
        font_img: Option<&HdImage>,
        font: &FontAsset,
        x: i32,
        y: i32,
        bytes: &[u8],
        xor_mask: usize,
        ega: &[u8],
    ) {
        let mask = xor_mask & 0x0f;
        let w = self.w;
        let ega_pal = self.ega_pal;
        let hd_pal = self.hd_pal;
        let ink_at = move |lx: usize, ly: usize| -> [u8; 4] {
            let ei = (ly * w + lx) * 4;
            let idx = ega
                .get(ei..ei + 4)
                .and_then(|e| ega_pal.iter().position(|p| p[..] == *e))
                .unwrap_or(0);
            hd_pal[(idx ^ mask) & 0x0f]
        };
        let font_img = font_img.filter(|i| {
            i.w as usize == 256 * self.scale && i.h as usize == 16 * font.height as usize * self.scale
        });
        match font_img {
            None => {
                let mut visits = std::mem::take(&mut self.xor_scratch);
                visits.clear();
                walk_text_ink(font, x, y, bytes.iter().map(|&b| b as usize), |px, py| {
                    if self.in_frame(px, py) {
                        visits.push((py as usize * w + px as usize) as u32);
                    }
                });
                visits.sort_unstable();
                let mut i = 0;
                while i < visits.len() {
                    let p = visits[i];
                    let mut j = i + 1;
                    while j < visits.len() && visits[j] == p {
                        j += 1;
                    }
                    if (j - i) % 2 == 1 {
                        let (lx, ly) = (p as usize % w, p as usize / w);
                        self.put_block(lx, ly, ink_at(lx, ly));
                        self.tags[p as usize] = TAG_PROCEDURAL;
                    }
                    i = j;
                }
                self.xor_scratch = visits;
            }
            Some(img) => {
                walk_glyphs(font, x, bytes.iter().map(|&b| b as usize), |code, cx, gw| {
                    self.font_cell(img, font, code, cx, y, gw, ink_at);
                    walk_glyph_ink(font, code, cx, gw, y, |px, py| {
                        if self.in_frame(px, py) {
                            self.tags[py as usize * w + px as usize] = TAG_PROCEDURAL;
                        }
                    });
                });
            }
        }
    }

    /// Copies the whole EGA frame (`w * h` RGBA) as a nearest upscale; tags reset to 0.
    pub fn mirror_all(&mut self, ega: &[u8]) {
        self.mirror_rect(ega, 0, 0, self.w as i32, self.h as i32);
    }

    /// Copies a logical rectangle of the EGA frame as a nearest upscale; tags reset to 0 there.
    pub fn mirror_rect(&mut self, ega: &[u8], x: i32, y: i32, w: i32, h: i32) {
        let Some((x0, y0, x1, y1)) = self.clip(x, y, w, h) else {
            return;
        };
        if ega.len() < self.w * self.h * 4 {
            return;
        }
        let s = self.scale;
        let hw = self.w * s;
        let hn = (x1 - x0) * s;
        self.row.resize(hn * 4, 0);
        for ly in y0..y1 {
            let src = &ega[(ly * self.w + x0) * 4..(ly * self.w + x1) * 4];
            expand_row(src, s, &mut self.row[..hn * 4]);
            for hy in ly * s..(ly + 1) * s {
                let d = (hy * hw + x0 * s) * 4;
                self.buf[d..d + hn * 4].copy_from_slice(&self.row[..hn * 4]);
            }
            self.tags[ly * self.w + x0..ly * self.w + x1].fill(TAG_PROCEDURAL);
        }
    }

    /// Tints every logical pixel tagged [`TAG_FALLBACK`] with straight RGBA `tint`.
    pub fn highlight(&mut self, tint: [u8; 4]) {
        let s = self.scale;
        let hw = self.w * s;
        let a = tint[3] as u32;
        for ly in 0..self.h {
            for lx in 0..self.w {
                if self.tags[ly * self.w + lx] != TAG_FALLBACK {
                    continue;
                }
                for hy in ly * s..(ly + 1) * s {
                    let d = (hy * hw + lx * s) * 4;
                    for px in self.buf[d..d + s * 4].chunks_exact_mut(4) {
                        for k in 0..3 {
                            px[k] = ((tint[k] as u32 * a + px[k] as u32 * (255 - a) + 127) / 255) as u8;
                        }
                    }
                }
            }
        }
    }
}

/// Source-over blend of a premultiplied row (after `xform`) onto `dst`.
#[inline]
fn blend_row(src: &[u8], dst: &mut [u8], opaque: bool, xform: &ColorXform) {
    if opaque && xform.is_identity() {
        dst.copy_from_slice(src);
        return;
    }
    for (s, d) in src.chunks_exact(4).zip(dst.chunks_exact_mut(4)) {
        let p = xform.apply([s[0], s[1], s[2], s[3]]);
        let a = p[3] as u32;
        if a == 255 {
            d.copy_from_slice(&p);
        } else if a != 0 {
            let inv = 255 - a;
            for k in 0..4 {
                d[k] = (p[k] as u32 + mul255(d[k] as u32, inv)).min(255) as u8;
            }
        }
    }
}

/// Copies the runs of present logical pixels (each `s` HD pixels wide) from `row` into `dst`.
fn copy_present_runs(row: &[u8], present: &[bool], s: usize, dst: &mut [u8]) {
    let mut i = 0;
    while i < present.len() {
        if !present[i] {
            i += 1;
            continue;
        }
        let start = i;
        while i < present.len() && present[i] {
            i += 1;
        }
        let (a, b) = (start * s * 4, i * s * 4);
        dst[a..b].copy_from_slice(&row[a..b]);
    }
}

// ---------------------------------------------------------------------------------------------
// Frame entry points
// ---------------------------------------------------------------------------------------------

/// Renders the EGA frame into `ega_out` (byte-identical to [`render_frame`]) and the HD frame into
/// `hd_out` at `pack.scale`. Every typed draw is repeated on the HD frame; only the terminator
/// intro and the story crawl copy their EGA frame over (`FrameInfo::mirrored_all`).
pub fn render_frame_hd(
    sim: &KeenSim,
    assets: &Keen4Assets,
    pack: &HdPack,
    opts: &HdRenderOpts,
    ega_out: &mut Vec<u8>,
    hd_out: &mut Vec<u8>,
) -> FrameInfo {
    let (w, h) = frame_dimensions(sim.display.widescreen);
    ega_out.resize(w * h * 4, 0);
    let scale = pack.scale.clamp(HD_MIN_SCALE, HD_MAX_SCALE);
    let mut t = HdTarget::with_buffer(w, h, scale, std::mem::take(hd_out));
    let mirrored_all = {
        let mut cv = Canvas::new(ega_out.as_mut_slice(), w, h, assets).with_hd(&mut t, Some(pack));
        render_canvas(sim, &mut cv);
        cv.mirrored_all()
    };
    if opts.highlight_fallbacks {
        t.highlight(HIGHLIGHT_TINT);
    }
    *hd_out = t.into_pixels();
    FrameInfo {
        w,
        h,
        scale,
        mirrored_all,
    }
}

/// One asset draw under a picked pixel.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PickItem {
    pub asset: AssetRef,
    /// The pack has an image of the expected size for this asset.
    pub replaced: bool,
    /// Logical pixel inside the asset. For fonts: inside the pack font grid image
    /// (`(code % 16) * 16 + x`, `(code / 16) * height + y`).
    pub local_x: i32,
    pub local_y: i32,
}

/// Every typed asset draw whose EGA pixel at logical `(lx, ly)` is opaque, top-most first. A
/// procedural fill or rectangle over the point hides everything drawn before it. Re-renders the
/// frame with a recorder (EGA only); nothing is recorded during normal rendering.
pub fn pick_frame(sim: &KeenSim, assets: &Keen4Assets, pack: Option<&HdPack>, lx: i32, ly: i32) -> Vec<PickItem> {
    let (w, h) = frame_dimensions(sim.display.widescreen);
    if lx < 0 || ly < 0 || lx >= w as i32 || ly >= h as i32 {
        return Vec::new();
    }
    let mut rec = Recorder::pick(lx, ly);
    let mut ega = vec![0u8; w * h * 4];
    {
        let mut cv = Canvas::new(&mut ega, w, h, assets).with_pack(pack).with_recorder(&mut rec);
        render_canvas(sim, &mut cv);
    }
    match rec {
        Recorder::Pick { mut items, .. } => {
            items.reverse();
            items
        }
        Recorder::Top { .. } => Vec::new(),
    }
}

/// The asset that last wrote each logical pixel of the frame (`None`: flat fill, rectangle or
/// mirrored pixels), `w * h` entries in row order.
pub fn top_asset_map(sim: &KeenSim, assets: &Keen4Assets) -> (usize, usize, Vec<Option<AssetRef>>) {
    let (w, h) = frame_dimensions(sim.display.widescreen);
    let mut rec = Recorder::top(w, h);
    let mut ega = vec![0u8; w * h * 4];
    {
        let mut cv = Canvas::new(&mut ega, w, h, assets).with_recorder(&mut rec);
        render_canvas(sim, &mut cv);
    }
    match rec {
        Recorder::Top { top, .. } => (w, h, top),
        Recorder::Pick { .. } => (w, h, Vec::new()),
    }
}

/// Software split: a `(w * scale) x (h * scale)` RGBA frame showing the nearest-upscaled EGA
/// frame left of logical `column` and the HD frame from it on.
pub fn compose_split(ega: &[u8], hd: &[u8], w: usize, h: usize, scale: usize, column: usize) -> Vec<u8> {
    let s = scale.max(1);
    let hw = w * s;
    let col = column.min(w);
    let mut out = vec![0u8; hw * h * s * 4];
    if ega.len() < w * h * 4 || hd.len() < hw * h * s * 4 {
        return out;
    }
    let left = col * s * 4;
    for ly in 0..h {
        for hy in ly * s..(ly + 1) * s {
            let d = hy * hw * 4;
            expand_row(&ega[ly * w * 4..(ly * w + col) * 4], s, &mut out[d..d + left]);
            out[d + left..d + hw * 4].copy_from_slice(&hd[d + left..d + hw * 4]);
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::renderer::{draw_keen_text, frame_dimensions, render_frame};
    use crate::types::{Difficulty, GameMode, InputState};
    use std::path::Path;
    use std::sync::OnceLock;

    fn assets() -> &'static Keen4Assets {
        static A: OnceLock<Keen4Assets> = OnceLock::new();
        A.get_or_init(|| {
            let base = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../game");
            let game_dir = ck4_formats::resolve_game_dir(&base);
            let exe = std::fs::read(ck4_formats::find_game_exe(&game_dir).unwrap()).unwrap();
            let ega = std::fs::read(game_dir.join("EGAGRAPH.CK4")).unwrap();
            let maps = std::fs::read(game_dir.join("GAMEMAPS.CK4")).unwrap();
            let audio = std::fs::read(game_dir.join("AUDIO.CK4")).unwrap();
            Keen4Assets::from_bytes(&exe, &ega, &maps, &audio).unwrap()
        })
    }

    /// Independent nearest upscale for comparisons.
    fn naive_upscale(ega: &[u8], w: usize, h: usize, s: usize) -> Vec<u8> {
        let mut out = vec![0u8; w * s * h * s * 4];
        for hy in 0..h * s {
            for hx in 0..w * s {
                let si = ((hy / s) * w + hx / s) * 4;
                let di = (hy * w * s + hx) * 4;
                out[di..di + 4].copy_from_slice(&ega[si..si + 4]);
            }
        }
        out
    }

    fn px(buf: &[u8], i: usize) -> [u8; 4] {
        [buf[i * 4], buf[i * 4 + 1], buf[i * 4 + 2], buf[i * 4 + 3]]
    }

    // ---- synthetic fixture -------------------------------------------------------------

    const LW: usize = 13;
    const LH: usize = 9;

    fn test_pals() -> ([[u8; 4]; 16], [[u8; 4]; 16]) {
        let mut ega = [[0u8; 4]; 16];
        let mut hd = [[0u8; 4]; 16];
        for i in 0..16 {
            ega[i] = [i as u8 * 10, 1, 2, 255];
            hd[i] = [200, i as u8 * 7 + 3, 9, 255];
        }
        (ega, hd)
    }

    /// EGA frame: palette colours, plus one raw colour not in the table.
    fn test_ega() -> Vec<u8> {
        let (ega_pal, _) = test_pals();
        let mut ega = vec![0u8; LW * LH * 4];
        for ly in 0..LH {
            for lx in 0..LW {
                let i = ly * LW + lx;
                let c = if (lx, ly) == (5, 4) { [1, 2, 3, 255] } else { ega_pal[(lx * 3 + ly) % 16] };
                ega[i * 4..i * 4 + 4].copy_from_slice(&c);
            }
        }
        ega
    }

    fn target(s: usize) -> HdTarget {
        let mut t = HdTarget::new(LW, LH, s);
        for (i, p) in t.buf.chunks_exact_mut(4).enumerate() {
            let (hx, hy) = (i % (LW * s), i / (LW * s));
            p.copy_from_slice(&[hx as u8, hy as u8, 7, 255]);
        }
        let (e, h) = test_pals();
        t.set_palettes(e, h);
        t.tags.fill(9);
        t
    }

    const AW: usize = 5;
    const AH: usize = 4;

    fn test_asset_pixels(masked: bool) -> Vec<u8> {
        (0..AW * AH)
            .map(|i| match i % 7 {
                0 if masked => TRANSPARENT,
                3 if masked => MASK_OR_FLAG | (i % 16) as u8,
                0 => TRANSPARENT, // unmasked: drawn as index 15
                _ => (i % 16) as u8,
            })
            .collect()
    }

    fn test_image(s: usize, alpha: impl Fn(usize, usize) -> u8) -> HdImage {
        let (w, h) = (AW * s, AH * s);
        let mut rgba = Vec::with_capacity(w * h * 4);
        for y in 0..h {
            for x in 0..w {
                rgba.extend_from_slice(&[x as u8 * 3 + 1, y as u8 * 5 + 2, 0xA5, alpha(x, y)]);
            }
        }
        HdImage::from_straight_rgba(w as u32, h as u32, rgba)
    }

    const POSITIONS: [(i32, i32); 11] = [
        (4, 3),   // interior
        (-2, -1), // negative, clipped top-left
        (-3, 2),  // left edge
        (10, 2),  // right edge
        (4, -2),  // top edge
        (4, 7),   // bottom edge
        (11, 8),  // bottom-right corner
        (-5, 0),  // fully off left
        (13, 0),  // fully off right
        (0, 9),   // fully off bottom
        (0, -4),  // fully off top
    ];

    /// Naive per-HD-pixel reference for an asset blit.
    #[allow(clippy::too_many_arguments)]
    fn reference_blit(
        before: &HdTarget,
        img: Option<&HdImage>,
        pixels: &[u8],
        masked: bool,
        x: i32,
        y: i32,
        clip_y: Option<(i32, i32)>,
        ega: &[u8],
    ) -> (Vec<u8>, Vec<u8>) {
        let s = before.scale;
        let mut buf = before.buf.clone();
        let mut tags = before.tags.clone();
        let (cy0, cy1) = clip_y.unwrap_or((0, LH as i32));
        for hy in 0..LH * s {
            for hx in 0..LW * s {
                let (lx, ly) = ((hx / s) as i32, (hy / s) as i32);
                let (ax, ay) = (lx - x, ly - y);
                if ax < 0 || ay < 0 || ax >= AW as i32 || ay >= AH as i32 || ly < cy0 || ly >= cy1 {
                    continue;
                }
                let c = pixels[ay as usize * AW + ax as usize];
                let li = ly as usize * LW + lx as usize;
                let di = hy * LW * s + hx;
                let opaque_px = !masked || c != TRANSPARENT;
                if opaque_px {
                    tags[li] = if img.is_some() { TAG_HD } else { TAG_FALLBACK };
                }
                if let Some(img) = img {
                    let sx = hx as i32 - x * s as i32;
                    let sy = hy as i32 - y * s as i32;
                    let si = (sy as usize * img.w as usize + sx as usize) * 4;
                    let p = &img.rgba[si..si + 4];
                    let a = p[3] as u32;
                    for k in 0..4 {
                        let d = buf[di * 4 + k] as u32;
                        buf[di * 4 + k] = (p[k] as u32 + (d * (255 - a) + 127) / 255).min(255) as u8;
                    }
                } else if opaque_px {
                    let color = if masked && c & MASK_OR_FLAG != 0 {
                        let e = px(ega, li);
                        match before.ega_pal.iter().position(|p| *p == e) {
                            Some(i) => before.hd_pal[i],
                            None => e,
                        }
                    } else {
                        before.hd_pal[(c & 15) as usize]
                    };
                    buf[di * 4..di * 4 + 4].copy_from_slice(&color);
                }
            }
        }
        (buf, tags)
    }

    fn run_blit_case(s: usize, masked: bool, with_img: Option<HdImage>, clip_y: Option<(i32, i32)>) {
        let pixels = test_asset_pixels(masked);
        let ega = test_ega();
        for &(x, y) in &POSITIONS {
            let mut t = target(s);
            let before = t.clone();
            let src = EgaAsset { w: AW as u32, h: AH as u32, pixels: &pixels, masked };
            t.blit_image_or_fallback(with_img.as_ref(), &src, x, y, clip_y, &ega);
            let (rb, rt) = reference_blit(&before, with_img.as_ref(), &pixels, masked, x, y, clip_y, &ega);
            assert!(t.buf == rb, "pixels differ: s={s} masked={masked} hit={} at ({x},{y}) clip={clip_y:?}", with_img.is_some());
            assert!(t.tags == rt, "tags differ: s={s} masked={masked} at ({x},{y})");
        }
    }

    #[test]
    fn blit_fingerprint_hit_and_miss_all_edges() {
        for s in [2, 3] {
            for masked in [false, true] {
                run_blit_case(s, masked, None, None);
                run_blit_case(s, masked, Some(test_image(s, |_, _| 255)), None);
                // Partial alpha everywhere (plus fully transparent and opaque pixels).
                run_blit_case(s, masked, Some(test_image(s, |x, y| ((x * 37 + y * 11) % 256) as u8)), None);
            }
        }
    }

    #[test]
    fn blit_y_clip_band() {
        for s in [2, 3] {
            for clip in [(2, 6), (-3, 20), (4, 5), (6, 2), (0, 0)] {
                run_blit_case(s, true, None, Some(clip));
                run_blit_case(s, true, Some(test_image(s, |_, _| 255)), Some(clip));
                run_blit_case(s, false, Some(test_image(s, |x, _| (x * 20) as u8)), Some(clip));
            }
        }
    }

    #[test]
    fn wrong_size_image_falls_back() {
        let s = 2;
        let pixels = test_asset_pixels(true);
        let ega = test_ega();
        let src = EgaAsset { w: AW as u32, h: AH as u32, pixels: &pixels, masked: true };
        let mut a = target(s);
        let mut b = target(s);
        a.blit_image_or_fallback(Some(&test_image(3, |_, _| 255)), &src, 1, 1, None, &ega);
        b.blit_image_or_fallback(None, &src, 1, 1, None, &ega);
        assert_eq!(a.buf, b.buf);
        // Pack scale mismatch also falls back.
        let mut pack = HdPack::new(3);
        pack.put(AssetRef::Sprite(0), test_image(3, |_, _| 255));
        let mut c = target(s);
        c.blit_asset(Some(&pack), AssetRef::Sprite(0), &src, 1, 1, None, &ega);
        assert_eq!(c.buf, b.buf);
    }

    /// A 3x2 masked sprite (one transparent pixel) with margin 2: the image is a solid marker in
    /// the margin and a solid centre colour, drawn at `(x - 2, y - 2)` and clipped by the frame.
    #[test]
    fn margin_sprite_draws_outside_the_box_and_clips_to_the_frame() {
        const MARK: [u8; 4] = [1, 254, 3, 255];
        const CENTRE: [u8; 4] = [90, 80, 70, 255];
        let (aw, ah, m) = (3usize, 2usize, 2usize);
        let pixels = [5u8, TRANSPARENT, 6, 7, 8, 9];
        let ega = test_ega();
        for s in [2usize, 3] {
            let (iw, ih) = ((aw + 2 * m) * s, (ah + 2 * m) * s);
            let mut rgba = Vec::with_capacity(iw * ih * 4);
            for hy in 0..ih {
                for hx in 0..iw {
                    let (lx, ly) = (hx / s, hy / s);
                    let inside = lx >= m && lx < m + aw && ly >= m && ly < m + ah;
                    rgba.extend_from_slice(if inside { &CENTRE } else { &MARK });
                }
            }
            let img = HdImage::from_premultiplied(iw as u32, ih as u32, rgba);
            let mut pack = HdPack::new(s);
            pack.sprite_margin = m as u32;
            let r = AssetRef::Sprite(0);
            pack.put(r, img);
            // Inside, every edge, and boxes fully outside the frame whose margin still shows.
            let positions = [(4, 3), (0, 0), (-1, -1), (10, 7), (LW as i32 - 3, LH as i32 - 2), (-3, 3), (4, -2), (LW as i32, 2), (5, LH as i32 + 1), (-6, 2)];
            let mut seen_outside = [false; 4];
            for (x, y) in positions {
                let mut t = target(s);
                let before = t.clone();
                let src = EgaAsset { w: aw as u32, h: ah as u32, pixels: &pixels, masked: true };
                t.blit_asset(Some(&pack), r, &src, x, y, None, &ega);
                let hw = LW * s;
                for hy in 0..LH * s {
                    for hx in 0..hw {
                        let (lx, ly) = ((hx / s) as i32, (hy / s) as i32);
                        let (ix, iy) = (lx - (x - m as i32), ly - (y - m as i32));
                        let in_img = ix >= 0 && iy >= 0 && ix < (aw + 2 * m) as i32 && iy < (ah + 2 * m) as i32;
                        let in_box = lx >= x && ly >= y && lx < x + aw as i32 && ly < y + ah as i32;
                        let want = if in_box {
                            CENTRE
                        } else if in_img {
                            if lx < x {
                                seen_outside[0] = true;
                            } else if lx >= x + aw as i32 {
                                seen_outside[1] = true;
                            } else if ly < y {
                                seen_outside[2] = true;
                            } else {
                                seen_outside[3] = true;
                            }
                            MARK
                        } else {
                            px(&before.buf, hy * hw + hx)
                        };
                        assert_eq!(px(&t.buf, hy * hw + hx), want, "s={s} at ({x},{y}): HD ({hx},{hy})");
                    }
                }
                for ly in 0..LH as i32 {
                    for lx in 0..LW as i32 {
                        let (ax, ay) = (lx - x, ly - y);
                        let in_box = ax >= 0 && ay >= 0 && ax < aw as i32 && ay < ah as i32;
                        let opaque = in_box && pixels[(ay as usize) * aw + ax as usize] != TRANSPARENT;
                        let want = if opaque { TAG_HD } else { 9 };
                        assert_eq!(t.tags[ly as usize * LW + lx as usize], want, "tag s={s} ({x},{y}) at ({lx},{ly})");
                    }
                }
            }
            assert_eq!(seen_outside, [true; 4], "margin seen on all four sides");

            // Margin 0 (or out of range) refuses the margin form: fallback.
            for bad in [0, 17] {
                let mut p2 = pack.clone();
                p2.sprite_margin = bad;
                let mut a = target(s);
                let mut b = target(s);
                let src = EgaAsset { w: aw as u32, h: ah as u32, pixels: &pixels, masked: true };
                a.blit_asset(Some(&p2), r, &src, 4, 3, None, &ega);
                b.blit_asset(None, r, &src, 4, 3, None, &ega);
                assert!(a.buf == b.buf, "margin {bad}: margin-form image must fall back");
            }
        }
    }

    #[test]
    fn sprite_margin_sizes() {
        let a = assets();
        let r = AssetRef::Sprite(3);
        let (w, h) = HdPack::ega_size(a, r).unwrap();
        let mut p = HdPack::new(2);
        assert_eq!(p.sprite_size_with_margin(a, r), None);
        p.sprite_margin = 4;
        assert_eq!(p.expected_size(a, r), Some((w * 2, h * 2)));
        assert_eq!(p.sprite_size_with_margin(a, r), Some(((w + 8) * 2, (h + 8) * 2)));
        assert_eq!(p.sprite_size_with_margin(a, AssetRef::Tile16(5)), None);
        let padded = HdPack::upscaled_ega_with_margin(a, r, 2, 4).unwrap();
        assert_eq!((padded.w, padded.h), ((w + 8) * 2, (h + 8) * 2));
        p.put(r, padded.clone());
        assert_eq!(p.image_and_margin(a, r).map(|(_, m)| m), Some(4));
        p.put(r, HdPack::upscaled_ega(a, r, 2).unwrap());
        assert_eq!(p.image_and_margin(a, r).map(|(_, m)| m), Some(0));
        p.put(r, HdPack::upscaled_ega_with_margin(a, r, 2, 3).unwrap());
        assert!(p.image_for(a, r).is_none(), "wrong margin");
        p.put(r, padded);
        p.sprite_margin = 17;
        assert_eq!(p.effective_sprite_margin(), 0);
        assert!(p.image_for(a, r).is_none(), "out-of-range margin acts as 0");
        // Only sprites take the margin form.
        let mut q = HdPack::new(2);
        q.sprite_margin = 4;
        let t = AssetRef::Tile16M(5);
        q.put(t, HdPack::upscaled_ega_with_margin(a, t, 2, 4).unwrap());
        assert!(q.image_for(a, t).is_none());
    }

    #[test]
    fn partial_alpha_blend_values() {
        let mut t = HdTarget::new(1, 1, 2);
        t.pixels_mut().copy_from_slice(&[100, 50, 200, 255].repeat(4));
        // Straight (255, 0, 100) at alpha 128 -> premultiplied (128, 0, 50, 128).
        let img = HdImage::from_straight_rgba(2, 2, [255, 0, 100, 128].repeat(4));
        assert_eq!(&img.rgba[..4], &[128, 0, 50, 128]);
        assert!(!img.opaque);
        let pixels = [3u8];
        let src = EgaAsset { w: 1, h: 1, pixels: &pixels, masked: true };
        t.blit_image_or_fallback(Some(&img), &src, 0, 0, None, &[0; 4]);
        // d = s + d * 127 / 255 (rounded): 128 + 50 = 178, 0 + 25 = 25, 50 + 100 = 150, alpha 255.
        assert_eq!(&t.pixels()[..4], &[178, 25, 150, 255]);
        assert_eq!(t.tags(), &[TAG_HD]);
    }

    #[test]
    fn fill_and_rect_fingerprint() {
        for s in [2, 3] {
            for &(x, y) in &POSITIONS {
                for (rw, rh) in [(5, 4), (0, 3), (-2, 2), (20, 20)] {
                    let mut t = target(s);
                    let before = t.clone();
                    t.rect(x, y, rw, rh, 6);
                    let mut t2 = target(s);
                    t2.rect_rgba(x, y, rw, rh, [9, 8, 7, 6]);
                    for hy in 0..LH * s {
                        for hx in 0..LW * s {
                            let (lx, ly) = ((hx / s) as i32, (hy / s) as i32);
                            let inside = lx >= x && ly >= y && lx < x + rw && ly < y + rh;
                            let i = hy * LW * s + hx;
                            let li = ly as usize * LW + lx as usize;
                            if inside {
                                assert_eq!(px(&t.buf, i), before.hd_pal[6]);
                                assert_eq!(px(&t2.buf, i), [9, 8, 7, 6]);
                                assert_eq!(t.tags[li], TAG_PROCEDURAL);
                            } else {
                                assert_eq!(px(&t.buf, i), px(&before.buf, i));
                                assert_eq!(px(&t2.buf, i), px(&before.buf, i));
                                assert_eq!(t.tags[li], 9);
                            }
                        }
                    }
                }
            }
            let mut t = target(s);
            t.fill(11);
            assert!(t.buf.chunks_exact(4).all(|p| p == t.hd_pal[11]));
            assert!(t.tags.iter().all(|&g| g == TAG_PROCEDURAL));
        }
    }

    #[test]
    fn mirror_rect_and_all_fingerprint() {
        let mut ega = vec![0u8; LW * LH * 4];
        for (i, p) in ega.chunks_exact_mut(4).enumerate() {
            p.copy_from_slice(&[i as u8, (i / 7) as u8, 33, 255]);
        }
        for s in [2, 3, 5] {
            for &(x, y) in &POSITIONS {
                let mut t = target(s);
                let before = t.clone();
                t.mirror_rect(&ega, x, y, 6, 5);
                for hy in 0..LH * s {
                    for hx in 0..LW * s {
                        let (lx, ly) = ((hx / s) as i32, (hy / s) as i32);
                        let inside = lx >= x && ly >= y && lx < x + 6 && ly < y + 5;
                        let i = hy * LW * s + hx;
                        let want = if inside { px(&ega, ly as usize * LW + lx as usize) } else { px(&before.buf, i) };
                        assert_eq!(px(&t.buf, i), want, "s={s} ({x},{y})");
                    }
                }
            }
            let mut t = target(s);
            t.mirror_all(&ega);
            assert_eq!(t.buf, naive_upscale(&ega, LW, LH, s));
        }
    }

    #[test]
    fn highlight_tints_only_fallback_pixels() {
        let s = 2;
        let pixels = test_asset_pixels(true);
        let ega = test_ega();
        let src = EgaAsset { w: AW as u32, h: AH as u32, pixels: &pixels, masked: true };
        let mut t = target(s);
        t.tags.fill(TAG_PROCEDURAL);
        t.blit_image_or_fallback(None, &src, 0, 0, None, &ega);
        t.blit_image_or_fallback(Some(&test_image(s, |_, _| 255)), &src, 7, 4, None, &ega);
        let before = t.clone();
        t.highlight([255, 0, 0, 255]);
        for hy in 0..LH * s {
            for hx in 0..LW * s {
                let li = (hy / s) * LW + hx / s;
                let i = hy * LW * s + hx;
                if before.tags[li] == TAG_FALLBACK {
                    assert_eq!(px(&t.buf, i), [255, 0, 0, 255]);
                } else {
                    assert_eq!(px(&t.buf, i), px(&before.buf, i));
                }
            }
        }
        assert!(before.tags.contains(&TAG_HD));
    }

    #[test]
    fn compose_split_columns() {
        let (w, h, s) = (7, 3, 3);
        let ega: Vec<u8> = (0..w * h * 4).map(|i| i as u8).collect();
        let hd: Vec<u8> = (0..w * s * h * s * 4).map(|i| (i * 7 + 1) as u8).collect();
        let up = naive_upscale(&ega, w, h, s);
        for column in [0, 1, 4, 7, 99] {
            let out = compose_split(&ega, &hd, w, h, s, column);
            for hy in 0..h * s {
                for hx in 0..w * s {
                    let i = hy * w * s + hx;
                    let want = if hx < column.min(w) * s { px(&up, i) } else { px(&hd, i) };
                    assert_eq!(px(&out, i), want);
                }
            }
        }
    }

    // ---- colours ---------------------------------------------------------------------

    const PRESETS: [PalettePreset; 4] = [
        PalettePreset::Ega,
        PalettePreset::Dimmed,
        PalettePreset::GreenCrt,
        PalettePreset::AmberCrt,
    ];

    #[test]
    fn color_xform_maps_base_colours_exactly() {
        for p in PRESETS {
            let x = ColorXform::new(p, 3);
            assert_eq!(x.is_identity(), p == PalettePreset::Ega);
            let table = p.rgba_table();
            for (i, c) in BASE_EGA_RGB.iter().enumerate() {
                assert_eq!(x.apply([c[0], c[1], c[2], 255]), table[i], "{p:?} colour {i}");
                // The formula alone stays close to the exact table.
                let f = x.formula([c[0], c[1], c[2], 255]);
                for k in 0..3 {
                    assert!((f[k] as i32 - table[i][k] as i32).abs() <= 2, "{p:?} {i} formula {f:?} vs {:?}", table[i]);
                }
            }
            for level in 0..=5u8 {
                let x = ColorXform::new(p, level);
                let fp = fade_palette(p, level);
                for (i, c) in BASE_EGA_RGB.iter().enumerate() {
                    assert_eq!(x.apply([c[0], c[1], c[2], 255]), fp[i]);
                }
                // Premultiplied output stays valid for any input.
                let q = x.apply([60, 20, 90, 100]);
                assert!(q[0] <= q[3] && q[1] <= q[3] && q[2] <= q[3] && q[3] == 100);
            }
            assert_eq!(ColorXform::new(p, 0).apply([77, 88, 99, 255]), [0, 0, 0, 255]);
            let wt = p.rgba_table()[15];
            assert_eq!(ColorXform::new(p, 5).apply([77, 88, 99, 255]), wt);
        }
        assert!(ColorXform::new(PalettePreset::Ega, 2).apply([200, 200, 200, 255])[0] < 200);
    }

    #[test]
    fn hd_palette_matches_frame_table() {
        for p in PRESETS {
            for level in 0..=5u8 {
                assert_eq!(hd_palette(p, level, None), fade_palette(p, level));
                // A pack palette equal to the base colours reproduces the frame table.
                assert_eq!(hd_palette(p, level, Some(&BASE_EGA_RGB)), fade_palette(p, level));
            }
        }
        let mut pal = BASE_EGA_RGB;
        pal[1] = [10, 20, 200];
        let t = hd_palette(PalettePreset::Ega, 3, Some(&pal));
        assert_eq!(t[1], [10, 20, 200, 255]);
        // Fade level 2 sends index 1 through register 0 -> pack colour 0.
        assert_eq!(hd_palette(PalettePreset::Ega, 2, Some(&pal))[1], [0, 0, 0, 255]);
        assert_eq!(hd_palette(PalettePreset::Ega, 1, Some(&pal))[9], [10, 20, 200, 255]);
    }

    // ---- real assets ------------------------------------------------------------------

    #[test]
    fn expected_sizes_for_every_class() {
        let a = assets();
        let pack = HdPack::new(4);
        let cases: [(AssetRef, Option<(u32, u32)>); 14] = [
            (AssetRef::Tile16(0), Some((16, 16))),
            (AssetRef::Tile16(1295), Some((16, 16))),
            (AssetRef::Tile16(1296), None),
            (AssetRef::Tile16M(2915), Some((16, 16))),
            (AssetRef::Tile16M(2916), None),
            (AssetRef::Tile8(103), Some((8, 8))),
            (AssetRef::Tile8(104), None),
            (AssetRef::Tile8M(19), Some((8, 8))),
            (AssetRef::Tile8M(20), None),
            (AssetRef::Pic(115), None),
            (AssetRef::PicM(3), None),
            (AssetRef::Sprite(397), None),
            (AssetRef::Font(0), Some((256, 160))),
            (AssetRef::Font(1), Some((256, 112))),
        ];
        for (r, want) in cases {
            assert_eq!(HdPack::ega_size(a, r), want, "{r:?}");
            assert_eq!(pack.expected_size(a, r), want.map(|(w, h)| (w * 4, h * 4)), "{r:?}");
        }
        let title = a.ega.pic_by_chunk(109).unwrap();
        assert_eq!(
            HdPack::ega_size(a, AssetRef::Pic(103)),
            Some((title.width as u32, title.height as u32))
        );
        assert_eq!(AssetRef::from_chunk(109), Some(AssetRef::Pic(103)));
        assert_eq!(AssetRef::from_chunk(121), Some(AssetRef::PicM(0)));
        let spr = a.ega.sprite_by_chunk(253).unwrap();
        assert_eq!(AssetRef::from_chunk(253), Some(AssetRef::Sprite(129)));
        assert_eq!(
            pack.expected_size(a, AssetRef::Sprite(129)),
            Some((spr.bitmap.width as u32 * 4, spr.bitmap.height as u32 * 4))
        );
        for r in HdPack::all_refs(a) {
            let (w, h) = HdPack::ega_size(a, r).unwrap();
            let img = HdPack::upscaled_ega(a, r, 3).unwrap();
            assert_eq!((img.w, img.h), (w * 3, h * 3), "{r:?}");
            assert_eq!(img.rgba.len(), (img.w * img.h * 4) as usize);
        }
        // Every font glyph fits its 16-wide cell.
        // Every glyph of the two replaceable fonts fits its 16-wide cell (font 2, the crawl
        // font, has wider glyphs; it is not replaceable).
        for f in a.ega.fonts.iter().take(2) {
            assert!(f.widths.iter().all(|&w| w <= 16));
        }
    }

    #[test]
    fn identity_pack_images_equal_fallback_blits() {
        let a = assets();
        let s = 3;
        let pack = HdPack::from_upscaled_ega(a, s);
        assert!(pack.len() > 4000);
        let pal = PalettePreset::Ega.rgba_table();
        let (w, h) = (40usize, 40usize);
        let mut checked = 0;
        for r in HdPack::all_refs(a).into_iter().step_by(7) {
            let Some(src) = EgaAsset::of(a, r) else { continue };
            // A black frame with the asset drawn as the EGA helper would (OR into black).
            let mut ega = vec![0u8; w * h * 4];
            for p in ega.chunks_exact_mut(4) {
                p.copy_from_slice(&pal[0]);
            }
            let (x, y) = (-3, 5);
            for ay in 0..src.h as i32 {
                for ax in 0..src.w as i32 {
                    let (lx, ly) = (x + ax, y + ay);
                    if lx < 0 || ly < 0 || lx >= w as i32 || ly >= h as i32 {
                        continue;
                    }
                    let c = src.pixels[(ay * src.w as i32 + ax) as usize];
                    if src.masked && c == TRANSPARENT {
                        continue;
                    }
                    let i = (ly as usize * w + lx as usize) * 4;
                    ega[i..i + 4].copy_from_slice(&pal[(c & 15) as usize]);
                }
            }
            let mut hit = HdTarget::new(w, h, s);
            let mut miss = HdTarget::new(w, h, s);
            let black: Vec<u8> = (0..w * h).flat_map(|_| pal[0]).collect();
            hit.mirror_all(&black);
            miss.mirror_all(&black);
            hit.blit_asset(Some(&pack), r, &src, x, y, None, &ega);
            miss.blit_asset(None, r, &src, x, y, None, &ega);
            assert!(hit.pixels() == miss.pixels(), "{r:?}");
            assert!(hit.tags().iter().all(|&t| t != TAG_FALLBACK));
            checked += 1;
        }
        assert!(checked > 500);
    }

    // ---- text ----------------------------------------------------------------------------

    fn walk_written(font: &FontAsset, x: i32, y: i32, text: &str, shadow: bool, w: usize, h: usize) -> Vec<bool> {
        let mut set = vec![false; w * h];
        walk_text_ink(font, x, y, str_codes(text), |px, py| {
            for (dx, on) in [(1, shadow), (0, true)] {
                let (qx, qy) = (px + dx, py + dx);
                if on && qx >= 0 && qy >= 0 && (qx as usize) < w && (qy as usize) < h {
                    set[qy as usize * w + qx as usize] = true;
                }
            }
        });
        set
    }

    #[test]
    fn glyph_walk_matches_draw_keen_text() {
        let a = assets();
        let pal = PalettePreset::Ega.rgba_table();
        let (w, h) = (70usize, 24usize);
        let texts = ["Keen 4!", "Wg\u{20ac}y|_", "", "AAAAAAAAAAAAAAAAAAAA"];
        let positions = [(3, 4), (-4, -3), (60, 5), (10, 20), (-200, 0), (0, -9), (10, 24)];
        for (fi, font) in a.ega.fonts.iter().take(2).enumerate() {
            for text in texts {
                for &(x, y) in &positions {
                    for shadow in [None, Some(8usize)] {
                        let mut ega = vec![0u8; w * h * 4];
                        for p in ega.chunks_exact_mut(4) {
                            p.copy_from_slice(&pal[0]);
                        }
                        let bg = ega.clone();
                        draw_keen_text(&mut ega, w, h, font, x, y, text, &pal, 15, shadow);
                        let changed: Vec<bool> = (0..w * h).map(|i| px(&ega, i) != px(&bg, i)).collect();
                        let walked = walk_written(font, x, y, text, shadow.is_some(), w, h);
                        assert_eq!(changed, walked, "font {fi} {text:?} at ({x},{y}) shadow {shadow:?}");

                        // The HD text equals the upscaled EGA text, with and without a font image.
                        for s in [2, 3] {
                            let mut t = HdTarget::new(w, h, s);
                            t.set_palettes(pal, pal);
                            t.mirror_all(&bg);
                            let mut t2 = t.clone();
                            t.text(None, font, x, y, text, 15, shadow);
                            assert!(t.pixels() == naive_upscale(&ega, w, h, s).as_slice(), "hd text s={s}");
                            let img = HdPack::upscaled_ega(a, AssetRef::Font(fi as u8), s).unwrap();
                            t2.text(Some(&img), font, x, y, text, 15, shadow);
                            assert!(t2.pixels() == t.pixels(), "hd font text s={s} {text:?} ({x},{y})");
                        }
                    }
                }
            }
        }
    }

    fn high_score_sim(name: &str) -> (KeenSim, Vec<u8>) {
        let a = assets();
        let mut sim = KeenSim::new(a);
        sim.open_high_scores(a);
        sim.step(a, InputState::default());
        for (i, e) in sim.state.high_scores.iter_mut().enumerate() {
            e.name = if i == 2 { name.to_string() } else { String::new() };
            e.completed = 0;
        }
        if let GameMode::HighScores { entering_slot, .. } = &mut sim.state.mode {
            *entering_slot = None;
        }
        sim.state.fade_level = 3;
        let mut fb = Vec::new();
        render_frame(&sim, a, &mut fb);
        (sim, fb)
    }

    #[test]
    fn xor_text_matches_high_score_screen() {
        let a = assets();
        let font = &a.ega.fonts[0];
        let name = "Kx Ny";
        let (sim, with) = high_score_sim(name);
        let (_, without) = high_score_sim("");
        let (w, h) = frame_dimensions(sim.display.widescreen);
        let ox = (w as i32 - 320) / 2;
        let oy = (h as i32 - 200) / 2;
        let (x, y) = (ox + 0x18, oy + 2 * 16 + 0x33);
        let bytes: Vec<u8> = name.bytes().collect();

        // Changed pixels are exactly the odd-count walk pixels.
        let mut count = vec![0u32; w * h];
        walk_text_ink(font, x, y, bytes.iter().map(|&b| b as usize), |px, py| {
            if px >= 0 && py >= 0 && (px as usize) < w && (py as usize) < h {
                count[py as usize * w + px as usize] += 1;
            }
        });
        let changed: Vec<bool> = (0..w * h).map(|i| px(&with, i) != px(&without, i)).collect();
        let odd: Vec<bool> = count.iter().map(|c| c % 2 == 1).collect();
        assert!(odd.iter().any(|&b| b));
        assert_eq!(changed, odd);

        // The HD pass, run before the helper on the pre-XOR EGA frame, matches the result.
        let base = sim.display.palette.rgba_table();
        for s in [2, 4] {
            let mut t = HdTarget::new(w, h, s);
            t.set_palettes(base, base);
            t.mirror_all(&without);
            let mut t2 = t.clone();
            t.text_xor(None, font, x, y, &bytes, 0x0f, &without);
            assert!(t.pixels() == naive_upscale(&with, w, h, s).as_slice());
            let img = HdPack::upscaled_ega(a, AssetRef::Font(0), s).unwrap();
            t2.text_xor(Some(&img), font, x, y, &bytes, 0x0f, &without);
            assert!(t2.pixels() == t.pixels());
        }
    }

    #[test]
    fn xor_text_parity_on_overlapping_glyphs() {
        // Synthetic font: glyph 'A' is a 3x2 block, glyph 1 has width -3 (moves back, draws nothing).
        let mut font = FontAsset { height: 2, locations: [0; 256], widths: [0; 256], raw_data: vec![0xE0, 0xE0] };
        font.widths[b'A' as usize] = 3;
        font.widths[1] = -3;
        let pal = PalettePreset::Ega.rgba_table();
        let (w, h) = (8usize, 5usize);
        let ega: Vec<u8> = (0..w * h).flat_map(|i| pal[i % 16]).collect();
        let mut t = HdTarget::new(w, h, 2);
        t.mirror_all(&ega);
        let before = t.pixels().to_vec();
        t.text_xor(None, &font, 1, 1, &[b'A', 1, b'A'], 0x0f, &ega);
        assert_eq!(t.pixels(), before.as_slice(), "XOR twice leaves the pixels");
        t.text_xor(None, &font, 1, 1, &[b'A', 1, b'A', 1, b'A'], 0x0f, &ega);
        let mut want = ega.clone();
        for py in 1..3 {
            for px in 1..4 {
                let i = py * w + px;
                want[i * 4..i * 4 + 4].copy_from_slice(&pal[(i % 16) ^ 15]);
            }
        }
        assert!(t.pixels() == naive_upscale(&want, w, h, 2).as_slice());
    }

    // ---- frames --------------------------------------------------------------------------

    #[test]
    fn render_frame_hd_empty_pack_is_nearest_upscale() {
        let a = assets();
        let mut ega = Vec::new();
        let mut hd = Vec::new();
        let mut check = |sim: &KeenSim| {
            for s in HD_MIN_SCALE..=HD_MAX_SCALE {
                let pack = HdPack::new(s);
                let opts = HdRenderOpts { highlight_fallbacks: false };
                let info = render_frame_hd(sim, a, &pack, &opts, &mut ega, &mut hd);
                assert_eq!((info.w, info.h), frame_dimensions(sim.display.widescreen));
                assert_eq!(info.scale, s);
                let intro = matches!(
                    sim.state.mode,
                    GameMode::TerminatorIntro { .. } | GameMode::StarWarsCrawl { .. }
                );
                assert_eq!(info.mirrored_all, intro);
                assert!(hd == naive_upscale(&ega, info.w, info.h, s), "scale {s}");
                let mut plain = Vec::new();
                render_frame(sim, a, &mut plain);
                assert!(plain == ega);
                // Highlighting tints the fallback art (everything, with an empty pack).
                if s == 4 && !intro {
                    let lit = HdRenderOpts { highlight_fallbacks: true };
                    let mut hd2 = Vec::new();
                    render_frame_hd(sim, a, &pack, &lit, &mut ega, &mut hd2);
                    assert!(hd2 != hd);
                }
                let split = compose_split(&ega, &hd, info.w, info.h, s, info.w / 2);
                assert!(split == hd);
            }
        };
        let mut sim = KeenSim::new(a);
        for _ in 0..30 {
            sim.step(a, InputState::default());
        }
        check(&sim);
        sim.warp_to_level(a, 0, Difficulty::Normal);
        sim.step(a, InputState::default());
        check(&sim);
        sim.warp_to_level(a, 1, Difficulty::Normal);
        sim.step(a, InputState::default());
        check(&sim);
        sim.display.widescreen = false;
        check(&sim);
        sim.open_high_scores(a);
        sim.step(a, InputState::default());
        check(&sim);
    }

    #[test]
    fn pack_bookkeeping() {
        let a = assets();
        let mut p = HdPack::new(9);
        assert_eq!(p.scale, HD_MAX_SCALE);
        p = HdPack::new(2);
        let img = HdPack::upscaled_ega(a, AssetRef::Tile16(5), 2).unwrap();
        assert!(img.opaque);
        p.put(AssetRef::Tile16(5), img);
        p.put(AssetRef::Sprite(3), HdPack::upscaled_ega(a, AssetRef::Sprite(3), 2).unwrap());
        assert_eq!(p.len(), 2);
        assert_eq!(p.decoded_bytes(), 32 * 32 * 4 + p.get(AssetRef::Sprite(3)).unwrap().rgba.len());
        assert_eq!(p.refs().collect::<Vec<_>>(), vec![AssetRef::Tile16(5), AssetRef::Sprite(3)]);
        assert!(p.remove(AssetRef::Tile16(5)));
        assert!(!p.remove(AssetRef::Tile16(5)));
        assert!(p.image_for(a, AssetRef::Sprite(3)).is_some());

        let d = HdPack::debug_tint(a, 3);
        assert!(d.refs().all(|r| matches!(
            r,
            AssetRef::Tile16(_) | AssetRef::Tile16M(_) | AssetRef::Tile8(_) | AssetRef::Tile8M(_) | AssetRef::Sprite(_)
        )));
        assert!(d.get(AssetRef::Tile16(0)).is_some() && d.get(AssetRef::Sprite(129)).is_some());
        let t = d.get(AssetRef::Tile16(1)).unwrap();
        assert_eq!(&t.rgba[..4], &[128, 128, 128, 255]);

        let mode: GfxMode = serde_json::from_str("\"split\"").unwrap();
        assert_eq!(mode, GfxMode::Split);
        assert_eq!(serde_json::to_string(&GfxMode::Hd).unwrap(), "\"hd\"");
    }
}
