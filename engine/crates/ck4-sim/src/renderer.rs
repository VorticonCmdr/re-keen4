use crate::sim::KeenSim;
use crate::sprites::{
    actor_sprite, keen_level_sprite, world_keen_sprite, SPR_SCOREBOX, SPR_STUN_STARS,
    SPR_WORLD_FLAG,
};
use crate::types::{GameMode, CLASSIC_H, CLASSIC_W, WIDE_H, WIDE_W};
use ck4_formats::{FontAsset, IndexedBitmap, Keen4Assets, TRANSPARENT};

pub fn frame_dimensions(widescreen: bool) -> (usize, usize) {
    if widescreen {
        (WIDE_W, WIDE_H)
    } else {
        (CLASSIC_W, CLASSIC_H)
    }
}

pub fn render_frame(sim: &KeenSim, assets: &Keen4Assets, out_rgba: &mut Vec<u8>) -> (usize, usize) {
    let (w, h) = frame_dimensions(sim.display.widescreen);
    out_rgba.resize(w * h * 4, 0);
    let pal = sim.display.palette.rgba_table();

    match &sim.state.mode {
        GameMode::TitleScreen => {
            fill_solid(out_rgba, pal[0]);
            if let Some(title) = assets.ega.pic_by_chunk(109) {
                let ox = (w as i32 - title.width as i32) / 2;
                let oy = (h as i32 - title.height as i32) / 2;
                blit_indexed(out_rgba, w, h, title, ox, oy, &pal);
            }
            let blink = (sim.state.anim_tick / 28) % 2 == 0;
            if blink {
                let bx = (w as i32 / 2) - 96;
                let by = h as i32 - 26;
                draw_rect(out_rgba, w, h, bx - 8, by - 3, 208, 16, pal[1]);
                draw_rect_outline(out_rgba, w, h, bx - 8, by - 3, 208, 16, pal[11]);
                if let Some(font) = assets.ega.fonts.first() {
                    draw_keen_text(out_rgba, w, h, font, bx, by, "PRESS SPACE / JUMP TO START", &pal, 14, Some(0));
                }
            }
            return (w, h);
        }
        GameMode::LevelIntro { map_idx, .. } => {
            render_world_and_entities(sim, assets, out_rgba, w, h, &pal);
            let name = assets
                .strings
                .levels
                .get(*map_idx)
                .map(|l| l.name.as_str())
                .unwrap_or("Commander Keen 4");
            let entry = assets
                .strings
                .levels
                .get(*map_idx)
                .map(|l| l.entry_text.as_str())
                .unwrap_or("");
            draw_dialog_box(out_rgba, w, h, assets.ega.fonts.first(), name, entry, &pal);
            return (w, h);
        }
        GameMode::LevelComplete { map_idx, .. } => {
            render_world_and_entities(sim, assets, out_rgba, w, h, &pal);
            let name = assets
                .strings
                .levels
                .get(*map_idx)
                .map(|l| l.name.as_str())
                .unwrap_or("Level");
            let msg = format!("{name}\nCompleted! Returning to Shadowlands...");
            draw_dialog_box(out_rgba, w, h, assets.ega.fonts.first(), "LEVEL CLEARED!", &msg, &pal);
            return (w, h);
        }
        GameMode::Dialog { title, body, .. } => {
            render_world_and_entities(sim, assets, out_rgba, w, h, &pal);
            draw_dialog_box(out_rgba, w, h, assets.ega.fonts.first(), title, body, &pal);
            return (w, h);
        }
        GameMode::GameOver => {
            fill_solid(out_rgba, pal[0]);
            draw_dialog_box(
                out_rgba,
                w,
                h,
                assets.ega.fonts.first(),
                "GAME OVER",
                "Commander Keen ran out of lives!\nPress Jump / Space to start again.",
                &pal,
            );
            return (w, h);
        }
        _ => {}
    }

    render_world_and_entities(sim, assets, out_rgba, w, h, &pal);
    (w, h)
}

