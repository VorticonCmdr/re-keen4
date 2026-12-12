import type { FontAsset } from '../formats/egagraph';
import type { PalettePreset } from '../formats/palette';

export function imageDataToCanvas(imageData: ImageData): HTMLCanvasElement {
  const c = document.createElement('canvas');
  c.width = imageData.width;
  c.height = imageData.height;
  const ctx = c.getContext('2d');
  ctx?.putImageData(imageData, 0, 0);
  return c;
}

export function imageDataToDataUrl(imageData: ImageData): string {
  return imageDataToCanvas(imageData).toDataURL('image/png');
}

export function measureKeenTextWidth(font: FontAsset, text: string): number {
  let maxW = 0;
  let curW = 0;
  for (let i = 0; i < text.length; i++) {
    const ch = text.charCodeAt(i);
    if (ch === 10) {
      if (curW > maxW) maxW = curW;
      curW = 0;
    } else if (ch >= 0 && ch < 256) {
      curW += font.widths[ch] || 4;
    }
  }
  return Math.max(maxW, curW);
}

export function drawKeenTextOnImageData(
  target: ImageData,
  font: FontAsset,
  text: string,
  startX: number,
  startY: number,
  fgRgba: [number, number, number, number],
  shadowRgba?: [number, number, number, number] | null,
): void {
  const { width, height, data } = target;
  const fh = font.height;
  let x = startX;
  let y = startY;

  const plotPixel = (px: number, py: number, rgba: [number, number, number, number]) => {
    if (px < 0 || py < 0 || px >= width || py >= height) return;
    const p = (py * width + px) * 4;
    data[p] = rgba[0];
    data[p + 1] = rgba[1];
    data[p + 2] = rgba[2];
    data[p + 3] = rgba[3];
  };

  for (let i = 0; i < text.length; i++) {
    const code = text.charCodeAt(i) & 0xff;
    if (code === 10) {
      x = startX;
      y += fh;
      continue;
    }
    const gw = font.widths[code];
    const loc = font.locations[code];
    if (gw === 0) {
      x += 4;
      continue;
    }
    const rowBytes = Math.ceil(gw / 8);
    // Font glyphs are stored row-major: row y uses `rowBytes` consecutive bytes (MSB first)
    for (let ry = 0; ry < fh; ry++) {
      for (let s = 0; s < rowBytes; s++) {
        const byteVal = font.rawData[loc + ry * rowBytes + s] ?? 0;
        const maxBit = Math.min(8, gw - s * 8);
        for (let bit = 0; bit < maxBit; bit++) {
          if ((byteVal & (0x80 >> bit)) !== 0) {
            const px = x + s * 8 + bit;
            const py = y + ry;
            if (shadowRgba) {
              plotPixel(px + 1, py + 1, shadowRgba);
            }
          }
        }
      }
    }
    for (let ry = 0; ry < fh; ry++) {
      for (let s = 0; s < rowBytes; s++) {
        const byteVal = font.rawData[loc + ry * rowBytes + s] ?? 0;
        const maxBit = Math.min(8, gw - s * 8);
        for (let bit = 0; bit < maxBit; bit++) {
          if ((byteVal & (0x80 >> bit)) !== 0) {
            plotPixel(x + s * 8 + bit, y + ry, fgRgba);
          }
        }
      }
    }

    x += gw;
  }
}

export function renderKeenTextCanvasImage(
  font: FontAsset,
  text: string,
  palette: PalettePreset,
  fgColorIdx: number,
  bgColorIdx: number | null,
  dropShadow: boolean,
): ImageData {
  const lines = text.split('\n');
  const maxW = Math.max(32, ...lines.map((l) => measureKeenTextWidth(font, l))) + 16;
  const totalH = Math.max(font.height + 16, lines.length * (font.height + 2) + 16);
  const img = new ImageData(maxW, totalH);
  const pal = palette.rgba;

  if (bgColorIdx !== null) {
    const r = pal[bgColorIdx * 4];
    const g = pal[bgColorIdx * 4 + 1];
    const b = pal[bgColorIdx * 4 + 2];
    for (let i = 0; i < img.data.length; i += 4) {
      img.data[i] = r;
      img.data[i + 1] = g;
      img.data[i + 2] = b;
      img.data[i + 3] = 255;
    }
  }

  const fg: [number, number, number, number] = [
    pal[fgColorIdx * 4],
    pal[fgColorIdx * 4 + 1],
    pal[fgColorIdx * 4 + 2],
    255,
  ];
  const shadow: [number, number, number, number] | null = dropShadow ? [0, 0, 0, 220] : null;

  let curY = 8;
  for (const line of lines) {
    drawKeenTextOnImageData(img, font, line, 8, curY, fg, shadow);
    curY += font.height + 2;
  }
  return img;
}
