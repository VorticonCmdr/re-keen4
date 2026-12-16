//! Pack-author subcommands: template, validate, render, bench.

use std::path::{Path, PathBuf};
use std::time::Instant;

use ck4_formats::Keen4Assets;
use ck4_hd::loader::{load_dir, Message, PackLoader, Severity};
use ck4_hd::mapview::{rank_seams, Side};
use ck4_hd::scenes::{build_scene, step_level, SCENES};
use ck4_hd::template::write_template_with_margin;
use ck4_hd::{load_game_dir, packdir, AssetClass, RgbaImage};
use ck4_sim::hd::{
    compose_split, render_frame_hd, AssetRef, HdPack, HdRenderOpts, HD_MAX_SCALE, HD_MAX_SPRITE_MARGIN, HD_MIN_SCALE,
};
use ck4_sim::render_frame;

use super::Args;

fn scale_arg(args: &mut Args, name: &str) -> Result<Option<usize>, String> {
    match args.number(name)? {
        Some(s) if !(HD_MIN_SCALE..=HD_MAX_SCALE).contains(&s) => {
            Err(format!("--{name} must be {HD_MIN_SCALE} to {HD_MAX_SCALE} (got {s})"))
        }
        v => Ok(v),
    }
}

fn finish(args: &mut Args) -> Result<(), String> {
    std::mem::take(args).finish()
}

pub fn cmd_template(args: &mut Args) -> Result<(), String> {
    let game = PathBuf::from(args.required("game")?);
    let scale = scale_arg(args, "scale")?.ok_or("missing --scale")?;
    let out = PathBuf::from(args.required("out")?);
    let margin = args.number("sprite-margin")?.unwrap_or(0);
    if margin > HD_MAX_SPRITE_MARGIN as usize {
        return Err(format!("--sprite-margin must be 0 to {HD_MAX_SPRITE_MARGIN} (got {margin})"));
    }
    finish(args)?;
    let t0 = Instant::now();
    let assets = load_game_dir(&game)?;
    let s = write_template_with_margin(&assets, scale, margin as u32, &out)?;
    println!(
        "wrote template {} at scale {scale}, sprite margin {margin}: {} images, {} index rows, README.txt, _guides/ ({:.2}s)",
        out.display(),
        s.images,
        s.index_rows,
        t0.elapsed().as_secs_f64()
    );
    Ok(())
}

fn print_messages(msgs: &[Message]) {
    for sev in [Severity::Error, Severity::Warning, Severity::Info] {
        let group: Vec<&Message> = msgs.iter().filter(|m| m.severity == sev).collect();
        if group.is_empty() {
            continue;
        }
        println!("\n{} ({}):", sev.name().to_uppercase(), group.len());
        for m in group {
            if m.file.is_empty() {
                println!("  {}", m.text);
            } else {
                println!("  [{}] {}", m.file, m.text);
            }
        }
    }
}

fn print_coverage(loader: &PackLoader, assets: &Keen4Assets) {
    let report = loader.report(assets);
    println!(
        "\npack \"{}\" by \"{}\", scale {}, {:.1} MB decoded",
        report.name,
        report.author,
        report.scale,
        report.decoded_bytes as f64 / (1 << 20) as f64
    );
    println!("  {:<8} {:>8} {:>6} {:>6}", "class", "replaced", "total", "%");
    let row = |name: &str, r: usize, t: usize| {
        let pct = if t == 0 { 0.0 } else { 100.0 * r as f64 / t as f64 };
        println!("  {name:<8} {r:>8} {t:>6} {pct:>5.1}%");
    };
    for class in AssetClass::ALL {
        let c = report.coverage.get(class);
        row(class.name(), c.replaced, c.total);
    }
    let all = report.coverage.total();
    row("all", all.replaced, all.total);
}

