/**
 * Browser-side sources for HD packs. Framework-free.
 *
 * In development the Vite server lists and serves the folders under
 * build/hdpacks/ at /@keen4-hdpack/ and pushes "ck4:hd-changed" over HMR when
 * a file changes. In a production build that endpoint does not exist (the
 * server answers with index.html or a 404), which listDevPacks reports as
 * "no dev packs", silently.
 */

export type PackFile = { path: string; size: number; mtimeMs: number };
/**
 * Where the dev server found pack.json: at the top of the folder, one folder
 * down, or nowhere (a recognisable layout; the engine infers the scale).
 */
export type PackManifestPlace = 'root' | 'nested' | 'none';
export type PackListing = {
  name: string;
  mtimeMs: number;
  files: PackFile[];
  /** Dev-server listings only; absent from older servers (means 'root'). */
  manifest?: PackManifestPlace;
};
export type PackChangeKind = 'change' | 'add' | 'unlink';
export type PackChangeEvent = { pack: string; path: string; kind: PackChangeKind };

/** Where a pack comes from. */
export type PackSourceKind = 'dev' | 'folder-handle' | 'files' | 'zip';

/**
 * One pack, wherever it lives. Paths are the source's own ('/'-separated,
 * relative to what the user picked, a wrapping folder included); detectPackRoot
 * finds the pack inside them.
 */
export interface PackSource {
  kind: PackSourceKind;
  /** Shown to the user: folder or zip name, or the dev pack's folder name. */
  name: string;
  list(): Promise<PackFile[]>;
  read(path: string, signal?: AbortSignal): Promise<Uint8Array>;
  /** Live reload: reports changed, added and removed files; returns an unsubscribe. */
  watch?(cb: (changes: { path: string; kind: PackChangeKind }[]) => void): () => void;
}

/** The receiving end of a pack load (the wasm hd_pack_* exports, wrapped). */
export interface PackSink {
  begin(manifestJson: string): Promise<void> | void;
  putFile(path: string, bytes: Uint8Array): Promise<unknown> | unknown;
  commit(): Promise<unknown> | unknown;
  abort(): void;
}

export type LoadPackOptions = {
  /** Fetches one file of the pack; defaults to fetchDevPackFile. */
  fetchFile?: (pack: string, path: string, signal?: AbortSignal) => Promise<Uint8Array>;
  /** Called after each file is handed to the sink (and once at 0 before the first). */
  onProgress?: (done: number, total: number, currentPath: string) => void;
  /** Called for a file that could not be fetched or that the sink threw on; the load goes on. */
  onFileError?: (path: string, error: unknown) => void;
  signal?: AbortSignal;
  /** Parallel fetches; default 8. */
  concurrency?: number;
};

const IS_DEV = Boolean((import.meta as { env?: { DEV?: boolean } }).env?.DEV);
const PACK_BASE = IS_DEV ? '/@keen4-hdpack/' : './hdpacks/';
const LIST_ENDPOINT = IS_DEV ? '/@keen4-hdpack/' : './hdpacks/index.json';
const HD_CHANGED_EVENT = 'ck4:hd-changed';

/** Asset folder names and their aliases, as the engine accepts them, by canonical name. */
const PACK_DIR_ALIASES: Record<string, string> = {
  tile16: 'tile16', tiles16: 'tile16', tile16s: 'tile16',
  tile16m: 'tile16m', tiles16m: 'tile16m', tile16ms: 'tile16m',
  tile8: 'tile8', tiles8: 'tile8', tile8s: 'tile8',
  tile8m: 'tile8m', tiles8m: 'tile8m', tile8ms: 'tile8m',
  sprites: 'sprites', sprite: 'sprites',
  pics: 'pics', pic: 'pics', pictures: 'pics', picture: 'pics',
  picm: 'picm', picms: 'picm',
  fonts: 'fonts', font: 'fonts',
};
/** Top-level names a pack may contain; anything else first is a wrapping pack-root folder. */
const PACK_DIRS = new Set(Object.keys(PACK_DIR_ALIASES));
/** pack.json and the sheets (tile class names and aliases, .png). */
const PACK_ROOT_FILES = new Set([
  'pack.json',
  ...Object.entries(PACK_DIR_ALIASES)
    .filter(([, c]) => c.startsWith('tile'))
    .map(([a]) => `${a}.png`),
]);

