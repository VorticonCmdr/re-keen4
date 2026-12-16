use ck4_formats::Keen4Assets;

/// Port of `ID_US_A.ASM:US_InitRndT`.
pub fn init_rnd(rnd_index: &mut u8, seed: u8) {
    *rnd_index = seed;
}

/// Reads the system clock's hundredths of a second (`0..=99`), matching DOS `INT 21h/2Ch` `DL`.
pub fn system_clock_hundredths(fallback_tick: u64) -> u8 {
    #[cfg(not(target_arch = "wasm32"))]
    {
        if let Ok(d) = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH) {
            return ((d.subsec_millis() / 10) % 100) as u8;
        }
    }
    (fallback_tick % 100) as u8
}

/// Port of `ID_US_A.ASM:US_InitRndT` with `randomize` flag and optional host clock seed.
/// Deterministic inside the simulation: uses `wall_clock_hundredths` if set, otherwise `fallback_tick`.
pub fn init_rnd_t(
    rnd_index: &mut u8,
    randomize: bool,
    wall_clock_hundredths: Option<u8>,
    fallback_tick: u64,
) {
    if !randomize {
        *rnd_index = 0;
    } else {
        *rnd_index = wall_clock_hundredths
            .map(|v| v % 100)
            .unwrap_or_else(|| (fallback_tick % 100) as u8);
    }
}

/// Port of `ID_US_A.ASM:US_RndT`. Returns a deterministic pseudo-random byte `0..=255`.
pub fn next_rnd(assets: &Keen4Assets, rnd_index: &mut u8) -> i32 {
    *rnd_index = rnd_index.wrapping_add(1);
    assets.exe.rndtable[*rnd_index as usize] as i32
}
