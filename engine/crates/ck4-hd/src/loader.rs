//! Pack loading and validation: `pack.json`, PNG files by path, messages and coverage.
//!
//! The loader is incremental so the host can feed files as they arrive (dev-server live
//! reload, folder pickers): [`PackLoader::begin`] parses the manifest, then
//! [`PackLoader::put_file`] / [`PackLoader::remove_file`] add, replace or drop one file at a
//! time. A bad file produces a message and leaves the last good image for its assets in place.
//!
//! Sheet cells and single-tile files are kept apart: a single tile overrides its sheet cell
//! whatever the arrival order, and removing the single file shows the sheet cell again.

use std::collections::BTreeMap;
use std::io::Cursor;
use std::path::{Path, PathBuf};

use ck4_formats::egagraph::{
    CHUNK_TILE8, CHUNK_TILE8M, NUM_FONTS, NUM_PICM, NUM_PICS, NUM_SPRITES, NUM_TILE16, NUM_TILE16M, START_FONT,
    START_PICM, START_PICS, START_SPRITES, START_TILE16, START_TILE16M, TOTAL_CHUNKS,
};
use ck4_formats::{Keen4Assets, TRANSPARENT as EGA_TRANSPARENT};
use ck4_sim::hd::{AssetRef, HdImage, HdPack, HD_MAX_SCALE, HD_MAX_SPRITE_MARGIN, HD_MIN_SCALE};
use serde::Serialize;

use crate::packdir::{asset_file_name, sheet_layout};
use crate::{AssetClass, TILE8M_COUNT, TILE8_COUNT};

/// Most messages [`PackLoader::report`] lists, including its closing "and N more" line.
pub const MESSAGE_CAP: usize = 200;

/// A minimal valid `pack.json`, shown with manifest errors.
pub const MINIMAL_MANIFEST: &str = r#"{ "format": 1, "name": "My pack", "author": "Me", "scale": 4 }"#;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Severity {
    Error,
    Warning,
    Info,
}

impl Severity {
    pub fn name(self) -> &'static str {
        match self {
            Severity::Error => "error",
            Severity::Warning => "warning",
            Severity::Info => "info",
        }
    }
}

/// One loader message. `file` is the normalised pack path (`pack.json` for manifest messages).
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Message {
    pub severity: Severity,
    pub code: String,
    pub file: String,
    pub text: String,
}

impl Message {
    pub fn new(severity: Severity, code: &str, file: &str, text: impl Into<String>) -> Message {
        Message { severity, code: code.to_string(), file: file.to_string(), text: text.into() }
    }
    fn error(code: &str, file: &str, text: impl Into<String>) -> Message {
        Message::new(Severity::Error, code, file, text)
    }
    fn warning(code: &str, file: &str, text: impl Into<String>) -> Message {
        Message::new(Severity::Warning, code, file, text)
    }
    fn info(code: &str, file: &str, text: impl Into<String>) -> Message {
        Message::new(Severity::Info, code, file, text)
    }
}

/// Replaced / total for one class.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize)]
pub struct ClassCoverage {
    pub replaced: usize,
    pub total: usize,
}

/// Coverage per class; field names are the report's JSON keys.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize)]
pub struct Coverage {
    pub tile16: ClassCoverage,
    pub tile16m: ClassCoverage,
    pub tile8: ClassCoverage,
    pub tile8m: ClassCoverage,
    pub sprites: ClassCoverage,
    pub pics: ClassCoverage,
    pub picm: ClassCoverage,
    pub fonts: ClassCoverage,
}

impl Coverage {
    pub fn get(&self, class: AssetClass) -> ClassCoverage {
        match class {
            AssetClass::Tile16 => self.tile16,
            AssetClass::Tile16M => self.tile16m,
            AssetClass::Tile8 => self.tile8,
            AssetClass::Tile8M => self.tile8m,
            AssetClass::Sprite => self.sprites,
            AssetClass::Pic => self.pics,
            AssetClass::PicM => self.picm,
            AssetClass::Font => self.fonts,
        }
    }

    fn get_mut(&mut self, class: AssetClass) -> &mut ClassCoverage {
        match class {
            AssetClass::Tile16 => &mut self.tile16,
            AssetClass::Tile16M => &mut self.tile16m,
            AssetClass::Tile8 => &mut self.tile8,
            AssetClass::Tile8M => &mut self.tile8m,
            AssetClass::Sprite => &mut self.sprites,
            AssetClass::Pic => &mut self.pics,
            AssetClass::PicM => &mut self.picm,
            AssetClass::Font => &mut self.fonts,
        }
    }

