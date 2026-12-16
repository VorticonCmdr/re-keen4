import type {
  AssistSettings,
  AudioSettings,
  CheatFlags,
  DebugOverlays,
  DifficultyMode,
  DisplaySettings,
  InitMetadata,
  KeyBindings,
  TelemetrySnapshot,
} from './types';
import { webAudioStreamer } from './audioBridge';
import {
  parseGfxState,
  parseHdPick,
  parseHdResult,
  type GfxConfig,
  type GfxState,
  type HdPick,
  type HdReport,
  type HdResult,
} from './gfx';

type WasmModule = typeof import('../wasm-pkg/ck4_bevy');

let wasmModPromise: Promise<WasmModule> | null = null;
let wasmInitialized = false;
/** The initialised module, for synchronous feature checks (null until loaded). */
let loadedMod: WasmModule | null = null;

async function ensureWasm(): Promise<WasmModule> {
  if (!wasmModPromise) {
    wasmModPromise = (async () => {
      const mod = await import('../wasm-pkg/ck4_bevy');
      if (!wasmInitialized) {
        await mod.default();
        wasmInitialized = true;
      }
      loadedMod = mod;
      return mod;
    })();
  }
  return wasmModPromise;
}

const DB_NAME = 'oracle-play-ck4-vault';
const STORE_NAME = 'files';
const VAULT_KEYS = ['exe', 'ega', 'maps', 'audio'] as const;

function openVaultDb(): Promise<IDBDatabase> {
  return new Promise((resolve, reject) => {
    let settled = false;
    let req: IDBOpenDBRequest;
    try {
      req = indexedDB.open(DB_NAME, 1);
    } catch (err) {
      reject(err);
      return;
    }
    req.onupgradeneeded = () => {
      if (!req.result.objectStoreNames.contains(STORE_NAME)) {
        req.result.createObjectStore(STORE_NAME);
      }
    };
    req.onsuccess = () => {
      const db = req.result;
      if (settled) {
        // We already gave up (blocked); do not leak the late connection.
        db.close();
        return;
      }
      settled = true;
      // Let a future schema upgrade in another tab proceed.
      db.onversionchange = () => db.close();
      resolve(db);
    };
    req.onerror = () => {
      if (settled) return;
      settled = true;
      reject(req.error ?? new Error('IndexedDB open failed'));
    };
    req.onblocked = () => {
      if (settled) return;
      settled = true;
      reject(new Error('IndexedDB open blocked by another connection'));
    };
  });
}

/** Opens the vault DB, runs `fn`, and always closes the connection. */
async function withVaultDb<T>(fn: (db: IDBDatabase) => Promise<T>): Promise<T> {
  const db = await openVaultDb();
  try {
    return await fn(db);
  } finally {
    db.close();
  }
}

/**
 * Caches the four retail files in IndexedDB. Never throws and always settles;
 * resolves true when the cache was written, false otherwise (private browsing,
 * quota exceeded, blocked, ...).
 */
export async function saveVaultFilesToIdb(files: {
  exe: Uint8Array;
  ega: Uint8Array;
  maps: Uint8Array;
  audio: Uint8Array;
}): Promise<boolean> {
  try {
    return await withVaultDb(
      (db) =>
        new Promise<boolean>((resolve) => {
          let tx: IDBTransaction;
          try {
            tx = db.transaction(STORE_NAME, 'readwrite');
            const store = tx.objectStore(STORE_NAME);
            for (const key of VAULT_KEYS) {
              store.put(files[key], key);
            }
          } catch {
            resolve(false);
            return;
          }
          tx.oncomplete = () => resolve(true);
          // onerror bubbles to the transaction before it aborts; onabort covers
          // quota exceeded and explicit aborts. Resolving twice is harmless.
          tx.onerror = () => resolve(false);
          tx.onabort = () => resolve(false);
        }),
    );
  } catch {
    // IndexedDB may be disabled in private browsing; ignore gracefully.
    return false;
  }
}

