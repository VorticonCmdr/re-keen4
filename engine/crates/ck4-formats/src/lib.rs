pub mod audio;
pub mod egagraph;
pub mod error;
pub mod gamemaps;
pub mod huffman;
pub mod palette;
pub mod strings;
pub mod unlz91;

pub use audio::{AdLibInstrument, AdLibSoundAsset, AudioArchive, ImfCommand, ImfMusicAsset, PcSoundAsset};
pub use egagraph::{EgaGraph, FontAsset, IndexedBitmap, PicMeta, SpriteAsset, SpriteMeta, TRANSPARENT};
pub use error::FormatError;
pub use gamemaps::{DecodedMap, GameMaps, TileInfo, MAP_COUNT};
pub use palette::PalettePreset;
pub use strings::{Keen4Strings, LevelTextEntry, OFFICIAL_SONG_NAMES};
pub use unlz91::{unpack_load_image, unpack_lzexe91};

#[derive(Clone)]
pub struct Keen4Assets {
    pub ega: std::sync::Arc<EgaGraph>,
    pub maps: GameMaps,
    pub audio: std::sync::Arc<AudioArchive>,
    pub strings: Keen4Strings,
}

impl Keen4Assets {
    pub fn from_bytes(
        exe_or_bin: &[u8],
        egagraph: &[u8],
        gamemaps: &[u8],
        audio_bytes: &[u8],
    ) -> Result<Self, FormatError> {
        let bin = unpack_load_image(exe_or_bin)?;
        if bin.len() < 0x36200 {
            return Err(FormatError(format!(
                "Unexpected unpacked KEEN4 load image size: {} bytes",
                bin.len()
            )));
        }

        let ega = std::sync::Arc::new(EgaGraph::parse(&bin, egagraph)?);
        let maps = GameMaps::parse(&bin, gamemaps)?;
        let audio = std::sync::Arc::new(AudioArchive::parse(&bin, audio_bytes)?);
        let strings = Keen4Strings::parse(&bin)?;

        Ok(Self {
            ega,
            maps,
            audio,
            strings,
        })
    }

    pub fn reload_gamemaps(&mut self, gamemaps: &[u8]) -> Result<(), FormatError> {
        self.maps.reload_maps(gamemaps)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::Path;

    #[test]
    fn loads_real_keen4_game_files() {
        let game_dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../game");
        let exe = std::fs::read(game_dir.join("KEEN4.EXE")).expect("KEEN4.EXE");
        let ega = std::fs::read(game_dir.join("EGAGRAPH.CK4")).expect("EGAGRAPH.CK4");
        let maps = std::fs::read(game_dir.join("GAMEMAPS.CK4")).expect("GAMEMAPS.CK4");
        let audio = std::fs::read(game_dir.join("AUDIO.CK4")).expect("AUDIO.CK4");

        let assets = Keen4Assets::from_bytes(&exe, &ega, &maps, &audio).expect("parse keen4 assets");
        assert_eq!(assets.ega.tile16.len(), 1296);
        assert_eq!(assets.ega.tile16m.len(), 2916);
        assert_eq!(assets.ega.sprites.len(), 397);
        assert_eq!(assets.ega.pics.len(), 115);
        assert_eq!(assets.maps.maps.len(), 20);
        assert_eq!(assets.maps.maps[0].width, 61);
        assert_eq!(assets.maps.maps[0].height, 66);
        assert_eq!(assets.maps.maps[1].name, "Border Village");
        assert_eq!(assets.audio.pc_sounds.len(), 52);
        assert_eq!(assets.audio.adlib_sounds.len(), 52);
        assert_eq!(assets.audio.music_tracks.len(), 6);
        assert_eq!(assets.strings.levels.len(), 20);
        assert!(assets.ega.pic_by_chunk(103).is_some(), "Title pic 103 should decode");
    }

    fn load_game_files() -> (Vec<u8>, Vec<u8>, Vec<u8>, Vec<u8>) {
        let game_dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../game");
        (
            std::fs::read(game_dir.join("KEEN4.EXE")).unwrap(),
            std::fs::read(game_dir.join("EGAGRAPH.CK4")).unwrap(),
            std::fs::read(game_dir.join("GAMEMAPS.CK4")).unwrap(),
            std::fs::read(game_dir.join("AUDIO.CK4")).unwrap(),
        )
    }

    #[test]
    fn scanned_offsets_match_embedded_offsets_for_original_file() {
        let (exe, ega, maps, audio) = load_game_files();
        let assets = Keen4Assets::from_bytes(&exe, &ega, &maps, &audio).unwrap();
        let scanned = gamemaps::scan_map_header_offsets(&maps);
        assert_eq!(scanned.len(), MAP_COUNT);
        assert_eq!(&scanned[..], &assets.maps.header_offsets[..MAP_COUNT]);
    }

    #[test]
    fn reload_recovers_moved_map_headers() {
        let (exe, ega, maps, audio) = load_game_files();
        let mut assets = Keen4Assets::from_bytes(&exe, &ega, &maps, &audio).unwrap();
        let original: Vec<_> = assets.maps.maps.iter().map(|m| (m.width, m.height, m.name.clone(), m.fg_plane.clone())).collect();

        // Re-lay the file the way the web editor's serializer can: every plane and
        // header moves (here: by 37 bytes), so the EXE's offsets no longer point at headers.
        const SHIFT: usize = 37;
        let headers = gamemaps::scan_map_header_offsets(&maps);
        let first_plane = u32::from_le_bytes(maps[headers[0] as usize..headers[0] as usize + 4].try_into().unwrap()) as usize;
        let mut moved = maps[..first_plane].to_vec();
        moved.extend(std::iter::repeat(0u8).take(SHIFT));
        moved.extend_from_slice(&maps[first_plane..]);
        for &h in &headers {
            let h = h as usize + SHIFT;
            for p in 0..3 {
                let o = h + p * 4;
                let v = u32::from_le_bytes(moved[o..o + 4].try_into().unwrap()) + SHIFT as u32;
                moved[o..o + 4].copy_from_slice(&v.to_le_bytes());
            }
        }

        let emb = assets.maps.header_offsets[1] as usize;
        assert_ne!(&moved[emb + 38..emb + 42], b"!ID!", "embedded offsets must be stale for this test");

        assets.reload_gamemaps(&moved).expect("reload with moved headers");
        assert_eq!(assets.maps.maps.len(), MAP_COUNT);
        for (m, o) in assets.maps.maps.iter().zip(&original) {
            assert_eq!((m.width, m.height, &m.name, &m.fg_plane), (o.0, o.1, &o.2, &o.3));
        }
        // Original file still reloads (embedded offsets path).
        assets.reload_gamemaps(&maps).expect("reload original");
    }

    #[test]
    fn failed_reload_keeps_previous_maps() {
        let (exe, ega, maps, audio) = load_game_files();
        let mut assets = Keen4Assets::from_bytes(&exe, &ega, &maps, &audio).unwrap();
        let before = assets.maps.maps[1].fg_plane.clone();
        assert!(assets.reload_gamemaps(&[0u8; 1000]).is_err());
        assert!(assets.reload_gamemaps(&maps[..maps.len() / 2]).is_err());
        assert_eq!(assets.maps.maps.len(), MAP_COUNT);
        assert_eq!(assets.maps.maps[1].fg_plane, before);
    }
}
