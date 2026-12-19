import { detectExeLayout } from './exeLayout';
import { huffExpand, parseHuffDict, type HuffNode } from './huffman';
import type { PalettePreset } from './palette';

export interface PicMeta {
  widthBytes: number;
  width: number;
  height: number;
}

export interface SpriteMeta {
  widthBytes: number;
  width: number;
  height: number;
  orgx: number;
  orgy: number;
  xl: number;
  yl: number;
  xh: number;
  yh: number;
  shifts: number;
}

export interface FontAsset {
  index: number;
  chunkId: number;
  height: number;
  locations: Uint16Array;
  widths: Uint8Array;
  rawData: Uint8Array;
}

export interface TerminatorBitmap {
  chunkId: number;
  title: string;
  width: number;
  height: number;
  lineOffsets: Uint16Array;
  rawData: Uint8Array;
}

export interface BsaveScreen {
  chunkId: number;
  title: string;
  header: Uint8Array;
  cells: Uint8Array; // 4000 bytes: 80x25 (char, attr)
}

export interface HelpDocument {
  chunkId: number;
  title: string;
  rawText: string;
}

export interface DemoEvent {
  ticks: number;
  dx: number;
  dy: number;
  jump: boolean;
  pogo: boolean;
  fire: boolean;
  dbyte: number;
}

export interface DemoAsset {
  chunkId: number;
  index: number;
  mapNum: number;
  dataLen: number;
  totalTicks: number;
  events: DemoEvent[];
}

export type PlaneFilter = 'composite' | 'mask' | 'blue' | 'green' | 'red' | 'intensity';

export const EGA_CHUNK_LAYOUT = {
  STRUCT_PIC: 0,
  STRUCT_PICM: 1,
  STRUCT_SPRITE: 2,
  START_FONT: 3,
  NUM_FONTS: 3,
  START_PICS: 6,
  NUM_PICS: 115,
  START_PICM: 121,
  NUM_PICM: 3,
  START_SPRITES: 124,
  NUM_SPRITES: 397,
  CHUNK_TILE8: 521,
  NUM_TILE8: 104,
  CHUNK_TILE8M: 522,
  NUM_TILE8M: 20,
  START_TILE16: 523,
  NUM_TILE16: 1296,
  START_TILE16M: 1819,
  NUM_TILE16M: 2916,
  CHUNK_EXIT_ANSI: 4735,
  CHUNK_TERM_1: 4736,
  CHUNK_TERM_2: 4737,
  CHUNK_OOM_ANSI: 4738,
  START_HELP: 4739,
  NUM_HELP: 7,
  START_DEMOS: 4746,
  NUM_DEMOS: 5,
  TOTAL_CHUNKS: 4751,
} as const;

export const HELP_DOC_TITLES: Record<number, string> = {
  4739: 'Story & Creatures',
  4740: 'Ordering & Cast',
  4741: 'The Keys to Excitement (Controls)',
  4742: 'About Id Software',
  4743: 'Oracle Victory / Ending Sequence',
  4744: 'Whoops! (Missing Level / Shareware Notice)',
  4745: 'How to Order Commander Keen',
};

export const CP437_UNICODE_MAP = (() => {
  // Exact CP437 glyphs 0x00..0xFF for clean plain-text export / search
  const low =
    '\0☺☻♥♦♣♠•◘○◙♂♀♪♫☼►◄↕‼¶§▬↨↑↓→←∟↔▲▼' +
    ' !"#$%&\'()*+,-./0123456789:;<=>?@ABCDEFGHIJKLMNOPQRSTUVWXYZ[\\]^_`abcdefghijklmnopqrstuvwxyz{|}~⌂';
  const high =
    'ÇüéâäàåçêëèïîìÄÅÉæÆôöòûùÿÖÜ¢£¥₧ƒ' +
    'áíóúñÑªº¿⌐¬½¼¡«»░▒▓│┤╡╢╖╕╣║╗╝╜╛┐' +
    '└┴┬├─┼╞╟╚╔╩╦╠═╬╧╨╤╥╙╘╒╓╫╪┘┌█▄▌▐▀' +
    'αßΓπΣσµτΦΘΩδ∞φε∩≡±≥≤⌠⌡÷≈°∙·√ⁿ²■\u00a0';
  return low + high;
})();

