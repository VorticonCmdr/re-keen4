use ck4_formats::AudioArchive;
use nuked_opl3::Opl3Chip;
use serde::{Deserialize, Serialize};
use std::sync::Arc;

/// Default mixer output rate. The actual rate is per-mixer, see [`AudioMixer::set_sample_rate`].
pub const SAMPLE_RATE: u32 = 44_100;
/// Output rates accepted by [`AudioMixer::set_sample_rate`].
pub const MIN_SAMPLE_RATE: u32 = 8_000;
pub const MAX_SAMPLE_RATE: u32 = 192_000;
const IMF_TICK_HZ: f64 = 560.0;
const SFX_TICK_HZ: f64 = 140.0;
const PIT_DIVISOR_CLOCK: f64 = 1_193_181.0;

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

pub struct AudioMixer {
    archive: Arc<AudioArchive>,
    config: AudioConfig,
    sample_rate: u32,

    music_chip: Opl3Chip,
    current_song: Option<usize>,
    music_cmd_idx: usize,
    music_tick_wait: u32,
    music_sample_acc: f64,

    sfx_chip: Opl3Chip,
    active_sfx: Option<usize>,
    active_sfx_priority: u16,
    sfx_tick_idx: usize,
    sfx_sample_acc: f64,
    sfx_al_block: u8,

    pc_phase: f64,
    pc_lp: f32,
}

impl AudioMixer {
    pub fn new(archive: Arc<AudioArchive>) -> Self {
        let mut music_chip = Opl3Chip::new(SAMPLE_RATE);
        music_chip.write_register(0x01, 0x20);
        let mut sfx_chip = Opl3Chip::new(SAMPLE_RATE);
        sfx_chip.write_register(0x01, 0x20);

        Self {
            archive,
            config: AudioConfig::default(),
            sample_rate: SAMPLE_RATE,
            music_chip,
            current_song: None,
            music_cmd_idx: 0,
            music_tick_wait: 0,
            music_sample_acc: 0.0,
            sfx_chip,
            active_sfx: None,
            active_sfx_priority: 0,
            sfx_tick_idx: 0,
            sfx_sample_acc: 0.0,
            sfx_al_block: 0,
            pc_phase: 0.0,
            pc_lp: 0.0,
        }
    }

    pub fn config(&self) -> AudioConfig {
        self.config
    }

