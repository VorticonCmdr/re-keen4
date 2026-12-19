use crate::error::{read_i16_le, FormatError};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LevelTextEntry {
    pub map_index: usize,
    pub name: String,
    pub entry_text: String,
    pub song_index: i16,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Keen4Strings {
    pub intro_story: String,
    pub levels: Vec<LevelTextEntry>,
    pub janitor_dialogue: Vec<String>,
    pub song_mapping: Vec<i16>,
}

pub const OFFICIAL_SONG_NAMES: [&str; 6] = [
    "Shadows Don't Scare Commander Keen",
    "Kick In The Pants",
    "Too Hot To Handle",
    "You've Got to Eat Your Vegetables!",
    "The Omegamatic / Border Village",
    "Fanfare / Mystery Theme",
];

fn read_c_string(bin: &[u8], offset: usize) -> String {
    let Some(slice) = bin.get(offset..) else {
        return String::new();
    };
    let end = slice.iter().position(|&b| b == 0).unwrap_or(slice.len());
    slice[..end].iter().map(|&b| b as char).collect()
}

fn scan_strings_in_range(bin: &[u8], start: usize, end: usize) -> Vec<String> {
    let mut result = Vec::new();
    let end = end.min(bin.len());
    let mut i = start;
    while i < end {
        if bin[i] != 0 {
            let s = read_c_string(bin, i);
            i += s.chars().count() + 1;
            if !s.trim().is_empty() {
                result.push(s);
            }
            while i < end && bin[i] == 0 {
                i += 1;
            }
        } else {
            i += 1;
        }
    }
    result
}

impl Keen4Strings {
    pub fn parse(bin: &[u8]) -> Result<Self, FormatError> {
        let layout = crate::exe_layout::detect_exe_edition(bin)?;
        let mut song_mapping = Vec::with_capacity(20);
        for i in 0..20 {
            song_mapping.push(read_i16_le(bin, layout.song_mapping_offset + i * 2)?);
        }
        let intro_story = read_c_string(bin, layout.intro_story_offset);
        let level_names = scan_strings_in_range(bin, layout.level_names_range.0, layout.level_names_range.1);
        let entry_texts = scan_strings_in_range(bin, layout.entry_texts_range.0, layout.entry_texts_range.1);
        let janitor_dialogue = scan_strings_in_range(bin, layout.janitor_range.0, layout.janitor_range.1);

        let mut levels = Vec::with_capacity(20);
        for i in 0..20 {
            let name = level_names
                .get(i)
                .cloned()
                .unwrap_or_else(|| {
                    if i == 19 {
                        "High Scores".to_string()
                    } else {
                        format!("Level {i}")
                    }
                });
            let entry_text = entry_texts.get(i).cloned().unwrap_or_else(|| {
                if i == 19 {
                    "High Scores Screen".to_string()
                } else {
                    String::new()
                }
            });
            levels.push(LevelTextEntry {
                map_index: i,
                name,
                entry_text,
                song_index: *song_mapping.get(i).unwrap_or(&-1),
            });
        }

        Ok(Self {
            intro_story,
            levels,
            janitor_dialogue,
            song_mapping,
        })
    }
}