    /// Sum over all classes.
    pub fn total(&self) -> ClassCoverage {
        AssetClass::ALL.iter().fold(ClassCoverage::default(), |acc, &c| {
            let v = self.get(c);
            ClassCoverage { replaced: acc.replaced + v.replaced, total: acc.total + v.total }
        })
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PackReport {
    pub name: String,
    pub author: String,
    pub scale: usize,
    pub coverage: Coverage,
    pub decoded_bytes: usize,
    pub messages: Vec<Message>,
}

// ---------------------------------------------------------------------------------------------
// Asset numbering
// ---------------------------------------------------------------------------------------------

/// The `AssetRef` of a class index.
pub fn asset_ref(class: AssetClass, idx: usize) -> AssetRef {
    let i = idx as u16;
    match class {
        AssetClass::Tile16 => AssetRef::Tile16(i),
        AssetClass::Tile16M => AssetRef::Tile16M(i),
        AssetClass::Tile8 => AssetRef::Tile8(i),
        AssetClass::Tile8M => AssetRef::Tile8M(i),
        AssetClass::Pic => AssetRef::Pic(i),
        AssetClass::PicM => AssetRef::PicM(i),
        AssetClass::Sprite => AssetRef::Sprite(i),
        AssetClass::Font => AssetRef::Font(idx as u8),
    }
}

/// The class of an `AssetRef`.
pub fn ref_class(r: AssetRef) -> AssetClass {
    match r {
        AssetRef::Tile16(_) => AssetClass::Tile16,
        AssetRef::Tile16M(_) => AssetClass::Tile16M,
        AssetRef::Tile8(_) => AssetClass::Tile8,
        AssetRef::Tile8M(_) => AssetClass::Tile8M,
        AssetRef::Pic(_) => AssetClass::Pic,
        AssetRef::PicM(_) => AssetClass::PicM,
        AssetRef::Sprite(_) => AssetClass::Sprite,
        AssetRef::Font(_) => AssetClass::Font,
    }
}

/// Number of class indices the pack format numbers (fixed by the game data layout).
pub fn class_count(class: AssetClass) -> usize {
    match class {
        AssetClass::Tile16 => NUM_TILE16,
        AssetClass::Tile16M => NUM_TILE16M,
        AssetClass::Tile8 => TILE8_COUNT,
        AssetClass::Tile8M => TILE8M_COUNT,
        AssetClass::Pic => NUM_PICS,
        AssetClass::PicM => NUM_PICM,
        AssetClass::Sprite => NUM_SPRITES,
        AssetClass::Font => NUM_FONTS,
    }
}

/// The EGAGRAPH chunk an asset comes from (both 8x8 classes are one chunk each).
pub fn chunk_of(r: AssetRef) -> usize {
    let i = r.index();
    match r {
        AssetRef::Tile16(_) => START_TILE16 + i,
        AssetRef::Tile16M(_) => START_TILE16M + i,
        AssetRef::Tile8(_) => CHUNK_TILE8,
        AssetRef::Tile8M(_) => CHUNK_TILE8M,
        AssetRef::Pic(_) => START_PICS + i,
        AssetRef::PicM(_) => START_PICM + i,
        AssetRef::Sprite(_) => START_SPRITES + i,
        AssetRef::Font(_) => START_FONT + i,
    }
}

/// Assets the format cannot replace in this version: the crawl font and the intro-only pictures.
pub fn not_replaceable(r: AssetRef) -> bool {
    matches!(r, AssetRef::Font(2)) || matches!(r, AssetRef::Pic(98..=102))
}

/// Whether an asset exists, can be replaced and counts in coverage totals. Tiles count when
/// their EGA data is non-empty (same rule as the example generator).
pub fn is_present(assets: &Keen4Assets, r: AssetRef) -> bool {
    if not_replaceable(r) || r.index() >= class_count(ref_class(r)) {
        return false;
    }
    let g = &*assets.ega;
    let i = r.index();
    match r {
        AssetRef::Tile16(_) => g.tile16.get(i).is_some_and(|t| t.iter().any(|&p| p != 0)),
        AssetRef::Tile16M(_) => g.tile16m.get(i).is_some_and(|t| t.iter().any(|&p| p != EGA_TRANSPARENT)),
        _ => HdPack::ega_size(assets, r).is_some(),
    }
}

/// Every present asset, in class order.
pub fn present_refs(assets: &Keen4Assets) -> Vec<AssetRef> {
    let mut out = Vec::new();
    for class in AssetClass::ALL {
        for i in 0..class_count(class) {
            let r = asset_ref(class, i);
            if is_present(assets, r) {
                out.push(r);
            }
        }
    }
    out
}

/// Canonical single-file name of an asset (`tile16/0123.png`, `sprites/0130.png`, ...).
pub fn canonical_file(r: AssetRef) -> String {
    let i = r.index();
    match r {
        AssetRef::Tile16(_) => format!("tile16/{i:04}.png"),
        AssetRef::Tile16M(_) => format!("tile16m/{i:04}.png"),
        AssetRef::Tile8(_) => format!("tile8/{i:03}.png"),
        AssetRef::Tile8M(_) => format!("tile8m/{i:02}.png"),
        _ => asset_file_name(ref_class(r), i as u16).unwrap_or_default(),
    }
}

/// Human name of an asset class ("16x16 tile", "sprite", ...).
pub fn class_noun(class: AssetClass) -> &'static str {
    match class {
        AssetClass::Tile16 => "16x16 tile",
        AssetClass::Tile16M => "masked 16x16 tile",
        AssetClass::Tile8 => "8x8 tile",
        AssetClass::Tile8M => "masked 8x8 tile",
        AssetClass::Pic => "picture",
        AssetClass::PicM => "masked picture",
        AssetClass::Sprite => "sprite",
        AssetClass::Font => "font",
    }
}

fn capitalised(s: &str) -> String {
    let mut c = s.chars();
    match c.next() {
        Some(f) => f.to_uppercase().chain(c).collect(),
        None => String::new(),
    }
}

/// What an EGAGRAPH chunk number holds, as (description, file to use).
fn chunk_target(chunk: usize) -> Option<(String, String)> {
    if chunk >= TOTAL_CHUNKS {
        return None;
    }
    let single = |r: AssetRef| Some((format!("{} {}", class_noun(ref_class(r)), r.index()), canonical_file(r)));
    if (START_FONT..START_FONT + NUM_FONTS).contains(&chunk) {
        single(AssetRef::Font((chunk - START_FONT) as u8))
    } else if let Some(r) = AssetRef::from_chunk(chunk) {
        single(r)
    } else if chunk == CHUNK_TILE8 {
        Some(("the 8x8 tile set".into(), "tile8.png".into()))
    } else if chunk == CHUNK_TILE8M {
        Some(("the masked 8x8 tile set".into(), "tile8m.png".into()))
    } else if (START_TILE16..START_TILE16 + NUM_TILE16).contains(&chunk) {
        single(AssetRef::Tile16((chunk - START_TILE16) as u16))
    } else if (START_TILE16M..START_TILE16M + NUM_TILE16M).contains(&chunk) {
        single(AssetRef::Tile16M((chunk - START_TILE16M) as u16))
    } else {
        None
    }
}

// ---------------------------------------------------------------------------------------------
// Paths
// ---------------------------------------------------------------------------------------------

/// Folder or sheet-stem aliases.
fn alias_class(name: &str) -> Option<AssetClass> {
    Some(match name {
        "tile16" | "tiles16" | "tile16s" => AssetClass::Tile16,
        "tile16m" | "tiles16m" | "tile16ms" => AssetClass::Tile16M,
        "tile8" | "tiles8" | "tile8s" => AssetClass::Tile8,
        "tile8m" | "tiles8m" | "tile8ms" => AssetClass::Tile8M,
        "sprites" | "sprite" => AssetClass::Sprite,
        "pics" | "pic" | "pictures" | "picture" => AssetClass::Pic,
        "picm" | "picms" => AssetClass::PicM,
        "fonts" | "font" => AssetClass::Font,
        _ => return None,
    })
}

/// Normalises a pack-relative path: forward slashes, lower-case folders and extension, one
/// wrapping root folder stripped. `None` for files that are ignored without a message (names
/// starting with `_` or `.`, `__MACOSX`, anything that is not `.png` or `pack.json`).
pub fn normalise_path(raw: &str) -> Option<String> {
    let s = raw.replace('\\', "/");
    let mut comps: Vec<String> = s.split('/').filter(|c| !c.is_empty() && *c != ".").map(str::to_string).collect();
    let last = comps.pop()?;
    if comps.iter().chain(std::iter::once(&last)).any(|c| c.starts_with('_') || c.starts_with('.')) {
        return None;
    }
    let (stem, ext) = last.rsplit_once('.')?;
    let ext = ext.to_ascii_lowercase();
    let is_manifest = ext == "json" && stem.eq_ignore_ascii_case("pack");
    if ext != "png" && !is_manifest {
        return None;
    }
    let mut comps: Vec<String> = comps.into_iter().map(|c| c.to_ascii_lowercase()).collect();
    if !comps.is_empty() && alias_class(&comps[0]).is_none() {
        comps.remove(0);
    }
    let file = if is_manifest {
        "pack.json".to_string()
    } else if comps.is_empty() {
        // Top-level files are sheet names: one spelling, so `Tile16.png` and `tile16.png` collide.
        format!("{}.{ext}", stem.to_ascii_lowercase())
    } else {
        format!("{stem}.{ext}")
    };
    comps.push(file);
    Some(comps.join("/"))
}

/// What a normalised path names.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PathKind {
    Manifest,
    Sheet(AssetClass),
    /// Class and the number from the file name (not range checked).
    Single(AssetClass, usize),
    /// A PNG the format does not know; the text says why.
    Unknown(String),
}

