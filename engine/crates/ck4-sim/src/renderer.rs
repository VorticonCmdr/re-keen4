//! Pixel-accurate Commander Keen 4 EGA/VGA renderer across all 14 game modes,
//! 320x200 classic and 426x240 widescreen viewports, layered sprite priorities,
//! authentic `TILE8` ScoreBox & window frames, Terminator/StarWars effects, and debug overlays.

use ck4_formats::{
    FontAsset, IndexedBitmap, Keen4Assets, PalettePreset, MASK_OR_FLAG, TRANSPARENT,
};

use crate::attract::{
    card_meta, parse_help_pages, scan_four_nums, scan_three_nums, scan_two_nums, skip_to_eol,
    PanelCardMeta, BALL_MAX_X, BALL_MAX_Y, BALL_MIN_X, BALL_MIN_Y, C_PADDLE_Y, ENDTEXT_CHUNK,
    HELP_ARTICLE_CHUNKS, HELP_MENU_TITLES, K_PADDLE_Y, PADDLE_PANEL_EX, PADDLE_PANEL_EY,
    PADDLE_PANEL_SX, PADDLE_PANEL_SY,
};
use crate::obj::{ACTIVE_NO, CLASS_BERKELOID};
use crate::sim::KeenSim;
use crate::types::{
    ControlCard, ControlDialog, DialogSpeaker, GameMode, TerminatorPhase, CLASSIC_H, CLASSIC_W,
    WIDE_H, WIDE_W,
};

/// Authentic 6-level EGA palette register tables (`ID_VW.C:colors[0..6]`, black fade 0..=3 + white flash 4..=5).
pub const EGA_FADE_PALETTES: [[u8; 16]; 6] = [
    [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0],
    [0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 2, 3, 4, 5, 6, 7],
    [
        0, 0, 0, 0, 0, 0, 0, 0, 0x18, 0x19, 0x1a, 0x1b, 0x1c, 0x1d, 0x1e, 0x1f,
    ],
    [
        0, 1, 2, 3, 4, 5, 6, 7, 0x18, 0x19, 0x1a, 0x1b, 0x1c, 0x1d, 0x1e, 0x1f,
    ],
    [
        0, 1, 2, 3, 4, 5, 6, 7, 0x1f, 0x1f, 0x1f, 0x1f, 0x1f, 0x1f, 0x1f, 0x1f,
    ],
    [0x1f; 16],
];

/// Returns the RGBA lookup table for `preset` at EGA `fade_level` (`0..=5`).
pub fn fade_palette(preset: PalettePreset, fade_level: u8) -> [[u8; 4]; 16] {
    let idx = (fade_level as usize).min(5);
    preset.remap_ega_registers(&EGA_FADE_PALETTES[idx])
}

/// Horizontal EGA CRTC pel-pan shift (`panx & xpanmask` in `ID_RF.C:939, 2217`), in pixels (`0, 2, 4, 6`).
pub fn ega_pel_pan(state: &crate::types::GameState) -> i32 {
    if state.nopanflag {
        0
    } else {
        (state.origin_x >> 4) & 6
    }
}

fn fade_ega_registers(regs: &[u8; 16], fade_level: u8) -> [u8; 16] {
    let mut out = [0u8; 16];
    for (i, &r) in regs.iter().enumerate() {
        out[i] = match fade_level {
            0 => 0,
            1 => {
                if r > 0x10 {
                    r & 0x0f
                } else {
                    0
                }
            }
            2 => {
                if r > 0x10 {
                    r
                } else {
                    0
                }
            }
            3 => r,
            4 => {
                if r > 0x10 {
                    0x1f
                } else {
                    r
                }
            }
            _ => 0x1f,
        };
    }
    out
}

fn apply_fade_remap(out: &mut [u8], base_pal: &[[u8; 4]; 16], pal: &[[u8; 4]; 16]) {
    for px in out.chunks_exact_mut(4) {
        if let Some(idx) = base_pal.iter().position(|c| *c == px) {
            px.copy_from_slice(&pal[idx]);
        }
    }
}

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
    let pal = fade_palette(sim.display.palette, sim.state.fade_level);

    match &sim.state.mode {
        GameMode::TerminatorIntro { phase, .. } => {
            render_terminator_intro(phase, sim.display.palette, assets, out_rgba, w, h);
        }
        GameMode::TitleScreen { .. } => {
            render_title_screen(assets, out_rgba, w, h, &pal);
        }
        GameMode::StarWarsCrawl { scroll_acc, .. } => {
            render_star_wars(
                *scroll_acc,
                sim.display.palette,
                sim.state.fade_level,
                assets,
                out_rgba,
                w,
                h,
            );
        }
        GameMode::HighScores {
            entering_slot,
            cursor_blink,
            edit_cursor,
            ..
        } => {
            let base_pal = sim.display.palette.rgba_table();
            render_world_and_entities(sim, assets, out_rgba, w, h, &base_pal, false);
            render_high_scores(
                sim,
                assets,
                out_rgba,
                w,
                h,
                &base_pal,
                *entering_slot,
                *cursor_blink,
                *edit_cursor,
            );
            if sim.state.fade_level != 3 {
                apply_fade_remap(out_rgba, &base_pal, &pal);
            }
        }
        GameMode::ControlPanel { .. } => {
            render_control_panel(sim, assets, out_rgba, w, h, &pal);
        }
        GameMode::HelpViewer {
            article,
            menu_cursor,
            page_idx,
            anim_tick,
            is_endtext,
            ..
        } => {
            render_help_viewer(
                assets,
                out_rgba,
                w,
                h,
                &pal,
                *article,
                *menu_cursor,
                *page_idx,
                *anim_tick,
                *is_endtext,
            );
        }
        GameMode::StatusScreen { scroll_y, .. } => {
            render_world_and_entities(sim, assets, out_rgba, w, h, &pal, true);
            let pelpan = ega_pel_pan(&sim.state);
            let ox = (w as i32 - CLASSIC_W as i32) / 2 - pelpan;
            let oy = (h as i32 - CLASSIC_H as i32) / 2;
            render_status_screen(sim, assets, out_rgba, w, h, ox, oy, *scroll_y, &pal);
        }
        GameMode::RetryMenu {
            map_idx,
            selected,
            blink_tick,
        } => {
            render_world_and_entities(sim, assets, out_rgba, w, h, &pal, true);
            let pelpan = ega_pel_pan(&sim.state);
            render_retry_menu(assets, out_rgba, w, h, *map_idx, *selected, *blink_tick, pelpan, &pal);
        }
        GameMode::PaddleWar {
            kx,
            cx,
            bx,
            by,
            ball,
            kscore,
            cscore,
            result,
            ..
        } => {
            render_world_and_entities(sim, assets, out_rgba, w, h, &pal, false);
            render_paddle_war(
                assets, out_rgba, w, h, &pal, *kx, *cx, *bx, *by, *ball, *kscore, *cscore, *result,
            );
        }
        GameMode::LevelIntro { map_idx, anim_step, .. } => {
            render_world_and_entities(sim, assets, out_rgba, w, h, &pal, false);
            let pelpan = ega_pel_pan(&sim.state);
            render_level_intro(assets, out_rgba, w, h, *map_idx, *anim_step, pelpan, &pal);
        }
        GameMode::NpcDialog { pages, page_idx, .. } => {
            render_world_and_entities(sim, assets, out_rgba, w, h, &pal, true);
            let pelpan = ega_pel_pan(&sim.state);
            if let Some(page) = pages.get(*page_idx) {
                render_npc_dialog(assets, out_rgba, w, h, page, pelpan, &pal);
            }
        }
        GameMode::GameOver { .. } => {
            render_world_and_entities(sim, assets, out_rgba, w, h, &pal, true);
            let pelpan = ega_pel_pan(&sim.state);
            let (wx, wy, ww, wh) = draw_us_center_window(assets, out_rgba, w, h, 0x10, 3, pelpan, &pal);
            if let Some(f) = assets.ega.fonts.first() {
                let py = wy + ((wh - f.height as i32) / 2);
                draw_cprint(out_rgba, w, h, f, wx, py, ww, "Game Over!", &pal, 0);
            }
        }
        GameMode::WorldMap | GameMode::PlayingLevel | GameMode::DemoPlayback { .. } => {
            render_world_and_entities(sim, assets, out_rgba, w, h, &pal, true);
        }
        GameMode::DebugWarpPrompt { input, .. } => {
            render_world_and_entities(sim, assets, out_rgba, w, h, &pal, true);
            let pelpan = ega_pel_pan(&sim.state);
            let (wx, wy, ww, _wh) = draw_us_center_window(assets, out_rgba, w, h, 0x1a, 3, pelpan, &pal);
            if let Some(f) = assets.ega.fonts.first() {
                draw_keen_text(
                    out_rgba,
                    w,
                    h,
                    f,
                    wx,
                    wy + 6,
                    "  Warp to which level(1-18):",
                    &pal,
                    0,
                    None,
                );
                let val_x = wx + ww / 2 - 12;
                let val_y = wy + 6 + f.height as i32;
                draw_keen_text(out_rgba, w, h, f, val_x, val_y, input, &pal, 0, None);
            }
        }
    }

    (w, h)
}

