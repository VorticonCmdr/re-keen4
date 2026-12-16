# HD graphics packs

The Rust/web engine can draw the game with replacement art: full colour, at 2 to 6 times
the original resolution. A pack is a folder of PNG files. Anything the pack does not
replace is drawn from the original EGA art, scaled up, so a pack can start with one
sprite and grow from there. In the player you can switch between EGA and HD at any
moment, even while paused, or look at both side by side with a draggable divider.

The game logic does not change. Positions, hitboxes, movement and text widths stay
exactly as in the original; a pack changes only what things look like.

## Quick start (two minutes)

You need the four game files in `game/` (see [game files](game-files.md)), Rust and
Node. All commands run from `web/`.

```sh
cd web
npm install                       # once
npm run hdpack -- example --game ../game --scale 4 --out ../build/hdpacks/example-4x
npm run dev
```

The first `npm run hdpack` compiles the pack tool, which takes a while; later runs
start at once. The example generator writes a complete 4x pack (517 files, 11 MB) made
by smoothing the original art. It is generated from your game files and never
committed (`build/` is ignored by git).

Then:

1. Open <http://localhost:5173/game.html> and click **Launch Keen 4**.
2. The game starts in EGA. The pack loads in the background, and art appears as it
   arrives. The first time a pack loads, the player shows it in **Split** view at 50 %:
   EGA on the left, HD on the right.
3. Press **F2** to switch between EGA and HD. Press **Shift+F2** to turn the split
   view on or off.
4. In split view, drag the grip on the divider. A double click on the grip puts it back
   in the middle.

## Make your own pack

### 1. Export a template

```sh
cd web
npm run hdpack -- template --game ../game --scale 4 --out ../build/hdpacks/my-pack
```

Pick the scale first, because every image in the pack must be exactly that many times
the original size. The template contains the original art, scaled up with hard pixel
edges, in the exact layout the pack format expects:

| File or folder | What it is |
|---|---|
| `pack.json` | Name, author and scale. Edit the name and author |
| `README.txt` | A short version of this page, with the pixel sizes for this scale |
| `index.csv` | Every asset: number, file, sheet cell, size, sprite origin, animation chain |
| `tile16.png`, `tile16m.png`, `tile8.png`, `tile8m.png` | Tile sheets |
| `sprites/`, `pics/`, `picm/`, `fonts/` | One PNG per sprite, picture, masked picture and font |
| `_guides/*_grid.png` | Transparent overlays with cell borders and cell numbers, one per sheet |

