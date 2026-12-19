use std::sync::OnceLock;

use crate::egagraph::{NUM_TILE16, NUM_TILE16M};
use crate::error::{read_u16_le, read_u32_le, FormatError};

pub const MAP_COUNT: usize = 20;

#[derive(Debug, Clone)]
pub struct TileInfo {
    pub bg_speed: Vec<u8>,
    pub bg_anim: Vec<i8>,
    pub north_wall: Vec<u8>,
    pub east_wall: Vec<u8>,
    pub south_wall: Vec<u8>,
    pub west_wall: Vec<u8>,
    pub fg_anim: Vec<i8>,
    pub fg_intile: Vec<u8>,
    pub fg_speed: Vec<u8>,
}

#[derive(Debug, Clone)]
pub struct DecodedMap {
    pub index: usize,
    pub width: u16,
    pub height: u16,
    pub name: String,
    pub bg_plane: Vec<u16>,
    pub fg_plane: Vec<u16>,
    pub info_plane: Vec<u16>,
}

#[derive(Debug)]
pub struct GameMaps {
    pub rlew_tag: u16,
    pub header_offsets: Vec<u32>,
    pub tile_info: TileInfo,
    raw_maps: Vec<u8>,
    slot_offsets: Vec<Option<u32>>,
    cache: Vec<OnceLock<Result<DecodedMap, FormatError>>>,
}

impl Clone for GameMaps {
    fn clone(&self) -> Self {
        let cache = self
            .cache
            .iter()
            .map(|cell| {
                let next = OnceLock::new();
                if let Some(val) = cell.get() {
                    let _ = next.set(val.clone());
                }
                next
            })
            .collect();
        Self {
            rlew_tag: self.rlew_tag,
            header_offsets: self.header_offsets.clone(),
            tile_info: self.tile_info.clone(),
            raw_maps: self.raw_maps.clone(),
            slot_offsets: self.slot_offsets.clone(),
            cache,
        }
    }
}

impl GameMaps {
    /// Creates an empty `GameMaps` holder (primarily for unit tests calling `reload_maps`).
    pub fn new_empty(rlew_tag: u16, header_offsets: Vec<u32>, tile_info: TileInfo) -> Self {
        Self {
            rlew_tag,
            header_offsets,
            tile_info,
            raw_maps: Vec::new(),
            slot_offsets: Vec::new(),
            cache: Vec::new(),
        }
    }

    pub fn map_count(&self) -> usize {
        self.slot_offsets.len()
    }

    pub fn has_map(&self, index: usize) -> bool {
        matches!(self.slot_offsets.get(index), Some(Some(_)))
    }

    /// Returns the decoded map for `index`, lazily Carmack+RLEW expanding it on first access.
    pub fn get_map(&self, index: usize) -> Result<&DecodedMap, FormatError> {
        let Some(Some(off32)) = self.slot_offsets.get(index).copied() else {
            return Err(FormatError(format!("Map {index} is absent or out of range")));
        };
        let cell = self
            .cache
            .get(index)
            .ok_or_else(|| FormatError(format!("Map {index} cache slot missing")))?;
        let res = cell.get_or_init(|| decode_single_map(index, off32, self.rlew_tag, &self.raw_maps));
        match res {
            Ok(map) => Ok(map),
            Err(err) => Err(err.clone()),
        }
    }

