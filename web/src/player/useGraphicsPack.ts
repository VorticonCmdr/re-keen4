/**
 * HD pack state for the player: lists the dev-server packs, loads the chosen one
 * in the background after launch, keeps it in step with file edits (live reload)
 * and guards against a pack whose load crashes the page.
 *
 * Every engine call goes through the bridge wrappers, which return null when the
 * engine build lacks the hd_pack_* exports; the hook then stays idle.
 */
import { useCallback, useEffect, useRef, useState } from 'react';
import {
  hdPackAbort,
  hdPackBegin,
  hdPackCommit,
  hdPackPutFile,
  hdPackRemoveFile,
  hdPackSupported,
  hdPackUnload,
  hdReport,
} from './bridge';
import {
  fetchDevPackFile,
  listDevPacks,
  loadPackInto,
  normalisePackPath,
  onDevPackChanged,
  type PackChangeEvent,
  type PackListing,
  type PackSink,
} from './packSources';
import {
  choosePack,
  describeChange,
  isDecodeFailure,
  mergeFileMessages,
  type GfxSettings,
  type HdCoverage,
  type HdMessage,
  type HdReport,
  type HdResult,
} from './gfx';

/** Set while a pack load runs; still set at launch means the last load never finished. */
export const LS_GFX_LOADING = 'oracle_ck4_gfx_loading_v1';

export interface PackProgress {
  pack: string;
  done: number;
  total: number;
  currentPath: string;
}

export interface LoadedPack {
  /** Folder name under build/hdpacks (the key used to reload it). */
  name: string;
  scale: number;
}

export interface PackChange {
  text: string;
  /** Date.now() of the change. */
  at: number;
  level: 'ok' | 'warning' | 'error';
}

export interface GraphicsPackDeps {
  engineRunning: boolean;
  /** The engine build has the HD graphics exports. */
  hdAvailable: boolean;
  getGfx: () => GfxSettings;
  updateGfx: (patch: Partial<GfxSettings>) => void;
  setHdPackBusy: (busy: boolean) => void;
  refreshGfxStateSoon: () => void;
  showToast: (msg: string) => void;
}

export interface GraphicsPackApi {
  packs: PackListing[];
  loaded: LoadedPack | null;
  progress: PackProgress | null;
  report: HdReport | null;
  lastChange: PackChange | null;
  error: string | null;
  /** The auto-load was skipped because the previous load did not finish. */
  skippedAutoLoad: boolean;
  /** The engine can load pack files (false: only the built-in debug pack). */
  canLoad: boolean;
  loadPack: (name: string) => Promise<void>;
  reload: () => Promise<void>;
  unload: () => void;
  refreshList: () => Promise<PackListing[]>;
  /** Re-reads the engine's report (e.g. after the debug pack was loaded). */
  refreshReport: () => void;
}

// ---------------------------------------------------------------------------
// Module state: one engine, one pack transaction at a time. Module-level so a
// StrictMode double mount cannot start two loads.
// ---------------------------------------------------------------------------

interface Inflight {
  ctrl: AbortController;
  promise: Promise<void>;
  pack: string;
}

let inflight: Inflight | null = null;
let autoLoadStarted = false;
/** Live-reload updates run one after another. */
let updateChain: Promise<void> = Promise.resolve();
/** Changes seen while their pack was loading; replayed after the commit. */
const pendingChanges = new Map<string, PackChangeEvent>();

const RETRY_MS = 300;
const PROGRESS_UI_MS = 80;

function errMsg(err: unknown): string {
  return err instanceof Error ? err.message : String(err);
}

function isAbortError(err: unknown): boolean {
  return err instanceof Error && err.name === 'AbortError';
}

const sleep = (ms: number) => new Promise<void>((r) => window.setTimeout(r, ms));

function readLoadingFlag(): string | null {
  try {
    return localStorage.getItem(LS_GFX_LOADING);
  } catch {
    return null;
  }
}

function writeLoadingFlag(pack: string): void {
  try {
    localStorage.setItem(LS_GFX_LOADING, pack);
  } catch {
    // Storage disabled: the guard simply does not apply.
  }
}

function clearLoadingFlag(): void {
  try {
    localStorage.removeItem(LS_GFX_LOADING);
  } catch {
    // ignore
  }
}

