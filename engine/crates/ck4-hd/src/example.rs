//! Example-pack generator: a smooth, deterministic, all-integer upscale of every
//! replaceable EGA asset.
//!
//! Pipeline per asset:
//! 1. Labels: EGA index 0..15, [`TRANSPARENT`], plus unordered pair labels.
//! 2. De-dither: the centre of a perfect 3x3 checker patch is a seed; the union of
//!    the 3x3 patches around seeds becomes the pair label (blend, or 50 % alpha when
//!    one side is transparent).
//! 3. Context: tiles see a ring of their most frequent neighbour over all maps,
//!    other classes see a phase-keeping reflection or transparency.
//! 4. Scale2x/Scale3x (the EPX family) in label space, chained to twice the target
//!    scale, with a guard at tile corners.
//! 5. Colour: labels to linear light through integer tables, then each 2x2 block is
//!    averaged into one output pixel.
//!
//! Colour and alpha mixing read only the asset's own pixels; the neighbour context
//! may only influence which label a pixel gets (steps 2 and 4).

use std::collections::BTreeMap;

use ck4_formats::{FontAsset, GameMaps, Keen4Assets, MASK_OR_FLAG, TRANSPARENT as EGA_TRANSPARENT};

use crate::{AssetClass, RgbaImage, TILE8M_COUNT, TILE8_COUNT};

/// Label of a transparent pixel.
pub const TRANSPARENT: u8 = 16;
/// Number of base labels (16 colours + transparent).
pub const NUM_BASE: usize = 17;
/// Total number of labels: base labels plus every unordered pair of distinct base labels.
pub const NUM_LABELS: usize = NUM_BASE + NUM_BASE * (NUM_BASE - 1) / 2;
/// Context ring around every asset, in source pixels. De-dithered labels are exact to
/// distance `RING - 2`; the scaler chain reads at most 1.75 source pixels further.
pub const RING: usize = 4;

/// The default "richer" palette written to `pack.json`.
pub const RICH_PALETTE: [[u8; 3]; 16] = [
    [0x00, 0x00, 0x00],
    [0x1b, 0x2a, 0x8c],
    [0x2f, 0x9a, 0x3a],
    [0x2a, 0xa7, 0xa4],
    [0xb3, 0x26, 0x2a],
    [0x8e, 0x3a, 0x9d],
    [0x9a, 0x5a, 0x2b],
    [0xae, 0xb3, 0xb8],
    [0x4a, 0x4e, 0x5a],
    [0x5a, 0x7d, 0xf0],
    [0x7f, 0xd9, 0x5a],
    [0x7f, 0xe3, 0xee],
    [0xf0, 0x68, 0x5a],
    [0xe7, 0x7f, 0xd6],
    [0xf6, 0xd9, 0x4a],
    [0xfb, 0xf8, 0xf0],
];

/// sRGB 8-bit value to linear light scaled to 0..=65535 (IEC 61966-2-1 transfer curve).
pub const SRGB_TO_LINEAR: [u16; 256] = [
    0, 20, 40, 60, 80, 99, 119, 139, 159, 179, 199, 219, 241, 264, 288, 313, 340, 367, 396, 427,
    458, 491, 526, 562, 599, 637, 677, 718, 761, 805, 851, 898, 947, 997, 1048, 1101, 1156, 1212,
    1270, 1330, 1391, 1453, 1517, 1583, 1651, 1720, 1790, 1863, 1937, 2013, 2090, 2170, 2250, 2333,
    2418, 2504, 2592, 2681, 2773, 2866, 2961, 3058, 3157, 3258, 3360, 3464, 3570, 3678, 3788, 3900,
    4014, 4129, 4247, 4366, 4488, 4611, 4736, 4864, 4993, 5124, 5257, 5392, 5530, 5669, 5810, 5953,
    6099, 6246, 6395, 6547, 6700, 6856, 7014, 7174, 7335, 7500, 7666, 7834, 8004, 8177, 8352, 8528,
    8708, 8889, 9072, 9258, 9445, 9635, 9828, 10022, 10219, 10417, 10619, 10822, 11028, 11235,
    11446, 11658, 11873, 12090, 12309, 12530, 12754, 12980, 13209, 13440, 13673, 13909, 14146,
    14387, 14629, 14874, 15122, 15371, 15623, 15878, 16135, 16394, 16656, 16920, 17187, 17456,
    17727, 18001, 18277, 18556, 18837, 19121, 19407, 19696, 19987, 20281, 20577, 20876, 21177,
    21481, 21787, 22096, 22407, 22721, 23038, 23357, 23678, 24002, 24329, 24658, 24990, 25325,
    25662, 26001, 26344, 26688, 27036, 27386, 27739, 28094, 28452, 28813, 29176, 29542, 29911,
    30282, 30656, 31033, 31412, 31794, 32179, 32567, 32957, 33350, 33745, 34143, 34544, 34948,
    35355, 35764, 36176, 36591, 37008, 37429, 37852, 38278, 38706, 39138, 39572, 40009, 40449,
    40891, 41337, 41785, 42236, 42690, 43147, 43606, 44069, 44534, 45002, 45473, 45947, 46423,
    46903, 47385, 47871, 48359, 48850, 49344, 49841, 50341, 50844, 51349, 51858, 52369, 52884,
    53401, 53921, 54445, 54971, 55500, 56032, 56567, 57105, 57646, 58190, 58737, 59287, 59840,
    60396, 60955, 61517, 62082, 62650, 63221, 63795, 64372, 64952, 65535
];

