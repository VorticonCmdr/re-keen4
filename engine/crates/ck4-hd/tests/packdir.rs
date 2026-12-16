//! Writes a real 2x pack to a temporary folder and checks the layout.

use std::path::Path;

use ck4_hd::example::{generate, GenerateOptions};
use ck4_hd::packdir::{decode_png, write_pack};
use ck4_hd::AssetClass;

#[test]
fn writes_the_pack_folder_layout() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../game");
    let assets = ck4_hd::load_game_dir(&dir).unwrap();
    let pack = generate(&assets, 2, &GenerateOptions::default()).unwrap();
    let out = std::env::temp_dir().join(format!("ck4-hd-packdir-test-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&out);
    write_pack(&out, &pack, "Test", "Tester").unwrap();

    let j: serde_json::Value = serde_json::from_slice(&std::fs::read(out.join("pack.json")).unwrap()).unwrap();
    assert_eq!(j["format"], 1);
    assert_eq!(j["scale"], 2);
    assert_eq!(j["palette"][15], "#fbf8f0");

    for (file, w, h) in [
        ("tile16.png", 18 * 32, 72 * 32),
        ("tile16m.png", 18 * 32, 162 * 32),
        ("tile8.png", 16 * 16, 7 * 16),
        ("tile8m.png", 16 * 16, 2 * 16),
    ] {
        let img = decode_png(&std::fs::read(out.join(file)).unwrap()).unwrap();
        assert_eq!((img.w, img.h), (w, h), "{file}");
    }
    // A sheet cell holds the generated tile; an absent fg tile is a fully transparent cell.
    let sheet = decode_png(&std::fs::read(out.join("tile16m.png")).unwrap()).unwrap();
    let id = 40u32;
    if let Some(tile) = pack.images.get(&(AssetClass::Tile16M, id as u16)) {
        for y in 0..32 {
            for x in 0..32 {
                let s = sheet.pixel((id % 18) * 32 + x, (id / 18) * 32 + y);
                let t = tile.pixel(x, y);
                assert_eq!(s[3], t[3]);
                if t[3] != 0 {
                    assert_eq!(s, t);
                }
            }
        }
    }
    let cell = sheet.pixel(0, 0); // fg tile 0 is empty
    assert_eq!(cell[3], 0);

    for (rel, class, idx) in [
        ("sprites/0130.png", AssetClass::Sprite, 130u16),
        ("pics/103.png", AssetClass::Pic, 103),
        ("picm/0.png", AssetClass::PicM, 0),
        ("fonts/1.png", AssetClass::Font, 1),
    ] {
        let img = decode_png(&std::fs::read(out.join(rel)).unwrap()).unwrap();
        let src = &pack.images[&(class, idx)];
        assert_eq!((img.w, img.h), (src.w, src.h), "{rel}");
    }
    assert!(!out.join("pics/100.png").exists(), "intro-only pictures are not written");
    let sprites = std::fs::read_dir(out.join("sprites")).unwrap().count();
    assert_eq!(sprites, 397);
    std::fs::remove_dir_all(&out).unwrap();
}
