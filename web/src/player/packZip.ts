/**
 * A small, dependency-free zip reader and stored-method writer for HD packs.
 *
 * The reader parses the end-of-central-directory record and the central
 * directory from a Blob, then reads one entry at a time with blob.slice:
 * stored entries directly, deflated ones through DecompressionStream
 * ('deflate-raw'). Zip64 archives and encrypted entries are refused with a
 * message that says so. Framework-free, so node --test can load it.
 */
import type { PackFile, PackSource } from './packSources.ts';
import { normalisePackPath } from './packSources.ts';

export const ZIP_MAX_ENTRIES = 6000;
export const ZIP_MAX_ENTRY_BYTES = 64 * 1024 * 1024;
export const ZIP_MAX_TOTAL_BYTES = 512 * 1024 * 1024;

export interface ZipLimits {
  maxEntries: number;
  maxEntryBytes: number;
  maxTotalBytes: number;
}

const DEFAULT_LIMITS: ZipLimits = {
  maxEntries: ZIP_MAX_ENTRIES,
  maxEntryBytes: ZIP_MAX_ENTRY_BYTES,
  maxTotalBytes: ZIP_MAX_TOTAL_BYTES,
};

export interface ZipEntry {
  path: string;
  method: number;
  compressedSize: number;
  size: number;
  crc32: number;
  localHeaderOffset: number;
  mtimeMs: number;
}

export class ZipError extends Error {
  constructor(message: string) {
    super(message);
    this.name = 'ZipError';
  }
}

const SIG_EOCD = 0x06054b50;
const SIG_ZIP64_LOCATOR = 0x07064b50;
const SIG_CENTRAL = 0x02014b50;
const SIG_LOCAL = 0x04034b50;
const EOCD_MIN = 22;
const MAX_COMMENT = 0xffff;

// ---------------------------------------------------------------------------
// CRC-32 (IEEE)
// ---------------------------------------------------------------------------

let crcTable: Uint32Array | null = null;

function table(): Uint32Array {
  if (crcTable) return crcTable;
  const t = new Uint32Array(256);
  for (let n = 0; n < 256; n++) {
    let c = n;
    for (let k = 0; k < 8; k++) c = c & 1 ? 0xedb88320 ^ (c >>> 1) : c >>> 1;
    t[n] = c >>> 0;
  }
  crcTable = t;
  return t;
}

/** CRC-32 of `data`, continuing from `crc` (pass the previous result to chain). */
export function crc32(data: Uint8Array, crc = 0): number {
  const t = table();
  let c = (crc ^ 0xffffffff) >>> 0;
  for (let i = 0; i < data.length; i++) c = t[(c ^ data[i]) & 0xff] ^ (c >>> 8);
  return (c ^ 0xffffffff) >>> 0;
}

// ---------------------------------------------------------------------------
// DOS date/time
// ---------------------------------------------------------------------------

function dosToMs(time: number, date: number): number {
  const year = ((date >> 9) & 0x7f) + 1980;
  const month = ((date >> 5) & 0x0f) - 1;
  const day = date & 0x1f;
  const ms = new Date(year, month, day || 1, (time >> 11) & 0x1f, (time >> 5) & 0x3f, (time & 0x1f) * 2).getTime();
  return Number.isFinite(ms) ? ms : 0;
}

function msToDos(ms: number): { time: number; date: number } {
  const d = new Date(Number.isFinite(ms) && ms > 0 ? ms : Date.now());
  const year = Math.min(2107, Math.max(1980, d.getFullYear()));
  return {
    time: (d.getHours() << 11) | (d.getMinutes() << 5) | (d.getSeconds() >> 1),
    date: ((year - 1980) << 9) | ((d.getMonth() + 1) << 5) | d.getDate(),
  };
}

// ---------------------------------------------------------------------------
// Reader
// ---------------------------------------------------------------------------

async function sliceBytes(blob: Blob, start: number, end: number): Promise<Uint8Array> {
  return new Uint8Array(await blob.slice(start, end).arrayBuffer());
}

