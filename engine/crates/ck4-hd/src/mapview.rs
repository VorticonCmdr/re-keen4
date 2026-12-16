//! Whole-map views of a pack: stitched map previews and seam ranking between neighbouring tiles.
//!
//! Both work from an `HdPack` (a loaded pack folder or the example generator's tiles) and the
//! game's maps: the background plane draws 16x16 tiles, the foreground plane masked 16x16 tiles
//! (tile 0 is empty).

use std::collections::BTreeMap;

use ck4_formats::palette::BASE_EGA_RGB;
use ck4_formats::{DecodedMap, Keen4Assets, PalettePreset, MASK_OR_FLAG, TRANSPARENT};
use ck4_sim::hd::{hd_palette, AssetRef, EgaAsset, HdImage, HdPack, HIGHLIGHT_TINT};

use crate::example::{dedither, ega_label, ColourTable, LabelImage};
use crate::{AssetClass, RgbaImage};

/// Fade level of the normal, fully faded-in palette.
const NORMAL_FADE: u8 = 3;

/// A rectangle of map tiles.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Region {
    pub x0: usize,
    pub y0: usize,
    pub w: usize,
    pub h: usize,
}

impl Region {
    /// The region from `(x0, y0)` with optional size, clipped to the map. Errors when the origin
    /// lies outside the map.
    pub fn clipped(
        map: &DecodedMap,
        x0: usize,
        y0: usize,
        w: Option<usize>,
        h: Option<usize>,
    ) -> Result<Region, String> {
        let (mw, mh) = (map.width as usize, map.height as usize);
        if x0 >= mw || y0 >= mh {
            return Err(format!("region origin ({x0}, {y0}) is outside the {mw}x{mh} map"));
        }
        let w = w.unwrap_or(mw - x0).min(mw - x0);
        let h = h.unwrap_or(mh - y0).min(mh - y0);
        Ok(Region { x0, y0, w, h })
    }
}

/// Options for [`stitch_map`].
#[derive(Clone, Copy, Debug, Default)]
pub struct StitchOptions {
    /// Draw a thin line on the top and left edge of every tile.
    pub grid: bool,
    /// Tint pixels drawn from EGA art (tiles the pack does not replace), as the game's
    /// "highlight fallbacks" option does.
    pub highlight_fallbacks: bool,
}

/// Counts from [`stitch_map`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct StitchStats {
    /// Map cells drawn from the pack (background and foreground counted separately).
    pub hd_cells: usize,
    /// Map cells drawn from the upscaled EGA art.
    pub fallback_cells: usize,
    /// Distinct tile ids drawn (both planes).
    pub distinct: usize,
}

