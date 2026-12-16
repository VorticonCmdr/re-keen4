//! Map previews from packs, seam ranking and the `ck4-hdpack` usage text (needs the game files
//! in `<repo>/game`).

use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::OnceLock;

use ck4_formats::Keen4Assets;
use ck4_hd::example::{generate, ExamplePack, GenerateOptions};
use ck4_hd::loader::asset_ref;
use ck4_hd::mapview::{rank_seams, seam_score, stitch_map, Region, Seam, Side, StitchOptions};
use ck4_hd::packdir::{write_pack, write_png};
use ck4_hd::{AssetClass, RgbaImage};
use ck4_sim::hd::{AssetRef, HdImage, HdPack};

fn assets() -> &'static Keen4Assets {
    static A: OnceLock<Keen4Assets> = OnceLock::new();
    A.get_or_init(|| {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../game");
        ck4_hd::load_game_dir(&dir).expect("game files")
    })
}

fn game_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../game")
}

fn tmp(name: &str) -> PathBuf {
    let p = std::env::temp_dir().join(format!("ck4-hd-mapview-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&p);
    std::fs::create_dir_all(&p).unwrap();
    p
}

/// The example generator's 16x16 tiles (both planes) at scale 2.
fn example_tiles() -> &'static ExamplePack {
    static P: OnceLock<ExamplePack> = OnceLock::new();
    P.get_or_init(|| {
        let opts =
            GenerateOptions { classes: Some(vec![AssetClass::Tile16, AssetClass::Tile16M]), ..Default::default() };
        generate(assets(), 2, &opts).unwrap()
    })
}

fn to_hd(p: &ExamplePack) -> HdPack {
    let mut pack = HdPack::new(p.scale);
    pack.palette = Some(p.palette);
    for (&(class, idx), img) in &p.images {
        pack.put(asset_ref(class, idx as usize), HdImage::from_straight_rgba(img.w, img.h, img.rgba.clone()));
    }
    pack
}

fn map1() -> &'static ck4_formats::DecodedMap {
    assets().maps.get_map(1).unwrap()
}

fn whole(map: &ck4_formats::DecodedMap) -> Region {
    Region::clipped(map, 0, 0, None, None).unwrap()
}

// ---------------------------------------------------------------------------------------------
// preview-map
// ---------------------------------------------------------------------------------------------

/// A pack replacing every tile16 with a flat colour that encodes its id.
fn id_coloured_pack(scale: usize) -> HdPack {
    let mut pack = HdPack::new(scale);
    let n = 16 * scale as u32;
    for r in HdPack::all_refs(assets()) {
        if let AssetRef::Tile16(t) = r {
            let c = [(t & 0xff) as u8, (t >> 8) as u8 * 16 + 1, 77, 255];
            pack.put(r, HdImage::from_straight_rgba(n, n, c.repeat((n * n) as usize)));
        }
    }
    pack
}

#[test]
fn pack_tiles_land_in_their_map_cells() {
    let map = map1();
    let s = 3;
    let pack = id_coloured_pack(s);
    let region = Region::clipped(map, 5, 7, Some(30), Some(20)).unwrap();
    let (img, stats) = stitch_map(assets(), map, &pack, region, StitchOptions::default());
    assert_eq!((img.w, img.h), (30 * 16 * s as u32, 20 * 16 * s as u32));
    let mw = map.width as usize;
    let mut checked = 0;
    for ty in 0..region.h {
        for tx in 0..region.w {
            let (mx, my) = (region.x0 + tx, region.y0 + ty);
            if map.fg_plane[my * mw + mx] != 0 {
                continue;
            }
            let t = map.bg_plane[my * mw + mx];
            let want = [(t & 0xff) as u8, (t >> 8) as u8 * 16 + 1, 77, 255];
            for (dx, dy) in [(0, 0), (47, 0), (0, 47), (47, 47), (20, 30)] {
                let p = img.pixel((tx * 48 + dx) as u32, (ty * 48 + dy) as u32);
                assert_eq!(p, want, "map cell ({mx}, {my}) tile {t}, offset ({dx}, {dy})");
            }
            checked += 1;
        }
    }
    assert!(checked > 100, "only {checked} cells without a foreground tile");
    assert!(stats.hd_cells >= checked && stats.fallback_cells > 0, "{stats:?}");
}

