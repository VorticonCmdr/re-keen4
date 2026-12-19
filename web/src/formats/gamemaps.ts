import { EGA_CHUNK_LAYOUT } from './egagraph';
import { detectExeLayout } from './exeLayout';

export interface TileInfo {
  bgSpeed: Uint8Array;
  bgAnim: Int8Array;
  northWall: Uint8Array;
  eastWall: Uint8Array;
  southWall: Uint8Array;
  westWall: Uint8Array;
  fgAnim: Int8Array;
  fgIntile: Uint8Array;
  fgSpeed: Uint8Array;
}

export interface DecodedMap {
  index: number;
  width: number;
  height: number;
  name: string;
  planes: [Uint16Array, Uint16Array, Uint16Array];
  compressedLengths: [number, number, number];
}

export const SPECIAL_TILE_TYPES: Record<number, string> = {
  0: 'Normal',
  1: 'Climbable Pole',
  2: 'Level Door / Enter',
  3: 'Deadly / Hazard',
  4: 'Score / 100 pts (Drops)',
  5: 'Switch Off',
  6: 'Switch On',
  7: 'Water / Hazard',
  8: 'Ledge / Bridge',
  9: 'Slope / Special',
  10: 'Keygem Door (Red)',
  11: 'Keygem Door (Yellow)',
  12: 'Keygem Door (Blue)',
  13: 'Keygem Door (Green)',
  14: 'Switch Target / Block',
  15: 'Secret / Hint / Misc',
  21: 'Gems / Collectibles',
  31: 'Blocking / Solid Special',
};

export function carmackExpand(src: Uint8Array, offset: number, length: number): Uint16Array {
  const view = new DataView(src.buffer, src.byteOffset + offset, length);
  const expBytes = view.getUint16(0, true);
  const out = new Uint16Array(Math.ceil(expBytes / 2));
  let pos = 2;
  let outIdx = 0;

  while (outIdx < out.length && pos + 1 < length) {
    const w = view.getUint16(pos, true);
    pos += 2;
    const hi = w >> 8;
    if (hi === 0xa7) {
      const count = w & 0xff;
      if (count === 0) {
        const b = view.getUint8(pos);
        pos += 1;
        out[outIdx++] = (hi << 8) | b;
      } else {
        const rel = view.getUint8(pos);
        pos += 1;
        const base = outIdx - rel;
        for (let k = 0; k < count && outIdx < out.length; k++) {
          out[outIdx++] = out[base + k];
        }
      }
    } else if (hi === 0xa8) {
      const count = w & 0xff;
      if (count === 0) {
        const b = view.getUint8(pos);
        pos += 1;
        out[outIdx++] = (hi << 8) | b;
      } else {
        const absOff = view.getUint16(pos, true);
        pos += 2;
        for (let k = 0; k < count && outIdx < out.length; k++) {
          out[outIdx++] = out[absOff + k];
        }
      }
    } else {
      out[outIdx++] = w;
    }
  }

  return out;
}

export function rlewExpand(words: Uint16Array, rlewTag: number): Uint16Array {
  const expBytes = words[0];
  const out = new Uint16Array(Math.floor(expBytes / 2));
  let i = 1;
  let outIdx = 0;

  while (outIdx < out.length && i < words.length) {
    const w = words[i++];
    if (w === rlewTag) {
      const count = words[i++];
      const val = words[i++];
      for (let k = 0; k < count && outIdx < out.length; k++) {
        out[outIdx++] = val;
      }
    } else {
      out[outIdx++] = w;
    }
  }
  return out;
}

export class GameMaps {
  readonly rlewTag: number;
  readonly headerOffsets: Uint32Array;
  readonly tileInfo: TileInfo;
  readonly rawTileInfo: Uint8Array;
  readonly rawMaps: Uint8Array;
  readonly mapCount = 20;

  private readonly cache = new Map<number, DecodedMap>();

