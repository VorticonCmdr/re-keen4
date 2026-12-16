//! `ck4-hdpack`: command-line tool for Keen 4 HD graphics packs.
//!
//! Subcommands are listed in [`COMMANDS`]; add a row there to add one.

use std::collections::BTreeMap;
use std::path::PathBuf;
use std::time::Instant;

use ck4_hd::example::{generate, GenerateOptions, Generator};
use ck4_hd::{load_game_dir, packdir, AssetClass, RgbaImage};

struct Command {
    name: &'static str,
    usage: &'static str,
    run: fn(&mut Args) -> Result<(), String>,
}

const COMMANDS: &[Command] = &[
    Command {
        name: "example",
        usage: "example --game <dir> --scale <2|3|4|6> --out <dir> [--no-dedither] [--name <text>] [--author <text>]",
        run: cmd_example,
    },
    Command {
        name: "preview-map",
        usage: "preview-map --game <dir> --map <n> --scale <2|3|4|6> --out <file.png> [--x0 <tile>] [--y0 <tile>] [--w <tiles>] [--h <tiles>] [--no-dedither]",
        run: cmd_preview_map,
    },
    Command {
        name: "template",
        usage: "template --game <dir> --scale <2..6> --out <dir> [--sprite-margin <0..16>]",
        run: tools::cmd_template,
    },
    Command {
        name: "validate",
        usage: "validate <pack dir> --game <dir>",
        run: tools::cmd_validate,
    },
    Command {
        name: "render",
        usage: "render --game <dir> [--pack <dir> | --debug-pack <2..6>] [--scale <2..6>] --scene <name> --mode <ega|hd|split> [--split <0..1>] [--wide] [--fade <0..5>] [--highlight] --out <file.png>",
        run: tools::cmd_render,
    },
    Command {
        name: "bench",
        usage: "bench --game <dir> [--pack <dir>] --scale <2..6> --frames <n> [--scene <name>] [--wide]",
        run: tools::cmd_bench,
    },
];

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

    fn flag(&self, name: &str) -> bool {
        self.flags.iter().any(|f| f == name)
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
        match self.values.keys().next() {
            Some(k) => Err(format!("unknown option --{k}")),
            None => Ok(()),
        }
    }
}

fn usage() -> String {
    let mut s = String::from("usage: ck4-hdpack <command> [options]\n\ncommands:\n");
    for c in COMMANDS {
        s.push_str("  ");
        s.push_str(c.usage);
        s.push('\n');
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
    let result = Args::parse(&argv[1..], &["no-dedither", "wide", "highlight"]).and_then(|mut a| (cmd.run)(&mut a));
    if let Err(e) = result {
        eprintln!("ck4-hdpack {}: {e}\nusage: ck4-hdpack {}", cmd.name, cmd.usage);
        std::process::exit(1);
    }
}

fn options(args: &Args) -> GenerateOptions {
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
    let scale = args.number("scale")?.ok_or("missing --scale")?;
    let out = PathBuf::from(args.required("out")?);
    let x0 = args.number("x0")?.unwrap_or(0);
    let y0 = args.number("y0")?.unwrap_or(0);
    let w_arg = args.number("w")?;
    let h_arg = args.number("h")?;
    let opts = options(args);
    std::mem::take(args).finish()?;

    let t0 = Instant::now();
    let assets = load_game_dir(&game)?;
    let map = assets.maps.get_map(map_idx).map_err(|e| format!("map {map_idx}: {}", e.0))?;
    let (mw, mh) = (map.width as usize, map.height as usize);
    if x0 >= mw || y0 >= mh {
        return Err(format!("region origin ({x0}, {y0}) is outside the {mw}x{mh} map"));
    }
    let w = w_arg.unwrap_or(mw - x0).min(mw - x0);
    let h = h_arg.unwrap_or(mh - y0).min(mh - y0);
    let generator = Generator::new(&assets, scale, opts)?;

    let present: BTreeMap<AssetClass, Vec<u16>> =
        [AssetClass::Tile16, AssetClass::Tile16M].into_iter().map(|c| (c, generator.ids(c))).collect();
    let mut cache: BTreeMap<(AssetClass, u16), Option<RgbaImage>> = BTreeMap::new();
    let cell = 16 * scale as u32;
    let mut img = RgbaImage::new(w as u32 * cell, h as u32 * cell);
    for i in (0..img.rgba.len()).step_by(4) {
        img.rgba[i + 3] = 255;
    }
    for (class, plane) in [(AssetClass::Tile16, &map.bg_plane), (AssetClass::Tile16M, &map.fg_plane)] {
        for ty in 0..h {
            for tx in 0..w {
                let t = plane[(y0 + ty) * mw + x0 + tx];
                if class == AssetClass::Tile16M && t == 0 {
                    continue;
                }
                let tile = cache.entry((class, t)).or_insert_with(|| {
                    if present[&class].binary_search(&t).is_ok() {
                        generator.render_asset(class, t)
                    } else {
                        None
                    }
                });
                if let Some(tile) = tile {
                    img.blend_over(tile, tx as u32 * cell, ty as u32 * cell);
                }
            }
        }
    }
    packdir::write_png(&out, &img)?;
    println!(
        "wrote {} ({}x{} tiles of map {} '{}' from ({x0}, {y0}), {} distinct tiles) in {:.2}s",
        out.display(),
        w,
        h,
        map_idx,
        map.name,
        cache.len(),
        t0.elapsed().as_secs_f64()
    );
    Ok(())
}
