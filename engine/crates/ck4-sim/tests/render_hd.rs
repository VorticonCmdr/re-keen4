//! HD rendering (`ck4_sim::hd::render_frame_hd`) against the EGA renderer, over the golden cases
//! of `render_golden` (shared through `tests/common`).
//!
//! * Empty pack: every asset falls back to its EGA pixels, so the HD frame is exactly the
//!   nearest-upscaled EGA frame.
//! * Identity pack (every asset replaced by its own upscaled image): the same equality at fade
//!   level 3, which proves every HD blit lands where the EGA one does.
//! * Marker packs: a replaced asset changes exactly the pixels where it is top-most.
//! * Pack palette, scroll sweep, `pick_frame`, `FrameInfo::mirrored_all`.

mod common;

use std::time::Instant;

use ck4_formats::{Keen4Assets, PalettePreset};
use ck4_sim::hd::{
    pick_frame, render_frame_hd, top_asset_map, AssetRef, ColorXform, FrameInfo, HdImage, HdPack,
    HdRenderOpts,
};
use ck4_sim::types::TerminatorPhase;
use ck4_sim::{render_frame, GameMode, KeenSim};
use common::{fork, for_each_case, load_asset_set, load_assets, new_sim, played_level, term, AssetSet};

// ---------------------------------------------------------------------------------------------
// Helpers
// ---------------------------------------------------------------------------------------------

struct Hd {
    ega: Vec<u8>,
    hd: Vec<u8>,
    info: FrameInfo,
}

fn render_hd(sim: &KeenSim, assets: &Keen4Assets, pack: &HdPack) -> Hd {
    let mut ega = Vec::new();
    let mut hd = Vec::new();
    let info = render_frame_hd(sim, assets, pack, &HdRenderOpts::default(), &mut ega, &mut hd);
    assert_eq!(ega.len(), info.w * info.h * 4);
    assert_eq!(hd.len(), info.w * info.h * info.scale * info.scale * 4);
    Hd { ega, hd, info }
}

fn render_ega(sim: &KeenSim, assets: &Keen4Assets) -> (usize, usize, Vec<u8>) {
    let mut buf = Vec::new();
    let (w, h) = render_frame(sim, assets, &mut buf);
    (w, h, buf)
}

/// First HD pixel `(hx, hy)` that differs from the nearest upscale of `ega`.
fn upscale_mismatch(ega: &[u8], w: usize, h: usize, hd: &[u8], s: usize) -> Option<(usize, usize)> {
    let hw = w * s;
    for hy in 0..h * s {
        let erow = &ega[(hy / s) * w * 4..(hy / s + 1) * w * 4];
        let hrow = &hd[hy * hw * 4..(hy + 1) * hw * 4];
        for hx in 0..hw {
            if hrow[hx * 4..hx * 4 + 4] != erow[(hx / s) * 4..(hx / s) * 4 + 4] {
                return Some((hx, hy));
            }
        }
    }
    None
}

fn check_upscaled(fails: &mut Vec<String>, tag: &str, name: &str, r: &Hd) {
    let FrameInfo { w, h, scale, .. } = r.info;
    if let Some((hx, hy)) = upscale_mismatch(&r.ega, w, h, &r.hd, scale) {
        let i = (hy * w * scale + hx) * 4;
        let e = ((hy / scale) * w + hx / scale) * 4;
        fails.push(format!(
            "{tag} S={scale} {name}: HD ({hx},{hy}) = {:?}, EGA ({},{}) = {:?}",
            &r.hd[i..i + 4],
            hx / scale,
            hy / scale,
            &r.ega[e..e + 4]
        ));
    }
}

fn report(what: &str, fails: &[String], checked: usize, t0: Instant) {
    eprintln!("[render_hd] {what}: {checked} frames checked in {:?}", t0.elapsed());
    if !fails.is_empty() {
        for f in fails.iter().take(40) {
            eprintln!("  {f}");
        }
        panic!("{what}: {} of {checked} frames differ (first above)", fails.len());
    }
}

fn is_intro(m: &GameMode) -> bool {
    matches!(m, GameMode::TerminatorIntro { .. } | GameMode::StarWarsCrawl { .. })
}