/** hd_report_json, never throwing. */
function safeReport(): HdReport | null {
  try {
    return hdReport();
  } catch {
    return null;
  }
}

/** Engine call that may throw (wasm errors); null on failure. */
function safeCall<T>(fn: () => T): T | null {
  try {
    return fn();
  } catch (err) {
    console.warn('HD pack call failed:', err);
    return null;
  }
}

const EMPTY_COVERAGE: HdCoverage = {
  tile16: { replaced: 0, total: 0 },
  tile16m: { replaced: 0, total: 0 },
  tile8: { replaced: 0, total: 0 },
  tile8m: { replaced: 0, total: 0 },
  sprites: { replaced: 0, total: 0 },
  pics: { replaced: 0, total: 0 },
  picm: { replaced: 0, total: 0 },
  fonts: { replaced: 0, total: 0 },
};

/** The report carried by a commit result, if it has one. */
function reportFromResult(r: HdResult): HdReport | null {
  if (typeof r.name !== 'string' || !r.coverage) return null;
  return {
    name: r.name,
    author: typeof r.author === 'string' ? r.author : '',
    scale: typeof r.scale === 'number' ? r.scale : 0,
    coverage: r.coverage,
    decodedBytes: typeof r.decodedBytes === 'number' ? r.decodedBytes : 0,
    messages: r.messages,
  };
}

function appendUnique(base: readonly HdMessage[], extra: readonly HdMessage[]): HdMessage[] {
  const key = (m: HdMessage) => `${m.severity}\u0000${m.code}\u0000${m.file}\u0000${m.text}`;
  const seen = new Set(base.map(key));
  const out = [...base];
  for (const m of extra) {
    if (!seen.has(key(m))) {
      seen.add(key(m));
      out.push(m);
    }
  }
  return out;
}