/// Linear light (0..=65535) to the nearest sRGB 8-bit value (binary search, ties to the lower value).
pub fn linear_to_srgb(v: u32) -> u8 {
    let v = v.min(65535) as u16;
    let idx = SRGB_TO_LINEAR.partition_point(|&t| t < v);
    if idx == 0 {
        return 0;
    }
    if idx >= 256 {
        return 255;
    }
    let lo = SRGB_TO_LINEAR[idx - 1];
    let hi = SRGB_TO_LINEAR[idx];
    if v - lo <= hi - v {
        (idx - 1) as u8
    } else {
        idx as u8
    }
}

const fn build_pair_table() -> [[u8; NUM_BASE]; NUM_BASE] {
    let mut t = [[0u8; NUM_BASE]; NUM_BASE];
    let mut next = NUM_BASE as u8;
    let mut a = 0;
    while a < NUM_BASE {
        let mut b = a + 1;
        while b < NUM_BASE {
            t[a][b] = next;
            t[b][a] = next;
            next += 1;
            b += 1;
        }
        a += 1;
    }
    t
}

const PAIR_TABLE: [[u8; NUM_BASE]; NUM_BASE] = build_pair_table();

/// The unordered pair label of two distinct base labels.
pub fn pair(a: u8, b: u8) -> u8 {
    debug_assert!(a != b && (a as usize) < NUM_BASE && (b as usize) < NUM_BASE);
    PAIR_TABLE[a as usize][b as usize]
}

/// The two base labels of a pair label, lower first.
pub fn pair_parts(label: u8) -> Option<(u8, u8)> {
    if (label as usize) < NUM_BASE || (label as usize) >= NUM_LABELS {
        return None;
    }
    for a in 0..NUM_BASE as u8 {
        for b in a + 1..NUM_BASE as u8 {
            if PAIR_TABLE[a as usize][b as usize] == label {
                return Some((a, b));
            }
        }
    }
    None
}

/// Base labels a label stands for (one for a base label, two for a pair).
pub fn label_parts(label: u8) -> Vec<u8> {
    match pair_parts(label) {
        Some((a, b)) => vec![a, b],
        None => vec![label],
    }
}

/// Maps a decoded EGA pixel to a base label. Masked pixels whose colour bits are set
/// (`MASK_OR_FLAG`, drawn by OR-ing into the background) are treated as opaque colour.
pub fn ega_label(p: u8) -> u8 {
    if p == EGA_TRANSPARENT {
        TRANSPARENT
    } else {
        // `MASK_OR_FLAG` pixels count as their colour.
        (p & !MASK_OR_FLAG) & 0x0f
    }
}

/// A grid of labels.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct LabelImage {
    pub w: usize,
    pub h: usize,
    pub px: Vec<u8>,
}

impl LabelImage {
    pub fn new(w: usize, h: usize, fill: u8) -> LabelImage {
        LabelImage { w, h, px: vec![fill; w * h] }
    }

    pub fn from_vec(w: usize, h: usize, px: Vec<u8>) -> LabelImage {
        assert_eq!(px.len(), w * h);
        LabelImage { w, h, px }
    }

    #[inline]
    pub fn get(&self, x: usize, y: usize) -> u8 {
        self.px[y * self.w + x]
    }

    #[inline]
    pub fn set(&mut self, x: usize, y: usize, v: u8) {
        self.px[y * self.w + x] = v;
    }

    /// Reads with coordinates clamped to the image.
    #[inline]
    fn at(&self, x: isize, y: isize) -> u8 {
        let x = x.clamp(0, self.w as isize - 1) as usize;
        let y = y.clamp(0, self.h as isize - 1) as usize;
        self.px[y * self.w + x]
    }

    pub fn crop(&self, x0: usize, y0: usize, w: usize, h: usize) -> LabelImage {
        let mut out = LabelImage::new(w, h, 0);
        for y in 0..h {
            let s = (y0 + y) * self.w + x0;
            out.px[y * w..(y + 1) * w].copy_from_slice(&self.px[s..s + w]);
        }
        out
    }
}

/// Phase-keeping reflection index: `pad(n + k) = src(n - 2 - k)`, `pad(-1 - k) = src(1 + k)`.
pub fn reflect_index(i: isize, n: usize) -> usize {
    let n = n as isize;
    if n <= 1 {
        return 0;
    }
    let mut i = i;
    loop {
        if i < 0 {
            i = -i;
        } else if i >= n {
            i = 2 * n - 2 - i;
        } else {
            return i as usize;
        }
    }
}

/// Pads `src` by `ring` pixels on every side using phase-keeping reflection.
pub fn pad_reflect(src: &LabelImage, ring: usize) -> LabelImage {
    let (w, h) = (src.w + 2 * ring, src.h + 2 * ring);
    let mut out = LabelImage::new(w, h, 0);
    for y in 0..h {
        let sy = reflect_index(y as isize - ring as isize, src.h);
        for x in 0..w {
            let sx = reflect_index(x as isize - ring as isize, src.w);
            out.set(x, y, src.get(sx, sy));
        }
    }
    out
}

/// Pads `src` by `ring` pixels of a constant label.
pub fn pad_const(src: &LabelImage, ring: usize, label: u8) -> LabelImage {
    let mut out = LabelImage::new(src.w + 2 * ring, src.h + 2 * ring, label);
    for y in 0..src.h {
        let d = (y + ring) * out.w + ring;
        out.px[d..d + src.w].copy_from_slice(&src.px[y * src.w..(y + 1) * src.w]);
    }
    out
}

