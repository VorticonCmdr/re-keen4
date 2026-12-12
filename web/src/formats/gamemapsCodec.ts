import { carmackExpand, rlewExpand } from './gamemaps';

export interface EditableMap {
  index: number;
  width: number;
  height: number;
  name: string;
  nameBytes: Uint8Array; // 16 raw bytes preserved for byte-exact round-trips
  sigBytes: Uint8Array; // 4 raw bytes ('!ID!')
  planes: [Uint16Array, Uint16Array, Uint16Array];
  dirty: boolean;
}

export interface EditableMapSet {
  filePreamble: Uint8Array; // 'TED5v1.0' + 3-byte TED5 preamble (11 bytes)
  rlewTag: number; // 0xABCD
  tileInfoBytes: Uint8Array; // 23,004 bytes
  originalSha256: string;
  originalSize: number;
  maps: EditableMap[];
}

export interface MapCompressionStat {
  index: number;
  name: string;
  width: number;
  height: number;
  planeBytes: [number, number, number];
  totalBytes: number;
  dirty: boolean;
}

export interface SerializedGameMapsResult {
  gamemaps: Uint8Array;
  mapheadOffsets: Uint32Array;
  maphead402: Uint8Array;
  mapheadFull: Uint8Array;
  perMapStats: MapCompressionStat[];
}

/**
 * Pure TypeScript SHA-256 implementation so hashing works identically over
 * both localhost and plain HTTP LAN URLs (where crypto.subtle is unavailable).
 */
const SHA256_K = new Uint32Array([
  0x428a2f98, 0x71374491, 0xb5c0fbcf, 0xe9b5dba5, 0x3956c25b, 0x59f111f1, 0x923f82a4, 0xab1c5ed5,
  0xd807aa98, 0x12835b01, 0x243185be, 0x550c7dc3, 0x72be5d74, 0x80deb1fe, 0x9bdc06a7, 0xc19bf174,
  0xe49b69c1, 0xefbe4786, 0x0fc19dc6, 0x240ca1cc, 0x2de92c6f, 0x4a7484aa, 0x5cb0a9dc, 0x76f988da,
  0x983e5152, 0xa831c66d, 0xb00327c8, 0xbf597fc7, 0xc6e00bf3, 0xd5a79147, 0x06ca6351, 0x14292967,
  0x27b70a85, 0x2e1b2138, 0x4d2c6dfc, 0x53380d13, 0x650a7354, 0x766a0abb, 0x81c2c92e, 0x92722c85,
  0xa2bfe8a1, 0xa81a664b, 0xc24b8b70, 0xc76c51a3, 0xd192e819, 0xd6990624, 0xf40e3585, 0x106aa070,
  0x19a4c116, 0x1e376c08, 0x2748774c, 0x34b0bcb5, 0x391c0cb3, 0x4ed8aa4a, 0x5b9cca4f, 0x682e6ff3,
  0x748f82ee, 0x78a5636f, 0x84c87814, 0x8cc70208, 0x90befffa, 0xa4506ceb, 0xbef9a3f7, 0xc67178f2,
]);