/// Stitches a map region from `pack`'s tiles at the pack's scale: background tile16 under
/// foreground tile16m. Tiles the pack does not replace (or whose image has the wrong size) are
/// drawn as the nearest-upscaled EGA tile through the pack palette, like the game's fallback.
/// The result is opaque.
pub fn stitch_map(
    assets: &Keen4Assets,
    map: &DecodedMap,
    pack: &HdPack,
    region: Region,
    opts: StitchOptions,
) -> (RgbaImage, StitchStats) {
    let s = pack.scale;
    let cell = 16 * s;
    let mw = map.width as usize;
    let (lw, lh) = (region.w * 16, region.h * 16);
    let hw = lw * s;
    // Premultiplied, starts opaque black; tags per logical pixel (true = fallback art).
    let mut buf = vec![0u8; hw * lh * s * 4];
    for px in buf.chunks_exact_mut(4) {
        px[3] = 255;
    }
    let mut fallback = vec![false; lw * lh];
    let mut ega_idx = vec![0u8; lw * lh];
    let pal = hd_palette(PalettePreset::Ega, NORMAL_FADE, pack.palette.as_ref());
    let mut stats = StitchStats::default();
    let mut seen: BTreeMap<AssetRef, ()> = BTreeMap::new();

    for fg in [false, true] {
        let plane = if fg { &map.fg_plane } else { &map.bg_plane };
        for ty in 0..region.h {
            for tx in 0..region.w {
                let Some(&t) = plane.get((region.y0 + ty) * mw + region.x0 + tx) else {
                    continue;
                };
                if fg && t == 0 {
                    continue;
                }
                let r = if fg { AssetRef::Tile16M(t) } else { AssetRef::Tile16(t) };
                let Some(src) = EgaAsset::of(assets, r) else {
                    continue;
                };
                seen.insert(r, ());
                let img = pack.image_for(assets, r);
                if img.is_some() {
                    stats.hd_cells += 1;
                } else {
                    stats.fallback_cells += 1;
                }
                let (lx0, ly0) = (tx * 16, ty * 16);
                for py in 0..16 {
                    for px in 0..16 {
                        let c = src.pixels[py * 16 + px];
                        if src.masked && c == TRANSPARENT {
                            continue;
                        }
                        let li = (ly0 + py) * lw + lx0 + px;
                        let idx =
                            if src.masked && (c & MASK_OR_FLAG) != 0 { ega_idx[li] | (c & 0x0f) } else { c & 0x0f };
                        ega_idx[li] = idx;
                        fallback[li] = img.is_none();
                        if img.is_none() {
                            let colour = pal[idx as usize];
                            for hy in 0..s {
                                let d = (((ly0 + py) * s + hy) * hw + (lx0 + px) * s) * 4;
                                for k in 0..s {
                                    buf[d + k * 4..d + k * 4 + 4].copy_from_slice(&colour);
                                }
                            }
                        }
                    }
                }
                if let Some(img) = img {
                    blend_premultiplied(&mut buf, hw, img, tx * cell, ty * cell);
                }
            }
        }
    }
    stats.distinct = seen.len();

    if opts.highlight_fallbacks {
        let a = HIGHLIGHT_TINT[3] as u32;
        for (li, &f) in fallback.iter().enumerate() {
            if !f {
                continue;
            }
            let (lx, ly) = (li % lw, li / lw);
            for hy in ly * s..(ly + 1) * s {
                let d = (hy * hw + lx * s) * 4;
                for px in buf[d..d + s * 4].chunks_exact_mut(4) {
                    for k in 0..3 {
                        px[k] = ((HIGHLIGHT_TINT[k] as u32 * a + px[k] as u32 * (255 - a) + 127) / 255) as u8;
                    }
                }
            }
        }
    }
    if opts.grid {
        let h = lh * s;
        for y in 0..h {
            for x in 0..hw {
                if x % cell != 0 && y % cell != 0 {
                    continue;
                }
                let d = (y * hw + x) * 4;
                for k in 0..3 {
                    // Half-strength mid grey: visible on dark and light art.
                    buf[d + k] = ((buf[d + k] as u32 + 128) / 2) as u8;
                }
            }
        }
    }
    (RgbaImage { w: hw as u32, h: (lh * s) as u32, rgba: buf }, stats)
}

/// Premultiplied "over" of `img` into the premultiplied `buf` (row width `bw`) at `(x, y)`.
fn blend_premultiplied(buf: &mut [u8], bw: usize, img: &HdImage, x: usize, y: usize) {
    let iw = img.w as usize;
    for row in 0..img.h as usize {
        let src = &img.rgba[row * iw * 4..(row + 1) * iw * 4];
        let d = ((y + row) * bw + x) * 4;
        let dst = &mut buf[d..d + iw * 4];
        if img.opaque {
            dst.copy_from_slice(src);
            continue;
        }
        for (dp, sp) in dst.chunks_exact_mut(4).zip(src.chunks_exact(4)) {
            let ia = 255 - sp[3] as u32;
            for k in 0..4 {
                dp[k] = (sp[k] as u32 + (dp[k] as u32 * ia + 127) / 255).min(255) as u8;
            }
        }
    }
}

