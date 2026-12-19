use ck4_formats::AudioArchive;
use nuked_opl3::Opl3Chip;
use serde::{Deserialize, Serialize};
use std::sync::Arc;

/// Default mixer output rate. The actual rate is per-mixer, see [`AudioMixer::set_sample_rate`].
pub const SAMPLE_RATE: u32 = 44_100;
/// Output rates accepted by [`AudioMixer::set_sample_rate`].
pub const MIN_SAMPLE_RATE: u32 = 8_000;
pub const MAX_SAMPLE_RATE: u32 = 192_000;
/// IBM PC 8253/8254 PIT input clock (`14_318_180 / 12` Hz).
const PIT_DIVISOR_CLOCK: f64 = 1_193_181.666_666_666_7;
/// Timer 0 divisor for `SDL_SetIntsPerSec(TickBase * 8)` = `1192030 / 560 = 2128` (`ID_SD.C:167, 830`).
const PIT_IMF_DIVISOR: u32 = 1_192_030 / 560;
/// Timer 0 divisor for `SDL_SetIntsPerSec(TickBase * 2)` = `1192030 / 140 = 8514` (`ID_SD.C:167, 832`).
const PIT_SFX_ONLY_DIVISOR: u32 = 1_192_030 / 140;
/// ~560.7057 Hz (+0.126% vs 560 Hz).
pub const IMF_TICK_HZ: f64 = PIT_DIVISOR_CLOCK / (PIT_IMF_DIVISOR as f64);
/// ~140.1764 Hz (every 4th IRQ while `MusicMode == smm_AdLib`).
pub const SFX_TICK_HZ: f64 = IMF_TICK_HZ / 4.0;
/// ~140.1435 Hz (every IRQ while `MusicMode == smm_Off`).
pub const SFX_ONLY_TICK_HZ: f64 = PIT_DIVISOR_CLOCK / (PIT_SFX_ONLY_DIVISOR as f64);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum SfxMode {
    #[default]
    #[serde(rename = "adlib", alias = "ad-lib")]
    AdLib,
    #[serde(rename = "pc-speaker")]
    PcSpeaker,
    #[serde(rename = "off")]
    Off,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AudioConfig {
    pub master_volume: f32,
    pub music_volume: f32,
    pub sfx_volume: f32,
    pub muted: bool,
    pub sfx_mode: SfxMode,
    pub music_enabled: bool,
}

impl Default for AudioConfig {
    fn default() -> Self {
        Self {
            master_volume: 0.85,
            music_volume: 0.72,
            sfx_volume: 0.90,
            muted: false,
            sfx_mode: SfxMode::AdLib,
            music_enabled: true,
        }
    }
}

#[derive(Debug, Clone, Copy, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AudioConfigPatch {
    pub master_volume: Option<f32>,
    pub music_volume: Option<f32>,
    pub sfx_volume: Option<f32>,
    pub muted: Option<bool>,
    pub sfx_mode: Option<SfxMode>,
    pub music_enabled: Option<bool>,
}

pub struct AudioMixer {
    archive: Arc<AudioArchive>,
    config: AudioConfig,
    sample_rate: u32,

    /// Single shared OPL chip (channel 0 = AdLib SFX, channels 1..=8 = IMF music), matching DOS `ID_SD.C`.
    chip: Opl3Chip,
    current_song: Option<usize>,
    music_cmd_idx: usize,
    music_time_count: u64,
    music_next_tick: u64,
    music_sample_acc: f64,

    active_sfx: Option<usize>,
    active_sfx_priority: u16,
    sfx_tick_idx: usize,
    sfx_sample_acc: f64,
    sfx_al_block: u8,

    pc_phase: f64,
    pc_lp: f32,
    pc_current_sample: u8,
}

impl AudioMixer {
    pub fn new(archive: Arc<AudioArchive>) -> Self {
        let mut chip = Opl3Chip::new(SAMPLE_RATE);
        init_opl3_chip(&mut chip);

        Self {
            archive,
            config: AudioConfig::default(),
            sample_rate: SAMPLE_RATE,
            chip,
            current_song: None,
            music_cmd_idx: 0,
            music_time_count: 0,
            music_next_tick: 0,
            music_sample_acc: 0.0,
            active_sfx: None,
            active_sfx_priority: 0,
            sfx_tick_idx: 0,
            sfx_sample_acc: 0.0,
            sfx_al_block: 0,
            pc_phase: 0.0,
            pc_lp: 0.0,
            pc_current_sample: 0,
        }
    }

    pub fn config(&self) -> AudioConfig {
        self.config
    }

    /// Port of `ID_SD.C:SD_SoundPlaying`. Returns the active sound index or `None`.
    /// Sound `0` represents "silence / no sound" in C (`SoundNumber != 0`), so it is never reported.
    pub fn sound_playing(&self) -> Option<usize> {
        if self.config.sfx_mode == SfxMode::Off {
            None
        } else {
            self.active_sfx.filter(|&id| id != 0)
        }
    }

