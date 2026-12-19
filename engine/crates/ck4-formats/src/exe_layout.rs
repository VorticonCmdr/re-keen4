use crate::canonical_states::{
    RNDTABLE_PREFIX, SLOPE_TABLE_BYTES, SONG_MAPPING_BYTES, SWS_BLOCK_BYTES,
};
use crate::error::{read_u16_le, read_u24_le, read_u32_le, FormatError};
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExeEdition {
    GtV14,
    ApogeeV14,
    ApogeeV10,
    OtherEga,
}

#[derive(Debug, Clone, Copy)]
pub struct ExeLayout {
    pub edition: ExeEdition,
    pub min_image_len: usize,
    pub dgroup_base: usize,
    pub rndtable_offset: usize,
    pub audiohed_offset: usize,
    pub audiodict_dgroup: usize,
    pub egahead_offset: usize,
    pub egadict_dgroup: usize,
    pub ega_raw_chunks: usize,
    pub ega_raw_pics: usize,
    /// `(pic_index, count)` gap missing from raw PICTABLE / EGAHEAD compared to GT v1.4.
    pub pic_gap_at: Option<(usize, usize)>,
    pub maphead_offset: usize,
    pub song_mapping_offset: usize,
    pub intro_story_offset: usize,
    pub level_names_range: (usize, usize),
    pub entry_texts_range: (usize, usize),
    pub janitor_range: (usize, usize),
    pub janitor_pages: [usize; 4],
    pub slope_table_dgroup: usize,
    pub slope_walk_speed_dgroup: usize,
    pub pole_xvel_dgroup: usize,
    pub ammo_per_diff_dgroup: usize,
    pub bonus_sfx_dgroup: usize,
    pub bonus_pts_dgroup: usize,
    pub bonus_popup_spr_dgroup: usize,
    pub bonus_base_spr_dgroup: usize,
    pub opposite_dir_dgroup: usize,
    pub world_walk_bases_dgroup: usize,
    pub world_walk_seq_dgroup: usize,
    pub world_swim_bases_dgroup: usize,
    pub water_dirs_dgroup: usize,
    pub terminator_pal1_dgroup: usize,
    pub terminator_pal2_dgroup: usize,
    pub terminator_pal3_dgroup: usize,
    pub terminator_credit_pics_dgroup: usize,
    pub lindsey_header_dgroup: usize,
    pub lindsey_lines_ptrs_dgroup: usize,
    pub cant_swim_dgroup: usize,
    pub got_wetsuit_dgroup: usize,
    pub council_underwater_dgroup: usize,
    pub council_normal_dgroup: usize,
    pub council_replies_ptrs_dgroup: usize,
    pub high_scores_dgroup: usize,
    pub states_start: u16,
    pub states_end: usize,
    pub states_max_next: u16,
    pub code_min: u32,
    pub code_max: u32,
    pub zero_state_whitelist: [u16; 3],
}

pub const GT_V14_LAYOUT: ExeLayout = ExeLayout {
    edition: ExeEdition::GtV14,
    min_image_len: 0x36200,
    dgroup_base: 0x2f350,
    rndtable_offset: 0x1f212,
    audiohed_offset: 0x212d0,
    audiodict_dgroup: 0x6686,
    egahead_offset: 0x21560,
    egadict_dgroup: 0x6a86,
    ega_raw_chunks: 4751,
    ega_raw_pics: 115,
    pic_gap_at: None,
    maphead_offset: 0x24d10,
    song_mapping_offset: 0x2f6e6,
    intro_story_offset: 0x1f320,
    level_names_range: (0x1f520, 0x1f6d0),
    entry_texts_range: (0x1f6d0, 0x1fa60),
    janitor_range: (0x1fa60, 0x1fb60),
    janitor_pages: [0x1fa60, 0x1fac0, 0x1fb10, 0x1fb30],
    slope_table_dgroup: 0x079c,
    slope_walk_speed_dgroup: 0x13be,
    pole_xvel_dgroup: 0x13ce,
    ammo_per_diff_dgroup: 0x13d4,
    bonus_sfx_dgroup: 0x13dc,
    bonus_pts_dgroup: 0x13f4,
    bonus_popup_spr_dgroup: 0x140c,
    bonus_base_spr_dgroup: 0x1fa0,
    opposite_dir_dgroup: 0x1446,
    world_walk_bases_dgroup: 0x15be,
    world_walk_seq_dgroup: 0x15ce,
    world_swim_bases_dgroup: 0x15d6,
    water_dirs_dgroup: 0x15e6,
    terminator_pal1_dgroup: 0x01ee,
    terminator_pal2_dgroup: 0x0208,
    terminator_pal3_dgroup: 0x0219,
    terminator_credit_pics_dgroup: 0x0200,
    lindsey_header_dgroup: 0x1bb5,
    lindsey_lines_ptrs_dgroup: 0x19d4,
    cant_swim_dgroup: 0x1bcd,
    got_wetsuit_dgroup: 0x1bdb,
    council_underwater_dgroup: 0x1d43,
    council_normal_dgroup: 0x1da7,
    council_replies_ptrs_dgroup: 0x19dc,
    high_scores_dgroup: 0x43c4,
    states_start: 0x089c,
    states_end: 0x3a60,
    states_max_next: 0x3a52,
    code_min: 0x0a335,
    code_max: 0x12fc1,
    zero_state_whitelist: [0x089c, 0x1456, 0x1474],
};