/// Classifies a path returned by [`normalise_path`].
pub fn classify_path(norm: &str) -> PathKind {
    let comps: Vec<&str> = norm.split('/').collect();
    let layout_hint = "Pack files are tile16.png, tile16m.png, tile8.png, tile8m.png, \
        tile16/NNNN.png (and tile16m/, tile8/, tile8m/), sprites/NNNN.png, pics/NNN.png, picm/N.png and fonts/N.png.";
    match comps.as_slice() {
        ["pack.json"] => PathKind::Manifest,
        [file] => {
            let stem = file.strip_suffix(".png").unwrap_or(file).to_ascii_lowercase();
            match alias_class(&stem) {
                Some(c) if sheet_layout(c).is_some() => PathKind::Sheet(c),
                _ => PathKind::Unknown(format!("{file} is not a pack file name. {layout_hint}")),
            }
        }
        [folder, file] => {
            let Some(class) = alias_class(folder) else {
                return PathKind::Unknown(format!("the folder {folder}/ is not part of the pack format. {layout_hint}"));
            };
            let stem = file.strip_suffix(".png").unwrap_or(file);
            let digits = stem.bytes().take_while(u8::is_ascii_digit).count();
            let rest = &stem[digits..];
            if digits == 0 || !(rest.is_empty() || rest.starts_with('_') || rest.starts_with('-')) {
                return PathKind::Unknown(format!(
                    "{norm}: file names in {folder}/ must start with the {} number, optionally followed by \
                     \"_\" or \"-\" and any text (for example {}).",
                    class_noun(class),
                    canonical_file(asset_ref(class, 0)).rsplit('/').next().unwrap_or("0.png")
                ));
            }
            match stem[..digits].parse::<usize>() {
                Ok(n) => PathKind::Single(class, n),
                Err(_) => PathKind::Unknown(format!("{norm}: the number is too large.")),
            }
        }
        _ => PathKind::Unknown(format!("{norm} is nested too deeply. {layout_hint}")),
    }
}

// ---------------------------------------------------------------------------------------------
// Manifest
// ---------------------------------------------------------------------------------------------

#[derive(Clone, Debug, Default)]
struct Manifest {
    name: Option<String>,
    author: Option<String>,
    scale: Option<usize>,
    palette: Option<[[u8; 3]; 16]>,
    /// `spriteMargin` (0 when absent or invalid).
    sprite_margin: u32,
    /// `format` is newer than this loader understands.
    newer: bool,
}

fn parse_hex_colour(s: &str) -> Option<[u8; 3]> {
    let h = s.strip_prefix('#')?;
    if h.len() != 6 || !h.bytes().all(|b| b.is_ascii_hexdigit()) {
        return None;
    }
    let v = u32::from_str_radix(h, 16).ok()?;
    Some([(v >> 16) as u8, (v >> 8) as u8, v as u8])
}

fn json_whole(v: &serde_json::Value) -> Option<i64> {
    if let Some(i) = v.as_i64() {
        return Some(i);
    }
    let f = v.as_f64()?;
    (f.fract() == 0.0 && f.abs() < 1e9).then_some(f as i64)
}

fn parse_manifest(text: &str) -> (Manifest, Vec<Message>) {
    const F: &str = "pack.json";
    let mut m = Manifest::default();
    let mut msgs = Vec::new();
    let no_scale = || {
        Message::info(
            "scale-inferred",
            F,
            "pack.json gives no scale; it is taken from the first image (a tile16.png sheet is 288 x scale px wide).",
        )
    };
    if text.trim().is_empty() {
        msgs.push(no_scale());
        return (m, msgs);
    }
    let v: serde_json::Value = match serde_json::from_str(text) {
        Ok(v) => v,
        Err(e) => {
            let full = e.to_string();
            let short = full.split(" at line ").next().unwrap_or(&full);
            msgs.push(Message::error(
                "manifest-syntax",
                F,
                format!(
                    "pack.json is not valid JSON: {short} (line {}, column {}). The pack loads without it. \
                     A minimal valid pack.json is: {MINIMAL_MANIFEST}",
                    e.line(),
                    e.column()
                ),
            ));
            msgs.push(no_scale());
            return (m, msgs);
        }
    };
    let Some(obj) = v.as_object() else {
        msgs.push(Message::error(
            "manifest-syntax",
            F,
            format!("pack.json must be a JSON object in braces. A minimal valid pack.json is: {MINIMAL_MANIFEST}"),
        ));
        msgs.push(no_scale());
        return (m, msgs);
    };
    if obj.is_empty() {
        msgs.push(no_scale());
        return (m, msgs);
    }
    match obj.get("format") {
        None => msgs.push(Message::warning("manifest-format", F, "pack.json has no \"format\"; assuming \"format\": 1.")),
        Some(f) => match json_whole(f) {
            Some(1) => {}
            Some(n) if n > 1 => {
                m.newer = true;
                msgs.push(Message::error(
                    "manifest-newer",
                    F,
                    format!("This pack was made for a newer version (\"format\": {n}); this version reads format 1. The pack is not loaded."),
                ));
            }
            _ => msgs.push(Message::error(
                "manifest-format",
                F,
                format!("\"format\" must be 1 (found {f}); assuming 1."),
            )),
        },
    }
    match obj.get("scale") {
        None => msgs.push(no_scale()),
        Some(s) => {
            let (n, as_text) = match s {
                serde_json::Value::String(t) => (t.trim().parse::<i64>().ok(), true),
                other => (json_whole(other), false),
            };
            match n {
                Some(n) if (HD_MIN_SCALE as i64..=HD_MAX_SCALE as i64).contains(&n) => {
                    m.scale = Some(n as usize);
                    if as_text {
                        msgs.push(Message::warning(
                            "manifest-scale",
                            F,
                            format!("\"scale\" is written as text ({s}); write it as a number: \"scale\": {n}."),
                        ));
                    }
                }
                _ => msgs.push(Message::error(
                    "manifest-scale",
                    F,
                    format!(
                        "\"scale\" must be a whole number from {HD_MIN_SCALE} to {HD_MAX_SCALE} (found {s}); \
                         the scale is taken from the first image instead."
                    ),
                )),
            }
        }
    }
    for key in ["name", "author"] {
        match obj.get(key) {
            None => {}
            Some(serde_json::Value::String(t)) => {
                if key == "name" {
                    m.name = Some(t.clone());
                } else {
                    m.author = Some(t.clone());
                }
            }
            Some(other) => msgs.push(Message::warning(
                "manifest-key",
                F,
                format!("\"{key}\" should be text in quotes (found {other}); it is ignored."),
            )),
        }
    }
    match obj.get("palette") {
        None | Some(serde_json::Value::Null) => {}
        Some(p) => {
            let problem = match p.as_array() {
                None => Some("it is not a list".to_string()),
                Some(a) if a.len() != 16 => Some(format!("it has {} entries", a.len())),
                Some(a) => {
                    let mut pal = [[0u8; 3]; 16];
                    let mut bad = None;
                    for (i, e) in a.iter().enumerate() {
                        match e.as_str().and_then(parse_hex_colour) {
                            Some(c) => pal[i] = c,
                            None => {
                                bad = Some(format!("entry {i} is {e}"));
                                break;
                            }
                        }
                    }
                    if bad.is_none() {
                        m.palette = Some(pal);
                    }
                    bad
                }
            };
            if let Some(why) = problem {
                msgs.push(Message::error(
                    "manifest-palette",
                    F,
                    format!("\"palette\" must list 16 colours written \"#rrggbb\", but {why}. The pack palette is not used."),
                ));
            }
        }
    }
    if let Some(sm) = obj.get("spriteMargin") {
        match json_whole(sm) {
            Some(n) if (0..=HD_MAX_SPRITE_MARGIN as i64).contains(&n) => m.sprite_margin = n as u32,
            _ => msgs.push(Message::error(
                "sprite-margin",
                F,
                format!(
                    "\"spriteMargin\" must be a whole number of original pixels from 0 to {HD_MAX_SPRITE_MARGIN}, but it is {sm}. \
                     Sprites load with margin 0 (they must keep the original box size)."
                ),
            )),
        }
    }
    for key in obj.keys() {
        if !["format", "name", "author", "scale", "palette", "spriteMargin"].contains(&key.as_str()) {
            msgs.push(Message::warning("manifest-key", F, format!("Unknown key \"{key}\" in pack.json is ignored.")));
        }
    }
    (m, msgs)
}

