//! Writes a pack folder in the format of the HD pack plan:
//!
//! ```text
//! pack.json     { "format": 1, "name", "author", "scale", "palette": ["#rrggbb" x 16] }
//! tile16.png    18 x 72 cells of 16S      tile16m.png  18 x 162 cells
//! tile8.png     16 x 7 cells of 8S        tile8m.png   16 x 2 cells
//! sprites/NNNN.png  pics/NNN.png  picm/N.png  fonts/N.png
//! ```

use std::path::Path;

use serde::Serialize;

use crate::example::ExamplePack;
use crate::{AssetClass, RgbaImage};

/// Sheet layout of a tile class: (columns, rows, cell size in EGA pixels).
pub fn sheet_layout(class: AssetClass) -> Option<(u32, u32, u32)> {
    match class {
        AssetClass::Tile16 => Some((18, 72, 16)),
        AssetClass::Tile16M => Some((18, 162, 16)),
        AssetClass::Tile8 => Some((16, 7, 8)),
        AssetClass::Tile8M => Some((16, 2, 8)),
        _ => None,
    }
}

/// File name (relative to the pack root) of a single-image asset.
pub fn asset_file_name(class: AssetClass, idx: u16) -> Option<String> {
    match class {
        AssetClass::Sprite => Some(format!("sprites/{idx:04}.png")),
        AssetClass::Pic => Some(format!("pics/{idx:03}.png")),
        AssetClass::PicM => Some(format!("picm/{idx}.png")),
        AssetClass::Font => Some(format!("fonts/{idx}.png")),
        _ => None,
    }
}

#[derive(Serialize)]
struct PackJson<'a> {
    format: u32,
    name: &'a str,
    author: &'a str,
    scale: usize,
    palette: Vec<String>,
}

/// `pack.json` contents.
pub fn pack_json(name: &str, author: &str, scale: usize, palette: &[[u8; 3]; 16]) -> String {
    let j = PackJson {
        format: 1,
        name,
        author,
        scale,
        palette: palette.iter().map(|c| format!("#{:02x}{:02x}{:02x}", c[0], c[1], c[2])).collect(),
    };
    let mut s = serde_json::to_string_pretty(&j).expect("pack.json serialises");
    s.push('\n');
    s
}

/// Assembles a tile sheet; absent tiles are fully transparent cells.
pub fn build_sheet(pack: &ExamplePack, class: AssetClass) -> Option<RgbaImage> {
    let (cols, rows, cell) = sheet_layout(class)?;
    let cs = cell * pack.scale as u32;
    let mut sheet = RgbaImage::new(cols * cs, rows * cs);
    for (&(c, idx), img) in pack.images.range((class, 0)..=(class, u16::MAX)) {
        debug_assert_eq!(c, class);
        let idx = idx as u32;
        if idx >= cols * rows {
            continue;
        }
        sheet.blit(img, (idx % cols) * cs, (idx / cols) * cs);
    }
    Some(sheet)
}

/// Gives every alpha-0 pixel the colour of the nearest pixel with alpha > 0 in the
/// same row (ties to the left; black when the row is empty), so paint tools that
/// ignore alpha do not pull black into edges.
pub fn bleed_transparent_rows(img: &mut RgbaImage) {
    let w = img.w as usize;
    let mut left: Vec<Option<usize>> = vec![None; w];
    for y in 0..img.h as usize {
        let row = &mut img.rgba[y * w * 4..(y + 1) * w * 4];
        let mut last = None;
        for x in 0..w {
            if row[x * 4 + 3] != 0 {
                last = Some(x);
            }
            left[x] = last;
        }
        let mut right = None;
        for x in (0..w).rev() {
            if row[x * 4 + 3] != 0 {
                right = Some(x);
                continue;
            }
            let src = match (left[x], right) {
                (Some(l), Some(r)) => Some(if x - l <= r - x { l } else { r }),
                (Some(l), None) => Some(l),
                (None, Some(r)) => Some(r),
                (None, None) => None,
            };
            let rgb = src.map(|s| [row[s * 4], row[s * 4 + 1], row[s * 4 + 2]]).unwrap_or([0; 3]);
            row[x * 4..x * 4 + 3].copy_from_slice(&rgb);
        }
    }
}

/// Encodes RGBA8 with fast compression.
pub fn encode_png(img: &RgbaImage) -> Result<Vec<u8>, String> {
    let mut out = Vec::new();
    {
        let mut enc = png::Encoder::new(&mut out, img.w, img.h);
        enc.set_color(png::ColorType::Rgba);
        enc.set_depth(png::BitDepth::Eight);
        enc.set_compression(png::Compression::Fast);
        let mut writer = enc.write_header().map_err(|e| e.to_string())?;
        writer.write_image_data(&img.rgba).map_err(|e| e.to_string())?;
        writer.finish().map_err(|e| e.to_string())?;
    }
    Ok(out)
}

