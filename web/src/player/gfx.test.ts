// Plain assertions for the pure graphics helpers. Run: node src/player/gfx.test.ts
import {
  DEFAULT_GFX_SETTINGS,
  LS_GFX,
  baseName,
  choosePack,
  countSeverities,
  cycleMode,
  describeChange,
  formatMegabytes,
  formatMessagesForCopy,
  formatMs,
  frameIntervalLevel,
  frameTimeLevel,
  groupMessages,
  isDecodeFailure,
  mergeFileMessages,
  nextModeForToggle,
  parseHdPick,
  packLabel,
  percentOf,
  pickItemLabel,
  sheetCellLabel,
  type HdMessage,
  parseGfxState,
  parseHdResult,
  readGfxLs,
  sanitizeGfxSettings,
  splitKeyStep,
  splitValueText,
  toggleSplit,
  writeGfxLs,
} from './gfx.ts';

let failures = 0;
function eq(actual: unknown, expected: unknown, what: string) {
  const a = JSON.stringify(actual);
  const e = JSON.stringify(expected);
  if (a !== e) {
    failures++;
    console.error(`FAIL ${what}: got ${a}, expected ${e}`);
  }
}

// F2 / Shift+F2
eq(nextModeForToggle('ega'), 'hd', 'toggle ega');
eq(nextModeForToggle('hd'), 'ega', 'toggle hd');
eq(nextModeForToggle('split'), 'hd', 'toggle split');
eq(toggleSplit('ega', 'ega'), 'split', 'split from ega');
eq(toggleSplit('hd', 'ega'), 'split', 'split from hd');
eq(toggleSplit('split', 'ega'), 'ega', 'leave split to ega');
eq(toggleSplit('split', 'hd'), 'hd', 'leave split to hd');
eq(toggleSplit('split', 'split'), 'hd', 'leave split without previous');
eq(cycleMode('ega'), 'hd', 'cycle ega');
eq(cycleMode('hd'), 'split', 'cycle hd');
eq(cycleMode('split'), 'ega', 'cycle split');

// Settings sanitiser
eq(sanitizeGfxSettings(null), DEFAULT_GFX_SETTINGS, 'null settings');
eq(sanitizeGfxSettings([1, 2]), DEFAULT_GFX_SETTINGS, 'array settings');
eq(
  sanitizeGfxSettings({
    mode: 'split',
    split: 1.7,
    highlightFallbacks: true,
    selectedPack: 'example',
    packSource: 'zip',
    seenFirstPack: true,
    dockOpen: true,
  }),
  {
    mode: 'split',
    split: 1,
    highlightFallbacks: true,
    selectedPack: 'example',
    packSource: 'zip',
    seenFirstPack: true,
    dockOpen: true,
  },
  'valid settings, split clamped',
);
eq(
  sanitizeGfxSettings({
    mode: 'vga',
    split: 'x',
    highlightFallbacks: 1,
    selectedPack: '',
    packSource: 'ftp',
    dockOpen: 'yes',
  }),
  DEFAULT_GFX_SETTINGS,
  'garbage settings',
);
eq(sanitizeGfxSettings({ split: Number.NaN }).split, 0.5, 'NaN split');

// Storage round trip
const mem = new Map<string, string>();
const store = {
  getItem: (k: string) => mem.get(k) ?? null,
  setItem: (k: string, v: string) => void mem.set(k, v),
};
eq(readGfxLs(store), DEFAULT_GFX_SETTINGS, 'empty storage');
const saved = { ...DEFAULT_GFX_SETTINGS, mode: 'hd' as const, split: 0.25 };
eq(writeGfxLs(saved, store), true, 'write ok');
eq(readGfxLs(store), saved, 'round trip');
mem.set(LS_GFX, '{not json');
eq(readGfxLs(store), DEFAULT_GFX_SETTINGS, 'corrupt storage');
eq(readGfxLs(null), DEFAULT_GFX_SETTINGS, 'no storage');
eq(
  writeGfxLs(saved, {
    setItem: () => {
      throw new Error('quota');
    },
  }),
  false,
  'write failure',
);