/// Identity pack without the assets a pack cannot replace (crawl font, intro-only pictures).
fn identity_pack(a: &Keen4Assets, scale: usize, keep: impl Fn(AssetRef) -> bool) -> HdPack {
    let mut p = HdPack::new(scale);
    for r in HdPack::all_refs(a) {
        let skip = matches!(r, AssetRef::Font(2)) || matches!(r, AssetRef::Pic(98..=102));
        if skip || !keep(r) {
            continue;
        }
        if let Some(img) = HdPack::upscaled_ega(a, r, scale) {
            p.put(r, img);
        }
    }
    p
}

// ---------------------------------------------------------------------------------------------
// Tests over every golden case
// ---------------------------------------------------------------------------------------------

#[test]
fn mirrored_all_only_for_intro_modes() {
    let t0 = Instant::now();
    let set = load_asset_set();
    let pack = HdPack::new(2);
    let mut fails = Vec::new();
    let n = for_each_case(&set, |_, name, sim, a| {
        let r = render_hd(sim, a, &pack);
        if r.info.mirrored_all != is_intro(&sim.state.mode) {
            fails.push(format!("{name}: mirrored_all = {}", r.info.mirrored_all));
        }
    });
    assert_eq!(n, 3416, "golden case count changed");
    report("mirrored_all", &fails, n, t0);
}

#[test]
fn empty_pack_is_nearest_upscale() {
    let t0 = Instant::now();
    let set = load_asset_set();
    let packs: Vec<HdPack> = (2..=6).map(HdPack::new).collect();
    let mut fails = Vec::new();
    let mut checked = 0;
    for_each_case(&set, |i, name, sim, a| {
        let (w, h, ega) = render_ega(sim, a);
        for s in 2..=6usize {
            let due = match s {
                2 => true,
                3 | 4 => i % 7 == 0,
                _ => i % 40 == 0,
            };
            if !due {
                continue;
            }
            let r = render_hd(sim, a, &packs[s - 2]);
            checked += 1;
            if (r.info.w, r.info.h, r.info.scale) != (w, h, s) {
                fails.push(format!("{name}: FrameInfo {:?}, expected {w}x{h} S={s}", r.info));
                continue;
            }
            if r.ega != ega {
                fails.push(format!("S={s} {name}: EGA frame of render_frame_hd differs from render_frame"));
            }
            check_upscaled(&mut fails, "empty", name, &r);
        }
    });
    report("empty pack", &fails, checked, t0);
}

fn base_assets(set: &AssetSet, a: &Keen4Assets) -> bool {
    std::ptr::eq(a, &set.a)
}

#[test]
fn identity_pack_is_nearest_upscale_at_fade_3() {
    let t0 = Instant::now();
    let set = load_asset_set();
    let p2 = identity_pack(&set.a, 2, |_| true);
    let p4 = identity_pack(&set.a, 4, |_| true);
    let mut fails = Vec::new();
    let mut checked = 0;
    let mut skipped_assets = 0;
    for_each_case(&set, |i, name, sim, a| {
        if sim.state.fade_level != 3 {
            return;
        }
        // Packs are built from the base assets; modified asset sets would not match them.
        if !base_assets(&set, a) {
            skipped_assets += 1;
            return;
        }
        for (s, pack) in [(2usize, &p2), (4, &p4)] {
            if s == 4 && i % 6 != 0 {
                continue;
            }
            let r = render_hd(sim, a, pack);
            checked += 1;
            check_upscaled(&mut fails, "identity", name, &r);
        }
    });
    eprintln!("[render_hd] identity: {skipped_assets} fade-3 cases skipped (modified assets)");
    assert!(checked > 1000, "too few identity cases ({checked})");
    report("identity pack", &fails, checked, t0);
}

/// Sprites as the upscaled originals padded with a transparent margin of `m` logical pixels.
fn identity_pack_with_sprite_margin(a: &Keen4Assets, scale: usize, m: u32) -> HdPack {
    let mut p = identity_pack(a, scale, |_| true);
    p.sprite_margin = m;
    for r in HdPack::all_refs(a) {
        if matches!(r, AssetRef::Sprite(_)) {
            p.put(r, HdPack::upscaled_ega_with_margin(a, r, scale, m).unwrap());
        }
    }
    p
}

