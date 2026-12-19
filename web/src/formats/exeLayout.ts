export type ExeEdition = 'gt-v1.4' | 'apogee-v1.4' | 'apogee-v1.0' | 'other-ega';

export interface ExeLayout {
  edition: ExeEdition;
  minImageLen: number;
  dgroupBase: number;
  rndtableOffset: number;
  audiohedOffset: number;
  audiodictDgroup: number;
  egaheadOffset: number;
  egadictDgroup: number;
  egaRawChunks: number;
  egaRawPics: number;
  picGapAt: readonly [picIndex: number, count: number] | null;
  mapheadOffset: number;
  songMappingOffset: number;
  introStoryOffset: number;
  levelNamesRange: readonly [start: number, end: number];
  entryTextsRange: readonly [start: number, end: number];
  janitorRange: readonly [start: number, end: number];
}

const MIN_UNPACKED_IMAGE_LEN = 0x30000;
const MAPHEAD_TILEINFO_SIZE = 402 + 1296 * 2 + 2916 * 7;
const FIXED_NON_PIC_CHUNKS = 4636; // 4751 - 115

const encoder = new TextEncoder();
const BORLAND = encoder.encode('Copyright 1991 Borland Intl.');
const EGAGRAPH_STR = encoder.encode('EGAGRAPH.CK4\0');
const CGAGRAPH_STR = encoder.encode('CGAGRAPH.CK4');
const EPISODE_FOUR = encoder.encode('Episode Four\n');
const SHADOWLANDS = encoder.encode('Shadowlands\0');
const ENTRY_TEXT_0 = encoder.encode('Keen enters the\nShadowlands');
const JANITOR_0 = encoder.encode('Thanks for going to all');
const ID_SOFTWARE = encoder.encode('Id Software');

const RND_PREFIX = [
  0x00, 0x08, 0x6d, 0xdc, 0xde, 0xf1, 0x95, 0x6b,
  0x4b, 0xf8, 0xfe, 0x8c, 0x10, 0x42, 0x4a, 0x15,
];

const SONG_MAPPING_BYTES = [
  0x00, 0x00, 0x04, 0x00, 0x03, 0x00, 0x03, 0x00, 0x02, 0x00,
  0x02, 0x00, 0x04, 0x00, 0x03, 0x00, 0x01, 0x00, 0x01, 0x00,
  0x01, 0x00, 0x02, 0x00, 0x02, 0x00, 0x02, 0x00, 0x02, 0x00,
  0x02, 0x00, 0x02, 0x00, 0x01, 0x00, 0x03, 0x00, 0xff, 0xff,
];

function findBytes(haystack: Uint8Array, needle: ArrayLike<number>, start = 0, end = haystack.length): number {
  const nLen = needle.length;
  if (nLen === 0 || end - start < nLen) return -1;
  const first = needle[0];
  const limit = end - nLen;
  for (let i = start; i <= limit; i++) {
    if (haystack[i] !== first) continue;
    let ok = true;
    for (let j = 1; j < nLen; j++) {
      if (haystack[i + j] !== needle[j]) {
        ok = false;
        break;
      }
    }
    if (ok) return i;
  }
  return -1;
}

function readU24(bin: Uint8Array, off: number): number {
  return bin[off] | (bin[off + 1] << 8) | (bin[off + 2] << 16);
}

function findDgroupBase(bin: Uint8Array): number {
  let start = 0;
  while (true) {
    const pos = findBytes(bin, BORLAND, start);
    if (pos < 0) return -1;
    if (pos >= 0x12) {
      const dg = pos - 0x12;
      if (dg % 16 === 0) {
        if (findBytes(bin, EGAGRAPH_STR, dg) >= 0 && findBytes(bin, CGAGRAPH_STR, dg) < 0) {
          return dg;
        }
      }
    }
    start = pos + 1;
  }
}

function findMapheadOffset(bin: Uint8Array, view: DataView, dgroupBase: number): number {
  const limit = dgroupBase - MAPHEAD_TILEINFO_SIZE;
  for (let off = 0; off <= limit; off += 16) {
    if (bin[off] !== 0xcd || bin[off + 1] !== 0xab) continue;
    let present = 0;
    let prev = 0;
    let first = true;
    let ok = true;
    for (let i = 0; i < 20; i++) {
      const v = view.getUint32(off + 2 + i * 4, true);
      if (v === 0xffffffff) continue;
      if (v >= 0x200000 || (!first && v <= prev)) {
        ok = false;
        break;
      }
      first = false;
      prev = v;
      present++;
    }
    if (!ok || present < 2) continue;
    for (let i = 20; i < 100; i++) {
      const v = view.getUint32(off + 2 + i * 4, true);
      if (v !== 0 && v !== 0xffffffff && v >= 0x200000) {
        ok = false;
        break;
      }
    }
    if (ok) return off;
  }
  return -1;
}

