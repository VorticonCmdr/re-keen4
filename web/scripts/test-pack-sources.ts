// Unit tests for src/player/packSources.ts.
// Run from web/: node --test scripts/test-pack-sources.ts   (Node >= 22.18 strips the types)
import { test } from 'node:test';
import assert from 'node:assert/strict';
import {
  loadPackInto,
  normalisePackPath,
  onDevPackChanged,
  orderPackFiles,
  type PackFile,
  type PackListing,
  type PackSink,
} from '../src/player/packSources.ts';

const f = (path: string): PackFile => ({ path, size: 1, mtimeMs: 0 });

test('normalisePackPath canonicalises and filters', () => {
  assert.equal(normalisePackPath('pack.json'), 'pack.json');
  assert.equal(normalisePackPath('Pack.JSON'), 'pack.json');
  assert.equal(normalisePackPath('Sprites\\0130_Run1.PNG'), 'sprites/0130_Run1.png');
  assert.equal(normalisePackPath('MyPack/Sprites/0130.png'), 'sprites/0130.png');
  assert.equal(normalisePackPath('MyPack/pack.json'), 'pack.json');
  assert.equal(normalisePackPath('MyPack/Tile16.PNG'), 'tile16.png');
  assert.equal(normalisePackPath('TILE16M.png'), 'tile16m.png');
  assert.equal(normalisePackPath('/fonts/0.png'), 'fonts/0.png');
  assert.equal(normalisePackPath('.DS_Store'), null);
  assert.equal(normalisePackPath('sprites/._0130.png'), null);
  assert.equal(normalisePackPath('_guides/tile16.png'), null);
  assert.equal(normalisePackPath('__MACOSX/sprites/0130.png'), null);
  assert.equal(normalisePackPath('README.txt'), null);
  assert.equal(normalisePackPath('index.csv'), null);
  assert.equal(normalisePackPath('sprites/../x.png'), null);
  assert.equal(normalisePackPath(''), null);
});

test('orderPackFiles puts the first screen first', () => {
  const out = orderPackFiles([
    f('pics/103.png'),
    f('sprites/0130.png'),
    f('tile16/0005.png'),
    f('README.txt'),
    f('tile16.png'),
    f('fonts/0.png'),
    f('picm/0.png'),
    f('pack.json'),
    f('_guides/a.png'),
  ]).map((x) => x.path);
  assert.deepEqual(out, [
    'pack.json',
    'fonts/0.png',
    'tile16.png',
    'tile16/0005.png',
    'sprites/0130.png',
    'picm/0.png',
    'pics/103.png',
  ]);
});

test('onDevPackChanged is a no-op outside the dev server', () => {
  const off = onDevPackChanged(() => {});
  assert.equal(typeof off, 'function');
  off();
});

function recordingSink(log: string[]): PackSink {
  return {
    begin: (m) => void log.push(`begin ${m}`),
    putFile: async (p, b) => void log.push(`put ${p} ${b.length}`),
    commit: () => {
      log.push('commit');
      return 'ok';
    },
    abort: () => void log.push('abort'),
  };
}

const listing: PackListing = {
  name: 't',
  mtimeMs: 0,
  files: ['sprites/0001.png', 'pack.json', 'Tile16.png', 'pics/0.png', 'sprites/0002.png', 'x.txt'].map(f),
};

test('loadPackInto delivers in order with bounded parallel fetches', async () => {
  const log: string[] = [];
  let inFlight = 0;
  let maxInFlight = 0;
  const progress: number[] = [];
  const result = await loadPackInto(recordingSink(log), listing, {
    concurrency: 2,
    fetchFile: async (pack, path) => {
      assert.equal(pack, 't');
      inFlight++;
      maxInFlight = Math.max(maxInFlight, inFlight);
      // Later files finish sooner, to prove delivery order is kept.
      await new Promise((r) => setTimeout(r, path.includes('0001') ? 15 : 1));
      inFlight--;
      return path === 'pack.json' ? new TextEncoder().encode('{"format":1}') : new Uint8Array(path.length);
    },
    onProgress: (done) => progress.push(done),
  });
  assert.equal(result, 'ok');
  assert.ok(maxInFlight <= 2, `maxInFlight ${maxInFlight}`);
  assert.deepEqual(log, [
    'begin {"format":1}',
    'put tile16.png 10',
    'put sprites/0001.png 16',
    'put sprites/0002.png 16',
    'put pics/0.png 10',
    'commit',
  ]);
  assert.deepEqual(progress, [0, 1, 2, 3, 4, 5]);
});

test('loadPackInto skips failed files and reports them', async () => {
  const log: string[] = [];
  const failed: string[] = [];
  await loadPackInto(recordingSink(log), listing, {
    fetchFile: async (_p, path) => {
      if (path === 'pics/0.png') throw new Error('gone');
      return new Uint8Array(1);
    },
    onFileError: (p) => failed.push(p),
  });
  assert.deepEqual(failed, ['pics/0.png']);
  assert.equal(log.at(-1), 'commit');
  assert.ok(!log.includes('put pics/0.png 1'));
});

test('loadPackInto aborts the sink when cancelled', async () => {
  const log: string[] = [];
  const ac = new AbortController();
  const p = loadPackInto(recordingSink(log), listing, {
    signal: ac.signal,
    fetchFile: async () => new Uint8Array(1),
    onProgress: (done) => {
      if (done === 2) ac.abort();
    },
  });
  await assert.rejects(p, (e: Error) => e.name === 'AbortError');
  assert.equal(log.at(-1), 'abort');
  assert.ok(!log.includes('commit'));
});

test('loadPackInto without pack.json begins with an empty manifest', async () => {
  const log: string[] = [];
  await loadPackInto(recordingSink(log), { name: 'n', mtimeMs: 0, files: [f('tile8.png')] }, {
    fetchFile: async () => new Uint8Array(3),
  });
  assert.deepEqual(log, ['begin {}', 'put tile8.png 3', 'commit']);
});
