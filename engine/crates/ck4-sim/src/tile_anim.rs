use crate::types::{GameState, TileAnimCell, TileAnimChain};
use ck4_formats::Keen4Assets;

pub const PORTTILESWIDE: i32 = 21;
pub const PORTTILESHIGH: i32 = 14;
pub const MAXANIMTYPES: usize = 65;
pub const MAXANIMTILES: usize = 90;
/// Retail DGROUP offset of `_allanims` (`build/KEEN4.MAP`); non-zero and disjoint from
/// `0x1F`, door/switch coords (`<= 0x7F7F`), and world-map level entries (`0xC001..0xC012`).
pub const ANIM_CHAIN_INFO_BASE: u16 = 0xDE30;
pub const ANIM_CHAIN_INFO_STRIDE: u16 = 4;

#[inline]
pub fn encode_anim_chain_ptr(chain_idx: u16) -> u16 {
    ANIM_CHAIN_INFO_BASE.wrapping_add(chain_idx.saturating_mul(ANIM_CHAIN_INFO_STRIDE))
}

#[inline]
pub fn decode_anim_chain_ptr(info_val: u16, num_chains: usize) -> Option<u16> {
    if info_val < ANIM_CHAIN_INFO_BASE {
        return None;
    }
    let delta = info_val - ANIM_CHAIN_INFO_BASE;
    if delta % ANIM_CHAIN_INFO_STRIDE != 0 {
        return None;
    }
    let idx = delta / ANIM_CHAIN_INFO_STRIDE;
    if (idx as usize) < num_chains {
        Some(idx)
    } else {
        None
    }
}

/// Advances a tile index by `tick` steps using `ID_RF.C:RFL_AnimateTiles` countdown stepping
/// (`anim != 0 && speed != 0`; tiles with `speed == 0` never auto-animate).
pub fn animated_tile_id(tile_id: usize, anim: &[i8], speed: &[u8], tick: u64) -> usize {
    let first_anim = anim.get(tile_id).copied().unwrap_or(0);
    let first_speed = speed.get(tile_id).copied().unwrap_or(0);
    if first_anim == 0 || first_speed == 0 {
        return tile_id;
    }
    let mut cur = tile_id;
    let mut count = first_speed as i32;
    for _ in 0..tick {
        count -= 1;
        let mut guard = 0;
        while count < 1 {
            let d = anim.get(cur).copied().unwrap_or(0) as isize;
            let next = cur as isize + d;
            if next < 0 || (next as usize) >= anim.len() {
                return cur;
            }
            cur = next as usize;
            let spd = speed.get(cur).copied().unwrap_or(0) as i32;
            count += spd;
            guard += 1;
            if guard >= 64 {
                return cur;
            }
        }
    }
    cur
}