    pub fn parse(bin: &[u8], raw_maps: &[u8]) -> Result<Self, FormatError> {
        let layout = crate::exe_layout::detect_exe_edition(bin)?;
        let rlew_tag = read_u16_le(bin, layout.maphead_offset)?;
        let mut header_offsets = Vec::with_capacity(100);
        for i in 0..100 {
            header_offsets.push(read_u32_le(bin, layout.maphead_offset + 2 + i * 4)?);
        }

        let mut off = layout.maphead_offset + 402;
        let expected_len = off + NUM_TILE16 * 2 + NUM_TILE16M * 7;
        if bin.len() < expected_len {
            return Err("Load image too short for TileInfo tables".into());
        }

        let take_u8 = |off: &mut usize, n: usize| -> Vec<u8> {
            let s = bin[*off..*off + n].to_vec();
            *off += n;
            s
        };
        let take_i8 = |off: &mut usize, n: usize| -> Vec<i8> {
            let s = bin[*off..*off + n].iter().map(|&b| b as i8).collect();
            *off += n;
            s
        };

        let tile_info = TileInfo {
            bg_speed: take_u8(&mut off, NUM_TILE16),
            bg_anim: take_i8(&mut off, NUM_TILE16),
            north_wall: take_u8(&mut off, NUM_TILE16M),
            east_wall: take_u8(&mut off, NUM_TILE16M),
            south_wall: take_u8(&mut off, NUM_TILE16M),
            west_wall: take_u8(&mut off, NUM_TILE16M),
            fg_anim: take_i8(&mut off, NUM_TILE16M),
            fg_intile: take_u8(&mut off, NUM_TILE16M),
            fg_speed: take_u8(&mut off, NUM_TILE16M),
        };

        let slot_offsets = resolve_map_slots(&header_offsets, rlew_tag, raw_maps)?;
        let cache = (0..slot_offsets.len()).map(|_| OnceLock::new()).collect();

        Ok(Self {
            rlew_tag,
            header_offsets,
            tile_info,
            raw_maps: raw_maps.to_vec(),
            slot_offsets,
            cache,
        })
    }

    /// Replaces the map file buffer without eagerly decoding all 20 maps.
    ///
    /// Embedded EXE offsets (MAPHEAD) are validated for the first present map and checked for
    /// in-bounds headers across present slots; if shifted (e.g. saved by the web editor),
    /// TED5 `!ID!` headers are scanned lazily as a fallback. On error `self` is left untouched.
    pub fn reload_maps(&mut self, raw_maps: &[u8]) -> Result<(), FormatError> {
        let slot_offsets = resolve_map_slots(&self.header_offsets, self.rlew_tag, raw_maps)?;
        self.raw_maps = raw_maps.to_vec();
        self.cache = (0..slot_offsets.len()).map(|_| OnceLock::new()).collect();
        self.slot_offsets = slot_offsets;
        Ok(())
    }
}

/// Validates embedded or scanned map header offsets without decoding every map up front.
fn resolve_map_slots(
    header_offsets: &[u32],
    rlew_tag: u16,
    raw_maps: &[u8],
) -> Result<Vec<Option<u32>>, FormatError> {
    let embedded_slots: Vec<Option<u32>> = (0..MAP_COUNT)
        .map(|i| {
            header_offsets
                .get(i)
                .copied()
                .filter(|&off32| (off32 as i32) >= 0)
        })
        .collect();

    let embedded_err = match embedded_slots
        .iter()
        .enumerate()
        .find_map(|(idx, opt)| opt.map(|off32| (idx, off32)))
    {
        Some((first_idx, first_off)) => {
            match decode_single_map(first_idx, first_off, rlew_tag, raw_maps) {
                Ok(_) => {
                    for (idx, opt) in embedded_slots.iter().enumerate() {
                        if let Some(off32) = opt {
                            validate_map_header_bounds(idx, *off32, raw_maps)?;
                        }
                    }
                    return Ok(embedded_slots);
                }
                Err(e) => e,
            }
        }
        None => FormatError("No map header offsets present in MAPHEAD".into()),
    };

    let scanned = scan_map_header_offsets(raw_maps);
    if scanned.is_empty() {
        return Err(FormatError(format!(
            "GAMEMAPS does not match the EXE's map header offsets ({}), and scanning the file \
             found no TED5 map headers",
            embedded_err.0
        )));
    }
    decode_single_map(0, scanned[0], rlew_tag, raw_maps).map_err(|e| {
        FormatError(format!(
            "GAMEMAPS does not match the EXE's map header offsets ({}); scanned offsets also \
             failed: {}",
            embedded_err.0, e.0
        ))
    })?;
    Ok(scanned.into_iter().map(Some).collect())
}