// ---------------------------------------------------------------------------------------------
// PNG decoding
// ---------------------------------------------------------------------------------------------

/// Vec of `n` zero bytes, or a message instead of an abort when memory runs out.
fn try_alloc(n: usize, file: &str) -> Result<Vec<u8>, Message> {
    let mut v = Vec::new();
    v.try_reserve_exact(n).map_err(|_| {
        Message::error(
            "out-of-memory",
            file,
            format!("{file}: not enough memory to decode it ({} MB). Using the original graphics.", n.div_ceil(1 << 20)),
        )
    })?;
    v.resize(n, 0);
    Ok(v)
}

struct PngHead {
    w: u32,
    h: u32,
    interlaced: bool,
}

type PngReader<'a> = png::Reader<Cursor<&'a [u8]>>;

fn png_err(file: &str, e: impl std::fmt::Display) -> Message {
    Message::error("png-error", file, format!("{file} cannot be read as a PNG ({e}). Using the original graphics until this is fixed."))
}

/// Reads only the IHDR.
fn png_decoder<'a>(bytes: &'a [u8], file: &str) -> Result<(png::Decoder<Cursor<&'a [u8]>>, PngHead), Message> {
    let mut dec = png::Decoder::new(Cursor::new(bytes));
    dec.set_transformations(png::Transformations::EXPAND | png::Transformations::STRIP_16 | png::Transformations::ALPHA);
    let info = dec.read_header_info().map_err(|e| png_err(file, e))?;
    let head = PngHead { w: info.width, h: info.height, interlaced: info.interlaced };
    Ok((dec, head))
}

/// Reads the chunks up to the image data; returns the reader and whether the file has alpha
/// (an alpha channel or a tRNS chunk).
fn png_reader<'a>(dec: png::Decoder<Cursor<&'a [u8]>>, file: &str) -> Result<(PngReader<'a>, bool), Message> {
    let reader = dec.read_info().map_err(|e| png_err(file, e))?;
    let info = reader.info();
    let has_alpha = matches!(info.color_type, png::ColorType::Rgba | png::ColorType::GrayscaleAlpha) || info.trns.is_some();
    Ok((reader, has_alpha))
}

/// Converts one output row (RGBA8 or grey+alpha 8) to RGBA8.
fn normalise_row(src: &[u8], ct: png::ColorType, dst: &mut [u8]) {
    match ct {
        png::ColorType::GrayscaleAlpha => {
            for (s, d) in src.chunks_exact(2).zip(dst.chunks_exact_mut(4)) {
                d.copy_from_slice(&[s[0], s[0], s[0], s[1]]);
            }
        }
        _ => dst.copy_from_slice(&src[..dst.len()]),
    }
}

/// Decodes `rows` rows of a non-interlaced image into `dst` (RGBA8, `w * rows * 4` bytes).
fn read_rows(reader: &mut PngReader<'_>, w: usize, rows: usize, dst: &mut [u8], file: &str) -> Result<(), Message> {
    let (ct, _) = reader.output_color_type();
    for y in 0..rows {
        let row = reader.next_row().map_err(|e| png_err(file, e))?.ok_or_else(|| png_err(file, "image data ends early"))?;
        normalise_row(row.data(), ct, &mut dst[y * w * 4..(y + 1) * w * 4]);
    }
    Ok(())
}

/// Decodes the whole image to RGBA8 (used for single images and interlaced sheets).
fn read_full(reader: &mut PngReader<'_>, head: &PngHead, file: &str) -> Result<Vec<u8>, Message> {
    let (w, h) = (head.w as usize, head.h as usize);
    if !head.interlaced {
        let mut out = try_alloc(w * h * 4, file)?;
        read_rows(reader, w, h, &mut out, file)?;
        return Ok(out);
    }
    let size = reader.output_buffer_size().ok_or_else(|| png_err(file, "image too large"))?;
    let mut buf = try_alloc(size, file)?;
    let info = reader.next_frame(&mut buf).map_err(|e| png_err(file, e))?;
    if info.color_type == png::ColorType::Rgba {
        buf.truncate(w * h * 4);
        return Ok(buf);
    }
    let mut out = try_alloc(w * h * 4, file)?;
    for y in 0..h {
        normalise_row(&buf[y * info.line_size..(y + 1) * info.line_size], info.color_type, &mut out[y * w * 4..(y + 1) * w * 4]);
    }
    Ok(out)
}

// ---------------------------------------------------------------------------------------------
// Cells
// ---------------------------------------------------------------------------------------------

#[inline]
fn mul255(a: u32, b: u32) -> u32 {
    (a * b + 127) / 255
}

enum CellOutcome {
    /// Every pixel has alpha 0.
    Empty,
    /// Equals the nearest-upscaled original within +-2 per premultiplied channel.
    Untouched,
    /// A real replacement; `translucent` is set when an opaque class had alpha < 255 (composited over black).
    Image(HdImage, bool),
}

/// Applies the "not replaced" rule and premultiplies. `straight` is RGBA8 of `w x h`.
/// `margin` (logical pixels) is non-zero for a sprite in its margin form: it is untouched when the
/// centre matches the upscaled original and the margin is fully transparent.
fn process_cell(assets: &Keen4Assets, r: AssetRef, scale: usize, margin: u32, w: u32, h: u32, mut px: Vec<u8>) -> CellOutcome {
    if px.chunks_exact(4).all(|p| p[3] == 0) {
        return CellOutcome::Empty;
    }
    for p in px.chunks_exact_mut(4) {
        let a = p[3] as u32;
        if a != 255 {
            p[0] = mul255(p[0] as u32, a) as u8;
            p[1] = mul255(p[1] as u32, a) as u8;
            p[2] = mul255(p[2] as u32, a) as u8;
        }
    }
    if let Some(orig) = HdPack::upscaled_ega(assets, r, scale) {
        if orig.w == w && orig.h == h && orig.rgba.iter().zip(&px).all(|(&a, &b)| a.abs_diff(b) <= 2) {
            return CellOutcome::Untouched;
        }
        let p = (margin as usize) * scale;
        let (ow, oh, iw) = (orig.w as usize, orig.h as usize, w as usize);
        if margin > 0 && iw == ow + 2 * p && h as usize == oh + 2 * p {
            let centre = (0..oh).all(|y| {
                let o = &orig.rgba[y * ow * 4..(y + 1) * ow * 4];
                let d = ((y + p) * iw + p) * 4;
                o.iter().zip(&px[d..d + ow * 4]).all(|(&a, &b)| a.abs_diff(b) <= 2)
            });
            let clear = px.chunks_exact(4).enumerate().all(|(i, q)| {
                let (x, y) = (i % iw, i / iw);
                let inside = x >= p && x < p + ow && y >= p && y < p + oh;
                inside || q[3] == 0
            });
            if centre && clear {
                return CellOutcome::Untouched;
            }
        }
    }
    let mut translucent = false;
    if !ref_class(r).masked() {
        for p in px.chunks_exact_mut(4) {
            if p[3] != 255 {
                translucent = true;
                p[3] = 255; // premultiplied colour over black
            }
        }
    }
    CellOutcome::Image(HdImage::from_premultiplied(w, h, px), translucent)
}

