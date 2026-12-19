import fs from 'node:fs';
import path from 'node:path';
import type { IncomingMessage, ServerResponse } from 'node:http';
import type { Plugin } from 'vite';
import { defineConfig } from 'vite';
import react from '@vitejs/plugin-react';
import tailwindcss from '@tailwindcss/vite';

const GAME_DIR_CANDIDATES = [
  path.resolve(__dirname, '../game'),
  path.resolve(__dirname, '../game/gt'),
  path.resolve(__dirname, '../game/apogee-1.4'),
  path.resolve(__dirname, '../game/apogee'),
];

function resolveLocalGameDir(): string | null {
  for (const dir of GAME_DIR_CANDIDATES) {
    try {
      if (fs.statSync(path.join(dir, 'EGAGRAPH.CK4')).isFile()) return dir;
    } catch {
      // Try next candidate.
    }
  }
  const gameRoot = path.resolve(__dirname, '../game');
  try {
    const subdirs = fs
      .readdirSync(gameRoot, { withFileTypes: true })
      .filter((e) => e.isDirectory())
      .map((e) => e.name)
      .sort();
    for (const name of subdirs) {
      const dir = path.join(gameRoot, name);
      try {
        if (fs.statSync(path.join(dir, 'EGAGRAPH.CK4')).isFile()) return dir;
      } catch {
        // Try next subdirectory.
      }
    }
  } catch {
    // No game root directory.
  }
  return null;
}

function resolveLocalAssetFile(cleanName: string): string | undefined {
  if (cleanName === 'keen4.bin') {
    return path.resolve(__dirname, '../work/keen4.bin');
  }
  const gameDir = resolveLocalGameDir();
  if (!gameDir) return undefined;
  switch (cleanName) {
    case 'EGAGRAPH.CK4':
    case 'GAMEMAPS.CK4':
    case 'AUDIO.CK4':
      return path.join(gameDir, cleanName);
    case 'KEEN4.EXE':
    case 'KEEN4E.EXE': {
      for (const candidate of [cleanName, 'KEEN4.EXE', 'KEEN4E.EXE']) {
        const p = path.join(gameDir, candidate);
        try {
          if (fs.statSync(p).isFile()) return p;
        } catch {
          // Try next EXE name.
        }
      }
      return undefined;
    }
    default:
      return undefined;
  }
}

type Middleware = (req: IncomingMessage, res: ServerResponse, next: (err?: unknown) => void) => void;

function sendJson(res: ServerResponse, status: number, body: unknown): void {
  res.statusCode = status;
  res.setHeader('Content-Type', 'application/json');
  res.setHeader('Cache-Control', 'no-store');
  res.end(JSON.stringify(body));
}

/**
 * Serves the user's local retail files at /@keen4-assets/<NAME>, looked up by
 * exact key in ASSET_FILES (no path is ever built from the URL, so there is no
 * traversal). Missing files are a real 404, never the SPA fallback. The files
 * are read from disk at request time and are never copied into dist/.
 */
const keen4AssetsMiddleware: Middleware = (req, res) => {
  const rawName = (req.url ?? '').split('?')[0].replace(/^\/+/, '');
  let cleanName: string;
  try {
    cleanName = decodeURIComponent(rawName);
  } catch {
    sendJson(res, 400, { error: 'Malformed asset name' });
    return;
  }
  if (req.method !== 'GET' && req.method !== 'HEAD') {
    res.setHeader('Allow', 'GET, HEAD');
    sendJson(res, 405, { error: 'Method not allowed' });
    return;
  }
  const filePath = resolveLocalAssetFile(cleanName);
  let stat: fs.Stats | null = null;
  if (filePath) {
    try {
      stat = fs.statSync(filePath);
    } catch {
      stat = null;
    }
  }
  if (!filePath || !stat || !stat.isFile()) {
    sendJson(res, 404, { error: `Asset not found: ${cleanName}` });
    return;
  }
  res.statusCode = 200;
  res.setHeader('Content-Type', 'application/octet-stream');
  res.setHeader('Content-Length', String(stat.size));
  res.setHeader('Cache-Control', 'no-store');
  if (req.method === 'HEAD') {
    res.end();
    return;
  }
  const stream = fs.createReadStream(filePath);
  stream.on('error', (err) => {
    if (!res.headersSent) {
      res.removeHeader('Content-Length');
      sendJson(res, 500, { error: `Failed to read asset: ${cleanName}` });
    } else {
      // Mid-stream failure: abort so the client sees a truncated response,
      // not a silently short "complete" one.
      res.destroy(err);
    }
  });
  // Stop reading if the client goes away.
  res.on('close', () => stream.destroy());
  stream.pipe(res);
};