export function sha256HexSync(data: Uint8Array): string {
  const rotr = (x: number, n: number) => (x >>> n) | (x << (32 - n));

  const bitLen = data.length * 8;
  const padLen = ((data.length + 8) >> 6) + 1;
  const blocks = new Uint32Array(padLen * 16);
  for (let i = 0; i < data.length; i++) {
    blocks[i >> 2] |= data[i] << ((3 - (i & 3)) * 8);
  }
  blocks[data.length >> 2] |= 0x80 << ((3 - (data.length & 3)) * 8);
  blocks[blocks.length - 2] = Math.floor(bitLen / 0x100000000);
  blocks[blocks.length - 1] = bitLen >>> 0;

  let h0 = 0x6a09e667;
  let h1 = 0xbb67ae85;
  let h2 = 0x3c6ef372;
  let h3 = 0xa54ff53a;
  let h4 = 0x510e527f;
  let h5 = 0x9b05688c;
  let h6 = 0x1f83d9ab;
  let h7 = 0x5be0cd19;

  const w = new Uint32Array(64);
  for (let offset = 0; offset < blocks.length; offset += 16) {
    for (let i = 0; i < 16; i++) w[i] = blocks[offset + i];
    for (let i = 16; i < 64; i++) {
      const s0 = rotr(w[i - 15], 7) ^ rotr(w[i - 15], 18) ^ (w[i - 15] >>> 3);
      const s1 = rotr(w[i - 2], 17) ^ rotr(w[i - 2], 19) ^ (w[i - 2] >>> 10);
      w[i] = (w[i - 16] + s0 + w[i - 7] + s1) >>> 0;
    }

    let a = h0;
    let b = h1;
    let c = h2;
    let d = h3;
    let e = h4;
    let f = h5;
    let g = h6;
    let h = h7;

    for (let i = 0; i < 64; i++) {
      const S1 = rotr(e, 6) ^ rotr(e, 11) ^ rotr(e, 25);
      const ch = (e & f) ^ (~e & g);
      const temp1 = (h + S1 + ch + SHA256_K[i] + w[i]) >>> 0;
      const S0 = rotr(a, 2) ^ rotr(a, 13) ^ rotr(a, 22);
      const maj = (a & b) ^ (a & c) ^ (b & c);
      const temp2 = (S0 + maj) >>> 0;

      h = g;
      g = f;
      f = e;
      e = (d + temp1) >>> 0;
      d = c;
      c = b;
      b = a;
      a = (temp1 + temp2) >>> 0;
    }

    h0 = (h0 + a) >>> 0;
    h1 = (h1 + b) >>> 0;
    h2 = (h2 + c) >>> 0;
    h3 = (h3 + d) >>> 0;
    h4 = (h4 + e) >>> 0;
    h5 = (h5 + f) >>> 0;
    h6 = (h6 + g) >>> 0;
    h7 = (h7 + h) >>> 0;
  }

  return [h0, h1, h2, h3, h4, h5, h6, h7]
    .map((x) => x.toString(16).padStart(8, '0'))
    .join('');
}

export async function computeSha256Hex(bytes: Uint8Array): Promise<string> {
  return sha256HexSync(bytes);
}

/**
 * Exact TED5 RLEW compression matching 60/60 planes in Keen 4 GAMEMAPS.CK4.
 * Encodes runs of >= 4 identical words (or any run of rlewTag) as [rlewTag, count, val].
 */
export function rlewCompress(words: Uint16Array, rlewTag: number): Uint16Array {
  const out: number[] = [words.length * 2];
  let i = 0;
  const n = words.length;
  while (i < n) {
    const val = words[i];
    let run = 1;
    while (i + run < n && words[i + run] === val && run < 0xffff) {
      run += 1;
    }
    if (run >= 4 || val === rlewTag) {
      out.push(rlewTag, run, val);
    } else {
      for (let k = 0; k < run; k++) {
        out.push(val);
      }
    }
    i += run;
  }
  return new Uint16Array(out);
}

/**
 * Exact TED5 Carmack compression matching 60/60 planes in Keen 4 GAMEMAPS.CK4.
 * Searches backwards (largest prior index j first), no source/dest overlap,
 * strict longest-match tie breaking (`len > bestLen`).
 */