/// Replaces perfect two-label dither with pair labels.
///
/// A seed is an opaque pixel of colour `a` whose four edge neighbours are all one
/// label `b != a` (an opaque colour or transparent) and whose four diagonal
/// neighbours are all `a`. Every pixel in the 3x3 patch around a seed becomes
/// `pair(a, b)`; where patches of different pairs overlap the lowest label wins.
pub fn dedither(src: &LabelImage) -> LabelImage {
    let mut region = vec![u8::MAX; src.px.len()];
    if src.w >= 3 && src.h >= 3 {
        for y in 1..src.h - 1 {
            for x in 1..src.w - 1 {
                let a = src.get(x, y);
                if a >= TRANSPARENT {
                    continue;
                }
                let b = src.get(x, y - 1);
                if b == a || b as usize >= NUM_BASE {
                    continue;
                }
                if src.get(x - 1, y) != b || src.get(x + 1, y) != b || src.get(x, y + 1) != b {
                    continue;
                }
                if src.get(x - 1, y - 1) != a
                    || src.get(x + 1, y - 1) != a
                    || src.get(x - 1, y + 1) != a
                    || src.get(x + 1, y + 1) != a
                {
                    continue;
                }
                let p = pair(a, b);
                for yy in y - 1..=y + 1 {
                    for xx in x - 1..=x + 1 {
                        let r = &mut region[yy * src.w + xx];
                        *r = (*r).min(p);
                    }
                }
            }
        }
    }
    let px = src
        .px
        .iter()
        .zip(&region)
        .map(|(&p, &r)| if r == u8::MAX { p } else { r })
        .collect();
    LabelImage { w: src.w, h: src.h, px }
}

/// The tile grid the corner guard is applied on: corners of every `tw x th` cell
/// whose origin is congruent to `(ox, oy)`.
#[derive(Clone, Copy, Debug)]
pub struct Grid {
    pub ox: usize,
    pub oy: usize,
    pub tw: usize,
    pub th: usize,
}

const GUARD_TL: u8 = 1;
const GUARD_TR: u8 = 2;
const GUARD_BL: u8 = 4;
const GUARD_BR: u8 = 8;

impl Grid {
    #[inline]
    fn corner_mask(&self, x: usize, y: usize) -> u8 {
        let lx = (x as isize - self.ox as isize).rem_euclid(self.tw as isize) as usize;
        let ly = (y as isize - self.oy as isize).rem_euclid(self.th as isize) as usize;
        let (l, r, t, b) = (lx == 0, lx + 1 == self.tw, ly == 0, ly + 1 == self.th);
        (if t && l { GUARD_TL } else { 0 })
            | (if t && r { GUARD_TR } else { 0 })
            | (if b && l { GUARD_BL } else { 0 })
            | (if b && r { GUARD_BR } else { 0 })
    }

    fn scaled(&self, f: usize) -> Grid {
        Grid { ox: self.ox * f, oy: self.oy * f, tw: self.tw * f, th: self.th * f }
    }
}

/// One Scale2x (EPX / AdvMAME2x) step in label space.
pub fn scale2x(src: &LabelImage, grid: &Grid) -> LabelImage {
    let mut out = LabelImage::new(src.w * 2, src.h * 2, 0);
    for y in 0..src.h {
        for x in 0..src.w {
            let (xi, yi) = (x as isize, y as isize);
            let e = src.get(x, y);
            let b = src.at(xi, yi - 1);
            let d = src.at(xi - 1, yi);
            let f = src.at(xi + 1, yi);
            let h = src.at(xi, yi + 1);
            let mut o = [e; 4];
            if b != h && d != f {
                let cm = grid.corner_mask(x, y);
                if d == b && cm & GUARD_TL == 0 {
                    o[0] = d;
                }
                if b == f && cm & GUARD_TR == 0 {
                    o[1] = f;
                }
                if d == h && cm & GUARD_BL == 0 {
                    o[2] = d;
                }
                if h == f && cm & GUARD_BR == 0 {
                    o[3] = f;
                }
            }
            let i = (2 * y) * out.w + 2 * x;
            out.px[i] = o[0];
            out.px[i + 1] = o[1];
            out.px[i + out.w] = o[2];
            out.px[i + out.w + 1] = o[3];
        }
    }
    out
}

/// One Scale3x (AdvMAME3x) step in label space.
pub fn scale3x(src: &LabelImage, grid: &Grid) -> LabelImage {
    let mut out = LabelImage::new(src.w * 3, src.h * 3, 0);
    for y in 0..src.h {
        for x in 0..src.w {
            let (xi, yi) = (x as isize, y as isize);
            let e = src.get(x, y);
            let mut o = [e; 9];
            let b = src.at(xi, yi - 1);
            let d = src.at(xi - 1, yi);
            let f = src.at(xi + 1, yi);
            let h = src.at(xi, yi + 1);
            if b != h && d != f {
                let a = src.at(xi - 1, yi - 1);
                let c = src.at(xi + 1, yi - 1);
                let g = src.at(xi - 1, yi + 1);
                let i = src.at(xi + 1, yi + 1);
                let cm = grid.corner_mask(x, y);
                let db = d == b && cm & GUARD_TL == 0;
                let bf = b == f && cm & GUARD_TR == 0;
                let dh = d == h && cm & GUARD_BL == 0;
                let hf = h == f && cm & GUARD_BR == 0;
                if db {
                    o[0] = d;
                }
                if (db && e != c) || (bf && e != a) {
                    o[1] = b;
                }
                if bf {
                    o[2] = f;
                }
                if (db && e != g) || (dh && e != a) {
                    o[3] = d;
                }
                if (bf && e != i) || (hf && e != c) {
                    o[5] = f;
                }
                if dh {
                    o[6] = d;
                }
                if (dh && e != i) || (hf && e != g) {
                    o[7] = h;
                }
                if hf {
                    o[8] = f;
                }
            }
            for sy in 0..3 {
                let row = (3 * y + sy) * out.w + 3 * x;
                out.px[row..row + 3].copy_from_slice(&o[sy * 3..sy * 3 + 3]);
            }
        }
    }
    out
}

