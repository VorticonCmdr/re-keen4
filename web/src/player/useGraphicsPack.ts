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
  detectPackRoot,
  devPackSource,
  listDevPacks,
  loadPackInto,
  normalisePackPath,
  onDevPackChanged,
  packRelativePath,
  rerootListing,
  sourcePath,
  type PackChangeKind,
  type PackListing,
  type PackSink,
  type PackSource,
  type PackSourceKind,
} from './packSources';
import { buildStoredZip, zipDisplayName, zipSource } from './packZip';
import { folderHandleSource, folderItemsSource, isNotFoundError, type FolderItem } from './packFolder';
import { forgetStoredPack, readStoredPack, storeFolderPack, storeZipPack, type StoredPack } from './packStore';
import {
  choosePack,
  describeChange,
  isDecodeFailure,
  mergeFileMessages,
  packLabel,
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
  /** Source name: folder under build/hdpacks, picked folder or zip name. */
  name: string;
  scale: number;
  kind: PackSourceKind;
  /** No pack.json was found: the engine inferred the scale. */
  inferred: boolean;
  /** File changes reach the game (dev server or a folder handle). */
  live: boolean;
}

/** A remembered folder that cannot be restored without the user. */
export interface StoredFolderState {
  name: string;
  /** prompt: needs a click to grant read access; missing: moved or deleted. */
  state: 'prompt' | 'missing';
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
  /** Loads a dev-server pack by name. */
  loadPack: (name: string) => Promise<void>;
  /** Loads a zip file the user picked or dropped, and keeps it for the next visit. */
  openZip: (file: File) => Promise<void>;
  /** Loads a folder handle (picker or drop) with live reload, and keeps it. */
  openFolderHandle: (handle: FileSystemDirectoryHandle) => Promise<void>;
  /** Loads picked or dropped folder files (no live reload), and keeps them as a zip. */
  openFolderFiles: (name: string, items: FolderItem[]) => Promise<void>;
  /** A remembered folder waiting for permission, or not found. */
  storedFolder: StoredFolderState | null;
  /** Call synchronously inside a click handler: asks for the remembered folder again. */
  reconnectFolder: () => void;
  /** Call synchronously at the top of the Launch click handler, before any await. */
  requestStoredPermission: () => void;
  /** Forgets the remembered pack (and stops offering to reconnect). */
  forgetStored: () => void;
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
  /** Source key, `${kind}:${name}`. */
  key: string;
  name: string;
  kind: PackSourceKind;
  source: PackSource;
}

/** The source of the pack in the engine. */
interface Current {
  key: string;
  source: PackSource;
  root: string;
}

interface SourceChange {
  key: string;
  /** Path in the source. */
  path: string;
  kind: PackChangeKind;
}

let inflight: Inflight | null = null;
let autoLoadStarted = false;
/** Live-reload updates run one after another. */
let updateChain: Promise<void> = Promise.resolve();
/** Changes seen while their pack was loading, by pack path; replayed after the commit. */
const pendingChanges = new Map<string, SourceChange>();
/** Stops the live-reload watch of the current (or loading) source. */
let stopWatch: (() => void) | null = null;
let current: Current | null = null;
/** The remembered pack, read once per page. */
let storedPromise: Promise<StoredPack | null> | null = null;
/** requestPermission() started by the Launch click. */
let launchPermission: Promise<PermissionState> | null = null;
/** queryPermission() result for the remembered folder, once known. */
let storedPermission: PermissionState | null = null;

const sourceKey = (s: { kind: PackSourceKind; name: string }) => `${s.kind}:${s.name}`;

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


function readStoredOnce(): Promise<StoredPack | null> {
  storedPromise ??= readStoredPack().then(async (st) => {
    if (st && 'dir' in st) {
      try {
        storedPermission = (await st.dir.queryPermission?.({ mode: 'read' })) ?? 'granted';
      } catch {
        storedPermission = 'prompt';
      }
    }
    return st;
  });
  return storedPromise;
}

function permissionText(name: string): string {
  return `Folder ${name} needs your permission again: click Reconnect folder.`;
}