export function useGraphicsPack(deps: GraphicsPackDeps): GraphicsPackApi {
  const depsRef = useRef(deps);
  useEffect(() => {
    depsRef.current = deps;
  });

  const [packs, setPacks] = useState<PackListing[]>([]);
  const packsRef = useRef<PackListing[]>([]);
  const [loaded, setLoadedState] = useState<LoadedPack | null>(null);
  const loadedRef = useRef<LoadedPack | null>(null);
  const [progress, setProgress] = useState<PackProgress | null>(null);
  const [report, setReport] = useState<HdReport | null>(null);
  const [lastChange, setLastChange] = useState<PackChange | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [skippedAutoLoad, setSkippedAutoLoad] = useState(false);
  const [canLoad, setCanLoad] = useState(false);

  const setLoaded = useCallback((l: LoadedPack | null) => {
    loadedRef.current = l;
    setLoadedState(l);
  }, []);

  const refreshList = useCallback(async (): Promise<PackListing[]> => {
    const list = await listDevPacks();
    packsRef.current = list;
    setPacks(list);
    return list;
  }, []);

  /** Applies one live-reload event to the loaded pack (runs on updateChain). */
  const applyChange = useCallback(async (e: PackChangeEvent, path: string) => {
    if (loadedRef.current?.name !== e.pack) return;
    let res: HdResult | null = null;
    let failure: string | null = null;
    if (e.kind === 'unlink') {
      res = safeCall(() => hdPackRemoveFile(path));
    } else {
      for (let attempt = 0; attempt < 2; attempt++) {
        try {
          const bytes = await fetchDevPackFile(e.pack, e.path);
          if (loadedRef.current?.name !== e.pack) return;
          failure = null;
          res = safeCall(() => hdPackPutFile(path, bytes));
          // An editor may still be writing the file: one more try a moment later.
          if (attempt === 0 && res && isDecodeFailure(res.messages, path)) {
            await sleep(RETRY_MS);
            continue;
          }
          break;
        } catch (err) {
          failure = errMsg(err);
          res = null;
          if (attempt === 0) await sleep(RETRY_MS);
        }
      }
    }
    if (loadedRef.current?.name !== e.pack) return;

    if (failure !== null || res === null) {
      setLastChange({
        text: describeChange(
          path,
          'failed',
          0,
          failure ?? 'this engine build cannot update pack files',
        ),
        at: Date.now(),
        level: 'error',
      });
      return;
    }
    const msgs = res.messages;
    const fresh = safeReport();
    setReport((prev) => {
      const base = fresh ?? prev;
      return base ? { ...base, messages: mergeFileMessages(base.messages, path, msgs) } : base;
    });
    const level = msgs.some((m) => m.severity === 'error')
      ? 'error'
      : msgs.some((m) => m.severity === 'warning')
        ? 'warning'
        : 'ok';
    setLastChange({
      text: describeChange(path, e.kind === 'unlink' ? 'removed' : 'updated', msgs.length),
      at: Date.now(),
      level,
    });
    depsRef.current.refreshGfxStateSoon();
  }, []);

  const queueChange = useCallback(
    (e: PackChangeEvent, path: string) => {
      updateChain = updateChain.then(() => applyChange(e, path)).catch((err: unknown) => {
        console.warn('HD pack live reload failed:', err);
      });
    },
    [applyChange],
  );

  /** Loads one pack into the engine, superseding any load in flight. */
  const runLoad = useCallback(
    async (listing: PackListing, auto: boolean): Promise<void> => {
      const prev = inflight;
      prev?.ctrl.abort();
      const ctrl = new AbortController();
      const { signal } = ctrl;

      const body = async () => {
        if (prev) await prev.promise.catch(() => {});
        if (signal.aborted) return;
        const d = depsRef.current;
        d.setHdPackBusy(true);
        setError(null);
        setProgress({ pack: listing.name, done: 0, total: listing.files.length, currentPath: '' });
        writeLoadingFlag(listing.name);

        const clientMsgs: HdMessage[] = [];
        const engineMsgs: HdMessage[] = [];
        const sink: PackSink = {
          begin: (manifest) => {
            const r = hdPackBegin(manifest);
            if (!r) throw new Error('this engine build cannot load HD packs');
            engineMsgs.push(...r.messages);
          },
          putFile: (path, bytes) => {
            const r = hdPackPutFile(path, bytes);
            if (r) engineMsgs.push(...r.messages);
            return r;
          },
          commit: () => hdPackCommit(),
          abort: () => hdPackAbort(),
        };

        let lastUi = 0;
        try {
          const out = await loadPackInto(sink, listing, {
            signal,
            onProgress: (done, total, currentPath) => {
              const now = performance.now();
              if (done === 0 || done >= total || now - lastUi >= PROGRESS_UI_MS) {
                lastUi = now;
                setProgress({ pack: listing.name, done, total, currentPath });
              }
            },
            onFileError: (path, err) => {
              clientMsgs.push({
                severity: 'error',
                code: 'fetch',
                file: normalisePackPath(path) ?? path,
                text: `Could not read the file: ${errMsg(err)}`,
              });
            },
          });
          if (signal.aborted) return;
          const res = (out ?? null) as HdResult | null;
          if (!res || !Array.isArray(res.messages)) {
            throw new Error('the engine did not accept the pack');
          }
          clearLoadingFlag();

          const rep: HdReport = reportFromResult(res) ??
            safeReport() ?? {
              name: listing.name,
              author: '',
              scale: typeof res.scale === 'number' ? res.scale : 0,
              coverage: EMPTY_COVERAGE,
              decodedBytes: 0,
              messages: appendUnique(engineMsgs, res.messages),
            };
          rep.messages = appendUnique(rep.messages, clientMsgs);
          setReport(rep);
          setLoaded({ name: listing.name, scale: rep.scale });
          setLastChange(null);

          const label = `${rep.name || listing.name}${rep.scale ? ` ${rep.scale}x` : ''}`;
          const patch: Partial<GfxSettings> = { selectedPack: listing.name };
          const first = !d.getGfx().seenFirstPack;
          if (first) Object.assign(patch, { mode: 'split', split: 0.5, seenFirstPack: true });
          depsRef.current.updateGfx(patch);
          if (first) {
            depsRef.current.showToast(
              `HD pack ${label} loaded, shown in Split view. F2 switches EGA / HD, Shift+F2 toggles Split.`,
            );
          } else if (!auto) {
            depsRef.current.showToast(`HD pack ${label} loaded`);
          }

          // Edits made while it loaded.
          for (const [path, ev] of pendingChanges) {
            if (ev.pack === listing.name) {
              pendingChanges.delete(path);
              queueChange(ev, path);
            }
          }
        } catch (err) {
          if (signal.aborted || isAbortError(err)) return;
          clearLoadingFlag();
          const msg = errMsg(err);
          console.warn(`HD pack ${listing.name} failed to load:`, err);
          setError(`${listing.name}: ${msg}`);
          depsRef.current.showToast(`HD pack ${listing.name} could not be loaded: ${msg}`);
        } finally {
          // A superseding load or an unload owns the busy flag and progress now.
          if (!signal.aborted) {
            setProgress(null);
            depsRef.current.setHdPackBusy(false);
          }
        }
      };

      const me: Inflight = { ctrl, promise: body(), pack: listing.name };
      inflight = me;
      try {
        await me.promise;
      } finally {
        if (inflight === me) inflight = null;
      }
    },
    [setLoaded, queueChange],
  );

  const loadPack = useCallback(
    async (name: string) => {
      if (!hdPackSupported()) {
        depsRef.current.showToast('This engine build cannot load HD packs yet');
        return;
      }
      const list = await refreshList();
      const listing = list.find((p) => p.name === name);
      if (!listing) {
        setError(`Pack ${name} is no longer in build/hdpacks`);
        return;
      }
      setSkippedAutoLoad(false);
      await runLoad(listing, false);
    },
    [refreshList, runLoad],
  );

  const reload = useCallback(async () => {
    const name =
      loadedRef.current?.name ??
      inflight?.pack ??
      choosePack(packsRef.current, depsRef.current.getGfx().selectedPack)?.name ??
      null;
    if (name) await loadPack(name);
  }, [loadPack]);

  const unload = useCallback(() => {
    inflight?.ctrl.abort();
    clearLoadingFlag();
    safeCall(() => hdPackUnload());
    setLoaded(null);
    setReport(null);
    setProgress(null);
    setLastChange(null);
    setError(null);
    depsRef.current.setHdPackBusy(false);
    depsRef.current.refreshGfxStateSoon();
  }, [setLoaded]);

  const refreshReport = useCallback(() => {
    const r = safeReport();
    if (r) setReport(r);
  }, []);

  // Auto-load once per page, after the engine is up.
  const { engineRunning, hdAvailable } = deps;
  useEffect(() => {
    if (!engineRunning || !hdAvailable || autoLoadStarted) return;
    autoLoadStarted = true;
    const supported = hdPackSupported();
    setCanLoad(supported);
    void (async () => {
      const list = await refreshList();
      if (!supported || list.length === 0) return;
      if (readLoadingFlag() !== null) {
        // The previous load never reached commit or a handled failure (crash, hang,
        // reload): skip this once, the user can still load it from the dock.
        clearLoadingFlag();
        setSkippedAutoLoad(true);
        return;
      }
      const pick = choosePack(list, depsRef.current.getGfx().selectedPack);
      if (pick) await runLoad(pick, true);
    })();
  }, [engineRunning, hdAvailable, refreshList, runLoad]);

  // Live reload from the dev server.
  useEffect(() => {
    if (!engineRunning) return;
    let listTimer: number | null = null;
    const off = onDevPackChanged((e) => {
      if (e.kind !== 'change' || !packsRef.current.some((p) => p.name === e.pack)) {
        if (listTimer !== null) window.clearTimeout(listTimer);
        listTimer = window.setTimeout(() => {
          listTimer = null;
          void refreshList();
        }, 400);
      }
      const path = normalisePackPath(e.path);
      if (!path) return;
      if (inflight?.pack === e.pack) {
        if (path === 'pack.json') {
          void loadPack(e.pack);
        } else {
          pendingChanges.set(path, e);
        }
        return;
      }
      if (loadedRef.current?.name !== e.pack) return;
      if (path === 'pack.json') {
        void loadPack(e.pack);
        return;
      }
      queueChange(e, path);
    });
    return () => {
      off();
      if (listTimer !== null) window.clearTimeout(listTimer);
    };
  }, [engineRunning, refreshList, loadPack, queueChange]);

  return {
    packs,
    loaded,
    progress,
    report,
    lastChange,
    error,
    skippedAutoLoad,
    canLoad,
    loadPack,
    reload,
    unload,
    refreshList,
    refreshReport,
  };
}
