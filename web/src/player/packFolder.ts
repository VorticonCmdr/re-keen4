/**
 * Folder sources for HD packs: a File System Access directory handle (with live
 * reload by polling), a webkitdirectory file list, and folders dropped on the
 * page. Framework-free; the poller's change detection runs against any
 * PollDir, so node --test can drive it with a fake directory.
 */
import {
  fileListSource,
  type PackChangeKind,
  type PackFile,
  type PackSource,
} from './packSources.ts';

// ---------------------------------------------------------------------------
// Feature detection (never the user agent)
// ---------------------------------------------------------------------------

export function hasDirectoryPicker(): boolean {
  return typeof window !== 'undefined' && typeof window.showDirectoryPicker === 'function';
}

export function hasWebkitDirectory(): boolean {
  return typeof HTMLInputElement !== 'undefined' && 'webkitdirectory' in HTMLInputElement.prototype;
}

export function isNotFoundError(err: unknown): boolean {
  return err instanceof Error && err.name === 'NotFoundError';
}

function ignoredName(name: string): boolean {
  return name.startsWith('.') || name.startsWith('_') || name === '__MACOSX';
}

/** Files a pack can use; everything else is never listed or polled. */
function wantedFile(name: string): boolean {
  return name.toLowerCase() === 'pack.json' || /\.png$/i.test(name);
}

// ---------------------------------------------------------------------------
// Change detection
// ---------------------------------------------------------------------------

export interface FileStat {
  size: number;
  lastModified: number;
}

export interface PollEntry {
  /** Throws a NotFoundError when the file is gone. */
  stat(): Promise<FileStat>;
}

export interface PollDir {
  /** Every file of interest, by path. */
  enumerate(): Promise<Map<string, PollEntry>>;
}

export type FolderChange = { path: string; kind: PackChangeKind };

export interface FolderPollerOptions {
  /** Files checked on every scan (pack.json and the sheets); others go round-robin. */
  isHot?: (path: string) => boolean;
  /** Round-robin batch size per scan. */
  batch?: number;
}

const same = (a: FileStat, b: FileStat) => a.size === b.size && a.lastModified === b.lastModified;

/**
 * Polling change detector. Each scan re-enumerates the folder; a path that
 * disappeared (or whose stat throws NotFoundError) is reported removed at once.
 * A file counts as changed or added only when its (lastModified, size) differs
 * from the last accepted one and is the same on two consecutive polls, so a
 * file still being written is not picked up half-way. Hot files and files with
 * a pending change are stat'ed every scan; the rest round-robin in batches.
 * Scans never overlap: a scan requested while one runs runs once afterwards.
 */
export class FolderPoller {
  private known = new Map<string, FileStat>();
  private candidates = new Map<string, FileStat>();
  private cursor = 0;
  private running: Promise<void> | null = null;
  private again = false;
  private readonly isHot: (path: string) => boolean;
  private readonly batch: number;
  private readonly dir: PollDir;
  private readonly onChanges: (changes: FolderChange[]) => void;

  constructor(dir: PollDir, onChanges: (changes: FolderChange[]) => void, opts: FolderPollerOptions = {}) {
    this.dir = dir;
    this.onChanges = onChanges;
    this.isHot = opts.isHot ?? ((p) => !p.includes('/'));
    this.batch = Math.max(1, opts.batch ?? 32);
  }

  /** The state the pack was loaded with (no events for it). */
  seed(files: readonly PackFile[]): void {
    for (const f of files) this.known.set(f.path, { size: f.size, lastModified: f.mtimeMs });
  }

  /** Runs one scan, or queues one when a scan is in progress; resolves when done. */
  scan(): Promise<void> {
    if (this.running) {
      this.again = true;
      return this.running;
    }
    const run = async () => {
      try {
        do {
          this.again = false;
          await this.scanOnce();
        } while (this.again);
      } finally {
        this.running = null;
      }
    };
    this.running = run();
    return this.running;
  }

  get busy(): boolean {
    return this.running !== null;
  }

