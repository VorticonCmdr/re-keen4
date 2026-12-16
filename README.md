# re-keen4

Clean-room binary-matching DOS C reconstruction, Rust/Bevy WebAssembly engine port, browser Asset Studio, and 4x HD graphics pack for *Commander Keen in Goodbye, Galaxy! Episode IV: Secret of the Oracle* (v1.4 EGA, id Software, 1991).

> **Note on Game Data:** This repository contains **no original copyrighted Keen 4 data files**. Bring your own retail v1.4 EGA files (`KEEN4.EXE`, `EGAGRAPH.CK4`, `GAMEMAPS.CK4`, and `AUDIO.CK4`) to run the game or inspect assets.

## Play Online (GitHub Pages)

- **Browser Player (`ORACLE PLAY // CK4`):** https://vorticoncmdr.github.io/re-keen4/game.html
- **Asset Studio (`ORACLE // CK4`):** https://vorticoncmdr.github.io/re-keen4/

Drag and drop your 4 retail v1.4 EGA files onto the overlay (or browse from disk). They stay in your browser and are cached locally in IndexedDB. Once launched, open the **Graphics** toolbar to switch between **EGA**, **HD**, or interactive **Split** comparison with the bundled **Shadowlands HD 4x** graphics pack (`hdpacks/shadowlands-hd-4x/`), or load your own pack folder / `.zip`.

## Highlights

- **Byte-Exact DOS Reconstruction (`src/`, `tools/`):** Reconstructed Borland C++ 3.1 + assembly sources and verification tooling matching the original v1.4 EGA `KEEN4.EXE` binary.
- **Rust / Bevy + Nuked-OPL3 Engine (`engine/`):**
  - `ck4-formats`: `KEEN4.EXE` metadata, Huffman/Carmack/RLEW decompression for `EGAGRAPH.CK4`, `GAMEMAPS.CK4`, and `AUDIO.CK4`.
  - `ck4-sim`: Complete deterministic simulation, EGA renderer, and multi-scale HD pack compositor (`ck4_sim::hd`).
  - `ck4-audio`: OPL3 music & AdLib/PC-speaker sound synthesis.
  - `ck4-bevy`: Bevy WebGL2/WASM and native desktop (`ck4_desktop`) host with widescreen 16:9, rewind, save states, cheats/debug overlays, and live GPU EGA/HD split comparison.
  - `ck4-hd`: `ck4-hdpack` CLI for template export, example-pack generation, validation (`--seams`), scene rendering, and map previews.
- **Web Player & Asset Studio (`web/`):** React + Vite + WASM frontend supporting both browser play (`game.html`) and tile/sprite/level/audio inspection (`index.html`).
- **Shadowlands HD 4x Pack (`hdpacks/shadowlands-hd-4x/`):** Vertical-slice 4x hand-inked comic-style replacement pack (`2286` assets covering HUD, fonts, title/control panel, portraits, Shadowlands World Map, Border Village tiles, and characters/enemies/items).

## Repository Layout

| Path | Contents |
| :--- | :--- |
| `src/` | Reconstructed C / assembly DOS sources |
| `tools/` | Verification, OMF diffing, LZEXE packing, and DOSBox build scripts |
| `engine/` | Rust workspace (`ck4-formats`, `ck4-sim`, `ck4-audio`, `ck4-hd`, `ck4-bevy`) |
| `web/` | Browser player (`game.html`) and Asset Studio (`index.html`) |
| `hdpacks/shadowlands-hd-4x/` | Bundled 4x HD graphics pack |
| `docs/` | Reverse-engineering notes, binary maps, and HD pack specification |

Place retail files under `game/` (gitignored) for local CLI/desktop/dev-server workflows.

## Local Development

### Web Player & Asset Studio

```bash
cd web
npm ci
npm run dev
```

During `npm run dev`, files from `game/` are served automatically at `/@keen4-assets/`, and HD packs under `hdpacks/` and `build/hdpacks/` are live-reloaded over `/@keen4-hdpack/`.

### Desktop Player (Rust / Bevy)

```bash
cargo run --release --manifest-path engine/Cargo.toml -p ck4-bevy --bin ck4_desktop -- game --hd hdpacks/shadowlands-hd-4x
```

### Validating & Rendering HD Packs

```bash
cd web
npm run hdpack -- validate ../hdpacks/shadowlands-hd-4x --game ../game --seams --top 20
npm run hdpack -- render --game ../game --pack ../hdpacks/shadowlands-hd-4x --scene level1 --mode split --out ../build/level1_split.png
```

## Documentation & License

- [Research Index](docs/README.md) — DOS reconstruction notes, binary map, and build workflow
- [HD Graphics Packs Guide](docs/hd-graphics-packs.md) — Pack layout, palette rules, `ck4-hdpack` commands, and player controls
- [MIT License](LICENSE)