/// Port of `ID_RF.C:RF_MarkTileGraphics` — collects unique background & foreground animation chains,
/// stores near chain pointers into `info_plane`, and populates `anim_tile_cells` for the 21x14 viewport.
pub fn init_tile_anims(assets: &Keen4Assets, state: &mut GameState) {
    state.tile_anim_chains.clear();
    state.anim_tile_cells.clear();
    state.anim_tick = 0;

    let bg_anim = &assets.maps.tile_info.bg_anim;
    let bg_speed = &assets.maps.tile_info.bg_speed;
    let fg_anim = &assets.maps.tile_info.fg_anim;
    let fg_speed = &assets.maps.tile_info.fg_speed;

    for (idx, &tile_raw) in state.bg_plane.iter().enumerate() {
        if (tile_raw as i16) < 0 {
            continue;
        }
        let tile = tile_raw as usize;
        let has_anim = bg_anim.get(tile).copied().unwrap_or(0) != 0;
        let spd = bg_speed.get(tile).copied().unwrap_or(0);
        if has_anim {
            if spd != 0 {
                let chain_idx = if let Some(pos) = state
                    .tile_anim_chains
                    .iter()
                    .position(|c| c.current == tile_raw)
                {
                    Some(pos as u16)
                } else if state.tile_anim_chains.len() < MAXANIMTYPES {
                    let pos = state.tile_anim_chains.len() as u16;
                    state.tile_anim_chains.push(TileAnimChain {
                        current: tile_raw,
                        count: spd as i16,
                    });
                    Some(pos)
                } else {
                    crate::obj::quit_game(
                        state,
                        "RF_MarkTileGraphics: Too many unique animated tiles!",
                    );
                    return;
                };
                if let (Some(cidx), Some(slot)) = (chain_idx, state.info_plane.get_mut(idx)) {
                    *slot = encode_anim_chain_ptr(cidx);
                }
            }
            let mut anims = 0i32;
            let mut change = bg_anim.get(tile).copied().unwrap_or(0) as isize;
            let mut next = tile as isize + change;
            while change != 0 && next != tile as isize {
                if next < 0 || (next as usize) >= bg_anim.len() {
                    break;
                }
                change = bg_anim[next as usize] as isize;
                next += change;
                anims += 1;
                if anims > 20 {
                    crate::obj::quit_game(
                        state,
                        &format!("RF_MarkTileGraphics: Unending background animation:{next}"),
                    );
                    return;
                }
            }
        }
    }

    for (idx, &tile_raw) in state.fg_plane.iter().enumerate() {
        if (tile_raw as i16) < 0 {
            continue;
        }
        let tile = tile_raw as usize;
        let has_anim = fg_anim.get(tile).copied().unwrap_or(0) != 0;
        let spd = fg_speed.get(tile).copied().unwrap_or(0);
        if has_anim {
            if spd != 0 {
                let tile_high = tile_raw | 0x8000;
                let chain_idx = if let Some(pos) = state
                    .tile_anim_chains
                    .iter()
                    .position(|c| c.current == tile_high)
                {
                    Some(pos as u16)
                } else if state.tile_anim_chains.len() < MAXANIMTYPES {
                    let pos = state.tile_anim_chains.len() as u16;
                    state.tile_anim_chains.push(TileAnimChain {
                        current: tile_high,
                        count: spd as i16,
                    });
                    Some(pos)
                } else {
                    crate::obj::quit_game(
                        state,
                        "RF_MarkTileGraphics: Too many unique animated tiles!",
                    );
                    return;
                };
                if let (Some(cidx), Some(slot)) = (chain_idx, state.info_plane.get_mut(idx)) {
                    *slot = encode_anim_chain_ptr(cidx);
                }
            }
            let mut anims = 0i32;
            let mut change = fg_anim.get(tile).copied().unwrap_or(0) as isize;
            let mut next = tile as isize + change;
            while change != 0 && next != tile as isize {
                if next < 0 || (next as usize) >= fg_anim.len() {
                    break;
                }
                change = fg_anim[next as usize] as isize;
                next += change;
                anims += 1;
                if anims > 20 {
                    crate::obj::quit_game(
                        state,
                        &format!("RF_MarkTileGraphics: Unending foreground animation:{next}"),
                    );
                    return;
                }
            }
        }
    }

    sync_anim_viewport(assets, state);
}

fn push_anim_cell(
    assets: &Keen4Assets,
    state: &mut GameState,
    idx: usize,
    is_fg: bool,
    tile_raw: u16,
    spd: u8,
) {
    if state
        .anim_tile_cells
        .iter()
        .any(|c| c.index == idx && c.is_fg == is_fg)
    {
        return;
    }
    if state.anim_tile_cells.len() >= MAXANIMTILES {
        crate::obj::quit_game(state, "RF_CheckForAnimTile: No free spots in tilearray!");
        return;
    }
    let info_val = state.info_plane.get(idx).copied().unwrap_or(0);
    let chain = if let Some(cidx) = decode_anim_chain_ptr(info_val, state.tile_anim_chains.len()) {
        cidx
    } else {
        let tile_key = if is_fg { tile_raw | 0x8000 } else { tile_raw };
        if let Some(pos) = state
            .tile_anim_chains
            .iter()
            .position(|c| c.current == tile_key)
        {
            pos as u16
        } else if state.tile_anim_chains.len() < MAXANIMTYPES {
            let pos = state.tile_anim_chains.len() as u16;
            state.tile_anim_chains.push(TileAnimChain {
                current: tile_key,
                count: spd as i16,
            });
            pos
        } else {
            let _ = assets;
            crate::obj::quit_game(state, "RF_MarkTileGraphics: Too many unique animated tiles!");
            return;
        }
    };
    state.anim_tile_cells.push(TileAnimCell {
        index: idx,
        is_fg,
        chain,
    });
}

