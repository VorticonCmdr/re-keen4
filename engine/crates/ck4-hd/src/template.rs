//! Template export: the nearest-upscaled originals in pack layout, ready to paint over.
//!
//! ```text
//! pack.json  README.txt  index.csv
//! tile16.png tile16m.png tile8.png tile8m.png        (sheets)
//! sprites/NNNN.png pics/NNN.png picm/N.png fonts/N.png
//! _guides/<sheet>_grid.png                           (cell borders, numbers, hatched absent cells)
//! ```
//!
//! Every image equals [`HdPack::upscaled_ega`] (sprites padded with a transparent margin when
//! the template has a sprite margin), so loading the template back replaces nothing.

use std::fmt::Write as _;
use std::path::Path;

use ck4_formats::Keen4Assets;
use ck4_sim::hd::{AssetRef, HdImage, HdPack, HD_MAX_SCALE, HD_MAX_SPRITE_MARGIN, HD_MIN_SCALE};

use crate::loader::{asset_ref, canonical_file, chunk_of, class_count, is_present, not_replaceable};
use crate::packdir::{asset_file_name, sheet_layout, write_png};
use crate::{AssetClass, RgbaImage};

/// What [`write_template`] wrote.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TemplateSummary {
    /// Image files (sheets and single images), not counting guides.
    pub images: usize,
    /// Rows in `index.csv`.
    pub index_rows: usize,
}

/// Straight RGBA from a premultiplied image.
fn straight(img: &HdImage) -> RgbaImage {
    let mut rgba = img.rgba.clone();
    for p in rgba.chunks_exact_mut(4) {
        let a = p[3] as u32;
        if a != 0 && a != 255 {
            for c in &mut p[..3] {
                *c = ((*c as u32 * 255 + a / 2) / a).min(255) as u8;
            }
        }
    }
    RgbaImage { w: img.w, h: img.h, rgba }
}

/// The sheet of a tile class built from the upscaled originals.
pub fn template_sheet(assets: &Keen4Assets, class: AssetClass, scale: usize) -> Option<RgbaImage> {
    let (cols, rows, cell) = sheet_layout(class)?;
    let cs = cell * scale as u32;
    let mut sheet = RgbaImage::new(cols * cs, rows * cs);
    for idx in 0..class_count(class).min((cols * rows) as usize) {
        let r = asset_ref(class, idx);
        if let Some(img) = HdPack::upscaled_ega(assets, r, scale) {
            sheet.blit(&straight(&img), (idx as u32 % cols) * cs, (idx as u32 / cols) * cs);
        }
    }
    Some(sheet)
}

/// Writes a template pack folder. Existing files of the same names are overwritten.
pub fn write_template(assets: &Keen4Assets, scale: usize, dir: &Path) -> Result<TemplateSummary, String> {
    write_template_with_margin(assets, scale, 0, dir)
}