fn render_terminator_intro(
    phase: &TerminatorPhase,
    preset: PalettePreset,
    assets: &Keen4Assets,
    out: &mut [u8],
    w: usize,
    h: usize,
) {
    let base_pal = preset.rgba_table();
    let ox = (w as i32 - CLASSIC_W as i32) / 2;
    let oy = (h as i32 - CLASSIC_H as i32) / 2;

    match phase {
        TerminatorPhase::Pan {
            acc,
            lim,
            credit_idx,
            credit_y,
            credit_step,
            ..
        } => {
            let pal = preset.remap_ega_registers(
                &assets.exe.terminator_pal2[..16]
                    .try_into()
                    .unwrap_or([0; 16]),
            );
            fill_solid(out, pal[0]);

            let mut buf = vec![0u8; CLASSIC_W * CLASSIC_H];
            if let Some(cmd) = assets.ega.terminator_commander.as_ref() {
                let g_a0d7 = cmd.width as i32 + 0xc8;
                let xf = (g_a0d7 as i64 * (lim - acc).max(0) as i64 / (*lim).max(1) as i64) as i32;
                draw_terminator_rle_or(&mut buf, CLASSIC_W, CLASSIC_H, &cmd.row_spans, 200 - xf, 0, 0x01, false);
            }
            if let Some(kn) = assets.ega.terminator_keen.as_ref() {
                let t10 = 0x78 - kn.width as i32;
                let t12 = t10 - 0x140;
                let xb = 0x140 + (t12 as i64 * (*acc).min(*lim) as i64 / (*lim).max(1) as i64) as i32;
                draw_terminator_rle_or(&mut buf, CLASSIC_W, CLASSIC_H, &kn.row_spans, xb, 0, 0x02, true);
            }
            if *credit_step >= 0 && *credit_step < 3 {
                let credit_chunk = assets
                    .exe
                    .terminator_credit_pics
                    .get(*credit_idx % 4)
                    .copied()
                    .unwrap_or(0x68) as usize;
                if let Some(pic) = assets.ega.pic_by_chunk(credit_chunk) {
                    let byte_w = (pic.width as i32) >> 3;
                    let cx = (0x14 - (byte_w >> 1)) * 8;
                    let cy = *credit_y - (pic.height as i32 / 2);
                    for row in 0..pic.height as i32 {
                        let dy = cy + row;
                        if dy < 0 || dy >= CLASSIC_H as i32 {
                            continue;
                        }
                        for col in 0..pic.width as i32 {
                            let dx = cx + col;
                            if dx < 0 || dx >= CLASSIC_W as i32 {
                                continue;
                            }
                            let c = pic.pixels[(row as usize) * (pic.width as usize) + (col as usize)];
                            if c != TRANSPARENT {
                                buf[(dy as usize) * CLASSIC_W + (dx as usize)] |= (c & 0x03) << 2;
                            }
                        }
                    }
                }
            }
            for row in 0..CLASSIC_H as i32 {
                let py = oy + row;
                if py < 0 || py >= h as i32 {
                    continue;
                }
                for col in 0..CLASSIC_W as i32 {
                    let px = ox + col;
                    if px < 0 || px >= w as i32 {
                        continue;
                    }
                    let idx = buf[(row as usize) * CLASSIC_W + (col as usize)];
                    let di = ((py as usize) * w + (px as usize)) * 4;
                    out[di..di + 4].copy_from_slice(&pal[(idx as usize) & 0x0f]);
                }
            }
        }
        TerminatorPhase::ScaleUp { step } => {
            let pal = preset.remap_ega_registers(
                &assets.exe.terminator_pal3[..16]
                    .try_into()
                    .unwrap_or([0; 16]),
            );
            fill_solid(out, pal[0]);
            render_terminator_scale_up(assets, *step, &pal, out, w, h, ox, oy);
        }
        TerminatorPhase::Dissolve { step, .. } => {
            fill_solid(out, base_pal[0]);
            render_terminator_scale_up(assets, 30, &base_pal, out, w, h, ox, oy);
            if let Some(title) = assets.ega.pic_by_chunk(109) {
                // Deterministic column permutation matching `K4_MOD02.C:DissolveScreen` (`rand()`).
                let mut col_perm: [usize; CLASSIC_W] = std::array::from_fn(|i| i);
                let mut seed: u32 = 1;
                for i in 0..CLASSIC_W {
                    seed = seed.wrapping_mul(0x015A_4E35).wrapping_add(1);
                    let r = ((seed >> 16) & 0x7FFF) as usize;
                    let j = ((0x140usize * r) >> 15).min(CLASSIC_W - 1);
                    col_perm.swap(i, j);
                }
                let tw = title.width as usize;
                let th = title.height as usize;
                let s = *step as i32;
                for row in 0..CLASSIC_H {
                    if s <= row as i32 {
                        continue;
                    }
                    let revealed = (((s - row as i32).min(0xA1)) * 2).min(CLASSIC_W as i32) as usize;
                    let py = oy + row as i32;
                    if py < 0 || py >= h as i32 || row >= th {
                        continue;
                    }
                    let start = col_perm[row] % CLASSIC_W;
                    for k in 0..revealed {
                        let col = col_perm[(start + k) % CLASSIC_W];
                        if col >= tw {
                            continue;
                        }
                        let px = ox + col as i32;
                        if px < 0 || px >= w as i32 {
                            continue;
                        }
                        let idx = title.pixels[row * tw + col];
                        if idx != TRANSPARENT {
                            let di = ((py as usize) * w + (px as usize)) * 4;
                            out[di..di + 4].copy_from_slice(&base_pal[(idx as usize) & 0x0f]);
                        }
                    }
                }
            }
        }
    }
}