// ---------------------------------------------------------------------------------------------
// Loader
// ---------------------------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Layer {
    Sheet,
    Single,
}

/// Incremental pack loader; see the module docs.
pub struct PackLoader {
    pack: HdPack,
    scale_known: bool,
    /// `format` newer than this version: nothing is loaded.
    refused: bool,
    manifest_messages: Vec<Message>,
    /// Loader-wide messages (the systematic scale hint).
    global_messages: Vec<Message>,
    file_messages: BTreeMap<String, Vec<Message>>,
    /// Which layer the pack's image for an asset came from.
    source: BTreeMap<AssetRef, Layer>,
    /// Sheet cells hidden by a single-tile file.
    shadowed: BTreeMap<AssetRef, HdImage>,
    sheet_owner: BTreeMap<AssetClass, String>,
    single_owner: BTreeMap<AssetRef, String>,
    /// Rejected duplicate path -> the path that owns the asset.
    rejected_dups: BTreeMap<String, String>,
    size_ok: usize,
    multiple_hint_given: bool,
}

impl PackLoader {
    fn empty() -> PackLoader {
        PackLoader {
            pack: HdPack::new(HD_MIN_SCALE),
            scale_known: false,
            refused: false,
            manifest_messages: Vec::new(),
            global_messages: Vec::new(),
            file_messages: BTreeMap::new(),
            source: BTreeMap::new(),
            shadowed: BTreeMap::new(),
            sheet_owner: BTreeMap::new(),
            single_owner: BTreeMap::new(),
            rejected_dups: BTreeMap::new(),
            size_ok: 0,
            multiple_hint_given: false,
        }
    }

    /// Starts a pack from the text of `pack.json` (empty or `{}` when there is none).
    pub fn begin(_assets: &Keen4Assets, manifest_json: &str) -> (PackLoader, Vec<Message>) {
        let mut l = PackLoader::empty();
        let (m, msgs) = parse_manifest(manifest_json);
        l.refused = m.newer;
        if let Some(s) = m.scale {
            l.pack.scale = s;
            l.scale_known = true;
        }
        l.apply_manifest_fields(&m);
        l.manifest_messages = msgs.clone();
        (l, msgs)
    }

    fn apply_manifest_fields(&mut self, m: &Manifest) {
        self.pack.name = m.name.clone().unwrap_or_default();
        self.pack.author = m.author.clone().unwrap_or_default();
        self.pack.palette = m.palette;
        self.pack.sprite_margin = m.sprite_margin;
    }

    /// The pack as loaded so far.
    pub fn pack(&self) -> &HdPack {
        &self.pack
    }

    /// Takes the pack out of the loader.
    pub fn into_pack(self) -> HdPack {
        self.pack
    }

    /// Where the pack's image for `r` came from, for messages: the single file's path, or the
    /// sheet with its cell (column, row) and the cell's top-left pixel.
    pub fn source_of(&self, r: AssetRef) -> Option<String> {
        match self.source.get(&r)? {
            Layer::Single => self.single_owner.get(&r).cloned(),
            Layer::Sheet => {
                let class = ref_class(r);
                let file = self.sheet_owner.get(&class)?;
                let (cols, _, cell) = sheet_layout(class)?;
                let i = r.index() as u32;
                let (c, row) = (i % cols, i / cols);
                let px = cell * self.pack.scale as u32;
                Some(format!("{file} cell ({c}, {row}) at px ({}, {})", c * px, row * px))
            }
        }
    }

    /// Whether the scale is known (from `pack.json` or the first image).
    pub fn scale_known(&self) -> bool {
        self.scale_known
    }

    /// Adds or replaces one file. `path` is relative to the pack root (any slashes, any case).
    pub fn put_file(&mut self, assets: &Keen4Assets, path: &str, bytes: &[u8]) -> Vec<Message> {
        let Some(norm) = normalise_path(path) else { return Vec::new() };
        if self.refused {
            return Vec::new();
        }
        let msgs = match classify_path(&norm) {
            PathKind::Manifest => return self.reapply_manifest(bytes),
            PathKind::Unknown(why) => vec![Message::warning("unknown-file", &norm, format!("{why} This file is ignored."))],
            PathKind::Sheet(class) => self.put_sheet(assets, &norm, class, bytes),
            PathKind::Single(class, n) => self.put_single(assets, &norm, class, n, bytes),
        };
        self.file_messages.insert(norm, msgs.clone());
        msgs
    }

    fn reapply_manifest(&mut self, bytes: &[u8]) -> Vec<Message> {
        let text = String::from_utf8_lossy(bytes);
        let (m, mut msgs) = parse_manifest(&text);
        let old_margin = self.pack.sprite_margin;
        self.apply_manifest_fields(&m);
        if m.sprite_margin != old_margin && self.pack.refs().any(|r| matches!(r, AssetRef::Sprite(_))) {
            msgs.push(Message::warning(
                "manifest-sprite-margin",
                "pack.json",
                format!(
                    "\"spriteMargin\" changed from {old_margin} to {}; sprites loaded at the old size fall back to the \
                     original until the pack is reloaded.",
                    m.sprite_margin
                ),
            ));
        }
        if let Some(s) = m.scale {
            if self.scale_known && s != self.pack.scale {
                msgs.push(Message::warning(
                    "manifest-scale",
                    "pack.json",
                    format!("\"scale\" changed from {} to {s}; reload the pack to apply it.", self.pack.scale),
                ));
            }
        }
        if m.newer {
            msgs.push(Message::warning("manifest-newer", "pack.json", "Reload the pack to apply the format change."));
        }
        self.manifest_messages = msgs.clone();
        msgs
    }

    /// Drops what the file contributed (a single-tile file uncovers its sheet cell again).
    pub fn remove_file(&mut self, _assets: &Keen4Assets, path: &str) -> Vec<Message> {
        let Some(norm) = normalise_path(path) else { return Vec::new() };
        self.file_messages.remove(&norm);
        self.rejected_dups.remove(&norm);
        match classify_path(&norm) {
            PathKind::Sheet(class) if self.sheet_owner.get(&class) == Some(&norm) => {
                self.sheet_owner.remove(&class);
                self.clear_sheet(class);
            }
            PathKind::Single(class, n) if n < class_count(class) => {
                let r = asset_ref(class, n);
                if self.single_owner.get(&r) == Some(&norm) {
                    self.single_owner.remove(&r);
                    self.remove_single(r);
                }
            }
            _ => {}
        }
        let waiting: Vec<String> =
            self.rejected_dups.iter().filter(|(_, owner)| **owner == norm).map(|(d, _)| d.clone()).collect();
        waiting
            .into_iter()
            .map(|d| {
                self.rejected_dups.remove(&d);
                Message::info(
                    "duplicate",
                    &d,
                    format!("{norm} was removed; {d} was skipped earlier as a duplicate. Save it again to load it."),
                )
            })
            .collect()
    }

    // --- layers ---------------------------------------------------------------------------------

    fn set_sheet_cell(&mut self, r: AssetRef, img: HdImage) {
        if self.source.get(&r) == Some(&Layer::Single) {
            self.shadowed.insert(r, img);
        } else {
            self.pack.put(r, img);
            self.source.insert(r, Layer::Sheet);
        }
    }

    fn clear_sheet(&mut self, class: AssetClass) {
        let refs: Vec<AssetRef> = self
            .source
            .iter()
            .filter(|(r, l)| ref_class(**r) == class && **l == Layer::Sheet)
            .map(|(r, _)| *r)
            .collect();
        for r in refs {
            self.pack.remove(r);
            self.source.remove(&r);
        }
        self.shadowed.retain(|r, _| ref_class(*r) != class);
    }