export function carmackCompress(words: Uint16Array): Uint8Array {
  const n = words.length;
  // Worst case is 3 bytes per word + 2 byte header
  const out = new Uint8Array(2 + n * 3);
  out[0] = (n * 2) & 0xff;
  out[1] = ((n * 2) >> 8) & 0xff;
  let outPos = 2;

  const positions = new Map<number, number[]>();
  const addPos = (word: number, idx: number) => {
    let arr = positions.get(word);
    if (!arr) {
      arr = [idx];
      positions.set(word, arr);
    } else {
      arr.push(idx);
    }
  };

  let i = 0;
  while (i < n) {
    const w = words[i];
    const cand = positions.get(w);
    let bestLen = 0;
    let bestJ = -1;
    let bestIsNear = false;

    if (cand) {
      for (let ci = cand.length - 1; ci >= 0; ci--) {
        const j = cand[ci];
        const maxK = Math.min(255, i - j, n - i);
        if (maxK < 2) continue;
        let k = 1;
        while (k < maxK && words[j + k] === words[i + k]) {
          k += 1;
        }
        const dist = i - j;
        const isNear = dist <= 255;
        if (isNear && k < 2) continue;
        if (!isNear && k < 3) continue;
        if (k > bestLen) {
          bestLen = k;
          bestJ = j;
          bestIsNear = isNear;
          if (bestLen === 255) break;
        }
      }
    }

    if (bestLen > 0) {
      if (bestIsNear) {
        out[outPos++] = bestLen;
        out[outPos++] = 0xa7;
        out[outPos++] = i - bestJ;
      } else {
        out[outPos++] = bestLen;
        out[outPos++] = 0xa8;
        out[outPos++] = bestJ & 0xff;
        out[outPos++] = (bestJ >> 8) & 0xff;
      }
      for (let t = i; t < i + bestLen; t++) {
        addPos(words[t], t);
      }
      i += bestLen;
    } else {
      const hi = w >> 8;
      if (hi === 0xa7 || hi === 0xa8) {
        out[outPos++] = 0x00;
        out[outPos++] = hi;
        out[outPos++] = w & 0xff;
      } else {
        out[outPos++] = w & 0xff;
        out[outPos++] = hi;
      }
      addPos(w, i);
      i += 1;
    }
  }

  return out.slice(0, outPos);
}

/**
 * Scans raw GAMEMAPS.CK4 bytes for valid 42-byte '!ID!' map headers when no
 * matching MAPHEAD.CK4 was provided.
 */
export function scanMapHeaderOffsets(rawMaps: Uint8Array): Uint32Array {
  const offsets = new Uint32Array(100);
  const view = new DataView(rawMaps.buffer, rawMaps.byteOffset, rawMaps.byteLength);
  let count = 0;

  for (let off = 8; off <= rawMaps.length - 42 && count < 100; off++) {
    // Check '!ID!' trailer at off + 38..41
    if (
      rawMaps[off + 38] === 0x21 &&
      rawMaps[off + 39] === 0x49 &&
      rawMaps[off + 40] === 0x44 &&
      rawMaps[off + 41] === 0x21
    ) {
      const ps0 = view.getUint32(off, true);
      const ps1 = view.getUint32(off + 4, true);
      const ps2 = view.getUint32(off + 8, true);
      const pl0 = view.getUint16(off + 12, true);
      const pl1 = view.getUint16(off + 14, true);
      const pl2 = view.getUint16(off + 16, true);
      const w = view.getUint16(off + 18, true);
      const h = view.getUint16(off + 20, true);

      const contiguous =
        ps0 >= 8 &&
        ps0 + pl0 === ps1 &&
        ps1 + pl1 === ps2 &&
        ps2 + pl2 === off &&
        w > 0 &&
        h > 0 &&
        w <= 512 &&
        h <= 512;

      if (contiguous) {
        offsets[count++] = off;
        off += 41; // skip past this header
      }
    }
  }

  if (count === 0) {
    throw new Error('Could not locate any valid TED5 "!ID!" map headers in GAMEMAPS file.');
  }
  return offsets;
}

export function parseMapHeadFile(bytes: Uint8Array): {
  rlewTag: number;
  headerOffsets: Uint32Array;
  tileInfoBytes?: Uint8Array;
} {
  if (bytes.length < 402) {
    throw new Error(`MAPHEAD file is too small (${bytes.length} bytes, expected >= 402).`);
  }
  const view = new DataView(bytes.buffer, bytes.byteOffset, bytes.byteLength);
  const rlewTag = view.getUint16(0, true);
  const headerOffsets = new Uint32Array(100);
  for (let i = 0; i < 100; i++) {
    headerOffsets[i] = view.getUint32(2 + i * 4, true);
  }
  const tileInfoBytes = bytes.length >= 402 + 23004 ? bytes.slice(402, 402 + 23004) : undefined;
  return { rlewTag, headerOffsets, tileInfoBytes };
}

