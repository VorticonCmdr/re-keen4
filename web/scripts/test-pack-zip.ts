// Unit tests for src/player/packZip.ts, the root detection in packSources.ts
// and the folder poller in packFolder.ts.
// Run from web/: node --test scripts/test-pack-zip.ts   (Node >= 22.18 strips the types)
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { deflateRawSync } from 'node:zlib';
import {
  ZipError,
  buildStoredZip,
  crc32,
  readZipDirectory,
  readZipEntry,
  zipSource,
} from '../src/player/packZip.ts';
import {
  detectPackRoot,
  loadPackInto,
  packRelativePath,
  rerootListing,
  sourcePath,
  type PackSink,
} from '../src/player/packSources.ts';
import { FolderPoller, type FileStat, type PollDir, type PollEntry } from '../src/player/packFolder.ts';

// ---------------------------------------------------------------------------
// A zip builder independent of the code under test
// ---------------------------------------------------------------------------

interface TestEntry {
  path: string;
  data: Uint8Array;
  method?: 0 | 8 | 12;
  flags?: number;
  /** Declared uncompressed size (defaults to the real one). */
  declaredSize?: number;
}

function u16(n: number) {
  return [n & 0xff, (n >>> 8) & 0xff];
}
function u32(n: number) {
  return [n & 0xff, (n >>> 8) & 0xff, (n >>> 16) & 0xff, (n >>> 24) & 0xff];
}

function makeZip(entries: TestEntry[], opts: { zip64Locator?: boolean; comment?: string; countOverride?: number } = {}): Blob {
  const enc = new TextEncoder();
  const parts: Uint8Array[] = [];
  let pos = 0;
  const put = (a: number[] | Uint8Array) => {
    const u = a instanceof Uint8Array ? a : new Uint8Array(a);
    parts.push(u);
    pos += u.length;
  };
  const central: number[] = [];
  for (const e of entries) {
    const method = e.method ?? 0;
    const body = method === 8 ? new Uint8Array(deflateRawSync(e.data)) : e.data;
    const name = enc.encode(e.path);
    const crc = crc32(e.data);
    const size = e.declaredSize ?? e.data.length;
    const offset = pos;
    const flags = (e.flags ?? 0) | 0x0800;
    put([...u32(0x04034b50), ...u16(20), ...u16(flags), ...u16(method), ...u16(0), ...u16(0x5a21)]);
    put([...u32(crc), ...u32(body.length), ...u32(size), ...u16(name.length), ...u16(0), ...name]);
    put(body);
    central.push(...u32(0x02014b50), ...u16(20), ...u16(20), ...u16(flags), ...u16(method), ...u16(0), ...u16(0x5a21));
    central.push(...u32(crc), ...u32(body.length), ...u32(size), ...u16(name.length), ...u16(0), ...u16(0));
    central.push(...u16(0), ...u16(0), ...u32(0), ...u32(offset), ...name);
  }
  const cdOffset = pos;
  put(central);
  if (opts.zip64Locator) put([...u32(0x07064b50), ...u32(0), ...u32(0), ...u32(0), ...u32(1)]);
  const comment = enc.encode(opts.comment ?? '');
  const count = opts.countOverride ?? entries.length;
  put([...u32(0x06054b50), ...u16(0), ...u16(0), ...u16(count), ...u16(count)]);
  put([...u32(central.length), ...u32(cdOffset), ...u16(comment.length), ...comment]);
  return new Blob(parts as Uint8Array<ArrayBuffer>[]);
}

const bytes = (s: string) => new TextEncoder().encode(s);
const text = (b: Uint8Array) => new TextDecoder().decode(b);

/** Pseudo-random, poorly compressible data. */
function noise(n: number, seed = 1): Uint8Array {
  const out = new Uint8Array(n);
  let x = seed;
  for (let i = 0; i < n; i++) {
    x = (x * 1103515245 + 12345) >>> 0;
    out[i] = x >>> 24;
  }
  return out;
}

// ---------------------------------------------------------------------------
// Zip reader
// ---------------------------------------------------------------------------

