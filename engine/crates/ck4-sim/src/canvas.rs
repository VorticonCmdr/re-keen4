//! Typed draws for the renderer: every call runs the unchanged EGA helper on the EGA frame and,
//! when an [`HdTarget`] is attached, repeats the same operation on the HD frame.
//!
//! With no HD target and no recorder a `Canvas` call is exactly the old helper call, so the EGA
//! frame cannot change. The one ordering exception is [`Canvas::text_xor`]: the HD pass runs
//! first because it reads the background index from the EGA frame before the helper XORs it.
//!
//! A [`Recorder`] can be attached instead of (or alongside) the HD target to find out which asset
//! draws cover a logical pixel (`pick_frame`) or which asset is top-most at every pixel.

use ck4_formats::egagraph::{START_PICM, START_PICS, START_SPRITES};
use ck4_formats::{FontAsset, IndexedBitmap, Keen4Assets, PalettePreset, TRANSPARENT};

use crate::hd::{
    font_image, hd_palette, str_codes, walk_glyph_ink, walk_glyphs, AssetRef, ColorXform, EgaAsset,
    HdPack, HdTarget, PickItem,
};
use crate::renderer::{
    blit_indexed, blit_indexed_clipped_y, blit_tile16, blit_tile8, draw_keen_bytes_xor,
    draw_keen_text, draw_rect, fade_palette, fill_solid,
};

/// Records asset draws while a frame renders (no cost when absent).
#[derive(Clone, Debug)]
pub enum Recorder {
    /// Every asset draw whose pixel at logical `(lx, ly)` is opaque, in draw order. A procedural
    /// fill, rectangle or mirror covering the point clears the list (nothing below shows).
    Pick { lx: i32, ly: i32, items: Vec<PickItem> },
    /// The asset that last wrote each logical pixel (`None`: procedural fill, rectangle, mirror).
    Top { w: usize, h: usize, top: Vec<Option<AssetRef>> },
}

impl Recorder {
    pub fn pick(lx: i32, ly: i32) -> Recorder {
        Recorder::Pick { lx, ly, items: Vec::new() }
    }

    pub fn top(w: usize, h: usize) -> Recorder {
        Recorder::Top { w, h, top: vec![None; w * h] }
    }

    fn replaced(pack: Option<&HdPack>, r: AssetRef, src: &EgaAsset) -> bool {
        pack.and_then(|p| p.get(r).and_then(|i| p.image_margin(r, src.w, src.h, i))).is_some()
    }

    #[allow(clippy::too_many_arguments)]
    fn asset(
        &mut self,
        pack: Option<&HdPack>,
        r: AssetRef,
        src: &EgaAsset,
        x: i32,
        y: i32,
        clip_y: Option<(i32, i32)>,
        fh: usize,
    ) {
        let (cy0, cy1) = match clip_y {
            Some((a, b)) => (a.max(0), b.min(fh as i32)),
            None => (0, fh as i32),
        };
        let opaque = |ax: i32, ay: i32| {
            let c = src.pixels[(ay as u32 * src.w + ax as u32) as usize];
            !src.masked || c != TRANSPARENT
        };
        match self {
            Recorder::Pick { lx, ly, items } => {
                let (ax, ay) = (*lx - x, *ly - y);
                if ax < 0 || ay < 0 || ax >= src.w as i32 || ay >= src.h as i32 {
                    return;
                }
                if *ly < cy0 || *ly >= cy1 || !opaque(ax, ay) {
                    return;
                }
                items.push(PickItem {
                    asset: r,
                    replaced: Self::replaced(pack, r, src),
                    local_x: ax,
                    local_y: ay,
                });
            }
            Recorder::Top { w, h, top } => {
                let x0 = x.max(0);
                let x1 = x.saturating_add(src.w as i32).min(*w as i32);
                let y0 = y.max(cy0).max(0);
                let y1 = y.saturating_add(src.h as i32).min(cy1).min(*h as i32);
                for ly in y0..y1 {
                    for lx in x0..x1 {
                        if opaque(lx - x, ly - y) {
                            top[ly as usize * *w + lx as usize] = Some(r);
                        }
                    }
                }
            }
        }
    }