fn validate_map_header_bounds(index: usize, off32: u32, raw_maps: &[u8]) -> Result<(), FormatError> {
    let off = off32 as usize;
    if (off32 as i32) < 0 || off.checked_add(38).is_none_or(|end| end > raw_maps.len()) {
        return Err(FormatError(format!(
            "Map {index} header offset 0x{off:x} out of bounds for GAMEMAPS.CK4"
        )));
    }
    let width = read_u16_le(raw_maps, off + 18)?;
    let height = read_u16_le(raw_maps, off + 20)?;
    if width == 0 || height == 0 {
        return Err(FormatError(format!(
            "Map {index} header at 0x{off:x} has zero dimensions: {width}x{height}"
        )));
    }
    Ok(())
}

/// Port of `scanMapHeaderOffsets` (web/src/formats/gamemapsCodec.ts): finds 42-byte
/// TED5 map headers ending in `!ID!` whose three planes are stored contiguously
/// right before the header. Returns the header offsets in file order (at most 100).
pub fn scan_map_header_offsets(raw_maps: &[u8]) -> Vec<u32> {
    let mut offsets = Vec::new();
    if raw_maps.len() < 42 {
        return offsets;
    }
    let u32_at = |o: usize| u32::from_le_bytes([raw_maps[o], raw_maps[o + 1], raw_maps[o + 2], raw_maps[o + 3]]);
    let u16_at = |o: usize| u16::from_le_bytes([raw_maps[o], raw_maps[o + 1]]);
    let mut off = 8usize;
    while off + 42 <= raw_maps.len() && offsets.len() < 100 {
        if &raw_maps[off + 38..off + 42] == b"!ID!" {
            let ps = [u32_at(off) as u64, u32_at(off + 4) as u64, u32_at(off + 8) as u64];
            let pl = [u16_at(off + 12) as u64, u16_at(off + 14) as u64, u16_at(off + 16) as u64];
            let w = u16_at(off + 18);
            let h = u16_at(off + 20);
            let contiguous = ps[0] >= 8
                && ps[0] + pl[0] == ps[1]
                && ps[1] + pl[1] == ps[2]
                && ps[2] + pl[2] == off as u64
                && (1..=512).contains(&w)
                && (1..=512).contains(&h);
            if contiguous {
                offsets.push(off as u32);
                off += 42;
                continue;
            }
        }
        off += 1;
    }
    offsets
}

fn decode_single_map(
    index: usize,
    off32: u32,
    rlew_tag: u16,
    raw_maps: &[u8],
) -> Result<DecodedMap, FormatError> {
    validate_map_header_bounds(index, off32, raw_maps)?;
    let off = off32 as usize;
    let ps = [
        read_u32_le(raw_maps, off)? as usize,
        read_u32_le(raw_maps, off + 4)? as usize,
        read_u32_le(raw_maps, off + 8)? as usize,
    ];
    let pl = [
        read_u16_le(raw_maps, off + 12)? as usize,
        read_u16_le(raw_maps, off + 14)? as usize,
        read_u16_le(raw_maps, off + 16)? as usize,
    ];
    let width = read_u16_le(raw_maps, off + 18)?;
    let height = read_u16_le(raw_maps, off + 20)?;
    let name_slice = &raw_maps[off + 22..off + 38];
    let end_nul = name_slice.iter().position(|&b| b == 0).unwrap_or(16);
    let name = String::from_utf8_lossy(&name_slice[..end_nul]).to_string();

    let cells = width as usize * height as usize;
    let decode_plane = |p: usize| -> Result<Vec<u16>, FormatError> {
        if pl[p] == 0 {
            Ok(vec![0u16; cells])
        } else {
            rlew_expand_len(&carmack_expand(raw_maps, ps[p], pl[p])?, cells, rlew_tag)
        }
    };
    let bg_plane = decode_plane(0)?;
    let fg_plane = decode_plane(1)?;
    let info_plane = decode_plane(2)?;

    if bg_plane.len() != cells
        || fg_plane.len() != cells
        || info_plane.len() != cells
    {
        return Err(FormatError(format!(
            "Map {index} header at 0x{off:x} is invalid: {width}x{height} but planes decode to \
             {}/{}/{} tiles",
            bg_plane.len(),
            fg_plane.len(),
            info_plane.len()
        )));
    }

    Ok(DecodedMap {
        index,
        width,
        height,
        name,
        bg_plane,
        fg_plane,
        info_plane,
    })
}