    fn set_single(&mut self, r: AssetRef, img: HdImage) {
        if self.source.get(&r) == Some(&Layer::Sheet) {
            if let Some(old) = self.pack.get(r).cloned() {
                self.shadowed.insert(r, old);
            }
        }
        self.pack.put(r, img);
        self.source.insert(r, Layer::Single);
    }

    fn remove_single(&mut self, r: AssetRef) {
        if self.source.get(&r) != Some(&Layer::Single) {
            return;
        }
        self.pack.remove(r);
        self.source.remove(&r);
        if let Some(img) = self.shadowed.remove(&r) {
            self.pack.put(r, img);
            self.source.insert(r, Layer::Sheet);
        }
    }

    // --- checks -------------------------------------------------------------------------------

    /// Infers the scale from the first image when `pack.json` gives none.
    fn ensure_scale(&mut self, file: &str, w: u32, h: u32, lw: u32, lh: u32, msgs: &mut Vec<Message>) -> bool {
        if self.scale_known {
            return true;
        }
        if w % lw == 0 && h % lh == 0 && w / lw == h / lh && (HD_MIN_SCALE..=HD_MAX_SCALE).contains(&((w / lw) as usize)) {
            let s = (w / lw) as usize;
            self.pack.scale = s;
            self.scale_known = true;
            msgs.push(Message::info(
                "scale-inferred",
                file,
                format!("Using scale {s} from {file} ({w}x{h} px is {s} times the original {lw}x{lh} px)."),
            ));
            true
        } else {
            msgs.push(Message::error(
                "scale-unknown",
                file,
                format!(
                    "The pack scale is unknown (pack.json gives none) and {file} is {w}x{h} px, which is not \
                     {HD_MIN_SCALE} to {HD_MAX_SCALE} times the original {lw}x{lh} px. Add \"scale\" to pack.json."
                ),
            ));
            false
        }
    }

    /// Size check against the IHDR. `what` describes the original ("Sprite 130 is 24x40 px").
    /// `margin`: a sprite's `spriteMargin`; when non-zero the margin size is accepted too.
    #[allow(clippy::too_many_arguments)]
    fn check_size(
        &mut self,
        file: &str,
        w: u32,
        h: u32,
        lw: u32,
        lh: u32,
        margin: u32,
        what: &str,
        msgs: &mut Vec<Message>,
    ) -> bool {
        let s = self.pack.scale as u32;
        let (ew, eh) = (lw * s, lh * s);
        let (mw, mh) = ((lw + 2 * margin) * s, (lh + 2 * margin) * s);
        if (w, h) == (ew, eh) || (margin > 0 && (w, h) == (mw, mh)) {
            self.size_ok += 1;
            return true;
        }
        let multiple = (w % lw == 0 && h % lh == 0 && w / lw == h / lh && w / lw >= 1).then_some(w / lw);
        let sizes = if margin > 0 {
            format!("{ew}x{eh} px, or {mw}x{mh} px with the {margin} px sprite margin of pack.json")
        } else {
            format!("{ew}x{eh} px")
        };
        let mut text = format!(
            "{file} is {w}x{h} px. {what} in the original, so at scale {s} it must be {sizes}. \
             Using the original graphic until this is fixed."
        );
        if let Some(k) = multiple {
            text.push_str(&format!(" (It is exactly {k} times the original size.)"));
        }
        msgs.push(Message::error("wrong-size", file, text));
        if let Some(k) = multiple {
            if self.size_ok == 0 && !self.multiple_hint_given {
                self.multiple_hint_given = true;
                let hint = if (HD_MIN_SCALE as u32..=HD_MAX_SCALE as u32).contains(&k) {
                    Message::error(
                        "scale-multiple",
                        "pack.json",
                        format!(
                            "Every image so far is exactly {k} times the original size, but pack.json says \"scale\": {s}. \
                             Did you mean \"scale\": {k}?"
                        ),
                    )
                } else {
                    Message::error(
                        "scale-multiple",
                        "pack.json",
                        format!(
                            "Every image so far is exactly {k} times the original size, but pack.json says \"scale\": {s}. \
                             Packs use a scale from {HD_MIN_SCALE} to {HD_MAX_SCALE}; resize the images to {s} times the original."
                        ),
                    )
                };
                self.global_messages.push(hint.clone());
                msgs.push(hint);
            }
        }
        false
    }

    fn check_alpha(class: AssetClass, has_alpha: bool, file: &str, msgs: &mut Vec<Message>) -> bool {
        if class.masked() && !has_alpha {
            msgs.push(Message::error(
                "no-alpha",
                file,
                format!(
                    "{file} has no transparency, but {} images need it (transparent pixels show what is behind). \
                     Export it as a PNG with an alpha channel (\"save transparency\"). Using the original graphics until this is fixed.",
                    class_noun(class)
                ),
            ));
            return false;
        }
        true
    }

    fn duplicate(&mut self, file: &str, owner: &str, what: &str, msgs: &mut Vec<Message>) {
        self.rejected_dups.insert(file.to_string(), owner.to_string());
        msgs.push(Message::error(
            "duplicate",
            file,
            format!("{file} and {owner} are both {what}. Only {owner} is used; delete or rename one of them."),
        ));
    }

    // --- single files -------------------------------------------------------------------------

    fn put_single(&mut self, assets: &Keen4Assets, file: &str, class: AssetClass, n: usize, bytes: &[u8]) -> Vec<Message> {
        let mut msgs = Vec::new();
        let count = class_count(class);
        if n >= count {
            let mut text = format!(
                "{file}: {} numbers go from 0 to {}, so {n} is out of range.",
                class_noun(class),
                count - 1
            );
            if let Some((what, right)) = chunk_target(n) {
                text.push_str(&format!(
                    " If {n} is an EGAGRAPH chunk number: that chunk is {what}, so the file should be {right}."
                ));
            }
            text.push_str(" This file is ignored.");
            msgs.push(Message::error("out-of-range", file, text));
            return msgs;
        }
        let r = asset_ref(class, n);
        if not_replaceable(r) {
            msgs.push(Message::info(
                "not-replaceable",
                file,
                format!("{} {n} is not replaceable in this version (it belongs to the computed intro effects); {file} is ignored.", capitalised(class_noun(class))),
            ));
            return msgs;
        }
        let Some((lw, lh)) = HdPack::ega_size(assets, r) else {
            msgs.push(Message::warning(
                "missing-asset",
                file,
                format!("{} {n} is empty in the original game data and is never drawn; {file} is ignored.", capitalised(class_noun(class))),
            ));
            return msgs;
        };
        match self.single_owner.get(&r) {
            Some(owner) if owner != file => {
                let owner = owner.clone();
                let what = format!("{} {n}", class_noun(class));
                self.duplicate(file, &owner, &what, &mut msgs);
                return msgs;
            }
            _ => {}
        }
        self.single_owner.insert(r, file.to_string());
        self.rejected_dups.remove(file);

        let (dec, head) = match png_decoder(bytes, file) {
            Ok(v) => v,
            Err(m) => {
                msgs.push(m);
                return msgs;
            }
        };
        let margin = if class == AssetClass::Sprite { self.pack.effective_sprite_margin() } else { 0 };
        // A first image in the margin form also tells the scale.
        let (sw, sh) = (lw + 2 * margin, lh + 2 * margin);
        let margin_form = margin > 0
            && head.w % sw == 0
            && head.h % sh == 0
            && head.w / sw == head.h / sh
            && (HD_MIN_SCALE..=HD_MAX_SCALE).contains(&((head.w / sw) as usize));
        let (slw, slh) = if !self.scale_known && margin_form { (sw, sh) } else { (lw, lh) };
        if !self.ensure_scale(file, head.w, head.h, slw, slh, &mut msgs) {
            return msgs;
        }
        let what = if class == AssetClass::Font {
            let fh = lh / 16;
            format!("Font {n} is a 16 x 16 grid of 16x{fh} px cells, {lw}x{lh} px")
        } else {
            format!("{} {n} is {lw}x{lh} px", capitalised(class_noun(class)))
        };
        if !self.check_size(file, head.w, head.h, lw, lh, margin, &what, &mut msgs) {
            return msgs;
        }
        let (mut reader, has_alpha) = match png_reader(dec, file) {
            Ok(v) => v,
            Err(m) => {
                msgs.push(m);
                return msgs;
            }
        };
        if !Self::check_alpha(class, has_alpha, file, &mut msgs) {
            return msgs;
        }
        let px = match read_full(&mut reader, &head, file) {
            Ok(v) => v,
            Err(m) => {
                msgs.push(m);
                return msgs;
            }
        };
        let plain = (lw * self.pack.scale as u32, lh * self.pack.scale as u32);
        let cell_margin = if (head.w, head.h) == plain { 0 } else { margin };
        match process_cell(assets, r, self.pack.scale, cell_margin, head.w, head.h, px) {
            // Untouched template files and erased files bring the original back silently: a
            // template has hundreds of them, and coverage already shows what is replaced.
            CellOutcome::Empty | CellOutcome::Untouched => self.remove_single(r),
            CellOutcome::Image(img, translucent) => {
                if translucent {
                    msgs.push(Message::warning(
                        "translucent",
                        file,
                        format!(
                            "{file} has see-through pixels, but {} images are always opaque; they are drawn over black.",
                            class_noun(class)
                        ),
                    ));
                }
                self.set_single(r, img);
            }
        }
        msgs
    }