    fn cover(&mut self, x: i32, y: i32, rw: i32, rh: i32) {
        match self {
            Recorder::Pick { lx, ly, items } => {
                if *lx >= x && *ly >= y && *lx < x.saturating_add(rw) && *ly < y.saturating_add(rh) {
                    items.clear();
                }
            }
            Recorder::Top { w, h, top } => {
                let x0 = x.max(0);
                let y0 = y.max(0);
                let x1 = x.saturating_add(rw).min(*w as i32);
                let y1 = y.saturating_add(rh).min(*h as i32);
                for ly in y0..y1 {
                    for lx in x0..x1 {
                        top[ly as usize * *w + lx as usize] = None;
                    }
                }
            }
        }
    }

    /// Text ink (and shadow ink) of font `n`. With `xor`, only pixels covered an odd number of
    /// times change, as in `draw_keen_bytes_xor`.
    #[allow(clippy::too_many_arguments)]
    fn text(
        &mut self,
        pack: Option<&HdPack>,
        n: Option<u8>,
        font: &FontAsset,
        x: i32,
        y: i32,
        codes: &[usize],
        shadow: bool,
        xor: bool,
    ) {
        let fh = font.height as i32;
        match self {
            Recorder::Pick { lx, ly, items } => {
                let Some(n) = n else { return };
                let (lx, ly) = (*lx, *ly);
                let replaced = pack.and_then(|p| font_image(p, n, font, p.scale)).is_some();
                walk_glyphs(font, x, codes.iter().copied(), |code, cx, gw| {
                    let mut hit = None;
                    walk_glyph_ink(font, code, cx, gw, y, |px, py| {
                        if (px, py) == (lx, ly) {
                            hit = Some((px, py));
                        } else if shadow && (px + 1, py + 1) == (lx, ly) && hit.is_none() {
                            hit = Some((px, py));
                        }
                    });
                    if let Some((px, py)) = hit {
                        items.push(PickItem {
                            asset: AssetRef::Font(n),
                            replaced,
                            local_x: (code % 16) as i32 * 16 + (px - cx),
                            local_y: (code / 16) as i32 * fh + (py - y),
                        });
                    }
                });
            }
            Recorder::Top { w, h, top } => {
                let (w, h) = (*w, *h);
                let owner = n.map(AssetRef::Font);
                let mut visits: Vec<usize> = Vec::new();
                walk_glyphs(font, x, codes.iter().copied(), |code, cx, gw| {
                    walk_glyph_ink(font, code, cx, gw, y, |px, py| {
                        for (dx, on) in [(1, shadow), (0, true)] {
                            let (qx, qy) = (px + dx, py + dx);
                            if on && qx >= 0 && qy >= 0 && (qx as usize) < w && (qy as usize) < h {
                                visits.push(qy as usize * w + qx as usize);
                            }
                        }
                    });
                });
                if xor {
                    visits.sort_unstable();
                    let mut i = 0;
                    while i < visits.len() {
                        let mut j = i + 1;
                        while j < visits.len() && visits[j] == visits[i] {
                            j += 1;
                        }
                        if (j - i) % 2 == 1 {
                            top[visits[i]] = owner;
                        }
                        i = j;
                    }
                } else {
                    for p in visits {
                        top[p] = owner;
                    }
                }
            }
        }
    }
}

/// The EGA frame plus an optional HD target, pack and recorder. See the module docs.
pub struct Canvas<'a> {
    pub out: &'a mut [u8],
    pub w: usize,
    pub h: usize,
    pub assets: &'a Keen4Assets,
    /// The table the EGA helpers draw with.
    pal: [[u8; 4]; 16],
    hd: Option<&'a mut HdTarget>,
    pack: Option<&'a HdPack>,
    rec: Option<&'a mut Recorder>,
    mirrored_all: bool,
}