  private async scanOnce(): Promise<void> {
    const entries = await this.dir.enumerate();
    const changes: FolderChange[] = [];
    const removed = (path: string) => {
      if (this.known.delete(path)) changes.push({ path, kind: 'unlink' });
      this.candidates.delete(path);
    };
    for (const path of [...this.known.keys()]) if (!entries.has(path)) removed(path);
    for (const path of [...this.candidates.keys()]) if (!entries.has(path)) this.candidates.delete(path);

    const toStat: string[] = [];
    const picked = new Set<string>();
    const pick = (p: string) => {
      if (!picked.has(p)) {
        picked.add(p);
        toStat.push(p);
      }
    };
    const cold: string[] = [];
    for (const path of entries.keys()) {
      if (!this.known.has(path) || this.candidates.has(path) || this.isHot(path)) pick(path);
      else cold.push(path);
    }
    cold.sort();
    if (cold.length > 0) {
      if (this.cursor >= cold.length) this.cursor = 0;
      const n = Math.min(this.batch, cold.length);
      for (let i = 0; i < n; i++) pick(cold[(this.cursor + i) % cold.length]);
      this.cursor = (this.cursor + n) % cold.length;
    }

    for (const path of toStat) {
      const entry = entries.get(path)!;
      let st: FileStat;
      try {
        st = await entry.stat();
      } catch (err) {
        if (isNotFoundError(err)) removed(path);
        // Anything else (a file locked mid-save): try again next scan.
        continue;
      }
      const prev = this.known.get(path);
      if (prev && same(prev, st)) {
        this.candidates.delete(path);
        continue;
      }
      const cand = this.candidates.get(path);
      if (cand && same(cand, st)) {
        this.known.set(path, st);
        this.candidates.delete(path);
        changes.push({ path, kind: prev ? 'change' : 'add' });
      } else {
        this.candidates.set(path, st);
      }
    }
    if (changes.length > 0) this.onChanges(changes);
  }
}

// ---------------------------------------------------------------------------
// Directory handles
// ---------------------------------------------------------------------------

/** Every wanted file under `dir`, by '/'-joined path. Skips ignored names. */
export async function walkDirectoryHandle(
  dir: FileSystemDirectoryHandle,
  prefix = '',
  out = new Map<string, FileSystemFileHandle>(),
  depth = 0,
): Promise<Map<string, FileSystemFileHandle>> {
  if (depth > 8) return out;
  const subdirs: [string, FileSystemDirectoryHandle][] = [];
  for await (const [name, h] of dir.entries()) {
    if (ignoredName(name)) continue;
    if (h.kind === 'directory') subdirs.push([name, h as FileSystemDirectoryHandle]);
    else if (wantedFile(name)) out.set(prefix + name, h as FileSystemFileHandle);
  }
  for (const [name, h] of subdirs) await walkDirectoryHandle(h, `${prefix}${name}/`, out, depth + 1);
  return out;
}

export interface FolderWatchOptions {
  /** Pack root inside the folder (from detectPackRoot): files directly in it are polled every second. */
  root?: string;
  intervalMs?: number;
  batch?: number;
  onError?: (err: unknown) => void;
}