const utf8 = new TextDecoder('utf-8');

function fmtMb(n: number): string {
  return `${Math.round(n / (1024 * 1024))} MB`;
}

/** True for entries a pack load reads (pack.json and PNGs that are not ignored). */
function packRelevant(path: string): boolean {
  return normalisePackPath(path) !== null;
}

/**
 * Parses the central directory of a zip. Throws ZipError for a file that is
 * not a zip, a zip64 archive, an encrypted or unsupported pack entry, and when
 * a cap is exceeded (entry count over all entries; sizes over the entries a
 * pack load would read).
 */
export async function readZipDirectory(blob: Blob, limits: Partial<ZipLimits> = {}): Promise<ZipEntry[]> {
  const lim = { ...DEFAULT_LIMITS, ...limits };
  if (blob.size < EOCD_MIN) throw new ZipError('This is not a zip file (too small).');
  const tailStart = Math.max(0, blob.size - EOCD_MIN - MAX_COMMENT);
  const tail = await sliceBytes(blob, tailStart, blob.size);
  const tv = new DataView(tail.buffer, tail.byteOffset, tail.byteLength);
  let eocd = -1;
  for (let i = tail.length - EOCD_MIN; i >= 0; i--) {
    if (tv.getUint32(i, true) === SIG_EOCD) {
      const commentLen = tv.getUint16(i + 20, true);
      if (i + EOCD_MIN + commentLen <= tail.length) {
        eocd = i;
        break;
      }
    }
  }
  if (eocd < 0) throw new ZipError('This is not a zip file (no end-of-central-directory record).');
  const zip64Refusal =
    'This zip uses the zip64 format, which is not supported. Zip the pack again without zip64 (it is only needed above 4 GB or 65535 files).';
  if (eocd >= 20 && tv.getUint32(eocd - 20, true) === SIG_ZIP64_LOCATOR) throw new ZipError(zip64Refusal);

  const disk = tv.getUint16(eocd + 4, true);
  const cdDisk = tv.getUint16(eocd + 6, true);
  const count = tv.getUint16(eocd + 10, true);
  const cdSize = tv.getUint32(eocd + 12, true);
  const cdOffset = tv.getUint32(eocd + 16, true);
  if (count === 0xffff || cdSize === 0xffffffff || cdOffset === 0xffffffff) throw new ZipError(zip64Refusal);
  if (disk !== 0 || cdDisk !== 0) throw new ZipError('Multi-part (split) zip archives are not supported.');
  if (count > lim.maxEntries) {
    throw new ZipError(`This zip has ${count} entries; at most ${lim.maxEntries} are allowed.`);
  }
  if (cdOffset + cdSize > blob.size) throw new ZipError('This zip is damaged (central directory out of range).');

  const cd = await sliceBytes(blob, cdOffset, cdOffset + cdSize);
  const v = new DataView(cd.buffer, cd.byteOffset, cd.byteLength);
  const entries: ZipEntry[] = [];
  let p = 0;
  let total = 0;
  for (let i = 0; i < count; i++) {
    if (p + 46 > cd.length || v.getUint32(p, true) !== SIG_CENTRAL) {
      throw new ZipError('This zip is damaged (bad central directory entry).');
    }
    const flags = v.getUint16(p + 8, true);
    const method = v.getUint16(p + 10, true);
    const time = v.getUint16(p + 12, true);
    const date = v.getUint16(p + 14, true);
    const crc = v.getUint32(p + 16, true);
    const csize = v.getUint32(p + 20, true);
    const usize = v.getUint32(p + 24, true);
    const nameLen = v.getUint16(p + 28, true);
    const extraLen = v.getUint16(p + 30, true);
    const commentLen = v.getUint16(p + 32, true);
    const localOffset = v.getUint32(p + 42, true);
    if (p + 46 + nameLen > cd.length) throw new ZipError('This zip is damaged (name out of range).');
    const path = utf8.decode(cd.subarray(p + 46, p + 46 + nameLen));
    p += 46 + nameLen + extraLen + commentLen;
    if (path.endsWith('/')) continue; // a folder entry
    if (csize === 0xffffffff || usize === 0xffffffff || localOffset === 0xffffffff) {
      throw new ZipError(zip64Refusal);
    }
    if (!packRelevant(path)) continue;
    if (flags & 0x0001) {
      throw new ZipError(`${path} is encrypted; encrypted zip entries are not supported. Zip the pack without a password.`);
    }
    if (method !== 0 && method !== 8) {
      throw new ZipError(
        `${path} uses compression method ${method}; only stored and deflated entries are supported.`,
      );
    }
    if (usize > lim.maxEntryBytes) {
      throw new ZipError(`${path} is ${fmtMb(usize)} uncompressed; at most ${fmtMb(lim.maxEntryBytes)} per file is allowed.`);
    }
    total += usize;
    if (total > lim.maxTotalBytes) {
      throw new ZipError(`The pack files in this zip exceed ${fmtMb(lim.maxTotalBytes)} uncompressed.`);
    }
    entries.push({
      path,
      method,
      compressedSize: csize,
      size: usize,
      crc32: crc,
      localHeaderOffset: localOffset,
      mtimeMs: dosToMs(time, date),
    });
  }
  return entries;
}

