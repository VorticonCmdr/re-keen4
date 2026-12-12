import fs from 'node:fs';
import path from 'node:path';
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

function keen4AssetsPlugin(): Plugin {
  return {
    name: 'keen4-local-assets',
    configureServer(server) {
      server.middlewares.use('/@keen4-assets', (req, res, next) => {
        if (!req.url) {
          next();
          return;
        }
        const cleanName = decodeURIComponent(req.url.split('?')[0].replace(/^\/+/, ''));
        const filePath = ASSET_FILES[cleanName];
        if (!filePath || !fs.existsSync(filePath)) {
          res.statusCode = 404;
          res.setHeader('Content-Type', 'application/json');
          res.end(JSON.stringify({ error: `Asset not found: ${cleanName}` }));
          return;
        }
        const stat = fs.statSync(filePath);
        res.statusCode = 200;
        res.setHeader('Content-Type', 'application/octet-stream');
        res.setHeader('Content-Length', String(stat.size));
        res.setHeader('Cache-Control', 'no-store');
        fs.createReadStream(filePath).pipe(res);
      });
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
  server: {
    port: 5173,
    strictPort: false,
  },
});
