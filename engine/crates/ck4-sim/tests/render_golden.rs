//! Golden-hash safety net for the software renderer (`ck4_sim::render_frame`).
//!
//! Every case renders one frame and records an FNV-1a 64-bit hash over
//! `(width u32 LE, height u32 LE, RGBA bytes)`. The recorded values live in
//! `tests/golden/render_golden.txt`, one line per case:
//!
//! ```text
//! name<TAB>WIDTHxHEIGHT<TAB>16-hex-digit hash
//! ```
//!
//! * `CK4_BLESS=1 cargo test -p ck4-sim --test render_golden` rewrites the golden file.
//! * Without it the test compares, lists every mismatching / missing / extra case, writes each
//!   mismatching frame as a binary PPM to `$CARGO_TARGET_TMPDIR/render_golden/<name>.ppm`
//!   and fails once at the end.
//! * `CK4_GOLDEN_DUMP=1` additionally writes every frame as a PPM (for eyeballing).
//! * `CK4_GOLDEN_VERBOSE=1` prints exploration notes (use with `-- --nocapture`).
//!
//! Only the public API of `ck4_sim` / `ck4_formats` is used. Nothing here depends on the wall
//! clock: the sim RNG seed is pinned through `GameState::wall_clock_hundredths`.

mod common;

use common::{all_sections, load_asset_set, Rec};

// ---------------------------------------------------------------------------------------------
// The test
// ---------------------------------------------------------------------------------------------

#[test]
fn render_golden() {
    // Timing is reported only; nothing recorded depends on it.
    let t0 = std::time::Instant::now();
    let set = load_asset_set();
    let injected = set.injected;
    let t_load = t0.elapsed();

    let mut r = Rec::new();
    r.note(|| format!("OR-mask pixels injected: {injected}"));
    assert!(injected > 100_000, "OR-mask injection did not touch the assets ({injected})");

    let mut lap = std::time::Instant::now();
    let mut timings: Vec<(&str, std::time::Duration, usize)> = Vec::new();
    let mut section = |name: &'static str, r: &mut Rec, f: &mut dyn FnMut(&mut Rec)| {
        let before = r.got.len();
        f(r);
        timings.push((name, lap.elapsed(), r.got.len() - before));
        lap = std::time::Instant::now();
    };

    for (name, f) in all_sections(&set) {
        section(name, &mut r, &mut |r| f(r));
    }

    eprintln!("[golden] asset loading {:?}", t_load);
    for (name, d, n) in &timings {
        eprintln!("[golden] section {name:<14} {n:>5} cases {d:?}");
    }
    eprintln!("[golden] total {:?}", t0.elapsed());
    r.finish();
}