#[test]
fn margin_identity_pack_is_nearest_upscale_at_fade_3() {
    let t0 = Instant::now();
    let set = load_asset_set();
    let p2 = identity_pack_with_sprite_margin(&set.a, 2, 5);
    let p3 = identity_pack_with_sprite_margin(&set.a, 3, 16);
    let r = AssetRef::Sprite(3);
    assert_eq!(p2.image_and_margin(&set.a, r).map(|(_, m)| m), Some(5));
    let mut fails = Vec::new();
    let mut checked = 0;
    for_each_case(&set, |i, name, sim, a| {
        if sim.state.fade_level != 3 || !base_assets(&set, a) || i % 2 != 0 {
            return;
        }
        for (s, pack) in [(2usize, &p2), (3, &p3)] {
            if s == 3 && i % 10 != 0 {
                continue;
            }
            let r = render_hd(sim, a, pack);
            checked += 1;
            check_upscaled(&mut fails, "margin identity", name, &r);
        }
    });
    assert!(checked > 500, "too few margin identity cases ({checked})");
    report("margin identity pack", &fails, checked, t0);
}

#[test]
fn partial_pack_is_nearest_upscale_at_fade_3() {
    let t0 = Instant::now();
    let set = load_asset_set();
    let pack = identity_pack(&set.a, 2, |r| r.index() % 2 == 0);
    let mut fails = Vec::new();
    let mut checked = 0;
    for_each_case(&set, |i, name, sim, a| {
        if sim.state.fade_level != 3 || !base_assets(&set, a) || i % 3 != 0 {
            return;
        }
        let r = render_hd(sim, a, &pack);
        checked += 1;
        check_upscaled(&mut fails, "partial", name, &r);
    });
    report("partial pack", &fails, checked, t0);
}

// ---------------------------------------------------------------------------------------------
// Marker packs: a replaced asset shows exactly where it is top-most
// ---------------------------------------------------------------------------------------------

const MARKER: [u8; 3] = [1, 254, 3];

fn marker_image(a: &Keen4Assets, r: AssetRef, s: usize) -> HdImage {
    let mut img = HdPack::upscaled_ega(a, r, s).expect("asset exists");
    for p in img.rgba.chunks_exact_mut(4) {
        if p[3] != 0 {
            assert_eq!(p[3], 255, "upscaled EGA alpha is 0 or 255");
            p[..3].copy_from_slice(&MARKER);
        }
    }
    img
}

/// Checks a marker render against the empty-pack render; returns how many logical pixels the
/// asset owns.
fn check_marker(fails: &mut Vec<String>, label: &str, sim: &KeenSim, a: &Keen4Assets, r: AssetRef, s: usize) -> usize {
    let base = render_hd(sim, a, &HdPack::new(s));
    let mut pack = HdPack::new(s);
    pack.put(r, marker_image(a, r, s));
    let got = render_hd(sim, a, &pack);
    assert_eq!(got.ega, base.ega, "{label}: a pack changed the EGA frame");
    let (w, h, top) = top_asset_map(sim, a);
    assert_eq!((w, h), (got.info.w, got.info.h));
    let m = ColorXform::new(sim.display.palette, sim.state.fade_level).apply([MARKER[0], MARKER[1], MARKER[2], 255]);
    let hw = w * s;
    let mut owned = 0;
    let mut bad = 0;
    for ly in 0..h {
        for lx in 0..w {
            let mine = top[ly * w + lx] == Some(r);
            owned += mine as usize;
            for hy in ly * s..(ly + 1) * s {
                for hx in lx * s..(lx + 1) * s {
                    let i = (hy * hw + hx) * 4;
                    let px = &got.hd[i..i + 4];
                    let ok = if mine { px == m } else { px == &base.hd[i..i + 4] };
                    if !ok {
                        if bad < 5 {
                            fails.push(format!(
                                "{label}: logical ({lx},{ly}) top={:?} HD ({hx},{hy}) = {px:?}, base {:?}",
                                top[ly * w + lx],
                                &base.hd[i..i + 4]
                            ));
                        }
                        bad += 1;
                    }
                }
            }
        }
    }
    if bad > 0 {
        fails.push(format!("{label}: {bad} HD pixels wrong"));
    }
    owned
}