function findEgahead(
  bin: Uint8Array,
  mapheadOffset: number,
): { offset: number; rawChunks: number; rawPics: number; picGapAt: readonly [number, number] | null } | null {
  for (let off = 0; off + 12 <= mapheadOffset; off += 16) {
    const o0 = readU24(bin, off);
    const o1 = readU24(bin, off + 3);
    const o2 = readU24(bin, off + 6);
    if (o0 !== 0 || o1 === 0 || o1 >= o2 || o2 >= 4000) continue;
    let n = 0;
    let prev = 0;
    while (off + (n + 1) * 3 <= mapheadOffset) {
      const v = readU24(bin, off + n * 3);
      if (v === 0xffffff) {
        n++;
        continue;
      }
      if (v < prev || v > 2000000) break;
      prev = v;
      n++;
    }
    if (n <= 4500) continue;
    const rawChunks = n - 1;
    if (rawChunks < FIXED_NON_PIC_CHUNKS) return null;
    const rawPics = rawChunks - FIXED_NON_PIC_CHUNKS;
    const picGapAt: readonly [number, number] | null =
      rawPics === 115 ? null : rawPics === 107 ? [74, 8] : null;
    if (rawPics !== 115 && rawPics !== 107) return null;
    return { offset: off, rawChunks, rawPics, picGapAt };
  }
  return null;
}

function isValidAudiohed(view: DataView, off: number, limit: number): boolean {
  if (off < 0 || off + 163 * 4 > limit) return false;
  const o0 = view.getUint32(off, true);
  const o1 = view.getUint32(off + 4, true);
  const o2 = view.getUint32(off + 8, true);
  const o3 = view.getUint32(off + 12, true);
  if (o0 !== 0 || o1 === 0 || o1 > o2 || o2 > o3 || o3 >= 1000) return false;
  let prev = 0;
  for (let i = 0; i < 156; i++) {
    const v = view.getUint32(off + i * 4, true);
    if (v < prev || v > 500000) return false;
    prev = v;
  }
  let prevM = 0;
  for (let i = 156; i < 163; i++) {
    const v = view.getUint32(off + i * 4, true);
    if (v === 0 || v < prevM || v > 500000) return false;
    prevM = v;
  }
  return true;
}

function findAudiohed(view: DataView, egaheadOffset: number): number {
  const hint = egaheadOffset - 0x290;
  if (isValidAudiohed(view, hint, egaheadOffset)) return hint;
  for (let off = 0; off + 163 * 4 <= egaheadOffset; off += 16) {
    if (isValidAudiohed(view, off, egaheadOffset)) return off;
  }
  return -1;
}

function isCompleteHuffTree(view: DataView, base: number): boolean {
  const r0 = view.getUint16(base + 254 * 4, true);
  const r1 = view.getUint16(base + 254 * 4 + 2, true);
  if (r0 >= 510 || r1 >= 510 || r0 === r1) return false;
  const nodes = new Uint16Array(510);
  for (let i = 0; i < 510; i++) {
    const v = view.getUint16(base + i * 2, true);
    if (v >= 510) return false;
    nodes[i] = v;
  }
  const visited = new Uint8Array(255);
  const leaves = new Uint8Array(256);
  let visitedCount = 0;
  let leafCount = 0;
  const stack = new Uint16Array(256);
  let sp = 1;
  stack[0] = 510;
  while (sp > 0) {
    const cur = stack[--sp];
    if (cur < 256) {
      if (!leaves[cur]) {
        leaves[cur] = 1;
        leafCount++;
      }
      continue;
    }
    const idx = cur - 256;
    if (idx >= 255 || visited[idx]) return false;
    visited[idx] = 1;
    visitedCount++;
    if (sp + 2 > stack.length) return false;
    stack[sp++] = nodes[idx * 2];
    stack[sp++] = nodes[idx * 2 + 1];
  }
  return visitedCount === 255 && leafCount === 256;
}

function findHuffDicts(bin: Uint8Array, view: DataView, dgroupBase: number): [number, number] | null {
  const cands: number[] = [];
  const dgroupLen = bin.length - dgroupBase;
  const end = dgroupLen - 1020;
  for (let off = 0; off <= end; off += 2) {
    if (isCompleteHuffTree(view, dgroupBase + off)) {
      cands.push(off);
    }
  }
  if (cands.length < 2) return null;
  for (let i = 0; i < cands.length; i++) {
    for (let j = i + 1; j < cands.length; j++) {
      if (cands[j] - cands[i] === 0x400) {
        return [cands[i], cands[j]];
      }
    }
  }
  return [cands[0], cands[1]];
}