/// The Scale2x/Scale3x chain reaching twice `scale`, or an error for unsupported scales.
pub fn scale_steps(scale: usize) -> Result<&'static [usize], String> {
    match scale {
        2 => Ok(&[2, 2]),
        3 => Ok(&[3, 2]),
        4 => Ok(&[2, 2, 2]),
        6 => Ok(&[3, 2, 2]),
        5 => Err("the example generator cannot make a 5x pack: Scale2x/Scale3x chains reach 2x, 3x, 4x and 6x \
                  (5x remains valid for hand-made packs); use --scale 4 or 6"
            .into()),
        _ => Err(format!("unsupported scale {scale}: the example generator supports 2, 3, 4 and 6")),
    }
}

/// Runs the scaler chain on a padded label image and crops the context ring away.
///
/// `labels` holds a `w x h` area surrounded by `ring` context pixels; the corner
/// guard uses cells of `period` starting at the area origin.
pub fn scale_labels(labels: &LabelImage, ring: usize, w: usize, h: usize, period: (usize, usize), steps: &[usize]) -> LabelImage {
    let mut grid = Grid { ox: ring, oy: ring, tw: period.0, th: period.1 };
    let mut cur = labels.clone();
    let mut factor = 1;
    for &s in steps {
        cur = if s == 3 { scale3x(&cur, &grid) } else { scale2x(&cur, &grid) };
        grid = grid.scaled(s);
        factor *= s;
    }
    cur.crop(ring * factor, ring * factor, w * factor, h * factor)
}

/// Label to colour tables: linear light (0..=65535) per channel and alpha (0, 128, 255).
#[derive(Clone)]
pub struct ColourTable {
    pub lin: [[u32; 3]; NUM_LABELS],
    pub alpha: [u32; NUM_LABELS],
    /// The sRGB value a base label stands for (pair labels: the converted mix).
    pub srgb: [[u8; 3]; NUM_LABELS],
}

impl ColourTable {
    pub fn new(palette: &[[u8; 3]; 16]) -> ColourTable {
        let mut base_lin = [[0u32; 3]; NUM_BASE];
        for (i, c) in palette.iter().enumerate() {
            for ch in 0..3 {
                base_lin[i][ch] = SRGB_TO_LINEAR[c[ch] as usize] as u32;
            }
        }
        let base_alpha = |l: usize| if l == TRANSPARENT as usize { 0u32 } else { 255 };
        let mut t = ColourTable { lin: [[0; 3]; NUM_LABELS], alpha: [0; NUM_LABELS], srgb: [[0; 3]; NUM_LABELS] };
        for l in 0..NUM_BASE {
            t.lin[l] = base_lin[l];
            t.alpha[l] = base_alpha(l);
        }
        for a in 0..NUM_BASE {
            for b in a + 1..NUM_BASE {
                let p = PAIR_TABLE[a][b] as usize;
                if b == TRANSPARENT as usize {
                    t.lin[p] = base_lin[a];
                    t.alpha[p] = 128;
                } else {
                    for ch in 0..3 {
                        t.lin[p][ch] = (base_lin[a][ch] + base_lin[b][ch]) / 2;
                    }
                    t.alpha[p] = 255;
                }
            }
        }
        for l in 0..NUM_LABELS {
            for ch in 0..3 {
                t.srgb[l][ch] = linear_to_srgb(t.lin[l][ch]);
            }
        }
        t
    }

    /// Averages every 2x2 block of labels into one straight-alpha RGBA pixel.
    pub fn downsample(&self, labels: &LabelImage) -> RgbaImage {
        let (w, h) = (labels.w / 2, labels.h / 2);
        let mut out = RgbaImage::new(w as u32, h as u32);
        for y in 0..h {
            for x in 0..w {
                let ls = [
                    labels.get(2 * x, 2 * y),
                    labels.get(2 * x + 1, 2 * y),
                    labels.get(2 * x, 2 * y + 1),
                    labels.get(2 * x + 1, 2 * y + 1),
                ];
                let o = (y * w + x) * 4;
                if ls.iter().all(|&l| l == ls[0]) {
                    let l = ls[0] as usize;
                    if self.alpha[l] == 0 {
                        continue;
                    }
                    out.rgba[o..o + 3].copy_from_slice(&self.srgb[l]);
                    out.rgba[o + 3] = self.alpha[l] as u8;
                    continue;
                }
                let mut sa = 0u32;
                let mut sc = [0u64; 3];
                for &l in &ls {
                    let a = self.alpha[l as usize];
                    sa += a;
                    for ch in 0..3 {
                        sc[ch] += self.lin[l as usize][ch] as u64 * a as u64;
                    }
                }
                if sa == 0 {
                    continue;
                }
                for ch in 0..3 {
                    let v = (sc[ch] + sa as u64 / 2) / sa as u64;
                    out.rgba[o + ch] = linear_to_srgb(v as u32);
                }
                out.rgba[o + 3] = ((sa + 2) / 4) as u8;
            }
        }
        out
    }
}