/// The most frequent top-most asset of a class in a frame.
fn most_common(sim: &KeenSim, a: &Keen4Assets, class: fn(AssetRef) -> bool) -> Option<AssetRef> {
    let (_, _, top) = top_asset_map(sim, a);
    let mut counts = std::collections::BTreeMap::new();
    for r in top.into_iter().flatten().filter(|&r| class(r)) {
        *counts.entry(r).or_insert(0usize) += 1;
    }
    counts.into_iter().max_by_key(|&(_, n)| n).map(|(r, _)| r)
}

#[test]
fn marker_pack_changes_only_top_most_pixels() {
    let t0 = Instant::now();
    let set = load_asset_set();
    let a = &set.a;
    let base = played_level(a, 1, 260);
    let mut fails = Vec::new();
    let mut frames = 0;

    // The plain level, then a narrow forced scroll band with Keen moved across its left edge.
    let ox0 = base.state.origin_x;
    let ctx = ((ox0 >> 4) + 160) / 16;
    let mut sims: Vec<(String, KeenSim)> = Vec::new();
    for ws in [false, true] {
        let mut s = fork(a, &base);
        s.display.widescreen = ws;
        sims.push((format!("level1/ws={ws}"), s));
    }
    let keen_y = base.state.objs[0].y;
    for d in [-40, -24, -12, -6, 0, 6, 12] {
        let mut s = fork(a, &base);
        s.display.widescreen = false;
        s.state.scroll_blocks_x = vec![ctx - 4, ctx + 4];
        s.state.objs[0].x = (((ctx - 3) * 16 + d) << 4) as i32;
        s.state.objs[0].y = keen_y;
        sims.push((format!("band/keen-dx={d}"), s));
    }

    let mut sprite_partial = false;
    for (label, sim) in &sims {
        let tile = most_common(sim, a, |r| matches!(r, AssetRef::Tile16(_))).expect("a visible tile16");
        let keen = AssetRef::Sprite((sim.state.objs[0].shapenum as usize - ck4_formats::egagraph::START_SPRITES) as u16);
        for (r, s) in [(tile, 2usize), (tile, 3), (keen, 2), (keen, 4)] {
            let owned = check_marker(&mut fails, &format!("{label} {r:?} S={s}"), sim, a, r, s);
            frames += 1;
            assert!(owned > 0 || label.starts_with("band"), "{label}: {r:?} owns no pixel");
            if matches!(r, AssetRef::Sprite(_)) && label.starts_with("band") && s == 2 {
                // Opaque sprite pixels vs. pixels it owns: fewer means the band wipe cut it.
                let img = HdPack::upscaled_ega(a, r, 1).unwrap();
                let opaque = img.rgba.chunks_exact(4).filter(|p| p[3] != 0).count();
                if owned > 0 && owned < opaque {
                    sprite_partial = true;
                }
            }
        }
    }
    assert!(sprite_partial, "no band case put Keen across the band edge");
    report("marker", &fails, frames, t0);
}

// ---------------------------------------------------------------------------------------------
// Pack palette
// ---------------------------------------------------------------------------------------------