function keen4AssetsPlugin(): Plugin {
  return {
    name: 'keen4-local-assets',
    // Registered directly (not via a returned post-hook) so it runs before
    // Vite's own middlewares, including the SPA/HTML fallback.
    configureServer(server) {
      server.middlewares.use('/@keen4-assets', keen4AssetsMiddleware);
    },
    configurePreviewServer(server) {
      server.middlewares.use('/@keen4-assets', keen4AssetsMiddleware);
    },
  };
}

// ---------------------------------------------------------------------------
// HD packs (dev server only): /@keen4-hdpack/
// ---------------------------------------------------------------------------

const HDPACK_ROOTS = [
  path.resolve(__dirname, '../hdpacks'),
  path.resolve(__dirname, '../build/hdpacks'),
];
const HDPACK_EVENT = 'ck4:hd-changed';

type HdPackFile = { path: string; size: number; mtimeMs: number };
/** Where pack.json is: top of the folder, one folder down, or nowhere (layout recognised, scale inferred). */
type HdManifestPlace = 'root' | 'nested' | 'none';
type HdPackListing = { name: string; mtimeMs: number; files: HdPackFile[]; manifest: HdManifestPlace };

/** Tile class names and the aliases the engine accepts (also as sheet names). */
const HD_TILE_NAMES = ['tile16', 'tiles16', 'tile16s', 'tile16m', 'tiles16m', 'tile16ms', 'tile8', 'tiles8', 'tile8s', 'tile8m', 'tiles8m', 'tile8ms'];
const HD_SHEETS = new Set(HD_TILE_NAMES.map((n) => `${n}.png`));
const HD_ASSET_DIRS = new Set([
  ...HD_TILE_NAMES,
  ...['sprites', 'sprite', 'pics', 'pic', 'pictures', 'picture', 'picm', 'picms', 'fonts', 'font'],
]);

/**
 * Whether a folder under build/hdpacks is a pack: pack.json at its top or one
 * folder down, or else a recognisable layout (a sheet or a PNG in an asset
 * folder, at the top or one folder down). Null: not a pack, not listed.
 */
function hdManifestPlace(files: readonly HdPackFile[]): HdManifestPlace | null {
  let nested = false;
  let layout = false;
  for (const f of files) {
    const parts = f.path.split('/');
    const base = parts[parts.length - 1].toLowerCase();
    if (parts.length === 1 && base === 'pack.json') return 'root';
    if (parts.length === 2 && base === 'pack.json') nested = true;
    if (parts.length <= 2 && HD_SHEETS.has(base)) layout = true;
    if (
      parts.length >= 2 &&
      parts.length <= 3 &&
      HD_ASSET_DIRS.has(parts[parts.length - 2].toLowerCase()) &&
      base.endsWith('.png')
    ) {
      layout = true;
    }
  }
  return nested ? 'nested' : layout ? 'none' : null;
}

/** A directory entry name that never belongs to a pack. */
function hdIgnoredName(name: string): boolean {
  return name.startsWith('.') || name.startsWith('_') || name === '__MACOSX';
}

/** Only pack.json and .png files are served. */
function hdServedFile(name: string): boolean {
  return name === 'pack.json' || /\.png$/i.test(name);
}

/**
 * The listing and the key -> absolute file map. Built only by walking the
 * pack root; request URLs are looked up as keys and never turned into paths.
 */
type HdPackIndex = { packs: HdPackListing[]; files: Map<string, string> };