export function decodeCp437(bytes: Uint8Array): string {
  let out = '';
  for (let i = 0; i < bytes.length; i++) {
    const b = bytes[i];
    if (b === 0x0d) continue;
    if (b === 0x0a) {
      out += '\n';
    } else {
      out += CP437_UNICODE_MAP[b] ?? '?';
    }
  }
  return out;
}

export class EgaGraph {
  readonly offsets: Uint32Array;
  readonly grDict: HuffNode[];
  readonly picTable: PicMeta[];
  readonly picmTable: PicMeta[];
  readonly spriteTable: SpriteMeta[];

  private readonly rawEga: Uint8Array;
  private readonly rawCache = new Map<number, Uint8Array | null>();
  private tile8Cache: Uint8Array | null = null;
  private tile8mCache: Uint8Array | null = null;

  constructor(bin: Uint8Array, rawEga: Uint8Array) {
    this.rawEga = rawEga;
    const layout = detectExeLayout(bin);
    this.grDict = parseHuffDict(bin, layout.dgroupBase + layout.egadictDgroup);

    // Normalize raw 3-byte chunk offsets to GT v1.4's canonical 4752-entry layout
    const rawCount = layout.egaRawChunks + 1;
    const rawOffsets = new Uint32Array(rawCount);
    for (let i = 0; i < rawCount; i++) {
      const base = layout.egaheadOffset + i * 3;
      rawOffsets[i] = bin[base] | (bin[base + 1] << 8) | (bin[base + 2] << 16);
    }
    if (layout.picGapAt) {
      const [gapPicIdx, gapLen] = layout.picGapAt;
      const chunkGap = EGA_CHUNK_LAYOUT.START_PICS + gapPicIdx;
      const norm = new Uint32Array(rawCount + gapLen);
      norm.set(rawOffsets.subarray(0, chunkGap), 0);
      norm.fill(0xffffff, chunkGap, chunkGap + gapLen);
      norm.set(rawOffsets.subarray(chunkGap), chunkGap + gapLen);
      this.offsets = norm;
    } else {
      this.offsets = rawOffsets;
    }

    // Parse chunk 0 (pictable), 1 (picmtable), 2 (spritetable)
    const picRaw = this.decodeExplicitChunk(0)!;
    const picView = new DataView(picRaw.buffer, picRaw.byteOffset, picRaw.byteLength);
    this.picTable = [];
    for (let i = 0; i < layout.egaRawPics; i++) {
      if (layout.picGapAt && i === layout.picGapAt[0]) {
        for (let k = 0; k < layout.picGapAt[1]; k++) {
          this.picTable.push({ widthBytes: 0, width: 0, height: 0 });
        }
      }
      const wb = picView.getUint16(i * 4, true);
      const h = picView.getUint16(i * 4 + 2, true);
      this.picTable.push({ widthBytes: wb, width: wb * 8, height: h });
    }

    const picmRaw = this.decodeExplicitChunk(1)!;
    const picmView = new DataView(picmRaw.buffer, picmRaw.byteOffset, picmRaw.byteLength);
    this.picmTable = [];
    for (let i = 0; i < picmRaw.length / 4; i++) {
      const wb = picmView.getUint16(i * 4, true);
      const h = picmView.getUint16(i * 4 + 2, true);
      this.picmTable.push({ widthBytes: wb, width: wb * 8, height: h });
    }

    const sprRaw = this.decodeExplicitChunk(2)!;
    const sprView = new DataView(sprRaw.buffer, sprRaw.byteOffset, sprRaw.byteLength);
    this.spriteTable = [];
    for (let i = 0; i < sprRaw.length / 18; i++) {
      const o = i * 18;
      const wb = sprView.getInt16(o, true);
      this.spriteTable.push({
        widthBytes: wb,
        width: wb * 8,
        height: sprView.getInt16(o + 2, true),
        orgx: sprView.getInt16(o + 4, true),
        orgy: sprView.getInt16(o + 6, true),
        xl: sprView.getInt16(o + 8, true),
        yl: sprView.getInt16(o + 10, true),
        xh: sprView.getInt16(o + 12, true),
        yh: sprView.getInt16(o + 14, true),
        shifts: sprView.getInt16(o + 16, true),
      });
    }
  }

  getCompressedSlice(chunkId: number): { offset: number; length: number } | null {
    const start = this.offsets[chunkId];
    if (start === 0xffffff) return null;
    let nextIdx = chunkId + 1;
    while (nextIdx < this.offsets.length && this.offsets[nextIdx] === 0xffffff) {
      nextIdx += 1;
    }
    const end = nextIdx < this.offsets.length ? this.offsets[nextIdx] : this.rawEga.length;
    return { offset: start, length: Math.max(0, end - start) };
  }

