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
  seenFirstPack: boolean;
}

export const DEFAULT_GFX_SETTINGS: GfxSettings = {
  mode: 'ega',
  split: 0.5,
  highlightFallbacks: false,
  selectedPack: null,
  seenFirstPack: false,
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
    seenFirstPack: typeof o.seenFirstPack === 'boolean' ? o.seenFirstPack : d.seenFirstPack,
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