function walkHdPack(dir: string, rel: string, out: HdPackFile[], abs: Map<string, string>): void {
  let entries: fs.Dirent[];
  try {
    entries = fs.readdirSync(dir, { withFileTypes: true });
  } catch {
    return;
  }
  for (const e of entries) {
    if (hdIgnoredName(e.name)) continue;
    const full = path.join(dir, e.name);
    const relPath = rel ? `${rel}/${e.name}` : e.name;
    // Dirent types come from lstat: symlinks are neither, so they are skipped.
    if (e.isDirectory()) {
      walkHdPack(full, relPath, out, abs);
    } else if (e.isFile() && hdServedFile(e.name)) {
      try {
        const st = fs.statSync(full);
        out.push({ path: relPath, size: st.size, mtimeMs: st.mtimeMs });
        abs.set(relPath, full);
      } catch {
        // Vanished between readdir and stat.
      }
    }
  }
}

function buildHdPackIndex(): HdPackIndex {
  const packs: HdPackListing[] = [];
  const files = new Map<string, string>();
  const seen = new Set<string>();
  for (const root of HDPACK_ROOTS) {
    let entries: fs.Dirent[];
    try {
      entries = fs.readdirSync(root, { withFileTypes: true });
    } catch {
      continue;
    }
    for (const e of entries) {
      if (!e.isDirectory() || hdIgnoredName(e.name) || seen.has(e.name)) continue;
      const dir = path.join(root, e.name);
      const list: HdPackFile[] = [];
      const abs = new Map<string, string>();
      walkHdPack(dir, '', list, abs);
      const manifest = hdManifestPlace(list);
      if (!manifest) continue;
      seen.add(e.name);
      list.sort((a, b) => (a.path < b.path ? -1 : a.path > b.path ? 1 : 0));
      const mtimeMs = list.reduce((m, f) => Math.max(m, f.mtimeMs), 0);
      packs.push({ name: e.name, mtimeMs, files: list, manifest });
      for (const [rel, full] of abs) files.set(`${e.name}/${rel}`, full);
    }
  }
  packs.sort((a, b) => (a.name < b.name ? -1 : a.name > b.name ? 1 : 0));
  return { packs, files };
}

function hdPackPlugin(): Plugin {
  return {
    name: 'keen4-hdpacks',
    apply: 'serve',
    configureServer(server) {
      let index = buildHdPackIndex();

      const middleware: Middleware = (req, res) => {
        if (req.method !== 'GET' && req.method !== 'HEAD') {
          res.setHeader('Allow', 'GET, HEAD');
          sendJson(res, 405, { error: 'Method not allowed' });
          return;
        }
        const raw = (req.url ?? '').split('?')[0].replace(/^\/+/, '');
        let key: string;
        try {
          key = decodeURIComponent(raw);
        } catch {
          sendJson(res, 400, { error: 'Malformed pack path' });
          return;
        }
        if (key === '') {
          // Re-enumerate on every listing so it is never staler than the disk.
          index = buildHdPackIndex();
          sendJson(res, 200, { packs: index.packs });
          return;
        }
        const filePath = index.files.get(key);
        let stat: fs.Stats | null = null;
        if (filePath) {
          try {
            stat = fs.statSync(filePath);
          } catch {
            stat = null;
          }
        }
        if (!filePath || !stat || !stat.isFile()) {
          sendJson(res, 404, { error: 'Pack file not found' });
          return;
        }
        res.statusCode = 200;
        res.setHeader(
          'Content-Type',
          key.endsWith('.json') ? 'application/json' : 'image/png',
        );
        res.setHeader('Content-Length', String(stat.size));
        res.setHeader('Cache-Control', 'no-store');
        if (req.method === 'HEAD') {
          res.end();
          return;
        }
        const stream = fs.createReadStream(filePath);
        stream.on('error', (err) => {
          if (!res.headersSent) {
            res.removeHeader('Content-Length');
            sendJson(res, 500, { error: 'Failed to read pack file' });
          } else {
            res.destroy(err);
          }
        });
        res.on('close', () => stream.destroy());
        stream.pipe(res);
      };
      server.middlewares.use('/@keen4-hdpack', middleware);

      // Live reload. The roots lie outside the Vite root and may not exist
      // yet. chokidar 3 does not notice a watched path that is created later,
      // so until it exists, check every 2 s and attach the watch then.
      for (const root of HDPACK_ROOTS) {
        if (fs.existsSync(root)) {
          server.watcher.add(root);
        } else {
          const poll = setInterval(() => {
            if (!fs.existsSync(root)) return;
            clearInterval(poll);
            index = buildHdPackIndex();
            server.watcher.add(root);
          }, 2000);
          poll.unref();
          server.httpServer?.once('close', () => clearInterval(poll));
        }
      }
      const relativeToPackRoot = (target: string): string | null => {
        for (const root of HDPACK_ROOTS) {
          const rel = path.relative(root, target);
          if (!rel.startsWith('..') && !path.isAbsolute(rel)) return rel;
        }
        return null;
      };
      const pending = new Map<string, ReturnType<typeof setTimeout>>();
      const onFsEvent = (kind: 'change' | 'add' | 'unlink', file: string) => {
        const rel = relativeToPackRoot(file);
        if (!rel) return;
        const parts = rel.split(path.sep);
        if (parts.length < 2 || parts.some(hdIgnoredName)) return;
        if (!hdServedFile(parts[parts.length - 1])) return;
        const prev = pending.get(file);
        if (prev) clearTimeout(prev);
        pending.set(
          file,
          setTimeout(() => {
            pending.delete(file);
            index = buildHdPackIndex();
            server.ws.send({
              type: 'custom',
              event: HDPACK_EVENT,
              data: { pack: parts[0], path: parts.slice(1).join('/'), kind },
            });
          }, 150),
        );
      };
      server.watcher.on('change', (f) => onFsEvent('change', f));
      server.watcher.on('add', (f) => onFsEvent('add', f));
      server.watcher.on('unlink', (f) => onFsEvent('unlink', f));
      // A removed or added folder changes which packs exist.
      const onDir = (dir: string) => {
        if (relativeToPackRoot(dir) === null) return;
        index = buildHdPackIndex();
      };
      server.watcher.on('addDir', onDir);
      server.watcher.on('unlinkDir', onDir);
    },
  };
}