export function parseEditableMapSet(
  rawMaps: Uint8Array,
  headerOffsets: Uint32Array | null,
  rlewTag: number,
  tileInfoBytes: Uint8Array,
): EditableMapSet {
  const offs = headerOffsets ?? scanMapHeaderOffsets(rawMaps);
  const view = new DataView(rawMaps.buffer, rawMaps.byteOffset, rawMaps.byteLength);
  const maps: EditableMap[] = [];
  let minFirstPlaneStart = rawMaps.length;

  for (let i = 0; i < 100; i++) {
    const off = offs[i];
    if (off === 0 || off === 0xffffffff || off + 42 > rawMaps.length) continue;

    const ps0 = view.getUint32(off, true);
    const ps1 = view.getUint32(off + 4, true);
    const ps2 = view.getUint32(off + 8, true);
    const pl0 = view.getUint16(off + 12, true);
    const pl1 = view.getUint16(off + 14, true);
    const pl2 = view.getUint16(off + 16, true);
    const width = view.getUint16(off + 18, true);
    const height = view.getUint16(off + 20, true);
    const nameBytes = rawMaps.slice(off + 22, off + 38);
    const sigBytes = rawMaps.slice(off + 38, off + 42);

    if (ps0 < minFirstPlaneStart) minFirstPlaneStart = ps0;

    let name = '';
    for (let k = 0; k < 16; k++) {
      if (nameBytes[k] === 0) break;
      name += String.fromCharCode(nameBytes[k]);
    }

    const p0 = rlewExpand(carmackExpand(rawMaps, ps0, pl0), rlewTag);
    const p1 = rlewExpand(carmackExpand(rawMaps, ps1, pl1), rlewTag);
    const p2 = rlewExpand(carmackExpand(rawMaps, ps2, pl2), rlewTag);

    maps.push({
      index: i,
      width,
      height,
      name,
      nameBytes,
      sigBytes,
      planes: [p0, p1, p2],
      dirty: false,
    });
  }

  if (maps.length === 0) {
    throw new Error('No maps found while parsing GAMEMAPS.');
  }

  const preambleEnd = Math.min(rawMaps.length, Math.max(8, minFirstPlaneStart));
  const filePreamble = rawMaps.slice(0, preambleEnd);

  return {
    filePreamble,
    rlewTag,
    tileInfoBytes: tileInfoBytes.slice(),
    originalSha256: sha256HexSync(rawMaps),
    originalSize: rawMaps.length,
    maps,
  };
}

export function encodeMapNameBytes(name: string): Uint8Array {
  const bytes = new Uint8Array(16);
  const clean = name.slice(0, 15);
  for (let i = 0; i < clean.length; i++) {
    bytes[i] = clean.charCodeAt(i) & 0x7f;
  }
  return bytes;
}