    // --- sheets -------------------------------------------------------------------------------

    fn put_sheet(&mut self, assets: &Keen4Assets, file: &str, class: AssetClass, bytes: &[u8]) -> Vec<Message> {
        let mut msgs = Vec::new();
        let (cols, rows, cell) = sheet_layout(class).expect("sheet class");
        if let Some(owner) = self.sheet_owner.get(&class) {
            if owner != file {
                let owner = owner.clone();
                let what = format!("the {} sheet", class_noun(class));
                self.duplicate(file, &owner, &what, &mut msgs);
                return msgs;
            }
        }
        self.sheet_owner.insert(class, file.to_string());
        self.rejected_dups.remove(file);

        let (lw, lh) = (cols * cell, rows * cell);
        let (dec, head) = match png_decoder(bytes, file) {
            Ok(v) => v,
            Err(m) => {
                msgs.push(m);
                return msgs;
            }
        };
        if !self.ensure_scale(file, head.w, head.h, lw, lh, &mut msgs) {
            return msgs;
        }
        let what = format!(
            "The {} sheet is {cols} x {rows} cells of {cell}x{cell} px, {lw}x{lh} px",
            class_noun(class)
        );
        if !self.check_size(file, head.w, head.h, lw, lh, 0, &what, &mut msgs) {
            return msgs;
        }
        let (mut reader, has_alpha) = match png_reader(dec, file) {
            Ok(v) => v,
            Err(m) => {
                msgs.push(m);
                return msgs;
            }
        };
        if !Self::check_alpha(class, has_alpha, file, &mut msgs) {
            return msgs;
        }
        let s = self.pack.scale;
        let cs = cell as usize * s;
        let sheet_w = head.w as usize;
        let count = class_count(class).min(match class {
            AssetClass::Tile16 => assets.ega.tile16.len(),
            AssetClass::Tile16M => assets.ega.tile16m.len(),
            _ => usize::MAX,
        });

        // Interlaced sheets cannot be read in bands; decode them whole.
        let full = if head.interlaced {
            msgs.push(Message::warning(
                "interlaced",
                file,
                format!("{file} is interlaced, so it has to be decoded in one piece; save it without interlacing to use less memory."),
            ));
            match read_full(&mut reader, &head, file) {
                Ok(v) => Some(v),
                Err(m) => {
                    msgs.push(m);
                    return msgs;
                }
            }
        } else {
            None
        };
        let mut band = if full.is_none() {
            match try_alloc(sheet_w * cs * 4, file) {
                Ok(v) => v,
                Err(m) => {
                    msgs.push(m);
                    return msgs;
                }
            }
        } else {
            Vec::new()
        };

        let mut staged: Vec<(AssetRef, HdImage)> = Vec::new();
        let (mut untouched, mut empty, mut translucent, mut extra) = (0usize, 0usize, 0usize, 0usize);
        for row in 0..rows as usize {
            let band_ref: &[u8] = match &full {
                Some(f) => &f[row * cs * sheet_w * 4..(row + 1) * cs * sheet_w * 4],
                None => {
                    if let Err(m) = read_rows(&mut reader, sheet_w, cs, &mut band, file) {
                        msgs.push(m);
                        return msgs;
                    }
                    &band
                }
            };
            for col in 0..cols as usize {
                let idx = row * cols as usize + col;
                let mut px = match try_alloc(cs * cs * 4, file) {
                    Ok(v) => v,
                    Err(m) => {
                        msgs.push(m);
                        return msgs;
                    }
                };
                for y in 0..cs {
                    let src = (y * sheet_w + col * cs) * 4;
                    px[y * cs * 4..(y + 1) * cs * 4].copy_from_slice(&band_ref[src..src + cs * 4]);
                }
                if idx >= count {
                    if px.chunks_exact(4).any(|p| p[3] != 0) {
                        extra += 1;
                    }
                    continue;
                }
                let r = asset_ref(class, idx);
                match process_cell(assets, r, s, 0, cs as u32, cs as u32, px) {
                    CellOutcome::Empty => empty += 1,
                    CellOutcome::Untouched => untouched += 1,
                    CellOutcome::Image(img, t) => {
                        translucent += t as usize;
                        staged.push((r, img));
                    }
                }
            }
        }
        drop(band);
        drop(full);

        let replaced = staged.len();
        self.clear_sheet(class);
        for (r, img) in staged {
            self.set_sheet_cell(r, img);
        }
        if extra > 0 {
            msgs.push(Message::warning(
                "extra-cells",
                file,
                format!(
                    "{extra} painted cells in {file} come after the last {} ({}) and are ignored.",
                    class_noun(class),
                    count - 1
                ),
            ));
        }
        if translucent > 0 {
            msgs.push(Message::warning(
                "translucent",
                file,
                format!(
                    "{translucent} cells in {file} have see-through pixels, but {} images are always opaque; they are drawn over black.",
                    class_noun(class)
                ),
            ));
        }
        if untouched > 0 {
            msgs.push(Message::info(
                "untouched",
                file,
                format!("{untouched} cells look like the untouched template and are ignored ({replaced} replaced, {empty} empty)."),
            ));
        }
        msgs
    }

    // --- report -------------------------------------------------------------------------------

    /// All current messages: manifest, loader-wide, then per file in path order.
    pub fn messages(&self) -> Vec<Message> {
        let mut out: Vec<Message> = self.manifest_messages.clone();
        out.extend(self.global_messages.iter().cloned());
        for m in self.file_messages.values() {
            out.extend(m.iter().cloned());
        }
        out
    }