export async function loadVaultFilesFromIdb(): Promise<{
  exe: Uint8Array;
  ega: Uint8Array;
  maps: Uint8Array;
  audio: Uint8Array;
} | null> {
  try {
    return await withVaultDb(
      (db) =>
        new Promise((resolve) => {
          let reqs: IDBRequest[];
          let tx: IDBTransaction;
          try {
            tx = db.transaction(STORE_NAME, 'readonly');
            const store = tx.objectStore(STORE_NAME);
            reqs = VAULT_KEYS.map((key) => store.get(key));
          } catch {
            resolve(null);
            return;
          }
          tx.oncomplete = () => {
            const [r1, r2, r3, r4] = reqs;
            if (r1.result && r2.result && r3.result && r4.result) {
              resolve({
                exe: new Uint8Array(r1.result),
                ega: new Uint8Array(r2.result),
                maps: new Uint8Array(r3.result),
                audio: new Uint8Array(r4.result),
              });
            } else {
              resolve(null);
            }
          };
          tx.onerror = () => resolve(null);
          tx.onabort = () => resolve(null);
        }),
    );
  } catch {
    return null;
  }
}

/** Cheap presence check: looks at the keys only, never reads the file bodies. */
export async function hasVaultFilesInIdb(): Promise<boolean> {
  try {
    return await withVaultDb(
      (db) =>
        new Promise<boolean>((resolve) => {
          let req: IDBRequest<IDBValidKey[]>;
          let tx: IDBTransaction;
          try {
            tx = db.transaction(STORE_NAME, 'readonly');
            req = tx.objectStore(STORE_NAME).getAllKeys();
          } catch {
            resolve(false);
            return;
          }
          tx.oncomplete = () => {
            const keys = new Set(req.result.map((k) => String(k)));
            resolve(VAULT_KEYS.every((k) => keys.has(k)));
          };
          tx.onerror = () => resolve(false);
          tx.onabort = () => resolve(false);
        }),
    );
  } catch {
    return false;
  }
}

/**
 * Reads keys from the vault store (out-of-line keys). Missing keys are
 * undefined. Rejects when IndexedDB is unavailable.
 */
export async function vaultGetMany(keys: readonly string[]): Promise<unknown[]> {
  return withVaultDb(
    (db) =>
      new Promise<unknown[]>((resolve, reject) => {
        const tx = db.transaction(STORE_NAME, 'readonly');
        const store = tx.objectStore(STORE_NAME);
        const reqs = keys.map((k) => store.get(k));
        tx.oncomplete = () => resolve(reqs.map((r) => r.result as unknown));
        tx.onerror = () => reject(tx.error ?? new Error('IndexedDB read failed'));
        tx.onabort = () => reject(tx.error ?? new Error('IndexedDB read aborted'));
      }),
  );
}

/**
 * One readwrite transaction on the vault store: deletes first, then puts in
 * the order given (so a "written last" record lands last). Rejects on failure.
 */
export async function vaultWrite(puts: readonly [string, unknown][], deletes: readonly string[] = []): Promise<void> {
  return withVaultDb(
    (db) =>
      new Promise<void>((resolve, reject) => {
        const tx = db.transaction(STORE_NAME, 'readwrite');
        const store = tx.objectStore(STORE_NAME);
        for (const k of deletes) store.delete(k);
        for (const [k, v] of puts) store.put(v, k);
        tx.oncomplete = () => resolve();
        tx.onerror = () => reject(tx.error ?? new Error('IndexedDB write failed'));
        tx.onabort = () => reject(tx.error ?? new Error('IndexedDB write aborted'));
      }),
  );
}

/** winit on wasm32 throws this on purpose to unwind out of the event-loop start. */
const WINIT_CONTROL_FLOW_MARKER = 'Using exceptions for control flow';

function thrownMessage(err: unknown): string {
  if (err instanceof Error) return err.message;
  if (typeof err === 'string') return err;
  if (err && typeof err === 'object' && 'message' in err) {
    const m = (err as { message: unknown }).message;
    if (typeof m === 'string') return m;
  }
  try {
    return String(err);
  } catch {
    return '';
  }
}

function isWinitControlFlow(err: unknown): boolean {
  return thrownMessage(err).includes(WINIT_CONTROL_FLOW_MARKER);
}

