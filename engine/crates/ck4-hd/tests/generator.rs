//! Real-data tests of the example generator (needs the game files in `<repo>/game`).

use std::path::Path;
use std::sync::OnceLock;

use ck4_formats::Keen4Assets;
use ck4_hd::example::{
    dedither, ega_label, generate, pad_reflect, ColourTable, ExamplePack, GenerateOptions, Generator, LabelImage,
    Source, DIRS, RING, TRANSPARENT,
};
use ck4_hd::{AssetClass, RgbaImage};

fn assets() -> &'static Keen4Assets {
    static A: OnceLock<Keen4Assets> = OnceLock::new();
    A.get_or_init(|| {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../game");
        ck4_hd::load_game_dir(&dir).expect("game files")
    })
}

fn pack4() -> &'static ExamplePack {
    static P: OnceLock<ExamplePack> = OnceLock::new();
    P.get_or_init(|| generate(assets(), 4, &GenerateOptions::default()).unwrap())
}

fn gen4() -> Generator<'static> {
    Generator::new(assets(), 4, GenerateOptions::default()).unwrap()
}

/// Output block of source pixel `(x, y)`.
fn block(img: &RgbaImage, x: usize, y: usize, s: usize) -> Vec<[u8; 4]> {
    let mut v = Vec::with_capacity(s * s);
    for dy in 0..s {
        for dx in 0..s {
            v.push(img.pixel((x * s + dx) as u32, (y * s + dy) as u32));
        }
    }
    v
}

/// Labels of the 3x3 around source pixel `(x, y)` of a padded label image.
fn nb3(l: &LabelImage, ring: usize, x: usize, y: usize) -> [u8; 9] {
    let mut o = [0; 9];
    for dy in 0..3 {
        for dx in 0..3 {
            o[dy * 3 + dx] = l.get(x + ring + dx - 1, y + ring + dy - 1);
        }
    }
    o
}

fn is_border(x: usize, y: usize, w: usize, h: usize) -> bool {
    x == 0 || y == 0 || x + 1 == w || y + 1 == h
}

fn expected_colour(t: &ColourTable, l: u8) -> [u8; 4] {
    if t.alpha[l as usize] == 0 {
        [0, 0, 0, 0]
    } else {
        let c = t.srgb[l as usize];
        [c[0], c[1], c[2], t.alpha[l as usize] as u8]
    }
}

#[test]
fn output_dimensions_per_class_and_scale() {
    let a = assets();
    for scale in [2usize, 3, 4, 6] {
        let pack = if scale == 4 { pack4().clone() } else { generate(a, scale, &GenerateOptions::default()).unwrap() };
        let g = Generator::new(a, scale, GenerateOptions::default()).unwrap();
        for class in AssetClass::ALL {
            let ids = g.ids(class);
            let have: Vec<u16> = pack.images.range((class, 0)..=(class, u16::MAX)).map(|(&(_, i), _)| i).collect();
            assert_eq!(have, ids, "{class:?} ids at {scale}x");
            for id in ids {
                let (w, h) = g.ega_size(class, id).unwrap();
                let img = &pack.images[&(class, id)];
                assert_eq!((img.w as usize, img.h as usize), (w * scale, h * scale), "{class:?} {id} at {scale}x");
                if !class.masked() {
                    assert!(img.rgba.chunks_exact(4).all(|p| p[3] == 255), "{class:?} {id} must be opaque");
                }
            }
        }
    }
    // Spot checks of the class counts in the retail data.
    let g = gen4();
    assert_eq!(g.ids(AssetClass::Sprite).len(), 397);
    assert_eq!(g.ids(AssetClass::Tile8).len(), 104);
    assert_eq!(g.ids(AssetClass::Tile8M).len(), 20);
    assert_eq!(g.ids(AssetClass::PicM).len(), 3);
    assert_eq!(g.ids(AssetClass::Font), vec![0, 1]);
    assert!(g.ids(AssetClass::Pic).iter().all(|&i| !(98..=102).contains(&i)));
    assert_eq!(pack4().images[&(AssetClass::Font, 0)].w, 256 * 4);
    assert_eq!(pack4().images[&(AssetClass::Font, 0)].h, 16 * 10 * 4);
    assert!(generate(a, 5, &GenerateOptions::default()).is_err());
}

