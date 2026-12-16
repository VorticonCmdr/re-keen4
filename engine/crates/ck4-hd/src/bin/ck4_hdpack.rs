//! `ck4-hdpack`: command-line tool for Keen 4 HD graphics packs.
//!
//! Subcommands are listed in [`COMMANDS`]; add a row there to add one.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::time::Instant;

use ck4_formats::{DecodedMap, Keen4Assets};
use ck4_hd::example::{generate, GenerateOptions, Generator};
use ck4_hd::loader::{asset_ref, load_dir, Severity};
use ck4_hd::mapview::{stitch_map, Region, StitchOptions};
use ck4_hd::{load_game_dir, packdir, AssetClass};
use ck4_sim::hd::{HdImage, HdPack};

struct Command {
    name: &'static str,
    usage: &'static str,
    /// Defaults and option rules, printed under the usage line.
    notes: &'static str,
    run: fn(&mut Args) -> Result<(), String>,
}

const COMMANDS: &[Command] = &[
    Command {
        name: "example",
        usage: "example --game <dir> --scale <2|3|4|6> --out <dir> [--no-dedither] [--name <text>] [--author <text>]",
        notes: "--name defaults to \"Example <scale>x\", --author to \"ck4-hdpack example generator\".",
        run: cmd_example,
    },
    Command {
        name: "preview-map",
        usage: "preview-map --game <dir> --map <n> --out <file.png> (--scale <2|3|4|6> | --pack <dir>) [--x0 <tile>] [--y0 <tile>] [--w <tiles>] [--h <tiles>] [--grid] [--highlight-fallbacks] [--no-dedither]",
        notes: "Without --pack the example generator draws the tiles at --scale (--no-dedither applies here only).\n\
                With --pack the pack's tiles are drawn at the pack's scale (--scale may be given only if equal);\n\
                tiles it does not replace are the upscaled EGA tiles through the pack palette, as in the game.\n\
                The region defaults to the whole map.",
        run: cmd_preview_map,
    },
    Command {
        name: "template",
        usage: "template --game <dir> --scale <2..6> --out <dir> [--sprite-margin <0..16>]",
        notes: "--sprite-margin defaults to 0.",
        run: tools::cmd_template,
    },
    Command {
        name: "validate",
        usage: "validate (<pack dir> | --pack <dir>) --game <dir> [--seams [--top <n>]]",
        notes: "Exits 1 when the pack has errors. --seams ranks visible edges between neighbouring replaced\n\
                tiles (a hint only, never an error); --top defaults to 20.",
        run: tools::cmd_validate,
    },
    Command {
        name: "render",
        usage: "render --game <dir> --scene <name> --mode <ega|hd|split> --out <file.png> [--pack <dir> | --debug-pack <2..6>] [--scale <2..6>] [--split <0..1>] [--wide] [--fade <0..5>] [--highlight]",
        notes: "--scale defaults to 4 and is ignored with --pack or --debug-pack; --split defaults to 0.5;\n\
                --fade defaults to the scene's own level. Run without --scene to list the scenes.",
        run: tools::cmd_render,
    },
    Command {
        name: "bench",
        usage: "bench --game <dir> [--pack <dir> | --debug-pack <2..6>] [--scale <2..6>] [--frames <n>] [--scene <name>] [--wide]",
        notes: "--scale defaults to 4 and is ignored with --pack or --debug-pack; --frames defaults to 300;\n\
                --scene defaults to level1.",
        run: tools::cmd_bench,
    },
];

/// Flags that take no value.
const FLAGS: &[&str] = &["no-dedither", "wide", "highlight", "grid", "highlight-fallbacks", "seams"];

#[path = "ck4_hdpack/tools.rs"]
mod tools;

/// Hand-rolled `--key value` / `--flag` parser.
#[derive(Default)]
struct Args {
    values: BTreeMap<String, String>,
    flags: Vec<String>,
    positional: Vec<String>,
}