/// Generator options.
#[derive(Clone, Debug)]
pub struct GenerateOptions {
    /// Replace perfect two-colour dither with blends (default on).
    pub dedither: bool,
    /// Overrides [`RICH_PALETTE`].
    pub palette: Option<[[u8; 3]; 16]>,
    /// Restrict generation to these classes (all when `None`).
    pub classes: Option<Vec<AssetClass>>,
}

impl Default for GenerateOptions {
    fn default() -> Self {
        GenerateOptions { dedither: true, palette: None, classes: None }
    }
}

/// A generated pack: straight-alpha images of exactly EGA size times `scale`.
#[derive(Clone)]
pub struct ExamplePack {
    pub scale: usize,
    pub palette: [[u8; 3]; 16],
    pub images: BTreeMap<(AssetClass, u16), RgbaImage>,
}

/// Directions of the eight tile neighbours: N, NE, E, SE, S, SW, W, NW.
pub const DIRS: [(isize, isize); 8] = [(0, -1), (1, -1), (1, 0), (1, 1), (0, 1), (-1, 1), (-1, 0), (-1, -1)];

/// For every tile id and each of the eight directions, the most frequent neighbour over
/// all maps (`None`: never seen there). Background tiles use the background plane,
/// foreground tiles the foreground plane.
#[derive(Clone, Debug)]
pub struct TileContext {
    pub bg: Vec<[Option<u16>; 8]>,
    pub fg: Vec<[Option<u16>; 8]>,
}

impl TileContext {
    pub fn from_maps(maps: &GameMaps, bg_count: usize, fg_count: usize) -> TileContext {
        let mut bg_counts: BTreeMap<(u16, u8, u16), u32> = BTreeMap::new();
        let mut fg_counts: BTreeMap<(u16, u8, u16), u32> = BTreeMap::new();
        for m in 0..maps.map_count() {
            let Ok(map) = maps.get_map(m) else { continue };
            let (w, h) = (map.width as isize, map.height as isize);
            for (plane, counts) in [(&map.bg_plane, &mut bg_counts), (&map.fg_plane, &mut fg_counts)] {
                if plane.len() < (w * h) as usize {
                    continue;
                }
                for y in 0..h {
                    for x in 0..w {
                        let t = plane[(y * w + x) as usize];
                        for (d, &(dx, dy)) in DIRS.iter().enumerate() {
                            let (nx, ny) = (x + dx, y + dy);
                            if nx < 0 || ny < 0 || nx >= w || ny >= h {
                                continue;
                            }
                            let n = plane[(ny * w + nx) as usize];
                            *counts.entry((t, d as u8, n)).or_insert(0) += 1;
                        }
                    }
                }
            }
        }
        let tile_info = &maps.tile_info;
        TileContext {
            bg: Self::resolve(&bg_counts, bg_count, &tile_info.bg_anim),
            fg: Self::resolve(&fg_counts, fg_count, &tile_info.fg_anim),
        }
    }

    fn resolve(counts: &BTreeMap<(u16, u8, u16), u32>, count: usize, anim: &[i8]) -> Vec<[Option<u16>; 8]> {
        let mut best: Vec<[Option<(u16, u32)>; 8]> = vec![[None; 8]; count];
        let mut placed = vec![false; count];
        // Ascending iteration plus a strict comparison makes ties go to the lowest id.
        for (&(t, d, n), &c) in counts {
            let Some(slot) = best.get_mut(t as usize) else { continue };
            placed[t as usize] = true;
            let s = &mut slot[d as usize];
            if s.is_none_or(|(_, bc)| c > bc) {
                *s = Some((n, c));
            }
        }
        let mut out: Vec<[Option<u16>; 8]> = best.iter().map(|b| b.map(|o| o.map(|(n, _)| n))).collect();
        // Animation frames that never appear in a map inherit the statistics of the
        // placed frame whose chain reaches them (lowest placed id first).
        let mut inherited = vec![false; count];
        for p in 0..count {
            if !placed[p] {
                continue;
            }
            let mut t = p;
            for _ in 0..count {
                let step = anim.get(t).copied().unwrap_or(0);
                if step == 0 {
                    break;
                }
                let next = t as isize + step as isize;
                if next < 0 || next as usize >= count || next as usize == p {
                    break;
                }
                let next = next as usize;
                if !placed[next] && !inherited[next] {
                    out[next] = out[p];
                    inherited[next] = true;
                }
                t = next;
            }
        }
        out
    }
}

/// One asset prepared for the pipeline: raw labels with a context ring.
#[derive(Clone, Debug)]
pub struct Source {
    pub w: usize,
    pub h: usize,
    pub ring: usize,
    /// Raw labels, `(w + 2 ring) x (h + 2 ring)`.
    pub raw: LabelImage,
    pub dedither: bool,
}

/// The generator for one scale and option set.
pub struct Generator<'a> {
    pub assets: &'a Keen4Assets,
    pub scale: usize,
    pub steps: &'static [usize],
    pub opts: GenerateOptions,
    pub palette: [[u8; 3]; 16],
    pub table: ColourTable,
    pub font_table: ColourTable,
    pub context: TileContext,
}