// ---------------------------------------------------------------------------------------------
// Seams
// ---------------------------------------------------------------------------------------------

/// How two tiles meet.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Side {
    /// `a` is left of `b`.
    LeftRight,
    /// `a` is above `b`.
    TopBottom,
}

/// One scored neighbour pair.
#[derive(Clone, Debug, PartialEq)]
pub struct Seam {
    pub class: AssetClass,
    pub side: Side,
    pub a: u16,
    pub b: u16,
    /// `score - ega_step`, the ranking key: how much more the edge stands out than the
    /// original art changes there (its own edges, such as an outline against the sky, are
    /// intended).
    pub excess: f64,
    /// `across - inside`: how much stronger the edge is than the art next to it.
    pub score: f64,
    /// The original tiles' colour step across the edge, see [`ega_edge_step`].
    pub ega_step: f64,
    /// Mean colour step across the shared edge.
    pub across: f64,
    /// Mean colour step one pixel inside each tile along that edge.
    pub inside: f64,
    /// How often the pair occurs in all maps.
    pub count: usize,
    /// First occurrence: map number and the tile position of `a`.
    pub map: usize,
    pub x: usize,
    pub y: usize,
}

#[inline]
fn px(img: &HdImage, x: usize, y: usize) -> [u8; 4] {
    let i = (y * img.w as usize + x) * 4;
    [img.rgba[i], img.rgba[i + 1], img.rgba[i + 2], img.rgba[i + 3]]
}

#[inline]
fn step(p: [u8; 4], q: [u8; 4]) -> f64 {
    let d = |k: usize| p[k] as f64 - q[k] as f64;
    (d(0) * d(0) + d(1) * d(1) + d(2) * d(2)).sqrt()
}

/// Scores the edge where `a` meets `b`; `None` unless both edge lines are fully opaque.
/// Returns `(across, inside)`.
pub fn seam_score(a: &HdImage, b: &HdImage, side: Side) -> Option<(f64, f64)> {
    let n = a.w as usize;
    if a.w != b.w || a.h != b.h || a.w != a.h || n < 2 {
        return None;
    }
    // (outer edge of a, one inside a, outer edge of b, one inside b) at position i along the edge.
    let sample = |i: usize| -> [[u8; 4]; 4] {
        match side {
            Side::LeftRight => [px(a, n - 1, i), px(a, n - 2, i), px(b, 0, i), px(b, 1, i)],
            Side::TopBottom => [px(a, i, n - 1), px(a, i, n - 2), px(b, i, 0), px(b, i, 1)],
        }
    };
    let (mut across, mut inside) = (0.0, 0.0);
    for i in 0..n {
        let [ae, ai, be, bi] = sample(i);
        if ae[3] != 255 || be[3] != 255 {
            return None;
        }
        across += step(ae, be);
        inside += (step(ae, ai) + step(be, bi)) / 2.0;
    }
    Some((across / n as f64, inside / n as f64))
}