/// Decodes a PNG into RGBA8 (used by tests and tools; accepts RGBA8 and RGB8 only).
pub fn decode_png(bytes: &[u8]) -> Result<RgbaImage, String> {
    let mut dec = png::Decoder::new(std::io::Cursor::new(bytes));
    dec.set_transformations(png::Transformations::EXPAND | png::Transformations::STRIP_16);
    let mut reader = dec.read_info().map_err(|e| e.to_string())?;
    let mut buf = vec![0; reader.output_buffer_size().ok_or("png too large")?];
    let info = reader.next_frame(&mut buf).map_err(|e| e.to_string())?;
    let (w, h) = (info.width, info.height);
    let data = &buf[..info.buffer_size()];
    let rgba = match info.color_type {
        png::ColorType::Rgba => data.to_vec(),
        png::ColorType::Rgb => data.chunks_exact(3).flat_map(|c| [c[0], c[1], c[2], 255]).collect(),
        other => return Err(format!("unsupported PNG colour type {other:?}")),
    };
    Ok(RgbaImage { w, h, rgba })
}

/// Writes one PNG file, bleeding colour into fully transparent pixels first.
pub fn write_png(path: &Path, img: &RgbaImage) -> Result<(), String> {
    let mut img = img.clone();
    bleed_transparent_rows(&mut img);
    let bytes = encode_png(&img)?;
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).map_err(|e| format!("{}: {e}", parent.display()))?;
    }
    std::fs::write(path, bytes).map_err(|e| format!("{}: {e}", path.display()))
}

/// Writes the whole pack folder. Existing files of the same names are overwritten;
/// other files in the folder are left alone.
pub fn write_pack(dir: &Path, pack: &ExamplePack, name: &str, author: &str) -> Result<usize, String> {
    std::fs::create_dir_all(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    std::fs::write(dir.join("pack.json"), pack_json(name, author, pack.scale, &pack.palette))
        .map_err(|e| format!("pack.json: {e}"))?;
    let mut files = 1;
    let mut jobs: Vec<(String, RgbaImage)> = Vec::new();
    for class in [AssetClass::Tile16, AssetClass::Tile16M, AssetClass::Tile8, AssetClass::Tile8M] {
        if pack.images.range((class, 0)..=(class, u16::MAX)).next().is_none() {
            continue;
        }
        if let Some(sheet) = build_sheet(pack, class) {
            jobs.push((format!("{}.png", class.name()), sheet));
        }
    }
    for (&(class, idx), img) in &pack.images {
        if let Some(name) = asset_file_name(class, idx) {
            jobs.push((name, img.clone()));
        }
    }
    // Encode in parallel; each file is independent.
    let threads = std::thread::available_parallelism().map(|n| n.get()).unwrap_or(1).clamp(1, 16);
    let next = std::sync::atomic::AtomicUsize::new(0);
    let errors: Vec<String> = std::thread::scope(|scope| {
        let hs: Vec<_> = (0..threads)
            .map(|_| {
                scope.spawn(|| {
                    let mut errs = Vec::new();
                    loop {
                        let j = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                        let Some((rel, img)) = jobs.get(j) else { break };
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
    files += jobs.len();
    Ok(files)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bleed_copies_nearest_opaque_colour_in_row() {
        let mut img = RgbaImage::new(5, 2);
        img.rgba[4..8].copy_from_slice(&[10, 20, 30, 255]); // x=1
        img.rgba[16..20].copy_from_slice(&[90, 80, 70, 1]); // x=4
        bleed_transparent_rows(&mut img);
        assert_eq!(img.pixel(0, 0), [10, 20, 30, 0]);
        assert_eq!(img.pixel(2, 0), [10, 20, 30, 0]);
        assert_eq!(img.pixel(3, 0), [90, 80, 70, 0]);
        assert_eq!(img.pixel(1, 1), [0, 0, 0, 0]);
    }

    #[test]
    fn png_round_trip() {
        let mut img = RgbaImage::new(3, 2);
        for (i, b) in img.rgba.iter_mut().enumerate() {
            *b = (i * 11) as u8;
        }
        let back = decode_png(&encode_png(&img).unwrap()).unwrap();
        assert_eq!(back, img);
    }

    #[test]
    fn pack_json_lists_palette_as_hex() {
        let mut pal = [[0u8; 3]; 16];
        pal[1] = [0x1b, 0x2a, 0x8c];
        let j: serde_json::Value = serde_json::from_str(&pack_json("N", "A", 4, &pal)).unwrap();
        assert_eq!(j["format"], 1);
        assert_eq!(j["scale"], 4);
        assert_eq!(j["name"], "N");
        assert_eq!(j["palette"][1], "#1b2a8c");
        assert_eq!(j["palette"].as_array().unwrap().len(), 16);
    }
}