const MIN_UNPACKED_IMAGE_LEN: usize = 0x30000;
const MAPHEAD_TILEINFO_SIZE: usize = 402 + 1296 * 2 + 2916 * 7;
const FIXED_NON_PIC_CHUNKS: usize = 4636; // 4751 - 115

fn find_subslice(haystack: &[u8], needle: &[u8]) -> Option<usize> {
    if needle.is_empty() || haystack.len() < needle.len() {
        return None;
    }
    haystack.windows(needle.len()).position(|w| w == needle)
}

fn find_dgroup_base(bin: &[u8]) -> Option<usize> {
    const BORLAND: &[u8] = b"Copyright 1991 Borland Intl.";
    const EGAGRAPH_STR: &[u8] = b"EGAGRAPH.CK4\0";
    const CGAGRAPH_STR: &[u8] = b"CGAGRAPH.CK4";

    let mut start = 0usize;
    while let Some(rel) = find_subslice(&bin[start..], BORLAND) {
        let pos = start + rel;
        if pos >= 0x12 {
            let dg = pos - 0x12;
            if dg % 16 == 0 {
                let dgroup = &bin[dg..];
                if find_subslice(dgroup, EGAGRAPH_STR).is_some()
                    && find_subslice(dgroup, CGAGRAPH_STR).is_none()
                {
                    return Some(dg);
                }
            }
        }
        start = pos + 1;
    }
    None
}

fn find_janitor_pages(bin: &[u8], start: usize, end: usize) -> Option<[usize; 4]> {
    let mut pages = [0usize; 4];
    let mut found = 0usize;
    let mut i = start;
    while i < end && found < 4 {
        if bin[i] != 0 {
            pages[found] = i;
            found += 1;
            let z = bin[i..end].iter().position(|&b| b == 0).unwrap_or(end - i);
            i += z + 1;
        } else {
            i += 1;
        }
    }
    if found == 4 { Some(pages) } else { None }
}

fn find_maphead_offset(bin: &[u8], dgroup_base: usize) -> Option<usize> {
    let limit = dgroup_base.checked_sub(MAPHEAD_TILEINFO_SIZE)?;
    let mut off = 0usize;
    while off <= limit {
        if bin[off] == 0xcd && bin[off + 1] == 0xab {
            let mut present = 0usize;
            let mut prev = 0u32;
            let mut first = true;
            let mut ok = true;
            for i in 0..20 {
                let v = read_u32_le(bin, off + 2 + i * 4).ok()?;
                if v == 0xffff_ffff {
                    continue;
                }
                if v >= 0x200_000 || (!first && v <= prev) {
                    ok = false;
                    break;
                }
                first = false;
                prev = v;
                present += 1;
            }
            if ok && present >= 2 {
                for i in 20..100 {
                    let v = read_u32_le(bin, off + 2 + i * 4).ok()?;
                    if v != 0 && v != 0xffff_ffff && v >= 0x200_000 {
                        ok = false;
                        break;
                    }
                }
                if ok {
                    return Some(off);
                }
            }
        }
        off += 16;
    }
    None
}