function isPackFile(v: unknown): v is PackFile {
  if (!v || typeof v !== 'object') return false;
  const f = v as Record<string, unknown>;
  return typeof f.path === 'string' && typeof f.size === 'number' && typeof f.mtimeMs === 'number';
}

function isPackListing(v: unknown): v is PackListing {
  if (!v || typeof v !== 'object') return false;
  const p = v as Record<string, unknown>;
  return (
    typeof p.name === 'string' &&
    typeof p.mtimeMs === 'number' &&
    Array.isArray(p.files) &&
    p.files.every(isPackFile) &&
    (p.manifest === undefined || p.manifest === 'root' || p.manifest === 'nested' || p.manifest === 'none')
  );
}

function encodePackUrl(pack: string, path: string): string {
  return PACK_BASE + [pack, ...path.split('/')].map(encodeURIComponent).join('/');
}

/**
 * Lists the packs the dev server finds under build/hdpacks/ (or static ./hdpacks/index.json in prod).
 * Resolves to an empty array, without logging, when the endpoint is missing, fails or answers
 * with something other than the expected JSON.
 */
export async function listDevPacks(): Promise<PackListing[]> {
  try {
    const res = await fetch(LIST_ENDPOINT, { cache: 'no-store' });
    if (!res.ok) return [];
    if (!/application\/json/i.test(res.headers.get('content-type') ?? '')) return [];
    const body: unknown = await res.json();
    if (!body || typeof body !== 'object') return [];
    const packs = (body as { packs?: unknown }).packs;
    if (!Array.isArray(packs)) return [];
    return packs.filter(isPackListing);
  } catch {
    return [];
  }
}

/** Fetches one file of a dev pack. Throws on HTTP errors and HTML answers. */
export async function fetchDevPackFile(pack: string, path: string, signal?: AbortSignal): Promise<Uint8Array> {
  const res = await fetch(encodePackUrl(pack, path), { cache: 'no-store', signal });
  if (!res.ok) throw new Error(`HTTP ${res.status} fetching ${pack}/${path}`);
  if (/text\/html/i.test(res.headers.get('content-type') ?? '')) {
    throw new Error(`${pack}/${path}: server returned an HTML page`);
  }
  return new Uint8Array(await res.arrayBuffer());
}

/**
 * Canonical in-pack path: forward slashes, lower-case directory names and
 * extension, a wrapping pack-root folder dropped ("MyPack/Sprites/0130.PNG" ->
 * "sprites/0130.png"). Null for files a pack never uses: dotfiles, names
 * starting with "_", anything under __MACOSX, and files other than .png and
 * pack.json.
 */
export function normalisePackPath(path: string): string | null {
  const parts = path.replace(/\\/g, '/').split('/').filter((p) => p !== '' && p !== '.');
  if (parts.length === 0) return null;
  if (parts.some((p) => p === '..' || p.startsWith('.') || p.startsWith('_') || p === '__MACOSX')) {
    return null;
  }
  const dirs = parts.slice(0, -1).map((d) => d.toLowerCase());
  let base = parts[parts.length - 1];
  const dot = base.lastIndexOf('.');
  if (dot <= 0) return null;
  base = base.slice(0, dot) + base.slice(dot).toLowerCase();
  if (base.toLowerCase() === 'pack.json') base = 'pack.json';
  else if (!base.endsWith('.png')) return null;

  // Drop one wrapping folder, e.g. the folder name kept by a zip or a drag-and-drop.
  if (dirs.length > 0 && !PACK_DIRS.has(dirs[0])) {
    const rest = dirs.slice(1);
    const isKnownRootFile = rest.length === 0 && PACK_ROOT_FILES.has(base.toLowerCase());
    if (isKnownRootFile || (rest.length > 0 && PACK_DIRS.has(rest[0]))) dirs.shift();
  }
  if (dirs.length === 0 && PACK_ROOT_FILES.has(base.toLowerCase())) base = base.toLowerCase();
  return [...dirs, base].join('/');
}