#[test]
fn pack_palette_recolours_every_index() {
    let t0 = Instant::now();
    let set = load_asset_set();
    let mut pack = HdPack::new(2);
    let mut pal = [[0u8; 3]; 16];
    for (i, c) in pal.iter_mut().enumerate() {
        *c = [(i * 16 + 5) as u8, (250 - i * 13) as u8, ((i * 37 + 11) % 256) as u8];
    }
    pack.palette = Some(pal);
    let ega_table = PalettePreset::Ega.rgba_table();
    let mut seen_modes = std::collections::BTreeSet::new();
    let mut fails = Vec::new();
    let mut checked = 0;
    for_each_case(&set, |_, name, sim, a| {
        let tag = common::mode_tag(&sim.state.mode);
        let d = sim.debug;
        if sim.state.fade_level != 3
            || sim.display.palette != PalettePreset::Ega
            || is_intro(&sim.state.mode)
            || !base_assets(&set, a)
            || d.collision_grid
            || d.actor_hitboxes
            || d.fg_priority
            || d.infoplane_tags
            || !seen_modes.insert(tag)
        {
            return;
        }
        let r = render_hd(sim, a, &pack);
        checked += 1;
        let FrameInfo { w, h, scale: s, .. } = r.info;
        let mut bad = 0;
        'px: for ly in 0..h {
            for lx in 0..w {
                let e = (ly * w + lx) * 4;
                let Some(idx) = ega_table.iter().position(|c| c[..] == r.ega[e..e + 4]) else {
                    fails.push(format!("{name}: EGA ({lx},{ly}) {:?} is no EGA colour", &r.ega[e..e + 4]));
                    break 'px;
                };
                let want = [pal[idx][0], pal[idx][1], pal[idx][2], 255];
                for hy in ly * s..(ly + 1) * s {
                    for hx in lx * s..(lx + 1) * s {
                        let i = (hy * w * s + hx) * 4;
                        if r.hd[i..i + 4] != want {
                            if bad == 0 {
                                fails.push(format!(
                                    "{name}: HD ({hx},{hy}) = {:?}, want pack colour {idx} {want:?}",
                                    &r.hd[i..i + 4]
                                ));
                            }
                            bad += 1;
                        }
                    }
                }
            }
        }
    });
    eprintln!("[render_hd] pack palette modes: {seen_modes:?}");
    assert!(checked >= 8, "too few screens ({checked})");
    report("pack palette", &fails, checked, t0);
}

// ---------------------------------------------------------------------------------------------
// Scroll sweep
// ---------------------------------------------------------------------------------------------

#[test]
fn scroll_sweep_identity_pack() {
    let t0 = Instant::now();
    let set = load_asset_set();
    let a = &set.a;
    let p2 = identity_pack(a, 2, |_| true);
    let p3 = identity_pack(a, 3, |_| true);
    let base = played_level(a, 1, 260);
    let ax = base.state.origin_x & !0xff;
    let mut fails = Vec::new();
    let mut checked = 0;
    let mut frames_seen = std::collections::HashSet::new();
    for dx in 0..16 {
        for ws in [false, true] {
            let mut s = fork(a, &base);
            s.display.widescreen = ws;
            s.state.origin_x = ax + dx * 16;
            for pack in [&p2, &p3] {
                let r = render_hd(&s, a, pack);
                checked += 1;
                check_upscaled(&mut fails, "sweep", &format!("dx={dx} ws={ws}"), &r);
                if pack.scale == 2 && !ws {
                    frames_seen.insert(r.ega);
                }
            }
        }
    }
    // The renderer keeps even pixels (scroll mask !1): 8 distinct frames.
    assert!(frames_seen.len() >= 8, "sweep did not move the camera ({})", frames_seen.len());
    report("scroll sweep", &fails, checked, t0);
}

// ---------------------------------------------------------------------------------------------
// pick_frame
// ---------------------------------------------------------------------------------------------