/** Reads one entry's bytes; checks the size and the CRC. */
export async function readZipEntry(blob: Blob, e: ZipEntry, signal?: AbortSignal): Promise<Uint8Array> {
  const head = await sliceBytes(blob, e.localHeaderOffset, e.localHeaderOffset + 30);
  const hv = new DataView(head.buffer, head.byteOffset, head.byteLength);
  if (head.length < 30 || hv.getUint32(0, true) !== SIG_LOCAL) {
    throw new ZipError(`${e.path}: damaged zip entry (bad local header).`);
  }
  const start = e.localHeaderOffset + 30 + hv.getUint16(26, true) + hv.getUint16(28, true);
  const end = start + e.compressedSize;
  if (end > blob.size) throw new ZipError(`${e.path}: damaged zip entry (data out of range).`);

  let out: Uint8Array;
  if (e.method === 0) {
    out = await sliceBytes(blob, start, end);
  } else {
    if (typeof DecompressionStream === 'undefined') {
      throw new ZipError('This browser cannot unpack deflated zip entries (no DecompressionStream).');
    }
    const stream = blob.slice(start, end).stream().pipeThrough(new DecompressionStream('deflate-raw'));
    const reader = stream.getReader();
    out = new Uint8Array(e.size);
    let n = 0;
    try {
      for (;;) {
        if (signal?.aborted) throw new DOMException('aborted', 'AbortError');
        const { done, value } = await reader.read();
        if (done) break;
        // Never trust the declared size: stop as soon as the output exceeds it.
        if (n + value.length > e.size) throw new ZipError(`${e.path}: unpacks to more than its declared size.`);
        out.set(value, n);
        n += value.length;
      }
    } catch (err) {
      void reader.cancel().catch(() => {});
      if (err instanceof ZipError || (err instanceof Error && err.name === 'AbortError')) throw err;
      throw new ZipError(`${e.path}: could not be unpacked (${err instanceof Error ? err.message : String(err)}).`);
    }
    if (n !== e.size) throw new ZipError(`${e.path}: unpacked to ${n} bytes, expected ${e.size}.`);
  }
  if (out.length !== e.size) throw new ZipError(`${e.path}: size mismatch.`);
  if (crc32(out) !== e.crc32) throw new ZipError(`${e.path}: checksum mismatch (the zip is damaged).`);
  return out;
}

/** Name for a zip source: the file name without .zip. */
export function zipDisplayName(fileName: string): string {
  return fileName.replace(/\.zip$/i, '') || fileName;
}

/**
 * A pack source over a zip Blob. The central directory is read once, on the
 * first list(); entries are unpacked one at a time on read().
 */
