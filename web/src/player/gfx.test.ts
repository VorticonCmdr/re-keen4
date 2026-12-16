// Plain assertions for the pure graphics helpers. Run: node src/player/gfx.test.ts
import {
  DEFAULT_GFX_SETTINGS,
  LS_GFX,
  cycleMode,
  nextModeForToggle,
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
    seenFirstPack: true,
  }),
  { mode: 'split', split: 1, highlightFallbacks: true, selectedPack: 'example', seenFirstPack: true },
  'valid settings, split clamped',
);
eq(
  sanitizeGfxSettings({ mode: 'vga', split: 'x', highlightFallbacks: 1, selectedPack: '' }),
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

if (failures > 0) {
  console.error(`${failures} gfx test(s) failed`);
  throw new Error('gfx tests failed');
}
console.log('gfx tests passed');