fn render_world_and_entities(
    sim: &KeenSim,
    assets: &Keen4Assets,
    out: &mut [u8],
    w: usize,
    h: usize,
    pal: &[[u8; 4]; 16],
) {
    fill_solid(out, pal[0]);
    let cam_x = sim.state.cam_x.round() as i32;
    let cam_y = sim.state.cam_y.round() as i32;

    let min_tx = (cam_x / 16).max(0);
    let max_tx = ((cam_x + w as i32) / 16 + 1).min(sim.state.map_width as i32 - 1);
    let min_ty = (cam_y / 16).max(0);
    let max_ty = ((cam_y + h as i32) / 16 + 1).min(sim.state.map_height as i32 - 1);

    // 1. Background tiles + non-foreground FG tiles
    for ty in min_ty..=max_ty {
        for tx in min_tx..=max_tx {
            let sx = tx * 16 - cam_x;
            let sy = ty * 16 - cam_y;

            let bg_raw = sim.get_bg(tx, ty) as usize;
            let bg_id = animate_tile_id(
                bg_raw,
                &assets.maps.tile_info.bg_anim,
                &assets.maps.tile_info.bg_speed,
                sim.state.anim_tick,
            );
            if let Some(tile) = assets.ega.tile16.get(bg_id) {
                blit_tile16(out, w, h, tile, sx, sy, pal, false);
            }

            let fg_raw = sim.get_fg(tx, ty) as usize;
            if fg_raw > 0 && fg_raw < assets.ega.tile16m.len() {
                let intile = assets.maps.tile_info.fg_intile.get(fg_raw).copied().unwrap_or(0);
                if (intile & 0x80) == 0 {
                    let fg_id = animate_tile_id(
                        fg_raw,
                        &assets.maps.tile_info.fg_anim,
                        &assets.maps.tile_info.fg_speed,
                        sim.state.anim_tick,
                    );
                    if let Some(tile) = assets.ega.tile16m.get(fg_id) {
                        blit_tile16(out, w, h, tile, sx, sy, pal, true);
                    }
                }
            }
        }
    }

    // 2. World flags (on World Map for completed levels) + Entities + Keen
    if matches!(sim.state.mode, GameMode::WorldMap) {
        if let Some(flag_spr) = assets.ega.sprite_by_chunk(SPR_WORLD_FLAG) {
            for ty in min_ty..=max_ty {
                for tx in min_tx..=max_tx {
                    let info = sim.get_info(tx, ty);
                    if (0xc001..=0xc012).contains(&info) {
                        let lvl = (info - 0xc000) as usize;
                        if sim.state.completed_levels.get(lvl).copied().unwrap_or(false) {
                            let sx = tx * 16 - cam_x;
                            let sy = ty * 16 - cam_y - 16;
                            blit_indexed(out, w, h, &flag_spr.bitmap, sx, sy, pal);
                        }
                    }
                }
            }
        }
        let keen_chunk = world_keen_sprite(sim.state.world_dir, sim.state.world_walk_ticks, false);
        if let Some(spr) = assets.ega.sprite_by_chunk(keen_chunk) {
            let sx = sim.state.world_x.round() as i32 - cam_x - spr.meta.orgx as i32;
            let sy = sim.state.world_y.round() as i32 - cam_y - spr.meta.orgy as i32;
            blit_indexed(out, w, h, &spr.bitmap, sx, sy, pal);
        }
    } else {
        for actor in &sim.state.actors {
            if let Some(chunk_id) = actor_sprite(actor, sim.state.anim_tick) {
                if let Some(spr) = assets.ega.sprite_by_chunk(chunk_id) {
                    let sx = actor.x.round() as i32 - cam_x + (spr.meta.orgx / 16) as i32;
                    let sy = actor.y.round() as i32 - cam_y + (spr.meta.orgy / 16) as i32;
                    blit_indexed(out, w, h, &spr.bitmap, sx, sy, pal);
                    if actor.stunned_ticks > 0 {
                        let star_chunk = SPR_STUN_STARS[(sim.state.anim_tick as usize / 6) % 3];
                        if let Some(star) = assets.ega.sprite_by_chunk(star_chunk) {
                            blit_indexed(out, w, h, &star.bitmap, sx, sy - 8, pal);
                        }
                    }
                }
            }
        }

        let keen_chunk = keen_level_sprite(&sim.state.keen);
        if let Some(spr) = assets.ega.sprite_by_chunk(keen_chunk) {
            let sx = sim.state.keen.x.round() as i32 - cam_x + (spr.meta.orgx / 16) as i32;
            let sy = sim.state.keen.y.round() as i32 - cam_y + (spr.meta.orgy / 16) as i32;
            blit_indexed(out, w, h, &spr.bitmap, sx, sy, pal);
        }
    }

    // 3. Foreground-priority FG tiles (`fg_intile & 0x80 != 0`)
    for ty in min_ty..=max_ty {
        for tx in min_tx..=max_tx {
            let fg_raw = sim.get_fg(tx, ty) as usize;
            if fg_raw > 0 && fg_raw < assets.ega.tile16m.len() {
                let intile = assets.maps.tile_info.fg_intile.get(fg_raw).copied().unwrap_or(0);
                if (intile & 0x80) != 0 {
                    let sx = tx * 16 - cam_x;
                    let sy = ty * 16 - cam_y;
                    let fg_id = animate_tile_id(
                        fg_raw,
                        &assets.maps.tile_info.fg_anim,
                        &assets.maps.tile_info.fg_speed,
                        sim.state.anim_tick,
                    );
                    if let Some(tile) = assets.ega.tile16m.get(fg_id) {
                        blit_tile16(out, w, h, tile, sx, sy, pal, true);
                    }
                    if sim.debug.fg_priority {
                        draw_rect_outline(out, w, h, sx, sy, 16, 16, pal[13]);
                    }
                }
            }
        }
    }

    // 4. Optional Debug Overlays
    if sim.debug.collision_grid || sim.debug.infoplane_tags {
        for ty in min_ty..=max_ty {
            for tx in min_tx..=max_tx {
                let sx = tx * 16 - cam_x;
                let sy = ty * 16 - cam_y;
                if sim.debug.collision_grid {
                    let fg = sim.get_fg(tx, ty) as usize;
                    let n = assets.maps.tile_info.north_wall.get(fg).copied().unwrap_or(0);
                    let intile = assets.maps.tile_info.fg_intile.get(fg).copied().unwrap_or(0) & 0x7f;
                    if intile == 3 {
                        draw_rect_outline(out, w, h, sx, sy, 16, 16, pal[12]);
                    } else if n > 1 && n < 17 {
                        draw_rect_outline(out, w, h, sx, sy, 16, 16, pal[14]);
                    } else if n == 1 || n == 17 {
                        draw_rect(out, w, h, sx, sy, 16, 2, pal[11]);
                    }
                }
                if sim.debug.infoplane_tags {
                    let info = sim.get_info(tx, ty);
                    if info != 0 {
                        draw_rect(out, w, h, sx + 5, sy + 5, 6, 6, pal[10]);
                    }
                }
            }
        }
    }

    if sim.debug.actor_hitboxes {
        draw_rect_outline(
            out,
            w,
            h,
            sim.state.keen.x.round() as i32 - cam_x + 4,
            sim.state.keen.y.round() as i32 - cam_y,
            16,
            32,
            pal[11],
        );
        for a in &sim.state.actors {
            if a.active {
                draw_rect_outline(
                    out,
                    w,
                    h,
                    a.x.round() as i32 - cam_x,
                    a.y.round() as i32 - cam_y,
                    18,
                    20,
                    pal[12],
                );
            }
        }
    }

    // 5. Floating score popups
    if let Some(font) = assets.ega.fonts.first() {
        for p in &sim.state.popups {
            let sx = p.x.round() as i32 - cam_x;
            let sy = p.y.round() as i32 - cam_y;
            draw_keen_text(out, w, h, font, sx, sy, &p.text, pal, p.color as usize, Some(0));
        }
    }

    // 6. World Map Hovered Level Banner
    if matches!(sim.state.mode, GameMode::WorldMap) {
        if let Some(lvl) = sim.state.hovered_world_level {
            if let Some(info) = assets.strings.levels.get(lvl) {
                if let Some(font) = assets.ega.fonts.first() {
                    let label = format!("ENTER LEVEL {}: {}", lvl, info.name.to_uppercase());
                    let bw = (label.len() as i32 * 7 + 20).min(w as i32 - 16);
                    let bx = (w as i32 - bw) / 2;
                    let by = h as i32 - 22;
                    draw_rect(out, w, h, bx, by, bw, 16, pal[1]);
                    draw_rect_outline(out, w, h, bx, by, bw, 16, pal[14]);
                    draw_keen_text(out, w, h, font, bx + 8, by + 3, &label, pal, 15, Some(0));
                }
            }
        }
    }

    // 7. Authentic Top-Left In-Game Scorebox (chunk 253, 88x32)
    if sim.display.show_scorebox {
        if let Some(sb) = assets.ega.sprite_by_chunk(SPR_SCOREBOX) {
            blit_indexed(out, w, h, &sb.bitmap, 6, 4, pal);
            if let Some(font) = assets.ega.fonts.first() {
                draw_rect(out, w, h, 14, 7, 74, 10, pal[0]);
                draw_rect(out, w, h, 29, 23, 18, 10, pal[0]);
                draw_rect(out, w, h, 69, 23, 18, 10, pal[0]);
                let s_txt = format!("{:07}", sim.state.score);
                draw_keen_text(out, w, h, font, 24, 7, &s_txt, pal, 14, None);
                let l_txt = format!("{:02}", sim.state.lives.max(0));
                draw_keen_text(out, w, h, font, 30, 23, &l_txt, pal, 15, None);
                let a_txt = format!("{:02}", sim.state.ammo.max(0));
                draw_keen_text(out, w, h, font, 70, 23, &a_txt, pal, 11, None);
            }
        }
    }
}

