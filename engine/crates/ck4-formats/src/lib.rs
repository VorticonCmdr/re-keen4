pub mod audio;
pub(crate) mod canonical_states;
pub mod egagraph;
pub mod error;
pub mod exe_data;
pub mod exe_layout;
pub mod gamemaps;
pub mod huffman;
pub mod palette;
pub mod strings;
pub mod unlz91;

pub use audio::{AdLibInstrument, AdLibSoundAsset, AudioArchive, ImfCommand, ImfMusicAsset, PcSoundAsset};
pub use egagraph::{
    DemoChunk, EgaGraph, FontAsset, IndexedBitmap, PicMeta, SpriteAsset, SpriteMeta,
    TerminatorOutline, MASK_OR_FLAG, TRANSPARENT,
};
pub use error::FormatError;
pub use exe_data::{validate_keen4_v14_ega, ExeGameData, HighScoreEntry, RawState};
pub use exe_layout::{detect_exe_edition, find_game_exe, resolve_game_dir, ExeEdition, ExeLayout};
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
    pub exe: std::sync::Arc<ExeGameData>,
}

impl Keen4Assets {
    pub fn from_bytes(
        exe_or_bin: &[u8],
        egagraph: &[u8],
        gamemaps: &[u8],
        audio_bytes: &[u8],
    ) -> Result<Self, FormatError> {
        let bin = unpack_load_image(exe_or_bin)?;
        validate_keen4_v14_ega(&bin)?;

        let ega = std::sync::Arc::new(EgaGraph::parse(&bin, egagraph)?);
        let maps = GameMaps::parse(&bin, gamemaps)?;
        let audio = std::sync::Arc::new(AudioArchive::parse(&bin, audio_bytes)?);
        let strings = Keen4Strings::parse(&bin)?;
        let exe = std::sync::Arc::new(ExeGameData::parse(&bin)?);

        Ok(Self {
            ega,
            maps,
            audio,
            strings,
            exe,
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
        let base = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../game");
        let game_dir = resolve_game_dir(&base);
        let exe = std::fs::read(find_game_exe(&game_dir).expect("KEEN4 executable")).expect("read exe");
        let ega = std::fs::read(game_dir.join("EGAGRAPH.CK4")).expect("EGAGRAPH.CK4");
        let maps = std::fs::read(game_dir.join("GAMEMAPS.CK4")).expect("GAMEMAPS.CK4");
        let audio = std::fs::read(game_dir.join("AUDIO.CK4")).expect("AUDIO.CK4");

        let assets = Keen4Assets::from_bytes(&exe, &ega, &maps, &audio).expect("parse keen4 assets");
        assert_eq!(assets.ega.tile16.len(), 1296);
        assert_eq!(assets.ega.tile16m.len(), 2916);
        assert_eq!(assets.ega.sprites.len(), 397);
        assert_eq!(assets.ega.pics.len(), 115);
        assert_eq!(assets.maps.map_count(), 20);
        let m0 = assets.maps.get_map(0).unwrap();
        let m1 = assets.maps.get_map(1).unwrap();
        assert_eq!(m0.width, 61);
        assert_eq!(m0.height, 66);
        assert_eq!(m1.name, "Border Village");
        assert_eq!(assets.audio.pc_sounds.len(), 52);
        assert_eq!(assets.audio.adlib_sounds.len(), 52);
        assert_eq!(assets.audio.music_tracks.len(), 6);
        assert_eq!(assets.strings.levels.len(), 20);
        assert!(assets.ega.pic_by_chunk(109).is_some(), "Title pic 109 should decode");
        assert_eq!(assets.ega.tile8.len(), 108);
        assert_eq!(assets.ega.tile8m.len(), 36);
        assert!(assets.ega.tile8[0x2a].iter().any(|&c| c != 0), "Score digit 0 tile8 non-empty");
        assert!(assets.ega.tile8[0x36].iter().any(|&c| c != 0), "Window border tile8 non-empty");
        assert_eq!(assets.ega.demos.len(), 5);
        assert_eq!(
            assets.ega.demos.iter().map(|d| d.map_index).collect::<Vec<_>>(),
            vec![1, 9, 11, 15, 19]
        );
        for txt in assets.ega.help_texts.iter().chain(std::iter::once(&assets.ega.end_text)) {
            assert!(txt.starts_with(b"^P") || txt.starts_with(b"^p"));
            assert!(txt.windows(2).any(|w| w.eq_ignore_ascii_case(b"^E")));
        }
        assert_eq!(assets.ega.terminator_keen.as_ref().unwrap().row_spans.len(), 200);
        assert_eq!(assets.ega.terminator_commander.as_ref().unwrap().row_spans.len(), 200);
        assert!(assets.exe.states.len() >= 360, "Got {} states", assets.exe.states.len());
        assert_eq!(assets.exe.rndtable[0..4], [0, 8, 109, 220]);
        assert_eq!(assets.exe.default_high_scores[0].name, "Id Software");
        assert_eq!(assets.exe.default_high_scores[0].score, 10_000);
        assert!(assets.exe.janitor_pages[0].contains("janitor"));
        for st in assets.exe.states.values() {
            for addr in [st.think_addr, st.contact_addr, st.react_addr] {
                assert!(addr == 0 || (0x0a335..0x12fc1).contains(&addr));
            }
        }
    }

    fn load_game_files() -> (Vec<u8>, Vec<u8>, Vec<u8>, Vec<u8>) {
        let base = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../game");
        let game_dir = resolve_game_dir(&base);
        (
            std::fs::read(find_game_exe(&game_dir).unwrap()).unwrap(),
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
        let original: Vec<_> = (0..MAP_COUNT)
            .map(|i| {
                let m = assets.maps.get_map(i).unwrap();
                (m.width, m.height, m.name.clone(), m.fg_plane.clone())
            })
            .collect();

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
        assert_eq!(assets.maps.map_count(), MAP_COUNT);
        for (i, o) in original.iter().enumerate() {
            let m = assets.maps.get_map(i).unwrap();
            assert_eq!((m.width, m.height, &m.name, &m.fg_plane), (o.0, o.1, &o.2, &o.3));
        }
        // Original file still reloads (embedded offsets path).
        assets.reload_gamemaps(&maps).expect("reload original");
    }

    #[test]
    fn failed_reload_keeps_previous_maps() {
        let (exe, ega, maps, audio) = load_game_files();
        let mut assets = Keen4Assets::from_bytes(&exe, &ega, &maps, &audio).unwrap();
        let before = assets.maps.get_map(1).unwrap().fg_plane.clone();
        assert!(assets.reload_gamemaps(&[0u8; 1000]).is_err());
        assert!(assets.reload_gamemaps(&maps[..maps.len() / 2]).is_err());
        assert_eq!(assets.maps.map_count(), MAP_COUNT);
        assert_eq!(assets.maps.get_map(1).unwrap().fg_plane, before);
    }

    #[test]
    fn malformed_huffman_huge_alloc_and_cycle_return_err() {
        let dummy_nodes = [huffman::HuffNode { bit0: 0, bit1: 0 }; 255];
        assert!(
            huffman::huff_expand(&[0u8; 8], 0, usize::MAX, &dummy_nodes).is_err(),
            "Huge Huffman output length must return Err without aborting"
        );

        let mut cyclic_nodes = [huffman::HuffNode {
            bit0: 256 + 254,
            bit1: 256 + 254,
        }; 255];
        cyclic_nodes[254] = huffman::HuffNode {
            bit0: 256 + 254,
            bit1: 256 + 254,
        };
        assert!(
            huffman::huff_expand(&[0u8; 64], 0, 4, &cyclic_nodes).is_err(),
            "Cyclic Huffman dictionary must terminate with Err"
        );
    }

    #[test]
    fn malformed_short_adlib_and_huge_planar_bitmap_return_err() {
        assert!(
            egagraph::decode_planar(&[0u8; 16], 65535, 65535, false).is_err(),
            "Oversized planar dimensions must fail before allocation"
        );
        assert!(
            audio::parse_adlib_sound(0, &[0u8; 22]).is_err(),
            "Short (< 23 byte) AdLib chunk must return Err without slice panic"
        );
    }

    #[test]
    fn retail_level_names_preserve_newlines() {
        let (exe, ega, maps, audio) = load_game_files();
        let assets = Keen4Assets::from_bytes(&exe, &ega, &maps, &audio).unwrap();
        let multiline_count = assets
            .strings
            .levels
            .iter()
            .filter(|l| l.name.contains('\n'))
            .count();
        assert!(
            multiline_count >= 2,
            "Expected at least two multiline retail level names, got {multiline_count}"
        );
        assert!(assets.strings.levels[13].name.contains('\n'));
        assert!(assets.strings.levels[18].name.contains('\n'));
    }

    #[test]
    fn gamemaps_relaxes_five_non_c_restrictions() {
        // Test:
        // 1. Offset 0 header allowed when not negative (`(off32 as i32) >= 0`).
        // 2. 38-byte maptype header (without trailing `!ID!` 4 bytes) allowed.
        // 3. `pl[2] == 0` unused plane allowed and zero-filled to width*height.
        // 4. Carmack odd `exp_bytes` floors via `exp_bytes / 2`.
        // 5. RLEW uses `width * height` words and ignores bogus RLEW `words[0]`.
        let rlew_tag: u16 = 0xABCD;
        let width: u16 = 2;
        let height: u16 = 2; // 4 words

        // Construct one Carmack stream whose RLEW header word claims 9999 bytes (ignored by C),
        // containing 4 literal words `[0x1111, 0x2222, 0x3333, 0x4444]` -> 5 words total = 10 bytes,
        // written as odd exp_bytes = 11 (`11 / 2 = 5` words in C).
        let rlew_words = [9999u16, 0x1111, 0x2222, 0x3333, 0x4444];
        let mut carmack_bytes = Vec::new();
        carmack_bytes.extend_from_slice(&11u16.to_le_bytes()); // odd exp_bytes => 11/2 = 5 words
        for w in rlew_words {
            carmack_bytes.extend_from_slice(&w.to_le_bytes());
        }

        // Put map headers for maps 0..20: give them a shared 38-byte header at offset 0,
        // and store the Carmack plane data after byte 38.
        let plane_off = 38usize;
        let mut raw_maps = vec![0u8; plane_off + carmack_bytes.len()];
        raw_maps[plane_off..].copy_from_slice(&carmack_bytes);

        // Header at offset 0 (38 bytes total: 3*u32 planestart, 3*u16 planelength, u16 w, u16 h, 16-byte name)
        let write_u32 = |buf: &mut [u8], o: usize, v: u32| buf[o..o + 4].copy_from_slice(&v.to_le_bytes());
        let write_u16 = |buf: &mut [u8], o: usize, v: u16| buf[o..o + 2].copy_from_slice(&v.to_le_bytes());
        write_u32(&mut raw_maps, 0, plane_off as u32);
        write_u32(&mut raw_maps, 4, plane_off as u32);
        write_u32(&mut raw_maps, 8, 0);
        write_u16(&mut raw_maps, 12, carmack_bytes.len() as u16);
        write_u16(&mut raw_maps, 14, carmack_bytes.len() as u16);
        write_u16(&mut raw_maps, 16, 0); // unused plane
        write_u16(&mut raw_maps, 18, width);
        write_u16(&mut raw_maps, 20, height);
        raw_maps[22..26].copy_from_slice(b"Test");

        let mut gmaps = GameMaps::new_empty(
            rlew_tag,
            vec![0u32; MAP_COUNT],
            TileInfo {
                bg_speed: vec![],
                bg_anim: vec![],
                north_wall: vec![],
                east_wall: vec![],
                south_wall: vec![],
                west_wall: vec![],
                fg_anim: vec![],
                fg_intile: vec![],
                fg_speed: vec![],
            },
        );
        gmaps.reload_maps(&raw_maps).expect("C-relaxed map load should succeed");
        let m0 = gmaps.get_map(0).unwrap();
        assert_eq!(m0.name, "Test");
        assert_eq!(m0.bg_plane, vec![0x1111, 0x2222, 0x3333, 0x4444]);
        assert_eq!(m0.fg_plane, vec![0x1111, 0x2222, 0x3333, 0x4444]);
        assert_eq!(m0.info_plane, vec![0, 0, 0, 0]);
    }

    #[test]
    fn egagraph_struct_tables_use_fixed_counts() {
        let (exe, mut ega, _maps, _audio) = load_game_files();
        let bin = unpack_load_image(&exe).unwrap();
        let ref_ega = EgaGraph::parse(&bin, &ega).unwrap();
        assert_eq!(ref_ega.pic_table.len(), egagraph::NUM_PICS);
        assert_eq!(ref_ega.picm_table.len(), egagraph::NUM_PICM);
        assert_eq!(ref_ega.sprite_table.len(), egagraph::NUM_SPRITES);

        // Corrupt the 4-byte explicit length prefixes of STRUCT_PIC/PICM/SPRITE chunks:
        // because C uses fixed table counts, Huffman still expands exact fixed byte counts.
        for chunk_id in [egagraph::STRUCT_PIC, egagraph::STRUCT_PICM, egagraph::STRUCT_SPRITE] {
            let off = error::read_u24_le(&bin, 0x21560 + chunk_id * 3).unwrap() as usize;
            ega[off..off + 4].copy_from_slice(&[0xff, 0xff, 0xff, 0x7f]);
        }
        let parsed = EgaGraph::parse(&bin, &ega).expect("fixed-count struct tables ignore bogus exp_len");
        assert_eq!(parsed.pic_table.len(), egagraph::NUM_PICS);
        assert_eq!(parsed.picm_table.len(), egagraph::NUM_PICM);
        assert_eq!(parsed.sprite_table.len(), egagraph::NUM_SPRITES);
        assert_eq!(parsed.pics.len(), ref_ega.pics.len());
    }

    #[test]
    fn exe_version_check_rejects_non_v14_ega_images_with_clear_error() {
        let (exe, ega, maps, audio) = load_game_files();
        let valid_bin = unpack_load_image(&exe).unwrap();

        // 1. Large bogus/foreign buffer matching minimum length must fail version signature check
        let zeros = vec![0u8; valid_bin.len()];
        let err_zeros = Keen4Assets::from_bytes(&zeros, &ega, &maps, &audio)
            .err()
            .expect("zeroed image must be rejected");
        assert!(
            err_zeros.0.contains("Commander Keen 4 EGA"),
            "unexpected error: {}",
            err_zeros.0
        );
        let err_exe_zeros = ExeGameData::parse(&zeros).unwrap_err();
        assert!(err_exe_zeros.0.contains("Commander Keen 4 EGA"));

        // 2. CGA or non-supported edition marker must be rejected before parsing offsets
        let mut wrong_edition = valid_bin.clone();
        let ega_str_off = exe_data::DGROUP_BASE + 0x0112;
        wrong_edition[ega_str_off..ega_str_off + 3].copy_from_slice(b"CGA");
        let err_cga = Keen4Assets::from_bytes(&wrong_edition, &ega, &maps, &audio)
            .err()
            .expect("CGA signature must be rejected");
        assert!(err_cga.0.contains("Commander Keen 4 EGA"));

        // 3. Shifted/corrupted rndtable must also be rejected clearly
        let mut wrong_rnd = valid_bin;
        wrong_rnd[exe_data::RNDTABLE_OFFSET] ^= 0xff;
        assert!(validate_keen4_v14_ega(&wrong_rnd).is_err());
    }

    #[test]
    fn truncated_huffman_and_planar_bitmap_return_err() {
        let dummy_nodes = [huffman::HuffNode { bit0: 0, bit1: 0 }; 255];
        assert!(
            huffman::huff_expand(&[0u8; 1], 0, 16, &dummy_nodes).is_err(),
            "Truncated Huffman stream must return Err instead of zero-padding"
        );
        assert!(
            egagraph::decode_planar(&[0u8; 10], 1, 8, false).is_err(),
            "Short planar bitmap must return Err"
        );
    }

    #[test]
    fn gamemaps_loads_lazily_with_absent_slots_or_corrupt_unused_map() {
        let (exe, _, maps, _) = load_game_files();
        let bin = unpack_load_image(&exe).unwrap();

        // 1. Corrupt map 15's plane data: loading & decoding maps 0..2 must succeed, failing only on get_map(15)
        let mut corrupt_maps = maps.clone();
        let off15 = GameMaps::parse(&bin, &maps).unwrap().header_offsets[15] as usize;
        let bg_off15 = u32::from_le_bytes(corrupt_maps[off15..off15 + 4].try_into().unwrap()) as usize;
        let bg_len15 = u16::from_le_bytes(corrupt_maps[off15 + 12..off15 + 14].try_into().unwrap()) as usize;
        // Overwrite expanded byte length to 4 bytes (2 words < width*height tiles) so RLEW fails to fill map 15
        if bg_len15 >= 4 {
            corrupt_maps[bg_off15..bg_off15 + 2].copy_from_slice(&4u16.to_le_bytes());
        }
        let gmaps_corrupt = GameMaps::parse(&bin, &corrupt_maps)
            .expect("GAMEMAPS parse must not decode untouched corrupt map 15");
        assert!(gmaps_corrupt.get_map(0).is_ok());
        assert!(gmaps_corrupt.get_map(1).is_ok());
        assert!(gmaps_corrupt.get_map(15).is_err());

        // 2. Binary with only 2 present map slots (slots 2..20 set to 0xFFFFFFFF) loads cleanly
        let mut two_slot_bin = bin.clone();
        for slot in 2..MAP_COUNT {
            let o = 0x24d12 + slot * 4;
            two_slot_bin[o..o + 4].copy_from_slice(&0xffff_ffffu32.to_le_bytes());
        }
        let gmaps_two = GameMaps::parse(&two_slot_bin, &maps)
            .expect("GAMEMAPS with absent slots 2..20 must load cleanly");
        assert!(gmaps_two.has_map(0));
        assert!(gmaps_two.has_map(1));
        assert!(!gmaps_two.has_map(2));
        assert!(gmaps_two.get_map(0).is_ok());
        assert!(gmaps_two.get_map(1).is_ok());
        assert!(gmaps_two.get_map(2).is_err());
    }

    #[test]
    fn font_widths_are_signed_i8_and_measure_saturates_without_overflow() {
        let mut widths = [0i8; 256];
        widths[b'A' as usize] = 10;
        widths[b'B' as usize] = -4;
        let font = FontAsset {
            height: 10,
            locations: [0u16; 256],
            widths,
            raw_data: Vec::new(),
        };
        assert_eq!(font.measure_str("AA"), (20, 10));
        assert_eq!(font.measure_str("AB"), (6, 10));
        assert_eq!(font.measure_bytes(b"BA"), (10, 10));

        // Huge line count * height must saturate rather than panic in debug
        let many_lines = vec![b'\n'; 7000];
        let (_w, h) = font.measure_bytes(&many_lines);
        assert_eq!(h, u16::MAX);
    }

    #[test]
    fn masked_pixels_with_color_bits_set_preserve_mask_or_flag() {
        // 8x1 masked bitmap: plane 0 = mask, planes 1..4 = B, G, R, I
        // px0: mask=1, B=0,G=0,R=0,I=0 -> TRANSPARENT
        // px1: mask=1, B=1,G=0,R=1,I=0 (c=5) -> MASK_OR_FLAG | 5
        // px2: mask=0, B=1,G=0,R=1,I=0 (c=5) -> 5
        let data = [
            0b1100_0000u8, // mask
            0b0110_0000u8, // B (bit 1 -> c|=1)
            0b0000_0000u8, // G
            0b0110_0000u8, // R (bit 2 -> c|=4)
            0b0000_0000u8, // I
        ];
        let bmp = egagraph::decode_planar(&data, 1, 1, true).unwrap();
        assert_eq!(bmp.pixels[0], TRANSPARENT);
        assert_eq!(bmp.pixels[1], MASK_OR_FLAG | 5);
        assert_eq!(bmp.pixels[2], 5);
    }

    #[test]
    fn loads_apogee_v10_game_files() {
        let game_dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../game/apogee");
        if !game_dir.is_dir() {
            return;
        }
        let exe = std::fs::read(game_dir.join("KEEN4E.EXE")).expect("KEEN4E.EXE");
        let ega = std::fs::read(game_dir.join("EGAGRAPH.CK4")).expect("EGAGRAPH.CK4");
        let maps = std::fs::read(game_dir.join("GAMEMAPS.CK4")).expect("GAMEMAPS.CK4");
        let audio = std::fs::read(game_dir.join("AUDIO.CK4")).expect("AUDIO.CK4");

        let assets = Keen4Assets::from_bytes(&exe, &ega, &maps, &audio).expect("parse apogee v1.0 assets");
        assert_eq!(assets.exe.edition, ExeEdition::ApogeeV10);
        assert_eq!(assets.ega.pics.len(), 115);
        assert!(assets.ega.pic_by_chunk(109).is_some(), "Title pic 109 should decode");
        assert!(assets.ega.pics[74..82].iter().all(|p| p.is_none()), "AP gap pics 74..82 should be None");
        assert_eq!(assets.ega.sprites.len(), 397);
        assert_eq!(assets.maps.map_count(), 20);
        assert_eq!(assets.audio.pc_sounds.len(), 52);
        assert_eq!(assets.audio.adlib_sounds.len(), 52);
        assert_eq!(assets.audio.music_tracks.len(), 6);
        assert_eq!(assets.ega.demos.len(), 5);
        assert_eq!(assets.exe.default_high_scores[0].name, "Id Software - '91");
        assert_eq!(assets.exe.states.len(), 369);
        for st in assets.exe.states.values() {
            for addr in [st.think_addr, st.contact_addr, st.react_addr] {
                assert!(addr == 0 || (0x0a335..0x12fc1).contains(&addr), "unmapped addr 0x{addr:05x}");
            }
            if st.next_state != 0 {
                assert!(assets.exe.states.contains_key(&st.next_state), "missing next_state 0x{:04x}", st.next_state);
            }
        }
    }

    #[test]
    fn loads_apogee_v14_game_files() {
        let game_dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../game/apogee-1.4");
        if !game_dir.is_dir() {
            return;
        }
        let exe = std::fs::read(game_dir.join("KEEN4E.EXE")).expect("KEEN4E.EXE");
        let ega = std::fs::read(game_dir.join("EGAGRAPH.CK4")).expect("EGAGRAPH.CK4");
        let maps = std::fs::read(game_dir.join("GAMEMAPS.CK4")).expect("GAMEMAPS.CK4");
        let audio = std::fs::read(game_dir.join("AUDIO.CK4")).expect("AUDIO.CK4");

        let assets = Keen4Assets::from_bytes(&exe, &ega, &maps, &audio).expect("parse apogee v1.4 assets");
        assert_eq!(assets.exe.edition, ExeEdition::ApogeeV14);
        assert_eq!(assets.ega.pics.len(), 115);
        assert!(assets.ega.pic_by_chunk(109).is_some(), "Title pic 109 should decode");
        assert_eq!(assets.ega.sprites.len(), 397);
        assert_eq!(assets.maps.map_count(), 20);
        assert_eq!(assets.audio.pc_sounds.len(), 52);
        assert_eq!(assets.audio.adlib_sounds.len(), 52);
        assert_eq!(assets.audio.music_tracks.len(), 6);
        assert_eq!(assets.ega.demos.len(), 5);
        assert_eq!(assets.exe.default_high_scores[0].name, "Id Software - '91");
        assert_eq!(assets.exe.states.len(), 370);
        for st in assets.exe.states.values() {
            for addr in [st.think_addr, st.contact_addr, st.react_addr] {
                assert!(addr == 0 || (0x0a335..0x12fc1).contains(&addr), "unmapped addr 0x{addr:05x}");
            }
            if st.next_state != 0 {
                assert!(assets.exe.states.contains_key(&st.next_state), "missing next_state 0x{:04x}", st.next_state);
            }
        }
    }

    #[test]
    fn generalized_discovery_handles_shifted_synthetic_image() {
        let (exe, _, _, _) = load_game_files();
        let orig = unpack_load_image(&exe).unwrap();
        let orig_data = ExeGameData::parse(&orig).unwrap();

        // Insert 0x200 zero bytes between code and rndtable (shifting all tables and DGROUP)
        let mut shifted = Vec::with_capacity(orig.len() + 0x200);
        shifted.extend_from_slice(&orig[..0x1e000]);
        shifted.extend(std::iter::repeat_n(0u8, 0x200));
        shifted.extend_from_slice(&orig[0x1e000..]);

        // Shift every non-zero state function segment by +0x10 (+0x100 linear address)
        let shifted_dg = exe_data::DGROUP_BASE + 0x200;
        for &off in orig_data.states.keys() {
            let base = shifted_dg + off as usize;
            for ptr_off in [16usize, 20, 24] {
                let fo = u16::from_le_bytes(shifted[base + ptr_off..base + ptr_off + 2].try_into().unwrap());
                let fs = u16::from_le_bytes(shifted[base + ptr_off + 2..base + ptr_off + 4].try_into().unwrap());
                if fo != 0 || fs != 0 {
                    shifted[base + ptr_off + 2..base + ptr_off + 4].copy_from_slice(&(fs + 0x10).to_le_bytes());
                }
            }
        }

        let layout = detect_exe_edition(&shifted).expect("shifted synthetic image should detect");
        assert_eq!(layout.edition, ExeEdition::OtherEga);
        let parsed = ExeGameData::parse(&shifted).expect("shifted synthetic image should parse");
        assert_eq!(parsed.states.len(), orig_data.states.len());
        assert_eq!(parsed.states, orig_data.states);
    }
}