    /// Port of `ID_SD.C:SD_StopSound` — immediately stops any active sound effect.
    pub fn stop_sound(&mut self) {
        self.active_sfx = None;
        self.active_sfx_priority = 0;
        self.sfx_tick_idx = 0;
        self.sfx_sample_acc = 0.0;
        self.pc_phase = 0.0;
        self.pc_lp = 0.0;
        self.pc_current_sample = 0;
        self.chip.write_register(0xb0, 0);
    }

    /// Port of `ID_SD.C:SD_MusicOff` — turns off rhythm register & music channels 1..=8 without touching channel 0 SFX.
    fn silence_music_channels(&mut self) {
        silence_opl_music(&mut self.chip);
    }

    pub fn apply_patch(&mut self, patch: AudioConfigPatch) {
        let mut cfg = self.config;
        if let Some(v) = patch.master_volume {
            cfg.master_volume = v;
        }
        if let Some(v) = patch.music_volume {
            cfg.music_volume = v;
        }
        if let Some(v) = patch.sfx_volume {
            cfg.sfx_volume = v;
        }
        if let Some(v) = patch.muted {
            cfg.muted = v;
        }
        if let Some(v) = patch.sfx_mode {
            cfg.sfx_mode = v;
        }
        if let Some(v) = patch.music_enabled {
            cfg.music_enabled = v;
        }
        self.set_config(cfg);
    }

    pub fn set_config(&mut self, cfg: AudioConfig) {
        let prev_sfx_mode = self.config.sfx_mode;
        let prev_music_enabled = self.config.music_enabled;
        self.config = AudioConfig {
            master_volume: cfg.master_volume.clamp(0.0, 1.0),
            music_volume: cfg.music_volume.clamp(0.0, 1.0),
            sfx_volume: cfg.sfx_volume.clamp(0.0, 1.0),
            muted: cfg.muted,
            sfx_mode: cfg.sfx_mode,
            music_enabled: cfg.music_enabled,
        };
        if prev_sfx_mode != self.config.sfx_mode {
            self.stop_sound();
        }
        if prev_music_enabled && !self.config.music_enabled {
            self.silence_music_channels();
        }
    }

    pub fn current_song(&self) -> Option<usize> {
        self.current_song
    }

    /// Index of the next IMF command of the current song (diagnostics / tests).
    pub fn music_position(&self) -> usize {
        self.music_cmd_idx
    }

    pub fn sample_rate(&self) -> u32 {
        self.sample_rate
    }

    /// Changes the output rate `render_stereo` produces. The OPL chip is
    /// re-initialised at the new rate, the current song restarts from the top and
    /// any playing sound effect is cut. Rates outside
    /// `MIN_SAMPLE_RATE..=MAX_SAMPLE_RATE` are ignored. Returns `true` if the rate changed.
    pub fn set_sample_rate(&mut self, rate: u32) -> bool {
        if !(MIN_SAMPLE_RATE..=MAX_SAMPLE_RATE).contains(&rate) || rate == self.sample_rate {
            return false;
        }
        self.sample_rate = rate;

        // Fresh chip rather than reset(): nuked-opl3 documents reset() with a
        // different rate as untested.
        self.chip = Opl3Chip::new(rate);
        init_opl3_chip(&mut self.chip);
        self.stop_sound();

        let song = self.current_song;
        self.restart_song(song);
        true
    }

    pub fn start_song(&mut self, song_index: Option<usize>) {
        self.silence_music_channels();
        self.current_song = song_index.filter(|&idx| idx < self.archive.music_tracks.len());
        self.music_cmd_idx = 0;
        self.music_time_count = 0;
        self.music_next_tick = 0;
        self.music_sample_acc = 0.0;
        // Prime initial 0-delay register setup commands immediately
        if self.current_song.is_some() {
            self.step_music_tick();
        }
    }

    pub fn restart_song(&mut self, song_index: Option<usize>) {
        self.current_song = None;
        self.start_song(song_index);
    }