// Engine JSON
eq(parseGfxState(''), null, 'empty state');
eq(parseGfxState('{}'), null, 'no mode');
eq(parseGfxState('nope'), null, 'bad json');
eq(
  parseGfxState(
    '{"mode":"ega","requestedMode":"hd","packLoaded":false,"packName":null,"scale":4,' +
      '"frame":{"x":10,"y":0,"w":640,"h":400},"dividerX":330,"renderMs":1.5,"copyMs":0.5,' +
      '"frameMs":16.7,"hdBytes":123}',
  ),
  {
    mode: 'ega',
    requestedMode: 'hd',
    packLoaded: false,
    packName: null,
    scale: 4,
    frame: { x: 10, y: 0, w: 640, h: 400 },
    dividerX: 330,
    renderMs: 1.5,
    copyMs: 0.5,
    frameMs: 16.7,
    hdBytes: 123,
  },
  'full state',
);
eq(parseHdResult(null), { messages: [] }, 'null result');
eq(
  parseHdResult('{"messages":[{"severity":"error","code":"size","file":"a.png","text":"t"},7],"scale":4}'),
  { messages: [{ severity: 'error', code: 'size', file: 'a.png', text: 't' }], scale: 4 },
  'result with junk message',
);

// Slider helpers
eq(splitValueText(0.4), 'EGA 40 %, HD 60 %', 'value text');
eq(splitValueText(2), 'EGA 100 %, HD 0 %', 'value text clamped');
eq(splitKeyStep(640, 800, 320), 2 / 800, 'one logical px');
eq(splitKeyStep(640, 800, null), 0.01, 'fallback 1 %');

eq(sanitizeGfxSettings({ mode: 'hd' }).dockOpen, false, 'dockOpen defaults to closed');

// Pack choice: selected if present, else newest
const packs = [
  { name: 'a', mtimeMs: 10 },
  { name: 'b', mtimeMs: 30 },
  { name: 'c', mtimeMs: 20 },
];
eq(choosePack(packs, 'c')?.name, 'c', 'selected pack present');
eq(choosePack(packs, 'gone')?.name, 'b', 'selected pack missing: newest');
eq(choosePack(packs, null)?.name, 'b', 'no selection: newest');
eq(choosePack([], 'a'), null, 'no packs');
eq(
  choosePack([{ name: 'x', mtimeMs: 5 }, { name: 'y', mtimeMs: 5 }], null)?.name,
  'x',
  'tie: first listed',
);

// Message grouping
const msg = (severity: HdMessage['severity'], code: string, file: string, text = 't'): HdMessage => ({
  severity,
  code,
  file,
  text,
});
const msgs = [
  msg('info', 'not_replaceable', 'fonts/2.png'),
  msg('warning', 'unused', 'x.png'),
  msg('error', 'size', 'tile16.png'),
  msg('warning', 'unused', 'y.png'),
  msg('info', 'unused', 'z.png'),
  msg('warning', 'alpha', 'tile16m.png'),
];
const groups = groupMessages(msgs);
eq(
  groups.map((g) => [g.code, g.severity, g.count]),
  [
    ['size', 'error', 1],
    ['unused', 'warning', 3],
    ['alpha', 'warning', 1],
    ['not_replaceable', 'info', 1],
  ],
  'group order: severity, count, code',
);
eq(groups[1].counts, { error: 0, warning: 2, info: 1 }, 'per-severity counts in a group');
eq(
  groups[1].messages.map((m) => m.file),
  ['x.png', 'y.png', 'z.png'],
  'messages keep order in a group',
);
eq(groupMessages([]), [], 'no messages');
eq(countSeverities(msgs), { error: 1, warning: 3, info: 2 }, 'severity totals');
eq(
  formatMessagesForCopy([msg('info', 'a', '', 'hello'), msg('error', 'b', 'f.png', 'bad')]),
  '[error] b f.png: bad\n[info] a: hello',
  'copy text',
);

// Live-reload message merge
eq(
  mergeFileMessages(
    [msg('error', 'size', 'a.png'), msg('warning', 'x', 'b.png')],
    'a.png',
    [msg('warning', 'alpha', 'a.png')],
  ),
  [msg('warning', 'x', 'b.png'), msg('warning', 'alpha', 'a.png')],
  'file messages replaced',
);
eq(mergeFileMessages([msg('error', 'size', 'a.png')], 'a.png', []), [], 'file fixed: messages gone');
eq(
  mergeFileMessages([msg('warning', 'x', 'b.png')], 'a.png', [msg('warning', 'x', 'b.png')]),
  [msg('warning', 'x', 'b.png')],
  'no duplicate for other files',
);
eq(isDecodeFailure([msg('error', 'png_decode', 'a.png')], 'a.png'), true, 'decode failure');
eq(isDecodeFailure([msg('error', 'size', 'a.png')], 'a.png'), false, 'size error is not retried');
eq(isDecodeFailure([msg('warning', 'decode', 'a.png')], 'a.png'), false, 'warning is not retried');
eq(isDecodeFailure([msg('error', 'decode', 'b.png')], 'a.png'), false, 'other file');