test('reads stored and deflated entries', async () => {
  const png = noise(5000);
  const repetitive = bytes('abc'.repeat(4000));
  const zip = makeZip([
    { path: 'pack.json', data: bytes('{"format":1,"scale":4}') },
    { path: 'sprites/0130.png', data: png, method: 8 },
    { path: 'tile16.png', data: repetitive, method: 8 },
    { path: 'pics/', data: new Uint8Array(0) },
    { path: 'README.txt', data: bytes('hi') },
  ]);
  const dir = await readZipDirectory(zip);
  assert.deepEqual(
    dir.map((e) => [e.path, e.method, e.size]),
    [
      ['pack.json', 0, 22],
      ['sprites/0130.png', 8, 5000],
      ['tile16.png', 8, 12000],
    ],
  );
  assert.ok(dir[2].compressedSize < 200, 'deflate actually compressed');
  assert.equal(text(await readZipEntry(zip, dir[0])), '{"format":1,"scale":4}');
  assert.deepEqual(await readZipEntry(zip, dir[1]), png);
  assert.deepEqual(await readZipEntry(zip, dir[2]), repetitive);
});

test('finds the end record behind a zip comment', async () => {
  const zip = makeZip([{ path: 'pack.json', data: bytes('{}') }], { comment: 'x'.repeat(3000) });
  assert.equal((await readZipDirectory(zip)).length, 1);
});

test('rejects what is not a zip', async () => {
  await assert.rejects(readZipDirectory(new Blob([bytes('hello')])), ZipError);
  await assert.rejects(readZipDirectory(new Blob([noise(4000)])), /not a zip/);
});

test('rejects zip64 and encrypted entries with a clear message', async () => {
  const z64 = makeZip([{ path: 'pack.json', data: bytes('{}') }], { zip64Locator: true });
  await assert.rejects(readZipDirectory(z64), /zip64/);
  const z64count = makeZip([{ path: 'pack.json', data: bytes('{}') }], { countOverride: 0xffff });
  await assert.rejects(readZipDirectory(z64count), /zip64/);
  const enc = makeZip([{ path: 'sprites/0001.png', data: bytes('x'), flags: 1 }]);
  await assert.rejects(readZipDirectory(enc), /sprites\/0001\.png is encrypted/);
  // An encrypted file the pack never reads does not matter.
  const encOther = makeZip([{ path: 'notes.txt', data: bytes('x'), flags: 1 }]);
  assert.equal((await readZipDirectory(encOther)).length, 0);
  const bz = makeZip([{ path: 'tile8.png', data: bytes('x'), method: 12 }]);
  await assert.rejects(readZipDirectory(bz), /compression method 12/);
});

test('enforces the caps', async () => {
  const many = makeZip(Array.from({ length: 12 }, (_, i) => ({ path: `sprites/${i}.png`, data: bytes('x') })));
  await assert.rejects(readZipDirectory(many, { maxEntries: 10 }), /12 entries; at most 10/);
  assert.equal((await readZipDirectory(many, { maxEntries: 12 })).length, 12);

  const big = makeZip([{ path: 'tile16.png', data: new Uint8Array(3 * 1024 * 1024), method: 8 }]);
  await assert.rejects(readZipDirectory(big, { maxEntryBytes: 2 * 1024 * 1024 }), /3 MB uncompressed; at most 2 MB/);

  const total = makeZip([
    { path: 'tile16.png', data: new Uint8Array(2 * 1024 * 1024), method: 8 },
    { path: 'tile16m.png', data: new Uint8Array(2 * 1024 * 1024), method: 8 },
  ]);
  await assert.rejects(readZipDirectory(total, { maxTotalBytes: 3 * 1024 * 1024 }), /exceed 3 MB/);
  // The real limits are the documented ones.
  await assert.rejects(
    readZipDirectory(makeZip(Array.from({ length: 6001 }, (_, i) => ({ path: `x${i}`, data: new Uint8Array(0) })))),
    /6001 entries; at most 6000/,
  );
});

test('an entry that unpacks to more than declared is refused', async () => {
  const lying = makeZip([{ path: 'tile8.png', data: new Uint8Array(100_000), method: 8, declaredSize: 1000 }]);
  const [e] = await readZipDirectory(lying);
  await assert.rejects(readZipEntry(lying, e), /more than its declared size/);
});

