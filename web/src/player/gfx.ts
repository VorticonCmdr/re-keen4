// Graphics mode (EGA / HD / split) settings, engine JSON shapes and pure helpers.
// No imports and no top-level side effects, so `node gfx.test.ts` can load it.

export type GfxMode = 'ega' | 'hd' | 'split';
export const GFX_MODES: readonly GfxMode[] = ['ega', 'hd', 'split'];
export const GFX_MODE_LABEL: Record<GfxMode, string> = { ega: 'EGA', hd: 'HD', split: 'Split' };

export interface GfxSettings {
  mode: GfxMode;
  /** Divider position as a fraction of the canvas width, 0..1. */
  split: number;
  highlightFallbacks: boolean;
  selectedPack: string | null;
  /**
   * Where `selectedPack` came from: the dev server, or a pack the user picked
   * (kept in IndexedDB). Decides which one loads after launch when both exist.
   */
  packSource: GfxPackSource | null;
  seenFirstPack: boolean;
  /** The graphics dock (pack panel) is open. */
  dockOpen: boolean;
}

export type GfxPackSource = 'dev' | 'folder-handle' | 'files' | 'zip';
export const GFX_PACK_SOURCES: readonly GfxPackSource[] = ['dev', 'folder-handle', 'files', 'zip'];

export const DEFAULT_GFX_SETTINGS: GfxSettings = {
  mode: 'ega',
  split: 0.5,
  highlightFallbacks: false,
  selectedPack: null,
  packSource: null,
  seenFirstPack: false,
  dockOpen: false,
};

export const LS_GFX = 'oracle_ck4_gfx_v1';

// ---------------------------------------------------------------------------
// Engine JSON shapes (see set_gfx_json / get_gfx_state_json / hd_* exports)
// ---------------------------------------------------------------------------

/** Payload of `set_gfx_json`. `split` is a fraction of the canvas width. */
export interface GfxConfig {
  mode: GfxMode;
  split: number;
  highlightFallbacks: boolean;
}

export interface GfxRect {
  x: number;
  y: number;
  w: number;
  h: number;
}

/** `get_gfx_state_json`. Rectangles and dividerX are CSS px relative to the canvas. */
export interface GfxState {
  /** Effective mode (EGA while no pack is loaded). */
  mode: GfxMode;
  requestedMode: GfxMode;
  packLoaded: boolean;
  packName: string | null;
  scale: number;
  frame: GfxRect;
  dividerX: number;
  renderMs: number;
  copyMs: number;
  frameMs: number;
  hdBytes: number;
}

export type HdSeverity = 'error' | 'warning' | 'info';

export interface HdMessage {
  severity: HdSeverity;
  code: string;
  file: string;
  text: string;
}

export interface HdCoverageEntry {
  replaced: number;
  total: number;
}

export interface HdCoverage {
  tile16: HdCoverageEntry;
  tile16m: HdCoverageEntry;
  tile8: HdCoverageEntry;
  tile8m: HdCoverageEntry;
  sprites: HdCoverageEntry;
  pics: HdCoverageEntry;
  picm: HdCoverageEntry;
  fonts: HdCoverageEntry;
}

export interface HdReport {
  name: string;
  author: string;
  scale: number;
  coverage: HdCoverage;
  decodedBytes: number;
  messages: HdMessage[];
}

/** Result of hd_pack_begin / put / remove / commit: messages plus optional report fields. */
export type HdResult = { messages: HdMessage[] } & Partial<Omit<HdReport, 'messages'>>;

// ---------------------------------------------------------------------------
// Sanitisers
// ---------------------------------------------------------------------------

type Obj = Record<string, unknown>;

function asObj(v: unknown): Obj | null {
  return v && typeof v === 'object' && !Array.isArray(v) ? (v as Obj) : null;
}

const num = (v: unknown, d = 0) => (typeof v === 'number' && Number.isFinite(v) ? v : d);