#[test]
fn identity_pack_and_empty_pack_both_draw_the_upscaled_original() {
    let map = map1();
    let region = Region::clipped(map, 0, 0, Some(40), Some(25)).unwrap();
    let full = HdPack::from_upscaled_ega(assets(), 2);
    let empty = HdPack::new(2);
    let (a, sa) = stitch_map(assets(), map, &full, region, StitchOptions::default());
    let (b, sb) = stitch_map(assets(), map, &empty, region, StitchOptions::default());
    assert_eq!(sa.fallback_cells, 0);
    assert_eq!(sb.hd_cells, 0);
    assert_eq!(sa.hd_cells, sb.fallback_cells);
    // The identity pack approximates OR-masked pixels as opaque; everything else must agree.
    let differ = a.rgba.chunks_exact(4).zip(b.rgba.chunks_exact(4)).filter(|(p, q)| p != q).count();
    assert!(differ * 100 < a.rgba.len() / 4, "{differ} of {} pixels differ", a.rgba.len() / 4);
    assert!(a.rgba.chunks_exact(4).all(|p| p[3] == 255));
}

#[test]
fn fallbacks_use_the_pack_palette_and_can_be_highlighted() {
    let map = map1();
    let region = Region::clipped(map, 0, 0, Some(20), Some(12)).unwrap();
    let mut red = HdPack::new(2);
    red.palette = Some([[200, 10, 10]; 16]);
    let (img, _) = stitch_map(assets(), map, &red, region, StitchOptions::default());
    assert!(img.rgba.chunks_exact(4).all(|p| p == [200, 10, 10, 255]));

    let full = HdPack::from_upscaled_ega(assets(), 2);
    let plain = stitch_map(assets(), map, &full, region, StitchOptions::default()).0;
    let lit = StitchOptions { highlight_fallbacks: true, ..Default::default() };
    assert_eq!(stitch_map(assets(), map, &full, region, lit).0, plain, "no fallbacks, nothing tinted");
    let empty = HdPack::new(2);
    let a = stitch_map(assets(), map, &empty, region, StitchOptions::default()).0;
    let b = stitch_map(assets(), map, &empty, region, lit).0;
    assert!(a.rgba.chunks_exact(4).zip(b.rgba.chunks_exact(4)).all(|(p, q)| p != q || p[..3] == [255, 0, 255]));
}

#[test]
fn grid_marks_only_tile_edges() {
    let map = map1();
    let region = Region::clipped(map, 0, 0, Some(6), Some(4)).unwrap();
    let pack = HdPack::from_upscaled_ega(assets(), 2);
    let plain = stitch_map(assets(), map, &pack, region, StitchOptions::default()).0;
    let grid = stitch_map(assets(), map, &pack, region, StitchOptions { grid: true, ..Default::default() }).0;
    for y in 0..plain.h {
        for x in 0..plain.w {
            let on_line = x % 32 == 0 || y % 32 == 0;
            let (p, q) = (plain.pixel(x, y), grid.pixel(x, y));
            if !on_line {
                assert_eq!(p, q, "({x}, {y})");
            } else if p[..3] != [128, 128, 128] && p[..3] != [127, 127, 127] {
                assert_ne!(p, q, "({x}, {y})");
            }
        }
    }
}

#[test]
fn region_is_clipped_and_origin_checked() {
    let map = map1();
    let r = Region::clipped(map, map.width as usize - 3, 0, Some(100), None).unwrap();
    assert_eq!((r.w, r.h), (3, map.height as usize));
    assert!(Region::clipped(map, map.width as usize, 0, None, None).is_err());
}

#[test]
fn example_pack_preview_matches_its_tiles() {
    let pack = to_hd(example_tiles());
    let map = map1();
    let (img, stats) = stitch_map(assets(), map, &pack, whole(map), StitchOptions::default());
    // The generator skips a few masked tiles; everything else comes from the pack.
    assert!(stats.fallback_cells * 50 < stats.hd_cells, "{stats:?}");
    let mw = map.width as usize;
    // A cell with no foreground tile is exactly the bg tile image (opaque).
    let (tx, ty) = (0..map.height as usize)
        .flat_map(|y| (0..mw).map(move |x| (x, y)))
        .find(|&(x, y)| map.fg_plane[y * mw + x] == 0 && x > 3 && y > 3)
        .unwrap();
    let t = map.bg_plane[ty * mw + tx];
    let tile = &example_tiles().images[&(AssetClass::Tile16, t)];
    for y in 0..32 {
        for x in 0..32 {
            assert_eq!(img.pixel((tx * 32 + x) as u32, (ty * 32 + y) as u32), tile.pixel(x as u32, y as u32));
        }
    }
}

// ---------------------------------------------------------------------------------------------
// Seams
// ---------------------------------------------------------------------------------------------

fn flat(n: u32, c: [u8; 4]) -> HdImage {
    HdImage::from_straight_rgba(n, n, c.repeat((n * n) as usize))
}