test('a damaged entry fails its checksum', async () => {
  const zip = makeZip([{ path: 'tile8.png', data: bytes('hello world') }]);
  const raw = new Uint8Array(await zip.arrayBuffer());
  raw[30 + 'tile8.png'.length] ^= 0xff; // first data byte
  const bad = new Blob([raw]);
  const [e] = await readZipDirectory(bad);
  await assert.rejects(readZipEntry(bad, e), /checksum/);
});

// ---------------------------------------------------------------------------
// Root detection and a Finder-style zip end to end
// ---------------------------------------------------------------------------

test('detectPackRoot', () => {
  assert.deepEqual(detectPackRoot(['pack.json', 'tile16.png']), { root: '', hasManifest: true, recognised: true });
  assert.deepEqual(
    detectPackRoot(['My Pack/pack.json', 'My Pack/sprites/0001.png', '__MACOSX/My Pack/._pack.json']),
    { root: 'My Pack', hasManifest: true, recognised: true },
  );
  // Shallowest wins; depth 3 is too deep.
  assert.equal(detectPackRoot(['a/b/pack.json', 'a/pack.json']).root, 'a');
  assert.equal(detectPackRoot(['a/b/c/pack.json']).recognised, false);
  // Same depth: alphabetical.
  assert.equal(detectPackRoot(['z/pack.json', 'b/pack.json']).root, 'b');
  // No pack.json: a recognisable layout, scale inferred.
  assert.deepEqual(detectPackRoot(['w/inner/Sprites/0001.png', 'w/inner/README.txt']), {
    root: 'w/inner',
    hasManifest: false,
    recognised: true,
  });
  assert.deepEqual(detectPackRoot(['x/tile16m.png']), { root: 'x', hasManifest: false, recognised: true });
  assert.deepEqual(detectPackRoot(['photo.png', 'notes.txt']), { root: '', hasManifest: false, recognised: false });
  // _guides and dotfiles never count.
  assert.equal(detectPackRoot(['_guides/pack.json', '.hidden/pack.json']).recognised, false);
});

test('packRelativePath and rerootListing', () => {
  assert.equal(packRelativePath('P', 'P/sprites/0001.png'), 'sprites/0001.png');
  assert.equal(packRelativePath('P', 'P/pack.json'), 'pack.json');
  assert.equal(packRelativePath('P', 'Q/pack.json'), null);
  assert.equal(packRelativePath('P', 'P/_guides/tile16.png'), null);
  assert.equal(packRelativePath('P', 'P/extra/tile16.png'), null, 'no wrapper guessing below the root');
  assert.equal(packRelativePath('', 'Fonts/0.png'), 'Fonts/0.png');
  assert.equal(packRelativePath('P', 'P/Pictures/103.png'), 'Pictures/103.png', 'engine folder aliases');
  assert.equal(detectPackRoot(['w/sprite/0001.png']).root, 'w');
  assert.equal(sourcePath('P', 'pack.json'), 'P/pack.json');
  assert.equal(sourcePath('', 'pack.json'), 'pack.json');
  const l = rerootListing('n', [
    { path: 'P/pack.json', size: 1, mtimeMs: 5 },
    { path: 'P/tile8.png', size: 2, mtimeMs: 9 },
    { path: '__MACOSX/P/._tile8.png', size: 2, mtimeMs: 99 },
  ], 'P');
  assert.deepEqual(l, {
    name: 'n',
    mtimeMs: 9,
    files: [
      { path: 'pack.json', size: 1, mtimeMs: 5 },
      { path: 'tile8.png', size: 2, mtimeMs: 9 },
    ],
  });
});

function recordingSink(log: string[]): PackSink {
  return {
    begin: (m) => void log.push(`begin ${m}`),
    putFile: (p, b) => void log.push(`put ${p} ${b.length}`),
    commit: () => void log.push('commit'),
    abort: () => void log.push('abort'),
  };
}