/** Copies committed HD packs from ../hdpacks into dist/hdpacks with an index.json for static hosting. */
function hdPackStaticPlugin(): Plugin {
  return {
    name: 'keen4-hdpacks-static',
    apply: 'build',
    writeBundle(options) {
      const outDir = options.dir ? path.resolve(options.dir) : path.resolve(__dirname, 'dist');
      const committedRoot = path.resolve(__dirname, '../hdpacks');
      const destRoot = path.join(outDir, 'hdpacks');
      const packs: HdPackListing[] = [];

      let entries: fs.Dirent[];
      try {
        entries = fs.readdirSync(committedRoot, { withFileTypes: true });
      } catch {
        return;
      }

      for (const e of entries) {
        if (!e.isDirectory() || hdIgnoredName(e.name)) continue;
        const dir = path.join(committedRoot, e.name);
        const list: HdPackFile[] = [];
        const abs = new Map<string, string>();
        walkHdPack(dir, '', list, abs);
        const manifest = hdManifestPlace(list);
        if (!manifest) continue;
        list.sort((a, b) => (a.path < b.path ? -1 : a.path > b.path ? 1 : 0));
        const mtimeMs = list.reduce((m, f) => Math.max(m, f.mtimeMs), 0);
        packs.push({ name: e.name, mtimeMs, files: list, manifest });
        for (const [rel, full] of abs) {
          const destFile = path.join(destRoot, e.name, ...rel.split('/'));
          fs.mkdirSync(path.dirname(destFile), { recursive: true });
          fs.copyFileSync(full, destFile);
        }
      }

      packs.sort((a, b) => (a.name < b.name ? -1 : a.name > b.name ? 1 : 0));
      fs.mkdirSync(destRoot, { recursive: true });
      fs.writeFileSync(path.join(destRoot, 'index.json'), JSON.stringify({ packs }));
    },
  };
}

export default defineConfig({
  base: './',
  plugins: [react(), tailwindcss(), keen4AssetsPlugin(), hdPackPlugin(), hdPackStaticPlugin()],
  resolve: {
    alias: {
      util: path.resolve(__dirname, 'src/shims/util.ts'),
    },
  },
  build: {
    rollupOptions: {
      input: {
        main: path.resolve(__dirname, 'index.html'),
        game: path.resolve(__dirname, 'game.html'),
      },
    },
  },
  server: {
    port: 5173,
    strictPort: false,
  },
});