#[test]
fn seam_score_measures_the_edge_against_the_art_beside_it() {
    let a = flat(8, [10, 10, 10, 255]);
    let b = flat(8, [10, 10, 10, 255]);
    assert_eq!(seam_score(&a, &b, Side::LeftRight), Some((0.0, 0.0)));
    let c = flat(8, [10, 110, 10, 255]);
    let (across, inside) = seam_score(&a, &c, Side::TopBottom).unwrap();
    assert_eq!((across, inside), (100.0, 0.0));
    // Vertical stripes: every column differs from the next, so the left/right edge scores 0.
    let mut stripes = Vec::new();
    for _y in 0..8 {
        for x in 0..8 {
            stripes.extend_from_slice(&if x % 2 == 0 { [0, 0, 0, 255] } else { [200, 200, 200, 255] });
        }
    }
    let s = HdImage::from_straight_rgba(8, 8, stripes);
    let (across, inside) = seam_score(&s, &s, Side::LeftRight).unwrap();
    assert!((across - inside).abs() < 1e-9, "{across} {inside}");
    // A transparent edge is not scored.
    let t = flat(8, [0, 0, 0, 0]);
    assert_eq!(seam_score(&a, &t, Side::LeftRight), None);
}

fn top_excess(seams: &[Seam]) -> f64 {
    seams.first().map_or(0.0, |s| s.excess)
}

#[test]
fn example_pack_has_no_strong_seams() {
    let pack = to_hd(example_tiles());
    let seams = rank_seams(assets(), &pack);
    assert!(seams.len() > 5000, "{} pairs", seams.len());
    assert!(seams.windows(2).all(|w| w[0].excess >= w[1].excess));
    let top = top_excess(&seams);
    assert!(top < 60.0, "example pack top seam excess {top}: {:?}", seams[0]);
    let mean = seams.iter().map(|s| s.excess).sum::<f64>() / seams.len() as f64;
    assert!(mean < 5.0, "mean excess {mean}");
}

/// A bg pair `(a, b)`, `a` left of `b`, where `a` has no other right neighbour in any map and
/// the pair is smooth both in the original and in the example pack.
fn lonely_pair(seams: &[Seam]) -> (u16, u16) {
    let lr: Vec<&Seam> = seams.iter().filter(|s| s.class == AssetClass::Tile16 && s.side == Side::LeftRight).collect();
    let mut best: Option<&Seam> = None;
    for s in &lr {
        if s.a == s.b || lr.iter().filter(|o| o.a == s.a).count() != 1 || s.across > 20.0 || s.ega_step > 20.0 {
            continue;
        }
        if best.is_none_or(|b| s.count > b.count) {
            best = Some(s);
        }
    }
    let s = best.expect("a tile with a single right neighbour");
    (s.a, s.b)
}

/// Replaces the right edge column (one EGA pixel, `scale` image pixels wide) of `img` with black
/// or white, whichever is farther from the colour there.
fn paint_right_edge(img: &mut RgbaImage, scale: u32) {
    let (w, h) = (img.w, img.h);
    let edge = img.pixel(w - 1, h / 2);
    let lum = edge[0] as u32 + edge[1] as u32 + edge[2] as u32;
    let paint = if lum > 382 { [0, 0, 0, 255] } else { [255, 255, 255, 255] };
    for y in 0..h {
        for x in w - scale..w {
            let i = ((y * w + x) * 4) as usize;
            img.rgba[i..i + 4].copy_from_slice(&paint);
        }
    }
}

#[test]
fn painted_edge_ranks_first() {
    let base = example_tiles();
    let (a, b) = lonely_pair(&rank_seams(assets(), &to_hd(base)));
    let mut edited = base.clone();
    paint_right_edge(edited.images.get_mut(&(AssetClass::Tile16, a)).unwrap(), edited.scale as u32);
    let seams = rank_seams(assets(), &to_hd(&edited));
    let top = &seams[0];
    assert_eq!((top.class, top.side, top.a, top.b), (AssetClass::Tile16, Side::LeftRight, a, b), "{top:?}");
    assert!(top.excess > 100.0, "{top:?}");
    assert!(seams[1].excess < top.excess / 2.0, "runner-up {:?}", seams[1]);
    // The example location really holds the pair.
    let map = assets().maps.get_map(top.map).unwrap();
    let mw = map.width as usize;
    assert_eq!(map.bg_plane[top.y * mw + top.x], a);
    assert_eq!(map.bg_plane[top.y * mw + top.x + 1], b);
}

// ---------------------------------------------------------------------------------------------
// Command line
// ---------------------------------------------------------------------------------------------

fn hdpack(args: &[&str]) -> (i32, String, String) {
    let out = Command::new(env!("CARGO_BIN_EXE_ck4-hdpack")).args(args).output().unwrap();
    (
        out.status.code().unwrap_or(-1),
        String::from_utf8_lossy(&out.stdout).into_owned(),
        String::from_utf8_lossy(&out.stderr).into_owned(),
    )
}