    pub fn play_sfx(&mut self, sfx_idx: usize) {
        let (prio, len) = match self.config.sfx_mode {
            SfxMode::Off => return,
            SfxMode::AdLib => {
                let Some(adlib) = self.archive.adlib_sounds.get(sfx_idx) else {
                    return;
                };
                (adlib.priority, adlib.data.len())
            }
            SfxMode::PcSpeaker => {
                let Some(pc) = self.archive.pc_sounds.get(sfx_idx) else {
                    return;
                };
                (pc.priority, pc.data.len())
            }
        };
        if len == 0 {
            return;
        }
        if self.active_sfx.is_some() && prio < self.active_sfx_priority {
            return;
        }

        self.active_sfx = Some(sfx_idx);
        self.active_sfx_priority = prio;
        self.sfx_tick_idx = 0;
        self.sfx_sample_acc = 0.0;
        self.pc_phase = 0.0;
        self.pc_current_sample = 0;

        if self.config.sfx_mode == SfxMode::AdLib {
            // Program AdLib channel 0 instrument (mod=0x00, car=0x03) without overwriting 0xc0 (`ID_SD.C:455-480`)
            let adlib = &self.archive.adlib_sounds[sfx_idx];
            let inst = adlib.inst;
            self.chip.write_register(0x01, 0x20);
            self.chip.write_register(0xb0, 0);
            self.chip.write_register(0x20, inst.m_char);
            self.chip.write_register(0x40, inst.m_scale);
            self.chip.write_register(0x60, inst.m_attack);
            self.chip.write_register(0x80, inst.m_sus);
            self.chip.write_register(0xe0, inst.m_wave & 0x03);

            self.chip.write_register(0x23, inst.c_char);
            self.chip.write_register(0x43, inst.c_scale);
            self.chip.write_register(0x63, inst.c_attack);
            self.chip.write_register(0x83, inst.c_sus);
            self.chip.write_register(0xe3, inst.c_wave & 0x03);

            self.sfx_al_block = ((adlib.block & 7) << 2) | 0x20;
        }
        self.step_sfx_tick();
    }

    /// Fills interleaved stereo `f32` PCM (`[L, R, L, R, ...]`). Zero allocations.
    pub fn render_stereo(&mut self, out: &mut [f32]) {
        let frames = out.len() / 2;
        if frames == 0 {
            return;
        }
        let silent = self.config.muted || self.config.master_volume <= 0.0001;

        let music_samples_per_tick = (self.sample_rate as f64) / IMF_TICK_HZ;
        let sfx_tick_hz = if self.config.music_enabled {
            SFX_TICK_HZ
        } else {
            SFX_ONLY_TICK_HZ
        };
        let sfx_samples_per_tick = (self.sample_rate as f64) / sfx_tick_hz;
        let master = if silent { 0.0 } else { self.config.master_volume };
        let music_active = self.config.music_enabled && self.current_song.is_some();
        let music_gain = if music_active && !silent {
            master * self.config.music_volume * (2.6 / 32768.0)
        } else {
            0.0
        };
        let adlib_sfx_gain = if self.config.sfx_mode == SfxMode::AdLib && !silent {
            master * self.config.sfx_volume * (3.2 / 32768.0)
        } else {
            0.0
        };
        let pc_gain = if self.config.sfx_mode == SfxMode::PcSpeaker && !silent {
            master * self.config.sfx_volume * 0.24
        } else {
            0.0
        };

        let mut opl4 = [0i16; 4];

        for frame_idx in 0..frames {
            // Advance IMF 560 Hz music clock
            if music_active {
                self.music_sample_acc += 1.0;
                while self.music_sample_acc >= music_samples_per_tick {
                    self.music_sample_acc -= music_samples_per_tick;
                    self.step_music_tick();
                }
            }

            // Advance 140 Hz SFX clock
            if self.active_sfx.is_some() {
                self.sfx_sample_acc += 1.0;
                while self.sfx_sample_acc >= sfx_samples_per_tick {
                    self.sfx_sample_acc -= sfx_samples_per_tick;
                    self.sfx_tick_idx += 1;
                    self.step_sfx_tick();
                }
            }

            let mut l = 0.0f32;
            let mut r = 0.0f32;

            if music_gain > 0.0 || adlib_sfx_gain > 0.0 {
                let _ = self.chip.generate_4ch_resampled(&mut opl4);
                l += (opl4[0] as f32) * music_gain + (opl4[2] as f32) * adlib_sfx_gain;
                r += (opl4[1] as f32) * music_gain + (opl4[3] as f32) * adlib_sfx_gain;
            }
            if pc_gain > 0.0 {
                let pc_sample = self.sample_pc_speaker() * pc_gain;
                l += pc_sample;
                r += pc_sample;
            }

            out[frame_idx * 2] = l.clamp(-0.98, 0.98);
            out[frame_idx * 2 + 1] = r.clamp(-0.98, 0.98);
        }
    }

    fn step_music_tick(&mut self) {
        let Some(song_idx) = self.current_song else {
            return;
        };
        let track = &self.archive.music_tracks[song_idx];
        if track.commands.is_empty() {
            return;
        }

        while self.music_cmd_idx < track.commands.len()
            && self.music_next_tick <= self.music_time_count
        {
            let cmd = track.commands[self.music_cmd_idx];
            self.music_cmd_idx += 1;
            self.music_next_tick = self.music_time_count + cmd.delay as u64;
            let val = match cmd.reg {
                0xC0 => (cmd.val & 0x0f) | 0xC0,
                0xC1..=0xC8 => (cmd.val & 0x0f) | 0x30,
                0xE0..=0xF5 => cmd.val & 0x03,
                _ => cmd.val,
            };
            self.chip.write_register(cmd.reg as u16, val);
        }
        self.music_time_count += 1;
        if self.music_cmd_idx >= track.commands.len() {
            self.music_cmd_idx = 0;
            self.music_time_count = 0;
            self.music_next_tick = 0;
        }
    }