  decodeExplicitChunk(chunkId: number): Uint8Array | null {
    if (this.rawCache.has(chunkId)) return this.rawCache.get(chunkId)!;
    const slice = this.getCompressedSlice(chunkId);
    if (!slice || slice.length < 4) {
      this.rawCache.set(chunkId, null);
      return null;
    }
    const view = new DataView(this.rawEga.buffer, this.rawEga.byteOffset + slice.offset, slice.length);
    const expLen = view.getUint32(0, true);
    const decoded = huffExpand(this.rawEga, slice.offset + 4, expLen, this.grDict);
    this.rawCache.set(chunkId, decoded);
    return decoded;
  }

  decodeImplicitChunk(chunkId: number, outLen: number): Uint8Array | null {
    if (this.rawCache.has(chunkId)) return this.rawCache.get(chunkId)!;
    const slice = this.getCompressedSlice(chunkId);
    if (!slice || slice.length === 0) {
      this.rawCache.set(chunkId, null);
      return null;
    }
    const decoded = huffExpand(this.rawEga, slice.offset, outLen, this.grDict);
    this.rawCache.set(chunkId, decoded);
    return decoded;
  }

  getFont(fontIdx: number): FontAsset {
    const chunkId = EGA_CHUNK_LAYOUT.START_FONT + fontIdx;
    const data = this.decodeExplicitChunk(chunkId)!;
    const view = new DataView(data.buffer, data.byteOffset, data.byteLength);
    const height = view.getUint16(0, true);
    const locations = new Uint16Array(256);
    for (let i = 0; i < 256; i++) {
      locations[i] = view.getUint16(2 + i * 2, true);
    }
    const widths = data.subarray(514, 770);
    return { index: fontIdx, chunkId, height, locations, widths, rawData: data };
  }

  /**
   * Decodes planar EGA bitmap (4 planes unmasked or 5 planes masked) into RGBA ImageData.
   */
  renderPlanarToRgba(
    data: Uint8Array,
    widthBytes: number,
    height: number,
    masked: boolean,
    palette: PalettePreset,
    planeFilter: PlaneFilter = 'composite',
  ): ImageData {
    const width = widthBytes * 8;
    const rgba = new Uint8ClampedArray(width * height * 4);
    const planeSize = widthBytes * height;
    const maskOff = 0;
    const bOff = masked ? planeSize : 0;
    const gOff = bOff + planeSize;
    const rOff = gOff + planeSize;
    const iOff = rOff + planeSize;
    const pal = palette.rgba;

    for (let y = 0; y < height; y++) {
      const rowByteOff = y * widthBytes;
      for (let xb = 0; xb < widthBytes; xb++) {
        const idx = rowByteOff + xb;
        const mByte = masked ? data[maskOff + idx] : 0;
        const bByte = data[bOff + idx];
        const gByte = data[gOff + idx];
        const rByte = data[rOff + idx];
        const iByte = data[iOff + idx];

        for (let bit = 0; bit < 8; bit++) {
          const maskBit = 0x80 >> bit;
          const x = xb * 8 + bit;
          const p = (y * width + x) * 4;
          const isMasked = masked && (mByte & maskBit) !== 0;

          if (planeFilter === 'mask') {
            const v = masked ? (isMasked ? 255 : 0) : 255;
            rgba[p] = masked ? (isMasked ? 255 : 40) : 40;
            rgba[p + 1] = masked ? (isMasked ? 64 : 230) : 230;
            rgba[p + 2] = masked ? (isMasked ? 140 : 255) : 255;
            rgba[p + 3] = 255;
            void v;
            continue;
          }

          if (planeFilter === 'blue') {
            const on = (bByte & maskBit) !== 0;
            rgba[p] = 0;
            rgba[p + 1] = on ? 85 : 0;
            rgba[p + 2] = on ? 255 : 0;
            rgba[p + 3] = 255;
            continue;
          }
          if (planeFilter === 'green') {
            const on = (gByte & maskBit) !== 0;
            rgba[p] = 0;
            rgba[p + 1] = on ? 230 : 0;
            rgba[p + 2] = 0;
            rgba[p + 3] = 255;
            continue;
          }
          if (planeFilter === 'red') {
            const on = (rByte & maskBit) !== 0;
            rgba[p] = on ? 255 : 0;
            rgba[p + 1] = on ? 64 : 0;
            rgba[p + 2] = 0;
            rgba[p + 3] = 255;
            continue;
          }
          if (planeFilter === 'intensity') {
            const on = (iByte & maskBit) !== 0;
            rgba[p] = on ? 255 : 18;
            rgba[p + 1] = on ? 255 : 18;
            rgba[p + 2] = on ? 255 : 24;
            rgba[p + 3] = 255;
            continue;
          }

          if (isMasked) {
            rgba[p] = 0;
            rgba[p + 1] = 0;
            rgba[p + 2] = 0;
            rgba[p + 3] = 0;
          } else {
            const colorIdx =
              ((bByte & maskBit) !== 0 ? 1 : 0) |
              ((gByte & maskBit) !== 0 ? 2 : 0) |
              ((rByte & maskBit) !== 0 ? 4 : 0) |
              ((iByte & maskBit) !== 0 ? 8 : 0);
            const po = colorIdx * 4;
            rgba[p] = pal[po];
            rgba[p + 1] = pal[po + 1];
            rgba[p + 2] = pal[po + 2];
            rgba[p + 3] = 255;
          }
        }
      }
    }

    return new ImageData(rgba, width, height);
  }

