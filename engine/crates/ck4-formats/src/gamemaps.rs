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

#[derive(Debug, Clone)]
pub struct GameMaps {
    pub rlew_tag: u16,
    pub header_offsets: Vec<u32>,
    pub tile_info: TileInfo,
    pub maps: Vec<DecodedMap>,
}

impl GameMaps {
    pub fn parse(bin: &[u8], raw_maps: &[u8]) -> Result<Self, FormatError> {
        let rlew_tag = read_u16_le(bin, 0x24d10)?;
        let mut header_offsets = Vec::with_capacity(100);
        for i in 0..100 {
            header_offsets.push(read_u32_le(bin, 0x24d12 + i * 4)?);
        }

        let mut off = 0x24d10 + 402;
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

        let maps = decode_maps_with_recovery(&header_offsets, rlew_tag, raw_maps)?;

        Ok(Self {
            rlew_tag,
            header_offsets,
            tile_info,
            maps,
        })
    }

    /// Replaces the decoded maps with the ones in `raw_maps`.
    ///
    /// The header offsets embedded in the EXE (MAPHEAD) are tried first. If they
    /// do not describe valid map headers in this file (e.g. a file re-serialized by
    /// the web level editor, whose map headers have moved), the offsets are
    /// recovered by scanning the file for TED5 `!ID!` headers, the same way
    /// `scanMapHeaderOffsets` in `web/src/formats/gamemapsCodec.ts` does.
    ///
    /// On error `self` is left untouched.
    pub fn reload_maps(&mut self, raw_maps: &[u8]) -> Result<(), FormatError> {
        self.maps = decode_maps_with_recovery(&self.header_offsets, self.rlew_tag, raw_maps)?;
        Ok(())
    }
}

/// Decodes with the embedded offsets, falling back to offsets scanned from the file.
fn decode_maps_with_recovery(
    header_offsets: &[u32],
    rlew_tag: u16,
    raw_maps: &[u8],
) -> Result<Vec<DecodedMap>, FormatError> {
    let embedded_err = match decode_all_maps(header_offsets, rlew_tag, raw_maps) {
        Ok(maps) => return Ok(maps),
        Err(e) => e,
    };
    let scanned = scan_map_header_offsets(raw_maps);
    if scanned.len() < MAP_COUNT {
        return Err(FormatError(format!(
            "GAMEMAPS does not match the EXE's map header offsets ({}), and scanning the file \
             found only {} of {MAP_COUNT} TED5 map headers",
            embedded_err.0,
            scanned.len()
        )));
    }
    decode_all_maps(&scanned, rlew_tag, raw_maps).map_err(|e| {
        FormatError(format!(
            "GAMEMAPS does not match the EXE's map header offsets ({}); scanned offsets also \
             failed: {}",
            embedded_err.0, e.0
        ))
    })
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

fn decode_all_maps(
    header_offsets: &[u32],
    rlew_tag: u16,
    raw_maps: &[u8],
) -> Result<Vec<DecodedMap>, FormatError> {
    let mut maps = Vec::with_capacity(MAP_COUNT);
    for index in 0..MAP_COUNT {
        let Some(&off32) = header_offsets.get(index) else {
            return Err(FormatError(format!("Map {index} has no header offset")));
        };
        let off = off32 as usize;
        if off32 == 0 || off32 == 0xffff_ffff || off.checked_add(42).map_or(true, |end| end > raw_maps.len()) {
            return Err(FormatError(format!(
                "Map {index} header offset 0x{off:x} out of bounds for GAMEMAPS.CK4"
            )));
        }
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

        let bg_plane = rlew_expand(&carmack_expand(raw_maps, ps[0], pl[0])?, rlew_tag)?;
        let fg_plane = rlew_expand(&carmack_expand(raw_maps, ps[1], pl[1])?, rlew_tag)?;
        let info_plane = rlew_expand(&carmack_expand(raw_maps, ps[2], pl[2])?, rlew_tag)?;

        // A real header decodes to exactly width*height tiles in every plane; anything
        // else means the offset does not point at this map's header.
        let cells = width as usize * height as usize;
        if cells == 0
            || bg_plane.len() != cells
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

        maps.push(DecodedMap {
            index,
            width,
            height,
            name,
            bg_plane,
            fg_plane,
            info_plane,
        });
    }
    Ok(maps)
}

pub fn carmack_expand(src: &[u8], offset: usize, length: usize) -> Result<Vec<u16>, FormatError> {
    if offset.checked_add(length).map_or(true, |end| end > src.len()) || length < 2 {
        return Err(FormatError(format!(
            "Carmack slice out of bounds: off=0x{offset:x}, len={length}"
        )));
    }
    let exp_bytes = read_u16_le(src, offset)? as usize;
    let out_words = exp_bytes.div_ceil(2);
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
    let exp_bytes = words[0] as usize;
    let out_len = exp_bytes / 2;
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