/** A pack source over a directory handle, with live reload by polling. */
export function folderHandleSource(handle: FileSystemDirectoryHandle, watchOpts: FolderWatchOptions = {}): PackSource & {
  handle: FileSystemDirectoryHandle;
  setRoot(root: string): void;
} {
  let files = new Map<string, FileSystemFileHandle>();
  let root = watchOpts.root ?? '';
  let lastListing: PackFile[] = [];

  const stat = async (h: FileSystemFileHandle): Promise<FileStat> => {
    const f = await h.getFile();
    return { size: f.size, lastModified: f.lastModified };
  };

  return {
    kind: 'folder-handle',
    name: handle.name,
    handle,
    setRoot(r: string) {
      root = r;
    },
    async list() {
      files = await walkDirectoryHandle(handle);
      const out: PackFile[] = [];
      for (const [path, h] of files) {
        try {
          const st = await stat(h);
          out.push({ path, size: st.size, mtimeMs: st.lastModified });
        } catch (err) {
          if (!isNotFoundError(err)) throw err;
        }
      }
      lastListing = out;
      return out;
    },
    async read(path) {
      let h = files.get(path);
      if (!h) {
        files = await walkDirectoryHandle(handle);
        h = files.get(path);
      }
      if (!h) {
        const e = new Error(`${path} is no longer in the folder`);
        e.name = 'NotFoundError';
        throw e;
      }
      return new Uint8Array(await (await h.getFile()).arrayBuffer());
    },
    watch(cb) {
      const dir: PollDir = {
        async enumerate() {
          files = await walkDirectoryHandle(handle);
          const m = new Map<string, PollEntry>();
          for (const [path, h] of files) m.set(path, { stat: () => stat(h) });
          return m;
        },
      };
      const isHot = (p: string) => {
        const rel = root === '' ? p : p.startsWith(`${root}/`) ? p.slice(root.length + 1) : null;
        return rel !== null && !rel.includes('/');
      };
      const poller = new FolderPoller(dir, cb, { isHot, batch: watchOpts.batch });
      poller.seed(lastListing);
      return startPolling(poller, watchOpts.intervalMs ?? 1000, watchOpts.onError);
    },
  };
}

/**
 * Runs a poller every `intervalMs` while the tab is visible, and at once when
 * the window gains focus or the tab becomes visible. Returns a stop function.
 */
export function startPolling(poller: FolderPoller, intervalMs: number, onError?: (err: unknown) => void): () => void {
  let stopped = false;
  let timer: number | null = null;
  const visible = () => typeof document === 'undefined' || document.visibilityState === 'visible';
  const kick = () => {
    if (stopped || !visible()) return;
    poller.scan().catch((err: unknown) => onError?.(err));
  };
  const arm = () => {
    if (timer !== null) window.clearInterval(timer);
    timer = visible() ? window.setInterval(kick, intervalMs) : null;
  };
  const onVisibility = () => {
    arm();
    kick();
  };
  window.addEventListener('focus', kick);
  document.addEventListener('visibilitychange', onVisibility);
  arm();
  return () => {
    stopped = true;
    if (timer !== null) window.clearInterval(timer);
    window.removeEventListener('focus', kick);
    document.removeEventListener('visibilitychange', onVisibility);
  };
}

/** Opens the directory picker; null when the user cancels. */
export async function pickDirectory(): Promise<FileSystemDirectoryHandle | null> {
  if (!window.showDirectoryPicker) return null;
  try {
    return await window.showDirectoryPicker({ id: 'ck4-hdpack', mode: 'read' });
  } catch (err) {
    if (err instanceof Error && err.name === 'AbortError') return null;
    throw err;
  }
}

// ---------------------------------------------------------------------------
// File lists (webkitdirectory) and dropped folders
// ---------------------------------------------------------------------------

/** One file of a picked or dropped folder; `path` starts with the folder name. */
export interface FolderItem {
  path: string;
  file: Blob;
  mtimeMs: number;
}

/** Folder name and pack files from <input webkitdirectory> (uses webkitRelativePath). */
export function itemsFromInputFiles(list: FileList | readonly File[]): { name: string; items: FolderItem[] } | null {
  const files = Array.from(list);
  if (files.length === 0) return null;
  const all = files.map((f) => ({ path: f.webkitRelativePath || f.name, file: f as Blob, mtimeMs: f.lastModified }));
  const first = all[0].path.split('/')[0];
  const name = all.every((i) => i.path.startsWith(`${first}/`)) ? first : 'folder';
  const items = all.filter((i) => {
    const parts = i.path.split('/');
    return !parts.some(ignoredName) && wantedFile(parts[parts.length - 1]);
  });
  return { name, items };
}

/** A source over picked or dropped folder files. */
export function folderItemsSource(name: string, items: readonly FolderItem[]): PackSource {
  return fileListSource(name, items);
}