#[test]
fn pick_frame_stack() {
    let set = load_asset_set();
    let a = &set.a;
    let mut sim = fork(a, &played_level(a, 1, 260));
    sim.display.widescreen = false;
    sim.state.scroll_blocks_x.clear();
    sim.state.scroll_blocks_y.clear();
    // Camera = origin (classic, inside the map, even x): logical (lx, ly) is world pixel
    // (cam_x + lx, cam_y + ly).
    let keen = &sim.state.objs[0];
    let (kx, ky) = (keen.x >> 4, keen.y >> 4);
    sim.state.origin_x = ((kx - 150) & !1) << 4;
    sim.state.origin_y = (ky - 90) << 4;
    let (cam_x, cam_y) = (sim.state.origin_x >> 4, sim.state.origin_y >> 4);
    let mw = sim.state.map_width as i32;
    assert!(cam_x >= 32 && cam_y >= 32 && cam_x + 320 < (mw - 2) * 16, "camera not inside the band");
    let keen_ref =
        AssetRef::Sprite((sim.state.objs[0].shapenum as usize - ck4_formats::egagraph::START_SPRITES) as u16);

    // A non-priority masked tile with an opaque pixel, and an unmasked tile.
    let g = &a.ega;
    let fg_ok = |id: usize, px: usize| {
        a.maps.tile_info.fg_intile.get(id).copied().unwrap_or(0) & 0x80 == 0
            && g.tile16m[id][px] != ck4_formats::TRANSPARENT
    };
    let bg_id = 7usize;

    let (_, _, top) = top_asset_map(&sim, a);
    let mut found = false;
    for (p, t) in top.iter().enumerate() {
        if *t != Some(keen_ref) {
            continue;
        }
        let (lx, ly) = ((p % 320) as i32, (p / 320) as i32);
        let (wx, wy) = (cam_x + lx, cam_y + ly);
        let (tx, ty) = (wx / 16, wy / 16);
        let local = ((wy % 16) * 16 + wx % 16) as usize;
        let Some(fg_id) = (1..g.tile16m.len()).find(|&id| fg_ok(id, local)) else { continue };
        let mut s = fork(a, &sim);
        let idx = (ty * mw + tx) as usize;
        s.state.bg_plane[idx] = bg_id as u16;
        s.state.fg_plane[idx] = fg_id as u16;
        let stack = pick_frame(&s, a, None, lx, ly);
        let assets: Vec<AssetRef> = stack.iter().map(|i| i.asset).collect();
        if assets.len() != 3 {
            // Another sprite or a priority tile shares the pixel; try the next one.
            continue;
        }
        assert_eq!(
            assets,
            vec![keen_ref, AssetRef::Tile16M(fg_id as u16), AssetRef::Tile16(bg_id as u16)],
            "pick at ({lx},{ly})"
        );
        assert!(stack.iter().all(|i| !i.replaced), "no pack: nothing replaced");
        for it in &stack[1..] {
            assert_eq!((it.local_x, it.local_y), (wx % 16, wy % 16), "tile-local pixel");
        }
        let (sw, sh) = HdPack::ega_size(a, keen_ref).unwrap();
        assert!(stack[0].local_x >= 0 && stack[0].local_x < sw as i32);
        assert!(stack[0].local_y >= 0 && stack[0].local_y < sh as i32);

        // Replaced flags follow the pack (right size only).
        let mut pack = HdPack::new(2);
        pack.put(keen_ref, HdPack::upscaled_ega(a, keen_ref, 2).unwrap());
        pack.put(AssetRef::Tile16(bg_id as u16), HdPack::upscaled_ega(a, AssetRef::Tile16(bg_id as u16), 2).unwrap());
        // Wrong size: does not count as replaced.
        pack.put(
            AssetRef::Tile16M(fg_id as u16),
            HdPack::upscaled_ega(a, AssetRef::Tile16M(fg_id as u16), 3).unwrap(),
        );
        let flags: Vec<bool> = pick_frame(&s, a, Some(&pack), lx, ly).iter().map(|i| i.replaced).collect();
        assert_eq!(flags, vec![true, false, true]);

        // A margin-form sprite counts as replaced; the pick still follows the EGA mask, so a
        // pixel just outside Keen's box (inside the margin) does not report Keen.
        let mut mpack = HdPack::new(2);
        mpack.sprite_margin = 4;
        mpack.put(keen_ref, HdPack::upscaled_ega_with_margin(a, keen_ref, 2, 4).unwrap());
        let top_m = pick_frame(&s, a, Some(&mpack), lx, ly);
        assert_eq!(top_m[0].asset, keen_ref);
        assert!(top_m[0].replaced, "margin form is a replacement");
        let (kx0, ky0) = (lx - stack[0].local_x, ly - stack[0].local_y);
        let outside = pick_frame(&s, a, Some(&mpack), kx0 - 2, ky0 + stack[0].local_y);
        assert!(outside.iter().all(|i| i.asset != keen_ref), "margin pixel picked as Keen: {outside:?}");

        // Outside the frame: nothing.
        assert!(pick_frame(&s, a, None, -1, 0).is_empty());
        assert!(pick_frame(&s, a, None, 320, 0).is_empty());
        found = true;
        break;
    }
    assert!(found, "no pixel with exactly Keen over a masked and an unmasked tile");
}

// ---------------------------------------------------------------------------------------------
// Terminator dissolve: the HD title picture
// ---------------------------------------------------------------------------------------------