fn animate_tile_id(tile_id: usize, anim: &[i8], speed: &[u8], tick: u64) -> usize {
    let Some(&delta) = anim.get(tile_id) else {
        return tile_id;
    };
    if delta == 0 {
        return tile_id;
    }
    // Walk up to 4-step chain cleanly
    let mut chain = [tile_id; 8];
    let mut len = 1usize;
    let mut cur = tile_id;
    while len < 8 {
        let d = anim.get(cur).copied().unwrap_or(0);
        if d == 0 {
            break;
        }
        let next = (cur as isize + d as isize) as usize;
        if chain[..len].contains(&next) {
            break;
        }
        chain[len] = next;
        len += 1;
        cur = next;
    }
    let delay = speed.get(tile_id).copied().unwrap_or(10).max(4) as u64;
    let frame = ((tick / delay) as usize) % len;
    chain[frame]
}

fn fill_solid(out: &mut [u8], rgba: [u8; 4]) {
    for px in out.chunks_exact_mut(4) {
        px.copy_from_slice(&rgba);
    }
}

fn blit_tile16(
    out: &mut [u8],
    dst_w: usize,
    dst_h: usize,
    tile: &[u8; 256],
    dst_x: i32,
    dst_y: i32,
    pal: &[[u8; 4]; 16],
    masked: bool,
) {
    for ty in 0..16i32 {
        let py = dst_y + ty;
        if py < 0 || py >= dst_h as i32 {
            continue;
        }
        let row_src = (ty as usize) * 16;
        let row_dst = (py as usize) * dst_w;
        for tx in 0..16i32 {
            let px = dst_x + tx;
            if px < 0 || px >= dst_w as i32 {
                continue;
            }
            let c = tile[row_src + tx as usize];
            if masked && c == TRANSPARENT {
                continue;
            }
            let color = pal[(c & 0x0f) as usize];
            let di = (row_dst + px as usize) * 4;
            out[di..di + 4].copy_from_slice(&color);
        }
    }
}