export function isGfxMode(v: unknown): v is GfxMode {
  return typeof v === 'string' && (GFX_MODES as readonly string[]).includes(v);
}

export function clampSplit(v: number): number {
  return Number.isFinite(v) ? Math.min(1, Math.max(0, v)) : DEFAULT_GFX_SETTINGS.split;
}

export function sanitizeGfxSettings(raw: unknown): GfxSettings {
  const o = asObj(raw) ?? {};
  const d = DEFAULT_GFX_SETTINGS;
  return {
    mode: isGfxMode(o.mode) ? o.mode : d.mode,
    split: typeof o.split === 'number' ? clampSplit(o.split) : d.split,
    highlightFallbacks:
      typeof o.highlightFallbacks === 'boolean' ? o.highlightFallbacks : d.highlightFallbacks,
    selectedPack:
      typeof o.selectedPack === 'string' && o.selectedPack.length > 0 ? o.selectedPack : null,
    packSource:
      typeof o.packSource === 'string' && (GFX_PACK_SOURCES as readonly string[]).includes(o.packSource)
        ? (o.packSource as GfxPackSource)
        : null,
    seenFirstPack: typeof o.seenFirstPack === 'boolean' ? o.seenFirstPack : d.seenFirstPack,
    dockOpen: typeof o.dockOpen === 'boolean' ? o.dockOpen : d.dockOpen,
  };
}

type ReadStore = Pick<Storage, 'getItem'>;
type WriteStore = Pick<Storage, 'setItem'>;

function defaultStore(): Storage | null {
  try {
    return typeof localStorage === 'undefined' ? null : localStorage;
  } catch {
    return null;
  }
}

/** Reads and sanitises the saved graphics settings; never throws. */
export function readGfxLs(store: ReadStore | null = defaultStore()): GfxSettings {
  try {
    const raw = store?.getItem(LS_GFX);
    return sanitizeGfxSettings(raw ? JSON.parse(raw) : null);
  } catch {
    return { ...DEFAULT_GFX_SETTINGS };
  }
}

/** Returns false when the value could not be stored (quota, storage disabled). */
export function writeGfxLs(s: GfxSettings, store: WriteStore | null = defaultStore()): boolean {
  try {
    if (!store) return false;
    store.setItem(LS_GFX, JSON.stringify(s));
    return true;
  } catch (err) {
    console.warn(`Could not write ${LS_GFX} to localStorage:`, err);
    return false;
  }
}

function rect(v: unknown): GfxRect {
  const o = asObj(v) ?? {};
  return { x: num(o.x), y: num(o.y), w: Math.max(0, num(o.w)), h: Math.max(0, num(o.h)) };
}

/** Parses `get_gfx_state_json`; null for empty or malformed JSON. */
export function parseGfxState(json: string | null | undefined): GfxState | null {
  if (!json) return null;
  let o: Obj | null;
  try {
    o = asObj(JSON.parse(json));
  } catch {
    return null;
  }
  if (!o || !isGfxMode(o.mode)) return null;
  return {
    mode: o.mode,
    requestedMode: isGfxMode(o.requestedMode) ? o.requestedMode : o.mode,
    packLoaded: o.packLoaded === true,
    packName: typeof o.packName === 'string' ? o.packName : null,
    scale: num(o.scale, 1),
    frame: rect(o.frame),
    dividerX: num(o.dividerX),
    renderMs: num(o.renderMs),
    copyMs: num(o.copyMs),
    frameMs: num(o.frameMs),
    hdBytes: num(o.hdBytes),
  };
}

/** Parses an hd_* result; always yields a `messages` array. */
export function parseHdResult(json: string | null | undefined): HdResult {
  let o: Obj | null = null;
  try {
    o = json ? asObj(JSON.parse(json)) : null;
  } catch {
    o = null;
  }
  if (!o) return { messages: [] };
  const messages = Array.isArray(o.messages)
    ? (o.messages.filter((m) => asObj(m) && typeof (m as Obj).text === 'string') as HdMessage[])
    : [];
  return { ...(o as Partial<HdReport>), messages };
}