/**
 * Returns the engine's `set_audio_sample_rate` export if this WASM build has it.
 * Feature-detected because older builds (and the checked-in typings) lack it.
 */
function getSampleRateSetter(mod: WasmModule): ((rate: number) => void) | null {
  const fn = (mod as unknown as { set_audio_sample_rate?: unknown }).set_audio_sample_rate;
  return typeof fn === 'function' ? (rate: number) => (fn as (rate: number) => void)(rate) : null;
}

export async function initEngineAndStart(
  exe: Uint8Array,
  ega: Uint8Array,
  maps: Uint8Array,
  audio: Uint8Array,
  canvasSelector: string,
): Promise<InitMetadata> {
  const mod = await ensureWasm();
  const metaJson = mod.init_engine(exe, ega, maps, audio);
  const meta: InitMetadata = JSON.parse(metaJson);

  // With the setter, run the AudioContext at the browser's native rate and tell
  // the engine; without it, the streamer requests 44100 Hz as the engine assumes.
  const setRate = getSampleRateSetter(mod);
  webAudioStreamer.start(
    (out) => {
      mod.render_audio_samples(out);
    },
    setRate ? { onSampleRate: setRate } : {},
  );

  try {
    mod.start_bevy_app(canvasSelector);
  } catch (err) {
    // winit throws an internal control-flow exception on wasm32 when starting
    // the event loop; that one means success. Anything else is a real failure.
    if (!isWinitControlFlow(err)) {
      webAudioStreamer.stop();
      throw err;
    }
  }

  return meta;
}

export async function hotSwapGamemaps(maps: Uint8Array): Promise<void> {
  const mod = await ensureWasm();
  mod.hot_swap_gamemaps(maps);
}

export async function getTelemetry(): Promise<TelemetrySnapshot | null> {
  const mod = await ensureWasm();
  const json = mod.get_telemetry_json();
  if (!json || json === '{}') return null;
  return JSON.parse(json) as TelemetrySnapshot;
}

export async function setVirtualInputMask(mask: number): Promise<void> {
  const mod = await ensureWasm();
  mod.set_virtual_input(mask);
}

export async function setKeyboardCapture(enabled: boolean): Promise<void> {
  const mod = await ensureWasm();
  mod.set_keyboard_capture(enabled);
}

export async function applyKeyBindings(bindings: KeyBindings): Promise<void> {
  const mod = await ensureWasm();
  mod.set_key_bindings_json(JSON.stringify(bindings));
}

export async function applyDisplaySettings(display: DisplaySettings): Promise<void> {
  const mod = await ensureWasm();
  mod.set_display_config_json(
    JSON.stringify({
      widescreen: display.widescreen,
      palette: display.palette,
      aspectMode: display.aspectMode,
      showScorebox: display.showScorebox,
    }),
  );
}

export async function applyAudioSettings(audio: Partial<AudioSettings>): Promise<void> {
  const mod = await ensureWasm();
  const patch: Record<string, unknown> = {};
  if (audio.masterVolume !== undefined) patch.masterVolume = audio.masterVolume;
  if (audio.musicVolume !== undefined) patch.musicVolume = audio.musicVolume;
  if (audio.sfxVolume !== undefined) patch.sfxVolume = audio.sfxVolume;
  if (audio.muted !== undefined) patch.muted = audio.muted;
  if (audio.sfxMode !== undefined) patch.sfxMode = audio.sfxMode;
  if (audio.musicEnabled !== undefined) patch.musicEnabled = audio.musicEnabled;
  if (Object.keys(patch).length > 0) {
    mod.set_audio_config_json(JSON.stringify(patch));
  }
  if (audio.forceSong !== undefined) {
    mod.set_force_song(audio.forceSong);
  }
}

export async function applyCheats(cheats: CheatFlags): Promise<void> {
  const mod = await ensureWasm();
  mod.set_cheats_json(JSON.stringify(cheats));
}

export async function applyAssist(assist: AssistSettings): Promise<void> {
  const mod = await ensureWasm();
  mod.set_assist_json(JSON.stringify(assist));
}