fn find_egahead(bin: &[u8], maphead_offset: usize) -> Option<(usize, usize, usize, Option<(usize, usize)>)> {
    let mut off = 0usize;
    while off + 12 <= maphead_offset {
        let o0 = read_u24_le(bin, off).ok()?;
        let o1 = read_u24_le(bin, off + 3).ok()?;
        let o2 = read_u24_le(bin, off + 6).ok()?;
        if o0 == 0 && o1 > 0 && o1 < o2 && o2 < 4000 {
            let mut n = 0usize;
            let mut prev = 0u32;
            while off + (n + 1) * 3 <= maphead_offset {
                let v = read_u24_le(bin, off + n * 3).ok()?;
                if v == 0x00ff_ffff {
                    n += 1;
                    continue;
                }
                if v < prev || v > 2_000_000 {
                    break;
                }
                prev = v;
                n += 1;
            }
            if n > 4500 {
                let raw_chunks = n - 1;
                if raw_chunks >= FIXED_NON_PIC_CHUNKS {
                    let raw_pics = raw_chunks - FIXED_NON_PIC_CHUNKS;
                    let pic_gap_at = match raw_pics {
                        115 => None,
                        107 => Some((74, 8)),
                        _ => return None,
                    };
                    return Some((off, raw_chunks, raw_pics, pic_gap_at));
                }
            }
        }
        off += 16;
    }
    None
}

fn is_valid_audiohed(bin: &[u8], off: usize, limit: usize) -> bool {
    if off + 163 * 4 > limit {
        return false;
    }
    let (Ok(o0), Ok(o1), Ok(o2), Ok(o3)) = (
        read_u32_le(bin, off),
        read_u32_le(bin, off + 4),
        read_u32_le(bin, off + 8),
        read_u32_le(bin, off + 12),
    ) else {
        return false;
    };
    if o0 != 0 || o1 == 0 || o1 > o2 || o2 > o3 || o3 >= 1000 {
        return false;
    }
    let mut prev = 0u32;
    for i in 0..156 {
        let Ok(v) = read_u32_le(bin, off + i * 4) else {
            return false;
        };
        if v < prev || v > 500_000 {
            return false;
        }
        prev = v;
    }
    let mut prev_m = 0u32;
    for i in 156..163 {
        let Ok(v) = read_u32_le(bin, off + i * 4) else {
            return false;
        };
        if v == 0 || v < prev_m || v > 500_000 {
            return false;
        }
        prev_m = v;
    }
    true
}

fn find_audiohed(bin: &[u8], egahead_offset: usize) -> Option<usize> {
    if let Some(hint) = egahead_offset.checked_sub(0x290) {
        if is_valid_audiohed(bin, hint, egahead_offset) {
            return Some(hint);
        }
    }
    let mut off = 0usize;
    while off + 163 * 4 <= egahead_offset {
        if is_valid_audiohed(bin, off, egahead_offset) {
            return Some(off);
        }
        off += 16;
    }
    None
}

fn is_complete_huff_tree(dgroup: &[u8], off: usize) -> bool {
    let Ok(r0) = read_u16_le(dgroup, off + 254 * 4) else {
        return false;
    };
    let Ok(r1) = read_u16_le(dgroup, off + 254 * 4 + 2) else {
        return false;
    };
    if r0 >= 510 || r1 >= 510 || r0 == r1 {
        return false;
    }
    let mut nodes = [0u16; 510];
    for (i, slot) in nodes.iter_mut().enumerate() {
        let Ok(v) = read_u16_le(dgroup, off + i * 2) else {
            return false;
        };
        if v >= 510 {
            return false;
        }
        *slot = v;
    }
    let mut visited = [false; 255];
    let mut leaves = [false; 256];
    let mut visited_count = 0usize;
    let mut leaf_count = 0usize;
    let mut stack = [0u16; 256];
    let mut sp = 1usize;
    stack[0] = 510;
    while sp > 0 {
        sp -= 1;
        let cur = stack[sp];
        if cur < 256 {
            let l = cur as usize;
            if !leaves[l] {
                leaves[l] = true;
                leaf_count += 1;
            }
            continue;
        }
        let idx = (cur - 256) as usize;
        if idx >= 255 || visited[idx] {
            return false;
        }
        visited[idx] = true;
        visited_count += 1;
        let b0 = nodes[idx * 2];
        let b1 = nodes[idx * 2 + 1];
        if sp + 2 > stack.len() {
            return false;
        }
        stack[sp] = b0;
        stack[sp + 1] = b1;
        sp += 2;
    }
    visited_count == 255 && leaf_count == 256
}