fn blit_indexed(
    out: &mut [u8],
    dst_w: usize,
    dst_h: usize,
    bmp: &IndexedBitmap,
    dst_x: i32,
    dst_y: i32,
    pal: &[[u8; 4]; 16],
) {
    let bw = bmp.width as i32;
    let bh = bmp.height as i32;
    for y in 0..bh {
        let py = dst_y + y;
        if py < 0 || py >= dst_h as i32 {
            continue;
        }
        let row_src = (y as usize) * (bw as usize);
        let row_dst = (py as usize) * dst_w;
        for x in 0..bw {
            let px = dst_x + x;
            if px < 0 || px >= dst_w as i32 {
                continue;
            }
            let c = bmp.pixels[row_src + x as usize];
            if c == TRANSPARENT {
                continue;
            }
            let color = pal[(c & 0x0f) as usize];
            let di = (row_dst + px as usize) * 4;
            out[di..di + 4].copy_from_slice(&color);
        }
    }
}

fn draw_rect(out: &mut [u8], dst_w: usize, dst_h: usize, x: i32, y: i32, rw: i32, rh: i32, color: [u8; 4]) {
    let x0 = x.max(0);
    let y0 = y.max(0);
    let x1 = (x + rw).min(dst_w as i32);
    let y1 = (y + rh).min(dst_h as i32);
    for py in y0..y1 {
        for px in x0..x1 {
            let di = ((py as usize) * dst_w + (px as usize)) * 4;
            out[di..di + 4].copy_from_slice(&color);
        }
    }
}