pub fn carmack_expand(src: &[u8], offset: usize, length: usize) -> Result<Vec<u16>, FormatError> {
    if offset.checked_add(length).map_or(true, |end| end > src.len()) || length < 2 {
        return Err(FormatError(format!(
            "Carmack slice out of bounds: off=0x{offset:x}, len={length}"
        )));
    }
    let exp_bytes = read_u16_le(src, offset)? as usize;
    let out_words = exp_bytes / 2;
    let mut out = Vec::with_capacity(out_words);
    let mut pos = offset + 2;
    let end = offset + length;

    while out.len() < out_words && pos + 1 < end {
        let w = read_u16_le(src, pos)?;
        pos += 2;
        let hi = w >> 8;
        if hi == 0xa7 {
            let count = (w & 0xff) as usize;
            if count == 0 {
                let b = *src.get(pos).ok_or("Carmack near EOF")?;
                pos += 1;
                out.push((hi << 8) | (b as u16));
            } else {
                let rel = *src.get(pos).ok_or("Carmack near-ptr EOF")? as usize;
                pos += 1;
                let base = out.len().saturating_sub(rel);
                for k in 0..count {
                    if out.len() >= out_words {
                        break;
                    }
                    let val = *out.get(base + k).unwrap_or(&0);
                    out.push(val);
                }
            }
        } else if hi == 0xa8 {
            let count = (w & 0xff) as usize;
            if count == 0 {
                let b = *src.get(pos).ok_or("Carmack far EOF")?;
                pos += 1;
                out.push((hi << 8) | (b as u16));
            } else {
                let abs_off = read_u16_le(src, pos)? as usize;
                pos += 2;
                for k in 0..count {
                    if out.len() >= out_words {
                        break;
                    }
                    let val = *out.get(abs_off + k).unwrap_or(&0);
                    out.push(val);
                }
            }
        } else {
            out.push(w);
        }
    }

    Ok(out)
}

pub fn rlew_expand(words: &[u16], rlew_tag: u16) -> Result<Vec<u16>, FormatError> {
    if words.is_empty() {
        return Ok(Vec::new());
    }
    let out_len = words[0] as usize / 2;
    rlew_expand_len(words, out_len, rlew_tag)
}

pub fn rlew_expand_len(words: &[u16], out_len: usize, rlew_tag: u16) -> Result<Vec<u16>, FormatError> {
    if words.is_empty() || out_len == 0 {
        return Ok(Vec::new());
    }
    let mut out = Vec::with_capacity(out_len);
    let mut i = 1;

    while out.len() < out_len && i < words.len() {
        let w = words[i];
        i += 1;
        if w == rlew_tag {
            let count = *words.get(i).unwrap_or(&0) as usize;
            let val = *words.get(i + 1).unwrap_or(&0);
            i += 2;
            for _ in 0..count {
                if out.len() >= out_len {
                    break;
                }
                out.push(val);
            }
        } else {
            out.push(w);
        }
    }

    Ok(out)
}