fn find_huff_dicts(dgroup: &[u8]) -> Option<(usize, usize)> {
    let mut cands = Vec::new();
    let end = dgroup.len().checked_sub(1020)?;
    let mut off = 0usize;
    while off <= end {
        if is_complete_huff_tree(dgroup, off) {
            cands.push(off);
        }
        off += 2;
    }
    if cands.len() < 2 {
        return None;
    }
    for i in 0..cands.len() {
        for j in (i + 1)..cands.len() {
            if cands[j] - cands[i] == 0x400 {
                return Some((cands[i], cands[j]));
            }
        }
    }
    Some((cands[0], cands[1]))
}

fn find_high_scores(dgroup: &[u8]) -> Option<usize> {
    const NEEDLE: &[u8] = b"Id Software";
    let mut start = 0usize;
    while let Some(rel) = find_subslice(&dgroup[start..], NEEDLE) {
        let pos = start + rel;
        if pos + 0x40 <= dgroup.len() && read_u32_le(dgroup, pos + 0x3a).ok() == Some(10_000) {
            return Some(pos);
        }
        start = pos + 1;
    }
    None
}

/// Structurally discovers all table offsets for any unpacked Commander Keen 4 EGA load image
/// (GT v1.4, Apogee v1.4, FormGen v1.4, Apogee v1.0, v1.1/v1.2, or shifted builds).
pub fn detect_exe_edition(bin: &[u8]) -> Result<ExeLayout, FormatError> {
    if bin.len() < MIN_UNPACKED_IMAGE_LEN {
        return Err(FormatError(format!(
            "Unsupported KEEN4 executable: expected unpacked Commander Keen 4 EGA load image (>= 0x{MIN_UNPACKED_IMAGE_LEN:x} bytes), got {} bytes",
            bin.len()
        )));
    }

    let dgroup_base = find_dgroup_base(bin).ok_or_else(|| {
        FormatError(
            "Unsupported KEEN4 executable: could not locate Commander Keen 4 EGA DGROUP signature"
                .into(),
        )
    })?;
    let pre = &bin[..dgroup_base];
    let dgroup = &bin[dgroup_base..];

    let rndtable_offset = find_subslice(pre, &RNDTABLE_PREFIX).ok_or_else(|| {
        FormatError(
            "Unsupported KEEN4 executable: could not locate Commander Keen 4 EGA rndtable".into(),
        )
    })?;

    let intro_story_offset =
        find_subslice(pre, b"Episode Four\n").unwrap_or(rndtable_offset + 0x10e);
    let level_names_start = find_subslice(pre, b"Shadowlands\0").ok_or_else(|| {
        FormatError(
            "Unsupported KEEN4 executable: could not locate Commander Keen 4 EGA level names"
                .into(),
        )
    })?;
    let entry_texts_start = find_subslice(pre, b"Keen enters the\nShadowlands").ok_or_else(|| {
        FormatError(
            "Unsupported KEEN4 executable: could not locate Commander Keen 4 EGA entry texts"
                .into(),
        )
    })?;
    let janitor_start = find_subslice(pre, b"Thanks for going to all").ok_or_else(|| {
        FormatError(
            "Unsupported KEEN4 executable: could not locate Commander Keen 4 EGA janitor text"
                .into(),
        )
    })?;
    let janitor_end = (janitor_start + 0x100).min(dgroup_base);
    let janitor_pages = find_janitor_pages(bin, janitor_start, janitor_end).ok_or_else(|| {
        FormatError(
            "Unsupported KEEN4 executable: could not locate 4 Commander Keen 4 EGA janitor pages"
                .into(),
        )
    })?;

    let maphead_offset = find_maphead_offset(bin, dgroup_base).ok_or_else(|| {
        FormatError(
            "Unsupported KEEN4 executable: could not locate Commander Keen 4 EGA MAPHEAD table"
                .into(),
        )
    })?;
    let (egahead_offset, ega_raw_chunks, ega_raw_pics, pic_gap_at) =
        find_egahead(bin, maphead_offset).ok_or_else(|| {
            FormatError(
                "Unsupported KEEN4 executable: could not locate supported Commander Keen 4 EGA EGAHEAD table (expected 107 or 115 pics)"
                    .into(),
            )
        })?;
    let audiohed_offset = find_audiohed(bin, egahead_offset).ok_or_else(|| {
        FormatError(
            "Unsupported KEEN4 executable: could not locate Commander Keen 4 EGA AUDIOHED table"
                .into(),
        )
    })?;
    let (audiodict_dgroup, egadict_dgroup) = find_huff_dicts(dgroup).ok_or_else(|| {
        FormatError(
            "Unsupported KEEN4 executable: could not locate Commander Keen 4 EGA Huffman dictionaries"
                .into(),
        )
    })?;
    let song_mapping_rel = find_subslice(dgroup, &SONG_MAPPING_BYTES).ok_or_else(|| {
        FormatError(
            "Unsupported KEEN4 executable: could not locate Commander Keen 4 EGA song mapping"
                .into(),
        )
    })?;
    let slope_off = find_subslice(dgroup, &SLOPE_TABLE_BYTES).ok_or_else(|| {
        FormatError(
            "Unsupported KEEN4 executable: could not locate Commander Keen 4 EGA slope table"
                .into(),
        )
    })?;
    let sws_off = find_subslice(dgroup, &SWS_BLOCK_BYTES).ok_or_else(|| {
        FormatError(
            "Unsupported KEEN4 executable: could not locate Commander Keen 4 EGA gameplay tables"
                .into(),
        )
    })?;
    if slope_off < 0x5ae || sws_off + 0x26a2 > dgroup.len() {
        return Err(FormatError(
            "Unsupported KEEN4 executable: Commander Keen 4 EGA DGROUP tables out of bounds".into(),
        ));
    }
    let high_scores_dgroup = find_high_scores(dgroup).ok_or_else(|| {
        FormatError(
            "Unsupported KEEN4 executable: could not locate Commander Keen 4 EGA high score table"
                .into(),
        )
    })?;

    let hs_slice = &dgroup[high_scores_dgroup..high_scores_dgroup + 0x3a];
    let hs_end = hs_slice.iter().position(|&b| b == 0).unwrap_or(hs_slice.len());
    let hs_author = &hs_slice[..hs_end];
    let edition = match (dgroup_base, ega_raw_pics, hs_author) {
        (0x2f350, 115, b"Id Software") => ExeEdition::GtV14,
        (0x2ee70, 115, b"Id Software - '91") => ExeEdition::ApogeeV14,
        (0x2dbf0, 107, b"Id Software - '91") => ExeEdition::ApogeeV10,
        _ => ExeEdition::OtherEga,
    };

    let states_start = u16::try_from(slope_off + 0x100).map_err(|_| {
        FormatError("Unsupported KEEN4 executable: Commander Keen 4 EGA state table offset overflow".into())
    })?;
    let states_max_next = u16::try_from(sws_off + 0x2694).map_err(|_| {
        FormatError("Unsupported KEEN4 executable: Commander Keen 4 EGA state table offset overflow".into())
    })?;
    let wl1 = u16::try_from(sws_off + 0x98).map_err(|_| {
        FormatError("Unsupported KEEN4 executable: Commander Keen 4 EGA state whitelist overflow".into())
    })?;
    let wl2 = u16::try_from(sws_off + 0xb6).map_err(|_| {
        FormatError("Unsupported KEEN4 executable: Commander Keen 4 EGA state whitelist overflow".into())
    })?;

    Ok(ExeLayout {
        edition,
        min_image_len: bin.len(),
        dgroup_base,
        rndtable_offset,
        audiohed_offset,
        audiodict_dgroup,
        egahead_offset,
        egadict_dgroup,
        ega_raw_chunks,
        ega_raw_pics,
        pic_gap_at,
        maphead_offset,
        song_mapping_offset: dgroup_base + song_mapping_rel,
        intro_story_offset,
        level_names_range: (level_names_start, level_names_start + 0x1b0),
        entry_texts_range: (entry_texts_start, entry_texts_start + 0x390),
        janitor_range: (janitor_start, janitor_end),
        janitor_pages,
        slope_table_dgroup: slope_off,
        slope_walk_speed_dgroup: sws_off,
        pole_xvel_dgroup: sws_off + 0x10,
        ammo_per_diff_dgroup: sws_off + 0x16,
        bonus_sfx_dgroup: sws_off + 0x1e,
        bonus_pts_dgroup: sws_off + 0x36,
        bonus_popup_spr_dgroup: sws_off + 0x4e,
        bonus_base_spr_dgroup: sws_off + 0xbe2,
        opposite_dir_dgroup: sws_off + 0x88,
        world_walk_bases_dgroup: sws_off + 0x200,
        world_walk_seq_dgroup: sws_off + 0x210,
        world_swim_bases_dgroup: sws_off + 0x218,
        water_dirs_dgroup: sws_off + 0x228,
        terminator_pal1_dgroup: slope_off - 0x5ae,
        terminator_pal2_dgroup: slope_off - 0x594,
        terminator_pal3_dgroup: slope_off - 0x583,
        terminator_credit_pics_dgroup: slope_off - 0x59c,
        lindsey_header_dgroup: sws_off + 0x7f7,
        lindsey_lines_ptrs_dgroup: sws_off + 0x616,
        cant_swim_dgroup: sws_off + 0x80f,
        got_wetsuit_dgroup: sws_off + 0x81d,
        council_underwater_dgroup: sws_off + 0x985,
        council_normal_dgroup: sws_off + 0x9e9,
        council_replies_ptrs_dgroup: sws_off + 0x61e,
        high_scores_dgroup,
        states_start,
        states_end: sws_off + 0x26a2,
        states_max_next,
        code_min: 0x05000,
        code_max: rndtable_offset as u32,
        zero_state_whitelist: [states_start, wl1, wl2],
    })
}