impl Args {
    fn parse(raw: &[String], flag_names: &[&str]) -> Result<Args, String> {
        let mut values = BTreeMap::new();
        let mut flags = Vec::new();
        let mut positional = Vec::new();
        let mut i = 0;
        while i < raw.len() {
            let a = &raw[i];
            let Some(key) = a.strip_prefix("--") else {
                positional.push(a.clone());
                i += 1;
                continue;
            };
            if let Some((k, v)) = key.split_once('=') {
                values.insert(k.to_string(), v.to_string());
            } else if flag_names.contains(&key) {
                flags.push(key.to_string());
            } else {
                let v = raw.get(i + 1).ok_or_else(|| format!("--{key} needs a value"))?;
                values.insert(key.to_string(), v.clone());
                i += 1;
            }
            i += 1;
        }
        Ok(Args { values, flags, positional })
    }

    /// Takes a value-less flag: `true` when it was given.
    fn flag(&mut self, name: &str) -> bool {
        let before = self.flags.len();
        self.flags.retain(|f| f != name);
        self.flags.len() != before
    }

    fn take(&mut self, name: &str) -> Option<String> {
        self.values.remove(name)
    }

    fn required(&mut self, name: &str) -> Result<String, String> {
        self.take(name).ok_or_else(|| format!("missing --{name}"))
    }

    fn number(&mut self, name: &str) -> Result<Option<usize>, String> {
        match self.take(name) {
            None => Ok(None),
            Some(v) => v.parse().map(Some).map_err(|_| format!("--{name}: '{v}' is not a number")),
        }
    }

    fn finish(self) -> Result<(), String> {
        if let Some(p) = self.positional.first() {
            return Err(format!("unexpected argument '{p}'"));
        }
        match self.values.keys().next().or(self.flags.first()) {
            Some(k) => Err(format!("unknown option --{k}")),
            None => Ok(()),
        }
    }
}

fn command_usage(c: &Command) -> String {
    let mut s = format!("  {}\n", c.usage);
    for line in c.notes.lines() {
        s.push_str("      ");
        s.push_str(line.trim());
        s.push('\n');
    }
    s
}

fn usage() -> String {
    let mut s = String::from("usage: ck4-hdpack <command> [options]\n\ncommands:\n");
    for c in COMMANDS {
        s.push_str(&command_usage(c));
    }
    s
}

fn main() {
    let argv: Vec<String> = std::env::args().skip(1).collect();
    let Some(name) = argv.first() else {
        eprint!("{}", usage());
        std::process::exit(2);
    };
    if name == "help" || name == "--help" || name == "-h" {
        print!("{}", usage());
        return;
    }
    let Some(cmd) = COMMANDS.iter().find(|c| c.name == name) else {
        eprintln!("unknown command '{name}'\n");
        eprint!("{}", usage());
        std::process::exit(2);
    };
    let result = Args::parse(&argv[1..], FLAGS).and_then(|mut a| (cmd.run)(&mut a));
    if let Err(e) = result {
        eprint!("ck4-hdpack {}: {e}\nusage: ck4-hdpack {}", cmd.name, command_usage(cmd).trim_start());
        std::process::exit(1);
    }
}

fn options(args: &mut Args) -> GenerateOptions {
    GenerateOptions { dedither: !args.flag("no-dedither"), ..GenerateOptions::default() }
}

fn cmd_example(args: &mut Args) -> Result<(), String> {
    let game = PathBuf::from(args.required("game")?);
    let scale = args.number("scale")?.ok_or("missing --scale")?;
    let out = PathBuf::from(args.required("out")?);
    let name = args.take("name").unwrap_or_else(|| format!("Example {scale}x"));
    let author = args.take("author").unwrap_or_else(|| "ck4-hdpack example generator".into());
    let opts = options(args);
    std::mem::take(args).finish()?;

    let t0 = Instant::now();
    let assets = load_game_dir(&game)?;
    let t1 = Instant::now();
    let pack = generate(&assets, scale, &opts)?;
    let t2 = Instant::now();
    let files = packdir::write_pack(&out, &pack, &name, &author)?;
    let t3 = Instant::now();

    let mut per_class: BTreeMap<AssetClass, usize> = BTreeMap::new();
    for &(c, _) in pack.images.keys() {
        *per_class.entry(c).or_default() += 1;
    }
    let summary: Vec<String> = per_class.iter().map(|(c, n)| format!("{} {n}", c.name())).collect();
    println!("wrote {} ({} files): {}", out.display(), files, summary.join(", "));
    println!(
        "load {:.2}s, generate {:.2}s, write {:.2}s",
        (t1 - t0).as_secs_f64(),
        (t2 - t1).as_secs_f64(),
        (t3 - t2).as_secs_f64()
    );
    Ok(())
}