export async function applyDebug(debug: DebugOverlays): Promise<void> {
  const mod = await ensureWasm();
  mod.set_debug_json(JSON.stringify(debug));
}

export async function setPlayback(paused: boolean, speed: number, rewinding: boolean): Promise<void> {
  const mod = await ensureWasm();
  mod.set_playback_state(paused, speed, rewinding);
}

export async function stepSingleFrame(): Promise<void> {
  const mod = await ensureWasm();
  mod.step_single_frame();
}

export async function warpToLevel(mapIdx: number, difficulty: DifficultyMode): Promise<void> {
  const mod = await ensureWasm();
  const d = difficulty === 'easy' ? 1 : difficulty === 'hard' ? 3 : 2;
  mod.warp_to_level(mapIdx, d);
}

export async function startNewGame(difficulty: DifficultyMode): Promise<void> {
  const mod = await ensureWasm();
  const d = difficulty === 'easy' ? 1 : difficulty === 'hard' ? 3 : 2;
  mod.start_new_game(d);
}

export async function returnToWorldMap(): Promise<void> {
  const mod = await ensureWasm();
  mod.return_to_world_map();
}

export async function grantCheatItems(): Promise<void> {
  const mod = await ensureWasm();
  mod.grant_cheat_items();
}

export async function winCurrentLevel(): Promise<void> {
  const mod = await ensureWasm();
  mod.win_current_level();
}

export async function openStatusScreen(): Promise<void> {
  const mod = await ensureWasm();
  (mod as unknown as { open_status_screen?: () => void }).open_status_screen?.();
}

export async function openHelpScreens(): Promise<void> {
  const mod = await ensureWasm();
  (mod as unknown as { open_help_screens?: () => void }).open_help_screens?.();
}

export async function openPaddleWar(): Promise<void> {
  const mod = await ensureWasm();
  (mod as unknown as { open_paddle_war?: () => void }).open_paddle_war?.();
}

export async function openHighScores(): Promise<void> {
  const mod = await ensureWasm();
  (mod as unknown as { open_high_scores?: () => void }).open_high_scores?.();
}

export async function playIntroSequence(): Promise<void> {
  const mod = await ensureWasm();
  (mod as unknown as { play_intro_sequence?: () => void }).play_intro_sequence?.();
}

export async function playDemo(demoIdx: number): Promise<void> {
  const mod = await ensureWasm();
  (mod as unknown as { play_demo?: (idx: number) => void }).play_demo?.(demoIdx);
}

export async function saveStateWithThumbnail(): Promise<{
  stateJson: string;
  thumbnailUrl: string;
}> {
  const mod = await ensureWasm();
  const stateJson = mod.save_state_json();
  const bytes = mod.capture_thumbnail_rgba();
  let thumbnailUrl = '';
  if (bytes.length > 4) {
    const w = bytes[0] | (bytes[1] << 8);
    const h = bytes[2] | (bytes[3] << 8);
    const canvas = document.createElement('canvas');
    canvas.width = w;
    canvas.height = h;
    const ctx = canvas.getContext('2d');
    if (ctx) {
      const rgba = new Uint8ClampedArray(bytes.slice(4));
      const imgData = new ImageData(rgba, w, h);
      ctx.putImageData(imgData, 0, 0);
      thumbnailUrl = canvas.toDataURL('image/png');
    }
  }
  return { stateJson, thumbnailUrl };
}

export async function loadStateJson(json: string): Promise<void> {
  const mod = await ensureWasm();
  mod.load_state_json(json);
}

// ---------------------------------------------------------------------------
// HD graphics. These exports are newer than the checked-in typings, so they are
// looked up by name on the loaded module; every wrapper is a no-op (or returns
// null) when the build lacks them or the engine is not loaded yet.
// ---------------------------------------------------------------------------

type AnyFn = (...args: unknown[]) => unknown;

function hdExport(name: string): AnyFn | null {
  const fn = loadedMod ? (loadedMod as unknown as Record<string, unknown>)[name] : undefined;
  return typeof fn === 'function' ? (fn as AnyFn) : null;
}