fn dir_has_file_ci(dir: &Path, name: &str) -> bool {
    if dir.join(name).is_file() {
        return true;
    }
    let Ok(entries) = std::fs::read_dir(dir) else {
        return false;
    };
    entries
        .flatten()
        .any(|e| e.file_name().to_string_lossy().eq_ignore_ascii_case(name) && e.path().is_file())
}

/// Finds a supported Keen 4 executable in `dir` (case-insensitive).
pub fn find_game_exe(dir: &Path) -> Option<PathBuf> {
    const CANDIDATES: [&str; 4] = ["KEEN4.EXE", "KEEN4E.EXE", "KEEN4U.EXE", "keen4.bin"];
    for name in CANDIDATES {
        let direct = dir.join(name);
        if direct.is_file() {
            return Some(direct);
        }
    }
    let entries = std::fs::read_dir(dir).ok()?;
    let files: Vec<PathBuf> = entries
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.is_file())
        .collect();
    for name in CANDIDATES {
        if let Some(p) = files.iter().find(|p| {
            p.file_name()
                .map(|n| n.to_string_lossy().eq_ignore_ascii_case(name))
                .unwrap_or(false)
        }) {
            return Some(p.clone());
        }
    }
    None
}

/// Resolves a game directory (`base`, `base/gt`, `base/apogee-1.4`, `base/apogee`, or any
/// sorted immediate subdirectory) that contains `EGAGRAPH.CK4`.
pub fn resolve_game_dir(base: &Path) -> PathBuf {
    if dir_has_file_ci(base, "EGAGRAPH.CK4") {
        return base.to_path_buf();
    }
    for sub in ["gt", "apogee-1.4", "apogee"] {
        let candidate = base.join(sub);
        if dir_has_file_ci(&candidate, "EGAGRAPH.CK4") {
            return candidate;
        }
    }
    if let Ok(entries) = std::fs::read_dir(base) {
        let mut subdirs: Vec<PathBuf> = entries
            .flatten()
            .map(|e| e.path())
            .filter(|p| p.is_dir())
            .collect();
        subdirs.sort();
        for dir in subdirs {
            if dir_has_file_ci(&dir, "EGAGRAPH.CK4") {
                return dir;
            }
        }
    }
    base.to_path_buf()
}