  getPicImageData(picIdx: number, palette: PalettePreset, filter: PlaneFilter = 'composite'): ImageData | null {
    const meta = this.picTable[picIdx];
    const data = this.decodeExplicitChunk(EGA_CHUNK_LAYOUT.START_PICS + picIdx);
    if (!meta || !data) return null;
    return this.renderPlanarToRgba(data, meta.widthBytes, meta.height, false, palette, filter);
  }

  getPicmImageData(picmIdx: number, palette: PalettePreset, filter: PlaneFilter = 'composite'): ImageData | null {
    const meta = this.picmTable[picmIdx];
    const data = this.decodeExplicitChunk(EGA_CHUNK_LAYOUT.START_PICM + picmIdx);
    if (!meta || !data) return null;
    return this.renderPlanarToRgba(data, meta.widthBytes, meta.height, true, palette, filter);
  }

  getSpriteImageData(sprIdx: number, palette: PalettePreset, filter: PlaneFilter = 'composite'): ImageData | null {
    const meta = this.spriteTable[sprIdx];
    const data = this.decodeExplicitChunk(EGA_CHUNK_LAYOUT.START_SPRITES + sprIdx);
    if (!meta || !data) return null;
    return this.renderPlanarToRgba(data, meta.widthBytes, meta.height, true, palette, filter);
  }

  getTile8ImageData(tileIdx: number, palette: PalettePreset, filter: PlaneFilter = 'composite'): ImageData {
    if (!this.tile8Cache) {
      this.tile8Cache = this.decodeImplicitChunk(
        EGA_CHUNK_LAYOUT.CHUNK_TILE8,
        EGA_CHUNK_LAYOUT.NUM_TILE8 * 32,
      )!;
    }
    const slice = this.tile8Cache.subarray(tileIdx * 32, (tileIdx + 1) * 32);
    return this.renderPlanarToRgba(slice, 1, 8, false, palette, filter);
  }

  getTile8mImageData(tileIdx: number, palette: PalettePreset, filter: PlaneFilter = 'composite'): ImageData {
    if (!this.tile8mCache) {
      this.tile8mCache = this.decodeImplicitChunk(
        EGA_CHUNK_LAYOUT.CHUNK_TILE8M,
        EGA_CHUNK_LAYOUT.NUM_TILE8M * 40,
      )!;
    }
    const slice = this.tile8mCache.subarray(tileIdx * 40, (tileIdx + 1) * 40);
    return this.renderPlanarToRgba(slice, 1, 8, true, palette, filter);
  }

  getTile16ImageData(tileIdx: number, palette: PalettePreset, filter: PlaneFilter = 'composite'): ImageData | null {
    if (tileIdx < 0 || tileIdx >= EGA_CHUNK_LAYOUT.NUM_TILE16) return null;
    const data = this.decodeImplicitChunk(EGA_CHUNK_LAYOUT.START_TILE16 + tileIdx, 128);
    if (!data) return null;
    return this.renderPlanarToRgba(data, 2, 16, false, palette, filter);
  }