function readAllEntries(reader: FileSystemDirectoryReader): Promise<FileSystemEntry[]> {
  // Chrome returns at most 100 entries per call: read until an empty batch.
  return new Promise((resolve, reject) => {
    const all: FileSystemEntry[] = [];
    const step = () =>
      reader.readEntries((batch) => {
        if (batch.length === 0) resolve(all);
        else {
          all.push(...batch);
          step();
        }
      }, reject);
    step();
  });
}

function entryFile(entry: FileSystemFileEntry): Promise<File> {
  return new Promise((resolve, reject) => entry.file(resolve, reject));
}

/** Every wanted file under a dropped directory entry, paths starting with its name. */
export async function filesFromDirectoryEntry(dir: FileSystemDirectoryEntry): Promise<FolderItem[]> {
  const out: FolderItem[] = [];
  const walk = async (d: FileSystemDirectoryEntry, prefix: string, depth: number) => {
    if (depth > 8) return;
    for (const e of await readAllEntries(d.createReader())) {
      if (ignoredName(e.name)) continue;
      if (e.isDirectory) await walk(e as FileSystemDirectoryEntry, `${prefix}${e.name}/`, depth + 1);
      else if (e.isFile && wantedFile(e.name)) {
        const file = await entryFile(e as FileSystemFileEntry);
        out.push({ path: prefix + e.name, file, mtimeMs: file.lastModified });
      }
    }
  };
  await walk(dir, `${dir.name}/`, 0);
  return out;
}

/** What one dropped item offered, captured synchronously inside the drop event. */
export interface DroppedItem {
  file: File | null;
  entry: FileSystemEntry | null;
  handle: Promise<FileSystemHandle | null> | null;
}

/** Must run inside the drop event handler, before any await. */
export function collectDroppedItems(dt: DataTransfer): DroppedItem[] {
  const out: DroppedItem[] = [];
  const items = dt.items ? Array.from(dt.items) : [];
  if (items.length === 0) {
    for (const f of Array.from(dt.files)) out.push({ file: f, entry: null, handle: null });
    return out;
  }
  for (const it of items) {
    if (it.kind !== 'file') continue;
    let handle: Promise<FileSystemHandle | null> | null = null;
    try {
      handle = typeof it.getAsFileSystemHandle === 'function' ? it.getAsFileSystemHandle() : null;
    } catch {
      handle = null;
    }
    let entry: FileSystemEntry | null = null;
    try {
      entry = typeof it.webkitGetAsEntry === 'function' ? it.webkitGetAsEntry() : null;
    } catch {
      entry = null;
    }
    out.push({ file: it.getAsFile(), entry, handle });
  }
  return out;
}

export type DropRoute =
  | { kind: 'zip'; file: File }
  | { kind: 'folder-handle'; handle: FileSystemDirectoryHandle }
  | { kind: 'entry'; entry: FileSystemDirectoryEntry }
  | { kind: 'images' }
  | { kind: 'other' };

const isZipName = (name: string) => /\.zip$/i.test(name);

/** Decides what a drop is: a zip, a folder (handle or entry), loose images, or something else. */
export async function routeDrop(items: readonly DroppedItem[]): Promise<DropRoute> {
  const zip = items.find((i) => i.file && (isZipName(i.file.name) || i.file.type === 'application/zip'));
  if (zip?.file && !(zip.entry && zip.entry.isDirectory)) return { kind: 'zip', file: zip.file };
  for (const it of items) {
    if (it.entry && !it.entry.isDirectory) continue;
    if (it.handle) {
      try {
        const h = await it.handle;
        if (h && h.kind === 'directory') return { kind: 'folder-handle', handle: h as FileSystemDirectoryHandle };
      } catch {
        // fall back to the entry
      }
    }
    if (it.entry && it.entry.isDirectory) return { kind: 'entry', entry: it.entry as FileSystemDirectoryEntry };
  }
  const files = items.map((i) => i.file).filter((f): f is File => f !== null);
  if (files.length > 0 && files.every((f) => /\.png$/i.test(f.name))) return { kind: 'images' };
  return { kind: 'other' };
}