const DISSOLVE_STEPS: [u16; 9] = [0, 1, 2, 50, 100, 161, 250, 320, 400];

fn dissolve_sim(a: &Keen4Assets, step: u16, ws: bool) -> KeenSim {
    let mut s = new_sim(a);
    s.display.widescreen = ws;
    s.state.mode = term(TerminatorPhase::Dissolve { step, hold: 0 });
    s
}

/// Assets whose title picture is one solid colour index.
fn solid_title_assets(c: u8) -> Keen4Assets {
    let mut a = load_assets();
    let ega = std::sync::Arc::get_mut(&mut a.ega).expect("fresh assets");
    let t = ega.pics[109 - ck4_formats::egagraph::START_PICS].as_mut().expect("title picture");
    t.pixels.iter_mut().for_each(|p| *p = c);
    a
}

#[test]
fn dissolve_empty_and_identity_packs_are_nearest_upscale() {
    let t0 = Instant::now();
    let a = load_assets();
    let mut fails = Vec::new();
    let mut checked = 0;
    for s in [2usize, 3] {
        let empty = HdPack::new(s);
        let identity = identity_pack(&a, s, |_| true);
        assert!(identity.image_for(&a, AssetRef::Pic(103)).is_some());
        for step in DISSOLVE_STEPS {
            for ws in [false, true] {
                let sim = dissolve_sim(&a, step, ws);
                let (_, _, ega) = render_ega(&sim, &a);
                for (tag, pack) in [("empty", &empty), ("identity", &identity)] {
                    let r = render_hd(&sim, &a, pack);
                    checked += 1;
                    assert!(r.info.mirrored_all, "dissolve stays a mirrored mode");
                    assert!(r.ega == ega, "{tag}: EGA frame changed");
                    check_upscaled(&mut fails, tag, &format!("dissolve step={step} ws={ws}"), &r);
                }
            }
        }
    }
    report("dissolve empty/identity", &fails, checked, t0);
}

#[test]
fn dissolve_reveals_the_hd_title_picture() {
    let t0 = Instant::now();
    let a = load_assets();
    // Revealed logical pixels: where two solid-colour titles give different EGA frames.
    let (a1, a2) = (solid_title_assets(1), solid_title_assets(2));
    let title = AssetRef::Pic(103);
    let mut fails = Vec::new();
    let mut checked = 0;
    let mut seen = (false, false);
    for s in [2usize, 4] {
        let mut pack = HdPack::new(s);
        pack.put(title, marker_image(&a, title, s));
        let mark = [MARKER[0], MARKER[1], MARKER[2], 255];
        for step in DISSOLVE_STEPS {
            for ws in [false, true] {
                let sim = dissolve_sim(&a, step, ws);
                let (w, h, e1) = render_ega(&sim, &a1);
                let (_, _, e2) = render_ega(&sim, &a2);
                let r = render_hd(&sim, &a, &pack);
                checked += 1;
                let (_, _, ega) = render_ega(&sim, &a);
                assert!(r.ega == ega, "a pack changed the EGA frame");
                assert!(r.info.mirrored_all);
                let hw = w * s;
                let mut bad = 0;
                for ly in 0..h {
                    for lx in 0..w {
                        let e = (ly * w + lx) * 4;
                        let revealed = e1[e..e + 4] != e2[e..e + 4];
                        if revealed {
                            seen.0 = true;
                        } else {
                            seen.1 = true;
                        }
                        for hy in ly * s..(ly + 1) * s {
                            for hx in lx * s..(lx + 1) * s {
                                let i = (hy * hw + hx) * 4;
                                let got = &r.hd[i..i + 4];
                                let ok = if revealed { got == mark } else { got == &r.ega[e..e + 4] };
                                if !ok {
                                    if bad == 0 {
                                        fails.push(format!(
                                            "S={s} step={step} ws={ws}: logical ({lx},{ly}) revealed={revealed} HD {got:?}"
                                        ));
                                    }
                                    bad += 1;
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    assert!(seen.0 && seen.1, "steps cover revealed and unrevealed pixels");
    report("dissolve marker title", &fails, checked, t0);
}