export function zipSource(blob: Blob, name: string, kind: 'zip' | 'files' = 'zip', limits?: Partial<ZipLimits>): PackSource {
  let dir: Promise<Map<string, ZipEntry>> | null = null;
  const directory = () => {
    dir ??= readZipDirectory(blob, limits).then((list) => new Map(list.map((e) => [e.path, e])));
    return dir;
  };
  return {
    kind,
    name,
    async list(): Promise<PackFile[]> {
      const m = await directory();
      return [...m.values()].map((e) => ({ path: e.path, size: e.size, mtimeMs: e.mtimeMs }));
    },
    async read(path, signal) {
      const e = (await directory()).get(path);
      if (!e) throw new ZipError(`${path} is not in the zip.`);
      return readZipEntry(blob, e, signal);
    },
  };
}

// ---------------------------------------------------------------------------
// Writer (stored method, used to keep a picked folder across reloads)
// ---------------------------------------------------------------------------

export interface ZipInput {
  path: string;
  data: Blob | Uint8Array;
  mtimeMs: number;
}

const utf8Enc = new TextEncoder();

/**
 * Builds a stored-method (uncompressed) zip. Reads one input at a time for its
 * CRC; the returned Blob refers to the inputs instead of copying them.
 */
export async function buildStoredZip(inputs: readonly ZipInput[]): Promise<Blob> {
  const parts: BlobPart[] = [];
  const central: Uint8Array[] = [];
  let offset = 0;
  for (const inp of inputs) {
    const bytes = inp.data instanceof Uint8Array ? inp.data : new Uint8Array(await inp.data.arrayBuffer());
    const crc = crc32(bytes);
    const name = utf8Enc.encode(inp.path);
    const { time, date } = msToDos(inp.mtimeMs);
    if (offset + 30 + name.length + bytes.length > 0xfffffffe) {
      throw new ZipError('The folder is too large to keep (over 4 GB).');
    }

    const local = new Uint8Array(30 + name.length);
    const lv = new DataView(local.buffer);
    lv.setUint32(0, SIG_LOCAL, true);
    lv.setUint16(4, 20, true);
    lv.setUint16(6, 0x0800, true); // UTF-8 names
    lv.setUint16(8, 0, true);
    lv.setUint16(10, time, true);
    lv.setUint16(12, date, true);
    lv.setUint32(14, crc, true);
    lv.setUint32(18, bytes.length, true);
    lv.setUint32(22, bytes.length, true);
    lv.setUint16(26, name.length, true);
    lv.setUint16(28, 0, true);
    local.set(name, 30);

    const c = new Uint8Array(46 + name.length);
    const cv = new DataView(c.buffer);
    cv.setUint32(0, SIG_CENTRAL, true);
    cv.setUint16(4, 20, true);
    cv.setUint16(6, 20, true);
    cv.setUint16(8, 0x0800, true);
    cv.setUint16(10, 0, true);
    cv.setUint16(12, time, true);
    cv.setUint16(14, date, true);
    cv.setUint32(16, crc, true);
    cv.setUint32(20, bytes.length, true);
    cv.setUint32(24, bytes.length, true);
    cv.setUint16(28, name.length, true);
    cv.setUint32(42, offset, true);
    c.set(name, 46);
    central.push(c);

    parts.push(local as Uint8Array<ArrayBuffer>, (inp.data instanceof Uint8Array ? bytes : inp.data) as BlobPart);
    offset += local.length + bytes.length;
  }
  if (central.length > 0xfffe) throw new ZipError('Too many files to keep (over 65534).');
  const cdSize = central.reduce((n, c) => n + c.length, 0);
  const eocd = new Uint8Array(EOCD_MIN);
  const ev = new DataView(eocd.buffer);
  ev.setUint32(0, SIG_EOCD, true);
  ev.setUint16(8, central.length, true);
  ev.setUint16(10, central.length, true);
  ev.setUint32(12, cdSize, true);
  ev.setUint32(16, offset, true);
  return new Blob([...parts, ...(central as Uint8Array<ArrayBuffer>[]), eocd], { type: 'application/zip' });
}