/// The original art's colour step across the edge where tile `a` meets tile `b`, averaged
/// along the edge: the two EGA tiles are laid side by side, perfect two-colour dither is
/// replaced by its blend (the example generator's [`dedither`], so dithered areas do not count
/// as edges while outlines do) and the edge pixels are compared through `table`. Positions
/// where an edge pixel is transparent are skipped; 0 when all are or a tile is missing.
pub fn ega_edge_step(assets: &Keen4Assets, class: AssetClass, a: u16, b: u16, side: Side, table: &ColourTable) -> f64 {
    let r = |t: u16| {
        if class == AssetClass::Tile16 {
            AssetRef::Tile16(t)
        } else {
            AssetRef::Tile16M(t)
        }
    };
    let (Some(ea), Some(eb)) = (EgaAsset::of(assets, r(a)), EgaAsset::of(assets, r(b))) else {
        return 0.0;
    };
    let label = |e: &EgaAsset, x: usize, y: usize| {
        let p = e.pixels[y * 16 + x];
        if e.masked {
            ega_label(p)
        } else {
            p & 0x0f
        }
    };
    let (w, h) = if side == Side::LeftRight { (32, 16) } else { (16, 32) };
    let mut mosaic = LabelImage::new(w, h, 0);
    for y in 0..16 {
        for x in 0..16 {
            mosaic.set(x, y, label(&ea, x, y));
            match side {
                Side::LeftRight => mosaic.set(16 + x, y, label(&eb, x, y)),
                Side::TopBottom => mosaic.set(x, 16 + y, label(&eb, x, y)),
            }
        }
    }
    let de = dedither(&mosaic);
    let (mut sum, mut count) = (0.0, 0usize);
    for i in 0..16 {
        let (la, lb) = match side {
            Side::LeftRight => (de.get(15, i), de.get(16, i)),
            Side::TopBottom => (de.get(i, 15), de.get(i, 16)),
        };
        if table.alpha[la as usize] != 255 || table.alpha[lb as usize] != 255 {
            continue;
        }
        let rgba = |l: u8| {
            let [r, g, b] = table.srgb[l as usize];
            [r, g, b, 255]
        };
        sum += step(rgba(la), rgba(lb));
        count += 1;
    }
    if count == 0 {
        0.0
    } else {
        sum / count as f64
    }
}

/// Ranks every horizontally or vertically neighbouring tile pair in any map (background plane
/// for tile16, foreground plane for tile16m) where the pack replaces both tiles and both edges
/// are opaque, highest [`Seam::excess`] first (ties: class, side, ids).
pub fn rank_seams(assets: &Keen4Assets, pack: &HdPack) -> Vec<Seam> {
    type Key = (AssetClass, Side, u16, u16);
    let mut pairs: BTreeMap<Key, (usize, usize, usize, usize)> = BTreeMap::new();
    let maps = &assets.maps;
    for m in 0..maps.map_count() {
        let Ok(map) = maps.get_map(m) else { continue };
        let (w, h) = (map.width as usize, map.height as usize);
        for (class, plane) in [(AssetClass::Tile16, &map.bg_plane), (AssetClass::Tile16M, &map.fg_plane)] {
            if plane.len() < w * h {
                continue;
            }
            for y in 0..h {
                for x in 0..w {
                    let t = plane[y * w + x];
                    for (side, nx, ny) in [(Side::LeftRight, x + 1, y), (Side::TopBottom, x, y + 1)] {
                        if nx >= w || ny >= h {
                            continue;
                        }
                        let n = plane[ny * w + nx];
                        if class == AssetClass::Tile16M && (t == 0 || n == 0) {
                            continue;
                        }
                        pairs.entry((class, side, t, n)).or_insert((0, m, x, y)).0 += 1;
                    }
                }
            }
        }
    }
    let image = |class: AssetClass, t: u16| {
        let r = if class == AssetClass::Tile16 { AssetRef::Tile16(t) } else { AssetRef::Tile16M(t) };
        pack.image_for(assets, r)
    };
    let table = ColourTable::new(pack.palette.as_ref().unwrap_or(&BASE_EGA_RGB));
    let mut out = Vec::new();
    for (&(class, side, a, b), &(count, map, x, y)) in &pairs {
        let (Some(ia), Some(ib)) = (image(class, a), image(class, b)) else {
            continue;
        };
        let Some((across, inside)) = seam_score(ia, ib, side) else {
            continue;
        };
        let ega_step = ega_edge_step(assets, class, a, b, side, &table);
        let score = across - inside;
        out.push(Seam {
            class,
            side,
            a,
            b,
            excess: score - ega_step,
            score,
            ega_step,
            across,
            inside,
            count,
            map,
            x,
            y,
        });
    }
    out.sort_by(|p, q| q.excess.total_cmp(&p.excess));
    out
}