// Formatting and thresholds
eq(formatMegabytes(0), '0 MB', 'mb zero');
eq(formatMegabytes(1.5 * 1024 * 1024), '1.5 MB', 'mb small');
eq(formatMegabytes(105.4 * 1024 * 1024), '105 MB', 'mb large');
eq(formatMegabytes(Number.NaN), '0 MB', 'mb NaN');
eq(formatMs(3.24), '3.2 ms', 'ms small');
eq(formatMs(16.7), '17 ms', 'ms large');
eq(formatMs(0), '–', 'ms unknown');
eq(frameTimeLevel(0), 'none', 'level unknown');
eq(frameTimeLevel(10), 'good', 'level 10 green');
eq(frameTimeLevel(12), 'ok', 'level 12 neutral');
eq(frameTimeLevel(16), 'ok', 'level 16 neutral');
eq(frameTimeLevel(16.1), 'slow', 'level >16 yellow');
eq(frameTimeLevel(28), 'slow', 'level 28 yellow');
eq(frameTimeLevel(28.1), 'bad', 'level >28 red');
eq(frameIntervalLevel(0), 'none', 'interval unknown');
eq(frameIntervalLevel(16.8), 'good', 'interval 60 Hz green');
eq(frameIntervalLevel(24.4), 'slow', 'interval dropping frames yellow');
eq(frameIntervalLevel(33.4), 'bad', 'interval 30 Hz red');
eq(packLabel('Example 4x', 4), 'Example 4x', 'pack label keeps its scale');
eq(packLabel('My pack', 4), 'My pack 4x', 'pack label adds the scale');
eq(packLabel('Box4x', 4), 'Box4x 4x', 'pack label needs a word boundary');
eq(packLabel('My pack', 0), 'My pack', 'pack label without scale');
eq(percentOf(1, 3), 33, 'percent');
eq(percentOf(5, 0), 0, 'percent of nothing');
eq(percentOf(9, 4), 100, 'percent clamped');
eq(baseName('tile16m/0540.png'), '0540.png', 'basename');
eq(baseName('pack.json'), 'pack.json', 'basename root');
eq(describeChange('tile16m.png', 'updated', 3), 'tile16m.png updated, 3 messages', 'change line');
eq(describeChange('a.png', 'updated', 1), 'a.png updated, 1 message', 'change line singular');
eq(describeChange('a.png', 'removed', 0), 'a.png removed', 'change line removed');
eq(describeChange('a.png', 'failed', 0, 'HTTP 404'), 'a.png failed: HTTP 404', 'change line failed');

// Pick results
eq(parseHdPick(''), null, 'empty pick');
eq(parseHdPick('{"items":3}'), null, 'malformed pick');
const pick = parseHdPick(
  '{"items":[{"class":"tile16m","index":540,"chunk":2359,"replaced":true,"file":"tile16m/0540.png",' +
    '"sheet":{"file":"tile16m.png","col":0,"row":30},"localX":3,"localY":7},' +
    '{"class":"sprites","index":130,"chunk":527,"replaced":false,"file":"sprites/0130.png","sheet":null,' +
    '"localX":1,"localY":2},{"nope":1}]}',
);
eq(pick?.items.length, 2, 'pick drops junk items');
eq(
  pick?.items[0],
  {
    class: 'tile16m',
    index: 540,
    chunk: 2359,
    replaced: true,
    file: 'tile16m/0540.png',
    sheet: { file: 'tile16m.png', col: 0, row: 30 },
    localX: 3,
    localY: 7,
  },
  'pick item',
);
eq(pick?.items[1].sheet, null, 'pick without sheet');
eq(pickItemLabel(pick!.items[0]), 'tile16m #540', 'pick label');
eq(sheetCellLabel({ file: 'tile16m.png', col: 0, row: 30 }), 'tile16m.png, column 0, row 30', 'cell label');

if (failures > 0) {
  console.error(`${failures} gfx test(s) failed`);
  throw new Error('gfx tests failed');
}
console.log('gfx tests passed');