fn all_sources(g: &Generator) -> Vec<(AssetClass, u16, Source)> {
    let mut v = Vec::new();
    for class in AssetClass::ALL {
        if class == AssetClass::Font {
            continue;
        }
        for id in g.ids(class) {
            v.push((class, id, g.source(class, id).unwrap()));
        }
    }
    v
}

#[test]
fn flat_fields_stay_flat_to_the_edge() {
    let g = gen4();
    let pack = pack4();
    let s = 4;
    let mut checked = 0;
    for (class, id, src) in all_sources(&g) {
        let img = &pack.images[&(class, id)];
        for y in 0..src.h {
            for x in 0..src.w {
                if !is_border(x, y, src.w, src.h) {
                    continue;
                }
                let n = nb3(&src.raw, src.ring, x, y);
                if n.iter().any(|&l| l != n[0]) {
                    continue;
                }
                let want = expected_colour(&g.table, n[0]);
                let got = block(img, x, y, s);
                assert!(got.iter().all(|&p| p == want), "{class:?} {id} ({x},{y}): {got:?} != {want:?}");
                checked += 1;
            }
        }
    }
    assert!(checked > 50_000, "only {checked} flat border pixels checked");
}

#[test]
fn output_colours_stay_within_the_own_neighbourhood() {
    let g = gen4();
    let pack = pack4();
    let s = 4;
    let mut failures = Vec::new();
    for (class, id, src) in all_sources(&g) {
        let labels = g.labels(&src);
        let img = &pack.images[&(class, id)];
        for y in 0..src.h {
            for x in 0..src.w {
                let n = nb3(&labels, src.ring, x, y);
                let mut lo = [255u8; 3];
                let mut hi = [0u8; 3];
                let (mut amin, mut amax) = (255u32, 0u32);
                for &l in &n {
                    let a = g.table.alpha[l as usize];
                    amin = amin.min(a);
                    amax = amax.max(a);
                    if a > 0 {
                        for ch in 0..3 {
                            lo[ch] = lo[ch].min(g.table.srgb[l as usize][ch]);
                            hi[ch] = hi[ch].max(g.table.srgb[l as usize][ch]);
                        }
                    }
                }
                for p in block(img, x, y, s) {
                    let a = p[3] as u32;
                    let mut ok = a + 1 >= amin && a <= amax + 1;
                    if a > 0 {
                        for ch in 0..3 {
                            ok &= p[ch] as u32 + 1 >= lo[ch] as u32 && p[ch] as u32 <= hi[ch] as u32 + 1;
                        }
                    }
                    if !ok && failures.len() < 10 {
                        failures.push(format!("{class:?} {id} ({x},{y}) {p:?} not in {lo:?}..{hi:?} a {amin}..{amax}"));
                    }
                }
            }
        }
    }
    assert!(failures.is_empty(), "{failures:#?}");
}

