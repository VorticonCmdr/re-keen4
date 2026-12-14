import fs from 'node:fs';
import path from 'node:path';
import type { IncomingMessage, ServerResponse } from 'node:http';
import type { Plugin } from 'vite';
import { defineConfig } from 'vite';
import react from '@vitejs/plugin-react';
import tailwindcss from '@tailwindcss/vite';

const ASSET_FILES: Record<string, string> = {
  'EGAGRAPH.CK4': path.resolve(__dirname, '../game/EGAGRAPH.CK4'),
  'GAMEMAPS.CK4': path.resolve(__dirname, '../game/GAMEMAPS.CK4'),
  'AUDIO.CK4': path.resolve(__dirname, '../game/AUDIO.CK4'),
  'KEEN4.EXE': path.resolve(__dirname, '../game/KEEN4.EXE'),
  'keen4.bin': path.resolve(__dirname, '../work/keen4.bin'),
};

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
  const filePath = Object.prototype.hasOwnProperty.call(ASSET_FILES, cleanName)
    ? ASSET_FILES[cleanName]
    : undefined;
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

export default defineConfig({
  plugins: [react(), tailwindcss(), keen4AssetsPlugin()],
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