// ---------------------------------------------------------------------------
// Mode helpers
// ---------------------------------------------------------------------------

/** F2: EGA <-> HD; from split it goes to HD. */
export function nextModeForToggle(mode: GfxMode): GfxMode {
  return mode === 'hd' ? 'ega' : 'hd';
}

/**
 * Shift+F2: enter split, or leave it back to `previous` (the last non-split mode;
 * HD when `previous` is itself split).
 */
export function toggleSplit(mode: GfxMode, previous: GfxMode): GfxMode {
  if (mode !== 'split') return 'split';
  return previous === 'split' ? 'hd' : previous;
}

/** Slim toolbar button: EGA -> HD -> Split -> EGA. */
export function cycleMode(mode: GfxMode): GfxMode {
  return mode === 'ega' ? 'hd' : mode === 'hd' ? 'split' : 'ega';
}

/** aria-valuetext for the split slider, e.g. "EGA 40 %, HD 60 %". */
export function splitValueText(split: number): string {
  const ega = Math.round(clampSplit(split) * 100);
  return `EGA ${ega} %, HD ${100 - ega} %`;
}

/**
 * Keyboard step for the split slider as a fraction of the canvas width: one logical
 * pixel of the picture when its logical width is known, else 1 %.
 */
export function splitKeyStep(
  frameW: number,
  canvasW: number,
  logicalWidth: number | null | undefined,
): number {
  if (logicalWidth && logicalWidth > 0 && frameW > 0 && canvasW > 0) {
    return frameW / logicalWidth / canvasW;
  }
  return 0.01;
}

// ---------------------------------------------------------------------------
// Inspect (hd_pick_json)
// ---------------------------------------------------------------------------

/** Asset classes as the engine names them in reports and pick results. */
export type HdAssetClass = keyof HdCoverage;
export const HD_ASSET_CLASSES: readonly HdAssetClass[] = [
  'tile16',
  'tile16m',
  'tile8',
  'tile8m',
  'sprites',
  'pics',
  'picm',
  'fonts',
];
export const HD_CLASS_LABEL: Record<HdAssetClass, string> = {
  tile16: '16×16 tiles',
  tile16m: '16×16 masked',
  tile8: '8×8 tiles',
  tile8m: '8×8 masked',
  sprites: 'Sprites',
  pics: 'Pictures',
  picm: 'Masked pics',
  fonts: 'Fonts',
};

export interface HdSheetCell {
  file: string;
  col: number;
  row: number;
}

/** One asset under the picked point. */
export interface HdPickItem {
  /** Asset class, e.g. "tile16m" (kept as a string: the engine may add classes). */
  class: string;
  index: number;
  chunk: number;
  replaced: boolean;
  /** Pack-relative file to paint, e.g. "tile16m/0540.png". */
  file: string;
  /** Sheet cell holding the same asset, or null for classes without a sheet. */
  sheet: HdSheetCell | null;
  /** Picked point inside the asset, in logical (EGA) pixels. */
  localX: number;
  localY: number;
}

/** `hd_pick_json`: items top-most first. */
export interface HdPick {
  items: HdPickItem[];
}

function pickItem(v: unknown): HdPickItem | null {
  const o = asObj(v);
  if (!o || typeof o.class !== 'string') return null;
  const s = asObj(o.sheet);
  return {
    class: o.class,
    index: num(o.index),
    chunk: num(o.chunk),
    replaced: o.replaced === true,
    file: typeof o.file === 'string' ? o.file : '',
    sheet: s && typeof s.file === 'string' ? { file: s.file, col: num(s.col), row: num(s.row) } : null,
    localX: num(o.localX),
    localY: num(o.localY),
  };
}