#[test]
fn opaque_runs_on_fg_tile_edges_stay_opaque() {
    let g = gen4();
    let pack = pack4();
    let s = 4;
    let mut checked = 0;
    let mut full_opaque_tiles = 0;
    for id in g.ids(AssetClass::Tile16M) {
        let src = g.source(AssetClass::Tile16M, id).unwrap();
        let labels = g.labels(&src);
        let img = &pack.images[&(AssetClass::Tile16M, id)];
        let opaque = |x: isize, y: isize| {
            g.table.alpha[labels.get((x + RING as isize) as usize, (y + RING as isize) as usize) as usize] == 255
        };
        for i in 1..15isize {
            // (pixel, along-edge step, outermost output row/column selector)
            for (x, y, ax, ay, side) in [(i, 0, 1, 0, 0), (i, 15, 1, 0, 1), (0, i, 0, 1, 2), (15, i, 0, 1, 3)] {
                if !(opaque(x, y) && opaque(x - ax, y - ay) && opaque(x + ax, y + ay)) {
                    continue;
                }
                for k in 0..s as u32 {
                    let (px, py) = match side {
                        0 => (x as u32 * s as u32 + k, 0),
                        1 => (x as u32 * s as u32 + k, 16 * s as u32 - 1),
                        2 => (0, y as u32 * s as u32 + k),
                        _ => (16 * s as u32 - 1, y as u32 * s as u32 + k),
                    };
                    assert_eq!(img.pixel(px, py)[3], 255, "tile16m {id} edge pixel ({x},{y}) output ({px},{py})");
                }
                checked += 1;
            }
        }
        let t = &assets().ega.tile16m[id as usize];
        if t.iter().all(|&p| ega_label(p) != TRANSPARENT) {
            full_opaque_tiles += 1;
            assert!(img.rgba.chunks_exact(4).all(|p| p[3] == 255), "fully opaque tile16m {id} lost opacity");
        }
    }
    assert!(checked > 10_000, "only {checked} edge pixels checked");
    assert!(full_opaque_tiles > 50, "only {full_opaque_tiles} fully opaque fg tiles");
}

#[test]
fn animation_frames_agree_where_their_source_agrees() {
    let g = gen4();
    let pack = pack4();
    let s = 4;
    let info = &assets().maps.tile_info;
    let mut compared = 0;
    for (class, anim) in [(AssetClass::Tile16, &info.bg_anim), (AssetClass::Tile16M, &info.fg_anim)] {
        let ids = g.ids(class);
        for &t in &ids {
            let step = anim.get(t as usize).copied().unwrap_or(0);
            if step == 0 {
                continue;
            }
            let n = (t as isize + step as isize) as u16;
            if n == t || ids.binary_search(&n).is_err() {
                continue;
            }
            let (sa, sb) = (g.source(class, t).unwrap(), g.source(class, n).unwrap());
            let (la, lb) = (g.labels(&sa), g.labels(&sb));
            let (ia, ib) = (&pack.images[&(class, t)], &pack.images[&(class, n)]);
            for y in 0..16 {
                for x in 0..16 {
                    if !is_border(x, y, 16, 16) {
                        continue;
                    }
                    // The scaler chain reads 1.75 source pixels around a pixel, so the
                    // output of a pixel is fixed by its 5x5 of de-dithered labels.
                    let same = (0..5).all(|dy| {
                        (0..5).all(|dx| {
                            let (px, py) = (x + RING + dx - 2, y + RING + dy - 2);
                            la.get(px, py) == lb.get(px, py)
                        })
                    });
                    if !same {
                        continue;
                    }
                    assert_eq!(block(ia, x, y, s), block(ib, x, y, s), "{class:?} {t} -> {n} at ({x},{y})");
                    compared += 1;
                }
            }
        }
    }
    assert!(compared > 1_000, "only {compared} pixels compared");
}