    /// Whether any current message is an error.
    pub fn has_errors(&self) -> bool {
        self.messages().iter().any(|m| m.severity == Severity::Error)
    }

    pub fn coverage(&self, assets: &Keen4Assets) -> Coverage {
        let mut cov = Coverage::default();
        for r in present_refs(assets) {
            let c = cov.get_mut(ref_class(r));
            c.total += 1;
            if self.pack.get(r).is_some() {
                c.replaced += 1;
            }
        }
        cov
    }

    pub fn report(&self, assets: &Keen4Assets) -> PackReport {
        let mut messages = self.messages();
        if messages.len() > MESSAGE_CAP {
            // MESSAGE_CAP - 1 messages plus the summary line: never more than MESSAGE_CAP.
            let more = messages.len() - (MESSAGE_CAP - 1);
            messages.truncate(MESSAGE_CAP - 1);
            messages.push(Message::info("more", "", format!("and {more} more")));
        }
        PackReport {
            name: self.pack.name.clone(),
            author: self.pack.author.clone(),
            scale: self.pack.scale,
            coverage: self.coverage(assets),
            decoded_bytes: self.pack.decoded_bytes(),
            messages,
        }
    }
}

// ---------------------------------------------------------------------------------------------
// Folders
// ---------------------------------------------------------------------------------------------

fn skip_component(name: &str) -> bool {
    name.starts_with('.') || name.starts_with('_')
}

/// The folder holding `pack.json`: `dir` itself or its single sub-folder that has one.
pub fn find_pack_root(dir: &Path) -> PathBuf {
    if dir.join("pack.json").is_file() {
        return dir.to_path_buf();
    }
    let mut found: Vec<PathBuf> = Vec::new();
    if let Ok(entries) = std::fs::read_dir(dir) {
        for e in entries.flatten() {
            let p = e.path();
            if p.is_dir() && !skip_component(&e.file_name().to_string_lossy()) && p.join("pack.json").is_file() {
                found.push(p);
            }
        }
    }
    if found.len() == 1 {
        found.pop().unwrap()
    } else {
        dir.to_path_buf()
    }
}

fn walk(root: &Path, rel: &Path, out: &mut Vec<PathBuf>) {
    let Ok(entries) = std::fs::read_dir(root.join(rel)) else { return };
    for e in entries.flatten() {
        let name = e.file_name().to_string_lossy().to_string();
        if skip_component(&name) {
            continue;
        }
        let r = rel.join(&name);
        match e.file_type() {
            Ok(t) if t.is_dir() => walk(root, &r, out),
            Ok(_) => out.push(r),
            Err(_) => {}
        }
    }
}

/// Loads a pack folder from disk (native use). `pack.json` may sit one folder down.
pub fn load_dir(assets: &Keen4Assets, dir: &Path) -> (PackLoader, Vec<Message>) {
    let root = find_pack_root(dir);
    let mut msgs = Vec::new();
    let manifest = match std::fs::read(root.join("pack.json")) {
        Ok(b) => String::from_utf8_lossy(&b).into_owned(),
        Err(_) => String::new(),
    };
    let (mut loader, m) = PackLoader::begin(assets, &manifest);
    msgs.extend(m);
    if loader.pack.name.is_empty() {
        loader.pack.name = root.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
    }
    let mut files = Vec::new();
    walk(&root, Path::new(""), &mut files);
    files.sort();
    for rel in files {
        let key = rel.to_string_lossy().replace('\\', "/");
        if key.eq_ignore_ascii_case("pack.json") {
            continue;
        }
        if normalise_path(&key).is_none() {
            continue;
        }
        match std::fs::read(root.join(&rel)) {
            Ok(bytes) => msgs.extend(loader.put_file(assets, &key, &bytes)),
            Err(e) => {
                let m = Message::error("read-error", &key, format!("{key} cannot be read: {e}"));
                loader.file_messages.insert(key.clone(), vec![m.clone()]);
                msgs.push(m);
            }
        }
    }
    (loader, msgs)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn paths_normalise() {
        assert_eq!(normalise_path("Sprites\\0130_Run1.PNG").as_deref(), Some("sprites/0130_Run1.png"));
        assert_eq!(normalise_path("MyPack/Tile16.png").as_deref(), Some("tile16.png"));
        assert_eq!(normalise_path("MyPack/sprites/1.png").as_deref(), Some("sprites/1.png"));
        assert_eq!(normalise_path("MyPack/pack.json").as_deref(), Some("pack.json"));
        assert_eq!(normalise_path("__MACOSX/sprites/._1.png"), None);
        assert_eq!(normalise_path("_guides/tile16_grid.png"), None);
        assert_eq!(normalise_path(".DS_Store"), None);
        assert_eq!(normalise_path("readme.txt"), None);
        assert_eq!(normalise_path("sprites/_old.png"), None);
    }

    #[test]
    fn paths_classify() {
        assert_eq!(classify_path("tile16.png"), PathKind::Sheet(AssetClass::Tile16));
        assert_eq!(classify_path("tiles16m.png"), PathKind::Sheet(AssetClass::Tile16M));
        assert_eq!(classify_path("sprites/0130_run1.png"), PathKind::Single(AssetClass::Sprite, 130));
        assert_eq!(classify_path("sprite/7-x.png"), PathKind::Single(AssetClass::Sprite, 7));
        assert_eq!(classify_path("pic/103.png"), PathKind::Single(AssetClass::Pic, 103));
        assert_eq!(classify_path("font/1.png"), PathKind::Single(AssetClass::Font, 1));
        assert_eq!(classify_path("tile16/0007.png"), PathKind::Single(AssetClass::Tile16, 7));
        assert!(matches!(classify_path("sprites/run.png"), PathKind::Unknown(_)));
        assert!(matches!(classify_path("sprites/12x.png"), PathKind::Unknown(_)));
        assert!(matches!(classify_path("hello.png"), PathKind::Unknown(_)));
        assert!(matches!(classify_path("sprites.png"), PathKind::Unknown(_)));
    }

    #[test]
    fn chunk_hints() {
        assert_eq!(chunk_target(530).unwrap().1, "tile16/0007.png");
        assert_eq!(chunk_target(254).unwrap().1, "sprites/0130.png");
        assert_eq!(chunk_target(521).unwrap().1, "tile8.png");
        assert_eq!(chunk_target(2359).unwrap().1, "tile16m/0540.png");
        assert!(chunk_target(9999).is_none());
    }

    #[test]
    fn manifest_parse() {
        let (m, msgs) = parse_manifest(r#"{"format":1,"name":"N","author":"A","scale":4}"#);
        assert_eq!(m.scale, Some(4));
        assert!(msgs.is_empty(), "{msgs:?}");
        let (m, msgs) = parse_manifest(r#"{"format":1,"scale":"3"}"#);
        assert_eq!(m.scale, Some(3));
        assert_eq!(msgs[0].severity, Severity::Warning);
        let (m, msgs) = parse_manifest(r#"{"format":2,"scale":3}"#);
        assert!(m.newer);
        assert!(msgs[0].text.contains("newer version"));
        let (_, msgs) = parse_manifest("{\n \"format\": 1,\n \"scale\": 4,\n}");
        assert_eq!(msgs[0].code, "manifest-syntax");
        assert!(msgs[0].text.contains("line 4"), "{}", msgs[0].text);
        assert!(msgs[0].text.contains(MINIMAL_MANIFEST));
    }
}