pub fn cmd_validate(args: &mut Args) -> Result<(), String> {
    let pack_dir = if args.positional.is_empty() {
        args.take("pack").ok_or("missing <pack dir>")?
    } else {
        args.positional.remove(0)
    };
    let game = PathBuf::from(args.required("game")?);
    let seams = args.flag("seams");
    let top = args.number("top")?;
    finish(args)?;
    if top.is_some() && !seams {
        return Err("--top needs --seams".into());
    }
    let top = top.unwrap_or(20);
    let assets = load_game_dir(&game)?;
    let dir = Path::new(&pack_dir);
    if !dir.is_dir() {
        return Err(format!("{pack_dir} is not a folder"));
    }
    let t0 = Instant::now();
    let (loader, _) = load_dir(&assets, dir);
    let elapsed = t0.elapsed().as_secs_f64();
    let msgs = loader.messages();
    print_messages(&msgs);
    print_coverage(&loader, &assets);
    let errors = msgs.iter().filter(|m| m.severity == Severity::Error).count();
    let warnings = msgs.iter().filter(|m| m.severity == Severity::Warning).count();
    if seams {
        print_seams(&loader, &assets, top);
    }
    println!("\n{errors} errors, {warnings} warnings; loaded in {elapsed:.2}s");
    if errors > 0 {
        std::process::exit(1);
    }
    Ok(())
}

/// Seam ranking for `validate --seams`: a hint for hand-painted packs, never an error.
fn print_seams(loader: &PackLoader, assets: &Keen4Assets, top: usize) {
    let t0 = Instant::now();
    let seams = rank_seams(assets, loader.pack());
    println!(
        "\nSEAMS: {} neighbour pairs of replaced tiles scored in {:.2}s; top {}.\n  \
         score = mean colour step across the shared edge minus the mean step one pixel inside each tile;\n  \
         ranked by excess = score minus the original EGA tiles' own step there (their intended edges):",
        seams.len(),
        t0.elapsed().as_secs_f64(),
        top.min(seams.len())
    );
    for (i, s) in seams.iter().take(top).enumerate() {
        let (ra, rb) = match s.class {
            AssetClass::Tile16 => (AssetRef::Tile16(s.a), AssetRef::Tile16(s.b)),
            _ => (AssetRef::Tile16M(s.a), AssetRef::Tile16M(s.b)),
        };
        let (rel, edges, (bx, by)) = match s.side {
            Side::LeftRight => ("left of", "right edge / left edge", (s.x + 1, s.y)),
            Side::TopBottom => ("above", "bottom edge / top edge", (s.x, s.y + 1)),
        };
        println!(
            "  {:>2}. excess {:6.1}: score {:6.1} (across {:5.1}, inside {:5.1}), EGA {:6.1}  {} {} {rel} {} {} ({edges}), {} time{}; e.g. map {} at ({}, {})-({bx}, {by})",
            i + 1,
            s.excess,
            s.score,
            s.across,
            s.inside,
            s.ega_step,
            s.class.name(),
            s.a,
            s.class.name(),
            s.b,
            s.count,
            if s.count == 1 { "" } else { "s" },
            s.map,
            s.x,
            s.y
        );
        let src = |r| loader.source_of(r).unwrap_or_else(|| "?".into());
        println!("      {}: {}", s.a, src(ra));
        println!("      {}: {}", s.b, src(rb));
    }
}

/// The pack for `render` / `bench`: a folder, the built-in debug pack, or an empty pack.
fn pick_pack(args: &mut Args, assets: &Keen4Assets) -> Result<HdPack, String> {
    let scale = scale_arg(args, "scale")?;
    let debug = scale_arg(args, "debug-pack")?;
    if let Some(dir) = args.take("pack") {
        if debug.is_some() {
            return Err("give either --pack or --debug-pack".into());
        }
        let (loader, msgs) = load_dir(assets, Path::new(&dir));
        let errors: Vec<&Message> = msgs.iter().filter(|m| m.severity == Severity::Error).collect();
        for m in errors.iter().take(10) {
            eprintln!("pack error: [{}] {}", m.file, m.text);
        }
        if errors.len() > 10 {
            eprintln!("pack: {} more errors (run validate)", errors.len() - 10);
        }
        let pack = loader.into_pack();
        if let Some(s) = scale {
            if s != pack.scale {
                eprintln!("note: --scale {s} ignored; the pack is scale {}", pack.scale);
            }
        }
        eprintln!("pack \"{}\": {} images, scale {}", pack.name, pack.len(), pack.scale);
        return Ok(pack);
    }
    if let Some(s) = debug {
        return Ok(HdPack::debug_tint(assets, s));
    }
    Ok(HdPack::new(scale.unwrap_or(4)))
}

fn scene_list() -> String {
    SCENES.iter().map(|(n, d)| format!("  {n:<14} {d}")).collect::<Vec<_>>().join("\n")
}