#[test]
fn per_tile_output_matches_a_stitched_world_run() {
    let a = assets();
    let g = gen4();
    let pack = pack4();
    let s = 4;
    let mut compared_tiles = 0;
    for map_idx in [1usize, 2, 5, 9] {
        let map = a.maps.get_map(map_idx).unwrap();
        let (mw, mh) = (map.width as usize, map.height as usize);
        for (class, plane, tiles, ctx) in [
            (AssetClass::Tile16, &map.bg_plane, &a.ega.tile16, &g.context.bg),
            (AssetClass::Tile16M, &map.fg_plane, &a.ega.tile16m, &g.context.fg),
        ] {
            // Stitch the whole map into one label image.
            let mut world = LabelImage::new(mw * 16, mh * 16, 0);
            for ty in 0..mh {
                for tx in 0..mw {
                    let t = &tiles[plane[ty * mw + tx] as usize];
                    for y in 0..16 {
                        for x in 0..16 {
                            world.set(tx * 16 + x, ty * 16 + y, ega_label(t[y * 16 + x]));
                        }
                    }
                }
            }
            let padded = pad_reflect(&world, RING);
            let labels = dedither(&padded);
            let out = g.render_labels(&labels, RING, world.w, world.h, (16, 16), &g.table);
            let present = g.ids(class);
            for ty in 1..mh - 1 {
                for tx in 1..mw - 1 {
                    let t = plane[ty * mw + tx];
                    if present.binary_search(&t).is_err() {
                        continue;
                    }
                    let matches = DIRS.iter().enumerate().all(|(d, &(dx, dy))| {
                        let real = plane[(ty as isize + dy) as usize * mw + (tx as isize + dx) as usize];
                        ctx[t as usize][d] == Some(real)
                    });
                    if !matches {
                        continue;
                    }
                    let tile = &pack.images[&(class, t)];
                    for y in 0..16 * s as u32 {
                        for x in 0..16 * s as u32 {
                            let w = out.pixel(tx as u32 * 16 * s as u32 + x, ty as u32 * 16 * s as u32 + y);
                            assert_eq!(tile.pixel(x, y), w, "{class:?} {t} at map {map_idx} ({tx},{ty}) px ({x},{y})");
                        }
                    }
                    compared_tiles += 1;
                }
            }
        }
    }
    assert!(compared_tiles > 500, "only {compared_tiles} tiles compared");
}

#[test]
fn generation_is_deterministic() {
    let a = assets();
    let opts = GenerateOptions { classes: Some(vec![AssetClass::Tile16M, AssetClass::Sprite, AssetClass::Font]), ..Default::default() };
    let p1 = generate(a, 3, &opts).unwrap();
    let p2 = generate(a, 3, &opts).unwrap();
    assert_eq!(p1.images.len(), p2.images.len());
    for (k, v) in &p1.images {
        assert!(p2.images[k] == *v, "{k:?} differs between runs");
    }
    let s1 = ck4_hd::packdir::build_sheet(&p1, AssetClass::Tile16M).unwrap();
    let s2 = ck4_hd::packdir::build_sheet(&p2, AssetClass::Tile16M).unwrap();
    assert_eq!(ck4_hd::packdir::encode_png(&s1).unwrap(), ck4_hd::packdir::encode_png(&s2).unwrap());
}

#[test]
fn dedither_relabels_under_one_percent_of_sprite_pixels() {
    let g = gen4();
    let (mut total, mut changed) = (0usize, 0usize);
    for id in g.ids(AssetClass::Sprite) {
        let src = g.source(AssetClass::Sprite, id).unwrap();
        let labels = g.labels(&src);
        for y in 0..src.h {
            for x in 0..src.w {
                let (px, py) = (x + src.ring, y + src.ring);
                if src.raw.get(px, py) == TRANSPARENT {
                    continue;
                }
                total += 1;
                changed += (labels.get(px, py) != src.raw.get(px, py)) as usize;
            }
        }
    }
    assert!(total > 50_000);
    assert!(changed * 100 < total, "{changed} of {total} opaque sprite pixels relabelled");
}

#[test]
fn context_prefers_the_most_frequent_neighbour() {
    let a = assets();
    let g = gen4();
    // Recount one tile by brute force and compare.
    let map = a.maps.get_map(1).unwrap();
    let (mw, mh) = (map.width as usize, map.height as usize);
    let t = map.bg_plane[10 * mw + 10];
    let mut counts = std::collections::BTreeMap::<u16, u32>::new();
    for m in 0..a.maps.map_count() {
        let map = a.maps.get_map(m).unwrap();
        let (w, h) = (map.width as usize, map.height as usize);
        for y in 0..h {
            for x in 1..w {
                if map.bg_plane[y * w + x - 1] == t {
                    *counts.entry(map.bg_plane[y * w + x]).or_default() += 1;
                }
            }
        }
    }
    let best = counts.iter().fold(None::<(u16, u32)>, |b, (&n, &c)| match b {
        Some((_, bc)) if bc >= c => b,
        _ => Some((n, c)),
    });
    assert_eq!(g.context.bg[t as usize][2], best.map(|b| b.0));
    let _ = mh;
}