test('a Finder-style wrapped zip loads re-rooted', async () => {
  const zip = makeZip([
    { path: 'example-4x/', data: new Uint8Array(0) },
    { path: 'example-4x/pack.json', data: bytes('{"scale":4}') },
    { path: 'example-4x/tile16.png', data: noise(300), method: 8 },
    { path: 'example-4x/sprites/0130.png', data: noise(40), method: 8 },
    { path: '__MACOSX/example-4x/._pack.json', data: bytes('junk') },
    { path: '__MACOSX/example-4x/sprites/._0130.png', data: bytes('junk') },
    { path: 'example-4x/.DS_Store', data: bytes('junk') },
  ]);
  const src = zipSource(zip, 'example-4x');
  const files = await src.list();
  const det = detectPackRoot(files.map((f) => f.path));
  assert.deepEqual(det, { root: 'example-4x', hasManifest: true, recognised: true });
  const listing = rerootListing(src.name, files, det.root);
  const log: string[] = [];
  await loadPackInto(recordingSink(log), listing, {
    fetchFile: (_p, path) => src.read(sourcePath(det.root, path)),
  });
  assert.deepEqual(log, ['begin {"scale":4}', 'put tile16.png 300', 'put sprites/0130.png 40', 'commit']);
});

// ---------------------------------------------------------------------------
// Stored-method writer
// ---------------------------------------------------------------------------

test('buildStoredZip round-trips through the reader', async () => {
  const inputs = [
    { path: 'Pack/pack.json', data: new Blob([bytes('{"scale":2}')]), mtimeMs: Date.UTC(2026, 0, 2, 3, 4, 6) },
    { path: 'Pack/sprites/0001_ünï.png', data: noise(1234, 7), mtimeMs: 0 },
    { path: 'Pack/tile8.png', data: new Uint8Array(0), mtimeMs: 1 },
  ];
  const zip = await buildStoredZip(inputs);
  assert.equal(zip.type, 'application/zip');
  const dir = await readZipDirectory(zip);
  assert.deepEqual(dir.map((e) => [e.path, e.method, e.size]), [
    ['Pack/pack.json', 0, 11],
    ['Pack/sprites/0001_ünï.png', 0, 1234],
    ['Pack/tile8.png', 0, 0],
  ]);
  assert.equal(text(await readZipEntry(zip, dir[0])), '{"scale":2}');
  assert.deepEqual(await readZipEntry(zip, dir[1]), noise(1234, 7));
  assert.equal((await readZipEntry(zip, dir[2])).length, 0);
  // DOS time keeps 2-second precision in local time.
  const d = new Date(dir[0].mtimeMs);
  const want = new Date(Date.UTC(2026, 0, 2, 3, 4, 6));
  assert.equal(d.getMinutes(), want.getMinutes());
  assert.equal(d.getSeconds(), want.getSeconds());
});

test('crc32 matches the reference value', () => {
  assert.equal(crc32(bytes('123456789')), 0xcbf43926);
  assert.equal(crc32(bytes('6789'), crc32(bytes('12345'))), 0xcbf43926);
});

// ---------------------------------------------------------------------------
// Folder poller change detection with a fake directory
// ---------------------------------------------------------------------------

class FakeDir implements PollDir {
  files = new Map<string, FileStat>();
  /** Paths that throw NotFoundError on stat although still enumerated. */
  vanishing = new Set<string>();
  stats: string[] = [];
  enumerations = 0;
  enumerateDelay = 0;

  set(path: string, size: number, lastModified: number) {
    this.files.set(path, { size, lastModified });
  }

  async enumerate(): Promise<Map<string, PollEntry>> {
    this.enumerations++;
    if (this.enumerateDelay) await new Promise((r) => setTimeout(r, this.enumerateDelay));
    const m = new Map<string, PollEntry>();
    for (const path of this.files.keys()) {
      m.set(path, {
        stat: async () => {
          this.stats.push(path);
          const st = this.files.get(path);
          if (!st || this.vanishing.has(path)) {
            const e = new Error('gone');
            e.name = 'NotFoundError';
            throw e;
          }
          return { ...st };
        },
      });
    }
    return m;
  }
}