/// Port of `ID_RF.C:RFL_CheckForAnimTile` — registers animating bg/fg tiles at `(tx, ty)`.
pub fn check_for_anim_tile(assets: &Keen4Assets, state: &mut GameState, tx: i32, ty: i32) {
    let mw = state.map_width as i32;
    let mh = state.map_height as i32;
    if tx < 0 || ty < 0 || tx >= mw || ty >= mh {
        return;
    }
    let idx = (ty as usize) * (mw as usize) + (tx as usize);

    if let Some(&bg_raw) = state.bg_plane.get(idx) {
        let bg = bg_raw as usize;
        let has_anim = assets.maps.tile_info.bg_anim.get(bg).copied().unwrap_or(0) != 0;
        let spd = assets.maps.tile_info.bg_speed.get(bg).copied().unwrap_or(0);
        if has_anim && spd != 0 {
            push_anim_cell(assets, state, idx, false, bg_raw, spd);
        }
    }

    if let Some(&fg_raw) = state.fg_plane.get(idx) {
        let fg = fg_raw as usize;
        let has_anim = assets.maps.tile_info.fg_anim.get(fg).copied().unwrap_or(0) != 0;
        let spd = assets.maps.tile_info.fg_speed.get(fg).copied().unwrap_or(0);
        if has_anim && spd != 0 {
            push_anim_cell(assets, state, idx, true, fg_raw, spd);
        }
    }
}

/// Port of `ID_RF.C:RF_NewPosition` animation sync — clears `anim_tile_cells` and scans the `21x14` viewport.
pub fn sync_anim_viewport(assets: &Keen4Assets, state: &mut GameState) {
    state.anim_tile_cells.clear();
    let ox_tile = state.origin_x >> 8;
    let oy_tile = state.origin_y >> 8;
    for my in 0..PORTTILESHIGH {
        for mx in 0..PORTTILESWIDE {
            check_for_anim_tile(assets, state, ox_tile + mx, oy_tile + my);
        }
    }
}

fn remove_anims_on_x(state: &mut GameState, x: i32) {
    let mw = state.map_width as usize;
    if mw == 0 {
        return;
    }
    state
        .anim_tile_cells
        .retain(|cell| (cell.index % mw) as i32 != x);
}

fn remove_anims_on_y(state: &mut GameState, y: i32) {
    let mw = state.map_width as usize;
    if mw == 0 {
        return;
    }
    state
        .anim_tile_cells
        .retain(|cell| (cell.index / mw) as i32 != y);
}

/// Port of `ID_RF.C:RF_Scroll` animation registration/removal when crossing tile boundaries.
pub fn scroll_anim_viewport(assets: &Keen4Assets, state: &mut GameState, old_ox: i32, old_oy: i32) {
    let new_xt = state.origin_x >> 8;
    let new_yt = state.origin_y >> 8;
    let deltax = new_xt - (old_ox >> 8);
    let deltay = new_yt - (old_oy >> 8);

    if deltax.abs() > 1 || deltay.abs() > 1 {
        sync_anim_viewport(assets, state);
        return;
    }
    if deltax == 0 && deltay == 0 {
        return;
    }

    if deltax == 1 {
        let rx = new_xt + PORTTILESWIDE - 1;
        for dy in 0..PORTTILESHIGH {
            check_for_anim_tile(assets, state, rx, new_yt + dy);
        }
        remove_anims_on_x(state, new_xt - 1);
    } else if deltax == -1 {
        let lx = new_xt;
        for dy in 0..PORTTILESHIGH {
            check_for_anim_tile(assets, state, lx, new_yt + dy);
        }
        remove_anims_on_x(state, new_xt + PORTTILESWIDE);
    }

    if deltay == 1 {
        let by = new_yt + PORTTILESHIGH - 1;
        for dx in 0..PORTTILESWIDE {
            check_for_anim_tile(assets, state, new_xt + dx, by);
        }
        remove_anims_on_y(state, new_yt - 1);
    } else if deltay == -1 {
        let ty = new_yt;
        for dx in 0..PORTTILESWIDE {
            check_for_anim_tile(assets, state, new_xt + dx, ty);
        }
        remove_anims_on_y(state, new_yt + PORTTILESHIGH);
    }
}