function findHighScoresAuthor(bin: Uint8Array, view: DataView, dgroupBase: number): string | null {
  let start = dgroupBase;
  while (true) {
    const pos = findBytes(bin, ID_SOFTWARE, start);
    if (pos < 0 || pos + 0x40 > bin.length) return null;
    if (view.getUint32(pos + 0x3a, true) === 10000) {
      let end = pos;
      while (end < pos + 0x3a && bin[end] !== 0) end++;
      let s = '';
      for (let i = pos; i < end; i++) s += String.fromCharCode(bin[i]);
      return s;
    }
    start = pos + 1;
  }
}

export function detectExeLayout(bin: Uint8Array): ExeLayout {
  if (bin.length < MIN_UNPACKED_IMAGE_LEN) {
    throw new Error(
      `Unsupported KEEN4 executable: expected unpacked Commander Keen 4 EGA load image (>= 0x${MIN_UNPACKED_IMAGE_LEN.toString(16)} bytes), got ${bin.length} bytes`,
    );
  }
  const view = new DataView(bin.buffer, bin.byteOffset, bin.byteLength);

  const dgroupBase = findDgroupBase(bin);
  if (dgroupBase < 0) {
    throw new Error('Unsupported KEEN4 executable: could not locate Commander Keen 4 EGA DGROUP signature');
  }

  const rndtableOffset = findBytes(bin, RND_PREFIX, 0, dgroupBase);
  if (rndtableOffset < 0) {
    throw new Error('Unsupported KEEN4 executable: could not locate Commander Keen 4 EGA rndtable');
  }

  const introHit = findBytes(bin, EPISODE_FOUR, 0, dgroupBase);
  const introStoryOffset = introHit >= 0 ? introHit : rndtableOffset + 0x10e;
  const levelNamesStart = findBytes(bin, SHADOWLANDS, 0, dgroupBase);
  if (levelNamesStart < 0) {
    throw new Error('Unsupported KEEN4 executable: could not locate Commander Keen 4 EGA level names');
  }
  const entryTextsStart = findBytes(bin, ENTRY_TEXT_0, 0, dgroupBase);
  if (entryTextsStart < 0) {
    throw new Error('Unsupported KEEN4 executable: could not locate Commander Keen 4 EGA entry texts');
  }
  const janitorStart = findBytes(bin, JANITOR_0, 0, dgroupBase);
  if (janitorStart < 0) {
    throw new Error('Unsupported KEEN4 executable: could not locate Commander Keen 4 EGA janitor text');
  }
  const janitorEnd = Math.min(janitorStart + 0x100, dgroupBase);

  const mapheadOffset = findMapheadOffset(bin, view, dgroupBase);
  if (mapheadOffset < 0) {
    throw new Error('Unsupported KEEN4 executable: could not locate Commander Keen 4 EGA MAPHEAD table');
  }

  const egahead = findEgahead(bin, mapheadOffset);
  if (!egahead) {
    throw new Error(
      'Unsupported KEEN4 executable: could not locate supported Commander Keen 4 EGA EGAHEAD table (expected 107 or 115 pics)',
    );
  }

  const audiohedOffset = findAudiohed(view, egahead.offset);
  if (audiohedOffset < 0) {
    throw new Error('Unsupported KEEN4 executable: could not locate Commander Keen 4 EGA AUDIOHED table');
  }

  const dicts = findHuffDicts(bin, view, dgroupBase);
  if (!dicts) {
    throw new Error('Unsupported KEEN4 executable: could not locate Commander Keen 4 EGA Huffman dictionaries');
  }

  const songMappingOffset = findBytes(bin, SONG_MAPPING_BYTES, dgroupBase);
  if (songMappingOffset < 0) {
    throw new Error('Unsupported KEEN4 executable: could not locate Commander Keen 4 EGA song mapping');
  }

  const author = findHighScoresAuthor(bin, view, dgroupBase);
  let edition: ExeEdition = 'other-ega';
  if (dgroupBase === 0x2f350 && egahead.rawPics === 115 && author === 'Id Software') {
    edition = 'gt-v1.4';
  } else if (dgroupBase === 0x2ee70 && egahead.rawPics === 115 && author === "Id Software - '91") {
    edition = 'apogee-v1.4';
  } else if (dgroupBase === 0x2dbf0 && egahead.rawPics === 107 && author === "Id Software - '91") {
    edition = 'apogee-v1.0';
  }

  return {
    edition,
    minImageLen: bin.length,
    dgroupBase,
    rndtableOffset,
    audiohedOffset,
    audiodictDgroup: dicts[0],
    egaheadOffset: egahead.offset,
    egadictDgroup: dicts[1],
    egaRawChunks: egahead.rawChunks,
    egaRawPics: egahead.rawPics,
    picGapAt: egahead.picGapAt,
    mapheadOffset,
    songMappingOffset,
    introStoryOffset,
    levelNamesRange: [levelNamesStart, levelNamesStart + 0x1b0],
    entryTextsRange: [entryTextsStart, entryTextsStart + 0x390],
    janitorRange: [janitorStart, janitorEnd],
  };
}
