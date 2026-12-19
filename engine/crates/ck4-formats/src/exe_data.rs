use crate::canonical_states::{CanonicalStateRef, CANONICAL_GT_STATES};
use crate::error::{read_i16_le, read_u16_le, read_u32_le, FormatError};
use crate::exe_layout::{detect_exe_edition, ExeEdition, ExeLayout, GT_V14_LAYOUT};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

pub const DGROUP_BASE: usize = GT_V14_LAYOUT.dgroup_base;
pub const RNDTABLE_OFFSET: usize = GT_V14_LAYOUT.rndtable_offset;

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
    pub edition: ExeEdition,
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

/// Verifies that `bin` is an unpacked Commander Keen 4 EGA load image for a supported release
/// before reading offsets.
pub fn validate_keen4_v14_ega(bin: &[u8]) -> Result<(), FormatError> {
    detect_exe_edition(bin).map(|_| ())
}

impl ExeGameData {
    pub fn parse(bin: &[u8]) -> Result<Self, FormatError> {
        let layout = detect_exe_edition(bin)?;
        let dg = layout.dgroup_base;
        let map_i16_chunk = |v: i16| {
            if let Some((gap_pic, gap_len)) = layout.pic_gap_at {
                if v >= (6 + gap_pic) as i16 {
                    return v + gap_len as i16;
                }
            }
            v
        };
        let map_u16_chunk = |v: u16| {
            if let Some((gap_pic, gap_len)) = layout.pic_gap_at {
                if v >= (6 + gap_pic) as u16 {
                    return v + gap_len as u16;
                }
            }
            v
        };

        let mut rndtable = [0u8; 256];
        let rnd_slice = bin
            .get(layout.rndtable_offset..layout.rndtable_offset + 256)
            .ok_or_else(|| FormatError("Image too short for rndtable".into()))?;
        rndtable.copy_from_slice(rnd_slice);

        let mut slope_table = [[0i16; 16]; 8];
        for (row_idx, row) in slope_table.iter_mut().enumerate() {
            for (col_idx, slot) in row.iter_mut().enumerate() {
                *slot = read_i16_le(bin, dg + layout.slope_table_dgroup + (row_idx * 16 + col_idx) * 2)?;
            }
        }

        let read_i16_arr = |off: usize, len: usize| -> Result<Vec<i16>, FormatError> {
            let mut v = Vec::with_capacity(len);
            for i in 0..len {
                v.push(read_i16_le(bin, dg + off + i * 2)?);
            }
            Ok(v)
        };
        let read_u16_arr = |off: usize, len: usize| -> Result<Vec<u16>, FormatError> {
            let mut v = Vec::with_capacity(len);
            for i in 0..len {
                v.push(read_u16_le(bin, dg + off + i * 2)?);
            }
            Ok(v)
        };

        let slope_walk_speed: [i16; 8] = read_i16_arr(layout.slope_walk_speed_dgroup, 8)?.try_into().unwrap();
        let pole_xvel: [i16; 3] = read_i16_arr(layout.pole_xvel_dgroup, 3)?.try_into().unwrap();
        let ammo_per_diff: [i16; 4] = read_i16_arr(layout.ammo_per_diff_dgroup, 4)?.try_into().unwrap();
        let bonus_sfx: [i16; 12] = read_i16_arr(layout.bonus_sfx_dgroup, 12)?.try_into().unwrap();
        let bonus_pts: [i16; 12] = read_i16_arr(layout.bonus_pts_dgroup, 12)?.try_into().unwrap();
        let mut bonus_popup_spr: [i16; 12] = read_i16_arr(layout.bonus_popup_spr_dgroup, 12)?.try_into().unwrap();
        let mut bonus_base_spr: [u16; 12] = read_u16_arr(layout.bonus_base_spr_dgroup, 12)?.try_into().unwrap();
        let opposite_dir: [i16; 8] = read_i16_arr(layout.opposite_dir_dgroup, 8)?.try_into().unwrap();
        let mut world_walk_bases: [u16; 8] = read_u16_arr(layout.world_walk_bases_dgroup, 8)?.try_into().unwrap();
        let world_walk_seq: [u16; 4] = read_u16_arr(layout.world_walk_seq_dgroup, 4)?.try_into().unwrap();
        let mut world_swim_bases: [u16; 8] = read_u16_arr(layout.world_swim_bases_dgroup, 8)?.try_into().unwrap();
        let water_dirs: [i16; 4] = read_i16_arr(layout.water_dirs_dgroup, 4)?.try_into().unwrap();

        let copy_17 = |off: usize| -> Result<[u8; 17], FormatError> {
            let s = bin
                .get(dg + off..dg + off + 17)
                .ok_or_else(|| FormatError(format!("Out-of-bounds palette at 0x{off:x}")))?;
            Ok(s.try_into().unwrap())
        };
        let terminator_pal1 = copy_17(layout.terminator_pal1_dgroup)?;
        let terminator_pal2 = copy_17(layout.terminator_pal2_dgroup)?;
        let terminator_pal3 = copy_17(layout.terminator_pal3_dgroup)?;
        let mut terminator_credit_pics: [u16; 4] = read_u16_arr(layout.terminator_credit_pics_dgroup, 4)?.try_into().unwrap();

        if layout.pic_gap_at.is_some() {
            for v in &mut bonus_popup_spr {
                *v = map_i16_chunk(*v);
            }
            for v in &mut bonus_base_spr {
                *v = map_u16_chunk(*v);
            }
            for v in &mut world_walk_bases {
                *v = map_u16_chunk(*v);
            }
            for v in &mut world_swim_bases {
                *v = map_u16_chunk(*v);
            }
            for v in &mut terminator_credit_pics {
                *v = map_u16_chunk(*v);
            }
        }

        let lindsey_header = read_c_string_at(bin, dg + layout.lindsey_header_dgroup);
        let mut lindsey_lines_vec = Vec::with_capacity(4);
        for i in 0..4 {
            let p = read_u16_le(bin, dg + layout.lindsey_lines_ptrs_dgroup + i * 2)? as usize;
            lindsey_lines_vec.push(read_c_string_at(bin, dg + p));
        }
        let lindsey_lines: [String; 4] = lindsey_lines_vec.try_into().unwrap();

        let cant_swim = read_c_string_at(bin, dg + layout.cant_swim_dgroup);
        let got_wetsuit = read_c_string_at(bin, dg + layout.got_wetsuit_dgroup);
        let council_underwater = read_c_string_at(bin, dg + layout.council_underwater_dgroup);
        let council_normal = read_c_string_at(bin, dg + layout.council_normal_dgroup);

        let mut replies_vec = Vec::with_capacity(8);
        for i in 0..8 {
            let p = read_u16_le(bin, dg + layout.council_replies_ptrs_dgroup + i * 2)? as usize;
            replies_vec.push(read_c_string_at(bin, dg + p));
        }
        let council_replies: [String; 8] = replies_vec.try_into().unwrap();

        let janitor_pages: [String; 4] = [
            read_c_string_at(bin, layout.janitor_pages[0]),
            read_c_string_at(bin, layout.janitor_pages[1]),
            read_c_string_at(bin, layout.janitor_pages[2]),
            read_c_string_at(bin, layout.janitor_pages[3]),
        ];

        let mut hs_vec = Vec::with_capacity(8);
        for i in 0..8 {
            let base = dg + layout.high_scores_dgroup + i * 0x40;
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

        // Parse all 30-byte statetype records and normalize to GT v1.4 canonical IDs/addresses.
        let mut raw_states = BTreeMap::new();
        let mut off = layout.states_start;
        while (off as usize) + 30 <= layout.states_end {
            if let Some(st) = parse_valid_state_for_layout(bin, off, &layout)? {
                raw_states.insert(off, st);
                off += 30;
            } else {
                off += 2;
            }
        }
        // Follow any next_state chains not already inserted (safety closure)
        let mut queue: Vec<u16> = raw_states.values().map(|s| s.next_state).collect();
        while let Some(nxt) = queue.pop() {
            if nxt == 0
                || raw_states.contains_key(&nxt)
                || !(layout.states_start..=layout.states_max_next).contains(&nxt)
            {
                continue;
            }
            if let Some(st) = parse_valid_state_for_layout(bin, nxt, &layout)? {
                queue.push(st.next_state);
                raw_states.insert(nxt, st);
            }
        }

        let states = normalize_states_to_gt(raw_states, &layout, map_i16_chunk)?;

        Ok(Self {
            edition: layout.edition,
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

fn canonical_state(offset: u16) -> Option<&'static CanonicalStateRef> {
    CANONICAL_GT_STATES
        .binary_search_by_key(&offset, |s| s.offset)
        .ok()
        .map(|i| &CANONICAL_GT_STATES[i])
}

fn normalize_states_to_gt(
    raw_states: BTreeMap<u16, RawState>,
    layout: &ExeLayout,
    map_chunk: impl Fn(i16) -> i16,
) -> Result<BTreeMap<u16, RawState>, FormatError> {
    let d1 = GT_V14_LAYOUT.slope_table_dgroup as isize - layout.slope_table_dgroup as isize;
    let d2 = GT_V14_LAYOUT.slope_walk_speed_dgroup as isize - layout.slope_walk_speed_dgroup as isize;
    let sws_off = layout.slope_walk_speed_dgroup;
    let map_off = |o: u16| -> u16 {
        if o == 0 {
            0
        } else if (o as usize) < sws_off {
            ((o as isize) + d1) as u16
        } else {
            ((o as isize) + d2) as u16
        }
    };

    let mut fn_map: BTreeMap<u32, u32> = BTreeMap::new();
    let mut exact_matches = 0usize;

    // Pass 1: align states whose normalized non-pointer fields match canonical GT v1.4 identically.
    for (&raw_off, st) in &raw_states {
        let norm_off = map_off(raw_off);
        let Some(gt) = canonical_state(norm_off) else {
            continue;
        };
        let norm_ls = map_chunk(st.left_shape);
        let norm_rs = map_chunk(st.right_shape);
        let norm_next = map_off(st.next_state);
        if norm_ls != gt.left_shape
            || norm_rs != gt.right_shape
            || st.progress != gt.progress
            || st.skippable != gt.skippable
            || st.push_to_floor != gt.push_to_floor
            || st.tictime != gt.tictime
            || st.xmove != gt.xmove
            || st.ymove != gt.ymove
            || norm_next != gt.next_state
        {
            continue;
        }
        exact_matches += 1;
        for (ap, gp) in [
            (st.think_addr, gt.think_addr),
            (st.contact_addr, gt.contact_addr),
            (st.react_addr, gt.react_addr),
        ] {
            if ap == 0 || gp == 0 {
                continue;
            }
            if let Some(&prev) = fn_map.get(&ap) {
                if prev != gp {
                    return Err(FormatError(format!(
                        "Unsupported KEEN4 executable: conflicting Commander Keen 4 EGA handler mapping for 0x{ap:05x} (0x{prev:05x} vs 0x{gp:05x} at state 0x{raw_off:04x})"
                    )));
                }
            } else {
                fn_map.insert(ap, gp);
            }
        }
    }

    if exact_matches < 350 {
        return Err(FormatError(format!(
            "Unsupported KEEN4 executable: only {exact_matches} of {} Commander Keen 4 EGA states matched canonical table",
            CANONICAL_GT_STATES.len()
        )));
    }

    // Pass 2: fill any remaining unmapped non-zero function pointers from non-exact states
    // (e.g. Apogee v1.0 ledge-climb states whose xmove/ymove/next_state differ from v1.4).
    for (&raw_off, st) in &raw_states {
        let norm_off = map_off(raw_off);
        let Some(gt) = canonical_state(norm_off) else {
            continue;
        };
        for (ap, gp) in [
            (st.think_addr, gt.think_addr),
            (st.contact_addr, gt.contact_addr),
            (st.react_addr, gt.react_addr),
        ] {
            if ap != 0 && gp != 0 {
                fn_map.entry(ap).or_insert(gp);
            }
        }
    }

    let map_fn = |raw_off: u16, addr: u32| -> Result<u32, FormatError> {
        if addr == 0 {
            return Ok(0);
        }
        fn_map.get(&addr).copied().ok_or_else(|| {
            FormatError(format!(
                "Unsupported KEEN4 executable: unmapped Commander Keen 4 EGA handler 0x{addr:05x} at state 0x{raw_off:04x}"
            ))
        })
    };

    let mut norm = BTreeMap::new();
    for (raw_off, st) in raw_states {
        let norm_off = map_off(raw_off);
        norm.insert(
            norm_off,
            RawState {
                offset: norm_off,
                left_shape: map_chunk(st.left_shape),
                right_shape: map_chunk(st.right_shape),
                progress: st.progress,
                skippable: st.skippable,
                push_to_floor: st.push_to_floor,
                tictime: st.tictime,
                xmove: st.xmove,
                ymove: st.ymove,
                think_addr: map_fn(raw_off, st.think_addr)?,
                contact_addr: map_fn(raw_off, st.contact_addr)?,
                react_addr: map_fn(raw_off, st.react_addr)?,
                next_state: map_off(st.next_state),
            },
        );
    }
    Ok(norm)
}

fn far_to_linear(off: u16, seg: u16) -> u32 {
    if off == 0 && seg == 0 {
        0
    } else {
        ((seg as u32) << 4) + (off as u32)
    }
}

#[cfg(test)]
pub(crate) fn parse_valid_state(bin: &[u8], offset: u16) -> Result<Option<RawState>, FormatError> {
    parse_valid_state_for_layout(bin, offset, &GT_V14_LAYOUT)
}

fn parse_valid_state_for_layout(
    bin: &[u8],
    offset: u16,
    layout: &ExeLayout,
) -> Result<Option<RawState>, FormatError> {
    let base = layout.dgroup_base + offset as usize;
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

    let ptr_ok = |p: u32| p == 0 || (layout.code_min..layout.code_max).contains(&p);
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
        && (next_state == 0
            || ((layout.states_start..=layout.states_max_next).contains(&next_state)
                && next_state % 2 == 0))
        && (think_addr != 0
            || contact_addr != 0
            || react_addr != 0
            || next_state != 0
            || layout.zero_state_whitelist.contains(&offset));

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