/// Port of `ID_RF.C:RFL_AnimateTiles` — advances tile animation chains by `state.tics`
/// and writes updated tiles directly into `bg_plane` / `fg_plane`.
pub fn animate_tiles(assets: &Keen4Assets, state: &mut GameState) {
    let tics = state.tics.max(0);
    state.anim_tick = state.anim_tick.wrapping_add(tics as u64);
    let tics_i16 = tics as i16;

    for chain in &mut state.tile_anim_chains {
        if chain.current == 0 {
            break;
        }
        chain.count -= tics_i16;
        let mut guard = 0;
        while chain.count < 1 {
            let is_fg = (chain.current & 0x8000) != 0;
            let mut tile = (chain.current & 0x7fff) as usize;
            let (anim, speed) = if is_fg {
                (&assets.maps.tile_info.fg_anim, &assets.maps.tile_info.fg_speed)
            } else {
                (&assets.maps.tile_info.bg_anim, &assets.maps.tile_info.bg_speed)
            };
            let d = anim.get(tile).copied().unwrap_or(0) as isize;
            let next = tile as isize + d;
            if next < 0 || (next as usize) >= anim.len() {
                break;
            }
            tile = next as usize;
            let spd = speed.get(tile).copied().unwrap_or(0) as i16;
            chain.count = chain.count.wrapping_add(spd);
            chain.current = if is_fg {
                (tile as u16) | 0x8000
            } else {
                tile as u16
            };
            guard += 1;
            if guard >= 64 {
                break;
            }
        }
    }

    for cell in &state.anim_tile_cells {
        let Some(ch) = state.tile_anim_chains.get(cell.chain as usize) else {
            continue;
        };
        let tile = ch.current & 0x7fff;
        if cell.is_fg {
            if let Some(slot) = state.fg_plane.get_mut(cell.index) {
                *slot = tile;
            }
        } else if let Some(slot) = state.bg_plane.get_mut(cell.index) {
            *slot = tile;
        }
    }
}

fn remove_anims_in_block(state: &mut GameState, tx: i32, ty: i32, w: i32, h: i32) {
    let mw = state.map_width as usize;
    if mw == 0 {
        return;
    }
    state.anim_tile_cells.retain(|cell| {
        let cx = (cell.index % mw) as i32;
        let cy = (cell.index / mw) as i32;
        !(cx >= tx && cx < tx + w && cy >= ty && cy < ty + h)
    });
}

/// Port of `ID_RF.C` `RF_MemToMap` (`mod16_0F13`): writes a rectangular block of tile IDs
/// into `plane` (`0 = bg`, `1 = fg`, `2 = info`) at `(tx, ty)` and re-registers viewport anims.
pub fn mem_to_map(
    assets: &Keen4Assets,
    state: &mut GameState,
    plane: usize,
    tx: i32,
    ty: i32,
    w: i32,
    h: i32,
    src: &[u16],
) {
    remove_anims_in_block(state, tx, ty, w, h);
    let mw = state.map_width as i32;
    let mh = state.map_height as i32;
    let ox_tile = state.origin_x >> 8;
    let oy_tile = state.origin_y >> 8;
    let mut si = 0usize;
    for dy in 0..h {
        let y = ty + dy;
        for dx in 0..w {
            let x = tx + dx;
            let val = src.get(si).copied().unwrap_or(0);
            si += 1;
            if x >= 0 && x < mw && y >= 0 && y < mh {
                let idx = (y as usize) * (mw as usize) + (x as usize);
                match plane {
                    0 => {
                        if let Some(slot) = state.bg_plane.get_mut(idx) {
                            *slot = val;
                        }
                    }
                    1 => {
                        if let Some(slot) = state.fg_plane.get_mut(idx) {
                            *slot = val;
                        }
                    }
                    2 => {
                        if let Some(slot) = state.info_plane.get_mut(idx) {
                            *slot = val;
                        }
                    }
                    _ => {}
                }
                let xspot = x - ox_tile;
                let yspot = y - oy_tile;
                if (0..PORTTILESWIDE).contains(&xspot) && (0..PORTTILESHIGH).contains(&yspot) {
                    check_for_anim_tile(assets, state, x, y);
                }
            }
        }
    }
}

/// Helper to look up `fg_plane` tile ID safely.
pub fn fg_at(state: &GameState, tx: i32, ty: i32) -> usize {
    if tx < 0 || ty < 0 || tx >= state.map_width as i32 || ty >= state.map_height as i32 {
        return 0;
    }
    let idx = ty as usize * state.map_width as usize + tx as usize;
    state.fg_plane.get(idx).copied().unwrap_or(0) as usize
}