fn draw_rect_outline(out: &mut [u8], dst_w: usize, dst_h: usize, x: i32, y: i32, rw: i32, rh: i32, color: [u8; 4]) {
    draw_rect(out, dst_w, dst_h, x, y, rw, 1, color);
    draw_rect(out, dst_w, dst_h, x, y + rh - 1, rw, 1, color);
    draw_rect(out, dst_w, dst_h, x, y, 1, rh, color);
    draw_rect(out, dst_w, dst_h, x + rw - 1, y, 1, rh, color);
}

fn draw_dialog_box(
    out: &mut [u8],
    w: usize,
    h: usize,
    font: Option<&FontAsset>,
    title: &str,
    body: &str,
    pal: &[[u8; 4]; 16],
) {
    let bw = (w as i32 - 48).min(276);
    let bh = 86;
    let bx = (w as i32 - bw) / 2;
    let by = (h as i32 - bh) / 2;
    draw_rect(out, w, h, bx + 2, by + 2, bw, bh, pal[0]);
    draw_rect(out, w, h, bx, by, bw, bh, pal[15]);
    draw_rect_outline(out, w, h, bx, by, bw, bh, pal[1]);
    draw_rect_outline(out, w, h, bx + 2, by + 2, bw - 4, bh - 4, pal[9]);
    if let Some(f) = font {
        draw_keen_text(out, w, h, f, bx + 12, by + 10, title, pal, 4, None);
        let mut cy = by + 28;
        for line in body.lines().take(4) {
            draw_keen_text(out, w, h, f, bx + 12, cy, line, pal, 0, None);
            cy += f.height as i32 + 2;
        }
        draw_keen_text(out, w, h, f, bx + 12, by + bh - 16, "[PRESS JUMP / SPACE]", pal, 2, None);
    }
}

pub fn draw_keen_text(
    out: &mut [u8],
    dst_w: usize,
    dst_h: usize,
    font: &FontAsset,
    x: i32,
    y: i32,
    text: &str,
    pal: &[[u8; 4]; 16],
    fg_idx: usize,
    shadow_idx: Option<usize>,
) {
    let mut cx = x;
    let fg = pal[fg_idx & 0x0f];
    let shadow = shadow_idx.map(|s| pal[s & 0x0f]);

    for ch in text.bytes() {
        let code = ch as usize;
        let gw = font.widths[code] as usize;
        let loc = font.locations[code] as usize;
        if gw == 0 {
            continue;
        }
        let rb = gw.div_ceil(8);
        for row in 0..font.height as usize {
            let py = y + row as i32;
            for s in 0..rb {
                let b = font.raw_data.get(loc + row * rb + s).copied().unwrap_or(0);
                let max_bit = 8.min(gw.saturating_sub(s * 8));
                for bit in 0..max_bit {
                    if (b & (0x80 >> bit)) != 0 {
                        let px = cx + (s * 8 + bit) as i32;
                        if let Some(sh) = shadow {
                            if px + 1 >= 0 && px + 1 < dst_w as i32 && py + 1 >= 0 && py + 1 < dst_h as i32 {
                                let si = (((py + 1) as usize) * dst_w + ((px + 1) as usize)) * 4;
                                out[si..si + 4].copy_from_slice(&sh);
                            }
                        }
                        if px >= 0 && px < dst_w as i32 && py >= 0 && py < dst_h as i32 {
                            let di = ((py as usize) * dst_w + (px as usize)) * 4;
                            out[di..di + 4].copy_from_slice(&fg);
                        }
                    }
                }
            }
        }
        cx += gw as i32;
    }
}