function callString(name: string, ...args: unknown[]): string | null {
  const fn = hdExport(name);
  if (!fn) return null;
  const out = fn(...args);
  return typeof out === 'string' ? out : null;
}

/** True once the engine is loaded and its build has the HD graphics exports. */
export function hdSupported(): boolean {
  return hdExport('set_gfx_json') !== null;
}

/** Sends mode, split and fallback highlighting. Returns false when unsupported. */
export function setGfx(cfg: GfxConfig): boolean {
  const fn = hdExport('set_gfx_json');
  if (!fn) return false;
  fn(
    JSON.stringify({
      mode: cfg.mode,
      split: Math.min(1, Math.max(0, cfg.split)),
      highlightFallbacks: cfg.highlightFallbacks,
    }),
  );
  return true;
}

/** Current graphics state (effective mode, picture rectangle, divider), or null. */
export function getGfxState(): GfxState | null {
  try {
    return parseGfxState(callString('get_gfx_state_json'));
  } catch {
    return null; // e.g. the engine is busy for a frame
  }
}

/** Loads the built-in hue-shifted debug pack at `scale` (2..6). Returns false when unsupported. */
export function hdDebugPack(scale: number): boolean {
  const fn = hdExport('hd_debug_pack');
  if (!fn) return false;
  fn(scale);
  return true;
}

/** Starts a pack transaction from the pack.json text. Null when unsupported. */
export function hdPackBegin(manifestJson: string): HdResult | null {
  const out = callString('hd_pack_begin', manifestJson);
  return out === null ? null : parseHdResult(out);
}

/** Adds or replaces one pack file (path relative to the pack root). Null when unsupported. */
export function hdPackPutFile(path: string, bytes: Uint8Array): HdResult | null {
  const out = callString('hd_pack_put_file', path, bytes);
  return out === null ? null : parseHdResult(out);
}

/** Removes one pack file. Null when unsupported. */
export function hdPackRemoveFile(path: string): HdResult | null {
  const out = callString('hd_pack_remove_file', path);
  return out === null ? null : parseHdResult(out);
}

/** Makes the pending pack live. Null when unsupported. */
export function hdPackCommit(): HdResult | null {
  const out = callString('hd_pack_commit');
  return out === null ? null : parseHdResult(out);
}

/** Drops the pending transaction; the live pack stays. */
export function hdPackAbort(): void {
  hdExport('hd_pack_abort')?.();
}

/** Unloads the live pack (the engine then shows EGA). */
export function hdPackUnload(): void {
  hdExport('hd_pack_unload')?.();
}

/** Report on the live pack (coverage, messages). Null when unsupported or none loaded. */
export function hdReport(): HdReport | null {
  const out = callString('hd_report_json');
  if (out === null) return null;
  const r = parseHdResult(out);
  return typeof r.name === 'string' && r.coverage ? (r as HdReport) : null;
}

/** True once the engine is loaded and its build can load pack files (hd_pack_*). */
export function hdPackSupported(): boolean {
  return hdExport('hd_pack_begin') !== null && hdExport('hd_pack_commit') !== null;
}

/** True once the engine is loaded and its build can answer inspect picks. */
export function hdPickSupported(): boolean {
  return hdExport('hd_pick_json') !== null;
}

/**
 * Assets under a point of the picture, top-most first. `x` and `y` are CSS px
 * relative to the canvas. Null when unsupported or the engine answers nonsense.
 */
export function hdPick(x: number, y: number): HdPick | null {
  try {
    return parseHdPick(callString('hd_pick_json', x, y));
  } catch {
    return null;
  }
}

// Dev-only handle for browser automation and the console: window.__ck4.getGfxState() etc.
if (import.meta.env.DEV) {
  (window as unknown as Record<string, unknown>).__ck4 = {
    getGfxState,
    getTelemetry,
    hdDebugPack,
    hdReport,
    hdPick,
    setGfx,
    warpToLevel,
    returnToWorldMap,
    openStatusScreen,
    openHelpScreens,
    setPlayback,
    vaultGetMany,
  };
}