pub fn cmd_render(args: &mut Args) -> Result<(), String> {
    let game = PathBuf::from(args.required("game")?);
    let scene = args.take("scene").ok_or_else(|| format!("missing --scene; scenes:\n{}", scene_list()))?;
    let mode = args.required("mode")?;
    let split: f64 = match args.take("split") {
        None => 0.5,
        Some(v) => v.parse().map_err(|_| format!("--split: '{v}' is not a number"))?,
    };
    if !(0.0..=1.0).contains(&split) {
        return Err("--split must be from 0 to 1".into());
    }
    let fade = args.number("fade")?;
    let out = PathBuf::from(args.required("out")?);
    let wide = args.flag("wide");
    let highlight = args.flag("highlight");
    let assets = load_game_dir(&game)?;
    let pack = pick_pack(args, &assets)?;
    finish(args)?;
    if !matches!(mode.as_str(), "ega" | "hd" | "split") {
        return Err(format!("--mode must be ega, hd or split (got {mode})"));
    }
    let mut sim = build_scene(&assets, &scene, wide)?;
    if let Some(f) = fade {
        if f > 5 {
            return Err("--fade must be 0 to 5".into());
        }
        sim.state.fade_level = f as u8;
    }
    let t0 = Instant::now();
    let mut ega = Vec::new();
    let img = if mode == "ega" {
        let (w, h) = render_frame(&sim, &assets, &mut ega);
        RgbaImage { w: w as u32, h: h as u32, rgba: ega }
    } else {
        let mut hd = Vec::new();
        let opts = HdRenderOpts { highlight_fallbacks: highlight };
        let info = render_frame_hd(&sim, &assets, &pack, &opts, &mut ega, &mut hd);
        let (w, h, s) = (info.w, info.h, info.scale);
        let rgba = if mode == "hd" {
            hd
        } else {
            let column = (split * w as f64).round() as usize;
            compose_split(&ega, &hd, w, h, s, column)
        };
        RgbaImage { w: (w * s) as u32, h: (h * s) as u32, rgba }
    };
    let rendered = t0.elapsed().as_secs_f64();
    packdir::write_png(&out, &img)?;
    println!(
        "wrote {} ({}x{}, scene {scene}, mode {mode}, render {:.1} ms)",
        out.display(),
        img.w,
        img.h,
        rendered * 1000.0
    );
    Ok(())
}

pub fn cmd_bench(args: &mut Args) -> Result<(), String> {
    let game = PathBuf::from(args.required("game")?);
    let frames = args.number("frames")?.unwrap_or(300).max(1);
    let scene = args.take("scene").unwrap_or_else(|| "level1".into());
    let wide = args.flag("wide");
    let assets = load_game_dir(&game)?;
    let pack = pick_pack(args, &assets)?;
    finish(args)?;

    let run = |hd_pass: bool| -> Result<(f64, f64), String> {
        let mut sim = build_scene(&assets, &scene, wide)?;
        let (mut ega, mut hd) = (Vec::new(), Vec::new());
        let opts = HdRenderOpts::default();
        let mut times = Vec::with_capacity(frames);
        for i in 0..frames + 10 {
            let t = Instant::now();
            if hd_pass {
                render_frame_hd(&sim, &assets, &pack, &opts, &mut ega, &mut hd);
            } else {
                render_frame(&sim, &assets, &mut ega);
            }
            let dt = t.elapsed().as_secs_f64() * 1000.0;
            if i >= 10 {
                times.push(dt);
            }
            if scene.starts_with("level") {
                step_level(&assets, &mut sim, i + 1);
            }
        }
        times.sort_by(|a, b| a.total_cmp(b));
        let mean = times.iter().sum::<f64>() / times.len() as f64;
        let p95 = times[(times.len() * 95 / 100).min(times.len() - 1)];
        Ok((mean, p95))
    };
    let (ega_mean, ega_p95) = run(false)?;
    let (hd_mean, hd_p95) = run(true)?;
    println!(
        "scene {scene}{}, {frames} frames, pack \"{}\" scale {} ({} images)",
        if wide { " (wide)" } else { "" },
        pack.name,
        pack.scale,
        pack.len()
    );
    println!("  render_frame     {ega_mean:7.3} ms/frame (p95 {ega_p95:.3})");
    println!("  render_frame_hd  {hd_mean:7.3} ms/frame (p95 {hd_p95:.3}), EGA + HD together");
    Ok(())
}