/** Parses `hd_pick_json`; null for empty or malformed JSON. */
export function parseHdPick(json: string | null | undefined): HdPick | null {
  if (!json) return null;
  let o: Obj | null;
  try {
    o = asObj(JSON.parse(json));
  } catch {
    return null;
  }
  if (!o || !Array.isArray(o.items)) return null;
  const items: HdPickItem[] = [];
  for (const v of o.items) {
    const it = pickItem(v);
    if (it) items.push(it);
  }
  return { items };
}

/** "tile16m #540" */
export function pickItemLabel(it: HdPickItem): string {
  return `${it.class} #${it.index}`;
}

/** "tile16m.png, column 0, row 30" (columns and rows count from 0). */
export function sheetCellLabel(cell: HdSheetCell): string {
  return `${cell.file}, column ${cell.col}, row ${cell.row}`;
}

// ---------------------------------------------------------------------------
// Pack choice, messages, formatting (graphics dock)
// ---------------------------------------------------------------------------

/**
 * The pack to auto-load: the selected one when it is present, otherwise the most
 * recently modified (ties: first listed). Null for an empty list.
 */
export function choosePack<T extends { name: string; mtimeMs: number }>(
  packs: readonly T[],
  selected: string | null,
): T | null {
  if (selected !== null) {
    const hit = packs.find((p) => p.name === selected);
    if (hit) return hit;
  }
  let best: T | null = null;
  for (const p of packs) if (!best || p.mtimeMs > best.mtimeMs) best = p;
  return best;
}

const SEVERITY_RANK: Record<HdSeverity, number> = { error: 0, warning: 1, info: 2 };

export function severityRank(s: string): number {
  return s in SEVERITY_RANK ? SEVERITY_RANK[s as HdSeverity] : 3;
}

export interface HdMessageGroup {
  code: string;
  /** Worst severity in the group. */
  severity: HdSeverity;
  count: number;
  counts: Record<HdSeverity, number>;
  messages: HdMessage[];
}

/**
 * Groups messages by code. Groups are ordered worst severity first, then by count
 * (descending), then by code; messages keep their order inside a group.
 */
export function groupMessages(messages: readonly HdMessage[]): HdMessageGroup[] {
  const byCode = new Map<string, HdMessageGroup>();
  for (const m of messages) {
    const sev: HdSeverity = severityRank(m.severity) <= 2 ? m.severity : 'info';
    let g = byCode.get(m.code);
    if (!g) {
      g = { code: m.code, severity: sev, count: 0, counts: { error: 0, warning: 0, info: 0 }, messages: [] };
      byCode.set(m.code, g);
    }
    g.count++;
    g.counts[sev]++;
    g.messages.push(m);
    if (severityRank(sev) < severityRank(g.severity)) g.severity = sev;
  }
  return [...byCode.values()].sort(
    (a, b) =>
      severityRank(a.severity) - severityRank(b.severity) ||
      b.count - a.count ||
      (a.code < b.code ? -1 : a.code > b.code ? 1 : 0),
  );
}

/** Totals per severity. */
export function countSeverities(messages: readonly HdMessage[]): Record<HdSeverity, number> {
  const c: Record<HdSeverity, number> = { error: 0, warning: 0, info: 0 };
  for (const m of messages) {
    const r = severityRank(m.severity);
    if (r <= 2) c[m.severity]++;
    else c.info++;
  }
  return c;
}

/**
 * Replaces every message about `file` with `incoming` (used when one file is
 * updated or removed during live reload). Incoming messages about other files
 * are added unless an identical one is already present.
 */
export function mergeFileMessages(
  prev: readonly HdMessage[],
  file: string,
  incoming: readonly HdMessage[],
): HdMessage[] {
  const out = prev.filter((m) => m.file !== file);
  const key = (m: HdMessage) => `${m.severity}\u0000${m.code}\u0000${m.file}\u0000${m.text}`;
  const seen = new Set(out.map(key));
  for (const m of incoming) {
    const k = key(m);
    if (!seen.has(k)) {
      seen.add(k);
      out.push(m);
    }
  }
  return out;
}

