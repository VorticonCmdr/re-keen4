//! HD graphics pack tooling for the Keen 4 engine: the example-pack generator,
//! the pack-folder writer, the pack loader and validator, template export, scripted
//! render scenes and the `ck4-hdpack` command-line tool.
//!
//! Assets are named with [`AssetClass`] whose class indices match `ck4_sim::hd::AssetRef`
//! (pic index = chunk - 6, picm = chunk - 121, sprite = chunk - 124); the loader produces a
//! `ck4_sim::hd::HdPack`.

pub mod example;
pub mod loader;
pub mod mapview;
pub mod packdir;
pub mod scenes;
pub mod template;

use std::path::Path;

use ck4_formats::Keen4Assets;

/// Number of 8x8 tiles that actually hold data (`egagraph.rs` declares 108).
pub const TILE8_COUNT: usize = 104;
/// Number of masked 8x8 tiles that actually hold data (`egagraph.rs` declares 36).
pub const TILE8M_COUNT: usize = 20;

/// Replaceable asset classes, in pack order.
#[derive(Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Debug)]
pub enum AssetClass {
    Tile16,
    Tile16M,
    Tile8,
    Tile8M,
    Pic,
    PicM,
    Sprite,
    Font,
}

impl AssetClass {
    pub const ALL: [AssetClass; 8] = [
        AssetClass::Tile16,
        AssetClass::Tile16M,
        AssetClass::Tile8,
        AssetClass::Tile8M,
        AssetClass::Pic,
        AssetClass::PicM,
        AssetClass::Sprite,
        AssetClass::Font,
    ];

    /// Short lowercase name, as used in pack folders and reports.
    pub fn name(self) -> &'static str {
        match self {
            AssetClass::Tile16 => "tile16",
            AssetClass::Tile16M => "tile16m",
            AssetClass::Tile8 => "tile8",
            AssetClass::Tile8M => "tile8m",
            AssetClass::Pic => "pics",
            AssetClass::PicM => "picm",
            AssetClass::Sprite => "sprites",
            AssetClass::Font => "fonts",
        }
    }

    /// Whether images of this class carry transparency.
    pub fn masked(self) -> bool {
        matches!(
            self,
            AssetClass::Tile16M | AssetClass::Tile8M | AssetClass::PicM | AssetClass::Sprite | AssetClass::Font
        )
    }
}

/// A straight-alpha (not premultiplied) RGBA8 image.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct RgbaImage {
    pub w: u32,
    pub h: u32,
    pub rgba: Vec<u8>,
}

impl RgbaImage {
    pub fn new(w: u32, h: u32) -> RgbaImage {
        RgbaImage { w, h, rgba: vec![0; w as usize * h as usize * 4] }
    }

    pub fn pixel(&self, x: u32, y: u32) -> [u8; 4] {
        let i = (y as usize * self.w as usize + x as usize) * 4;
        [self.rgba[i], self.rgba[i + 1], self.rgba[i + 2], self.rgba[i + 3]]
    }

    /// Copies `src` into `self` at `(x, y)` (no blending, no clipping beyond bounds checks).
    pub fn blit(&mut self, src: &RgbaImage, x: u32, y: u32) {
        let w = src.w.min(self.w.saturating_sub(x)) as usize;
        for row in 0..src.h.min(self.h.saturating_sub(y)) as usize {
            let s = row * src.w as usize * 4;
            let d = ((y as usize + row) * self.w as usize + x as usize) * 4;
            self.rgba[d..d + w * 4].copy_from_slice(&src.rgba[s..s + w * 4]);
        }
    }

    /// Draws `src` over `self` at `(x, y)` with straight-alpha "over" compositing.
    pub fn blend_over(&mut self, src: &RgbaImage, x: u32, y: u32) {
        for row in 0..src.h.min(self.h.saturating_sub(y)) {
            for col in 0..src.w.min(self.w.saturating_sub(x)) {
                let s = src.pixel(col, row);
                let a = s[3] as u32;
                if a == 0 {
                    continue;
                }
                let d = ((y + row) as usize * self.w as usize + (x + col) as usize) * 4;
                for c in 0..3 {
                    let dv = self.rgba[d + c] as u32;
                    self.rgba[d + c] = ((s[c] as u32 * a + dv * (255 - a) + 127) / 255) as u8;
                }
                let da = self.rgba[d + 3] as u32;
                self.rgba[d + 3] = (a + da * (255 - a) / 255) as u8;
            }
        }
    }
}

/// Loads the four game files from a directory (`dir`, `dir/gt`, or `dir/apogee`, case-insensitive names) and parses them.
pub fn load_game_dir(dir: &Path) -> Result<Keen4Assets, String> {
    let dir = ck4_formats::resolve_game_dir(dir);
    let read = |name: &str| -> Result<Vec<u8>, String> {
        let direct = dir.join(name);
        if direct.is_file() {
            return std::fs::read(&direct).map_err(|e| format!("{}: {e}", direct.display()));
        }
        let entries = std::fs::read_dir(&dir).map_err(|e| format!("{}: {e}", dir.display()))?;
        for entry in entries.flatten() {
            if entry.file_name().to_string_lossy().eq_ignore_ascii_case(name) {
                return std::fs::read(entry.path()).map_err(|e| format!("{}: {e}", entry.path().display()));
            }
        }
        Err(format!("{} not found in {}", name, dir.display()))
    };
    let exe_path = ck4_formats::find_game_exe(&dir)
        .ok_or_else(|| format!("KEEN4.EXE / KEEN4E.EXE not found in {}", dir.display()))?;
    let exe = std::fs::read(&exe_path).map_err(|e| format!("{}: {e}", exe_path.display()))?;
    let ega = read("EGAGRAPH.CK4")?;
    let maps = read("GAMEMAPS.CK4")?;
    let audio = read("AUDIO.CK4")?;
    Keen4Assets::from_bytes(&exe, &ega, &maps, &audio).map_err(|e| format!("cannot parse game files: {}", e.0))
}