function setup(n = 0, batch = 32) {
  const dir = new FakeDir();
  dir.set('P/pack.json', 10, 1);
  dir.set('P/tile16.png', 100, 1);
  for (let i = 0; i < n; i++) dir.set(`P/sprites/${String(i).padStart(4, '0')}.png`, 5, 1);
  const events: string[] = [];
  const poller = new FolderPoller(dir, (ch) => events.push(...ch.map((c) => `${c.kind} ${c.path}`)), {
    batch,
    isHot: (p) => p.startsWith('P/') && !p.slice(2).includes('/'),
  });
  poller.seed([...dir.files].map(([path, st]) => ({ path, size: st.size, mtimeMs: st.lastModified })));
  return { dir, events, poller };
}

test('poller: nothing changes, nothing is reported', async () => {
  const { events, poller } = setup(3);
  await poller.scan();
  await poller.scan();
  assert.deepEqual(events, []);
});

test('poller: a change counts once it is the same on two consecutive polls', async () => {
  const { dir, events, poller } = setup();
  dir.set('P/tile16.png', 120, 2); // editor starts writing
  await poller.scan();
  assert.deepEqual(events, [], 'first sighting is only a candidate');
  dir.set('P/tile16.png', 150, 3); // still writing
  await poller.scan();
  assert.deepEqual(events, [], 'changed again: still a candidate');
  await poller.scan();
  assert.deepEqual(events, ['change P/tile16.png']);
  await poller.scan();
  assert.deepEqual(events, ['change P/tile16.png'], 'reported once');
});

test('poller: a change back to the accepted state is not reported', async () => {
  const { dir, events, poller } = setup();
  dir.set('P/pack.json', 11, 2);
  await poller.scan();
  dir.set('P/pack.json', 10, 1);
  await poller.scan();
  await poller.scan();
  assert.deepEqual(events, []);
});

test('poller: additions need two polls, removals are immediate', async () => {
  const { dir, events, poller } = setup(2);
  dir.set('P/pics/103.png', 7, 9);
  dir.files.delete('P/sprites/0000.png');
  await poller.scan();
  assert.deepEqual(events, ['unlink P/sprites/0000.png']);
  await poller.scan();
  assert.deepEqual(events, ['unlink P/sprites/0000.png', 'add P/pics/103.png']);
});

test('poller: NotFoundError on stat counts as removal', async () => {
  const { dir, events, poller } = setup();
  dir.vanishing.add('P/pack.json');
  await poller.scan();
  assert.deepEqual(events, ['unlink P/pack.json']);
});

test('poller: hot files every scan, the rest round-robin in batches', async () => {
  const { dir, poller } = setup(10, 4);
  dir.stats = [];
  await poller.scan();
  assert.deepEqual(dir.stats, [
    'P/pack.json',
    'P/tile16.png',
    'P/sprites/0000.png',
    'P/sprites/0001.png',
    'P/sprites/0002.png',
    'P/sprites/0003.png',
  ]);
  dir.stats = [];
  await poller.scan();
  assert.deepEqual(dir.stats.slice(2), ['P/sprites/0004.png', 'P/sprites/0005.png', 'P/sprites/0006.png', 'P/sprites/0007.png']);
  dir.stats = [];
  await poller.scan();
  assert.deepEqual(dir.stats.slice(2), ['P/sprites/0008.png', 'P/sprites/0009.png', 'P/sprites/0000.png', 'P/sprites/0001.png']);
});

test('poller: a cold file with a pending change is polled every scan until accepted', async () => {
  const { dir, events, poller } = setup(10, 4);
  dir.set('P/sprites/0001.png', 6, 2);
  await poller.scan(); // batch 0..3 sees it: candidate
  dir.stats = [];
  await poller.scan(); // batch 4..7, plus the candidate
  assert.ok(dir.stats.includes('P/sprites/0001.png'));
  assert.deepEqual(events, ['change P/sprites/0001.png']);
});

test('poller: scans never overlap; a request during a scan runs once afterwards', async () => {
  const { dir, poller } = setup();
  dir.enumerateDelay = 20;
  const a = poller.scan();
  const b = poller.scan();
  const c = poller.scan();
  assert.equal(poller.busy, true);
  await Promise.all([a, b, c]);
  assert.equal(dir.enumerations, 2);
  assert.equal(poller.busy, false);
});