fn cmd_preview_map(args: &mut Args) -> Result<(), String> {
    let game = PathBuf::from(args.required("game")?);
    let map_idx = args.number("map")?.ok_or("missing --map")?;
    let scale_arg = args.number("scale")?;
    let pack_dir = args.take("pack");
    let out = PathBuf::from(args.required("out")?);
    let x0 = args.number("x0")?.unwrap_or(0);
    let y0 = args.number("y0")?.unwrap_or(0);
    let w_arg = args.number("w")?;
    let h_arg = args.number("h")?;
    let stitch = StitchOptions { grid: args.flag("grid"), highlight_fallbacks: args.flag("highlight-fallbacks") };
    let no_dedither = args.flag("no-dedither");
    std::mem::take(args).finish()?;
    if pack_dir.is_some() && no_dedither {
        return Err("--no-dedither applies only without --pack".into());
    }

    let t0 = Instant::now();
    let assets = load_game_dir(&game)?;
    let map = assets.maps.get_map(map_idx).map_err(|e| format!("map {map_idx}: {}", e.0))?;
    let region = Region::clipped(map, x0, y0, w_arg, h_arg)?;
    let (pack, source) = match pack_dir {
        Some(dir) => {
            let dir = Path::new(&dir);
            if !dir.is_dir() {
                return Err(format!("{} is not a folder", dir.display()));
            }
            let (loader, msgs) = load_dir(&assets, dir);
            let errors = msgs.iter().filter(|m| m.severity == Severity::Error).count();
            if errors > 0 {
                eprintln!("note: the pack has {errors} errors (run validate); drawing what loaded");
            }
            let pack = loader.into_pack();
            if let Some(s) = scale_arg {
                if s != pack.scale {
                    return Err(format!("--scale {s} differs from the pack's scale {}; leave --scale out", pack.scale));
                }
            }
            let source = format!("pack \"{}\"", pack.name);
            (pack, source)
        }
        None => {
            let scale = scale_arg.ok_or("missing --scale (or give --pack)")?;
            let opts = GenerateOptions { dedither: !no_dedither, ..GenerateOptions::default() };
            (generated_tiles(&assets, map, region, scale, opts)?, "example generator".to_string())
        }
    };
    let (img, stats) = stitch_map(&assets, map, &pack, region, stitch);
    packdir::write_png(&out, &img)?;
    println!(
        "wrote {} ({}x{} px: {}x{} tiles of map {} '{}' from ({}, {}), {} at scale {}; {} distinct tiles, {} cells from the pack, {} from EGA art) in {:.2}s",
        out.display(),
        img.w,
        img.h,
        region.w,
        region.h,
        map_idx,
        map.name,
        region.x0,
        region.y0,
        source,
        pack.scale,
        stats.distinct,
        stats.hd_cells,
        stats.fallback_cells,
        t0.elapsed().as_secs_f64()
    );
    Ok(())
}

/// The example generator's images for the tiles used in a map region.
fn generated_tiles(
    assets: &Keen4Assets,
    map: &DecodedMap,
    region: Region,
    scale: usize,
    opts: GenerateOptions,
) -> Result<HdPack, String> {
    let generator = Generator::new(assets, scale, opts)?;
    let mut pack = HdPack::new(scale);
    let mw = map.width as usize;
    for (class, plane) in [(AssetClass::Tile16, &map.bg_plane), (AssetClass::Tile16M, &map.fg_plane)] {
        let present = generator.ids(class);
        for ty in region.y0..region.y0 + region.h {
            for tx in region.x0..region.x0 + region.w {
                let t = plane[ty * mw + tx];
                let r = asset_ref(class, t as usize);
                if pack.get(r).is_some() || present.binary_search(&t).is_err() {
                    continue;
                }
                if let Some(img) = generator.render_asset(class, t) {
                    pack.put(r, HdImage::from_straight_rgba(img.w, img.h, img.rgba));
                }
            }
        }
    }
    Ok(pack)
}