/// The example tiles written as a pack folder, with tile `a`'s edge painted in a single file.
fn painted_pack_dir() -> (PathBuf, u16, u16) {
    let base = example_tiles();
    let (a, b) = lonely_pair(&rank_seams(assets(), &to_hd(base)));
    let dir = tmp("painted");
    write_pack(&dir, base, "Painted", "test").unwrap();
    let mut img = base.images[&(AssetClass::Tile16, a)].clone();
    paint_right_edge(&mut img, base.scale as u32);
    write_png(&dir.join(format!("tile16/{a:04}_painted.png")), &img).unwrap();
    (dir, a, b)
}

#[test]
fn cli_validate_seams_ranks_the_painted_pair_and_keeps_the_exit_code() {
    let (dir, a, b) = painted_pack_dir();
    let game = game_dir();
    let (code, out, err) =
        hdpack(&["validate", dir.to_str().unwrap(), "--game", game.to_str().unwrap(), "--seams", "--top", "3"]);
    assert_eq!(code, 0, "{out}\n{err}");
    let first = out.lines().find(|l| l.trim_start().starts_with("1. ")).expect(&out);
    assert!(first.contains(&format!("tile16 {a} left of tile16 {b} ")), "{first}");
    assert!(out.contains(&format!("{a}: tile16/{a:04}_painted.png")), "{out}");
    assert!(out.contains(&format!("{b}: tile16.png cell (")), "{out}");
    assert_eq!(
        out.lines()
            .filter(|l| l.trim_start().starts_with(|c: char| c.is_ascii_digit()) && l.contains(". excess"))
            .count(),
        3
    );

    // Without --seams there is no ranking; --top alone is refused.
    let (code, out, _) = hdpack(&["validate", dir.to_str().unwrap(), "--game", game.to_str().unwrap()]);
    assert_eq!(code, 0);
    assert!(!out.contains("SEAMS"));
    let (code, _, err) = hdpack(&["validate", dir.to_str().unwrap(), "--game", game.to_str().unwrap(), "--top", "3"]);
    assert_eq!(code, 1);
    assert!(err.contains("--top needs --seams"), "{err}");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn cli_preview_map_from_pack() {
    let (dir, _, _) = painted_pack_dir();
    let game = game_dir();
    let out_png = dir.join("_preview.png");
    let base = [
        "preview-map",
        "--game",
        game.to_str().unwrap(),
        "--map",
        "1",
        "--pack",
        dir.to_str().unwrap(),
        "--w",
        "10",
        "--h",
        "6",
        "--out",
        out_png.to_str().unwrap(),
    ];
    let (code, out, err) = hdpack(&[&base[..], &["--grid", "--highlight-fallbacks"]].concat());
    assert_eq!(code, 0, "{out}\n{err}");
    let img = ck4_hd::packdir::decode_png(&std::fs::read(&out_png).unwrap()).unwrap();
    assert_eq!((img.w, img.h), (10 * 32, 6 * 32));
    assert!(out.contains("0 from EGA art"), "{out}");

    let (code, _, err) = hdpack(&[&base[..], &["--scale", "4"]].concat());
    assert_eq!(code, 1);
    assert!(err.contains("differs from the pack's scale 2"), "{err}");
    let (code, _, _) = hdpack(&[&base[..], &["--scale", "2"]].concat());
    assert_eq!(code, 0);
    let (code, _, err) = hdpack(&[&base[..], &["--no-dedither"]].concat());
    assert_eq!(code, 1, "{err}");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn cli_usage_matches_the_options() {
    let (code, out, _) = hdpack(&["help"]);
    assert_eq!(code, 0);
    let bench = out.lines().find(|l| l.trim_start().starts_with("bench ")).unwrap();
    assert!(bench.contains("[--scale <2..6>]") && bench.contains("[--frames <n>]"), "{bench}");
    assert!(out.contains("--frames defaults to 300"));
    let preview = out.lines().find(|l| l.trim_start().starts_with("preview-map ")).unwrap();
    for opt in ["--pack <dir>", "[--grid]", "[--highlight-fallbacks]"] {
        assert!(preview.contains(opt), "{preview}");
    }
    let validate = out.lines().find(|l| l.trim_start().starts_with("validate ")).unwrap();
    assert!(validate.contains("[--seams [--top <n>]]"), "{validate}");

    // A flag a command does not take is reported instead of ignored.
    let game = game_dir();
    let (code, _, err) =
        hdpack(&["template", "--game", game.to_str().unwrap(), "--scale", "2", "--out", "/nonexistent", "--grid"]);
    assert_eq!(code, 1);
    assert!(err.contains("unknown option --grid"), "{err}");
}