#[inline]
fn bitmap_asset(b: &IndexedBitmap) -> EgaAsset<'_> {
    EgaAsset { w: b.width as u32, h: b.height as u32, pixels: &b.pixels, masked: true }
}

impl<'a> Canvas<'a> {
    /// A plain EGA canvas: every call is just the EGA helper.
    pub fn new(out: &'a mut [u8], w: usize, h: usize, assets: &'a Keen4Assets) -> Canvas<'a> {
        Canvas {
            out,
            w,
            h,
            assets,
            pal: PalettePreset::Ega.rgba_table(),
            hd: None,
            pack: None,
            rec: None,
            mirrored_all: false,
        }
    }

    /// Attaches an HD target (logical size must equal `w x h`) and the pack it draws from.
    pub fn with_hd(mut self, hd: &'a mut HdTarget, pack: Option<&'a HdPack>) -> Canvas<'a> {
        debug_assert_eq!((hd.width(), hd.height()), (self.w, self.h));
        self.hd = Some(hd);
        self.pack = pack;
        self
    }

    /// Attaches a pack without an HD target (only used to tell recorders what is replaced).
    pub fn with_pack(mut self, pack: Option<&'a HdPack>) -> Canvas<'a> {
        self.pack = pack;
        self
    }

    pub fn with_recorder(mut self, rec: &'a mut Recorder) -> Canvas<'a> {
        self.rec = Some(rec);
        self
    }

    pub fn has_hd(&self) -> bool {
        self.hd.is_some()
    }

    pub fn pack(&self) -> Option<&'a HdPack> {
        self.pack
    }

    /// `mirror_all` ran during this frame.
    pub fn mirrored_all(&self) -> bool {
        self.mirrored_all
    }

    /// The table the EGA helpers draw with.
    pub fn pal(&self) -> &[[u8; 4]; 16] {
        &self.pal
    }

    /// Sets the EGA table and, with an HD target, the HD table written for each index.
    pub fn set_palettes(&mut self, ega: [[u8; 4]; 16], hd: impl FnOnce() -> [[u8; 4]; 16]) {
        self.pal = ega;
        if let Some(t) = self.hd.as_deref_mut() {
            t.set_palettes(ega, hd());
        }
    }

    pub fn set_xform(&mut self, xform: impl FnOnce() -> ColorXform) {
        if let Some(t) = self.hd.as_deref_mut() {
            t.set_xform(xform());
        }
    }

    /// Normal frame tables: EGA draws through `fade_palette(preset, level)`, HD writes the
    /// pack-palette-aware [`hd_palette`] and transforms HD art for the fade.
    pub fn set_frame_palettes(&mut self, preset: PalettePreset, level: u8) {
        let pp = self.pack.and_then(|p| p.palette);
        self.set_palettes(fade_palette(preset, level), || hd_palette(preset, level, pp.as_ref()));
        self.set_xform(|| ColorXform::new(preset, level));
    }

    /// High-score tables: the EGA side draws with the unfaded base table (and is remapped
    /// afterwards, EGA only); the HD side looks indices up in the base table and writes the faded
    /// colour the remap would produce, so it needs no post-pass.
    pub fn set_high_score_palettes(&mut self, preset: PalettePreset, level: u8) {
        let base = preset.rgba_table();
        let pp = self.pack.and_then(|p| p.palette);
        self.set_palettes(base, || {
            let faded = hd_palette(preset, level, pp.as_ref());
            let mut t = [[0u8; 4]; 16];
            for (i, c) in base.iter().enumerate() {
                // The remap sends a base colour to the faded entry of its FIRST index.
                let first = base.iter().position(|b| b == c).unwrap_or(i);
                t[i] = faded[first];
            }
            t
        });
        self.set_xform(|| ColorXform::new(preset, level));
    }

    /// Font number for HD font images and pick (fonts 0 and 1 only).
    fn font_id(&self, font: &FontAsset) -> Option<u8> {
        self.assets
            .ega
            .fonts
            .iter()
            .take(2)
            .position(|f| std::ptr::eq(f, font))
            .map(|i| i as u8)
    }

    /// HD and recorder side of an asset draw; call after the EGA helper drew it.
    fn asset_done(&mut self, r: AssetRef, src: EgaAsset, x: i32, y: i32, clip_y: Option<(i32, i32)>) {
        if let Some(t) = self.hd.as_deref_mut() {
            t.blit_asset(self.pack, r, &src, x, y, clip_y, self.out);
        }
        if let Some(rec) = self.rec.as_deref_mut() {
            rec.asset(self.pack, r, &src, x, y, clip_y, self.h);
        }
    }

    fn covered(&mut self, x: i32, y: i32, rw: i32, rh: i32) {
        if let Some(rec) = self.rec.as_deref_mut() {
            rec.cover(x, y, rw, rh);
        }
    }

    // ---- assets ------------------------------------------------------------------------------

    /// Unmasked 16x16 background tile `id`.
    pub fn tile16(&mut self, id: usize, x: i32, y: i32) {
        let assets = self.assets;
        if let Some(t) = assets.ega.tile16.get(id) {
            blit_tile16(self.out, self.w, self.h, t, x, y, &self.pal, false);
            let src = EgaAsset { w: 16, h: 16, pixels: t, masked: false };
            self.asset_done(AssetRef::Tile16(id as u16), src, x, y, None);
        }
    }

    /// Masked 16x16 foreground tile `id`.
    pub fn tile16m(&mut self, id: usize, x: i32, y: i32) {
        let assets = self.assets;
        if let Some(t) = assets.ega.tile16m.get(id) {
            blit_tile16(self.out, self.w, self.h, t, x, y, &self.pal, true);
            let src = EgaAsset { w: 16, h: 16, pixels: t, masked: true };
            self.asset_done(AssetRef::Tile16M(id as u16), src, x, y, None);
        }
    }

    /// Unmasked 8x8 tile `id`.
    pub fn tile8(&mut self, id: usize, x: i32, y: i32) {
        let assets = self.assets;
        if let Some(t) = assets.ega.tile8.get(id) {
            blit_tile8(self.out, self.w, self.h, t, x, y, &self.pal, false);
            let src = EgaAsset { w: 8, h: 8, pixels: t, masked: false };
            self.asset_done(AssetRef::Tile8(id as u16), src, x, y, None);
        }
    }

    /// Masked 8x8 tile `id`.
    pub fn tile8m(&mut self, id: usize, x: i32, y: i32) {
        let assets = self.assets;
        if let Some(t) = assets.ega.tile8m.get(id) {
            blit_tile8(self.out, self.w, self.h, t, x, y, &self.pal, true);
            let src = EgaAsset { w: 8, h: 8, pixels: t, masked: true };
            self.asset_done(AssetRef::Tile8M(id as u16), src, x, y, None);
        }
    }

    /// Picture by EGAGRAPH chunk number (`pic_by_chunk`). Returns whether it exists.
    pub fn pic(&mut self, chunk: usize, x: i32, y: i32) -> bool {
        let assets = self.assets;
        let Some(b) = assets.ega.pic_by_chunk(chunk) else {
            return false;
        };
        blit_indexed(self.out, self.w, self.h, b, x, y, &self.pal);
        self.asset_done(AssetRef::Pic((chunk - START_PICS) as u16), bitmap_asset(b), x, y, None);
        true
    }

    /// Masked picture by chunk number (`picm_by_chunk`).
    pub fn picm(&mut self, chunk: usize, x: i32, y: i32) -> bool {
        let assets = self.assets;
        let Some(b) = assets.ega.picm_by_chunk(chunk) else {
            return false;
        };
        blit_indexed(self.out, self.w, self.h, b, x, y, &self.pal);
        self.asset_done(AssetRef::PicM((chunk - START_PICM) as u16), bitmap_asset(b), x, y, None);
        true
    }

    /// Masked picture by chunk number, drawn only on rows `clip_y0..clip_y1`.
    pub fn picm_clipped(&mut self, chunk: usize, x: i32, y: i32, clip_y0: i32, clip_y1: i32) -> bool {
        let assets = self.assets;
        let Some(b) = assets.ega.picm_by_chunk(chunk) else {
            return false;
        };
        blit_indexed_clipped_y(self.out, self.w, self.h, b, x, y, clip_y0, clip_y1, &self.pal);
        let r = AssetRef::PicM((chunk - START_PICM) as u16);
        self.asset_done(r, bitmap_asset(b), x, y, Some((clip_y0, clip_y1)));
        true
    }

    /// Sprite by chunk number (`sprite_by_chunk`), its bitmap's top-left at `(x, y)`.
    pub fn sprite(&mut self, chunk: usize, x: i32, y: i32) -> bool {
        let assets = self.assets;
        let Some(s) = assets.ega.sprite_by_chunk(chunk) else {
            return false;
        };
        blit_indexed(self.out, self.w, self.h, &s.bitmap, x, y, &self.pal);
        let r = AssetRef::Sprite((chunk - START_SPRITES) as u16);
        self.asset_done(r, bitmap_asset(&s.bitmap), x, y, None);
        true
    }

    // ---- text --------------------------------------------------------------------------------

    /// Text in palette colour `fg` with an optional 1-pixel shadow (`draw_keen_text`).
    #[allow(clippy::too_many_arguments)]
    pub fn text(&mut self, font: &FontAsset, x: i32, y: i32, text: &str, fg: usize, shadow: Option<usize>) {
        draw_keen_text(self.out, self.w, self.h, font, x, y, text, &self.pal, fg, shadow);
        if self.hd.is_none() && self.rec.is_none() {
            return;
        }
        let n = self.font_id(font);
        let pack = self.pack;
        if let Some(t) = self.hd.as_deref_mut() {
            let img = n.and_then(|n| pack.and_then(|p| font_image(p, n, font, t.scale())));
            t.text(img, font, x, y, text, fg, shadow);
        }
        if let Some(rec) = self.rec.as_deref_mut() {
            let codes: Vec<usize> = str_codes(text).collect();
            rec.text(pack, n, font, x, y, &codes, shadow.is_some(), false);
        }
    }

    /// Text centred in a box `box_w` wide (`draw_centered_text`).
    #[allow(clippy::too_many_arguments)]
    pub fn centered_text(&mut self, font: &FontAsset, x: i32, y: i32, box_w: i32, text: &str, fg: usize) {
        let (tw, _) = font.measure_str(text);
        self.text(font, x + ((box_w - tw as i32) / 2), y, text, fg, None);
    }

    /// Centred multi-line print (`US_CPrint`); returns the y below the last line.
    #[allow(clippy::too_many_arguments)]
    pub fn cprint(&mut self, font: &FontAsset, x: i32, y: i32, box_w: i32, text: &str, fg: usize) -> i32 {
        let mut py = y;
        let line_h = font.height as i32;
        if text.is_empty() {
            return py;
        }
        let trimmed = text.strip_suffix('\n').unwrap_or(text);
        for line in trimmed.split('\n') {
            if !line.is_empty() {
                self.centered_text(font, x, py, box_w, line, fg);
            }
            py += line_h;
        }
        py
    }

    /// XOR text (`draw_keen_bytes_xor`). The HD pass runs first: it reads the background index
    /// from the EGA frame before the helper overwrites it.
    pub fn text_xor(&mut self, font: &FontAsset, x: i32, y: i32, bytes: &[u8], xor_mask: usize) {
        if self.hd.is_some() || self.rec.is_some() {
            let n = self.font_id(font);
            let pack = self.pack;
            if let Some(t) = self.hd.as_deref_mut() {
                let img = n.and_then(|n| pack.and_then(|p| font_image(p, n, font, t.scale())));
                t.text_xor(img, font, x, y, bytes, xor_mask, self.out);
            }
            if let Some(rec) = self.rec.as_deref_mut() {
                let codes: Vec<usize> = bytes.iter().map(|&b| b as usize).collect();
                rec.text(pack, n, font, x, y, &codes, false, true);
            }
        }
        draw_keen_bytes_xor(self.out, self.w, self.h, font, x, y, bytes, &self.pal, xor_mask);
    }

    // ---- flat colour -------------------------------------------------------------------------

    /// Fills the whole frame with palette index `index`.
    pub fn fill(&mut self, index: usize) {
        fill_solid(self.out, self.pal[index & 0x0f]);
        if let Some(t) = self.hd.as_deref_mut() {
            t.fill(index);
        }
        self.covered(0, 0, self.w as i32, self.h as i32);
    }

    /// Fills a rectangle with palette index `index` (`draw_rect`).
    pub fn rect(&mut self, x: i32, y: i32, rw: i32, rh: i32, index: usize) {
        draw_rect(self.out, self.w, self.h, x, y, rw, rh, self.pal[index & 0x0f]);
        if let Some(t) = self.hd.as_deref_mut() {
            t.rect(x, y, rw, rh, index);
        }
        self.covered(x, y, rw, rh);
    }

    /// 1-pixel rectangle outline (`draw_rect_outline`: top, bottom, left, right).
    pub fn rect_outline(&mut self, x: i32, y: i32, rw: i32, rh: i32, index: usize) {
        self.rect(x, y, rw, 1, index);
        self.rect(x, y + rh - 1, rw, 1, index);
        self.rect(x, y, 1, rh, index);
        self.rect(x + rw - 1, y, 1, rh, index);
    }

    /// Fills a rectangle with a raw colour on both frames (debug overlays).
    pub fn rect_rgba(&mut self, x: i32, y: i32, rw: i32, rh: i32, rgba: [u8; 4]) {
        draw_rect(self.out, self.w, self.h, x, y, rw, rh, rgba);
        if let Some(t) = self.hd.as_deref_mut() {
            t.rect_rgba(x, y, rw, rh, rgba);
        }
        self.covered(x, y, rw, rh);
    }

    // ---- mirroring ---------------------------------------------------------------------------

    /// Copies the whole EGA frame to the HD frame (for code that writes EGA pixels directly).
    pub fn mirror_all(&mut self) {
        if let Some(t) = self.hd.as_deref_mut() {
            t.mirror_all(self.out);
        }
        self.mirrored_all = true;
        self.covered(0, 0, self.w as i32, self.h as i32);
    }

    /// HD only: shows the pack's image of picture `chunk` (top-left at logical `(x, y)`) at the
    /// given picture-local logical pixels, over whatever the HD frame holds there. Does nothing
    /// without an HD target or a pack image of the right size and scale. The EGA frame is untouched.
    pub fn reveal_pic(&mut self, chunk: usize, x: i32, y: i32, pixels: impl IntoIterator<Item = (usize, usize)>) {
        let Some(t) = self.hd.as_deref_mut() else { return };
        let Some(idx) = chunk.checked_sub(START_PICS) else { return };
        let r = AssetRef::Pic(idx as u16);
        let Some(img) = self.pack.filter(|p| p.scale == t.scale()).and_then(|p| p.image_for(self.assets, r)) else {
            return;
        };
        t.reveal_image_pixels(img, x, y, pixels);
    }

    /// Copies a rectangle of the EGA frame to the HD frame.
    pub fn mirror_rect(&mut self, x: i32, y: i32, rw: i32, rh: i32) {
        if let Some(t) = self.hd.as_deref_mut() {
            t.mirror_rect(self.out, x, y, rw, rh);
        }
        self.covered(x, y, rw, rh);
    }
}
