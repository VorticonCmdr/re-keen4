//! Pack loader against the real game data: example and template round trips, PNG variants,
//! messages, layering of sheets and single files, live-reload behaviour and manifests.

use std::path::{Path, PathBuf};
use std::sync::OnceLock;

use ck4_formats::Keen4Assets;
use ck4_hd::example::{generate, GenerateOptions};
use ck4_hd::loader::{
    asset_ref, canonical_file, is_present, load_dir, Message, PackLoader, Severity, MESSAGE_CAP,
};
use ck4_hd::packdir::write_pack;
use ck4_hd::template::{write_template, write_template_with_margin};
use ck4_hd::AssetClass;
use ck4_sim::hd::{AssetRef, HdImage, HdPack};

const MANIFEST2: &str = r#"{ "format": 1, "name": "T", "author": "A", "scale": 2 }"#;

fn assets() -> &'static Keen4Assets {
    static A: OnceLock<Keen4Assets> = OnceLock::new();
    A.get_or_init(|| {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../game");
        ck4_hd::load_game_dir(&dir).expect("game data")
    })
}

fn tmp(name: &str) -> PathBuf {
    let p = std::env::temp_dir().join(format!("ck4-hd-loader-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&p);
    std::fs::create_dir_all(&p).unwrap();
    p
}

fn errors(msgs: &[Message]) -> Vec<&Message> {
    msgs.iter().filter(|m| m.severity == Severity::Error).collect()
}

fn has_code(msgs: &[Message], code: &str) -> bool {
    msgs.iter().any(|m| m.code == code)
}

/// The first `n` present assets of a class.
fn present(class: AssetClass, n: usize) -> Vec<AssetRef> {
    let a = assets();
    (0..2000).map(|i| asset_ref(class, i)).filter(|&r| r.index() < 2000 && is_present(a, r)).take(n).collect()
}

fn size2(r: AssetRef) -> (u32, u32) {
    let (w, h) = HdPack::ega_size(assets(), r).unwrap();
    (w * 2, h * 2)
}

// ---------------------------------------------------------------------------------------------
// A small PNG writer (stored deflate) so every colour type, depth and Adam7 can be produced.
// ---------------------------------------------------------------------------------------------

fn crc32(data: &[u8]) -> u32 {
    let mut c = 0xffff_ffffu32;
    for &b in data {
        c ^= b as u32;
        for _ in 0..8 {
            c = if c & 1 != 0 { 0xedb8_8320 ^ (c >> 1) } else { c >> 1 };
        }
    }
    !c
}

fn zlib_stored(data: &[u8]) -> Vec<u8> {
    let mut out = vec![0x78, 0x01];
    let chunks: Vec<&[u8]> = if data.is_empty() { vec![&[][..]] } else { data.chunks(65535).collect() };
    for (i, c) in chunks.iter().enumerate() {
        out.push((i + 1 == chunks.len()) as u8);
        let n = c.len() as u16;
        out.extend_from_slice(&n.to_le_bytes());
        out.extend_from_slice(&(!n).to_le_bytes());
        out.extend_from_slice(c);
    }
    let (mut a, mut b) = (1u32, 0u32);
    for &x in data {
        a = (a + x as u32) % 65521;
        b = (b + a) % 65521;
    }
    out.extend_from_slice(&((b << 16) | a).to_be_bytes());
    out
}

fn chunk(out: &mut Vec<u8>, kind: &[u8; 4], data: &[u8]) {
    out.extend_from_slice(&(data.len() as u32).to_be_bytes());
    let mut body = kind.to_vec();
    body.extend_from_slice(data);
    out.extend_from_slice(&body);
    out.extend_from_slice(&crc32(&body).to_be_bytes());
}

struct Png<'a> {
    w: u32,
    h: u32,
    /// PNG colour type: 0 grey, 2 RGB, 3 indexed, 4 grey+alpha, 6 RGBA.
    ct: u8,
    depth: u8,
    interlace: bool,
    plte: Option<&'a [u8]>,
    trns: Option<&'a [u8]>,
    /// Row-major samples, `bpp` bytes per pixel (big-endian for 16-bit).
    data: &'a [u8],
}

impl Png<'_> {
    fn bpp(&self) -> usize {
        let ch = match self.ct {
            0 | 3 => 1,
            2 => 3,
            4 => 2,
            6 => 4,
            _ => unreachable!(),
        };
        ch * self.depth as usize / 8
    }

    fn encode(&self) -> Vec<u8> {
        let (w, h, bpp) = (self.w as usize, self.h as usize, self.bpp());
        let px = |x: usize, y: usize| &self.data[(y * w + x) * bpp..(y * w + x + 1) * bpp];
        let mut raw = Vec::new();
        let passes: &[(usize, usize, usize, usize)] = if self.interlace {
            &[(0, 0, 8, 8), (4, 0, 8, 8), (0, 4, 4, 8), (2, 0, 4, 4), (0, 2, 2, 4), (1, 0, 2, 2), (0, 1, 1, 2)]
        } else {
            &[(0, 0, 1, 1)]
        };
        for &(x0, y0, dx, dy) in passes {
            if x0 >= w || y0 >= h {
                continue;
            }
            for y in (y0..h).step_by(dy) {
                raw.push(0);
                for x in (x0..w).step_by(dx) {
                    raw.extend_from_slice(px(x, y));
                }
            }
        }
        let mut out = vec![0x89, b'P', b'N', b'G', 0x0d, 0x0a, 0x1a, 0x0a];
        let mut ihdr = Vec::new();
        ihdr.extend_from_slice(&self.w.to_be_bytes());
        ihdr.extend_from_slice(&self.h.to_be_bytes());
        ihdr.extend_from_slice(&[self.depth, self.ct, 0, 0, self.interlace as u8]);
        chunk(&mut out, b"IHDR", &ihdr);
        if let Some(p) = self.plte {
            chunk(&mut out, b"PLTE", p);
        }
        if let Some(t) = self.trns {
            chunk(&mut out, b"tRNS", t);
        }
        chunk(&mut out, b"IDAT", &zlib_stored(&raw));
        chunk(&mut out, b"IEND", &[]);
        out
    }
}

