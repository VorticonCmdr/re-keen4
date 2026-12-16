Keen 4 HD graphics pack template, scale 4
=========================================
Paint over the images here; every file is optional. pack.json sets the name, author and
"scale": 4 (every image is exactly 4 times the original size).

Sheets (cells left to right, then top to bottom, numbered from 0):
  tile16.png   18 x 72 cells of 64x64 px   background tiles 0..1295
  tile16m.png  18 x 162 cells of 64x64 px  foreground tiles 0..2915 (alpha = transparency)
  tile8.png    16 x 7 cells of 32x32 px      tile8m.png  16 x 2 cells (alpha)
Single files: sprites/0130.png  pics/103.png  picm/0.png  fonts/0.png  fonts/1.png, and
  tile16/0123.png (also tile16m/, tile8/, tile8m/) to override one sheet cell.
  A name may continue after the number: sprites/0130_run1.png.
Numbers are class indices; index.csv lists every asset with its EGAGRAPH chunk, file or
sheet cell and pixel rectangle, original size, sprite origin and hitbox (EGA pixels) and
the animation chain of tiles. _guides/ has grid overlays (absent cells hatched).

Rules
- Keep sizes exact. Masked classes (tile16m, tile8m, sprites, picm, fonts) need alpha.
- A cell or file left untouched or erased (fully transparent) brings the original back.
- Fonts: 16x16 grid, cells 64 px wide x font height (40 and 28 px); glyphs left-aligned,
  alpha = coverage, white; the game tints them when drawing.
- Pictures 97 and 104..109 must keep their flat panel colour at the edges: the engine
  draws flat boxes in that colour next to them.
- Font 2 and pictures 98..102 (intro effects) cannot be replaced in this version.

Try it: put this folder under build/hdpacks/ and run npm run dev (web/) for live reload;
saving a PNG updates the running game. F2 flips EGA/HD, Shift+F2 toggles the split view.
Check a pack: npm run hdpack -- validate <this folder> --game ../game