function loadPriority(normalised: string): number {
  if (normalised === 'pack.json') return 0;
  const slash = normalised.indexOf('/');
  if (slash < 0) return 2; // a sheet at the pack root
  const dir = PACK_DIR_ALIASES[normalised.slice(0, slash)] ?? '';
  switch (dir) {
    case 'fonts':
      return 1;
    case 'tile16':
    case 'tile16m':
    case 'tile8':
    case 'tile8m':
      return 3;
    case 'sprites':
      return 4;
    case 'pics':
    case 'picm':
      return 5;
    default:
      return 6;
  }
}

/**
 * Load order: pack.json, fonts, tile sheets, single tiles, sprites, pictures,
 * anything else; alphabetical within a group. Ignored files are dropped.
 */
export function orderPackFiles(files: PackFile[]): PackFile[] {
  const keyed: { f: PackFile; n: string; p: number }[] = [];
  for (const f of files) {
    const n = normalisePackPath(f.path);
    if (n !== null) keyed.push({ f, n, p: loadPriority(n) });
  }
  keyed.sort((a, b) => a.p - b.p || (a.n < b.n ? -1 : a.n > b.n ? 1 : 0));
  return keyed.map((k) => k.f);
}

/**
 * Subscribes to the dev server's pack change events. The returned function
 * unsubscribes; outside the dev server both are no-ops.
 */
export function onDevPackChanged(cb: (e: PackChangeEvent) => void): () => void {
  const hot = import.meta.hot;
  if (!hot) return () => {};
  const handler = (data: unknown) => {
    if (!data || typeof data !== 'object') return;
    const d = data as Record<string, unknown>;
    if (
      typeof d.pack === 'string' &&
      typeof d.path === 'string' &&
      (d.kind === 'change' || d.kind === 'add' || d.kind === 'unlink')
    ) {
      cb({ pack: d.pack, path: d.path, kind: d.kind });
    }
  };
  hot.on(HD_CHANGED_EVENT, handler);
  return () => hot.off(HD_CHANGED_EVENT, handler);
}

/** Resolves on the next macrotask, so rendering and input run between files. */
function yieldToEventLoop(): Promise<void> {
  return new Promise((resolve) => {
    if (typeof MessageChannel !== 'undefined') {
      const ch = new MessageChannel();
      ch.port1.onmessage = () => {
        ch.port1.close();
        resolve();
      };
      ch.port2.postMessage(null);
    } else {
      setTimeout(resolve, 0);
    }
  });
}

function abortError(): Error {
  try {
    return new DOMException('HD pack load aborted', 'AbortError');
  } catch {
    const e = new Error('HD pack load aborted');
    e.name = 'AbortError';
    return e;
  }
}

/**
 * Feeds a pack into a sink: begin(pack.json), then every other file in
 * orderPackFiles order (fetched up to `concurrency` at a time, handed to the
 * sink one at a time with a yield to the event loop after each), then commit.
 * Resolves to commit()'s result. On abort the sink's abort() is called and
 * the promise rejects with an AbortError; a failure in begin or commit also
 * aborts the sink and rejects. A file that fails to fetch is reported through
 * onFileError and skipped.
 */