/** Plain-text dump for "Copy all": one line per message, grouped as in the dock. */
export function formatMessagesForCopy(messages: readonly HdMessage[]): string {
  const lines: string[] = [];
  for (const g of groupMessages(messages)) {
    for (const m of g.messages) {
      lines.push(`[${m.severity}] ${m.code}${m.file ? ` ${m.file}` : ''}: ${m.text}`);
    }
  }
  return lines.join('\n');
}

/**
 * True when a live-reload update was rejected because the file could not be read
 * or decoded (an editor may still be writing it), which is worth one retry.
 */
export function isDecodeFailure(messages: readonly HdMessage[], file: string): boolean {
  return messages.some(
    (m) =>
      m.severity === 'error' &&
      (m.file === '' || m.file === file) &&
      /decode|png|read|truncat|corrupt|eof/i.test(m.code),
  );
}

/** "12.3 MB" (1 MB = 1024 × 1024 bytes); "0 MB" for nothing. */
export function formatMegabytes(bytes: number): string {
  if (!Number.isFinite(bytes) || bytes <= 0) return '0 MB';
  const mb = bytes / (1024 * 1024);
  return `${mb < 10 ? mb.toFixed(1) : Math.round(mb).toString()} MB`;
}

/** "3.2 ms"; "–" when unknown. */
export function formatMs(ms: number): string {
  if (!Number.isFinite(ms) || ms <= 0) return '–';
  return `${ms < 10 ? ms.toFixed(1) : Math.round(ms).toString()} ms`;
}

/** Frame-time colour class: green up to 10 ms, neutral to 16, yellow above 16, red above 28. */
export type TimeLevel = 'good' | 'ok' | 'slow' | 'bad' | 'none';

export function frameTimeLevel(ms: number): TimeLevel {
  if (!Number.isFinite(ms) || ms <= 0) return 'none';
  if (ms > 28) return 'bad';
  if (ms > 16) return 'slow';
  if (ms <= 10) return 'good';
  return 'ok';
}

/**
 * Colour class for the display frame interval: one 60 Hz refresh (16.7 ms plus
 * jitter) or faster is green, up to 28 ms (frames dropped) yellow, above that red.
 */
export function frameIntervalLevel(ms: number): TimeLevel {
  if (!Number.isFinite(ms) || ms <= 0) return 'none';
  if (ms > 28) return 'bad';
  if (ms > 18) return 'slow';
  return 'good';
}

/** "Example 4x" for a pack named "Example 4x" at scale 4, "My pack 4x" otherwise. */
export function packLabel(name: string, scale: number): string {
  const suffix = scale ? `${scale}x` : '';
  if (!suffix || name.endsWith(` ${suffix}`) || name === suffix) return name;
  return `${name} ${suffix}`;
}

/** Whole percent of done/total, 0 when total is 0, clamped to 0..100. */
export function percentOf(done: number, total: number): number {
  if (!(total > 0) || !Number.isFinite(done)) return 0;
  return Math.min(100, Math.max(0, Math.round((done / total) * 100)));
}

/** Last path segment: "tile16m/0540.png" -> "0540.png". */
export function baseName(path: string): string {
  const i = path.lastIndexOf('/');
  return i < 0 ? path : path.slice(i + 1);
}

/** Live-reload line, e.g. "tile16m.png updated, 3 messages". */
export function describeChange(
  path: string,
  kind: 'updated' | 'removed' | 'failed',
  messageCount: number,
  detail?: string,
): string {
  const head = `${path} ${kind}`;
  if (kind === 'failed') return detail ? `${head}: ${detail}` : head;
  if (messageCount === 0) return head;
  return `${head}, ${messageCount} message${messageCount === 1 ? '' : 's'}`;
}