  getTile16mImageData(tileIdx: number, palette: PalettePreset, filter: PlaneFilter = 'composite'): ImageData | null {
    if (tileIdx < 0 || tileIdx >= EGA_CHUNK_LAYOUT.NUM_TILE16M) return null;
    const data = this.decodeImplicitChunk(EGA_CHUNK_LAYOUT.START_TILE16M + tileIdx, 160);
    if (!data) return null;
    return this.renderPlanarToRgba(data, 2, 16, true, palette, filter);
  }

  getBsaveScreen(which: 0 | 1): BsaveScreen {
    const chunkId = which === 0 ? EGA_CHUNK_LAYOUT.CHUNK_EXIT_ANSI : EGA_CHUNK_LAYOUT.CHUNK_OOM_ANSI;
    const title = which === 0 ? 'DOS Exit ANSI Screen (ENDTEXT)' : 'Out of Memory ANSI Screen (NOMEM)';
    const data = this.decodeExplicitChunk(chunkId)!;
    return {
      chunkId,
      title,
      header: data.subarray(0, 7),
      cells: data.subarray(7, 4007),
    };
  }

  getTerminatorBitmap(which: 0 | 1): TerminatorBitmap {
    const chunkId = which === 0 ? EGA_CHUNK_LAYOUT.CHUNK_TERM_1 : EGA_CHUNK_LAYOUT.CHUNK_TERM_2;
    const title = which === 0 ? 'Intro Terminator: "COMMANDER"' : 'Intro Terminator: "KEEN"';
    const data = this.decodeExplicitChunk(chunkId)!;
    const view = new DataView(data.buffer, data.byteOffset, data.byteLength);
    const height = view.getUint16(0, true);
    const width = view.getUint16(2, true);
    const lineOffsets = new Uint16Array(height);
    for (let y = 0; y < height; y++) {
      lineOffsets[y] = view.getUint16(4 + y * 2, true);
    }
    return { chunkId, title, width, height, lineOffsets, rawData: data };
  }

  renderTerminatorToRgba(term: TerminatorBitmap, colorRgba: [number, number, number, number]): ImageData {
    const rgba = new Uint8ClampedArray(term.width * term.height * 4);
    const view = new DataView(term.rawData.buffer, term.rawData.byteOffset, term.rawData.byteLength);
    const [cr, cg, cb, ca] = colorRgba;

    for (let y = 0; y < term.height; y++) {
      let ptr = term.lineOffsets[y];
      let x = 0;
      let solid = false;
      while (ptr + 1 < term.rawData.length) {
        const run = view.getUint16(ptr, true);
        ptr += 2;
        if (run === 0xffff) break;
        if (solid) {
          const endX = Math.min(term.width, x + run);
          for (let px = x; px < endX; px++) {
            const p = (y * term.width + px) * 4;
            rgba[p] = cr;
            rgba[p + 1] = cg;
            rgba[p + 2] = cb;
            rgba[p + 3] = ca;
          }
        }
        x += run;
        solid = !solid;
      }
    }

    return new ImageData(rgba, term.width, term.height);
  }

  getHelpDoc(idx: number): HelpDocument {
    const chunkId = EGA_CHUNK_LAYOUT.START_HELP + idx;
    const data = this.decodeExplicitChunk(chunkId)!;
    return {
      chunkId,
      title: HELP_DOC_TITLES[chunkId] ?? `Document ${idx}`,
      rawText: decodeCp437(data),
    };
  }

  getDemo(idx: number): DemoAsset {
    const chunkId = EGA_CHUNK_LAYOUT.START_DEMOS + idx;
    const data = this.decodeExplicitChunk(chunkId)!;
    const view = new DataView(data.buffer, data.byteOffset, data.byteLength);
    const mapNum = view.getUint16(0, true);
    const dataLen = view.getUint16(2, true);
    const events: DemoEvent[] = [];
    let totalTicks = 0;

    for (let pos = 4; pos + 1 < Math.min(data.length, 4 + dataLen); pos += 2) {
      const count = data[pos];
      const dbyte = data[pos + 1];
      const ticks = count + 1;
      totalTicks += ticks;
      events.push({
        ticks,
        dy: (dbyte & 3) - 1,
        dx: ((dbyte >> 2) & 3) - 1,
        jump: ((dbyte >> 4) & 1) !== 0,
        pogo: ((dbyte >> 5) & 1) !== 0,
        fire: ((dbyte >> 6) & 1) !== 0,
        dbyte,
      });
    }

    return {
      chunkId,
      index: idx,
      mapNum,
      dataLen,
      totalTicks,
      events,
    };
  }
}