A template loaded as it is replaces nothing: an image that still equals the original
counts as "not replaced" (see [rules](#rules)). So you can paint in place and leave the
rest alone. Files you will never touch only cost load time; delete them if you like.

### 2. Run the player with live reload

```sh
npm run dev
```

Open <http://localhost:5173/game.html> and launch. The player loads the pack you used
last, or, if there is none, the most recently changed folder in `build/hdpacks/`. To pick
another one, use the pack chip in the toolbar (the arrow opens a list) or the **Packs**
list in the graphics panel. Without the dev server, open the pack folder or a zip of it
from the same places, or drop it on the game (see [loading a pack](#loading-a-pack)).

Now paint. Each time you save a PNG inside `build/hdpacks/my-pack/`, the running game
picks up that one file within a fraction of a second, in every open browser tab. The
**Live reload** line in the panel shows what changed and how many messages it caused.
Deleting a file brings back what was there before (the sheet cell or the EGA art).
Saving `pack.json` reloads the whole pack.

### 3. Find the asset you want to paint

- **Inspect**: open the graphics panel (click the pack chip), switch on **Inspect** and
  click the game picture. The panel lists every asset under the cursor, top one first:
  class and number, EGAGRAPH chunk, whether it is replaced, the file to paint (with a
  copy button), the sheet cell, and the point inside the asset you clicked. Keys still go
  to the game while Inspect is on, so you can walk to the next spot.
- **Highlight fallbacks** in the same panel tints in magenta everything that is still
  drawn from EGA art.
- **`index.csv`** in the template lists every asset (see [index.csv](#indexcsv)).
- **The Asset Studio** at <http://localhost:5173/> shows each sprite, picture, tile and
  font with its number (`#130`, `Pic #97`, `TILE16 #540`, `Font #0`). That number is the
  pack number. The chunk number shown next to it is a different number; do not use it
  as a file name.

### 4. Check the pack

```sh
npm run hdpack -- validate ../build/hdpacks/my-pack --game ../game
```

This prints every message, grouped by severity, and a coverage table, and exits with
status 1 if there is an error. For the example pack:

```text
pack "Example 4x" by "ck4-hdpack example generator", scale 4, 96.6 MB decoded
  class    replaced  total      %
  tile16       1125   1125 100.0%
  tile16m      1741   1747  99.7%
  tile8         103    104  99.0%
  tile8m         19     20  95.0%
  pics          110    110 100.0%
  picm            3      3 100.0%
  sprites       397    397 100.0%
  fonts           2      2 100.0%
  all          3500   3508  99.8%

0 errors, 0 warnings; loaded in 0.21s
```

The few cells counted as not replaced are ones where the generated art came out equal
to the original.

## Pack format

A pack is a folder, or a zip of one. For the dev server it is a folder directly inside
`build/hdpacks/`; the folder name is how the player knows the pack. Every file is
optional, `pack.json` included: the player finds `pack.json` at the top of the folder or
up to two folders down and treats that folder as the pack; without one, it takes the
folder that holds the sheets or asset folders and the engine infers the scale (the panel
says "no pack.json: scale inferred"). See [loading a pack](#loading-a-pack).

```text
my-pack/
  pack.json
  tile16.png  tile16m.png  tile8.png  tile8m.png     sheets
  tile16/0123.png  tile16m/0540.png  tile8/007.png  tile8m/03.png
                                                     single tiles, override a sheet cell
  sprites/0130.png                                   sprites 0..396
  pics/103.png                                       pictures 0..114
  picm/0.png                                         masked pictures 0..2
  fonts/0.png  fonts/1.png                           fonts
```

### pack.json

```json
{ "format": 1, "name": "My pack", "author": "Me", "scale": 4 }
```

| Key | Required | Meaning |
|---|---|---|
| `format` | should be there | Must be `1`. Missing: assumed 1, with a warning. Higher than 1: the pack is not loaded |
| `scale` | recommended | Whole number from 2 to 6. Missing or invalid: taken from the first image that has a valid multiple of its original size |
| `name` | no | Shown in the player. The template writes `"My HD pack"` |
| `author` | no | Shown in the player |
| `palette` | no | 16 colours as `"#rrggbb"`, in EGA colour order (see below) |
| `spriteMargin` | no | Whole number of original pixels from 0 to 16 (default 0): room around every sprite for outlines, glow or shadow, see [sprite margin](#sprite-margin). Another value is an error and sprites load with margin 0 |

Other keys produce a warning and are ignored.

**`palette`** changes the 16 colours the HD side uses where the engine has no picture to
draw: flat fills (window backgrounds, boxes), text, and EGA art your pack does not
replace. It does not change your PNGs. Without it, those use the standard EGA colours,
which can look out of place next to recoloured art. The example pack sets one. The EGA
side of the split always shows the original colours.

### Numbering

Every asset is named by its class and its number within the class, counted from 0. The
number is the asset's position in the game's graphics file, minus the first chunk of its
class:

| Class | Folder or sheet | Numbers | EGAGRAPH chunk |
|---|---|---|---|
| 16×16 background tiles | `tile16.png`, `tile16/` | 0..1295 | number + 523 |
| 16×16 foreground (masked) tiles | `tile16m.png`, `tile16m/` | 0..2915 | number + 1819 |
| 8×8 tiles | `tile8.png`, `tile8/` | 0..103 | all in chunk 521 |
| 8×8 masked tiles | `tile8m.png`, `tile8m/` | 0..19 | all in chunk 522 |
| Pictures | `pics/` | 0..114 (not 98..102) | number + 6 |
| Masked pictures | `picm/` | 0..2 | number + 121 |
| Sprites | `sprites/` | 0..396 | number + 124 |
| Fonts | `fonts/` | 0, 1 (not 2) | number + 3 |

Not every number is used: of the 1,296 background tiles 1,125 hold art, of the 2,916
foreground tiles 1,747. The template's grid guides hatch the unused cells and `index.csv`
flags them `absent`. They are not counted in coverage.

If you use a chunk number by mistake and it is out of range for the class, the message
tells you which file that chunk belongs to. If it happens to be in range, you silently
replace a different asset, so check with Inspect.

### File names

- A file name starts with the number. Leading zeros are optional: `sprites/130.png` and
  `sprites/0130.png` are the same asset. The template uses 4 digits for sprites and 16×16
  tiles, 3 for pictures and 8×8 tiles, 2 for masked 8×8 tiles, 1 for masked pictures and
  fonts.
- After the number, `_` or `-` and any text may follow: `sprites/0130_run1.png`.
- Folder names and sheet names are not case-sensitive. A few alternative spellings are
  accepted (`tiles16`, `sprite`, `pictures`, `font`, ...).
- Two files for the same asset (for example `sprites/0130.png` and
  `sprites/130_new.png`) are an error; only the one loaded first is used.

### Sheets

Cells run left to right, then top to bottom. Cell `n` is at column `n % columns`, row
`n / columns`.

| Sheet | Columns × rows | Cell (EGA px) | Numbers | Extra cells |
|---|---|---|---|---|
| `tile16.png` | 18 × 72 | 16×16 | 0..1295 | none |
| `tile16m.png` | 18 × 162 | 16×16 | 0..2915 | none |
| `tile8.png` | 16 × 7 | 8×8 | 0..103 | 104..111 are ignored |
| `tile8m.png` | 16 × 2 | 8×8 | 0..19 | 20..31 are ignored |

Example: foreground tile 540 is in `tile16m.png` at column 0, row 30, so at 4x its
cell starts at pixel (0, 1920) and is 64×64.

A single-tile file (`tile16m/0540.png`) overrides that cell of the sheet, whatever order
the files load in. Delete the single file and the sheet cell shows again. Use whichever
is easier in your paint program: a whole sheet, single files, or both.

### Sizes per scale

Every image is exactly `scale` times its original size. Sheets and fonts:

| File | 2x | 3x | 4x | 5x | 6x |
|---|---|---|---|---|---|
| 16×16 tile cell | 32×32 | 48×48 | 64×64 | 80×80 | 96×96 |
| 8×8 tile cell | 16×16 | 24×24 | 32×32 | 40×40 | 48×48 |
| `tile16.png` | 576×2304 | 864×3456 | 1152×4608 | 1440×5760 | 1728×6912 |
| `tile16m.png` | 576×5184 | 864×7776 | 1152×10368 | 1440×12960 | 1728×15552 |
| `tile8.png` | 256×112 | 384×168 | 512×224 | 640×280 | 768×336 |
| `tile8m.png` | 256×32 | 384×48 | 512×64 | 640×80 | 768×96 |
| `fonts/0.png` | 512×320 | 768×480 | 1024×640 | 1280×800 | 1536×960 |
| `fonts/1.png` | 512×224 | 768×336 | 1024×448 | 1280×560 | 1536×672 |

Sprites and pictures have their own sizes: the original box times the scale. A
full-screen picture is 320×200, so 1280×800 at 4x; sprite 130 is 16×15, so 64×60 at 4x.
`index.csv` lists the size of every asset, and a wrong size is reported with the size it
should have.

All scales from 2 to 6 work for hand-made packs. The example generator makes 2x, 3x, 4x
and 6x only.

### Sprite margin

With `"spriteMargin": M` (1 to 16 original pixels) in `pack.json`, a sprite file may be
either its plain size or padded by M original pixels on every side: `(w + 2M) × (h + 2M)`
times the scale. A padded sprite is drawn M pixels up and left of its original box, so
the original box stays exactly where it was, and the border is clipped only by the edge
of the screen. Paint outlines, glow or shadow into the border and keep it transparent
where nothing should show. Both sizes can be mixed in one pack. A padded sprite whose
centre still equals the original and whose border is fully transparent counts as not
replaced.

`npm run hdpack -- template ... --sprite-margin M` writes `"spriteMargin": M` and exports
every sprite padded with a transparent border. Changing `spriteMargin` while the game
runs makes the player load the whole pack again.

Hitboxes do not change: a glow in the margin is only paint.

### Fonts

A font file is a 16 × 16 grid of cells, one per character code (code = row × 16 +
column). Each cell is 16 original pixels wide and one font height tall: 10 px for font 0
and 7 px for font 1, times the scale. The glyph sits at the left of its cell.

- Only the alpha channel is used. It is the ink coverage: 255 is full ink, 0 is none,
  values between give smooth edges. The colour of the pixels is ignored; the game
  tints the text when it draws it. The template paints glyphs white.
- Each character keeps its original advance width. Ink to the right of that width
  (or beyond 16 px) is cut off, so a glyph cannot become wider.
- Line height and spacing are fixed, the same as in the original.

### index.csv

One row per asset that can be replaced:

| Column | Meaning |
|---|---|
| `class`, `index` | Class (`tile16`, `tile16m`, `tile8`, `tile8m`, `pics`, `picm`, `sprites`, `fonts`) and number |
| `chunk` | EGAGRAPH chunk |
| `file` | Single-file name (`tile16m/0540.png`, `sprites/0130.png`) |
| `sheet`, `col`, `row`, `x`, `y` | For tiles: the sheet, its cell, and the cell's top-left corner in pixels at this scale |
| `w`, `h` | Size of the image at this scale |
| `orig_w`, `orig_h` | Original size |
| `origin_x`, `origin_y`, `hit_left`, `hit_top`, `hit_right`, `hit_bottom` | Sprites: origin and hitbox, in original pixels |
| `anim_next`, `anim_delay` | Animated tiles: the next tile of the animation and its delay |
| `flags` | `masked` (needs alpha), `absent` (no art in the game data) |

## Rules

**What counts as "not replaced".** A cell or file is ignored, and the original art is
drawn, if it is fully transparent, or if it equals the original scaled up with hard pixel
edges to within 2 per colour channel. So an untouched template costs no memory, an
erased cell brings the original back, and the coverage numbers count only real changes.

**Masked classes need alpha.** Foreground tiles (`tile16m`, `tile8m`), sprites, masked
pictures and fonts must be saved as PNGs with transparency. Transparent pixels show what
is behind them, and partly transparent pixels blend. A file of a masked class without an
alpha channel is rejected.

**Opaque classes are drawn opaque.** Background tiles (`tile16`, `tile8`) and pictures
always cover what is behind them. If such an image has see-through pixels, they are drawn
over black, with a warning.

**Sizes are exact.** A wrong size is rejected. If every image so far is exactly k times
the original but `pack.json` says another scale, the message asks whether you meant
`"scale": k`.

**PNG variants are fine.** Indexed, grey, 16-bit and RGB files are all converted. An
interlaced sheet works but uses more memory while loading (warning). A transparent pixel
keeps whatever colour it has; the template fills transparent pixels with the nearest
colour in the row so that paint programs that ignore alpha do not pull black into edges.

**Ignored without a message:** files and folders whose name starts with `_` or `.`
(so `_guides/`, `_old/`, `_sketch.png` are safe places for work files), `__MACOSX/`, and
anything that is not `.png` or `pack.json` (`README.txt`, `index.csv`, `.psd`, `.kra`).
A `.png` in an unknown place, more than one folder deep, or with a name that does not
start with a number gives a warning and is ignored.

**Errors never stop the pack.** A file with an error falls back to the original art (or
to the last good version, see below), and everything else loads. Messages name the file,
say what is expected and how to fix it.

**Last good image.** During live reload, if you save a file that is broken (wrong size,
no alpha, half written), the image that was loaded before stays on screen until you save
a good one. An editor that is still writing the file gets one retry after 300 ms.
**Reload** in the panel, a new browser session, or saving `pack.json` starts from
scratch, so then a broken file shows the EGA art.

### Messages

The panel groups messages by code; `validate` prints them by severity. The codes:

| Code | Severity | Meaning |
|---|---|---|
| `wrong-size` | error | Image size differs from original × scale; the message gives the right size |
| `scale-multiple` | error | Every image is k times the original, but `pack.json` says another scale |
| `scale-unknown` | error | No scale in `pack.json`, and the first image is not 2..6 times its original |
| `no-alpha` | error | A masked class saved without transparency |
| `png-error` | error | The file cannot be read as a PNG |
| `duplicate` | error | Two files for the same asset or sheet; only the first is used |
| `out-of-range` | error | Number too large for the class; says which file a chunk number belongs to |
| `manifest-syntax`, `manifest-palette` | error | `pack.json` is not valid JSON (the pack loads without it), or the palette is malformed (ignored) |
| `manifest-newer` | error | `"format"` is newer than this version; the pack is not loaded |
| `manifest-format`, `manifest-scale` | error or warning | `format` or `scale` invalid, missing or written as text |
| `out-of-memory`, `read-error`, `fetch` | error | The file could not be decoded or read |
| `translucent` | warning | See-through pixels in an opaque class; drawn over black |
| `extra-cells` | warning | Painted cells after the last tile of a sheet |
| `interlaced` | warning | Interlaced sheet; save without interlacing to load with less memory |
| `sprite-margin` | error | `spriteMargin` is not a whole number from 0 to 16; sprites load with margin 0 |
| `unknown-file`, `manifest-key` | warning | A file or key the format does not know; ignored |
| `manifest-sprite-margin` | warning | `spriteMargin` changed after sprites were loaded at the old size; reload the pack |
| `missing-asset` | warning | That number has no art in the game data and is never drawn |
| `untouched` | info | How many cells of a sheet equal the original and are ignored |
| `scale-inferred` | info | No scale in `pack.json`; taken from the first image |
| `not-replaceable` | info | Font 2 or pictures 98..102 (see [limits](#limits)) |

At most 200 messages are listed, the last one being "and N more".

## Seamless tiles

The engine places HD tiles at the same positions as the EGA tiles, times the scale, and
composes the whole picture at full HD resolution before it is scaled for the screen. Two
tiles therefore meet exactly; the engine never blurs across a tile edge. If you see a
line between tiles, it is in the art. To avoid one:

- **Stay inside the cell.** Each cell is cut out of the sheet exactly at its borders.
  Paint that crosses a cell border ends up on the neighbouring tile, not as an
  overhang. Turn off anti-aliasing at cell borders when painting a sheet, or paint
  single-tile files.
- **Keep background tiles fully opaque up to the edge.** A semi-transparent edge pixel on
  a `tile16` or `tile8` is drawn over black and shows as a dark line.
- **Match your neighbours.** Most tiles are drawn next to the same few others. The edges
  have to agree with the tiles the levels put next to them, the same way the EGA art
  does. Animated tiles (`anim_next` in `index.csv`) should agree with each other where
  the original frames agree.
- **Masked tiles can have soft edges**, since they blend over the background, but the
  softness must stay inside the cell.
- **Flat panel colours.** Pictures 97 (the control panel frame) and 104..109 (dialog
  pictures) must keep their flat panel colour where they border on the rest of the
  window: the engine draws flat boxes in that colour right next to them. With a
  `palette` in `pack.json`, that colour is your palette entry, not the EGA one.

To check by eye, render a scene to a PNG (see [render](#render)) and look at it at
100 %.

## Tool commands

`npm run hdpack -- <command> ...` from `web/` runs
`cargo run --release -p ck4-hd --bin ck4-hdpack -- <command> ...`; paths are relative to
`web/`. From `engine/` you can run the cargo command directly with paths relative to
`engine/`. `npm run hdpack -- help` lists the commands.

### template

```sh
npm run hdpack -- template --game ../game --scale 4 --out ../build/hdpacks/my-pack
```

Writes a template at scale 2 to 6 (see [above](#1-export-a-template)). Existing files of
the same name are overwritten; other files in the folder are left alone.

### example

```sh
npm run hdpack -- example --game ../game --scale 4 --out ../build/hdpacks/example-4x
npm run hdpack -- example --game ../game --scale 6 --out ../build/hdpacks/example-6x \
    --name "Smooth 6x" --author "me"
```

Generates a smooth, full-colour pack from the original art. `--scale` is 2, 3, 4 or 6
(5 is refused). `--no-dedither` keeps the original dither patterns instead of turning
them into blended colours. `--name` and `--author` go into `pack.json`; it also writes
the generator's 16-colour `palette`.

### validate

```sh
npm run hdpack -- validate ../build/hdpacks/my-pack --game ../game
```

Loads the pack like the player does, prints messages and coverage, and exits with
status 1 on any error. Here `pack.json` may also sit one folder down (for example
`my-pack/my-pack/pack.json` from an unzipped archive).

Add `--seams` to get a ranked list of places where two neighbouring replaced tiles may
show a visible edge:

```sh
npm run hdpack -- validate ../build/hdpacks/my-pack --game ../game --seams --top 20
```

For every pair of tiles that sit next to each other in any level it measures the colour
step across the shared edge, compared with the step just inside each tile and with the
edge the original art already has there. Each line names both tiles, the file or sheet
cell to open, and one map position to look at (use `preview-map` with `--x0`/`--y0`).
It is a hint for hand-painted packs, never an error: it does not change the exit status.
On the generated example pack the highest value is about 50 on a scale of roughly 0 to 440.

### render

```sh
npm run hdpack -- render --game ../game --pack ../build/hdpacks/my-pack \
    --scene level1 --mode split --split 0.4 --out ../build/hd-shots/level1.png
```

Renders one frame of a scripted scene to a PNG, without the browser.

| Option | Meaning |
|---|---|
| `--scene <name>` | `title`, `worldmap`, `level1`, `levelintro`, `status`, `help`, `helpmenu`, `controlpanel`, `panel-dialog`, `dialog`, `highscores`, `gameover` |
| `--mode <ega\|hd\|split>` | What to draw |
| `--pack <dir>` or `--debug-pack <2..6>` | Your pack, or the built-in debug pack. Neither: an empty pack, so HD shows scaled-up EGA |
| `--scale <2..6>` | Scale for the debug or empty pack (default 4); ignored with `--pack` |
| `--split <0..1>` | Divider position for split mode (default 0.5) |
| `--wide` | Widescreen view (426×240 instead of 320×200) |
| `--fade <0..5>` | Palette fade level |
| `--highlight` | Tint fallback art in magenta |

### bench

```sh
npm run hdpack -- bench --game ../game --pack ../build/hdpacks/my-pack --frames 300
```

Times the EGA renderer alone and EGA plus HD together over a scene (default `level1`,
which scrolls). Options: `--scene`, `--wide`, `--frames` (default 300), `--debug-pack <2..6>`,
and `--scale` (default 4) for the empty pack when neither pack option is given.

### preview-map

```sh
npm run hdpack -- preview-map --game ../game --map 1 --pack ../build/hdpacks/my-pack \
    --out ../build/hd-shots/map1.png --x0 0 --y0 0 --w 40 --h 20 --grid
```

Stitches a region of a level into one PNG, for checking seams by eye. `--x0`, `--y0`,
`--w`, `--h` are in tiles; without them the whole map is drawn.

| Option | Meaning |
|---|---|
| `--pack <dir>` | Draw your pack's tiles at its scale. Tiles it does not replace are the scaled-up originals through the pack palette, as in the game |
| `--scale <2\|3\|4\|6>` | Without `--pack`: draw the example generator's tiles at this scale |
| `--grid` | Thin overlay on the tile grid |
| `--highlight-fallbacks` | Tint tiles still drawn from EGA art in magenta |
| `--no-dedither` | Generator mode only: keep the original dither patterns |

## The player

### Graphics modes

| Control | Action |
|---|---|
| **EGA \| HD \| Split** in the toolbar | Choose the mode. The slim toolbar has one button that cycles EGA, HD, Split |
| **F2** | EGA ↔ HD. From Split it goes to HD |
| **Shift+F2** | Enter Split, or leave it back to the mode you had before |
| Drag the grip | Move the divider. EGA is on the left, HD on the right |
| Double click the grip | Divider back to the middle |
| Arrow keys on the grip (reach it with Tab) | Move by one original pixel; with Shift by ten. Home and End go to the edges; Enter or Escape gives the keys back to the game |

Switching works while paused and on every screen; F2 never dismisses a title screen or a
dialog. F2 is reserved for this: a key binding you saved on F2 is replaced by the
default. With no pack loaded, HD and Split show EGA (the slim toolbar's mode button
shows a `*`). The
mode, divider position and last pack are remembered in the browser.

### The graphics panel

Click the pack chip in the toolbar to open or close it. It sits next to the game and
does not take the keyboard away from it.

| Section | Content |
|---|---|
| Packs | **Open folder…** and **Open .zip…** (see [loading a pack](#loading-a-pack)). Below them the folders the dev server finds in `build/hdpacks/`, with file count and last change; click one to load it. **Refresh** looks again. **Debug pack 4x** loads a built-in pack with recoloured, gridded tiles and sprites |
| Loaded pack | Name, author, scale, and where the pack came from ("folder, live reload on", "zip", "dev server"). **Reload** reads the pack again; **Unload** goes back to EGA and forgets a remembered folder or zip |
| Coverage | Replaced / total per class |
| Performance | Memory for the decoded art and the HD frame; render, copy and frame times |
| Live reload | The last file change and its result |
| Tools | **Highlight fallbacks** and **Inspect** (see [above](#3-find-the-asset-you-want-to-paint)) |
| Messages | Grouped by code; click a group to open it. **Copy all** copies them as text |

If a pack load crashes or hangs the page, the next launch does not load it
automatically; the panel says so, and you can still load it by hand.

### Loading a pack

The dev server is one way to load a pack. The others work in a production build and in
every browser:

| How | Where | Live reload |
|---|---|---|
| **Open folder…** (panel, or the arrow next to the pack chip) | Chrome and Edge open the system folder picker. Other browsers that can upload folders open a folder upload dialog instead; the button is hidden where neither exists | With the folder picker: yes. With a folder upload: no, the files are copied |
| **Open .zip…** | Every browser | No |
| Drag and drop a folder or a `.zip` onto the game while it runs | Every browser. In Chrome and Edge a dropped folder gets live reload like the folder picker | As above |

- A zip may contain the pack folder itself, as the macOS Finder's "Compress" makes it
  (`__MACOSX/` and `._` files are ignored). Stored and deflated entries are read;
  zip64 archives, encrypted entries and other compression methods are refused with a
  message. Limits: 6000 entries, 64 MB per file unpacked, 512 MB in all.
- Dropping single PNG files does nothing but say "drop the pack folder or a zip, not
  single images". Dropping anything on the page while the game runs never navigates away.
- **Live reload from a folder** works by polling: `pack.json` and the sheets are checked
  every second, the other files 32 per second in turn (only while the tab is visible,
  and once more at once when you come back to it); added and removed files are noticed
  within a second. A file counts as changed once its size and date stay the same for
  two checks in a row, so a file still being saved is not read half-way. In a large pack
  a change to a single sprite can therefore take several seconds to show; the dev server
  is faster.
- **The last pack you opened is remembered** in the browser (IndexedDB): a zip as it is,
  an uploaded folder as a copy, a picked folder as a reference to the folder. After a
  reload it loads again by itself. A referenced folder may need your permission again:
  clicking Launch asks for it, and a **Reconnect folder** chip in the toolbar does the
  same later. If the folder was moved or deleted, the panel offers to forget it.
  **Unload** forgets the remembered pack.
- If a remembered pack and dev-server packs both exist, the one you used last loads.

### Desktop build

The native build takes a pack folder too, without live reload or split dragging. From
`engine/`:

```sh
cargo run --release -p ck4-bevy --bin ck4-desktop -- ../game --hd ../build/hdpacks/my-pack
```

It starts in HD and prints the pack's messages to the terminal. F2 and Shift+F2 work as
in the browser. `--hd-debug <2..6>` loads the debug pack instead.

## Limits

- **Not replaceable:** font 2 (the story crawl font) and pictures 98..102, which only
  appear in the computed intro effects. The intro (the zooming logo and the story crawl)
  is drawn from EGA art and scaled up. When the intro dissolves into the title screen,
  the pixels it reveals come from your HD title picture (`pics/103.png`), so the title
  does not pop from EGA to HD at the end.
- **Sizes are fixed,** except for the optional [sprite margin](#sprite-margin): glyphs
  keep their widths, tiles their cells, and sprites their box plus at most 16 original
  pixels of margin on each side.
- **Live reload** needs the dev server or a folder opened with the folder picker
  (Chrome, Edge). Zips and uploaded folders load once; open them again after a change.
- **Memory:** the example 4x pack takes about 97 MB decoded; a full 6x pack takes about
  2.25 times as much and needs a desktop-class machine. The panel shows the figure.
- A 6x picture on a normal-density screen is shown smaller than it was drawn and may
  shimmer slightly while scrolling.
- During the short fade steps, HD art and fallback art in the same scene fade slightly
  differently.
- Your art goes through the same fades and palette presets as the original. Pixels in one
  of the 16 EGA colours fade exactly as the EGA ones; other colours are close.

## Rebuilding the engine for the browser

The player runs the engine as WebAssembly from `web/src/wasm-pkg/`, which is committed.
Only rebuild it after changing Rust code:

```sh
cd web
npm run wasm
```

This runs `web/scripts/build-wasm.sh`, which needs the `wasm32-unknown-unknown` Rust
target (`rustup target add wasm32-unknown-unknown`) and the `wasm-bindgen` command at
exactly the version in `engine/Cargo.lock` (0.2.130 at the time of writing). If it is
missing, the script prints the install command:

```sh
cargo install wasm-bindgen-cli --version 0.2.130 --locked
```

The script builds `ck4-bevy` for wasm in release mode, then writes `ck4_bevy.js`,
`ck4_bevy_bg.wasm` and their type files into `web/src/wasm-pkg/`. The `.wasm` file is
about 30 MB. Reload the page afterwards.