    pub fn set_config(&mut self, cfg: AudioConfig) {
        let prev_sfx_mode = self.config.sfx_mode;
        self.config = AudioConfig {
            master_volume: cfg.master_volume.clamp(0.0, 1.0),
            music_volume: cfg.music_volume.clamp(0.0, 1.0),
            sfx_volume: cfg.sfx_volume.clamp(0.0, 1.0),
            muted: cfg.muted,
            sfx_mode: cfg.sfx_mode,
            music_enabled: cfg.music_enabled,
        };
        if prev_sfx_mode != self.config.sfx_mode && self.config.sfx_mode != SfxMode::AdLib {
            self.sfx_chip.write_register(0xb0, 0);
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

    /// Changes the output rate `render_stereo` produces. Both OPL chips are
    /// re-initialised at the new rate, the current song restarts from the top and
    /// any playing sound effect is cut. Rates outside
    /// `MIN_SAMPLE_RATE..=MAX_SAMPLE_RATE` are ignored. Returns `true` if the rate changed.
    pub fn set_sample_rate(&mut self, rate: u32) -> bool {
        if !(MIN_SAMPLE_RATE..=MAX_SAMPLE_RATE).contains(&rate) || rate == self.sample_rate {
            return false;
        }
        self.sample_rate = rate;

        // Fresh chips rather than reset(): nuked-opl3 documents reset() with a
        // different rate as untested.
        self.sfx_chip = Opl3Chip::new(rate);
        self.sfx_chip.write_register(0x01, 0x20);
        self.active_sfx = None;
        self.active_sfx_priority = 0;
        self.sfx_tick_idx = 0;
        self.sfx_sample_acc = 0.0;
        self.pc_phase = 0.0;
        self.pc_lp = 0.0;

        self.music_chip = Opl3Chip::new(rate);
        self.music_chip.write_register(0x01, 0x20);
        let song = self.current_song;
        self.restart_song(song);
        true
    }

    pub fn start_song(&mut self, song_index: Option<usize>) {
        if self.current_song == song_index {
            return;
        }
        self.current_song = song_index.filter(|&idx| idx < self.archive.music_tracks.len());
        self.music_cmd_idx = 0;
        self.music_tick_wait = 0;
        self.music_sample_acc = 0.0;
        self.music_chip.reset(self.sample_rate);
        self.music_chip.write_register(0x01, 0x20);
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
        if self.config.sfx_mode == SfxMode::Off || self.config.muted {
            return;
        }
        let Some(adlib) = self.archive.adlib_sounds.get(sfx_idx) else {
            return;
        };
        let prio = adlib.priority;
        if self.active_sfx.is_some() && prio < self.active_sfx_priority {
            return;
        }

        self.active_sfx = Some(sfx_idx);
        self.active_sfx_priority = prio;
        self.sfx_tick_idx = 0;
        self.sfx_sample_acc = 0.0;
        self.pc_phase = 0.0;

        // Program AdLib channel 0 instrument (mod=0x00, car=0x03)
        let inst = adlib.inst;
        self.sfx_chip.write_register(0x01, 0x20);
        self.sfx_chip.write_register(0xb0, 0);
        self.sfx_chip.write_register(0x20, inst.m_char);
        self.sfx_chip.write_register(0x40, inst.m_scale);
        self.sfx_chip.write_register(0x60, inst.m_attack);
        self.sfx_chip.write_register(0x80, inst.m_sus);
        self.sfx_chip.write_register(0xe0, inst.m_wave);

        self.sfx_chip.write_register(0x23, inst.c_char);
        self.sfx_chip.write_register(0x43, inst.c_scale);
        self.sfx_chip.write_register(0x63, inst.c_attack);
        self.sfx_chip.write_register(0x83, inst.c_sus);
        self.sfx_chip.write_register(0xe3, inst.c_wave);
        self.sfx_chip.write_register(0xc0, 0);

        self.sfx_al_block = ((adlib.block & 7) << 2) | 0x20;
        self.step_sfx_tick();
    }

    /// Fills interleaved stereo `f32` PCM (`[L, R, L, R, ...]`). Zero allocations.
    pub fn render_stereo(&mut self, out: &mut [f32]) {
        let frames = out.len() / 2;
        if frames == 0 {
            return;
        }
        if self.config.muted || self.config.master_volume <= 0.0001 {
            out.fill(0.0);
            return;
        }

        let music_samples_per_tick = (self.sample_rate as f64) / IMF_TICK_HZ;
        let sfx_samples_per_tick = (self.sample_rate as f64) / SFX_TICK_HZ;
        let master = self.config.master_volume;
        let music_gain = if self.config.music_enabled && self.current_song.is_some() {
            (master * self.config.music_volume) * (2.6 / 32768.0)
        } else {
            0.0
        };
        let adlib_gain = if self.config.sfx_mode == SfxMode::AdLib {
            (master * self.config.sfx_volume) * (3.6 / 32768.0)
        } else {
            0.0
        };
        let pc_gain = if self.config.sfx_mode == SfxMode::PcSpeaker {
            master * self.config.sfx_volume * 0.24
        } else {
            0.0
        };

        let mut m_pair = [0i16; 2];
        let mut s_pair = [0i16; 2];

        for frame_idx in 0..frames {
            // Advance IMF 560 Hz music clock
            if music_gain > 0.0 {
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

            if music_gain > 0.0 {
                let _ = self.music_chip.generate_resampled(&mut m_pair);
                l += (m_pair[0] as f32) * music_gain;
                r += (m_pair[1] as f32) * music_gain;
            }

            if adlib_gain > 0.0 {
                let _ = self.sfx_chip.generate_resampled(&mut s_pair);
                l += (s_pair[0] as f32) * adlib_gain;
                r += (s_pair[1] as f32) * adlib_gain;
            } else if pc_gain > 0.0 {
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
        if self.music_tick_wait > 0 {
            self.music_tick_wait -= 1;
            if self.music_tick_wait > 0 {
                return;
            }
        }

        let mut guard = 0usize;
        while guard < track.commands.len() {
            guard += 1;
            if self.music_cmd_idx >= track.commands.len() {
                self.music_cmd_idx = 0;
                self.music_chip.reset(self.sample_rate);
                self.music_chip.write_register(0x01, 0x20);
            }
            let cmd = track.commands[self.music_cmd_idx];
            self.music_cmd_idx += 1;
            self.music_chip.write_register(cmd.reg as u16, cmd.val);
            if cmd.delay > 0 {
                self.music_tick_wait = cmd.delay as u32;
                break;
            }
        }
    }

    fn step_sfx_tick(&mut self) {
        let Some(sfx_idx) = self.active_sfx else {
            return;
        };
        let len = match self.config.sfx_mode {
            SfxMode::AdLib => self.archive.adlib_sounds[sfx_idx].data.len(),
            SfxMode::PcSpeaker => self.archive.pc_sounds[sfx_idx].data.len(),
            SfxMode::Off => 0,
        };
        if self.sfx_tick_idx >= len {
            self.active_sfx = None;
            self.active_sfx_priority = 0;
            self.sfx_chip.write_register(0xb0, 0);
            return;
        }

        if self.config.sfx_mode == SfxMode::AdLib {
            let s = self.archive.adlib_sounds[sfx_idx].data[self.sfx_tick_idx];
            if s == 0 {
                self.sfx_chip.write_register(0xb0, 0);
            } else {
                self.sfx_chip.write_register(0xa0, s);
                self.sfx_chip.write_register(0xb0, self.sfx_al_block);
            }
        }
    }

    fn sample_pc_speaker(&mut self) -> f32 {
        let raw = if let Some(sfx_idx) = self.active_sfx {
            let pc = &self.archive.pc_sounds[sfx_idx];
            if let Some(&val) = pc.data.get(self.sfx_tick_idx) {
                if val > 0 {
                    let freq = (PIT_DIVISOR_CLOCK / ((val as f64) * 60.0)).clamp(35.0, 12_000.0);
                    self.pc_phase = (self.pc_phase + freq / (self.sample_rate as f64)) % 1.0;
                    if self.pc_phase < 0.5 {
                        1.0f32
                    } else {
                        -1.0f32
                    }
                } else {
                    0.0
                }
            } else {
                0.0
            }
        } else {
            0.0
        };
        // Gentle single-pole smoothing to tame harsh aliasing
        self.pc_lp += (raw - self.pc_lp) * 0.42;
        self.pc_lp
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ck4_formats::Keen4Assets;
    use std::path::Path;

    fn load_archive() -> Arc<AudioArchive> {
        let game_dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../game");
        let exe = std::fs::read(game_dir.join("KEEN4.EXE")).unwrap();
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
}