    fn step_sfx_tick(&mut self) {
        let Some(sfx_idx) = self.active_sfx else {
            return;
        };
        let (sample, len) = match self.config.sfx_mode {
            SfxMode::AdLib => {
                let data = &self.archive.adlib_sounds[sfx_idx].data;
                (data.get(self.sfx_tick_idx).copied(), data.len())
            }
            SfxMode::PcSpeaker => {
                let data = &self.archive.pc_sounds[sfx_idx].data;
                (data.get(self.sfx_tick_idx).copied(), data.len())
            }
            SfxMode::Off => (None, 0),
        };
        let Some(s) = sample else {
            self.stop_sound();
            return;
        };

        match self.config.sfx_mode {
            SfxMode::AdLib => {
                if s == 0 {
                    self.chip.write_register(0xb0, 0);
                } else {
                    self.chip.write_register(0xa0, s);
                    self.chip.write_register(0xb0, self.sfx_al_block);
                }
            }
            SfxMode::PcSpeaker => {
                self.pc_current_sample = s;
            }
            SfxMode::Off => {}
        }

        if self.sfx_tick_idx + 1 >= len {
            self.active_sfx = None;
            self.active_sfx_priority = 0;
            self.pc_current_sample = 0;
            if self.config.sfx_mode == SfxMode::AdLib {
                self.chip.write_register(0xb0, 0);
            }
        }
    }

    fn sample_pc_speaker(&mut self) -> f32 {
        let raw = if self.active_sfx.is_some() && self.pc_current_sample > 0 {
            let freq =
                (PIT_DIVISOR_CLOCK / ((self.pc_current_sample as f64) * 60.0)).clamp(35.0, 12_000.0);
            self.pc_phase = (self.pc_phase + freq / (self.sample_rate as f64)) % 1.0;
            if self.pc_phase < 0.5 {
                1.0f32
            } else {
                -1.0f32
            }
        } else {
            0.0
        };
        // Gentle single-pole smoothing to tame harsh aliasing
        self.pc_lp += (raw - self.pc_lp) * 0.42;
        self.pc_lp
    }
}

fn init_opl3_chip(chip: &mut Opl3Chip) {
    chip.write_register(0x105, 0x01);
    chip.write_register(0x01, 0x20);
    chip.write_register(0xC0, 0xC0);
    for ch in 1..=8u16 {
        chip.write_register(0xC0 + ch, 0x30);
    }
}