export async function loadPackInto(
  sink: PackSink,
  listing: PackListing,
  opts: LoadPackOptions = {},
): Promise<unknown> {
  const { signal, onProgress, onFileError } = opts;
  const fetchFile = opts.fetchFile ?? fetchDevPackFile;
  const concurrency = Math.max(1, Math.floor(opts.concurrency ?? 8));

  const ordered = orderPackFiles(listing.files);
  const manifest = ordered.find((f) => normalisePackPath(f.path) === 'pack.json');
  const rest = ordered.filter((f) => f !== manifest);
  const total = ordered.length;
  let done = 0;
  let begun = false;

  const throwIfAborted = () => {
    if (signal?.aborted) throw abortError();
  };

  try {
    throwIfAborted();
    onProgress?.(0, total, '');
    let manifestJson = '{}';
    if (manifest) {
      const bytes = await fetchFile(listing.name, manifest.path, signal);
      manifestJson = new TextDecoder().decode(bytes);
      throwIfAborted();
    }
    await sink.begin(manifestJson);
    begun = true;
    if (manifest) {
      done++;
      onProgress?.(done, total, manifest.path);
    }

    // Fetches run ahead in parallel; results are delivered strictly in order.
    const results: Promise<Uint8Array | Error>[] = new Array(rest.length);
    let next = 0;
    const startFetch = (i: number) => {
      const f = rest[i];
      results[i] = fetchFile(listing.name, f.path, signal).catch((e: unknown) =>
        e instanceof Error ? e : new Error(String(e)),
      );
    };
    while (next < rest.length && next < concurrency) startFetch(next++);

    for (let i = 0; i < rest.length; i++) {
      const f = rest[i];
      const got = await results[i];
      results[i] = undefined as unknown as Promise<Uint8Array | Error>; // release the bytes
      if (next < rest.length) startFetch(next++);
      throwIfAborted();
      const path = normalisePackPath(f.path) ?? f.path;
      if (got instanceof Error) {
        onFileError?.(f.path, got);
      } else {
        try {
          await sink.putFile(path, got);
        } catch (e) {
          onFileError?.(f.path, e);
        }
      }
      done++;
      onProgress?.(done, total, f.path);
      await yieldToEventLoop();
      throwIfAborted();
    }

    return await sink.commit();
  } catch (e) {
    if (begun || signal?.aborted) {
      try {
        sink.abort();
      } catch {
        // The sink is being torn down anyway.
      }
    }
    if (signal?.aborted) throw abortError();
    throw e;
  }
}

// ---------------------------------------------------------------------------
// Root detection, shared by every source
// ---------------------------------------------------------------------------

/** Deepest folder level searched for pack.json (0 = the top of what was picked). */
const MAX_ROOT_DEPTH = 2;

export interface PackRoot {
  /** Folder holding the pack, '' for the top; no trailing slash. */
  root: string;
  /** pack.json sits in `root`. False: the engine infers the scale. */
  hasManifest: boolean;
  /** Something that looks like a pack was found (pack.json, a sheet or an asset folder). */
  recognised: boolean;
}

function ignoredPart(p: string): boolean {
  return p.startsWith('.') || p.startsWith('_') || p === '__MACOSX';
}

function shallowest(roots: Iterable<string>): string | null {
  let best: string | null = null;
  let bestDepth = Infinity;
  for (const r of roots) {
    const d = r === '' ? 0 : r.split('/').length;
    if (d < bestDepth || (d === bestDepth && best !== null && r < best)) {
      best = r;
      bestDepth = d;
    }
  }
  return best;
}

/**
 * Finds the pack inside a picked folder or zip: the shallowest folder (depth
 * 0..2) holding pack.json, else the shallowest holding a sheet or an asset
 * folder, else the top. Skips __MACOSX/, dotfiles and "_" names, so a zip made
 * by the macOS Finder (everything wrapped in one folder, plus __MACOSX/ and ._
 * files) is re-rooted at its folder.
 */