const SOURCE_LABEL: Record<PackSourceKind, string> = {
  dev: 'dev server',
  'folder-handle': 'folder',
  files: 'folder',
  zip: 'zip',
};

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
  const [storedFolder, setStoredFolder] = useState<StoredFolderState | null>(null);
  const storedRef = useRef<StoredPack | null>(null);

  const setLoaded = useCallback((l: LoadedPack | null) => {
    loadedRef.current = l;
    setLoadedState(l);
  }, []);

  // Read the remembered pack (and the folder's permission state) on page load.
  useEffect(() => {
    void readStoredOnce().then((st) => {
      storedRef.current = st;
    });
  }, []);

  const refreshList = useCallback(async (): Promise<PackListing[]> => {
    const list = await listDevPacks();
    packsRef.current = list;
    setPacks(list);
    return list;
  }, []);

  /** Applies one live-reload change to the loaded pack (runs on updateChain). */
  const applyChange = useCallback(async (c: SourceChange, path: string) => {
    // A pack transaction is open: never touch the engine's pack now. Changes to
    // the pack being loaded are replayed after its commit; others are moot.
    if (inflight) {
      if (inflight.key === c.key) pendingChanges.set(path, c);
      return;
    }
    const cur = current;
    if (!cur || cur.key !== c.key) return;
    let res: HdResult | null = null;
    let failure: string | null = null;
    if (c.kind === 'unlink') {
      res = safeCall(() => hdPackRemoveFile(path));
    } else {
      for (let attempt = 0; attempt < 2; attempt++) {
        try {
          const bytes = await cur.source.read(c.path);
          if (current?.key !== c.key) return;
          failure = null;
          res = safeCall(() => hdPackPutFile(path, bytes));
          // An editor may still be writing the file: one more try a moment later.
          if (attempt === 0 && res && isDecodeFailure(res.messages, path)) {
            await sleep(RETRY_MS);
            continue;
          }
          break;
        } catch (err) {
          if (isNotFoundError(err)) {
            // Removed between the change and the read.
            res = safeCall(() => hdPackRemoveFile(path));
            c = { ...c, kind: 'unlink' };
            break;
          }
          failure = errMsg(err);
          res = null;
          if (attempt === 0) await sleep(RETRY_MS);
        }
      }
    }
    if (current?.key !== c.key) return;

    if (failure !== null || res === null) {
      setLastChange({
        text: describeChange(path, 'failed', 0, failure ?? 'this engine build cannot update pack files'),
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
      text: describeChange(path, c.kind === 'unlink' ? 'removed' : 'updated', msgs.length),
      at: Date.now(),
      level,
    });
    depsRef.current.refreshGfxStateSoon();
  }, []);

  const queueChange = useCallback(
    (c: SourceChange, path: string) => {
      updateChain = updateChain.then(() => applyChange(c, path)).catch((err: unknown) => {
        console.warn('HD pack live reload failed:', err);
      });
    },
    [applyChange],
  );

  // runLoad and the change router refer to each other; the ref breaks the cycle.
  const runLoadRef = useRef<(source: PackSource, opts: LoadOpts) => Promise<void>>(async () => {});

  /** Routes source changes: buffered while loading, applied once loaded; pack.json reloads. */
  const onSourceChanges = useCallback(
    (key: string, root: string, changes: { path: string; kind: PackChangeKind }[]) => {
      for (const ch of changes) {
        const rel = packRelativePath(root, ch.path);
        const path = rel === null ? null : normalisePackPath(rel);
        if (!path) continue;
        const c: SourceChange = { key, path: ch.path, kind: ch.kind };
        const loading = inflight?.key === key;
        const live = current?.key === key;
        if (!loading && !live) continue;
        // Another pack is loading and will replace this one.
        if (!loading && inflight) continue;
        if (path === 'pack.json') {
          const src = loading ? inflight!.source : current!.source;
          void runLoadRef.current(src, { auto: false, persist: null, quiet: true });
          return;
        }
        if (loading) pendingChanges.set(path, c);
        else queueChange(c, path);
      }
    },
    [queueChange],
  );

  /** Loads one pack into the engine, superseding any load in flight. */
  const runLoad = useCallback(
    async (source: PackSource, opts: LoadOpts): Promise<void> => {
      const prev = inflight;
      prev?.ctrl.abort();
      const ctrl = new AbortController();
      const { signal } = ctrl;
      const key = sourceKey(source);
      let watchOff: (() => void) | null = null;

      const body = async () => {
        if (prev) await prev.promise.catch(() => {});
        if (signal.aborted) return;
        const d = depsRef.current;
        d.setHdPackBusy(true);
        setError(null);
        setProgress({ pack: source.name, done: 0, total: 0, currentPath: '' });
        writeLoadingFlag(key);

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
          const files = await source.list();
          if (signal.aborted) return;
          const det = detectPackRoot(files.map((f) => f.path));
          if (!det.recognised) {
            throw new Error('no HD pack in it (no pack.json, tile sheets or asset folders)');
          }
          if ('setRoot' in source && typeof source.setRoot === 'function') {
            (source.setRoot as (r: string) => void)(det.root);
          }
          const listing = rerootListing(source.name, files, det.root);
          if (source.watch) {
            watchOff = source.watch((changes) => onSourceChanges(key, det.root, changes));
          }
          const out = await loadPackInto(sink, listing, {
            signal,
            fetchFile: (_pack, path, sig) => source.read(sourcePath(det.root, path), sig),
            onProgress: (done, total, currentPath) => {
              const now = performance.now();
              if (done === 0 || done >= total || now - lastUi >= PROGRESS_UI_MS) {
                lastUi = now;
                setProgress({ pack: source.name, done, total, currentPath });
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
          if (!det.hasManifest) {
            clientMsgs.push({
              severity: 'info',
              code: 'no-manifest',
              file: 'pack.json',
              text: 'No pack.json: the engine inferred the scale from the files.',
            });
          }

          const rep: HdReport = reportFromResult(res) ??
            safeReport() ?? {
              name: source.name,
              author: '',
              scale: typeof res.scale === 'number' ? res.scale : 0,
              coverage: EMPTY_COVERAGE,
              decodedBytes: 0,
              messages: appendUnique(engineMsgs, res.messages),
            };
          rep.messages = appendUnique(rep.messages, clientMsgs);

          // The new pack is live: its watch replaces the old one.
          stopWatch?.();
          stopWatch = watchOff;
          watchOff = null;
          current = { key, source, root: det.root };
          setStoredFolder(null);

          setReport(rep);
          setLoaded({
            name: source.name,
            scale: rep.scale,
            kind: source.kind,
            inferred: !det.hasManifest,
            live: Boolean(stopWatch) && (source.kind !== 'dev' || Boolean(import.meta.hot)),
          });
          setLastChange(null);

          const label = packLabel(rep.name || source.name, rep.scale);
          const patch: Partial<GfxSettings> = { selectedPack: source.name, packSource: source.kind };
          const first = !d.getGfx().seenFirstPack;
          if (first) Object.assign(patch, { mode: 'split', split: 0.5, seenFirstPack: true });
          depsRef.current.updateGfx(patch);
          if (first) {
            depsRef.current.showToast(
              `HD pack ${label} loaded, shown in Split view. F2 switches EGA / HD, Shift+F2 toggles Split.`,
            );
          } else if (!opts.auto && !opts.quiet) {
            depsRef.current.showToast(`HD pack ${label} loaded (${SOURCE_LABEL[source.kind]})`);
          }

          if (opts.persist) {
            void opts.persist().then((ok) => {
              if (!ok) depsRef.current.showToast('The pack is loaded, but could not be kept for the next visit');
            });
          }

          // Edits made while it loaded.
          for (const [path, c] of pendingChanges) {
            pendingChanges.delete(path);
            if (c.key === key) queueChange(c, path);
          }
        } catch (err) {
          if (signal.aborted || isAbortError(err)) return;
          clearLoadingFlag();
          const msg = errMsg(err);
          console.warn(`HD pack ${source.name} failed to load:`, err);
          if (source.kind === 'folder-handle' && isNotFoundError(err)) {
            setStoredFolder({ name: source.name, state: 'missing' });
            depsRef.current.showToast(`HD pack folder ${source.name} was not found`);
          } else {
            setError(`${source.name}: ${msg}`);
            depsRef.current.showToast(`HD pack ${source.name} could not be loaded: ${msg}`);
          }
        } finally {
          watchOff?.();
          // A superseding load or an unload owns the busy flag and progress now.
          if (!signal.aborted) {
            setProgress(null);
            depsRef.current.setHdPackBusy(false);
          }
        }
      };

      const me: Inflight = { ctrl, promise: body(), key, name: source.name, kind: source.kind, source };
      inflight = me;
      try {
        await me.promise;
      } finally {
        if (inflight === me) inflight = null;
      }
    },
    [setLoaded, queueChange, onSourceChanges],
  );
  runLoadRef.current = runLoad;

  const ensureSupported = (): boolean => {
    if (!hdPackSupported()) {
      depsRef.current.showToast('This engine build cannot load HD packs yet');
      return false;
    }
    return true;
  };

  const loadPack = useCallback(
    async (name: string) => {
      if (!ensureSupported()) return;
      const list = await refreshList();
      if (!list.some((p) => p.name === name)) {
        setError(`Pack ${name} is no longer in build/hdpacks`);
        return;
      }
      setSkippedAutoLoad(false);
      await runLoad(devPackSource(name), { auto: false, persist: null });
    },
    [refreshList, runLoad],
  );

  const makeFolderSource = useCallback(
    (handle: FileSystemDirectoryHandle) =>
      folderHandleSource(handle, {
        onError: (err) => {
          if (isNotFoundError(err) && current?.source.name === handle.name) {
            setStoredFolder({ name: handle.name, state: 'missing' });
            setLastChange({ text: `Folder ${handle.name} is gone`, at: Date.now(), level: 'error' });
          } else {
            console.warn('HD pack folder poll failed:', err);
          }
        },
      }),
    [],
  );

  const openZip = useCallback(
    async (file: File) => {
      if (!ensureSupported()) return;
      setSkippedAutoLoad(false);
      const name = zipDisplayName(file.name);
      await runLoad(zipSource(file, name, 'zip'), {
        auto: false,
        persist: () => storeZipPack('zip', name, file),
      });
    },
    [runLoad],
  );

  const openFolderHandle = useCallback(
    async (handle: FileSystemDirectoryHandle) => {
      if (!ensureSupported()) return;
      setSkippedAutoLoad(false);
      await runLoad(makeFolderSource(handle), { auto: false, persist: () => storeFolderPack(handle) });
    },
    [runLoad, makeFolderSource],
  );

  const openFolderFiles = useCallback(
    async (name: string, items: FolderItem[]) => {
      if (!ensureSupported()) return;
      setSkippedAutoLoad(false);
      await runLoad(folderItemsSource(name, items), {
        auto: false,
        persist: async () => {
          try {
            const zip = await buildStoredZip(items.map((i) => ({ path: i.path, data: i.file, mtimeMs: i.mtimeMs })));
            return await storeZipPack('files', name, zip);
          } catch (err) {
            console.warn('Could not repack the folder:', err);
            return false;
          }
        },
      });
    },
    [runLoad],
  );

  /** Restores the remembered pack, or offers to reconnect a folder that needs permission. */
  const restoreStored = useCallback(
    async (st: StoredPack, auto: boolean): Promise<void> => {
      if ('zip' in st) {
        await runLoad(zipSource(st.zip, st.meta.name, st.meta.kind), { auto, persist: null });
        return;
      }
      let perm = storedPermission ?? 'prompt';
      if (perm !== 'granted' && launchPermission) perm = await launchPermission.catch(() => 'prompt' as const);
      if (perm === 'granted') {
        storedPermission = 'granted';
        await runLoad(makeFolderSource(st.dir), { auto, persist: null });
      } else {
        setStoredFolder({ name: st.meta.name, state: 'prompt' });
        if (auto) depsRef.current.showToast(permissionText(st.meta.name));
      }
    },
    [runLoad, makeFolderSource],
  );

  const requestStoredPermission = useCallback(() => {
    const st = storedRef.current;
    if (!st || !('dir' in st) || storedPermission === 'granted' || launchPermission) return;
    if (depsRef.current.getGfx().packSource === 'dev') return;
    try {
      // Synchronous call inside the click: the user activation is still valid.
      launchPermission = st.dir.requestPermission?.({ mode: 'read' }) ?? null;
    } catch (err) {
      console.warn('requestPermission failed:', err);
      launchPermission = null;
    }
  }, []);

  const reconnectFolder = useCallback(() => {
    const st = storedRef.current;
    if (!st || !('dir' in st)) return;
    let p: Promise<PermissionState> | null = null;
    try {
      p = st.dir.requestPermission?.({ mode: 'read' }) ?? Promise.resolve('granted' as const);
    } catch (err) {
      depsRef.current.showToast(`Could not ask for the folder: ${errMsg(err)}`);
      return;
    }
    void p.then(
      (state) => {
        storedPermission = state;
        if (state === 'granted') {
          setStoredFolder(null);
          void runLoad(makeFolderSource(st.dir), { auto: false, persist: null });
        } else {
          depsRef.current.showToast(`No access to folder ${st.meta.name}`);
        }
      },
      (err: unknown) => depsRef.current.showToast(`Could not ask for the folder: ${errMsg(err)}`),
    );
  }, [runLoad, makeFolderSource]);

  const forgetStored = useCallback(() => {
    storedRef.current = null;
    storedPromise = Promise.resolve(null);
    storedPermission = null;
    launchPermission = null;
    setStoredFolder(null);
    void forgetStoredPack();
    const g = depsRef.current.getGfx();
    if (g.packSource && g.packSource !== 'dev') depsRef.current.updateGfx({ packSource: null, selectedPack: null });
  }, []);

  const reload = useCallback(async () => {
    const src = current?.source ?? inflight?.source ?? null;
    if (src) {
      if (src.kind === 'dev') await loadPack(src.name);
      else await runLoad(src, { auto: false, persist: null });
      return;
    }
    const name = choosePack(packsRef.current, depsRef.current.getGfx().selectedPack)?.name ?? null;
    if (name) await loadPack(name);
  }, [loadPack, runLoad]);

  const unload = useCallback(() => {
    inflight?.ctrl.abort();
    clearLoadingFlag();
    stopWatch?.();
    stopWatch = null;
    current = null;
    pendingChanges.clear();
    safeCall(() => hdPackUnload());
    const wasKind = loadedRef.current?.kind ?? null;
    setLoaded(null);
    setReport(null);
    setProgress(null);
    setLastChange(null);
    setError(null);
    if (wasKind !== null && wasKind !== 'dev') forgetStored();
    depsRef.current.setHdPackBusy(false);
    depsRef.current.refreshGfxStateSoon();
  }, [setLoaded, forgetStored]);

  const refreshReport = useCallback(() => {
    const r = safeReport();
    if (r) setReport(r);
  }, []);

  // Auto-load once per page, after the engine is up: the remembered pack or a
  // dev-server pack, whichever the saved settings point at.
  const { engineRunning, hdAvailable } = deps;
  useEffect(() => {
    if (!engineRunning || !hdAvailable || autoLoadStarted) return;
    autoLoadStarted = true;
    const supported = hdPackSupported();
    setCanLoad(supported);
    void (async () => {
      const [list, stored] = await Promise.all([refreshList(), readStoredOnce()]);
      storedRef.current = stored;
      if (!supported || (list.length === 0 && !stored)) return;
      if (readLoadingFlag() !== null) {
        // The previous load never reached commit or a handled failure (crash, hang,
        // reload): skip this once, the user can still load it from the dock.
        clearLoadingFlag();
        setSkippedAutoLoad(true);
        if (stored && 'dir' in stored) setStoredFolder({ name: stored.meta.name, state: 'prompt' });
        return;
      }
      const g = depsRef.current.getGfx();
      const useStored = stored !== null && (g.packSource !== 'dev' || list.length === 0);
      if (useStored) {
        await restoreStored(stored, true);
        return;
      }
      const pick = choosePack(list, g.selectedPack);
      if (pick) await runLoad(devPackSource(pick.name), { auto: true, persist: null });
    })();
  }, [engineRunning, hdAvailable, refreshList, runLoad, restoreStored]);

  // Dev server: keep the pack list fresh when folders or files come and go.
  useEffect(() => {
    if (!engineRunning) return;
    let listTimer: number | null = null;
    const off = onDevPackChanged((e) => {
      if (e.kind === 'change' && packsRef.current.some((p) => p.name === e.pack)) return;
      if (listTimer !== null) window.clearTimeout(listTimer);
      listTimer = window.setTimeout(() => {
        listTimer = null;
        void refreshList();
      }, 400);
    });
    return () => {
      off();
      if (listTimer !== null) window.clearTimeout(listTimer);
    };
  }, [engineRunning, refreshList]);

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
    openZip,
    openFolderHandle,
    openFolderFiles,
    storedFolder,
    reconnectFolder,
    requestStoredPermission,
    forgetStored,
    reload,
    unload,
    refreshList,
    refreshReport,
  };
}

interface LoadOpts {
  auto: boolean;
  /** Keeps the source for the next visit after a successful load. */
  persist: (() => Promise<boolean>) | null;
  /** No "loaded" toast (live reload of pack.json). */
  quiet?: boolean;
}
