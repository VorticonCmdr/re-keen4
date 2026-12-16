use crate::error::{read_i16_le, read_u16_le, read_u32_le, FormatError};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

pub const DGROUP_BASE: usize = 0x2f350;
pub const RNDTABLE_OFFSET: usize = 0x1f212;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HighScoreEntry {
    pub name: String,
    pub score: u32,
    pub completed: u16,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RawState {
    pub offset: u16,
    pub left_shape: i16,
    pub right_shape: i16,
    pub progress: u8,
    pub skippable: bool,
    pub push_to_floor: bool,
    pub tictime: i16,
    pub xmove: i16,
    pub ymove: i16,
    pub think_addr: u32,
    pub contact_addr: u32,
    pub react_addr: u32,
    pub next_state: u16,
}

#[derive(Debug, Clone)]
pub struct ExeGameData {
    pub rndtable: [u8; 256],
    pub slope_table: [[i16; 16]; 8],
    pub slope_walk_speed: [i16; 8],
    pub pole_xvel: [i16; 3],
    pub ammo_per_diff: [i16; 4],
    pub bonus_sfx: [i16; 12],
    pub bonus_pts: [i16; 12],
    pub bonus_popup_spr: [i16; 12],
    pub bonus_base_spr: [u16; 12],
    pub opposite_dir: [i16; 8],
    pub world_walk_bases: [u16; 8],
    pub world_walk_seq: [u16; 4],
    pub world_swim_bases: [u16; 8],
    pub water_dirs: [i16; 4],
    pub terminator_pal1: [u8; 17],
    pub terminator_pal2: [u8; 17],
    pub terminator_pal3: [u8; 17],
    pub terminator_credit_pics: [u16; 4],
    pub lindsey_header: String,
    pub lindsey_lines: [String; 4],
    pub cant_swim: String,
    pub got_wetsuit: String,
    pub council_underwater: String,
    pub council_normal: String,
    pub council_replies: [String; 8],
    pub janitor_pages: [String; 4],
    pub default_high_scores: [HighScoreEntry; 8],
    pub states: BTreeMap<u16, RawState>,
}

pub const MIN_KEEN4_IMAGE_LEN: usize = 0x36200;

/// Verifies that `bin` is an unpacked Commander Keen 4 v1.4 EGA load image before reading fixed offsets.
pub fn validate_keen4_v14_ega(bin: &[u8]) -> Result<(), FormatError> {
    if bin.len() < MIN_KEEN4_IMAGE_LEN {
        return Err(FormatError(format!(
            "Unsupported KEEN4 executable: expected unpacked Commander Keen 4 v1.4 EGA load image (>= 0x{MIN_KEEN4_IMAGE_LEN:x} bytes), got {} bytes",
            bin.len()
        )));
    }
    const ANCHORS: [(&str, usize, &[u8]); 5] = [
        ("rndtable", RNDTABLE_OFFSET, &[0x00, 0x08, 0x6d, 0xdc, 0xde, 0xf1, 0x95, 0x6b]),
        ("MAPHEAD RLEW tag", 0x24d10, &[0xcd, 0xab]),
        ("Borland signature", DGROUP_BASE + 0x0012, b"Copyright 1991 Borland Intl."),
        ("EGAGRAPH.CK4 string", DGROUP_BASE + 0x0112, b"EGAGRAPH.CK4\0"),
        ("Default high score author", DGROUP_BASE + 0x43c4, b"Id Software\0"),
    ];
    for (name, off, expected) in ANCHORS {
        if bin.get(off..off + expected.len()) != Some(expected) {
            return Err(FormatError(format!(
                "Unsupported KEEN4 executable version or edition: {name} mismatch at 0x{off:05x} (expected Commander Keen 4 v1.4 EGA)"
            )));
        }
    }
    Ok(())
}

impl ExeGameData {
    pub fn parse(bin: &[u8]) -> Result<Self, FormatError> {
        validate_keen4_v14_ega(bin)?;
        let mut rndtable = [0u8; 256];
        let rnd_slice = bin
            .get(RNDTABLE_OFFSET..RNDTABLE_OFFSET + 256)
            .ok_or_else(|| FormatError("Image too short for rndtable".into()))?;
        rndtable.copy_from_slice(rnd_slice);

        let mut slope_table = [[0i16; 16]; 8];
        for (row_idx, row) in slope_table.iter_mut().enumerate() {
            for (col_idx, slot) in row.iter_mut().enumerate() {
                *slot = read_i16_le(bin, DGROUP_BASE + 0x079c + (row_idx * 16 + col_idx) * 2)?;
            }
        }

        let read_i16_arr = |off: usize, len: usize| -> Result<Vec<i16>, FormatError> {
            let mut v = Vec::with_capacity(len);
            for i in 0..len {
                v.push(read_i16_le(bin, DGROUP_BASE + off + i * 2)?);
            }
            Ok(v)
        };
        let read_u16_arr = |off: usize, len: usize| -> Result<Vec<u16>, FormatError> {
            let mut v = Vec::with_capacity(len);
            for i in 0..len {
                v.push(read_u16_le(bin, DGROUP_BASE + off + i * 2)?);
            }
            Ok(v)
        };

        let slope_walk_speed: [i16; 8] = read_i16_arr(0x13be, 8)?.try_into().unwrap();
        let pole_xvel: [i16; 3] = read_i16_arr(0x13ce, 3)?.try_into().unwrap();
        let ammo_per_diff: [i16; 4] = read_i16_arr(0x13d4, 4)?.try_into().unwrap();
        let bonus_sfx: [i16; 12] = read_i16_arr(0x13dc, 12)?.try_into().unwrap();
        let bonus_pts: [i16; 12] = read_i16_arr(0x13f4, 12)?.try_into().unwrap();
        let bonus_popup_spr: [i16; 12] = read_i16_arr(0x140c, 12)?.try_into().unwrap();
        let bonus_base_spr: [u16; 12] = read_u16_arr(0x1fa0, 12)?.try_into().unwrap();
        let opposite_dir: [i16; 8] = read_i16_arr(0x1446, 8)?.try_into().unwrap();
        let world_walk_bases: [u16; 8] = read_u16_arr(0x15be, 8)?.try_into().unwrap();
        let world_walk_seq: [u16; 4] = read_u16_arr(0x15ce, 4)?.try_into().unwrap();
        let world_swim_bases: [u16; 8] = read_u16_arr(0x15d6, 8)?.try_into().unwrap();
        let water_dirs: [i16; 4] = read_i16_arr(0x15e6, 4)?.try_into().unwrap();

        let copy_17 = |off: usize| -> Result<[u8; 17], FormatError> {
            let s = bin
                .get(DGROUP_BASE + off..DGROUP_BASE + off + 17)
                .ok_or_else(|| FormatError(format!("Out-of-bounds palette at 0x{off:x}")))?;
            Ok(s.try_into().unwrap())
        };
        let terminator_pal1 = copy_17(0x01ee)?;
        let terminator_pal2 = copy_17(0x0208)?;
        let terminator_pal3 = copy_17(0x0219)?;
        let terminator_credit_pics: [u16; 4] = read_u16_arr(0x0200, 4)?.try_into().unwrap();

        let lindsey_header = read_c_string_at(bin, DGROUP_BASE + 0x1bb5);
        let mut lindsey_lines_vec = Vec::with_capacity(4);
        for i in 0..4 {
            let p = read_u16_le(bin, DGROUP_BASE + 0x19d4 + i * 2)? as usize;
            lindsey_lines_vec.push(read_c_string_at(bin, DGROUP_BASE + p));
        }
        let lindsey_lines: [String; 4] = lindsey_lines_vec.try_into().unwrap();

        let cant_swim = read_c_string_at(bin, DGROUP_BASE + 0x1bcd);
        let got_wetsuit = read_c_string_at(bin, DGROUP_BASE + 0x1bdb);
        let council_underwater = read_c_string_at(bin, DGROUP_BASE + 0x1d43);
        let council_normal = read_c_string_at(bin, DGROUP_BASE + 0x1da7);

        let mut replies_vec = Vec::with_capacity(8);
        for i in 0..8 {
            let p = read_u16_le(bin, DGROUP_BASE + 0x19dc + i * 2)? as usize;
            replies_vec.push(read_c_string_at(bin, DGROUP_BASE + p));
        }
        let council_replies: [String; 8] = replies_vec.try_into().unwrap();

        let janitor_pages: [String; 4] = [
            read_c_string_at(bin, 0x1fa60),
            read_c_string_at(bin, 0x1fac0),
            read_c_string_at(bin, 0x1fb10),
            read_c_string_at(bin, 0x1fb30),
        ];

        let mut hs_vec = Vec::with_capacity(8);
        for i in 0..8 {
            let base = DGROUP_BASE + 0x43c4 + i * 0x40;
            let raw_name = bin
                .get(base..base + 0x3a)
                .ok_or_else(|| FormatError("High score table out of bounds".into()))?;
            let end = raw_name.iter().position(|&b| b == 0).unwrap_or(0x3a);
            let name = raw_name[..end].iter().map(|&b| b as char).collect();
            let score = read_u32_le(bin, base + 0x3a)?;
            let completed = read_u16_le(bin, base + 0x3e)?;
            hs_vec.push(HighScoreEntry {
                name,
                score,
                completed,
            });
        }
        let default_high_scores: [HighScoreEntry; 8] = hs_vec.try_into().unwrap();

        // Parse all 30-byte statetype records from K4_DATA (DGROUP + 0x089c .. 0x3a60).
        let mut states = BTreeMap::new();
        let mut off = 0x089cu16;
        while (off as usize) + 30 <= 0x3a60 {
            if let Some(st) = parse_valid_state(bin, off)? {
                states.insert(off, st);
                off += 30;
            } else {
                off += 2;
            }
        }
        // Follow any next_state chains not already inserted (safety closure)
        let mut queue: Vec<u16> = states.values().map(|s| s.next_state).collect();
        while let Some(nxt) = queue.pop() {
            if nxt == 0 || states.contains_key(&nxt) || !(0x089c..=0x3a52).contains(&nxt) {
                continue;
            }
            if let Some(st) = parse_valid_state(bin, nxt)? {
                queue.push(st.next_state);
                states.insert(nxt, st);
            }
        }

        Ok(Self {
            rndtable,
            slope_table,
            slope_walk_speed,
            pole_xvel,
            ammo_per_diff,
            bonus_sfx,
            bonus_pts,
            bonus_popup_spr,
            bonus_base_spr,
            opposite_dir,
            world_walk_bases,
            world_walk_seq,
            world_swim_bases,
            water_dirs,
            terminator_pal1,
            terminator_pal2,
            terminator_pal3,
            terminator_credit_pics,
            lindsey_header,
            lindsey_lines,
            cant_swim,
            got_wetsuit,
            council_underwater,
            council_normal,
            council_replies,
            janitor_pages,
            default_high_scores,
            states,
        })
    }

    pub fn state(&self, offset: u16) -> Option<&RawState> {
        self.states.get(&offset)
    }
}

fn far_to_linear(off: u16, seg: u16) -> u32 {
    if off == 0 && seg == 0 {
        0
    } else {
        ((seg as u32) << 4) + (off as u32)
    }
}

pub(crate) fn parse_valid_state(bin: &[u8], offset: u16) -> Result<Option<RawState>, FormatError> {
    let base = DGROUP_BASE + offset as usize;
    let left_shape = read_i16_le(bin, base)?;
    let right_shape = read_i16_le(bin, base + 2)?;
    let progress = read_i16_le(bin, base + 4)?;
    let skippable = read_i16_le(bin, base + 6)?;
    let push_to_floor = read_i16_le(bin, base + 8)?;
    let tictime = read_i16_le(bin, base + 10)?;
    let xmove = read_i16_le(bin, base + 12)?;
    let ymove = read_i16_le(bin, base + 14)?;
    let think_off = read_u16_le(bin, base + 16)?;
    let think_seg = read_u16_le(bin, base + 18)?;
    let cont_off = read_u16_le(bin, base + 20)?;
    let cont_seg = read_u16_le(bin, base + 22)?;
    let react_off = read_u16_le(bin, base + 24)?;
    let react_seg = read_u16_le(bin, base + 26)?;
    let next_state = read_u16_le(bin, base + 28)?;

    let think_addr = far_to_linear(think_off, think_seg);
    let contact_addr = far_to_linear(cont_off, cont_seg);
    let react_addr = far_to_linear(react_off, react_seg);

    let ptr_ok = |p: u32| p == 0 || (0x0a335..0x12fc1).contains(&p);
    let valid_fields = (-1..=525).contains(&left_shape)
        && (-1..=525).contains(&right_shape)
        && (0..=4).contains(&progress)
        && (0..=1).contains(&skippable)
        && (0..=1).contains(&push_to_floor)
        && (0..=32767).contains(&tictime)
        && (-512..=512).contains(&xmove)
        && (-512..=512).contains(&ymove)
        && ptr_ok(think_addr)
        && ptr_ok(contact_addr)
        && ptr_ok(react_addr)
        && (next_state == 0 || ((0x089c..=0x3a52).contains(&next_state) && next_state % 2 == 0))
        && (think_addr != 0
            || contact_addr != 0
            || react_addr != 0
            || next_state != 0
            || offset == 0x089c
            || offset == 0x1456
            || offset == 0x1474);

    if !valid_fields {
        return Ok(None);
    }

    Ok(Some(RawState {
        offset,
        left_shape,
        right_shape,
        progress: progress as u8,
        skippable: skippable != 0,
        push_to_floor: push_to_floor != 0,
        tictime,
        xmove,
        ymove,
        think_addr,
        contact_addr,
        react_addr,
        next_state,
    }))
}

fn read_c_string_at(bin: &[u8], offset: usize) -> String {
    let Some(slice) = bin.get(offset..) else {
        return String::new();
    };
    let end = slice.iter().position(|&b| b == 0).unwrap_or(slice.len());
    slice[..end].iter().map(|&b| b as char).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn state_table_scan_handles_i16_min_without_panic() {
        let mut bin = vec![0u8; DGROUP_BASE + 0x100];
        let base = DGROUP_BASE + 0x80;
        bin[base + 12..base + 14].copy_from_slice(&i16::MIN.to_le_bytes());
        bin[base + 14..base + 16].copy_from_slice(&i16::MIN.to_le_bytes());
        let res = parse_valid_state(&bin, 0x80).expect("bounds check ok");
        assert!(res.is_none());
    }
}