export function detectPackRoot(paths: Iterable<string>): PackRoot {
  const manifests = new Set<string>();
  const layouts = new Set<string>();
  for (const raw of paths) {
    const parts = raw.replace(/\\/g, '/').split('/').filter((p) => p !== '' && p !== '.');
    if (parts.length === 0 || parts.some((p) => p === '..' || ignoredPart(p))) continue;
    const dirs = parts.slice(0, -1);
    const base = parts[parts.length - 1].toLowerCase();
    if (dirs.length <= MAX_ROOT_DEPTH) {
      if (base === 'pack.json') manifests.add(dirs.join('/'));
      else if (PACK_ROOT_FILES.has(base)) layouts.add(dirs.join('/'));
    }
    if (
      dirs.length >= 1 &&
      dirs.length <= MAX_ROOT_DEPTH + 1 &&
      PACK_DIRS.has(dirs[dirs.length - 1].toLowerCase()) &&
      base.endsWith('.png')
    ) {
      layouts.add(dirs.slice(0, -1).join('/'));
    }
  }
  const m = shallowest(manifests);
  if (m !== null) return { root: m, hasManifest: true, recognised: true };
  const l = shallowest(layouts);
  if (l !== null) return { root: l, hasManifest: false, recognised: true };
  return { root: '', hasManifest: false, recognised: false };
}

/**
 * The part of a source path inside the pack root, or null when the file lies
 * outside the root or is not a file a pack uses (only pack.json, sheets at the
 * root and files in the asset folders count; anything else would otherwise be
 * mistaken for a wrapping folder by normalisePackPath).
 */
export function packRelativePath(root: string, path: string): string | null {
  const clean = path.replace(/\\/g, '/').replace(/^\/+/, '');
  let rel: string;
  if (root === '') rel = clean;
  else if (clean.startsWith(`${root}/`)) rel = clean.slice(root.length + 1);
  else return null;
  const parts = rel.split('/');
  if (parts.length > 1 && !PACK_DIRS.has(parts[0].toLowerCase())) return null;
  return normalisePackPath(rel) === null ? null : rel;
}

/** A source's files as a listing relative to its pack root. */
export function rerootListing(name: string, files: readonly PackFile[], root: string): PackListing {
  const out: PackFile[] = [];
  for (const f of files) {
    const rel = packRelativePath(root, f.path);
    if (rel !== null) out.push({ path: rel, size: f.size, mtimeMs: f.mtimeMs });
  }
  return { name, mtimeMs: out.reduce((m, f) => Math.max(m, f.mtimeMs), 0), files: out };
}

/** Joins a pack root and a path relative to it back into a source path. */
export function sourcePath(root: string, rel: string): string {
  return root === '' ? rel : `${root}/${rel}`;
}

// ---------------------------------------------------------------------------
// Dev-server source
// ---------------------------------------------------------------------------

/** A pack from build/hdpacks/<name>/ served by the dev server. */
export function devPackSource(name: string): PackSource {
  return {
    kind: 'dev',
    name,
    async list() {
      const hit = (await listDevPacks()).find((p) => p.name === name);
      if (!hit) throw new Error(`Pack ${name} is no longer in build/hdpacks`);
      return hit.files;
    },
    read: (path, signal) => fetchDevPackFile(name, path, signal),
    watch(cb) {
      return onDevPackChanged((e) => {
        if (e.pack === name) cb([{ path: e.path, kind: e.kind }]);
      });
    },
  };
}

/** A source over files already in memory (picked with webkitdirectory or dropped). */
export function fileListSource(name: string, files: readonly { path: string; file: Blob; mtimeMs: number }[]): PackSource {
  const byPath = new Map(files.map((f) => [f.path, f]));
  return {
    kind: 'files',
    name,
    list: async () => files.map((f) => ({ path: f.path, size: f.file.size, mtimeMs: f.mtimeMs })),
    async read(path) {
      const f = byPath.get(path);
      if (!f) throw new Error(`${path} is not in the picked folder`);
      return new Uint8Array(await f.file.arrayBuffer());
    },
  };
}