  constructor(bin: Uint8Array, rawMaps: Uint8Array) {
    this.rawMaps = rawMaps;
    const layout = detectExeLayout(bin);
    const view = new DataView(bin.buffer, bin.byteOffset, bin.byteLength);
    this.rlewTag = view.getUint16(layout.mapheadOffset, true);
    this.headerOffsets = new Uint32Array(100);
    for (let i = 0; i < 100; i++) {
      this.headerOffsets[i] = view.getUint32(layout.mapheadOffset + 2 + i * 4, true);
    }

    const tiBase = layout.mapheadOffset + 402;
    const nBg = EGA_CHUNK_LAYOUT.NUM_TILE16; // 1296
    const nFg = EGA_CHUNK_LAYOUT.NUM_TILE16M; // 2916
    this.rawTileInfo = bin.slice(tiBase, tiBase + nBg * 2 + nFg * 7);

    let off = tiBase;
    const takeU8 = (n: number) => {
      const s = bin.subarray(off, off + n);
      off += n;
      return s;
    };
    const takeI8 = (n: number) => {
      const s = new Int8Array(bin.buffer, bin.byteOffset + off, n);
      off += n;
      return s;
    };

    this.tileInfo = {
      bgSpeed: takeU8(nBg),
      bgAnim: takeI8(nBg),
      northWall: takeU8(nFg),
      eastWall: takeU8(nFg),
      southWall: takeU8(nFg),
      westWall: takeU8(nFg),
      fgAnim: takeI8(nFg),
      fgIntile: takeU8(nFg),
      fgSpeed: takeU8(nFg),
    };
  }

  getMapMeta(index: number): { width: number; height: number; name: string } {
    const off = this.headerOffsets[index];
    const view = new DataView(this.rawMaps.buffer, this.rawMaps.byteOffset + off, 42);
    const width = view.getUint16(18, true);
    const height = view.getUint16(20, true);
    let name = '';
    for (let i = 0; i < 16; i++) {
      const c = this.rawMaps[off + 22 + i];
      if (c === 0) break;
      name += String.fromCharCode(c);
    }
    return { width, height, name };
  }

  getMap(index: number): DecodedMap {
    const cached = this.cache.get(index);
    if (cached) return cached;

    const off = this.headerOffsets[index];
    const view = new DataView(this.rawMaps.buffer, this.rawMaps.byteOffset + off, 42);
    const ps: [number, number, number] = [
      view.getUint32(0, true),
      view.getUint32(4, true),
      view.getUint32(8, true),
    ];
    const pl: [number, number, number] = [
      view.getUint16(12, true),
      view.getUint16(14, true),
      view.getUint16(16, true),
    ];
    const width = view.getUint16(18, true);
    const height = view.getUint16(20, true);
    let name = '';
    for (let i = 0; i < 16; i++) {
      const c = this.rawMaps[off + 22 + i];
      if (c === 0) break;
      name += String.fromCharCode(c);
    }

    const planes: [Uint16Array, Uint16Array, Uint16Array] = [
      rlewExpand(carmackExpand(this.rawMaps, ps[0], pl[0]), this.rlewTag),
      rlewExpand(carmackExpand(this.rawMaps, ps[1], pl[1]), this.rlewTag),
      rlewExpand(carmackExpand(this.rawMaps, ps[2], pl[2]), this.rlewTag),
    ];

    const decoded: DecodedMap = {
      index,
      width,
      height,
      name,
      planes,
      compressedLengths: pl,
    };
    this.cache.set(index, decoded);
    return decoded;
  }

  /**
   * Computes the full animation frame loop for a given BG or FG tile index.
   */
  getAnimChain(isFg: boolean, tileId: number): { tile: number; delayTicks: number }[] {
    const animArr = isFg ? this.tileInfo.fgAnim : this.tileInfo.bgAnim;
    const speedArr = isFg ? this.tileInfo.fgSpeed : this.tileInfo.bgSpeed;
    const maxTiles = animArr.length;
    if (tileId < 0 || tileId >= maxTiles) return [];

    const chain: { tile: number; delayTicks: number }[] = [];
    const seen = new Set<number>();
    let cur = tileId;

    while (!seen.has(cur) && cur >= 0 && cur < maxTiles) {
      seen.add(cur);
      const delta = animArr[cur];
      const delay = speedArr[cur] || 10;
      chain.push({ tile: cur, delayTicks: delay });
      if (delta === 0) break;
      cur = cur + delta;
    }
    return chain;
  }
}