fn silence_opl_music(chip: &mut Opl3Chip) {
    chip.write_register(0xbd, 0);
    for ch in 1..=8u16 {
        chip.write_register(0xb0 + ch, 0);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ck4_formats::Keen4Assets;
    use std::path::Path;

    fn load_archive() -> Arc<AudioArchive> {
        let base = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../game");
        let game_dir = ck4_formats::resolve_game_dir(&base);
        let exe = std::fs::read(ck4_formats::find_game_exe(&game_dir).unwrap()).unwrap();
        let ega = std::fs::read(game_dir.join("EGAGRAPH.CK4")).unwrap();
        let maps = std::fs::read(game_dir.join("GAMEMAPS.CK4")).unwrap();
        let audio = std::fs::read(game_dir.join("AUDIO.CK4")).unwrap();
        Keen4Assets::from_bytes(&exe, &ega, &maps, &audio).unwrap().audio
    }

    #[test]
    fn audio_config_deserializes_adlib_aliases() {
        let a: AudioConfig = serde_json::from_str(
            r#"{"masterVolume":0.8,"musicVolume":0.7,"sfxVolume":0.9,"muted":false,"sfxMode":"adlib","musicEnabled":true}"#,
        )
        .unwrap();
        assert_eq!(a.sfx_mode, SfxMode::AdLib);
        let b: AudioConfig = serde_json::from_str(
            r#"{"masterVolume":0.8,"musicVolume":0.7,"sfxVolume":0.9,"muted":false,"sfxMode":"ad-lib","musicEnabled":true}"#,
        )
        .unwrap();
        assert_eq!(b.sfx_mode, SfxMode::AdLib);
    }

    #[test]
    fn opl3_music_and_sfx_produce_audio() {
        let arc = load_archive();
        let mut mixer = AudioMixer::new(arc);
        mixer.start_song(Some(0));
        let mut buf = vec![0.0f32; 4096 * 2];
        mixer.render_stereo(&mut buf);
        let rms: f32 = (buf.iter().map(|s| s * s).sum::<f32>() / buf.len() as f32).sqrt();
        assert!(rms > 0.001, "Expected IMF music audio, got RMS={rms}");

        mixer.start_song(None);
        mixer.play_sfx(2); // Jump
        buf.fill(0.0);
        mixer.render_stereo(&mut buf);
        let sfx_rms: f32 = (buf.iter().map(|s| s * s).sum::<f32>() / buf.len() as f32).sqrt();
        assert!(sfx_rms > 0.001, "Expected AdLib SFX audio, got RMS={sfx_rms}");

        let mut cfg = mixer.config();
        cfg.sfx_mode = SfxMode::PcSpeaker;
        mixer.set_config(cfg);
        mixer.play_sfx(2);
        buf.fill(0.0);
        mixer.render_stereo(&mut buf);
        let pc_rms: f32 = (buf.iter().map(|s| s * s).sum::<f32>() / buf.len() as f32).sqrt();
        assert!(pc_rms > 0.001, "Expected PC speaker SFX audio, got RMS={pc_rms}");
    }

    #[test]
    fn sample_rate_is_configurable_and_keeps_music_tempo() {
        let arc = load_archive();
        let mut mixer = AudioMixer::new(arc);
        assert_eq!(mixer.sample_rate(), SAMPLE_RATE);
        assert!(!mixer.set_sample_rate(SAMPLE_RATE), "unchanged rate is a no-op");
        assert!(!mixer.set_sample_rate(4_000), "too low is ignored");
        assert!(!mixer.set_sample_rate(400_000), "too high is ignored");
        assert_eq!(mixer.sample_rate(), SAMPLE_RATE);

        mixer.start_song(Some(0));
        assert!(mixer.set_sample_rate(48_000));
        assert_eq!(mixer.sample_rate(), 48_000);
        assert_eq!(mixer.current_song(), Some(0), "song survives the rate change");

        // One second of output at 48 kHz must advance the IMF clock by ~560 ticks,
        // i.e. the same musical time as one second at 44.1 kHz.
        let mut buf = vec![0.0f32; 48_000 * 2];
        mixer.render_stereo(&mut buf);
        let rms: f32 = (buf.iter().map(|s| s * s).sum::<f32>() / buf.len() as f32).sqrt();
        assert!(rms > 0.001, "Expected music at 48 kHz, got RMS={rms}");

        let mut ref_mixer = AudioMixer::new(load_archive());
        ref_mixer.start_song(Some(0));
        let mut ref_buf = vec![0.0f32; 44_100 * 2];
        ref_mixer.render_stereo(&mut ref_buf);
        assert_eq!(mixer.music_cmd_idx, ref_mixer.music_cmd_idx, "same tempo at both rates");
    }

    #[test]
    fn switching_sound_mode_stops_current_sound_and_sound_playing_tracks_state() {
        let arc = load_archive();
        let mut mixer = AudioMixer::new(arc);
        assert_eq!(mixer.sound_playing(), None);

        mixer.play_sfx(2); // Jump
        assert_eq!(mixer.sound_playing(), Some(2));

        let mut cfg = mixer.config();
        cfg.sfx_mode = SfxMode::PcSpeaker;
        mixer.set_config(cfg);
        assert_eq!(
            mixer.sound_playing(),
            None,
            "Changing sfx_mode must call stop_sound()"
        );

        mixer.play_sfx(2);
        assert_eq!(mixer.sound_playing(), Some(2));
        mixer.stop_sound();
        assert_eq!(mixer.sound_playing(), None);
    }

    #[test]
    fn shared_opl_chip_preserves_sfx_on_music_stop_and_does_not_force_c0() {
        let arc = load_archive();
        let mut mixer = AudioMixer::new(arc);
        mixer.start_song(Some(0));
        let mut buf = vec![0.0f32; 2048 * 2];
        mixer.render_stereo(&mut buf);

        mixer.play_sfx(2);
        assert_eq!(mixer.sound_playing(), Some(2));

        // Stopping music silences music channels without destroying active SFX on channel 0
        mixer.start_song(None);
        assert_eq!(mixer.current_song(), None);
        assert_eq!(mixer.sound_playing(), Some(2));

        // Restarting song starts cleanly from the beginning
        mixer.start_song(Some(0));
        assert_eq!(mixer.current_song(), Some(0));
        assert!(mixer.music_position() >= 1);
    }

    fn make_synthetic_archive(
        pc_sounds: Vec<ck4_formats::PcSoundAsset>,
        adlib_sounds: Vec<ck4_formats::AdLibSoundAsset>,
        music_tracks: Vec<ck4_formats::ImfMusicAsset>,
    ) -> Arc<AudioArchive> {
        Arc::new(AudioArchive {
            pc_sounds,
            adlib_sounds,
            music_tracks,
        })
    }

    fn test_inst() -> ck4_formats::AdLibInstrument {
        ck4_formats::AdLibInstrument {
            m_char: 0x01,
            c_char: 0x01,
            m_scale: 0x10,
            c_scale: 0x00,
            m_attack: 0xf0,
            c_attack: 0xf0,
            m_sus: 0x0f,
            c_sus: 0x0f,
            m_wave: 0x00,
            c_wave: 0x00,
            n_conn: 0x00,
            voice: 0x00,
            mode: 0x00,
        }
    }

    #[test]
    fn tick_rates_match_dos_pit_divisors() {
        assert!((IMF_TICK_HZ - (1_193_181.666_666_666_7 / 2128.0)).abs() < 1e-9);
        assert!(IMF_TICK_HZ > 560.6 && IMF_TICK_HZ < 560.8);
        assert!((SFX_TICK_HZ - IMF_TICK_HZ / 4.0).abs() < 1e-9);
        assert!(SFX_TICK_HZ > 140.15 && SFX_TICK_HZ < 140.20);
        assert!(SFX_ONLY_TICK_HZ > 140.10 && SFX_ONLY_TICK_HZ < 140.18);
    }

    #[test]
    fn music_loop_wraps_immediately_without_waiting_final_delay_or_silencing_chip() {
        // Set up ch1 voice cleanly on tick 0, then wait 1 tick, then issue a final dummy command with huge delay=500.
        // In ID_SD.C:SDL_ALService, hitting the final command immediately wraps sqHackPtr/alTimeCount to 0
        // without waiting out that command's delay and without silencing active OPL channels.
        let commands = vec![
            ck4_formats::ImfCommand { reg: 0x24, val: 0x21, delay: 0 },
            ck4_formats::ImfCommand { reg: 0x44, val: 0x00, delay: 0 },
            ck4_formats::ImfCommand { reg: 0x64, val: 0xf0, delay: 0 },
            ck4_formats::ImfCommand { reg: 0x84, val: 0x0f, delay: 0 },
            ck4_formats::ImfCommand { reg: 0xc1, val: 0x01, delay: 0 },
            ck4_formats::ImfCommand { reg: 0xa1, val: 0x98, delay: 0 },
            ck4_formats::ImfCommand { reg: 0xb1, val: 0x31, delay: 1 },
            ck4_formats::ImfCommand { reg: 0x24, val: 0x21, delay: 500 },
        ];
        let arc = make_synthetic_archive(
            vec![],
            vec![],
            vec![ck4_formats::ImfMusicAsset {
                index: 0,
                commands,
                total_ticks: 501,
            }],
        );
        let mut mixer = AudioMixer::new(arc);
        mixer.start_song(Some(0));
        // start_song() primes tick 0: runs commands 0..=6 and schedules next tick at 1.
        assert_eq!(mixer.music_position(), 7);
        assert_eq!(mixer.music_time_count, 1);

        // Next tick runs command 7 (delay=500) and IMMEDIATELY wraps to idx=0, time=0, next=0.
        mixer.step_music_tick();
        assert_eq!(mixer.music_position(), 0);
        assert_eq!(mixer.music_time_count, 0);
        assert_eq!(mixer.music_next_tick, 0);

        // Rendering a small buffer produces audio from ch1 without waiting 500 ticks or muting it.
        let mut buf = vec![0.0f32; 2048 * 2];
        mixer.render_stereo(&mut buf);
        let rms: f32 = (buf.iter().map(|s| s * s).sum::<f32>() / buf.len() as f32).sqrt();
        assert!(rms > 0.001, "Expected uninterrupted looping ch1 audio, got RMS={rms}");
    }

    #[test]
    fn sfx_last_sample_is_not_held_extra_tick() {
        let dummy_pc = ck4_formats::PcSoundAsset {
            index: 0,
            priority: 1,
            data: vec![1],
        };
        let dummy_adlib = ck4_formats::AdLibSoundAsset {
            index: 0,
            priority: 1,
            inst: test_inst(),
            block: 4,
            data: vec![1],
        };
        let arc = make_synthetic_archive(
            vec![
                dummy_pc,
                ck4_formats::PcSoundAsset {
                    index: 1,
                    priority: 10,
                    data: vec![40, 42, 44],
                },
                ck4_formats::PcSoundAsset {
                    index: 2,
                    priority: 10,
                    data: vec![40],
                },
            ],
            vec![
                dummy_adlib,
                ck4_formats::AdLibSoundAsset {
                    index: 1,
                    priority: 10,
                    inst: test_inst(),
                    block: 4,
                    data: vec![40, 42, 44],
                },
                ck4_formats::AdLibSoundAsset {
                    index: 2,
                    priority: 10,
                    inst: test_inst(),
                    block: 4,
                    data: vec![40],
                },
            ],
            vec![],
        );

        let mut mixer = AudioMixer::new(arc);
        // 3-sample AdLib SFX: tick 0 runs synchronously inside play_sfx, leaving ticks 1 and 2.
        // Finishing on tick 2 clears active_sfx rather than holding sample 2 into tick 3.
        mixer.play_sfx(1);
        assert_eq!(mixer.sound_playing(), Some(1));
        mixer.sfx_tick_idx = 1;
        mixer.step_sfx_tick();
        assert_eq!(mixer.sound_playing(), Some(1));
        mixer.sfx_tick_idx = 2;
        mixer.step_sfx_tick();
        assert_eq!(mixer.sound_playing(), None);

        // Single-sample SFX completes on tick 0 inside play_sfx (`!(--lengthLeft)`).
        mixer.play_sfx(2);
        assert_eq!(mixer.sound_playing(), None);

        // Same 3-sample duration behavior for PC speaker.
        let mut cfg = mixer.config();
        cfg.sfx_mode = SfxMode::PcSpeaker;
        mixer.set_config(cfg);
        mixer.play_sfx(1);
        assert_eq!(mixer.sound_playing(), Some(1));
        assert_eq!(mixer.pc_current_sample, 40);
        mixer.sfx_tick_idx = 1;
        mixer.step_sfx_tick();
        assert_eq!(mixer.sound_playing(), Some(1));
        assert_eq!(mixer.pc_current_sample, 42);
        mixer.sfx_tick_idx = 2;
        mixer.step_sfx_tick();
        assert_eq!(mixer.sound_playing(), None);
        assert_eq!(mixer.pc_current_sample, 0);
    }

    #[test]
    fn pc_speaker_uses_pc_priority_table_not_adlib() {
        // Sound 1: PC priority 100, AdLib priority 10
        // Sound 2: PC priority 50, AdLib priority 200
        let arc = make_synthetic_archive(
            vec![
                ck4_formats::PcSoundAsset {
                    index: 0,
                    priority: 1,
                    data: vec![1],
                },
                ck4_formats::PcSoundAsset {
                    index: 1,
                    priority: 100,
                    data: vec![40, 42, 44, 46],
                },
                ck4_formats::PcSoundAsset {
                    index: 2,
                    priority: 50,
                    data: vec![50, 52, 54, 56],
                },
            ],
            vec![
                ck4_formats::AdLibSoundAsset {
                    index: 0,
                    priority: 1,
                    inst: test_inst(),
                    block: 4,
                    data: vec![1],
                },
                ck4_formats::AdLibSoundAsset {
                    index: 1,
                    priority: 10,
                    inst: test_inst(),
                    block: 4,
                    data: vec![40, 42, 44, 46],
                },
                ck4_formats::AdLibSoundAsset {
                    index: 2,
                    priority: 200,
                    inst: test_inst(),
                    block: 4,
                    data: vec![50, 52, 54, 56],
                },
            ],
            vec![],
        );
        let mut mixer = AudioMixer::new(arc);

        // AdLib mode uses AdLib priorities: sound 2 (200) preempts sound 1 (10).
        mixer.play_sfx(1);
        mixer.play_sfx(2);
        assert_eq!(mixer.sound_playing(), Some(2));

        // PC speaker mode uses PC priorities: sound 2 (50) must NOT preempt sound 1 (100).
        let mut cfg = mixer.config();
        cfg.sfx_mode = SfxMode::PcSpeaker;
        mixer.set_config(cfg);
        mixer.play_sfx(1);
        mixer.play_sfx(2);
        assert_eq!(mixer.sound_playing(), Some(1));
    }

    #[test]
    fn muted_music_stays_silent_during_adlib_sfx_and_music_level_does_not_pump() {
        // 1. With music on channel 1 and SFX on channel 0, music_volume=0.0 must leak ZERO music while SFX plays
        let arc_synth = make_synthetic_archive(
            vec![],
            vec![ck4_formats::AdLibSoundAsset {
                index: 0,
                priority: 100,
                inst: test_inst(),
                block: 4,
                data: vec![0x60; 20],
            }],
            vec![ck4_formats::ImfMusicAsset {
                index: 0,
                total_ticks: 200,
                commands: vec![
                    ck4_formats::ImfCommand { reg: 0x24, val: 0x21, delay: 0 },
                    ck4_formats::ImfCommand { reg: 0x44, val: 0x00, delay: 0 },
                    ck4_formats::ImfCommand { reg: 0x64, val: 0xf0, delay: 0 },
                    ck4_formats::ImfCommand { reg: 0x84, val: 0x0f, delay: 0 },
                    ck4_formats::ImfCommand { reg: 0xc1, val: 0x01, delay: 0 },
                    ck4_formats::ImfCommand { reg: 0xa1, val: 0x98, delay: 0 },
                    ck4_formats::ImfCommand { reg: 0xb1, val: 0x31, delay: 200 },
                ],
            }],
        );
        let mut m_with_song = AudioMixer::new(arc_synth.clone());
        let mut m_no_song = AudioMixer::new(arc_synth);
        let silent_music_cfg = AudioConfig {
            master_volume: 1.0,
            music_volume: 0.0,
            sfx_volume: 1.0,
            muted: false,
            sfx_mode: SfxMode::AdLib,
            music_enabled: true,
        };
        m_with_song.set_config(silent_music_cfg);
        m_no_song.set_config(silent_music_cfg);
        m_with_song.start_song(Some(0));
        m_with_song.play_sfx(0);
        m_no_song.play_sfx(0);
        let mut buf_song = vec![0.0f32; 4096 * 2];
        let mut buf_no_song = vec![0.0f32; 4096 * 2];
        m_with_song.render_stereo(&mut buf_song);
        m_no_song.render_stereo(&mut buf_no_song);
        let rms_song: f32 =
            (buf_song.iter().map(|s| s * s).sum::<f32>() / buf_song.len() as f32).sqrt();
        assert!(rms_song > 0.001, "AdLib SFX itself should be audible");
        assert_eq!(
            buf_song, buf_no_song,
            "Muted music (music_volume=0.0) must not leak into output while AdLib SFX plays"
        );

        // 2. Real archive: active music with sfx_volume=0.0 must remain bit-for-bit identical when AdLib SFX plays (no gain pumping)
        let arc = load_archive();
        let mut m_quiet_sfx = AudioMixer::new(arc.clone());
        let mut m_ref = AudioMixer::new(arc);
        let music_only_cfg = AudioConfig {
            master_volume: 1.0,
            music_volume: 0.72,
            sfx_volume: 0.0,
            muted: false,
            sfx_mode: SfxMode::AdLib,
            music_enabled: true,
        };
        m_quiet_sfx.set_config(music_only_cfg);
        m_ref.set_config(music_only_cfg);
        m_quiet_sfx.start_song(Some(0));
        m_ref.start_song(Some(0));
        let mut pre = vec![0.0f32; 1024 * 2];
        let mut pre_ref = vec![0.0f32; 1024 * 2];
        m_quiet_sfx.render_stereo(&mut pre);
        m_ref.render_stereo(&mut pre_ref);
        assert_eq!(pre, pre_ref);

        m_quiet_sfx.play_sfx(2);
        let mut during = vec![0.0f32; 2048 * 2];
        let mut during_ref = vec![0.0f32; 2048 * 2];
        m_quiet_sfx.render_stereo(&mut during);
        m_ref.render_stereo(&mut during_ref);
        assert_eq!(
            during, during_ref,
            "Playing an AdLib SFX must not pump the music channel gain"
        );
    }

    #[test]
    fn audio_config_patch_updates_only_specified_fields() {
        let mut mixer = AudioMixer::new(load_archive());
        mixer.apply_patch(AudioConfigPatch {
            sfx_mode: Some(SfxMode::PcSpeaker),
            music_enabled: Some(false),
            ..Default::default()
        });
        assert_eq!(mixer.config().sfx_mode, SfxMode::PcSpeaker);
        assert!(!mixer.config().music_enabled);

        mixer.apply_patch(AudioConfigPatch {
            music_volume: Some(0.4),
            ..Default::default()
        });
        assert!((mixer.config().music_volume - 0.4).abs() < 1e-6);
        assert_eq!(mixer.config().sfx_mode, SfxMode::PcSpeaker);
        assert!(!mixer.config().music_enabled);
    }

    #[test]
    fn muted_mixer_advances_sfx_and_music_without_stale_effect_after_unmute() {
        let mut mixer = AudioMixer::new(load_archive());
        let mut cfg = mixer.config();
        cfg.muted = true;
        mixer.set_config(cfg);

        mixer.start_song(Some(0));
        let start_pos = mixer.music_position();
        mixer.play_sfx(2);
        assert_eq!(mixer.sound_playing(), Some(2));

        // Render enough frames while muted for SFX to finish (~1 sec at 44.1 kHz)
        let mut muted_buf = vec![1.0f32; 44_100 * 2];
        mixer.render_stereo(&mut muted_buf);
        assert!(
            muted_buf.iter().all(|&s| s == 0.0),
            "Muted output buffer must be all zeros"
        );
        assert_eq!(
            mixer.sound_playing(),
            None,
            "Muted mixer must advance SFX to completion rather than freezing it"
        );
        assert_ne!(
            mixer.music_position(),
            start_pos,
            "Muted mixer must advance music clock"
        );

        // Unmuting must not play a stale leftover effect
        cfg.muted = false;
        mixer.set_config(cfg);
        assert_eq!(mixer.sound_playing(), None);
    }

    #[test]
    fn sound_playing_hides_sound_zero_and_start_song_restarts_current_song() {
        let mut mixer = AudioMixer::new(load_archive());
        mixer.play_sfx(0);
        assert_eq!(
            mixer.sound_playing(),
            None,
            "Sound 0 must not be reported by sound_playing()"
        );
        mixer.play_sfx(2);
        assert_eq!(mixer.sound_playing(), Some(2));

        mixer.start_song(Some(0));
        let initial_pos = mixer.music_position();
        let mut buf = vec![0.0f32; 4096 * 2];
        mixer.render_stereo(&mut buf);
        assert!(mixer.music_position() > initial_pos);

        // Calling start_song on an already-current song must restart it from the top
        mixer.start_song(Some(0));
        assert_eq!(mixer.current_song(), Some(0));
        assert_eq!(mixer.music_position(), initial_pos);
    }
}