/// Straight RGBA8 PNG.
fn rgba_png(w: u32, h: u32, f: impl Fn(u32, u32) -> [u8; 4]) -> Vec<u8> {
    let mut data = Vec::with_capacity((w * h * 4) as usize);
    for y in 0..h {
        for x in 0..w {
            data.extend_from_slice(&f(x, y));
        }
    }
    Png { w, h, ct: 6, depth: 8, interlace: false, plte: None, trns: None, data: &data }.encode()
}

fn solid(w: u32, h: u32, c: [u8; 4]) -> Vec<u8> {
    rgba_png(w, h, |_, _| c)
}

/// A pattern that never matches an upscaled original.
fn pattern(x: u32, y: u32) -> [u8; 4] {
    [(x * 7 + 3) as u8, (y * 13 + 5) as u8, ((x ^ y) * 29 + 1) as u8, 255]
}

fn premul(c: [u8; 4]) -> [u8; 4] {
    let m = |v: u8| ((v as u32 * c[3] as u32 + 127) / 255) as u8;
    if c[3] == 255 {
        c
    } else {
        [m(c[0]), m(c[1]), m(c[2]), c[3]]
    }
}

fn px(img: &HdImage, x: u32, y: u32) -> [u8; 4] {
    let i = ((y * img.w + x) * 4) as usize;
    [img.rgba[i], img.rgba[i + 1], img.rgba[i + 2], img.rgba[i + 3]]
}

fn loader2() -> PackLoader {
    let (l, msgs) = PackLoader::begin(assets(), MANIFEST2);
    assert!(msgs.is_empty(), "{msgs:?}");
    l
}

/// tile8.png at 2x (256 x 112) with `cells` painted in a colour and everything else transparent.
fn tile8_sheet(cells: &[(usize, [u8; 4])]) -> Vec<u8> {
    rgba_png(256, 112, |x, y| {
        let idx = (y / 16 * 16 + x / 16) as usize;
        cells.iter().find(|(i, _)| *i == idx).map(|(_, c)| *c).unwrap_or([0, 0, 0, 0])
    })
}

// ---------------------------------------------------------------------------------------------
// Round trips
// ---------------------------------------------------------------------------------------------