fn draw_terminator_rle_or(
    buf: &mut [u8],
    dst_w: usize,
    dst_h: usize,
    rows: &[Vec<u16>],
    sx: i32,
    sy: i32,
    bit_mask: u8,
    double_even_rows: bool,
) {
    if rows.is_empty() {
        return;
    }
    for ri in 0..dst_h {
        let py = sy + ri as i32;
        if py < 0 || py >= dst_h as i32 {
            continue;
        }
        let src_idx = if double_even_rows {
            (ri & !1).min(rows.len() - 1)
        } else {
            if ri >= rows.len() {
                break;
            }
            ri
        };
        let row = &rows[src_idx];
        let mut x = 0i32;
        let mut draw = false;
        for &run in row {
            let r = run as i32;
            if draw {
                let x0 = (sx + x).max(0);
                let x1 = (sx + x + r).min(dst_w as i32);
                for px in x0..x1 {
                    buf[(py as usize) * dst_w + (px as usize)] |= bit_mask;
                }
            }
            x += r;
            draw = !draw;
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn render_terminator_scale_up(
    assets: &Keen4Assets,
    step: u16,
    pal: &[[u8; 4]; 16],
    out: &mut [u8],
    w: usize,
    h: usize,
    ox: i32,
    oy: i32,
) {
    draw_rect(out, w, h, ox, oy, CLASSIC_W as i32, CLASSIC_H as i32, pal[0]);
    let Some(kn) = assets.ega.terminator_keen.as_ref() else {
        return;
    };
    if kn.row_spans.is_empty() {
        return;
    }
    let cmd = assets.ega.terminator_commander.as_ref();
    let total = 30i32;
    let s = (step as i32).clamp(1, total);
    let end_cur = 0x21i32;
    let cur = if s >= total {
        end_cur
    } else {
        0x100 - (0x100 - end_cur) * s / total
    };
    let t = 0x78i32 - kn.width as i32;
    let inner = if s >= total { 0 } else { t * (total - s) / total };
    let e6 = if s >= total { 4 } else { (s * 4) / total };
    let viewh = ((200 * cur) >> 8).min(CLASSIC_H as i32 - e6);
    let finc = (0x10000i32 / cur.max(1)).max(1);
    let mut facc = 0i32;

    for si in 0..viewh {
        let src_row = ((facc >> 8) as usize).min(kn.row_spans.len().saturating_sub(1));
        facc += finc;
        let py = oy + e6 + si;
        if py < 0 || py >= h as i32 {
            continue;
        }
        // Combined KEEN + 0x50 gap + COMMANDER horizontal spans (`K4_MOD02.C:BuildScaleTables`)
        let mut x = 0i32;
        let mut draw = false;
        for &run in &kn.row_spans[src_row] {
            let r = run as i32;
            if draw {
                let x0 = (ox + inner + ((x * cur) >> 8)).max(ox);
                let x1 = (ox + inner + (((x + r) * cur) >> 8)).min(ox + CLASSIC_W as i32);
                for px in x0.max(0)..x1.min(w as i32) {
                    let di = ((py as usize) * w + (px as usize)) * 4;
                    out[di..di + 4].copy_from_slice(&pal[15]);
                }
            }
            x += r;
            draw = !draw;
        }
        x += 0x50;
        if let Some(c_rle) = cmd.and_then(|c| c.row_spans.get(src_row)) {
            let mut cmd_draw = true;
            for &run in c_rle.iter().skip(1) {
                let r = run as i32;
                if cmd_draw {
                    let x0 = (ox + inner + ((x * cur) >> 8)).max(ox);
                    let x1 = (ox + inner + (((x + r) * cur) >> 8)).min(ox + CLASSIC_W as i32);
                    for px in x0.max(0)..x1.min(w as i32) {
                        let di = ((py as usize) * w + (px as usize)) * 4;
                        out[di..di + 4].copy_from_slice(&pal[15]);
                    }
                }
                x += r;
                cmd_draw = !cmd_draw;
            }
        }
    }
}

pub fn remap_story_char(c: u8) -> u8 {
    match c {
        b'A'..=b'Z' => c.wrapping_add(0xdf),
        b'a'..=b'z' => c.wrapping_add(0xd9),
        b'.' => 0x54,
        b',' => 0x55,
        b'-' => 0x56,
        b'"' => 0x57,
        b' ' => 0x58,
        b'!' => 0x59,
        b'\'' => 0x5a,
        b'\n' => b'\n',
        _ => 0x54,
    }
}

fn render_title_screen(
    assets: &Keen4Assets,
    out: &mut [u8],
    w: usize,
    h: usize,
    pal: &[[u8; 4]; 16],
) {
    fill_solid(out, pal[3]);
    if let Some(title) = assets.ega.pic_by_chunk(109) {
        let ox = (w as i32 - title.width as i32) / 2;
        let oy = (h as i32 - title.height as i32) / 2;
        blit_indexed(out, w, h, title, ox, oy, pal);
    }
}

fn render_star_wars(
    scroll_acc: i32,
    preset: PalettePreset,
    fade_level: u8,
    assets: &Keen4Assets,
    out: &mut [u8],
    w: usize,
    h: usize,
) {
    let raw_regs: [u8; 16] = assets.exe.terminator_pal1[..16].try_into().unwrap_or([0; 16]);
    let regs = fade_ega_registers(&raw_regs, fade_level);
    let pal = preset.remap_ega_registers(&regs);
    fill_solid(out, pal[0]);

    let ox = (w as i32 - CLASSIC_W as i32) / 2;
    let oy = (h as i32 - CLASSIC_H as i32) / 2;
    if let Some(bg) = assets.ega.pic_by_chunk(0x6C) {
        blit_indexed(out, w, h, bg, ox, oy, &pal);
    }

    // Build offscreen story page in Font 2 using remapped tile codes (`K4_MOD02.C:1273-1340`)
    let font = assets.ega.fonts.get(2).or_else(|| assets.ega.fonts.first());
    let Some(font) = font else {
        return;
    };
    let page_w = 336usize; // WindowW = 0x150
    let line_h = (font.height as usize).max(1);
    let lines: Vec<&str> = assets.strings.intro_story.lines().collect();
    let page_h = 1 + lines.len() * line_h;
    let mut page_buf = vec![TRANSPARENT; page_w * page_h];
    for (li, line) in lines.iter().enumerate() {
        let remapped: Vec<u8> = line.bytes().map(remap_story_char).collect();
        let (lw, _) = font.measure_bytes(&remapped);
        let lx = ((page_w as i32) - (lw as i32)) / 2;
        let ly = 1 + (li * line_h) as i32;
        blit_font_bytes_to_indexed(&mut page_buf, page_w, page_h, font, lx, ly, &remapped, 15);
    }

    // Exact `K4_MOD02.C:BuildCompScalers` trapezoid table & `ScalerDriver` (`tics >> 2`)
    let mut scan_w = [2i32; CLASSIC_H];
    let mut leftedge = [0i32; CLASSIC_H];
    let mut a: i64 = 0xa0000;
    let v: i64 = 0xb33;
    let mut b: i64 = 0;
    for s in (0..CLASSIC_H).rev() {
        let w_s = (((a / 2) >> 11) << 1).max(2) as i32;
        scan_w[s] = w_s;
        leftedge[s] = (b >> 11) as i32;
        let inc = 0xa8000 / (w_s as i64);
        b += inc;
        a -= v;
    }

    let acc = (scroll_acc >> 2).max(0);
    for sy in 0..CLASSIC_H {
        let col = acc - leftedge[sy];
        if col < 0 || col >= page_h as i32 {
            continue;
        }
        let py = oy + sy as i32;
        if py < 0 || py >= h as i32 {
            continue;
        }
        let row_w = scan_w[sy].max(1);
        let x0 = ox + 0xa0 - (row_w >> 1);
        let inc_fixed = 0xa8000i64 / (row_w as i64);
        let mut c_fixed = 0i64;
        for dx in 0..row_w {
            let sx = ((c_fixed >> 11) as usize).min(page_w - 1);
            c_fixed += inc_fixed;
            let c = page_buf[(col as usize) * page_w + sx];
            if c != TRANSPARENT {
                let px = x0 + dx;
                if px >= 0 && px < w as i32 {
                    let di = ((py as usize) * w + (px as usize)) * 4;
                    out[di..di + 4].copy_from_slice(&pal[(c as usize) & 0x0f]);
                }
            }
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn render_high_scores(
    sim: &KeenSim,
    assets: &Keen4Assets,
    out: &mut [u8],
    w: usize,
    h: usize,
    pal: &[[u8; 4]; 16],
    entering_slot: Option<usize>,
    cursor_blink: u16,
    edit_cursor: Option<usize>,
) {
    let ox = (w as i32 - CLASSIC_W as i32) / 2;
    let oy = (h as i32 - CLASSIC_H as i32) / 2;
    let Some(font) = assets.ega.fonts.first() else {
        return;
    };

    for (i, entry) in sim.state.high_scores.iter().enumerate() {
        let y = oy + (i as i32 * 16) + 0x33;
        let name_bytes: Vec<u8> = entry
            .name
            .chars()
            .map(|ch| if (ch as u32) <= 0xff { ch as u8 } else { b'?' })
            .collect();
        draw_keen_bytes_xor(out, w, h, font, ox + 0x18, y, &name_bytes, pal, 0x0f);
        if entering_slot == Some(i) && (cursor_blink / 35) % 2 == 0 {
            let cur = edit_cursor.unwrap_or(entry.name.len()).min(entry.name.len());
            let prefix_w = font.measure_str(&entry.name[..cur]).0 as i32;
            let cursor_glyph = if font.widths[0x80] > 0 { 0x80 } else { b'_' };
            draw_keen_bytes_xor(
                out,
                w,
                h,
                font,
                ox + 0x18 + prefix_w - 1,
                y,
                &[cursor_glyph],
                pal,
                0x0f,
            );
        }

        // Council icons (`tile8[0x47]`, `K4_MOD02.C:1549`)
        let count = (entry.completed as usize).min(8);
        for j in 0..count {
            let ix = ox + 0x98 + (j as i32 * 8);
            if let Some(tile) = assets.ega.tile8.get(0x47) {
                blit_tile8(out, w, h, tile, ix, y + 1, pal, false);
            }
        }

        // Gold digit glyphs (`ch + 0x51`) right-aligned at 0x128 (`K4_MOD02.C:Func5F59`, EGA XOR mode)
        let score_str = entry.score.to_string();
        let gold_bytes: Vec<u8> = score_str.bytes().map(|b| b.wrapping_add(0x51)).collect();
        let tw: i32 = gold_bytes
            .iter()
            .map(|&c| font.widths[c as usize] as i32)
            .sum();
        draw_keen_bytes_xor(out, w, h, font, ox + 0x128 - tw, y, &gold_bytes, pal, 0x0f);
    }
}

fn render_help_viewer(
    assets: &Keen4Assets,
    out: &mut [u8],
    w: usize,
    h: usize,
    pal: &[[u8; 4]; 16],
    article: Option<usize>,
    menu_cursor: usize,
    page_idx: usize,
    anim_tick: u16,
    is_endtext: bool,
) {
    fill_solid(out, pal[4]); // Authentic Keen 4 Help red background
    let ox = (w as i32 - CLASSIC_W as i32) / 2;
    let oy = (h as i32 - CLASSIC_H as i32) / 2;

    if let Some(art_idx) = article {
        let raw: &[u8] = if is_endtext {
            if assets.ega.end_text.is_empty() {
                b"^P\nCommander Keen Saved the Oracle!\n^E"
            } else {
                &assets.ega.end_text
            }
        } else {
            assets
                .ega
                .help_texts
                .get(art_idx.min(3))
                .map(|v| v.as_slice())
                .unwrap_or(b"")
        };
        let pages = parse_help_pages(raw);
        let total_pages = pages.len().max(1);
        let cur = page_idx.min(total_pages - 1);
        let page_raw: &[u8] = pages.get(cur).map(|v| v.as_slice()).unwrap_or(b"");
        render_help_page_layout(
            assets,
            out,
            w,
            h,
            pal,
            ox,
            oy,
            page_raw,
            !is_endtext,
            cur + 1,
            total_pages,
            anim_tick,
        );
        if is_endtext {
            let chunk = if (anim_tick / 0x46) % 2 == 0 { 0x2F } else { 0x30 };
            if let Some(pic) = assets.ega.pic_by_chunk(chunk) {
                blit_indexed(out, w, h, pic, ox + (0x12a & !7), oy + 0xb8, pal);
            }
        }
    } else {
        // Exact `K4_MOD05.C:HelpMenu` (frame pics 0x50/0x51/0x52/0x54 + menu pic 6 + cursor 0x2d)
        for (px_off, py_off, cid) in [(0, 0, 0x50), (0, 8, 0x51), (0x138, 8, 0x52), (8, 0xc0, 0x54)] {
            if let Some(pic) = assets.ega.pic_by_chunk(cid) {
                blit_indexed(out, w, h, pic, ox + px_off, oy + py_off, pal);
            }
        }
        if let Some(pic) = assets.ega.pic_by_chunk(6) {
            blit_indexed(out, w, h, pic, ox + 0x60, oy + 8, pal);
        } else if let Some(f) = assets.ega.fonts.first() {
            for (i, title) in HELP_MENU_TITLES.iter().enumerate() {
                draw_keen_text(out, w, h, f, ox + 80, oy + 0x34 + i as i32 * 0x18, title, pal, 14, None);
            }
        }
        if let Some(pic) = assets.ega.pic_by_chunk(0x2d) {
            blit_indexed(out, w, h, pic, ox + 0x30, oy + (menu_cursor as i32) * 0x18 + 0x30, pal);
        }
    }
    let _ = HELP_ARTICLE_CHUNKS;
    let _ = ENDTEXT_CHUNK;
}

/// Exact port of `K4_MOD05.C:PageLayout` (`189..424`).
#[allow(clippy::too_many_arguments)]
fn render_help_page_layout(
    assets: &Keen4Assets,
    out: &mut [u8],
    w: usize,
    h: usize,
    pal: &[[u8; 4]; 16],
    ox: i32,
    oy: i32,
    bytes: &[u8],
    shownumber: bool,
    pagenum: usize,
    numpages: usize,
    anim_tick: u16,
) {
    // Frame window pics (`K4_MOD05.C:370-376`)
    for (px_off, py_off, cid) in [
        (0, 0, 0x50usize),
        (0, 8, 0x51),
        (0x138, 8, 0x52),
        if shownumber { (8, 0xb0, 0x53) } else { (8, 0xc0, 0x54) },
    ] {
        if let Some(pic) = assets.ega.pic_by_chunk(cid) {
            blit_indexed(out, w, h, pic, ox + px_off, oy + py_off, pal);
        }
    }

    let Some(font) = assets.ega.fonts.first() else {
        return;
    };
    let mut left_margin = [0x0ai32; 18];
    let mut right_margin = [0x136i32; 18];
    let mut px = 0x0ai32;
    let mut py = 0x0ai32;
    let mut rowon = 0usize;
    let mut fontcolor = 0x0ausize;
    let mut layout_done = false;
    let mut halted_on_delay = false;
    let mut cum_delay: u16 = 0;

    let mut i = 0usize;
    while i < bytes.len() && (bytes[i] as i8) <= 32 {
        i += 1;
    }
    if bytes.get(i) == Some(&b'^') && bytes.get(i + 1).map(|c| c.to_ascii_uppercase()) == Some(b'P') {
        i = skip_to_eol(bytes, i + 2);
    }

    let next_line = |rowon: &mut usize, px: &mut i32, py: &mut i32, left_margin: &[i32; 18]| -> bool {
        *rowon += 1;
        if *rowon >= 18 {
            true
        } else {
            *px = left_margin[*rowon];
            *py += 10;
            false
        }
    };

    while !layout_done && i < bytes.len() {
        let b = bytes[i];
        if b == b'^' {
            i += 1;
            if i >= bytes.len() {
                break;
            }
            match (bytes[i] as char).to_ascii_uppercase() {
                'P' | 'E' => {
                    layout_done = true;
                }
                'C' => {
                    if let Some(&nb) = bytes.get(i + 1) {
                        if let Some(d) = (nb as char).to_ascii_uppercase().to_digit(16) {
                            fontcolor = d as usize;
                        }
                    }
                    fontcolor ^= 4;
                    i = (i + 2).min(bytes.len());
                }
                'L' => {
                    let (y, x, next_i) = scan_two_nums(bytes, i + 1);
                    rowon = ((y - 10) / 10).clamp(0, 17) as usize;
                    py = (rowon as i32) * 10 + 10;
                    px = x;
                    i = next_i;
                }
                'B' => {
                    let (y, x, bw, bh, next_i) = scan_four_nums(bytes, i + 1);
                    draw_rect(out, w, h, ox + x, oy + y, bw, bh, pal[4]);
                    i = next_i;
                }
                'G' => {
                    let (y, x, chunk, next_i) = scan_three_nums(bytes, i + 1);
                    if let Some(pic) = assets.ega.pic_by_chunk(chunk as usize) {
                        blit_indexed(out, w, h, pic, ox + (x & !7), oy + y, pal);
                        let pic_w = pic.width as i32;
                        let pic_h = pic.height as i32;
                        let mid = x + pic_w / 2;
                        let edge = if mid > 0xa0 { x - 8 } else { x + pic_w + 8 };
                        let r0 = ((y - 10) / 10).max(0) as usize;
                        let r1 = ((y + pic_h - 10) / 10).clamp(0, 17) as usize;
                        for r in r0..=r1 {
                            if mid > 0xa0 {
                                right_margin[r] = edge;
                            } else {
                                left_margin[r] = edge;
                            }
                        }
                        if left_margin[rowon] > px {
                            px = left_margin[rowon];
                        }
                    }
                    i = next_i;
                }
                'T' => {
                    let (y, x, chunk, delay, next_i) = scan_four_nums(bytes, i + 1);
                    cum_delay = cum_delay.saturating_add(delay.max(0) as u16);
                    if anim_tick < cum_delay {
                        layout_done = true;
                        halted_on_delay = true;
                    } else {
                        if let Some(pic) = assets.ega.pic_by_chunk(chunk as usize) {
                            blit_indexed(out, w, h, pic, ox + (x & !7), oy + y, pal);
                        }
                        i = next_i;
                    }
                }
                _ => {}
            }
        } else if (b as i8) <= 32 {
            i += 1;
            if b == b'\n' && next_line(&mut rowon, &mut px, &mut py, &left_margin) {
                layout_done = true;
            }
        } else {
            let start = i;
            while i < bytes.len() && (bytes[i] as i8) > 32 {
                i += 1;
            }
            let word = &bytes[start..i];
            let (wwidth, _) = font.measure_bytes(word);
            let ww = wwidth as i32;
            while px + ww > right_margin[rowon] {
                if next_line(&mut rowon, &mut px, &mut py, &left_margin) {
                    layout_done = true;
                    break;
                }
            }
            if layout_done {
                break;
            }
            draw_keen_bytes_xor(out, w, h, font, ox + px, oy + py, word, pal, fontcolor);
            px += ww;
            while i < bytes.len() && bytes[i] == b' ' {
                px += 7;
                i += 1;
            }
        }
    }

    if shownumber && !halted_on_delay {
        let footer = format!("pg {pagenum} of {numpages}");
        draw_keen_bytes_xor(out, w, h, font, ox + 0xda, oy + 0xba, footer.as_bytes(), pal, 8);
    }
}

fn render_control_panel(
    sim: &KeenSim,
    assets: &Keen4Assets,
    out: &mut [u8],
    w: usize,
    h: usize,
    pal: &[[u8; 4]; 16],
) {
    let GameMode::ControlPanel {
        ref stack,
        ingame,
        ref dialog,
        ref editing_slot,
        flash_tick,
        sound_choice,
        music_choice,
        two_button_firing,
        fix_jerky,
        svga_compat,
        ..
    } = sim.state.mode
    else {
        return;
    };

    fill_solid(out, pal[3]);
    let ox = (w as i32 - CLASSIC_W as i32) / 2;
    let oy = (h as i32 - CLASSIC_H as i32) / 2;

    if let Some(bg) = assets.ega.pic_by_chunk(103) {
        blit_indexed(out, w, h, bg, ox, oy, pal);
    } else {
        draw_rect(out, w, h, ox + PADDLE_PANEL_SX, oy + PADDLE_PANEL_SY, 160, 102, pal[8]);
    }

    let slot_names: [Option<String>; 6] =
        std::array::from_fn(|i| sim.save_slots[i].as_ref().map(|(n, _)| n.clone()));
    let (card, cursor) = stack.last().copied().unwrap_or((ControlCard::Main, 0));
    let meta: PanelCardMeta = card_meta(
        card,
        ingame,
        &slot_names,
        sound_choice,
        music_choice,
        sim.display.show_scorebox,
        two_button_firing,
        fix_jerky,
        svga_compat,
    );

    draw_rect(
        out,
        w,
        h,
        ox + PADDLE_PANEL_SX + 3,
        oy + PADDLE_PANEL_SY + 7,
        PADDLE_PANEL_EX - PADDLE_PANEL_SX - 5,
        1,
        pal[10],
    );
    if let Some(title) = assets.ega.pic_by_chunk(meta.title_chunk) {
        blit_indexed(out, w, h, title, ox + PADDLE_PANEL_SX + 6, oy + PADDLE_PANEL_SY, pal);
    }

    // Bottom legend (`ID_US_2.C:USL_DrawBottom`)
    let font = assets.ega.fonts.get(1).or_else(|| assets.ega.fonts.first());
    draw_rect(
        out,
        w,
        h,
        ox + PADDLE_PANEL_SX + 3,
        oy + PADDLE_PANEL_EY - 17,
        PADDLE_PANEL_EX - PADDLE_PANEL_SX - 5,
        1,
        pal[10],
    );
    if let Some(f) = font {
        let (s1, s2) = if editing_slot.is_some() {
            ("Type name", "Enter accepts")
        } else {
            ("Arrows move", "Enter selects")
        };
        let s3 = if stack.len() > 1 {
            "ESC to back out"
        } else {
            "ESC to quit"
        };
        draw_keen_text(out, w, h, f, ox + PADDLE_PANEL_SX + 4, oy + PADDLE_PANEL_EY - 15, s1, pal, 2, None);
        let (w2, _) = f.measure_str(s2);
        draw_keen_text(out, w, h, f, ox + PADDLE_PANEL_EX - 4 - w2 as i32, oy + PADDLE_PANEL_EY - 15, s2, pal, 2, None);
        let (w3, _) = f.measure_str(s3);
        let lx = ox + PADDLE_PANEL_SX + ((PADDLE_PANEL_EX - PADDLE_PANEL_SX - w3 as i32) / 2);
        draw_keen_text(out, w, h, f, lx, oy + PADDLE_PANEL_EY - 15 + f.height as i32 + 1, s3, pal, 2, None);
    }

    let mut ix = PADDLE_PANEL_SX + meta.x;
    if ix % 8 != 0 {
        ix += 8 - (ix % 8);
    }
    let mut iy = PADDLE_PANEL_SY + meta.y + 12;
    let blink_on = (flash_tick / 35) % 2 == 0;
    const KEY_MOVE_NAMES: [&str; 8] = ["Home", "Up", "PgUp", "Right", "PgDn", "Down", "End", "Left"];
    const KEY_BTN_NAMES: [&str; 3] = ["Ctrl", "Alt", "Space"];

    for (idx, item) in meta.items.iter().enumerate() {
        if item.separated {
            iy += 8;
        }
        let selected = idx == cursor;
        if item.is_slot_box {
            let box_y = PADDLE_PANEL_SY + meta.y + 12 + (item.slot_index as i32) * 11;
            let is_editing = editing_slot.as_ref().map(|(si, _)| *si) == Some(item.slot_index);
            let border_col = if selected && (blink_on || is_editing) { 10 } else { 2 };
            let bw = PADDLE_PANEL_EX - PADDLE_PANEL_SX - 12;
            draw_rect(out, w, h, ox + ix + 1, oy + box_y + 2, bw - 2, 7, pal[8]);
            draw_rect_outline(out, w, h, ox + ix, oy + box_y, bw + 1, 10, pal[border_col]);
            if let Some(f) = font {
                let (txt, tx, col) = if let Some((_, ref edit_buf)) = editing_slot.as_ref().filter(|(si, _)| *si == item.slot_index) {
                    let mut s = edit_buf.clone();
                    if (flash_tick / 35) % 2 == 0 {
                        s.push('_');
                    }
                    (s, ox + ix + 2, 10)
                } else if item.slot_empty {
                    ("Empty".to_string(), ox + ix + 60, if selected { 10 } else { 2 })
                } else {
                    (item.label.clone(), ox + ix + 2, if selected { 10 } else { 2 })
                };
                draw_keen_text(out, w, h, f, tx, oy + box_y + 2, &txt, pal, col, None);
            }
            continue;
        }

        let icon_sel = selected && blink_on;
        let tile_idx = if item.disabled {
            92 + usize::from(icon_sel) + 4
        } else if item.is_radio && !item.pushed {
            92 + usize::from(icon_sel) + 2
        } else {
            92 + usize::from(icon_sel)
        };
        if let Some(t8) = assets.ega.tile8.get(tile_idx) {
            blit_tile8(out, w, h, t8, ox + ix, oy + iy, pal, false);
        }
        if let Some(f) = font {
            let fg = if selected && !item.disabled { 10 } else { 2 };
            draw_keen_text(out, w, h, f, ox + ix + 8, oy + iy + 1, &item.label, pal, fg, None);
            let key_name = match card {
                ControlCard::KeyMovement => KEY_MOVE_NAMES.get(idx).copied(),
                ControlCard::KeyButtons => KEY_BTN_NAMES.get(idx).copied(),
                _ => None,
            };
            if let Some(kname) = key_name {
                draw_rect(out, w, h, ox + ix + 90, oy + iy, 40, 8, pal[fg]);
                draw_rect(out, w, h, ox + ix + 91, oy + iy + 1, 38, 6, pal[8]);
                draw_keen_text(out, w, h, f, ox + ix + 96, oy + iy + 1, kname, pal, fg, None);
            }
        }
        iy += 8;
    }

    if card == ControlCard::Configure {
        if let Some(f) = font {
            let msg = "CONTROL: KEYBOARD";
            let (mw, mh) = f.measure_str(msg);
            let cx = ox + PADDLE_PANEL_SX + ((PADDLE_PANEL_EX - PADDLE_PANEL_SX - mw as i32) / 2);
            let cy = oy + PADDLE_PANEL_EY - 18 - mh as i32;
            draw_keen_text(out, w, h, f, cx, cy, msg, pal, 2, None);
        }
    }

    if let Some(dlg) = dialog {
        if let Some(mask) = assets.ega.picm_by_chunk(121) {
            blit_indexed(out, w, h, mask, ox + (PADDLE_PANEL_SX & !7), oy + PADDLE_PANEL_SY, pal);
        }
        let pw = PADDLE_PANEL_EX - PADDLE_PANEL_SX;
        let ph = PADDLE_PANEL_EY - PADDLE_PANEL_SY;
        if let Some(f) = font {
            match dlg {
                ControlDialog::Confirm { line1, line2, line3, .. } => {
                    let w1 = f.measure_str(line1).0 as i32;
                    let w2 = f.measure_str(line2).0 as i32;
                    let w3 = f.measure_str(line3).0 as i32;
                    let dw = w1.max(w2).max(w3) + 7;
                    let sh = f.height as i32;
                    let dh = sh * 5;
                    let dx = ox + PADDLE_PANEL_SX + (pw - dw) / 2;
                    let dy = oy + PADDLE_PANEL_SY + (ph - dh) / 2;
                    draw_rect(out, w, h, dx, dy, dw + 1, dh + 1, pal[8]);
                    draw_rect_outline(out, w, h, dx - 1, dy - 1, dw + 3, dh + 3, pal[10]);
                    draw_keen_text(out, w, h, f, dx + (dw - w1) / 2, dy + sh + 1, line1, pal, 10, None);
                    draw_rect(out, w, h, dx + 3, dy + sh * 3, dw - 5, 1, pal[10]);
                    draw_keen_text(out, w, h, f, dx + (dw - w2) / 2, dy + sh * 3 + 2, line2, pal, 2, None);
                    draw_keen_text(out, w, h, f, dx + (dw - w3) / 2, dy + sh * 4 + 2, line3, pal, 2, None);
                }
                ControlDialog::Info { line1, line2 } => {
                    let w1 = f.measure_str(line1).0 as i32;
                    let w2 = f.measure_str(line2).0 as i32;
                    let dw = w1.max(w2) + 7;
                    let sh = f.height as i32;
                    let dh = sh * 4;
                    let dx = ox + PADDLE_PANEL_SX + (pw - dw) / 2;
                    let dy = oy + PADDLE_PANEL_SY + (ph - dh) / 2;
                    draw_rect(out, w, h, dx, dy, dw + 1, dh + 1, pal[8]);
                    draw_rect_outline(out, w, h, dx - 1, dy - 1, dw + 3, dh + 3, pal[10]);
                    draw_keen_text(out, w, h, f, dx + (dw - w1) / 2, dy + sh + 1, line1, pal, 10, None);
                    draw_rect(out, w, h, dx + 3, dy + sh * 3, dw - 5, 1, pal[10]);
                    draw_keen_text(out, w, h, f, dx + (dw - w2) / 2, dy + sh * 3 + 2, line2, pal, 2, None);
                }
            }
        }
    }
}

/// Faithful port of `K4_MOD04.C:Func816F` / `Func8669` (`StatusScreen`).
#[allow(clippy::too_many_arguments)]
fn render_status_screen(
    sim: &KeenSim,
    assets: &Keen4Assets,
    out: &mut [u8],
    w: usize,
    h: usize,
    ox: i32,
    oy: i32,
    scroll_y: i32,
    pal: &[[u8; 4]; 16],
) {
    let base_y = oy + scroll_y;
    draw_status_window(assets, out, w, h, ox + 0x40, base_y + 0x10, 0xB8, 0x90, 7, pal);
    if let Some(f) = assets.ega.fonts.first() {
        draw_centered_text(out, w, h, f, ox + 0x50, base_y + 0x1C, 0xA0, "LOCATION", pal, 8);
        draw_rect(out, w, h, ox + 0x4F, base_y + 0x26, 0xA2, 0x14, pal[15]);
        let lvl_name = assets
            .strings
            .levels
            .get(sim.state.current_map)
            .map(|l| l.name.as_str())
            .unwrap_or("Shadowlands");
        let (_, mh) = f.measure_str(lvl_name);
        let lvl_y = base_y + ((0x14 - mh as i32) >> 1) + 0x28 - 2;
        draw_cprint(out, w, h, f, ox + 0x50, lvl_y, 0xA0, lvl_name, pal, 0);

        draw_centered_text(out, w, h, f, ox + 0x50, base_y + 0x3D, 0x40, "SCORE", pal, 8);
        draw_rect(out, w, h, ox + 0x4F, base_y + 0x47, 0x42, 0x0A, pal[0]);
        draw_tile8_number(assets, out, w, h, ox + 0x50, base_y + 0x48, 8, sim.state.score as i32 as i64, pal);

        draw_centered_text(out, w, h, f, ox + 0xB0, base_y + 0x3D, 0x40, "EXTRA", pal, 8);
        draw_rect(out, w, h, ox + 0xAF, base_y + 0x47, 0x42, 0x0A, pal[0]);
        draw_tile8_number(
            assets,
            out,
            w,
            h,
            ox + 0xB0,
            base_y + 0x48,
            8,
            sim.state.next_extra_life as i32 as i64,
            pal,
        );

        draw_centered_text(out, w, h, f, ox + 0x50, base_y + 0x55, 0x40, "RESCUED", pal, 8);
        draw_rect(out, w, h, ox + 0x4F, base_y + 0x5F, 0x42, 0x0A, pal[0]);
        for i in 0..sim.state.council_rescued.min(8) as i32 {
            if let Some(t) = assets.ega.tile8.get(0x28) {
                blit_tile8(out, w, h, t, ox + 0x50 + i * 8, base_y + 0x60, pal, false);
            }
        }

        draw_centered_text(out, w, h, f, ox + 0xB0, base_y + 0x55, 0x40, "LEVEL", pal, 8);
        draw_rect(out, w, h, ox + 0xAF, base_y + 0x5F, 0x42, 0x0A, pal[15]);
        let diff_str = match sim.state.difficulty {
            crate::types::Difficulty::Easy => "Easy",
            crate::types::Difficulty::Normal => "Normal",
            crate::types::Difficulty::Hard => "Hard",
        };
        draw_centered_text(out, w, h, f, ox + 0xB0, base_y + 0x60, 0x40, diff_str, pal, 0);

        draw_keen_text(out, w, h, f, ox + 0x50, base_y + 0x70, "KEYS", pal, 8, None);
        draw_rect(out, w, h, ox + 0x77, base_y + 0x6F, 0x22, 0x0A, pal[0]);
        for (i, &g) in sim.state.gems.iter().enumerate() {
            if g != 0 {
                if let Some(t) = assets.ega.tile8.get(0x24 + i) {
                    blit_tile8(out, w, h, t, ox + 0x78 + (i as i32 * 8), base_y + 0x70, pal, false);
                }
            }
        }

        draw_keen_text(out, w, h, f, ox + 0xB0, base_y + 0x70, "AMMO", pal, 8, None);
        draw_rect(out, w, h, ox + 0xD7, base_y + 0x6F, 0x1A, 0x0A, pal[0]);
        draw_tile8_number(
            assets,
            out,
            w,
            h,
            ox + 0xD8,
            base_y + 0x70,
            3,
            sim.state.ammo as i64,
            pal,
        );

        draw_keen_text(out, w, h, f, ox + 0x50, base_y + 0x80, "KEENS", pal, 8, None);
        draw_rect(out, w, h, ox + 0x7F, base_y + 0x7F, 0x12, 0x0A, pal[0]);
        draw_tile8_number(
            assets,
            out,
            w,
            h,
            ox + 0x80,
            base_y + 0x80,
            2,
            sim.state.lives as i64,
            pal,
        );

        draw_keen_text(out, w, h, f, ox + 0xB0, base_y + 0x80, "DROPS", pal, 8, None);
        draw_rect(out, w, h, ox + 0xE0, base_y + 0x7F, 0x10, 0x0A, pal[0]);
        draw_tile8_number(
            assets,
            out,
            w,
            h,
            ox + 0xE0,
            base_y + 0x80,
            2,
            sim.state.drops as i64,
            pal,
        );

        draw_rect(out, w, h, ox + 0x4F, base_y + 0x8F, 0x42, 0x0A, pal[15]);
        let suit = if sim.state.has_wetsuit { "Wetsuit" } else { "???" };
        draw_centered_text(out, w, h, f, ox + 0x50, base_y + 0x90, 0x40, suit, pal, 0);

        for si in 0..10usize {
            if let Some(t) = assets.ega.tile8.get(si + 0x48) {
                blit_tile8(out, w, h, t, ox + 0xA0 + (si as i32 * 8), base_y + 0x8C, pal, false);
            }
            if let Some(t) = assets.ega.tile8.get(si + 0x52) {
                blit_tile8(out, w, h, t, ox + 0xA0 + (si as i32 * 8), base_y + 0x94, pal, false);
            }
        }
    }

    let g_a877 = scroll_y + 0xa8;
    let clip_y0 = oy;
    let clip_y1 = oy + CLASSIC_H as i32;
    if g_a877 >= 0x48 {
        if let Some(pic) = assets.ega.picm_by_chunk(0x7a) {
            blit_indexed_clipped_y(
                out,
                w,
                h,
                pic,
                ox + 0x28,
                oy + scroll_y,
                clip_y0,
                clip_y1,
                pal,
            );
        }
    }
    if g_a877 > 0x98 {
        if let Some(pic) = assets.ega.picm_by_chunk(0x7b) {
            blit_indexed_clipped_y(
                out,
                w,
                h,
                pic,
                ox + 0x88,
                oy + scroll_y,
                clip_y0,
                clip_y1,
                pal,
            );
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn render_retry_menu(
    assets: &Keen4Assets,
    out: &mut [u8],
    w: usize,
    h: usize,
    map_idx: usize,
    selected: u8,
    blink_tick: u16,
    pelpan: i32,
    pal: &[[u8; 4]; 16],
) {
    let (wx, wy, ww, _wh) = draw_us_center_window(assets, out, w, h, 0x14, 8, pelpan, pal);
    let Some(f) = assets.ega.fonts.first() else {
        return;
    };
    let mut py = wy + 3;
    py = draw_cprint(out, w, h, f, wx, py, ww, "You didn't make it past", pal, 0);
    let bp_2 = py + 0x16;
    let lvl = assets
        .strings
        .levels
        .get(map_idx)
        .map(|l| l.name.as_str())
        .unwrap_or("Level");
    let (_, mh) = f.measure_str(lvl);
    if mh < 0x0f {
        py += 4;
    }
    draw_cprint(out, w, h, f, wx, py, ww, lvl, pal, 0);

    py = bp_2 + 2;
    py = draw_cprint(out, w, h, f, wx, py, ww, "Try Again", pal, 0);
    py += 4;
    let bp_4 = py - 2;
    draw_cprint(out, w, h, f, wx, py, ww, "Exit to Shadowlands", pal, 0);

    let si = if selected == 0 { bp_2 } else { bp_4 };
    let border_col = if ((blink_tick >> 4) & 1) != 0 { 12 } else { 1 };
    draw_rect(out, w, h, wx + 4, si, ww - 7, 2, pal[border_col]);
    draw_rect(out, w, h, wx + 4, si + 0x0c, ww - 7, 2, pal[border_col]);
    draw_rect(out, w, h, wx + 4, si + 1, 2, 0x0b, pal[border_col]);
    draw_rect(out, w, h, wx + ww - 5, si + 1, 2, 0x0b, pal[border_col]);
}

#[allow(clippy::too_many_arguments)]
fn render_paddle_war(
    assets: &Keen4Assets,
    out: &mut [u8],
    w: usize,
    h: usize,
    pal: &[[u8; 4]; 16],
    kx: i32,
    cx: i32,
    bx: i32,
    by: i32,
    ball: bool,
    kscore: u16,
    cscore: u16,
    result: Option<bool>,
) {
    let ox = (w as i32 - CLASSIC_W as i32) / 2;
    let oy = (h as i32 - CLASSIC_H as i32) / 2;
    let pw = PADDLE_PANEL_EX - PADDLE_PANEL_SX;
    let ph = PADDLE_PANEL_EY - PADDLE_PANEL_SY;

    fill_solid(out, pal[3]);
    if let Some(bg) = assets.ega.pic_by_chunk(103) {
        blit_indexed(out, w, h, bg, ox, oy, pal);
    } else {
        draw_rect(out, w, h, ox + PADDLE_PANEL_SX, oy + PADDLE_PANEL_SY, pw, ph, pal[8]);
        draw_rect_outline(
            out,
            w,
            h,
            ox + PADDLE_PANEL_SX,
            oy + PADDLE_PANEL_SY,
            pw,
            ph,
            pal[2],
        );
    }
    if let Some(pic) = assets.ega.pic_by_chunk(100) {
        blit_indexed(
            out,
            w,
            h,
            pic,
            ox + ((PADDLE_PANEL_SX + 56) & !7),
            oy + PADDLE_PANEL_SY,
            pal,
        );
    }
    draw_rect(
        out,
        w,
        h,
        ox + PADDLE_PANEL_SX + 3,
        oy + PADDLE_PANEL_SY + 12,
        pw - 5,
        1,
        pal[10],
    );
    draw_rect(
        out,
        w,
        h,
        ox + PADDLE_PANEL_SX + 3,
        oy + PADDLE_PANEL_EY - 7,
        pw - 5,
        1,
        pal[10],
    );

    let panel_font = assets.ega.fonts.get(1).or_else(|| assets.ega.fonts.first());
    if let Some(f) = panel_font {
        let ktxt = format!("KEEN:{kscore}");
        let ctxt = format!("COMP:{cscore}");
        draw_keen_text(
            out,
            w,
            h,
            f,
            ox + PADDLE_PANEL_SX + 6,
            oy + PADDLE_PANEL_SY + 4,
            &ktxt,
            pal,
            10,
            None,
        );
        draw_keen_text(
            out,
            w,
            h,
            f,
            ox + PADDLE_PANEL_SX + 108,
            oy + PADDLE_PANEL_SY + 4,
            &ctxt,
            pal,
            10,
            None,
        );
    }

    if let Some(paddle) = assets.ega.sprite_by_chunk(124) {
        blit_indexed(out, w, h, &paddle.bitmap, ox + cx, oy + C_PADDLE_Y, pal);
        blit_indexed(out, w, h, &paddle.bitmap, ox + kx, oy + K_PADDLE_Y, pal);
    } else {
        draw_rect(out, w, h, ox + cx, oy + C_PADDLE_Y, 12, 3, pal[15]);
        draw_rect(out, w, h, ox + kx, oy + K_PADDLE_Y, 12, 3, pal[11]);
    }
    if ball {
        let x = bx >> 2;
        let y = by >> 2;
        let spr_id = if (x & 1) != 0 { 126 } else { 125 };
        if let Some(b) = assets.ega.sprite_by_chunk(spr_id) {
            blit_indexed(out, w, h, &b.bitmap, ox + (x & !1), oy + y, pal);
        } else {
            draw_rect(out, w, h, ox + x, oy + y, 4, 4, pal[14]);
        }
    }

    if let Some(won) = result {
        if let Some(mask) = assets.ega.picm_by_chunk(121) {
            blit_indexed(out, w, h, mask, ox + (PADDLE_PANEL_SX & !7), oy + PADDLE_PANEL_SY, pal);
        }
        if let Some(f) = panel_font {
            let s1 = if won { "You won!" } else { "You lost!" };
            let s2 = "Press any key";
            let w1 = f.measure_str(s1).0 as i32;
            let w2 = f.measure_str(s2).0 as i32;
            let dw = w1.max(w2) + 7;
            let sh = f.height as i32;
            let dh = sh * 4;
            let dx = ox + PADDLE_PANEL_SX + (pw - dw) / 2;
            let dy = oy + PADDLE_PANEL_SY + (ph - dh) / 2;
            draw_rect(out, w, h, dx, dy, dw + 1, dh + 1, pal[8]);
            draw_rect_outline(out, w, h, dx - 1, dy - 1, dw + 3, dh + 3, pal[10]);
            draw_keen_text(out, w, h, f, dx + (dw - w1) / 2, dy + sh + 1, s1, pal, 10, None);
            draw_rect(out, w, h, dx + 3, dy + sh * 3, dw - 5, 1, pal[10]);
            draw_keen_text(out, w, h, f, dx + (dw - w2) / 2, dy + sh * 3 + 2, s2, pal, 2, None);
        }
    }
    let _ = (BALL_MIN_X, BALL_MAX_X, BALL_MIN_Y, BALL_MAX_Y);
}

#[allow(clippy::too_many_arguments)]
fn render_level_intro(
    assets: &Keen4Assets,
    out: &mut [u8],
    w: usize,
    h: usize,
    map_idx: usize,
    anim_step: u8,
    pelpan: i32,
    pal: &[[u8; 4]; 16],
) {
    let (wx, wy, ww, wh) = draw_us_center_window(assets, out, w, h, 0x1a, 8, pelpan, pal);
    if let Some(pic) = assets.ega.pic_by_chunk(0x73) {
        blit_indexed(out, w, h, pic, wx, wy, pal);
    }
    if anim_step >= 10 {
        let cd_idx = ((anim_step - 10) / 10).min(4) as usize;
        if let Some(cd_pic) = assets.ega.pic_by_chunk(0x74 + cd_idx) {
            blit_indexed(out, w, h, cd_pic, wx + 0x18, wy + 0x28, pal);
        }
    }
    let entry = assets
        .strings
        .levels
        .get(map_idx)
        .map(|l| l.entry_text.as_str())
        .unwrap_or("Entering Level...");
    if let Some(f) = assets.ega.fonts.first() {
        let (_, mh) = f.measure_str(entry);
        let py = wy + ((wh - mh as i32) >> 1) - 4;
        draw_cprint(out, w, h, f, wx + 0x30, py, ww - 0x30, entry, pal, 0);
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PortraitSide {
    Left,
    Right,
}

/// Exact dialog portrait chunks and left/right alignment (`K4_MOD09.C:250-450`).
pub fn dialog_portrait_spec(speaker: DialogSpeaker) -> (usize, PortraitSide, Option<usize>) {
    match speaker {
        DialogSpeaker::None => (0, PortraitSide::Left, None),
        DialogSpeaker::CouncilElder => (0x6E, PortraitSide::Left, None),
        DialogSpeaker::PrincessLindsey => (0x72, PortraitSide::Left, None),
        DialogSpeaker::KeenNormal => (0x6F, PortraitSide::Right, None),
        DialogSpeaker::KeenThumbsUp => (0x70, PortraitSide::Right, None),
        DialogSpeaker::KeenShocked => (0x6F, PortraitSide::Right, Some(0x71)),
    }
}

fn render_npc_dialog(
    assets: &Keen4Assets,
    out: &mut [u8],
    w: usize,
    h: usize,
    page: &crate::types::DialogPage,
    pelpan: i32,
    pal: &[[u8; 4]; 16],
) {
    let (text_x, text_w, mut cy, wx, wy, ww) = if matches!(page.speaker, DialogSpeaker::None) {
        let (wx, wy, ww, _wh) = draw_us_center_window(assets, out, w, h, 0x14, 7, pelpan, pal);
        (wx, ww, wy + 2, wx, wy, ww)
    } else {
        let (wx, wy, ww, _wh) = draw_us_center_window(assets, out, w, h, 0x1a, 8, pelpan, pal);
        let (portrait_chunk, side, overlay_chunk) = dialog_portrait_spec(page.speaker.clone());
        let slot_w = 0x30i32;
        let (tx, tw, cy0) = match side {
            PortraitSide::Left => (wx + slot_w, ww - slot_w, wy + 6),
            PortraitSide::Right => (wx, ww - slot_w, wy + 12),
        };
        let px = match side {
            PortraitSide::Left => wx,
            PortraitSide::Right => wx + ww - slot_w,
        };
        if let Some(pic) = assets.ega.pic_by_chunk(portrait_chunk) {
            blit_indexed(out, w, h, pic, px, wy, pal);
        }
        if let Some(ov_id) = overlay_chunk {
            if let Some(ov) = assets.ega.pic_by_chunk(ov_id) {
                // `K4_MOD09.C:358`: WindowX + WindowW - 0x28, WindowY + 0x18
                blit_indexed(out, w, h, ov, wx + ww - 0x28, wy + 0x18, pal);
            }
        }
        (tx, tw, cy0, wx, wy, ww)
    };
    if let Some(extra) = page.extra_pic {
        if let Some(pic) = assets.ega.pic_by_chunk(extra as usize) {
            blit_indexed(out, w, h, pic, wx + ww / 2 - pic.width as i32 / 2, wy + 6, pal);
        }
    }
    if let Some(f) = assets.ega.fonts.first() {
        if let Some(hdr) = &page.header {
            cy = draw_cprint(out, w, h, f, text_x, cy, text_w, hdr, pal, 0);
        }
        draw_cprint(out, w, h, f, text_x, cy, text_w, &page.body, pal, 0);
    }
}

fn active_scroll_band(center_tile: i32, blocks: &[i32], min_tile: i32, max_tile: i32) -> (i32, i32) {
    let mut lo = min_tile;
    let mut hi = max_tile;
    for &edge in blocks {
        if edge < center_tile {
            lo = lo.max(edge + 1);
        } else if edge > center_tile {
            hi = hi.min(edge - 1);
        }
    }
    if lo <= hi {
        (lo, hi)
    } else {
        (min_tile, max_tile)
    }
}

fn render_world_and_entities(
    sim: &KeenSim,
    assets: &Keen4Assets,
    out: &mut [u8],
    w: usize,
    h: usize,
    pal: &[[u8; 4]; 16],
    draw_hud: bool,
) {
    fill_solid(out, pal[0]);
    let mw = sim.state.map_width as i32;
    let mh = sim.state.map_height as i32;
    let scroll_mask = if sim.state.nopanflag { !7 } else { !1 };
    let (cam_x, cam_y, band_min_tx, band_max_tx, band_min_ty, band_max_ty, mask_band) =
        if sim.state.current_map == 19 || mw <= 4 || mh <= 4 {
            let ox = (w as i32 - CLASSIC_W as i32) / 2;
            let oy = (h as i32 - CLASSIC_H as i32) / 2;
            (
                ((sim.state.origin_x >> 4) & scroll_mask) - ox,
                (sim.state.origin_y >> 4) - oy,
                0,
                mw - 1,
                0,
                mh - 1,
                false,
            )
        } else {
            let border = 2;
            let dos_x = (sim.state.origin_x >> 4) & scroll_mask;
            let dos_y = sim.state.origin_y >> 4;
            let center_tx = (dos_x + (CLASSIC_W as i32) / 2) / 16;
            let center_ty = (dos_y + (CLASSIC_H as i32) / 2) / 16;
            let (bmin_x, bmax_x) =
                active_scroll_band(center_tx, &sim.state.scroll_blocks_x, border, mw - 1 - border);
            let (bmin_y, bmax_y) =
                active_scroll_band(center_ty, &sim.state.scroll_blocks_y, border, mh - 1 - border);
            let band_x0 = bmin_x * 16;
            let band_x1 = (bmax_x + 1) * 16;
            let band_y0 = bmin_y * 16;
            let band_y1 = (bmax_y + 1) * 16;
            let raw_x = dos_x - ((w as i32 - CLASSIC_W as i32) / 2);
            let raw_y = dos_y - ((h as i32 - CLASSIC_H as i32) / 2);
            let cx = if band_x1 - band_x0 >= w as i32 {
                raw_x.clamp(band_x0, band_x1 - w as i32)
            } else {
                band_x0 - (w as i32 - (band_x1 - band_x0)) / 2
            };
            let cy = if band_y1 - band_y0 >= h as i32 {
                raw_y.clamp(band_y0, band_y1 - h as i32)
            } else {
                band_y0 - (h as i32 - (band_y1 - band_y0)) / 2
            };
            (cx, cy, bmin_x, bmax_x, bmin_y, bmax_y, true)
        };

    let min_tx = cam_x.div_euclid(16).max(band_min_tx);
    let max_tx = ((cam_x + w as i32).div_euclid(16) + 1).min(band_max_tx);
    let min_ty = cam_y.div_euclid(16).max(band_min_ty);
    let max_ty = ((cam_y + h as i32).div_euclid(16) + 1).min(band_max_ty);

    // 1. Background tiles + non-priority foreground tiles (`fg_intile & 0x80 == 0`)
    for ty in min_ty..=max_ty {
        for tx in min_tx..=max_tx {
            let sx = tx * 16 - cam_x;
            let sy = ty * 16 - cam_y;

            let bg_id = sim.get_bg(tx, ty) as usize;
            if let Some(tile) = assets.ega.tile16.get(bg_id) {
                blit_tile16(out, w, h, tile, sx, sy, pal, false);
            }

            let fg_id = sim.get_fg(tx, ty) as usize;
            if fg_id > 0 && fg_id < assets.ega.tile16m.len() {
                let intile = assets
                    .maps
                    .tile_info
                    .fg_intile
                    .get(fg_id)
                    .copied()
                    .unwrap_or(0);
                if (intile & 0x80) == 0 {
                    if let Some(tile) = assets.ega.tile16m.get(fg_id) {
                        blit_tile16(out, w, h, tile, sx, sy, pal, true);
                    }
                }
            }
        }
    }

    // 2. Sprites priority 0..=2 (excluding scoreobj at index 1)
    for pass_prio in 0..=2i16 {
        render_obj_pass(sim, assets, out, w, h, cam_x, cam_y, pal, pass_prio);
    }

    // 3. Foreground-priority FG tiles (`fg_intile & 0x80 != 0`)
    for ty in min_ty..=max_ty {
        for tx in min_tx..=max_tx {
            let fg_id = sim.get_fg(tx, ty) as usize;
            if fg_id > 0 && fg_id < assets.ega.tile16m.len() {
                let intile = assets
                    .maps
                    .tile_info
                    .fg_intile
                    .get(fg_id)
                    .copied()
                    .unwrap_or(0);
                if (intile & 0x80) != 0 {
                    let sx = tx * 16 - cam_x;
                    let sy = ty * 16 - cam_y;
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

    // 4. Sprites priority >= 3
    render_obj_pass(sim, assets, out, w, h, cam_x, cam_y, pal, 3);

    // 5. Optional debug overlays
    if sim.debug.collision_grid || sim.debug.infoplane_tags {
        for ty in min_ty..=max_ty {
            for tx in min_tx..=max_tx {
                let sx = tx * 16 - cam_x;
                let sy = ty * 16 - cam_y;
                if sim.debug.collision_grid {
                    let fg = sim.get_fg(tx, ty) as usize;
                    let n = assets
                        .maps
                        .tile_info
                        .north_wall
                        .get(fg)
                        .copied()
                        .unwrap_or(0);
                    let intile = assets
                        .maps
                        .tile_info
                        .fg_intile
                        .get(fg)
                        .copied()
                        .unwrap_or(0)
                        & 0x7f;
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
        let mut cur = if sim.state.objs.is_empty() { None } else { Some(0usize) };
        let mut guard = 0usize;
        while let Some(idx) = cur {
            if idx >= sim.state.objs.len() || guard >= crate::obj::MAX_ACTORS * 2 {
                break;
            }
            guard += 1;
            let ob = &sim.state.objs[idx];
            if ob.used && idx != 1 && ob.active != ACTIVE_NO {
                let hx = (ob.left >> 4) - cam_x;
                let hy = (ob.top >> 4) - cam_y;
                let hw = ((ob.right - ob.left) >> 4).max(4);
                let hh = ((ob.bottom - ob.top) >> 4).max(4);
                let col = if idx == 0 { pal[11] } else { pal[12] };
                draw_rect_outline(out, w, h, hx, hy, hw, hh, col);
            }
            cur = ob.next;
        }
    }

    if mask_band {
        let vis_x0 = (band_min_tx * 16 - cam_x).clamp(0, w as i32) as usize;
        let vis_x1 = ((band_max_tx + 1) * 16 - cam_x).clamp(0, w as i32) as usize;
        let vis_y0 = (band_min_ty * 16 - cam_y).clamp(0, h as i32) as usize;
        let vis_y1 = ((band_max_ty + 1) * 16 - cam_y).clamp(0, h as i32) as usize;
        for py in 0..h {
            if py < vis_y0 || py >= vis_y1 {
                for px in 0..w {
                    let di = (py * w + px) * 4;
                    out[di..di + 4].copy_from_slice(&pal[0]);
                }
            } else {
                for px in 0..vis_x0 {
                    let di = (py * w + px) * 4;
                    out[di..di + 4].copy_from_slice(&pal[0]);
                }
                for px in vis_x1..w {
                    let di = (py * w + px) * 4;
                    out[di..di + 4].copy_from_slice(&pal[0]);
                }
            }
        }
    }

    // 6. ScoreBox (`F_DFA7`) / Demo sign (`F_E310`)
    if draw_hud && sim.state.current_map != 19 {
        if sim.state.is_demo {
            if let Some(demo_spr) = assets.ega.sprite_by_chunk(0x81) {
                let sx = quantize_sprite_x(
                    (sim.state.origin_x + 0x800 + demo_spr.meta.orgx as i32) >> 4,
                    demo_spr.meta.shifts,
                ) - cam_x;
                let sy = ((sim.state.origin_y + 0x80 + demo_spr.meta.orgy as i32) >> 4) - cam_y;
                blit_indexed(out, w, h, &demo_spr.bitmap, sx, sy, pal);
            }
        } else if sim.display.show_scorebox {
            render_scorebox(sim, assets, out, w, h, pal);
        }
    }
}

pub(crate) fn quantize_sprite_x(pixx: i32, shifts: i16) -> i32 {
    match shifts {
        1 => pixx & !7,
        2 => pixx & !3,
        _ => pixx & !1,
    }
}

#[allow(clippy::too_many_arguments)]
fn render_obj_pass(
    sim: &KeenSim,
    assets: &Keen4Assets,
    out: &mut [u8],
    w: usize,
    h: usize,
    cam_x: i32,
    cam_y: i32,
    pal: &[[u8; 4]; 16],
    pass_prio: i16,
) {
    let mut order: Vec<(usize, usize, u64)> = Vec::new();
    let mut cur = if sim.state.objs.is_empty() { None } else { Some(0usize) };
    let mut guard = 0usize;
    while let Some(idx) = cur {
        if idx >= sim.state.objs.len() || guard >= crate::obj::MAX_ACTORS * 2 {
            break;
        }
        order.push((guard, idx, sim.state.objs[idx].sprite_order));
        guard += 1;
        cur = sim.state.objs[idx].next;
    }
    order.sort_by(|a, b| (b.2, b.0).cmp(&(a.2, a.0)));

    for (_, idx, _) in order {
        let ob = &sim.state.objs[idx];
        if !ob.used || idx == 1 || ob.active == ACTIVE_NO {
            continue;
        }
        let react_addr = assets.exe.state(ob.state).map(|st| st.react_addr);
        let has_react = react_addr.map(|ra| ra != 0).unwrap_or(true);
        if has_react {
            let is_berkeloid_body = matches!(react_addr, Some(0x11307 | 0x11362))
                || (react_addr.is_none() && ob.obclass == CLASS_BERKELOID);
            let eff_prio = if is_berkeloid_body {
                0
            } else {
                ob.priority.clamp(0, 3)
            };
            if eff_prio == pass_prio && ob.shapenum > 0 {
                if let Some(spr) = assets.ega.sprite_by_chunk(ob.shapenum as usize) {
                    let y_extra = if is_berkeloid_body { ob.temp1 } else { 0 };
                    let sx = quantize_sprite_x((ob.x + spr.meta.orgx as i32) >> 4, spr.meta.shifts) - cam_x;
                    let sy = (((ob.y + y_extra) + spr.meta.orgy as i32) >> 4) - cam_y;
                    blit_indexed(out, w, h, &spr.bitmap, sx, sy, pal);
                }
            }
        } else if let Some(ps) = ob.placed_sprite {
            if ps.priority.clamp(0, 3) == pass_prio && ps.shapenum > 0 {
                if let Some(spr) = assets.ega.sprite_by_chunk(ps.shapenum as usize) {
                    let sx = quantize_sprite_x((ps.x + spr.meta.orgx as i32) >> 4, spr.meta.shifts) - cam_x;
                    let sy = ((ps.y + spr.meta.orgy as i32) >> 4) - cam_y;
                    blit_indexed(out, w, h, &spr.bitmap, sx, sy, pal);
                }
            }
        }
        // Stun stars (`F_BBFF` / `r_stunned` draws stars on `extra_sprite`)
        for es in [&ob.extra_sprite, &ob.extra_sprite2].into_iter().flatten() {
            if es.priority.clamp(0, 3) == pass_prio && es.shapenum > 0 {
                if let Some(spr) = assets.ega.sprite_by_chunk(es.shapenum as usize) {
                    let sx =
                        quantize_sprite_x((es.x + spr.meta.orgx as i32) >> 4, spr.meta.shifts) - cam_x;
                    let sy = ((es.y + spr.meta.orgy as i32) >> 4) - cam_y;
                    blit_indexed(out, w, h, &spr.bitmap, sx, sy, pal);
                }
            }
        }
    }
}

fn render_scorebox(
    sim: &KeenSim,
    assets: &Keen4Assets,
    out: &mut [u8],
    w: usize,
    h: usize,
    pal: &[[u8; 4]; 16],
) {
    let bx = 4;
    let by = 4;
    if let Some(spr) = assets.ega.sprite_by_chunk(253) {
        blit_indexed(out, w, h, &spr.bitmap, bx, by, pal);
    }
    draw_tile8_number(assets, out, w, h, bx + 8, by + 4, 9, sim.state.score as i32 as i64, pal);
    draw_tile8_number(
        assets,
        out,
        w,
        h,
        bx + 24,
        by + 20,
        2,
        sim.state.lives.min(99) as i64,
        pal,
    );
    draw_tile8_number(
        assets,
        out,
        w,
        h,
        bx + 64,
        by + 20,
        2,
        (sim.state.ammo as u16).min(99) as i64,
        pal,
    );
}

#[allow(clippy::too_many_arguments)]
fn draw_tile8_number(
    assets: &Keen4Assets,
    out: &mut [u8],
    dst_w: usize,
    dst_h: usize,
    x: i32,
    y: i32,
    width_chars: usize,
    val: i64,
    pal: &[[u8; 4]; 16],
) {
    let s = val.to_string();
    let bytes = s.as_bytes();
    let pad = width_chars.saturating_sub(bytes.len());
    for i in 0..pad {
        if let Some(t) = assets.ega.tile8.get(0x29) {
            blit_tile8(out, dst_w, dst_h, t, x + (i as i32 * 8), y, pal, false);
        }
    }
    let start = bytes.len().saturating_sub(width_chars);
    for (j, &ch) in bytes[start..].iter().enumerate() {
        let tile_idx = (ch as usize).saturating_sub(6); // '0' (0x30) - 6 = 0x2A
        if let Some(t) = assets.ega.tile8.get(tile_idx) {
            blit_tile8(
                out,
                dst_w,
                dst_h,
                t,
                x + ((pad + j) as i32 * 8),
                y,
                pal,
                false,
            );
        }
    }
}

/// Draws a standard centered message window using masked `TILE8M` tiles `0..=8` (`ID_US_1.C:US_CenterWindow`).
#[allow(clippy::too_many_arguments)]
fn draw_us_center_window(
    assets: &Keen4Assets,
    out: &mut [u8],
    dst_w: usize,
    dst_h: usize,
    tiles_w: i32,
    tiles_h: i32,
    pelpan: i32,
    pal: &[[u8; 4]; 16],
) -> (i32, i32, i32, i32) {
    let ox = (dst_w as i32 - CLASSIC_W as i32) / 2;
    let oy = (dst_h as i32 - CLASSIC_H as i32) / 2;
    let tx = (40 - tiles_w) / 2;
    let ty = (25 - tiles_h) / 2;
    let win_x = ox + tx * 8 - pelpan;
    let win_y = oy + ty * 8;
    let win_w = tiles_w * 8;
    let win_h = tiles_h * 8;

    draw_rect(out, dst_w, dst_h, win_x, win_y, win_w, win_h, pal[15]);

    let sx = win_x - 8;
    let sy = win_y - 8;
    let sw = win_w + 8;
    let sh = win_h + 8;
    if let Some(tl) = assets.ega.tile8m.first() {
        blit_tile8(out, dst_w, dst_h, tl, sx, sy, pal, true);
    }
    if let Some(bl) = assets.ega.tile8m.get(6) {
        blit_tile8(out, dst_w, dst_h, bl, sx, sy + sh, pal, true);
    }
    let mut ix = sx + 8;
    while ix <= sx + sw - 8 {
        if let Some(top) = assets.ega.tile8m.get(1) {
            blit_tile8(out, dst_w, dst_h, top, ix, sy, pal, true);
        }
        if let Some(bot) = assets.ega.tile8m.get(7) {
            blit_tile8(out, dst_w, dst_h, bot, ix, sy + sh, pal, true);
        }
        ix += 8;
    }
    if let Some(tr) = assets.ega.tile8m.get(2) {
        blit_tile8(out, dst_w, dst_h, tr, ix, sy, pal, true);
    }
    if let Some(br) = assets.ega.tile8m.get(8) {
        blit_tile8(out, dst_w, dst_h, br, ix, sy + sh, pal, true);
    }
    let mut iy = sy + 8;
    while iy <= sy + sh - 8 {
        if let Some(left) = assets.ega.tile8m.get(3) {
            blit_tile8(out, dst_w, dst_h, left, sx, iy, pal, true);
        }
        if let Some(right) = assets.ega.tile8m.get(5) {
            blit_tile8(out, dst_w, dst_h, right, sx + sw, iy, pal, true);
        }
        iy += 8;
    }

    (win_x, win_y, win_w, win_h)
}

/// Draws the Status Screen bordered window using unmasked `TILE8` tiles `0x36..=0x3E` (`K4_MOD04.C:828-846`).
#[allow(clippy::too_many_arguments)]
fn draw_status_window(
    assets: &Keen4Assets,
    out: &mut [u8],
    dst_w: usize,
    dst_h: usize,
    x: i32,
    y: i32,
    bw: i32,
    bh: i32,
    fill_idx: usize,
    pal: &[[u8; 4]; 16],
) {
    draw_rect(out, dst_w, dst_h, x + 8, y + 8, bw - 8, bh - 8, pal[fill_idx & 0x0f]);
    if let Some(tl) = assets.ega.tile8.get(0x36) {
        blit_tile8(out, dst_w, dst_h, tl, x, y, pal, false);
    }
    if let Some(bl) = assets.ega.tile8.get(0x3C) {
        blit_tile8(out, dst_w, dst_h, bl, x, y + bh, pal, false);
    }
    let mut sx = x + 8;
    while sx <= x + bw - 8 {
        if let Some(top) = assets.ega.tile8.get(0x37) {
            blit_tile8(out, dst_w, dst_h, top, sx, y, pal, false);
        }
        if let Some(bot) = assets.ega.tile8.get(0x3D) {
            blit_tile8(out, dst_w, dst_h, bot, sx, y + bh, pal, false);
        }
        sx += 8;
    }
    if let Some(tr) = assets.ega.tile8.get(0x38) {
        blit_tile8(out, dst_w, dst_h, tr, sx, y, pal, false);
    }
    if let Some(br) = assets.ega.tile8.get(0x3E) {
        blit_tile8(out, dst_w, dst_h, br, sx, y + bh, pal, false);
    }
    let mut sy = y + 8;
    while sy <= y + bh - 8 {
        if let Some(left) = assets.ega.tile8.get(0x39) {
            blit_tile8(out, dst_w, dst_h, left, x, sy, pal, false);
        }
        if let Some(right) = assets.ega.tile8.get(0x3B) {
            blit_tile8(out, dst_w, dst_h, right, x + bw, sy, pal, false);
        }
        sy += 8;
    }
}

fn fill_solid(out: &mut [u8], color: [u8; 4]) {
    for px in out.chunks_exact_mut(4) {
        px.copy_from_slice(&color);
    }
}

#[inline]
fn write_masked_pixel(out: &mut [u8], di: usize, c: u8, pal: &[[u8; 4]; 16]) {
    if (c & MASK_OR_FLAG) != 0 {
        let bg_idx = pal.iter().position(|col| *col == out[di..di + 4]).unwrap_or(0);
        out[di..di + 4].copy_from_slice(&pal[(bg_idx | ((c as usize) & 0x0f)) & 0x0f]);
    } else {
        out[di..di + 4].copy_from_slice(&pal[(c as usize) & 0x0f]);
    }
}

fn blit_tile16(
    out: &mut [u8],
    dst_w: usize,
    dst_h: usize,
    tile: &[u8; 256],
    dx: i32,
    dy: i32,
    pal: &[[u8; 4]; 16],
    masked: bool,
) {
    if dx >= dst_w as i32 || dy >= dst_h as i32 || dx + 16 <= 0 || dy + 16 <= 0 {
        return;
    }
    for row in 0..16i32 {
        let py = dy + row;
        if py < 0 || py >= dst_h as i32 {
            continue;
        }
        let src_row = (row as usize) * 16;
        let dst_row = (py as usize) * dst_w;
        for col in 0..16i32 {
            let px = dx + col;
            if px < 0 || px >= dst_w as i32 {
                continue;
            }
            let c = tile[src_row + col as usize];
            if masked && c == TRANSPARENT {
                continue;
            }
            let di = (dst_row + px as usize) * 4;
            if masked {
                write_masked_pixel(out, di, c, pal);
            } else {
                out[di..di + 4].copy_from_slice(&pal[(c as usize) & 0x0f]);
            }
        }
    }
}

fn blit_tile8(
    out: &mut [u8],
    dst_w: usize,
    dst_h: usize,
    tile: &[u8; 64],
    dx: i32,
    dy: i32,
    pal: &[[u8; 4]; 16],
    masked: bool,
) {
    if dx >= dst_w as i32 || dy >= dst_h as i32 || dx + 8 <= 0 || dy + 8 <= 0 {
        return;
    }
    for row in 0..8i32 {
        let py = dy + row;
        if py < 0 || py >= dst_h as i32 {
            continue;
        }
        let src_row = (row as usize) * 8;
        let dst_row = (py as usize) * dst_w;
        for col in 0..8i32 {
            let px = dx + col;
            if px < 0 || px >= dst_w as i32 {
                continue;
            }
            let c = tile[src_row + col as usize];
            if masked && c == TRANSPARENT {
                continue;
            }
            let di = (dst_row + px as usize) * 4;
            if masked {
                write_masked_pixel(out, di, c, pal);
            } else {
                out[di..di + 4].copy_from_slice(&pal[(c as usize) & 0x0f]);
            }
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn blit_indexed_clipped_y(
    out: &mut [u8],
    dst_w: usize,
    dst_h: usize,
    bmp: &IndexedBitmap,
    dx: i32,
    dy: i32,
    clip_y0: i32,
    clip_y1: i32,
    pal: &[[u8; 4]; 16],
) {
    let bw = bmp.width as i32;
    let bh = bmp.height as i32;
    let y0 = clip_y0.max(0);
    let y1 = clip_y1.min(dst_h as i32);
    if dx >= dst_w as i32 || dy >= y1 || dx + bw <= 0 || dy + bh <= y0 {
        return;
    }
    for row in 0..bh {
        let py = dy + row;
        if py < y0 || py >= y1 {
            continue;
        }
        let src_row = (row as usize) * (bmp.width as usize);
        let dst_row = (py as usize) * dst_w;
        for col in 0..bw {
            let px = dx + col;
            if px < 0 || px >= dst_w as i32 {
                continue;
            }
            let c = bmp.pixels[src_row + col as usize];
            if c == TRANSPARENT {
                continue;
            }
            let di = (dst_row + px as usize) * 4;
            write_masked_pixel(out, di, c, pal);
        }
    }
}

fn blit_indexed(
    out: &mut [u8],
    dst_w: usize,
    dst_h: usize,
    bmp: &IndexedBitmap,
    dx: i32,
    dy: i32,
    pal: &[[u8; 4]; 16],
) {
    let bw = bmp.width as i32;
    let bh = bmp.height as i32;
    if dx >= dst_w as i32 || dy >= dst_h as i32 || dx + bw <= 0 || dy + bh <= 0 {
        return;
    }
    for row in 0..bh {
        let py = dy + row;
        if py < 0 || py >= dst_h as i32 {
            continue;
        }
        let src_row = (row as usize) * (bmp.width as usize);
        let dst_row = (py as usize) * dst_w;
        for col in 0..bw {
            let px = dx + col;
            if px < 0 || px >= dst_w as i32 {
                continue;
            }
            let c = bmp.pixels[src_row + col as usize];
            if c == TRANSPARENT {
                continue;
            }
            let di = (dst_row + px as usize) * 4;
            write_masked_pixel(out, di, c, pal);
        }
    }
}

fn draw_rect(
    out: &mut [u8],
    dst_w: usize,
    dst_h: usize,
    x: i32,
    y: i32,
    rw: i32,
    rh: i32,
    color: [u8; 4],
) {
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

fn draw_rect_outline(
    out: &mut [u8],
    dst_w: usize,
    dst_h: usize,
    x: i32,
    y: i32,
    rw: i32,
    rh: i32,
    color: [u8; 4],
) {
    draw_rect(out, dst_w, dst_h, x, y, rw, 1, color);
    draw_rect(out, dst_w, dst_h, x, y + rh - 1, rw, 1, color);
    draw_rect(out, dst_w, dst_h, x, y, 1, rh, color);
    draw_rect(out, dst_w, dst_h, x + rw - 1, y, 1, rh, color);
}

#[allow(clippy::too_many_arguments)]
fn draw_centered_text(
    out: &mut [u8],
    dst_w: usize,
    dst_h: usize,
    font: &FontAsset,
    x: i32,
    y: i32,
    box_w: i32,
    text: &str,
    pal: &[[u8; 4]; 16],
    fg_idx: usize,
) {
    let (tw, _) = font.measure_str(text);
    draw_keen_text(
        out,
        dst_w,
        dst_h,
        font,
        x + ((box_w - tw as i32) / 2),
        y,
        text,
        pal,
        fg_idx,
        None,
    );
}

#[allow(clippy::too_many_arguments)]
fn draw_cprint(
    out: &mut [u8],
    dst_w: usize,
    dst_h: usize,
    font: &FontAsset,
    x: i32,
    y: i32,
    box_w: i32,
    text: &str,
    pal: &[[u8; 4]; 16],
    fg_idx: usize,
) -> i32 {
    let mut py = y;
    let line_h = font.height as i32;
    if text.is_empty() {
        return py;
    }
    let trimmed = text.strip_suffix('\n').unwrap_or(text);
    for line in trimmed.split('\n') {
        if !line.is_empty() {
            draw_centered_text(out, dst_w, dst_h, font, x, py, box_w, line, pal, fg_idx);
        }
        py += line_h;
    }
    py
}

#[allow(clippy::too_many_arguments)]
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

    for ch in text.chars() {
        let code = if (ch as u32) <= 0xff {
            ch as usize
        } else {
            b'?' as usize
        };
        let gw_i = font.widths[code] as i32;
        let loc = font.locations[code] as usize;
        if gw_i > 0 {
            let gw = gw_i as usize;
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
                                if px + 1 >= 0
                                    && px + 1 < dst_w as i32
                                    && py + 1 >= 0
                                    && py + 1 < dst_h as i32
                                {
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
        }
        cx += gw_i;
    }
}

#[allow(clippy::too_many_arguments)]
fn draw_keen_bytes_xor(
    out: &mut [u8],
    dst_w: usize,
    dst_h: usize,
    font: &FontAsset,
    x: i32,
    y: i32,
    bytes: &[u8],
    pal: &[[u8; 4]; 16],
    xor_mask: usize,
) {
    let mut cx = x;
    let mask = xor_mask & 0x0f;
    for &ch in bytes {
        let code = ch as usize;
        let gw_i = font.widths[code] as i32;
        let loc = font.locations[code] as usize;
        if gw_i > 0 {
            let gw = gw_i as usize;
            let rb = gw.div_ceil(8);
            for row in 0..font.height as usize {
                let py = y + row as i32;
                if py < 0 || py >= dst_h as i32 {
                    continue;
                }
                for s in 0..rb {
                    let b = font.raw_data.get(loc + row * rb + s).copied().unwrap_or(0);
                    let max_bit = 8.min(gw.saturating_sub(s * 8));
                    for bit in 0..max_bit {
                        if (b & (0x80 >> bit)) != 0 {
                            let px = cx + (s * 8 + bit) as i32;
                            if px >= 0 && px < dst_w as i32 {
                                let di = ((py as usize) * dst_w + (px as usize)) * 4;
                                let bg_idx = pal.iter().position(|c| *c == out[di..di + 4]).unwrap_or(0);
                                out[di..di + 4].copy_from_slice(&pal[bg_idx ^ mask]);
                            }
                        }
                    }
                }
            }
        }
        cx += gw_i;
    }
}

#[allow(clippy::too_many_arguments)]
fn blit_font_bytes_to_indexed(
    buf: &mut [u8],
    buf_w: usize,
    buf_h: usize,
    font: &FontAsset,
    x: i32,
    y: i32,
    bytes: &[u8],
    fg_idx: u8,
) {
    let mut cx = x;
    for &ch in bytes {
        let code = ch as usize;
        let gw_i = font.widths[code] as i32;
        let loc = font.locations[code] as usize;
        if gw_i > 0 {
            let gw = gw_i as usize;
            let rb = gw.div_ceil(8);
            for row in 0..font.height as usize {
                let py = y + row as i32;
                if py < 0 || py >= buf_h as i32 {
                    continue;
                }
                for s in 0..rb {
                    let b = font.raw_data.get(loc + row * rb + s).copied().unwrap_or(0);
                    let max_bit = 8.min(gw.saturating_sub(s * 8));
                    for bit in 0..max_bit {
                        if (b & (0x80 >> bit)) != 0 {
                            let px = cx + (s * 8 + bit) as i32;
                            if px >= 0 && px < buf_w as i32 {
                                buf[(py as usize) * buf_w + (px as usize)] = fg_idx;
                            }
                        }
                    }
                }
            }
        }
        cx += gw_i;
    }
}