export function serializeGameMaps(mapSet: EditableMapSet): SerializedGameMapsResult {
  const chunks: Uint8Array[] = [mapSet.filePreamble];
  let cursor = mapSet.filePreamble.length;
  const mapheadOffsets = new Uint32Array(100);
  const perMapStats: MapCompressionStat[] = [];

  for (const map of mapSet.maps) {
    const c0 = carmackCompress(rlewCompress(map.planes[0], mapSet.rlewTag));
    const ps0 = cursor;
    cursor += c0.length;
    chunks.push(c0);

    const c1 = carmackCompress(rlewCompress(map.planes[1], mapSet.rlewTag));
    const ps1 = cursor;
    cursor += c1.length;
    chunks.push(c1);

    const c2 = carmackCompress(rlewCompress(map.planes[2], mapSet.rlewTag));
    const ps2 = cursor;
    cursor += c2.length;
    chunks.push(c2);

    const hdr = new Uint8Array(42);
    const dv = new DataView(hdr.buffer);
    dv.setUint32(0, ps0, true);
    dv.setUint32(4, ps1, true);
    dv.setUint32(8, ps2, true);
    dv.setUint16(12, c0.length, true);
    dv.setUint16(14, c1.length, true);
    dv.setUint16(16, c2.length, true);
    dv.setUint16(18, map.width, true);
    dv.setUint16(20, map.height, true);
    hdr.set(map.nameBytes.subarray(0, 16), 22);
    hdr.set(map.sigBytes.subarray(0, 4), 38);

    if (map.index >= 0 && map.index < 100) {
      mapheadOffsets[map.index] = cursor;
    }
    chunks.push(hdr);
    cursor += 42;

    perMapStats.push({
      index: map.index,
      name: map.name,
      width: map.width,
      height: map.height,
      planeBytes: [c0.length, c1.length, c2.length],
      totalBytes: c0.length + c1.length + c2.length + 42,
      dirty: map.dirty,
    });
  }

  const gamemaps = new Uint8Array(cursor);
  let pos = 0;
  for (const c of chunks) {
    gamemaps.set(c, pos);
    pos += c.length;
  }

  // MAPHEAD (402 bytes: 2B RLEWtag + 100x4B offsets)
  const maphead402 = new Uint8Array(402);
  const mdv402 = new DataView(maphead402.buffer);
  mdv402.setUint16(0, mapSet.rlewTag, true);
  for (let i = 0; i < 100; i++) {
    mdv402.setUint32(2 + i * 4, mapheadOffsets[i], true);
  }

  // MAPHEAD full (with 23,004-byte tileinfo)
  const mapheadFull = new Uint8Array(402 + mapSet.tileInfoBytes.length);
  mapheadFull.set(maphead402, 0);
  mapheadFull.set(mapSet.tileInfoBytes, 402);

  return {
    gamemaps,
    mapheadOffsets,
    maphead402,
    mapheadFull,
    perMapStats,
  };
}

export interface SingleLevelJsonPayload {
  format: 'keen4-level-v1';
  index: number;
  name: string;
  width: number;
  height: number;
  planes: [number[], number[], number[]];
}

export function serializeSingleLevelJson(map: EditableMap): string {
  const payload: SingleLevelJsonPayload = {
    format: 'keen4-level-v1',
    index: map.index,
    name: map.name,
    width: map.width,
    height: map.height,
    planes: [Array.from(map.planes[0]), Array.from(map.planes[1]), Array.from(map.planes[2])],
  };
  return JSON.stringify(payload, null, 2);
}

export function parseSingleLevelJson(
  jsonText: string,
  targetIndex: number,
  sigBytes: Uint8Array,
): EditableMap {
  const parsed = JSON.parse(jsonText) as Partial<SingleLevelJsonPayload>;
  if (
    parsed.format !== 'keen4-level-v1' ||
    typeof parsed.width !== 'number' ||
    typeof parsed.height !== 'number' ||
    !Array.isArray(parsed.planes) ||
    parsed.planes.length !== 3
  ) {
    throw new Error('Invalid Keen 4 level JSON file.');
  }
  const expected = parsed.width * parsed.height;
  const p0 = Uint16Array.from(parsed.planes[0]);
  const p1 = Uint16Array.from(parsed.planes[1]);
  const p2 = Uint16Array.from(parsed.planes[2]);
  if (p0.length !== expected || p1.length !== expected || p2.length !== expected) {
    throw new Error(`Plane array length mismatch (expected ${expected} cells).`);
  }
  const cleanName = typeof parsed.name === 'string' ? parsed.name : `Level ${targetIndex}`;
  return {
    index: targetIndex,
    width: parsed.width,
    height: parsed.height,
    name: cleanName.slice(0, 15),
    nameBytes: encodeMapNameBytes(cleanName),
    sigBytes: sigBytes.slice(),
    planes: [p0, p1, p2],
    dirty: true,
  };
}