/// As [`write_template`] with `"spriteMargin": sprite_margin` in `pack.json`: every sprite is
/// exported with a transparent border of that many original pixels on each side.
pub fn write_template_with_margin(
    assets: &Keen4Assets,
    scale: usize,
    sprite_margin: u32,
    dir: &Path,
) -> Result<TemplateSummary, String> {
    if !(HD_MIN_SCALE..=HD_MAX_SCALE).contains(&scale) {
        return Err(format!("scale must be {HD_MIN_SCALE} to {HD_MAX_SCALE} (got {scale})"));
    }
    if sprite_margin > HD_MAX_SPRITE_MARGIN {
        return Err(format!("sprite margin must be 0 to {HD_MAX_SPRITE_MARGIN} (got {sprite_margin})"));
    }
    std::fs::create_dir_all(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    let mut summary = TemplateSummary::default();
    let mut manifest = serde_json::json!({ "format": 1, "name": "My HD pack", "author": "", "scale": scale });
    if sprite_margin > 0 {
        manifest["spriteMargin"] = serde_json::json!(sprite_margin);
    }
    let mut text = serde_json::to_string_pretty(&manifest).expect("pack.json serialises");
    text.push('\n');
    std::fs::write(dir.join("pack.json"), text).map_err(|e| format!("pack.json: {e}"))?;

    for class in [AssetClass::Tile16, AssetClass::Tile16M, AssetClass::Tile8, AssetClass::Tile8M] {
        let sheet = template_sheet(assets, class, scale).expect("tile class");
        write_png(&dir.join(format!("{}.png", class.name())), &sheet)?;
        summary.images += 1;
        let guide = grid_guide(assets, class, scale);
        write_png(&dir.join("_guides").join(format!("{}_grid.png", class.name())), &guide)?;
    }

    let mut singles: Vec<(String, RgbaImage)> = Vec::new();
    for class in [AssetClass::Sprite, AssetClass::Pic, AssetClass::PicM, AssetClass::Font] {
        for idx in 0..class_count(class) {
            let r = asset_ref(class, idx);
            if !is_present(assets, r) {
                continue;
            }
            let margin = if class == AssetClass::Sprite { sprite_margin } else { 0 };
            let img = HdPack::upscaled_ega_with_margin(assets, r, scale, margin);
            if let (Some(img), Some(name)) = (img, asset_file_name(class, idx as u16)) {
                singles.push((name, straight(&img)));
            }
        }
    }
    let threads = std::thread::available_parallelism().map(|n| n.get()).unwrap_or(1).clamp(1, 16);
    let next = std::sync::atomic::AtomicUsize::new(0);
    let errors: Vec<String> = std::thread::scope(|scope| {
        let hs: Vec<_> = (0..threads)
            .map(|_| {
                scope.spawn(|| {
                    let mut errs = Vec::new();
                    loop {
                        let j = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                        let Some((rel, img)) = singles.get(j) else { break };
                        if let Err(e) = write_png(&dir.join(rel), img) {
                            errs.push(e);
                        }
                    }
                    errs
                })
            })
            .collect();
        hs.into_iter().flat_map(|h| h.join().expect("writer thread panicked")).collect()
    });
    if let Some(e) = errors.first() {
        return Err(e.clone());
    }
    summary.images += singles.len();

    let csv = index_csv(assets, scale);
    summary.index_rows = csv.lines().count().saturating_sub(1);
    std::fs::write(dir.join("index.csv"), csv).map_err(|e| format!("index.csv: {e}"))?;
    std::fs::write(dir.join("README.txt"), readme(scale, sprite_margin)).map_err(|e| format!("README.txt: {e}"))?;
    Ok(summary)
}

/// `README.txt` for a template at `scale` with `sprite_margin` (original pixels).
pub fn readme(scale: usize, sprite_margin: u32) -> String {
    let s = scale;
    let m = sprite_margin;
    let margin_text = if m > 0 {
        format!(
            "- Sprites: pack.json has \"spriteMargin\": {m}, so every sprite here has a transparent border of
  {m} original pixels ({mp} px) on each side. Paint outlines, glow or shadow into it; the sprite
  is drawn {m} pixels up and left of its original box and the border is clipped only by the screen.
  A sprite may also be the original size (no border). Keep the border transparent where nothing
  should show.",
            mp = m as usize * s
        )
    } else {
        "- Sprites: add \"spriteMargin\": M (1 to 16) to pack.json to let sprites be (w + 2M) x (h + 2M)
  original pixels, drawn M pixels up and left: room for outlines, glow or shadow outside the
  original box (template --sprite-margin M exports them padded).".to_string()
    };
    format!(
        "Keen 4 HD graphics pack template, scale {s}
=========================================
Paint over the images here; every file is optional. pack.json sets the name, author and
\"scale\": {s} (every image is exactly {s} times the original size).

Sheets (cells left to right, then top to bottom, numbered from 0):
  tile16.png   18 x 72 cells of {t16}x{t16} px   background tiles 0..1295
  tile16m.png  18 x 162 cells of {t16}x{t16} px  foreground tiles 0..2915 (alpha = transparency)
  tile8.png    16 x 7 cells of {t8}x{t8} px      tile8m.png  16 x 2 cells (alpha)
Single files: sprites/0130.png  pics/103.png  picm/0.png  fonts/0.png  fonts/1.png, and
  tile16/0123.png (also tile16m/, tile8/, tile8m/) to override one sheet cell.
  A name may continue after the number: sprites/0130_run1.png.
Numbers are class indices; index.csv lists every asset with its EGAGRAPH chunk, file or
sheet cell and pixel rectangle, original size, sprite origin and hitbox (EGA pixels) and
the animation chain of tiles. _guides/ has grid overlays (absent cells hatched).

Rules
- Keep sizes exact. Masked classes (tile16m, tile8m, sprites, picm, fonts) need alpha.
- A cell or file left untouched or erased (fully transparent) brings the original back.
{margin_text}
- Fonts: 16x16 grid, cells {fw} px wide x font height ({f0} and {f1} px); glyphs left-aligned,
  alpha = coverage, white; the game tints them when drawing.
- Pictures 97 and 104..109 must keep their flat panel colour at the edges: the engine
  draws flat boxes in that colour next to them.
- Font 2 and pictures 98..102 (intro effects) cannot be replaced in this version.

Try it: put this folder under build/hdpacks/ and run npm run dev (web/) for live reload;
saving a PNG updates the running game. F2 flips EGA/HD, Shift+F2 toggles the split view.
Check a pack: npm run hdpack -- validate <this folder> --game ../game
",
        t16 = 16 * s,
        t8 = 8 * s,
        fw = 16 * s,
        f0 = 10 * s,
        f1 = 7 * s,
    )
}

fn px_units(v: i16) -> String {
    let f = v as f64 / 16.0;
    if f.fract() == 0.0 {
        format!("{}", f as i64)
    } else {
        format!("{f}")
    }
}

/// `index.csv`: one row per replaceable asset that exists in the game data.
pub fn index_csv(assets: &Keen4Assets, scale: usize) -> String {
    let s = scale as u32;
    let mut out = String::from(
        "class,index,chunk,file,sheet,col,row,x,y,w,h,orig_w,orig_h,origin_x,origin_y,hit_left,hit_top,hit_right,hit_bottom,anim_next,anim_delay,flags\n",
    );
    let ti = &assets.maps.tile_info;
    for class in AssetClass::ALL {
        for idx in 0..class_count(class) {
            let r = asset_ref(class, idx);
            if not_replaceable(r) {
                continue;
            }
            let Some((ow, oh)) = HdPack::ega_size(assets, r) else { continue };
            let mut flags = Vec::new();
            if !is_present(assets, r) {
                flags.push("absent");
            }
            if class.masked() {
                flags.push("masked");
            }
            let (file, sheet, col, row, x, y) = match sheet_layout(class) {
                Some((cols, _, cell)) => {
                    let (c, rw) = (idx as u32 % cols, idx as u32 / cols);
                    let cs = cell * s;
                    (canonical_file(r), format!("{}.png", class.name()), c.to_string(), rw.to_string(), c * cs, rw * cs)
                }
                None => (canonical_file(r), String::new(), String::new(), String::new(), 0, 0),
            };
            let (mut org, mut hit) = (String::from(","), String::from(",,,"));
            if let AssetRef::Sprite(i) = r {
                if let Some(Some(spr)) = assets.ega.sprites.get(i as usize) {
                    let m = &spr.meta;
                    org = format!("{},{}", px_units(m.orgx), px_units(m.orgy));
                    hit = format!("{},{},{},{}", px_units(m.xl), px_units(m.yl), px_units(m.xh), px_units(m.yh));
                }
            }
            let anim = match r {
                AssetRef::Tile16(i) => anim_cols(&ti.bg_anim, &ti.bg_speed, i as usize),
                AssetRef::Tile16M(i) => anim_cols(&ti.fg_anim, &ti.fg_speed, i as usize),
                _ => String::from(","),
            };
            let _ = writeln!(
                out,
                "{},{idx},{},{file},{sheet},{col},{row},{x},{y},{},{},{ow},{oh},{org},{hit},{anim},{}",
                class.name(),
                chunk_of(r),
                ow * s,
                oh * s,
                flags.join(";")
            );
        }
    }
    out
}

fn anim_cols(anim: &[i8], speed: &[u8], i: usize) -> String {
    match anim.get(i).copied() {
        Some(step) if step != 0 => {
            format!("{},{}", i as isize + step as isize, speed.get(i).copied().unwrap_or(0))
        }
        _ => String::from(","),
    }
}

/// 3x5 digit glyphs, one row per `u8` (bits 2..0 = left..right).
const DIGITS: [[u8; 5]; 10] = [
    [7, 5, 5, 5, 7],
    [2, 6, 2, 2, 7],
    [7, 1, 7, 4, 7],
    [7, 1, 3, 1, 7],
    [5, 5, 7, 1, 1],
    [7, 4, 7, 1, 7],
    [7, 4, 7, 5, 7],
    [7, 1, 1, 2, 2],
    [7, 5, 7, 5, 7],
    [7, 5, 7, 1, 7],
];

fn put(img: &mut RgbaImage, x: u32, y: u32, c: [u8; 4]) {
    if x < img.w && y < img.h {
        let i = (y as usize * img.w as usize + x as usize) * 4;
        img.rgba[i..i + 4].copy_from_slice(&c);
    }
}

/// Transparent overlay for a sheet: cell borders, cell numbers and hatched absent cells.
pub fn grid_guide(assets: &Keen4Assets, class: AssetClass, scale: usize) -> RgbaImage {
    let (cols, rows, cell) = sheet_layout(class).expect("tile class");
    let cs = cell * scale as u32;
    let mut img = RgbaImage::new(cols * cs, rows * cs);
    let border = [0, 220, 255, 170];
    let hatch = [255, 40, 40, 110];
    let k = (scale as u32 / 2).max(1);
    for idx in 0..cols * rows {
        let (x0, y0) = ((idx % cols) * cs, (idx / cols) * cs);
        let present = (idx as usize) < class_count(class) && is_present(assets, asset_ref(class, idx as usize));
        for d in 0..cs {
            put(&mut img, x0 + d, y0, border);
            put(&mut img, x0, y0 + d, border);
            put(&mut img, x0 + d, y0 + cs - 1, border);
            put(&mut img, x0 + cs - 1, y0 + d, border);
        }
        if !present {
            let period = 4 * scale as u32;
            for y in 1..cs - 1 {
                for x in 1..cs - 1 {
                    if (x + y) % period == 0 {
                        put(&mut img, x0 + x, y0 + y, hatch);
                    }
                }
            }
        }
        // Cell number on a dark backing box.
        let digits: Vec<usize> = idx.to_string().bytes().map(|b| (b - b'0') as usize).collect();
        let (bw, bh) = ((digits.len() as u32 * 4 + 1) * k, 7 * k);
        if bw + 2 > cs {
            continue;
        }
        for y in 0..bh {
            for x in 0..bw {
                put(&mut img, x0 + 1 + x, y0 + 1 + y, [0, 0, 0, 150]);
            }
        }
        for (n, &dg) in digits.iter().enumerate() {
            for (gy, bits) in DIGITS[dg].iter().enumerate() {
                for gx in 0..3u32 {
                    if bits & (4 >> gx) != 0 {
                        for yy in 0..k {
                            for xx in 0..k {
                                let px = x0 + 1 + (1 + n as u32 * 4 + gx) * k + xx;
                                let py = y0 + 1 + (1 + gy as u32) * k + yy;
                                put(&mut img, px, py, [255, 255, 120, 255]);
                            }
                        }
                    }
                }
            }
        }
    }
    img
}