/// Helper to look up `info_plane` value safely.
pub fn info_at(state: &GameState, tx: i32, ty: i32) -> u16 {
    if tx < 0 || ty < 0 || tx >= state.map_width as i32 || ty >= state.map_height as i32 {
        return 0;
    }
    let idx = ty as usize * state.map_width as usize + tx as usize;
    state.info_plane.get(idx).copied().unwrap_or(0)
}

pub fn set_info_at(state: &mut GameState, tx: i32, ty: i32, val: u16) {
    if tx < 0 || ty < 0 || tx >= state.map_width as i32 || ty >= state.map_height as i32 {
        return;
    }
    let idx = ty as usize * state.map_width as usize + tx as usize;
    if let Some(slot) = state.info_plane.get_mut(idx) {
        *slot = val;
    }
}

pub fn north_at(assets: &Keen4Assets, state: &GameState, tx: i32, ty: i32) -> i16 {
    let fg = fg_at(state, tx, ty);
    assets.maps.tile_info.north_wall.get(fg).copied().unwrap_or(0) as i16
}

pub fn south_at(assets: &Keen4Assets, state: &GameState, tx: i32, ty: i32) -> i16 {
    let fg = fg_at(state, tx, ty);
    assets.maps.tile_info.south_wall.get(fg).copied().unwrap_or(0) as i16
}

pub fn east_at(assets: &Keen4Assets, state: &GameState, tx: i32, ty: i32) -> i16 {
    let fg = fg_at(state, tx, ty);
    assets.maps.tile_info.east_wall.get(fg).copied().unwrap_or(0) as i16
}

pub fn west_at(assets: &Keen4Assets, state: &GameState, tx: i32, ty: i32) -> i16 {
    let fg = fg_at(state, tx, ty);
    assets.maps.tile_info.west_wall.get(fg).copied().unwrap_or(0) as i16
}

pub fn intile_at(assets: &Keen4Assets, state: &GameState, tx: i32, ty: i32) -> u8 {
    let fg = fg_at(state, tx, ty);
    assets.maps.tile_info.fg_intile.get(fg).copied().unwrap_or(0)
}

/// Port of `ID_RF.C` `RF_MapToMap` (`rf_0D63`): copies a `w x h` tile rectangle across
/// background (`bg_plane`), foreground (`fg_plane`), and info (`info_plane`), accounting for viewport anims.
pub fn map_to_map(
    assets: &Keen4Assets,
    state: &mut GameState,
    srcx: i32,
    srcy: i32,
    dstx: i32,
    dsty: i32,
    w: i32,
    h: i32,
) {
    remove_anims_in_block(state, dstx, dsty, w, h);
    let mw = state.map_width as i32;
    let mh = state.map_height as i32;
    let ox_tile = state.origin_x >> 8;
    let oy_tile = state.origin_y >> 8;
    for dy in 0..h {
        let sy = srcy + dy;
        let ty = dsty + dy;
        if sy < 0 || sy >= mh || ty < 0 || ty >= mh {
            continue;
        }
        for dx in 0..w {
            let sx = srcx + dx;
            let tx = dstx + dx;
            if sx < 0 || sx >= mw || tx < 0 || tx >= mw {
                continue;
            }
            let sidx = (sy as usize) * (mw as usize) + (sx as usize);
            let didx = (ty as usize) * (mw as usize) + (tx as usize);
            if sidx != didx {
                if let (Some(&b), Some(&f), Some(&i)) = (
                    state.bg_plane.get(sidx),
                    state.fg_plane.get(sidx),
                    state.info_plane.get(sidx),
                ) {
                    if state.bg_plane[didx] != b
                        || state.fg_plane[didx] != f
                        || state.info_plane[didx] != i
                    {
                        state.bg_plane[didx] = b;
                        state.fg_plane[didx] = f;
                        state.info_plane[didx] = i;
                    }
                }
            }
            let xspot = tx - ox_tile;
            let yspot = ty - oy_tile;
            if (0..PORTTILESWIDE).contains(&xspot) && (0..PORTTILESHIGH).contains(&yspot) {
                check_for_anim_tile(assets, state, tx, ty);
            }
        }
    }
}