impl<'a> Generator<'a> {
    pub fn new(assets: &'a Keen4Assets, scale: usize, opts: GenerateOptions) -> Result<Generator<'a>, String> {
        let steps = scale_steps(scale)?;
        let palette = opts.palette.unwrap_or(RICH_PALETTE);
        let table = ColourTable::new(&palette);
        let font_table = ColourTable::new(&[[255, 255, 255]; 16]);
        let context = TileContext::from_maps(&assets.maps, assets.ega.tile16.len(), assets.ega.tile16m.len());
        Ok(Generator { assets, scale, steps, opts, palette, table, font_table, context })
    }

    /// Class indices that hold an asset.
    pub fn ids(&self, class: AssetClass) -> Vec<u16> {
        let ega = &self.assets.ega;
        let ids: Vec<usize> = match class {
            AssetClass::Tile16 => (0..ega.tile16.len()).filter(|&i| ega.tile16[i].iter().any(|&p| p != 0)).collect(),
            AssetClass::Tile16M => {
                (0..ega.tile16m.len()).filter(|&i| ega.tile16m[i].iter().any(|&p| p != EGA_TRANSPARENT)).collect()
            }
            AssetClass::Tile8 => (0..TILE8_COUNT.min(ega.tile8.len())).collect(),
            AssetClass::Tile8M => (0..TILE8M_COUNT.min(ega.tile8m.len())).collect(),
            AssetClass::Pic => (0..ega.pics.len()).filter(|&i| !(98..=102).contains(&i) && ega.pics[i].is_some()).collect(),
            AssetClass::PicM => (0..ega.picms.len()).filter(|&i| ega.picms[i].is_some()).collect(),
            AssetClass::Sprite => (0..ega.sprites.len()).filter(|&i| ega.sprites[i].is_some()).collect(),
            AssetClass::Font => (0..ega.fonts.len().min(2)).collect(),
        };
        ids.into_iter().map(|i| i as u16).collect()
    }

    /// EGA size of an asset in logical pixels.
    pub fn ega_size(&self, class: AssetClass, idx: u16) -> Option<(usize, usize)> {
        let ega = &self.assets.ega;
        let i = idx as usize;
        match class {
            AssetClass::Tile16 | AssetClass::Tile16M => Some((16, 16)),
            AssetClass::Tile8 | AssetClass::Tile8M => Some((8, 8)),
            AssetClass::Pic => ega.pics.get(i)?.as_ref().map(|b| (b.width as usize, b.height as usize)),
            AssetClass::PicM => ega.picms.get(i)?.as_ref().map(|b| (b.width as usize, b.height as usize)),
            AssetClass::Sprite => ega.sprites.get(i)?.as_ref().map(|s| (s.bitmap.width as usize, s.bitmap.height as usize)),
            AssetClass::Font => ega.fonts.get(i).map(|f| (256, 16 * f.height as usize)),
        }
    }

    /// The prepared source of a non-font asset.
    pub fn source(&self, class: AssetClass, idx: u16) -> Option<Source> {
        let ega = &self.assets.ega;
        let i = idx as usize;
        let to_labels = |w: usize, h: usize, px: &[u8]| LabelImage::from_vec(w, h, px.iter().map(|&p| ega_label(p)).collect());
        let (img, padded) = match class {
            AssetClass::Tile16 => {
                let t = ega.tile16.get(i)?;
                let img = to_labels(16, 16, t);
                let padded = self.tile_mosaic(&img, &ega.tile16, &self.context.bg[i]);
                (img, padded)
            }
            AssetClass::Tile16M => {
                let t = ega.tile16m.get(i)?;
                let img = to_labels(16, 16, t);
                let padded = self.tile_mosaic(&img, &ega.tile16m, &self.context.fg[i]);
                (img, padded)
            }
            AssetClass::Tile8 => {
                let img = to_labels(8, 8, ega.tile8.get(i)?);
                let p = pad_reflect(&img, RING);
                (img, p)
            }
            AssetClass::Tile8M => {
                let img = to_labels(8, 8, ega.tile8m.get(i)?);
                let p = pad_reflect(&img, RING);
                (img, p)
            }
            AssetClass::Pic => {
                let b = ega.pics.get(i)?.as_ref()?;
                let img = to_labels(b.width as usize, b.height as usize, &b.pixels);
                let p = pad_reflect(&img, RING);
                (img, p)
            }
            AssetClass::PicM => {
                let b = ega.picms.get(i)?.as_ref()?;
                let img = to_labels(b.width as usize, b.height as usize, &b.pixels);
                let p = pad_const(&img, RING, TRANSPARENT);
                (img, p)
            }
            AssetClass::Sprite => {
                let b = &ega.sprites.get(i)?.as_ref()?.bitmap;
                let img = to_labels(b.width as usize, b.height as usize, &b.pixels);
                let p = pad_const(&img, RING, TRANSPARENT);
                (img, p)
            }
            AssetClass::Font => return None,
        };
        Some(Source { w: img.w, h: img.h, ring: RING, raw: padded, dedither: self.opts.dedither })
    }

    /// A 16x16 tile surrounded by `RING` pixels of its most frequent neighbours;
    /// directions without statistics use phase-keeping reflection of the tile.
    pub fn tile_mosaic(&self, img: &LabelImage, tiles: &[[u8; 256]], ctx: &[Option<u16>; 8]) -> LabelImage {
        let mut out = pad_reflect(img, RING);
        let r = RING as isize;
        for (d, &(dx, dy)) in DIRS.iter().enumerate() {
            let Some(n) = ctx[d] else { continue };
            let Some(nt) = tiles.get(n as usize) else { continue };
            let xs = match dx {
                -1 => -r..0,
                0 => 0..16,
                _ => 16..16 + r,
            };
            let ys = match dy {
                -1 => -r..0,
                0 => 0..16,
                _ => 16..16 + r,
            };
            for y in ys.clone() {
                for x in xs.clone() {
                    let (sx, sy) = (x - dx * 16, y - dy * 16);
                    let p = nt[(sy * 16 + sx) as usize];
                    out.set((x + r) as usize, (y + r) as usize, ega_label(p));
                }
            }
        }
        out
    }

    /// Labels after de-dithering (when enabled), still with the context ring.
    pub fn labels(&self, src: &Source) -> LabelImage {
        if src.dedither {
            dedither(&src.raw)
        } else {
            src.raw.clone()
        }
    }

    /// Runs the full pipeline on a prepared source.
    pub fn render_source(&self, src: &Source) -> RgbaImage {
        let labels = self.labels(src);
        self.render_labels(&labels, src.ring, src.w, src.h, (src.w, src.h), &self.table)
    }

    /// Scales already de-dithered padded labels and converts them to colour.
    pub fn render_labels(
        &self,
        labels: &LabelImage,
        ring: usize,
        w: usize,
        h: usize,
        period: (usize, usize),
        table: &ColourTable,
    ) -> RgbaImage {
        let scaled = scale_labels(labels, ring, w, h, period, self.steps);
        table.downsample(&scaled)
    }

    /// Generates one asset, or `None` if it does not exist.
    pub fn render_asset(&self, class: AssetClass, idx: u16) -> Option<RgbaImage> {
        if class == AssetClass::Font {
            let font = self.assets.ega.fonts.get(idx as usize)?;
            return Some(self.render_font(font));
        }
        let src = self.source(class, idx)?;
        Some(self.render_source(&src))
    }

    /// One glyph cell (16 x font height) as labels: ink = 15, background transparent.
    pub fn glyph_cell(font: &FontAsset, code: usize) -> LabelImage {
        let fh = font.height as usize;
        let mut cell = LabelImage::new(16, fh, TRANSPARENT);
        let gw = (font.widths[code].max(0) as usize).min(16);
        let full_w = font.widths[code].max(0) as usize;
        if gw == 0 {
            return cell;
        }
        let rb = full_w.div_ceil(8);
        let loc = font.locations[code] as usize;
        for row in 0..fh {
            for x in 0..gw {
                let b = font.raw_data.get(loc + row * rb + x / 8).copied().unwrap_or(0);
                if b & (0x80 >> (x % 8)) != 0 {
                    cell.set(x, row, 15);
                }
            }
        }
        cell
    }

    /// The font sheet: 16x16 cells of 16 x font height, glyph code = row * 16 + col.
    pub fn render_font(&self, font: &FontAsset) -> RgbaImage {
        let fh = font.height as usize;
        let s = self.scale;
        let mut out = RgbaImage::new((256 * s) as u32, (16 * fh * s) as u32);
        for code in 0..256 {
            let cell = Self::glyph_cell(font, code);
            if cell.px.iter().all(|&l| l == TRANSPARENT) {
                continue;
            }
            let padded = pad_const(&cell, RING, TRANSPARENT);
            let img = self.render_labels(&padded, RING, 16, fh, (16, fh), &self.font_table);
            out.blit(&img, ((code % 16) * 16 * s) as u32, ((code / 16) * fh * s) as u32);
        }
        out
    }
}

/// Generates the example pack. Work is spread over the available cores; the result
/// does not depend on the thread count.
pub fn generate(assets: &Keen4Assets, scale: usize, opts: &GenerateOptions) -> Result<ExamplePack, String> {
    let generator = Generator::new(assets, scale, opts.clone())?;
    let classes: Vec<AssetClass> = opts.classes.clone().unwrap_or_else(|| AssetClass::ALL.to_vec());
    let mut jobs: Vec<(AssetClass, u16)> = Vec::new();
    for &c in &classes {
        for id in generator.ids(c) {
            jobs.push((c, id));
        }
    }
    let threads = std::thread::available_parallelism().map(|n| n.get()).unwrap_or(1).clamp(1, 32);
    let next = std::sync::atomic::AtomicUsize::new(0);
    let results: Vec<Vec<(usize, RgbaImage)>> = std::thread::scope(|scope| {
        let handles: Vec<_> = (0..threads)
            .map(|_| {
                scope.spawn(|| {
                    let mut local = Vec::new();
                    loop {
                        let j = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                        let Some(&(c, id)) = jobs.get(j) else { break };
                        if let Some(img) = generator.render_asset(c, id) {
                            local.push((j, img));
                        }
                    }
                    local
                })
            })
            .collect();
        handles.into_iter().map(|h| h.join().expect("generator thread panicked")).collect()
    });
    let mut images = BTreeMap::new();
    for (j, img) in results.into_iter().flatten() {
        images.insert(jobs[j], img);
    }
    Ok(ExamplePack { scale, palette: generator.palette, images })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn grid(rows: &[&str]) -> LabelImage {
        let h = rows.len();
        let w = rows[0].len();
        let px = rows
            .iter()
            .flat_map(|r| {
                r.bytes().map(|c| match c {
                    b'.' => TRANSPARENT,
                    b'0'..=b'9' => c - b'0',
                    b'a'..=b'f' => c - b'a' + 10,
                    _ => panic!("bad fixture char"),
                })
            })
            .collect();
        LabelImage::from_vec(w, h, px)
    }

    #[test]
    fn pair_labels_round_trip() {
        let mut seen = std::collections::BTreeSet::new();
        for a in 0..NUM_BASE as u8 {
            for b in 0..NUM_BASE as u8 {
                if a == b {
                    continue;
                }
                let p = pair(a, b);
                assert_eq!(p, pair(b, a));
                assert_eq!(pair_parts(p), Some((a.min(b), a.max(b))));
                seen.insert(p);
            }
        }
        assert_eq!(seen.len(), NUM_LABELS - NUM_BASE);
        assert_eq!(*seen.iter().max().unwrap() as usize, NUM_LABELS - 1);
    }

    #[test]
    fn srgb_round_trip_is_exact() {
        for v in 0..=255u8 {
            assert_eq!(linear_to_srgb(SRGB_TO_LINEAR[v as usize] as u32), v);
        }
        assert!(SRGB_TO_LINEAR.windows(2).all(|w| w[0] < w[1]));
    }

    #[test]
    fn dedither_leaves_lines_and_stripes_alone() {
        let fixtures: [&[&str]; 4] = [
            // single pixel
            &["11111", "11111", "11411", "11111", "11111"],
            // diagonal line
            &["41111", "14111", "11411", "11141", "11114"],
            // two parallel diagonals, three apart (two apart is locally a perfect checker)
            &["4114111", "1411411", "1141141", "1114114", "1111411"],
            // vertical stripes
            &["14141", "14141", "14141", "14141", "14141"],
        ];
        for f in fixtures {
            let g = grid(f);
            assert_eq!(dedither(&g), g, "fixture {f:?} must be untouched");
        }
    }

    #[test]
    fn dedither_relabels_checker_and_transparent_checker() {
        let g = grid(&["14141", "41414", "14141", "41414", "14141"]);
        let d = dedither(&g);
        assert!(d.px.iter().all(|&l| l == pair(1, 4)), "{d:?}");

        let g = grid(&["2.2", ".2.", "2.2"]);
        let d = dedither(&g);
        assert!(d.px.iter().all(|&l| l == pair(2, TRANSPARENT)));

        // A single 3x3 checker patch in a flat field: only the patch is relabelled.
        let g = grid(&["11111", "11411", "14141", "11411", "11111"]);
        let d = dedither(&g);
        for y in 0..5 {
            for x in 0..5 {
                let inside = (1..=3).contains(&x) && (1..=3).contains(&y);
                let want = if inside { pair(1, 4) } else { 1 };
                assert_eq!(d.get(x, y), want, "({x},{y})");
            }
        }
    }

    #[test]
    fn reflection_keeps_checker_phase() {
        let g = grid(&["1414", "4141", "1414", "4141"]);
        let p = pad_reflect(&g, 3);
        for y in 0..p.h {
            for x in 0..p.w - 1 {
                assert_ne!(p.get(x, y), p.get(x + 1, y), "({x},{y})");
            }
        }
        for y in 0..p.h - 1 {
            for x in 0..p.w {
                assert_ne!(p.get(x, y), p.get(x, y + 1), "({x},{y})");
            }
        }
        // Every checker cell of the padded image stays a perfect checker.
        let d = dedither(&p);
        assert!(d.px.iter().all(|&l| l == pair(1, 4)));
    }

    #[test]
    fn scalers_keep_flat_fields_and_double_size() {
        let g = LabelImage::new(5, 4, 7);
        let grid = Grid { ox: 0, oy: 0, tw: 5, th: 4 };
        let s2 = scale2x(&g, &grid);
        assert_eq!((s2.w, s2.h), (10, 8));
        assert!(s2.px.iter().all(|&l| l == 7));
        let s3 = scale3x(&g, &grid);
        assert_eq!((s3.w, s3.h), (15, 12));
        assert!(s3.px.iter().all(|&l| l == 7));
    }

    #[test]
    fn scale2x_rounds_a_diagonal_step() {
        // E has B == D == 1 above/left and differing H/F: top-left sub-pixel takes 1.
        let g = grid(&["111", "122", "122"]);
        let grid_all = Grid { ox: 0, oy: 0, tw: 64, th: 64 };
        let s = scale2x(&g, &grid_all);
        assert_eq!(s.get(2, 2), 1);
        assert_eq!(s.get(3, 3), 2);
        // With the centre pixel as a tile corner (both compared neighbours outside) the rule is skipped.
        let guard = Grid { ox: 1, oy: 1, tw: 2, th: 2 };
        let s = scale2x(&g, &guard);
        assert_eq!(s.get(2, 2), 2);
    }

    #[test]
    fn scale_five_is_refused_with_a_message() {
        let e = scale_steps(5).unwrap_err();
        assert!(e.contains("5x"), "{e}");
        assert!(scale_steps(7).is_err());
        assert_eq!(scale_steps(4).unwrap(), &[2, 2, 2]);
        assert_eq!(scale_steps(6).unwrap(), &[3, 2, 2]);
    }

    #[test]
    fn downsample_averages_in_linear_light() {
        let t = ColourTable::new(&RICH_PALETTE);
        let l = LabelImage::from_vec(2, 2, vec![0, 15, 0, 15]);
        let img = t.downsample(&l);
        let mid = linear_to_srgb((SRGB_TO_LINEAR[0xfb] as u32) / 2);
        assert_eq!(img.pixel(0, 0)[0], mid);
        assert_eq!(img.pixel(0, 0)[3], 255);
        let l = LabelImage::from_vec(2, 2, vec![4, TRANSPARENT, TRANSPARENT, TRANSPARENT]);
        let img = t.downsample(&l);
        assert_eq!(img.pixel(0, 0), [0xb3, 0x26, 0x2a, 64]);
    }
}