#[test]
fn example_pack_folder_loads_every_generated_asset() {
    let a = assets();
    let pack = generate(a, 2, &GenerateOptions::default()).unwrap();
    let dir = tmp("example");
    write_pack(&dir, &pack, "Example", "Tester").unwrap();
    let (loader, msgs) = load_dir(a, &dir);
    assert!(errors(&msgs).is_empty(), "{:?}", errors(&msgs));
    let hd = loader.pack();
    assert_eq!(hd.scale, 2);
    assert_eq!(hd.name, "Example");
    assert!(hd.palette.is_some());
    let (mut checked, mut untouched) = (0, 0);
    for (&(class, idx), img) in &pack.images {
        let r = asset_ref(class, idx as usize);
        if !is_present(a, r) {
            continue;
        }
        let mut want = HdImage::from_straight_rgba(img.w, img.h, img.rgba.clone());
        if !class.masked() {
            for p in want.rgba.chunks_exact_mut(4) {
                p[3] = 255;
            }
        }
        let Some(got) = hd.get(r) else {
            // The "not replaced" rule: a generated image within +-2 of the upscaled original.
            let orig = HdPack::upscaled_ega(a, r, 2).unwrap();
            let close = orig.rgba.iter().zip(&want.rgba).all(|(&x, &y)| x.abs_diff(y) <= 2);
            assert!(close, "{class:?} {idx} missing from the loaded pack");
            untouched += 1;
            continue;
        };
        assert_eq!((got.w, got.h), (want.w, want.h), "{class:?} {idx}");
        assert!(got.rgba == want.rgba, "{class:?} {idx}: pixels differ");
        checked += 1;
    }
    eprintln!("example 2x: {checked} assets match, {untouched} equal the original");
    assert!(checked > 3000, "only {checked} assets checked");
    let report = loader.report(a);
    let cov = report.coverage;
    assert_eq!(cov.tile16.replaced, cov.tile16.total);
    assert_eq!(cov.sprites.replaced, cov.sprites.total);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn template_loads_back_with_nothing_replaced() {
    let a = assets();
    let dir = tmp("template");
    let summary = write_template(a, 2, &dir).unwrap();
    assert!(summary.images > 400 && summary.index_rows > 2500, "{summary:?}");
    for f in ["pack.json", "README.txt", "index.csv", "_guides/tile16_grid.png", "tile16m.png", "fonts/1.png"] {
        assert!(dir.join(f).is_file(), "{f} missing");
    }
    let (loader, msgs) = load_dir(a, &dir);
    assert!(errors(&msgs).is_empty(), "{:?}", errors(&msgs));
    assert!(!msgs.iter().any(|m| m.file.starts_with("_guides")));
    assert_eq!(loader.pack().len(), 0);
    let cov = loader.report(a).coverage.total();
    assert_eq!(cov.replaced, 0);
    assert!(cov.total > 2500, "{cov:?}");
    let _ = std::fs::remove_dir_all(&dir);
}

// ---------------------------------------------------------------------------------------------
// PNG variants
// ---------------------------------------------------------------------------------------------

#[test]
fn png_variants_are_normalised_to_rgba() {
    let a = assets();
    let mut l = loader2();
    let sprites = present(AssetClass::Sprite, 6);

    // Indexed with tRNS (masked class): left half red, right half transparent.
    let r = sprites[0];
    let (w, h) = size2(r);
    let data: Vec<u8> = (0..h).flat_map(|_| (0..w).map(move |x| (x < w / 2) as u8)).collect();
    let png = Png { w, h, ct: 3, depth: 8, interlace: false, plte: Some(&[0, 0, 0, 200, 10, 20]), trns: Some(&[0]), data: &data }
        .encode();
    let msgs = l.put_file(a, &canonical_file(r), &png);
    assert!(errors(&msgs).is_empty(), "{msgs:?}");
    let img = l.pack().get(r).expect("indexed sprite");
    assert_eq!(px(img, 0, 0), [200, 10, 20, 255]);
    assert_eq!(px(img, w - 1, h - 1), [0, 0, 0, 0]);

    // 16-bit RGBA: high bytes kept.
    let r = sprites[1];
    let (w, h) = size2(r);
    let data: Vec<u8> = (0..w * h).flat_map(|_| [0x12, 0xff, 0x34, 0x00, 0x56, 0x77, 0x80, 0x01]).collect();
    let png = Png { w, h, ct: 6, depth: 16, interlace: false, plte: None, trns: None, data: &data }.encode();
    let msgs = l.put_file(a, &canonical_file(r), &png);
    assert!(errors(&msgs).is_empty(), "{msgs:?}");
    assert_eq!(px(l.pack().get(r).expect("16-bit sprite"), 1, 1), premul([0x12, 0x34, 0x56, 0x80]));

    // Grey, opaque class.
    let pic = present(AssetClass::Pic, 1)[0];
    let (w, h) = size2(pic);
    let data: Vec<u8> = (0..w * h).map(|i| (i % 200) as u8 + 7).collect();
    let png = Png { w, h, ct: 0, depth: 8, interlace: false, plte: None, trns: None, data: &data }.encode();
    let msgs = l.put_file(a, &canonical_file(pic), &png);
    assert!(errors(&msgs).is_empty(), "{msgs:?}");
    let v = data[3];
    assert_eq!(px(l.pack().get(pic).expect("grey pic"), 3, 0), [v, v, v, 255]);

    // Grey + alpha, masked class.
    let pm = present(AssetClass::PicM, 1)[0];
    let (w, h) = size2(pm);
    let data: Vec<u8> = (0..w * h).flat_map(|_| [100u8, 128]).collect();
    let png = Png { w, h, ct: 4, depth: 8, interlace: false, plte: None, trns: None, data: &data }.encode();
    let msgs = l.put_file(a, &canonical_file(pm), &png);
    assert!(errors(&msgs).is_empty(), "{msgs:?}");
    assert_eq!(px(l.pack().get(pm).expect("grey+alpha picm"), 0, 0), premul([100, 100, 100, 128]));

    // RGB without alpha: an error for a masked class ...
    let r = sprites[2];
    let (w, h) = size2(r);
    let data: Vec<u8> = (0..w * h).flat_map(|i| [i as u8, 50, 60]).collect();
    let png = Png { w, h, ct: 2, depth: 8, interlace: false, plte: None, trns: None, data: &data }.encode();
    let msgs = l.put_file(a, &canonical_file(r), &png);
    assert!(has_code(&msgs, "no-alpha"), "{msgs:?}");
    assert!(msgs[0].text.contains("alpha"));
    assert!(l.pack().get(r).is_none());
    // ... and fine for an opaque one.
    let t = present(AssetClass::Tile16, 8)[7];
    let data: Vec<u8> = (0..32 * 32).flat_map(|i| [i as u8, 50, 60]).collect();
    let png = Png { w: 32, h: 32, ct: 2, depth: 8, interlace: false, plte: None, trns: None, data: &data }.encode();
    let msgs = l.put_file(a, &canonical_file(t), &png);
    assert!(errors(&msgs).is_empty(), "{msgs:?}");
    assert_eq!(px(l.pack().get(t).expect("rgb tile"), 5, 0), [5, 50, 60, 255]);

    // Adam7, single image and a sheet.
    let r = sprites[3];
    let (w, h) = size2(r);
    let data: Vec<u8> = (0..h).flat_map(|y| (0..w).flat_map(move |x| pattern(x, y))).collect();
    let png = Png { w, h, ct: 6, depth: 8, interlace: true, plte: None, trns: None, data: &data }.encode();
    let msgs = l.put_file(a, &canonical_file(r), &png);
    assert!(errors(&msgs).is_empty(), "{msgs:?}");
    let img = l.pack().get(r).expect("interlaced sprite");
    for (x, y) in [(0, 0), (1, 0), (0, 1), (3, 5), (w - 1, h - 1), (w / 2, h / 3)] {
        assert_eq!(px(img, x, y), pattern(x, y), "({x}, {y})");
    }
    let data: Vec<u8> = (0..112u32).flat_map(|y| (0..256u32).flat_map(move |x| pattern(x, y))).collect();
    let png = Png { w: 256, h: 112, ct: 6, depth: 8, interlace: true, plte: None, trns: None, data: &data }.encode();
    let msgs = l.put_file(a, "tile8.png", &png);
    assert!(errors(&msgs).is_empty(), "{msgs:?}");
    assert!(has_code(&msgs, "interlaced"));
    let t8 = l.pack().get(AssetRef::Tile8(17)).expect("interlaced sheet cell");
    // Cell 17 is column 1, row 1: sheet origin (16, 16).
    assert_eq!(px(t8, 2, 3), pattern(18, 19));
}

// ---------------------------------------------------------------------------------------------
// Messages
// ---------------------------------------------------------------------------------------------

#[test]
fn wrong_size_names_the_expected_size() {
    let a = assets();
    let mut l = loader2();
    let r = present(AssetClass::Sprite, 1)[0];
    let (w, h) = size2(r);
    let msgs = l.put_file(a, &canonical_file(r), &solid(w + 1, h, [1, 2, 3, 255]));
    let m = msgs.iter().find(|m| m.code == "wrong-size").expect("wrong-size message");
    assert_eq!(m.severity, Severity::Error);
    assert!(m.text.contains(&format!("{w}x{h} px")), "{}", m.text);
    assert!(l.pack().get(r).is_none());

    // Exactly 3x at scale 2: a hint at the scale in pack.json.
    let (lw, lh) = HdPack::ega_size(a, r).unwrap();
    let msgs = l.put_file(a, &canonical_file(r), &solid(lw * 3, lh * 3, [1, 2, 3, 255]));
    assert!(has_code(&msgs, "scale-multiple"), "{msgs:?}");
    assert!(msgs.iter().any(|m| m.text.contains("\"scale\": 3")), "{msgs:?}");
}

fn image_bytes(img: &HdImage) -> Vec<u8> {
    // Upscaled originals have alpha 0 or 255, so premultiplied equals straight.
    rgba_png(img.w, img.h, |x, y| px(img, x, y))
}

#[test]
fn sprite_margin_accepts_both_sizes() {
    let a = assets();
    let m = 3u32;
    let (mut l, msgs) = PackLoader::begin(a, &format!(r#"{{ "format": 1, "scale": 2, "spriteMargin": {m} }}"#));
    assert!(msgs.is_empty(), "{msgs:?}");
    let sprites = present(AssetClass::Sprite, 6);
    let (w, h) = size2(sprites[0]);
    let (mw, mh) = (w + 4 * m, h + 4 * m);
    assert_eq!(l.pack().sprite_size_with_margin(a, sprites[0]), Some((mw, mh)));

    // Plain size.
    let msgs = l.put_file(a, &canonical_file(sprites[0]), &rgba_png(w, h, pattern));
    assert!(errors(&msgs).is_empty(), "{msgs:?}");
    assert_eq!(l.pack().image_and_margin(a, sprites[0]).map(|(i, k)| (i.w, i.h, k)), Some((w, h, 0)));

    // Margin size.
    let r = sprites[1];
    let (w1, h1) = size2(r);
    let (mw1, mh1) = (w1 + 4 * m, h1 + 4 * m);
    let msgs = l.put_file(a, &canonical_file(r), &rgba_png(mw1, mh1, pattern));
    assert!(errors(&msgs).is_empty(), "{msgs:?}");
    assert_eq!(l.pack().image_and_margin(a, r).map(|(i, k)| (i.w, i.h, k)), Some((mw1, mh1, m)));

    // Any other size: an error naming both valid sizes; the last good image stays.
    for (bw, bh) in [(mw1 + 2, mh1 + 2), (w1 + 2, h1), (w1 + 4 * (m + 1), h1 + 4 * (m + 1))] {
        let msgs = l.put_file(a, &canonical_file(r), &rgba_png(bw, bh, pattern));
        let e = msgs.iter().find(|x| x.code == "wrong-size").unwrap_or_else(|| panic!("{bw}x{bh}: {msgs:?}"));
        assert!(e.text.contains(&format!("{w1}x{h1} px")), "{}", e.text);
        assert!(e.text.contains(&format!("{mw1}x{mh1} px")), "{}", e.text);
        assert_eq!(l.pack().get(r).map(|i| (i.w, i.h)), Some((mw1, mh1)));
    }

    // Not a sprite: the margin size is wrong.
    let pm = present(AssetClass::PicM, 1)[0];
    let (pw, ph) = size2(pm);
    let msgs = l.put_file(a, &canonical_file(pm), &rgba_png(pw + 4 * m, ph + 4 * m, pattern));
    assert!(has_code(&msgs, "wrong-size"), "{msgs:?}");
    assert!(l.pack().get(pm).is_none());

    // The padded upscaled original is "not replaced"; any ink in the margin is a replacement.
    let r = sprites[2];
    let padded = HdPack::upscaled_ega_with_margin(a, r, 2, m).unwrap();
    let msgs = l.put_file(a, &canonical_file(r), &image_bytes(&padded));
    assert!(errors(&msgs).is_empty(), "{msgs:?}");
    assert!(l.pack().get(r).is_none(), "padded original counts as untouched");
    let mut inked = padded.clone();
    inked.rgba[3] = 1; // top-left margin pixel, nearly invisible
    let msgs = l.put_file(a, &canonical_file(r), &rgba_png(inked.w, inked.h, |x, y| px(&inked, x, y)));
    assert!(errors(&msgs).is_empty(), "{msgs:?}");
    assert!(l.pack().get(r).is_some(), "a margin with ink is a replacement");
    // Plain-size upscaled original is still untouched.
    let r = sprites[3];
    let plain = HdPack::upscaled_ega(a, r, 2).unwrap();
    l.put_file(a, &canonical_file(r), &image_bytes(&plain));
    assert!(l.pack().get(r).is_none());

    // Without a margin in pack.json the margin size is an error naming one size only.
    let mut l0 = loader2();
    let msgs = l0.put_file(a, &canonical_file(sprites[1]), &rgba_png(mw1, mh1, pattern));
    let e = msgs.iter().find(|x| x.code == "wrong-size").expect("wrong-size");
    assert!(!e.text.contains("margin"), "{}", e.text);

    // Scale unknown: a first sprite in the margin form tells it.
    let (mut l3, _) = PackLoader::begin(a, &format!(r#"{{ "format": 1, "spriteMargin": {m} }}"#));
    let (lw, lh) = HdPack::ega_size(a, sprites[1]).unwrap();
    let msgs = l3.put_file(a, &canonical_file(sprites[1]), &rgba_png((lw + 2 * m) * 3, (lh + 2 * m) * 3, pattern));
    assert!(errors(&msgs).is_empty(), "{msgs:?}");
    assert_eq!(l3.pack().scale, 3);
    assert_eq!(l3.pack().image_and_margin(a, sprites[1]).map(|(_, k)| k), Some(m));
}

#[test]
fn template_with_sprite_margin_loads_back_with_nothing_replaced() {
    let a = assets();
    let dir = tmp("template-margin");
    let summary = write_template_with_margin(a, 2, 4, &dir).unwrap();
    assert!(summary.images > 400, "{summary:?}");
    let manifest: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(dir.join("pack.json")).unwrap()).unwrap();
    assert_eq!(manifest["spriteMargin"], 4);
    let readme = std::fs::read_to_string(dir.join("README.txt")).unwrap();
    assert!(readme.contains("\"spriteMargin\": 4"), "{readme}");
    let r = present(AssetClass::Sprite, 1)[0];
    let (w, h) = size2(r);
    let (dec_w, dec_h) = {
        let bytes = std::fs::read(dir.join(canonical_file(r))).unwrap();
        let d = png::Decoder::new(std::io::Cursor::new(&bytes[..])).read_info().unwrap();
        (d.info().width, d.info().height)
    };
    assert_eq!((dec_w, dec_h), (w + 16, h + 16), "sprite exported with the margin");
    let (loader, msgs) = load_dir(a, &dir);
    assert!(errors(&msgs).is_empty(), "{:?}", errors(&msgs));
    assert_eq!(loader.pack().sprite_margin, 4);
    assert_eq!(loader.pack().len(), 0);
    assert!(write_template_with_margin(a, 2, 17, &dir).is_err());
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn out_of_range_id_hints_at_chunk_numbers() {
    let a = assets();
    let mut l = loader2();
    let msgs = l.put_file(a, "sprites/0530.png", &solid(4, 4, [0; 4]));
    assert_eq!(msgs.len(), 1, "{msgs:?}");
    assert_eq!(msgs[0].code, "out-of-range");
    assert!(msgs[0].text.contains("tile16/0007.png"), "{}", msgs[0].text);
}

#[test]
fn duplicate_ids_keep_the_first_file() {
    let a = assets();
    let mut l = loader2();
    let r = present(AssetClass::Sprite, 1)[0];
    let (w, h) = size2(r);
    let first = canonical_file(r);
    let second = first.replace(".png", "_run1.png");
    assert!(errors(&l.put_file(a, &first, &solid(w, h, [10, 20, 30, 255]))).is_empty());
    let msgs = l.put_file(a, &second, &solid(w, h, [90, 90, 90, 255]));
    assert!(has_code(&msgs, "duplicate"), "{msgs:?}");
    assert_eq!(px(l.pack().get(r).unwrap(), 0, 0), [10, 20, 30, 255]);
    // Removing the owner tells about the skipped file; saving it again loads it.
    let msgs = l.remove_file(a, &first);
    assert!(msgs.iter().any(|m| m.file == second), "{msgs:?}");
    assert!(l.pack().get(r).is_none());
    assert!(errors(&l.put_file(a, &second, &solid(w, h, [90, 90, 90, 255]))).is_empty());
    assert_eq!(px(l.pack().get(r).unwrap(), 0, 0), [90, 90, 90, 255]);
    // Duplicate sheets under alias names.
    assert!(errors(&l.put_file(a, "tile8.png", &tile8_sheet(&[(1, [1, 1, 1, 255])]))).is_empty());
    assert!(has_code(&l.put_file(a, "tiles8.png", &tile8_sheet(&[])), "duplicate"));
}

#[test]
fn not_replaceable_assets_get_an_info() {
    let a = assets();
    let mut l = loader2();
    for f in ["fonts/2.png", "pics/100.png", "pics/098_x.png"] {
        let msgs = l.put_file(a, f, &solid(4, 4, [1, 2, 3, 255]));
        assert_eq!(msgs.len(), 1, "{f}: {msgs:?}");
        assert_eq!((msgs[0].severity, msgs[0].code.as_str()), (Severity::Info, "not-replaceable"), "{f}");
    }
    assert!(l.pack().is_empty());
}

#[test]
fn untouched_and_transparent_images_are_not_replacements() {
    let a = assets();
    let mut l = loader2();
    for class in AssetClass::ALL {
        let r = present(class, 1)[0];
        let orig = HdPack::upscaled_ega(a, r, 2).unwrap();
        // Straight from premultiplied (originals are 0 or 255 alpha), nudged by +-2.
        let png = rgba_png(orig.w, orig.h, |x, y| {
            let mut p = px(&orig, x, y);
            if p[3] == 255 {
                p[0] = p[0].saturating_add(2);
                p[2] = p[2].saturating_sub(2);
            }
            p
        });
        let name = canonical_file(r);
        if matches!(class, AssetClass::Tile16 | AssetClass::Tile16M | AssetClass::Tile8 | AssetClass::Tile8M) {
            // Single tiles too: tile16/NNNN.png and friends.
            assert!(name.contains('/'), "{name}");
        }
        let msgs = l.put_file(a, &name, &png);
        assert!(msgs.is_empty(), "{name}: {msgs:?}");
        assert!(l.pack().get(r).is_none(), "{name}");
        let msgs = l.put_file(a, &name, &solid(orig.w, orig.h, [0, 0, 0, 0]));
        assert!(msgs.is_empty(), "{name}: {msgs:?}");
        assert!(l.pack().get(r).is_none(), "{name}");
    }
}

#[test]
fn single_tile_overrides_sheet_cell_in_both_orders() {
    let a = assets();
    let sheet_c = [200, 0, 0, 255];
    let single_c = [0, 0, 200, 255];
    let sheet = tile8_sheet(&[(5, sheet_c), (6, sheet_c)]);
    let single = solid(16, 16, single_c);
    let r = AssetRef::Tile8(5);
    for sheet_first in [true, false] {
        let mut l = loader2();
        if sheet_first {
            assert!(errors(&l.put_file(a, "tile8.png", &sheet)).is_empty());
            assert!(errors(&l.put_file(a, "tile8/005.png", &single)).is_empty());
        } else {
            assert!(errors(&l.put_file(a, "tile8/005.png", &single)).is_empty());
            assert!(errors(&l.put_file(a, "tile8.png", &sheet)).is_empty());
        }
        assert_eq!(px(l.pack().get(r).unwrap(), 0, 0), single_c, "sheet_first={sheet_first}");
        assert_eq!(px(l.pack().get(AssetRef::Tile8(6)).unwrap(), 0, 0), sheet_c);
        // Re-saving the sheet does not uncover the cell.
        l.put_file(a, "tile8.png", &sheet);
        assert_eq!(px(l.pack().get(r).unwrap(), 0, 0), single_c);
        // Removing the single file restores the sheet cell.
        assert!(l.remove_file(a, "tile8/005.png").is_empty());
        assert_eq!(px(l.pack().get(r).unwrap(), 0, 0), sheet_c, "sheet_first={sheet_first}");
        // Removing the sheet drops its cells.
        l.remove_file(a, "tile8.png");
        assert!(l.pack().get(r).is_none() && l.pack().get(AssetRef::Tile8(6)).is_none());
    }
}

#[test]
fn bad_update_keeps_the_last_good_image() {
    let a = assets();
    let mut l = loader2();
    let r = present(AssetClass::Sprite, 1)[0];
    let (w, h) = size2(r);
    let f = canonical_file(r);
    assert!(errors(&l.put_file(a, &f, &solid(w, h, [10, 20, 30, 255]))).is_empty());
    for (bad, code) in [
        (b"not a png".to_vec(), "png-error"),
        (solid(w + 2, h, [1, 1, 1, 255]), "wrong-size"),
        (rgba_png(w, h, |_, _| [9, 9, 9, 255])[..60].to_vec(), "png-error"),
    ] {
        let msgs = l.put_file(a, &f, &bad);
        assert!(has_code(&msgs, code), "{msgs:?}");
        assert_eq!(px(l.pack().get(r).unwrap(), 0, 0), [10, 20, 30, 255], "{code}");
    }
    // The current messages are those of the last update only.
    assert_eq!(l.messages().len(), 1);
    // Sheets too.
    assert!(errors(&l.put_file(a, "tile8.png", &tile8_sheet(&[(3, [7, 8, 9, 255])]))).is_empty());
    assert!(has_code(&l.put_file(a, "tile8.png", &solid(100, 100, [0; 4])), "wrong-size"));
    assert_eq!(px(l.pack().get(AssetRef::Tile8(3)).unwrap(), 1, 1), [7, 8, 9, 255]);
    // Good updates clear the errors.
    assert!(errors(&l.put_file(a, "tile8.png", &tile8_sheet(&[(3, [7, 8, 9, 255])]))).is_empty());
    assert!(errors(&l.put_file(a, &f, &solid(w, h, [40, 50, 60, 255]))).is_empty());
    assert!(!l.has_errors(), "{:?}", l.messages());
}

#[test]
fn ignored_files_produce_no_messages() {
    let a = assets();
    let mut l = loader2();
    for f in [
        "_guides/tile16_grid.png",
        ".DS_Store",
        "__MACOSX/sprites/._0130.png",
        "README.txt",
        "index.csv",
        "sprites/_old.png",
        "sprites/.hidden.png",
        "notes.md",
        "MyPack/_guides/tile8_grid.png",
    ] {
        assert!(l.put_file(a, f, b"whatever").is_empty(), "{f}");
    }
    assert!(l.messages().is_empty(), "{:?}", l.messages());
    // A PNG the format does not know is reported once.
    let msgs = l.put_file(a, "extras/1.png", &solid(2, 2, [0; 4]));
    assert!(has_code(&msgs, "unknown-file"), "{msgs:?}");
}

#[test]
fn load_dir_finds_a_nested_root_and_skips_ignored_files() {
    let a = assets();
    let outer = tmp("nested");
    let root = outer.join("My Pack");
    std::fs::create_dir_all(root.join("sprites")).unwrap();
    std::fs::create_dir_all(root.join("_guides")).unwrap();
    std::fs::write(root.join("pack.json"), r#"{"format":1,"name":"Nested","author":"N","scale":2}"#).unwrap();
    let r = present(AssetClass::Sprite, 1)[0];
    let (w, h) = size2(r);
    std::fs::write(root.join(canonical_file(r)), rgba_png(w, h, pattern)).unwrap();
    std::fs::write(root.join("_guides/x.png"), b"junk").unwrap();
    std::fs::write(root.join("README.txt"), b"hello").unwrap();
    let (loader, msgs) = load_dir(a, &outer);
    assert!(msgs.is_empty(), "{msgs:?}");
    assert_eq!(loader.pack().name, "Nested");
    assert_eq!(px(loader.pack().get(r).unwrap(), 2, 1), pattern(2, 1));
    let _ = std::fs::remove_dir_all(&outer);
}

// ---------------------------------------------------------------------------------------------
// Manifest
// ---------------------------------------------------------------------------------------------

#[test]
fn manifest_errors() {
    let a = assets();
    let one = |text: &str| PackLoader::begin(a, text);

    let (mut l, msgs) = one(r#"{"format":2,"scale":2}"#);
    assert!(has_code(&msgs, "manifest-newer"));
    let r = present(AssetClass::Sprite, 1)[0];
    let (w, h) = size2(r);
    l.put_file(a, &canonical_file(r), &rgba_png(w, h, pattern));
    assert!(l.pack().is_empty(), "a newer format loads nothing");

    for (text, code) in [
        (r#"{"format":1,"scale":7}"#, "manifest-scale"),
        (r#"{"format":1,"scale":1}"#, "manifest-scale"),
        (r#"{"format":1,"scale":2.5}"#, "manifest-scale"),
        (r##"{"format":1,"scale":2,"palette":["#000000"]}"##, "manifest-palette"),
        (r#"{"format":1,"scale":2,"palette":"red"}"#, "manifest-palette"),
        (r#"{"format":0,"scale":2}"#, "manifest-format"),
        (r#"{"format":1,"scale":2,"spriteMargin":17}"#, "sprite-margin"),
        (r#"{"format":1,"scale":2,"spriteMargin":-1}"#, "sprite-margin"),
        (r#"{"format":1,"scale":2,"spriteMargin":2.5}"#, "sprite-margin"),
        ("{ \"format\": 1, \"scale\": 2,, }", "manifest-syntax"),
        ("[1,2]", "manifest-syntax"),
    ] {
        let (_, msgs) = one(text);
        assert!(has_code(&msgs, code), "{text}: {msgs:?}");
    }
    let (l, msgs) = one(r#"{"format":1,"scale":2,"spriteMargin":17}"#);
    assert_eq!(errors(&msgs).len(), 1, "{msgs:?}");
    assert_eq!(l.pack().sprite_margin, 0);
    for m in [0u32, 4, 16] {
        let (l, msgs) = one(&format!(r#"{{"format":1,"scale":2,"spriteMargin":{m}}}"#));
        assert!(msgs.is_empty(), "{m}: {msgs:?}");
        assert_eq!(l.pack().sprite_margin, m);
    }

    let pal: Vec<String> = (0..16).map(|i| format!("#{:02x}{:02x}{:02X}", i * 16, 255 - i, i)).collect();
    let text = serde_json::json!({ "format": 1, "scale": 3, "palette": pal, "name": "P", "author": "Q" }).to_string();
    let (l, msgs) = one(&text);
    assert!(msgs.is_empty(), "{msgs:?}");
    let p = l.pack().palette.expect("palette");
    assert_eq!(p[2], [32, 253, 2]);
    assert_eq!(l.pack().scale, 3);

    // No scale: taken from the first image.
    let (mut l, msgs) = one(r#"{"format":1}"#);
    assert!(has_code(&msgs, "scale-inferred"));
    let (lw, lh) = HdPack::ega_size(a, r).unwrap();
    let msgs = l.put_file(a, &canonical_file(r), &rgba_png(lw * 3, lh * 3, pattern));
    assert!(errors(&msgs).is_empty(), "{msgs:?}");
    assert_eq!(l.pack().scale, 3);
    assert!(l.pack().get(r).is_some());
}

// ---------------------------------------------------------------------------------------------
// Report
// ---------------------------------------------------------------------------------------------

#[test]
fn report_serialises_and_caps_messages() {
    let a = assets();
    let mut l = loader2();
    let r = present(AssetClass::Sprite, 1)[0];
    let (w, h) = size2(r);
    l.put_file(a, &canonical_file(r), &rgba_png(w, h, pattern));
    for i in 0..250 {
        l.put_file(a, &format!("junk{i}.png"), b"x");
    }
    let report = l.report(a);
    assert_eq!(report.messages.len(), MESSAGE_CAP);
    assert!(report.messages.last().unwrap().text.contains("51 more"), "{:?}", report.messages.last());
    assert_eq!(report.coverage.sprites.replaced, 1);
    assert_eq!(report.decoded_bytes, (w * h * 4) as usize);

    let j: serde_json::Value = serde_json::to_value(&report).unwrap();
    for k in ["name", "author", "scale", "coverage", "decodedBytes", "messages"] {
        assert!(j.get(k).is_some(), "missing {k}: {j}");
    }
    for k in ["tile16", "tile16m", "tile8", "tile8m", "sprites", "pics", "picm", "fonts"] {
        assert!(j["coverage"][k]["replaced"].is_u64() && j["coverage"][k]["total"].is_u64(), "{k}");
    }
    assert_eq!(j["coverage"]["fonts"]["total"], 2, "fonts 0 and 1 count; font 2 is not replaceable");
    let m = &j["messages"][0];
    assert_eq!(m["severity"], "warning");
    for k in ["code", "file", "text"] {
        assert!(m[k].is_string(), "{m}");
    }
}
