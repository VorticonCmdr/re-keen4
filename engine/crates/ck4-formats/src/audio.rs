use crate::error::{read_u16_le, read_u32_le, FormatError};
use crate::huffman::{huff_expand, parse_huff_dict};

#[derive(Debug, Clone)]
pub struct PcSoundAsset {
    pub index: usize,
    pub priority: u16,
    pub data: Vec<u8>,
}

#[derive(Debug, Clone, Copy)]
pub struct AdLibInstrument {
    pub m_char: u8,
    pub c_char: u8,
    pub m_scale: u8,
    pub c_scale: u8,
    pub m_attack: u8,
    pub c_attack: u8,
    pub m_sus: u8,
    pub c_sus: u8,
    pub m_wave: u8,
    pub c_wave: u8,
    pub n_conn: u8,
    pub voice: u8,
    pub mode: u8,
}

#[derive(Debug, Clone)]
pub struct AdLibSoundAsset {
    pub index: usize,
    pub priority: u16,
    pub inst: AdLibInstrument,
    pub block: u8,
    pub data: Vec<u8>,
}

#[derive(Debug, Clone, Copy)]
pub struct ImfCommand {
    pub reg: u8,
    pub val: u8,
    pub delay: u16,
}

#[derive(Debug, Clone)]
pub struct ImfMusicAsset {
    pub index: usize,
    pub commands: Vec<ImfCommand>,
    pub total_ticks: u32,
}

#[derive(Debug, Clone)]
pub struct AudioArchive {
    pub pc_sounds: Vec<PcSoundAsset>,
    pub adlib_sounds: Vec<AdLibSoundAsset>,
    pub music_tracks: Vec<ImfMusicAsset>,
}

impl AudioArchive {
    pub fn parse(bin: &[u8], raw_audio: &[u8]) -> Result<Self, FormatError> {
        let layout = crate::exe_layout::detect_exe_edition(bin)?;
        let aud_dict = parse_huff_dict(bin, layout.dgroup_base + layout.audiodict_dgroup)?;
        let mut offsets = [0u32; 163];
        for (i, slot) in offsets.iter_mut().enumerate() {
            *slot = read_u32_le(bin, layout.audiohed_offset + i * 4)?;
        }

        let decode_chunk = |chunk_id: usize| -> Result<Vec<u8>, FormatError> {
            let start = offsets[chunk_id] as usize;
            let exp_len = read_u32_le(raw_audio, start)? as usize;
            huff_expand(raw_audio, start + 4, exp_len, &aud_dict)
        };

        let mut pc_sounds = Vec::with_capacity(52);
        for i in 0..52 {
            let dec = decode_chunk(i)?;
            let len = read_u32_le(&dec, 0)? as usize;
            let priority = read_u16_le(&dec, 4)?;
            let end = 6usize.saturating_add(len).min(dec.len());
            pc_sounds.push(PcSoundAsset {
                index: i,
                priority,
                data: dec[6..end].to_vec(),
            });
        }

        let mut adlib_sounds = Vec::with_capacity(52);
        for i in 0..52 {
            let dec = decode_chunk(52 + i)?;
            let inst_and_hdr = parse_adlib_sound(i, &dec)?;
            adlib_sounds.push(inst_and_hdr);
        }

        let mut music_tracks = Vec::with_capacity(6);
        for i in 0..6 {
            let dec = decode_chunk(156 + i)?;
            let music_len = read_u16_le(&dec, 0)? as usize;
            let limit = 2usize.saturating_add(music_len).min(dec.len());
            let mut commands = Vec::with_capacity(limit.saturating_sub(2) / 4);
            let mut total_ticks = 0u32;
            let mut pos = 2;
            while pos + 3 < limit {
                let reg = dec[pos];
                let val = dec[pos + 1];
                let delay = read_u16_le(&dec, pos + 2)?;
                commands.push(ImfCommand { reg, val, delay });
                total_ticks += delay as u32;
                pos += 4;
            }
            music_tracks.push(ImfMusicAsset {
                index: i,
                commands,
                total_ticks,
            });
        }

        Ok(Self {
            pc_sounds,
            adlib_sounds,
            music_tracks,
        })
    }
}

pub(crate) fn parse_adlib_sound(index: usize, dec: &[u8]) -> Result<AdLibSoundAsset, FormatError> {
    if dec.len() < 23 {
        return Err(FormatError(format!(
            "AdLib sound {index} truncated ({} bytes < 23)",
            dec.len()
        )));
    }
    let len = read_u32_le(dec, 0)? as usize;
    let priority = read_u16_le(dec, 4)?;
    let inst = AdLibInstrument {
        m_char: dec[6],
        c_char: dec[7],
        m_scale: dec[8],
        c_scale: dec[9],
        m_attack: dec[10],
        c_attack: dec[11],
        m_sus: dec[12],
        c_sus: dec[13],
        m_wave: dec[14],
        c_wave: dec[15],
        n_conn: dec[16],
        voice: dec[17],
        mode: dec[18],
    };
    let block = dec[22];
    let end = 23usize.saturating_add(len).min(dec.len());
    Ok(AdLibSoundAsset {
        index,
        priority,
        inst,
        block,
        data: dec[23..end].to_vec(),
    })
}
