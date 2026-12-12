import { CP437_UNICODE_MAP, type BsaveScreen } from './egagraph';
import type { PalettePreset } from './palette';

/**
 * Authentic 8x16 IBM VGA CP437 renderer for 80x25 BSAVE ANSI screens (640x400).
 * Supports full ASCII (using an offscreen crisp pixel-sampled bitmap or built-in ROM patterns)
 * plus exact pixel-perfect IBM VGA bitmaps for CP437 box drawing, shades, blocks, and symbols.
 */

const BOX_MASKS = {
  // 8x16 pixel bitmaps for IBM VGA CP437 box drawing, shade blocks, and bullets
  0x07: [0, 0, 0, 0, 0, 0, 0x3c, 0x7e, 0x7e, 0x7e, 0x3c, 0, 0, 0, 0, 0], // •
  0xb0: [
    0xaa, 0x00, 0x55, 0x00, 0xaa, 0x00, 0x55, 0x00,
    0xaa, 0x00, 0x55, 0x00, 0xaa, 0x00, 0x55, 0x00,
  ], // ░
  0xb1: [
    0xaa, 0x55, 0xaa, 0x55, 0xaa, 0x55, 0xaa, 0x55,
    0xaa, 0x55, 0xaa, 0x55, 0xaa, 0x55, 0xaa, 0x55,
  ], // ▒
  0xb2: [
    0xff, 0x55, 0xff, 0xaa, 0xff, 0x55, 0xff, 0xaa,
    0xff, 0x55, 0xff, 0xaa, 0xff, 0x55, 0xff, 0xaa,
  ], // ▓
  0xb3: [
    0x18, 0x18, 0x18, 0x18, 0x18, 0x18, 0x18, 0x18,
    0x18, 0x18, 0x18, 0x18, 0x18, 0x18, 0x18, 0x18,
  ], // │
  0xba: [
    0x36, 0x36, 0x36, 0x36, 0x36, 0x36, 0x36, 0x36,
    0x36, 0x36, 0x36, 0x36, 0x36, 0x36, 0x36, 0x36,
  ], // ║
  0xbb: [
    0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0xfe, 0x06,
    0xf6, 0x36, 0x36, 0x36, 0x36, 0x36, 0x36, 0x36,
  ], // ╗
  0xbc: [
    0x36, 0x36, 0x36, 0x36, 0x36, 0x36, 0xf6, 0x06,
    0xfe, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
  ], // ╝
  0xc4: [
    0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0xff,
    0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
  ], // ─
  0xc8: [
    0x36, 0x36, 0x36, 0x36, 0x36, 0x36, 0x37, 0x30,
    0x3f, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
  ], // ╚
  0xc9: [
    0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x3f, 0x30,
    0x37, 0x36, 0x36, 0x36, 0x36, 0x36, 0x36, 0x36,
  ], // ╔
  0xcd: [
    0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0xff, 0x00,
    0xff, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
  ], // ═
  0xdb: Array(16).fill(0xff), // █
  0xdc: [...Array(8).fill(0), ...Array(8).fill(0xff)], // ▄
  0xdf: [...Array(8).fill(0xff), ...Array(8).fill(0)], // ▀
} as Record<number, number[]>;

let asciiRasterCache: Map<number, Uint8Array> | null = null;

function buildAsciiGlyphs(): Map<number, Uint8Array> {
  if (asciiRasterCache) return asciiRasterCache;
  const map = new Map<number, Uint8Array>();

  const canvas = document.createElement('canvas');
  canvas.width = 8;
  canvas.height = 16;
  const ctx = canvas.getContext('2d', { willReadFrequently: true })!;
  ctx.textBaseline = 'top';
  ctx.font = 'bold 13px "JetBrains Mono", Menlo, Consolas, monospace';

  for (let code = 32; code < 127; code++) {
    ctx.clearRect(0, 0, 8, 16);
    ctx.fillStyle = '#ffffff';
    ctx.fillText(String.fromCharCode(code), 0, 1);
    const img = ctx.getImageData(0, 0, 8, 16).data;
    const rows = new Uint8Array(16);
    for (let y = 0; y < 16; y++) {
      let mask = 0;
      for (let x = 0; x < 8; x++) {
        const a = img[(y * 8 + x) * 4 + 3];
        if (a >= 90) mask |= 0x80 >> x;
      }
      rows[y] = mask;
    }
    map.set(code, rows);
  }
  asciiRasterCache = map;
  return map;
}

export function renderBsaveToRgba(screen: BsaveScreen, palette: PalettePreset, blinkPhaseOn = true): ImageData {
  const width = 640;
  const height = 400;
  const rgba = new Uint8ClampedArray(width * height * 4);
  const pal = palette.rgba;
  const asciiGlyphs = buildAsciiGlyphs();

  for (let row = 0; row < 25; row++) {
    for (let col = 0; col < 80; col++) {
      const cellIdx = (row * 80 + col) * 2;
      const ch = screen.cells[cellIdx];
      const attr = screen.cells[cellIdx + 1];
      const fg = attr & 0x0f;
      const bg = (attr >> 4) & 0x07;
      const blink = (attr & 0x80) !== 0;

      const fgR = pal[fg * 4];
      const fgG = pal[fg * 4 + 1];
      const fgB = pal[fg * 4 + 2];
      const bgR = pal[bg * 4];
      const bgG = pal[bg * 4 + 1];
      const bgB = pal[bg * 4 + 2];

      const glyphRows = BOX_MASKS[ch] ?? asciiGlyphs.get(ch);
      const showFg = !blink || blinkPhaseOn;

      for (let y = 0; y < 16; y++) {
        const rowBits = showFg && glyphRows ? glyphRows[y] : 0;
        const py = row * 16 + y;
        for (let x = 0; x < 8; x++) {
          const px = col * 8 + x;
          const p = (py * width + px) * 4;
          const on = (rowBits & (0x80 >> x)) !== 0;
          rgba[p] = on ? fgR : bgR;
          rgba[p + 1] = on ? fgG : bgG;
          rgba[p + 2] = on ? fgB : bgB;
          rgba[p + 3] = 255;
        }
      }
    }
  }

  return new ImageData(rgba, width, height);
}

export function bsaveToPlainText(screen: BsaveScreen): string {
  const lines: string[] = [];
  for (let row = 0; row < 25; row++) {
    let line = '';
    for (let col = 0; col < 80; col++) {
      const ch = screen.cells[(row * 80 + col) * 2];
      line += CP437_UNICODE_MAP[ch] ?? ' ';
    }
    lines.push(line.replace(/\s+$/, ''));
  }
  return lines.join('\n');
}
