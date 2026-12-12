import React, { useEffect, useMemo, useRef, useState } from 'react';
import { Download, Film, Pause, Play, Shield, ZoomIn, ZoomOut } from 'lucide-react';
import type { Keen4Archive } from '../formats/loader';
import { EGA_CHUNK_LAYOUT, type PlaneFilter } from '../formats/egagraph';
import { PALETTE_PRESETS, type PalettePresetId } from '../formats/palette';
import { SPECIAL_TILE_TYPES } from '../formats/gamemaps';
import { downloadCanvasPng, downloadImageDataPng } from '../formats/export';
import { BitplaneInspector } from './BitplaneInspector';
import { imageDataToCanvas, imageDataToDataUrl } from './assetHelpers';

interface TilesetsViewProps {
  archive: Keen4Archive;
  paletteId: PalettePresetId;
}

type TilesetTab = 'tile16' | 'tile16m' | 'tile8' | 'tile8m';
type TileFilterMode = 'all' | 'animated' | 'solid' | 'special' | 'priority';

export const TilesetsView: React.FC<TilesetsViewProps> = ({ archive, paletteId }) => {
  const palette = PALETTE_PRESETS[paletteId];
  const [tab, setTab] = useState<TilesetTab>('tile16');
  const [selectedIdx, setSelectedIdx] = useState(0);
  const [zoom, setZoom] = useState(2);
  const [animate, setAnimate] = useState(true);
  const [filterMode, setFilterMode] = useState<TileFilterMode>('all');
  const [planeFilter, setPlaneFilter] = useState<PlaneFilter>('composite');
  const [animPhase, setAnimPhase] = useState(0);

  const sheetCanvasRef = useRef<HTMLCanvasElement>(null);

  const totalCount =
    tab === 'tile16'
      ? EGA_CHUNK_LAYOUT.NUM_TILE16
      : tab === 'tile16m'
        ? EGA_CHUNK_LAYOUT.NUM_TILE16M
        : tab === 'tile8'
          ? EGA_CHUNK_LAYOUT.NUM_TILE8
          : EGA_CHUNK_LAYOUT.NUM_TILE8M;

  const cols = tab === 'tile16' || tab === 'tile16m' ? 18 : 16;
  const tilePx = tab === 'tile16' || tab === 'tile16m' ? 16 : 8;
  const rows = Math.ceil(totalCount / cols);

  useEffect(() => {
    if (!animate || (tab !== 'tile16' && tab !== 'tile16m')) return;
    const t = window.setInterval(() => setAnimPhase((p) => p + 1), 160);
    return () => window.clearInterval(t);
  }, [animate, tab]);

  const tileCanvases = useMemo(() => {
    const map = new Map<number, HTMLCanvasElement>();
    for (let i = 0; i < totalCount; i++) {
      let img: ImageData | null = null;
      if (tab === 'tile16') img = archive.ega.getTile16ImageData(i, palette);
      else if (tab === 'tile16m') img = archive.ega.getTile16mImageData(i, palette);
      else if (tab === 'tile8') img = archive.ega.getTile8ImageData(i, palette);
      else img = archive.ega.getTile8mImageData(i, palette);
      if (img) map.set(i, imageDataToCanvas(img));
    }
    return map;
  }, [archive, palette, tab, totalCount]);

  const matchesFilter = (idx: number): boolean => {
    if (filterMode === 'all') return true;
    const ti = archive.maps.tileInfo;
    if (tab === 'tile16') {
      if (filterMode === 'animated') return ti.bgAnim[idx] !== 0;
      return false;
    }
    if (tab === 'tile16m') {
      if (filterMode === 'animated') return ti.fgAnim[idx] !== 0;
      if (filterMode === 'solid') {
        return (
          ti.northWall[idx] > 0 ||
          ti.southWall[idx] > 0 ||
          ti.westWall[idx] > 0 ||
          ti.eastWall[idx] > 0
        );
      }
      if (filterMode === 'special') return (ti.fgIntile[idx] & 0x7f) !== 0;
      if (filterMode === 'priority') return (ti.fgIntile[idx] & 0x80) !== 0;
    }
    return true;
  };

  useEffect(() => {
    const c = sheetCanvasRef.current;
    if (!c) return;
    c.width = cols * tilePx;
    c.height = rows * tilePx;
    const ctx = c.getContext('2d');
    if (!ctx) return;
    ctx.clearRect(0, 0, c.width, c.height);
    ctx.imageSmoothingEnabled = false;

    for (let i = 0; i < totalCount; i++) {
      const col = i % cols;
      const row = Math.floor(i / cols);
      const px = col * tilePx;
      const py = row * tilePx;

      let drawIdx = i;
      if (animate && (tab === 'tile16' || tab === 'tile16m')) {
        const chain = archive.maps.getAnimChain(tab === 'tile16m', i);
        if (chain.length > 1) {
          drawIdx = chain[animPhase % chain.length].tile;
        }
      }

      const tc = tileCanvases.get(drawIdx);
      if (tc) ctx.drawImage(tc, px, py);

      if (filterMode !== 'all' && !matchesFilter(i)) {
        ctx.fillStyle = 'rgba(8, 10, 16, 0.78)';
        ctx.fillRect(px, py, tilePx, tilePx);
      }

      if (i === selectedIdx) {
        ctx.strokeStyle = '#55FFFF';
        ctx.lineWidth = 1;
        ctx.strokeRect(px + 0.5, py + 0.5, tilePx - 1, tilePx - 1);
      }
    }
  }, [
    tileCanvases,
    cols,
    rows,
    tilePx,
    totalCount,
    selectedIdx,
    animate,
    animPhase,
    filterMode,
    tab,
    archive,
  ]);

  const safeIdx = Math.min(selectedIdx, totalCount - 1);
  const selectedImg = useMemo(() => {
    if (tab === 'tile16') return archive.ega.getTile16ImageData(safeIdx, palette, planeFilter);
    if (tab === 'tile16m') return archive.ega.getTile16mImageData(safeIdx, palette, planeFilter);
    if (tab === 'tile8') return archive.ega.getTile8ImageData(safeIdx, palette, planeFilter);
    return archive.ega.getTile8mImageData(safeIdx, palette, planeFilter);
  }, [archive, tab, safeIdx, palette, planeFilter]);

  const animChain = useMemo(() => {
    if (tab !== 'tile16' && tab !== 'tile16m') return [];
    return archive.maps.getAnimChain(tab === 'tile16m', safeIdx);
  }, [archive, tab, safeIdx]);

  return (
    <div className="h-full flex overflow-hidden">
      {/* Main Tilesheet Area */}
      <div className="flex-1 flex flex-col min-w-0 bg-[#07090D]">
        <div className="flex flex-wrap items-center justify-between gap-2 px-3 py-2 border-b border-white/10 bg-[#11141C]">
          <div className="flex items-center gap-1 bg-black/40 p-1 rounded-lg border border-white/10">
            {(
              [
                ['tile16', 'BG Tile16 (1,296)'],
                ['tile16m', 'FG Tile16M (2,916)'],
                ['tile8', 'Tile8 (104)'],
                ['tile8m', 'Tile8M (20)'],
              ] as const
            ).map(([id, label]) => (
              <button
                key={id}
                type="button"
                onClick={() => {
                  setTab(id);
                  setSelectedIdx(0);
                  setFilterMode('all');
                  if ((id === 'tile16' || id === 'tile8') && planeFilter === 'mask') {
                    setPlaneFilter('composite');
                  }
                }}
                className={`px-2.5 py-1 rounded text-xs font-medium transition ${
                  tab === id
                    ? 'bg-[#55FFFF]/20 text-[#55FFFF] border border-[#55FFFF]/40'
                    : 'text-slate-400 hover:text-white'
                }`}
              >
                {label}
              </button>
            ))}
          </div>

          <div className="flex flex-wrap items-center gap-1.5">
            {(tab === 'tile16' || tab === 'tile16m') && (
              <>
                <button
                  type="button"
                  onClick={() => setAnimate((a) => !a)}
                  className={`px-2 py-1 rounded text-xs font-medium border flex items-center gap-1 ${
                    animate
                      ? 'bg-emerald-500/15 border-emerald-400/40 text-emerald-300'
                      : 'bg-black/30 border-white/10 text-slate-400'
                  }`}
                >
                  {animate ? <Pause className="w-3 h-3" /> : <Play className="w-3 h-3" />}
                  Animate
                </button>

                <div className="flex items-center gap-1 bg-black/40 p-0.5 rounded border border-white/10">
                  {(
                    [
                      ['all', 'All'],
                      ['animated', 'Anim'],
                      ...(tab === 'tile16m'
                        ? ([
                            ['solid', 'Solid'],
                            ['special', 'Special'],
                            ['priority', 'Prio'],
                          ] as const)
                        : []),
                    ] as const
                  ).map(([id, label]) => (
                    <button
                      key={id}
                      type="button"
                      onClick={() => setFilterMode(id as TileFilterMode)}
                      className={`px-2 py-0.5 rounded text-[11px] font-medium ${
                        filterMode === id
                          ? 'bg-[#FFFF55]/20 text-[#FFFF55]'
                          : 'text-slate-400 hover:text-white'
                      }`}
                    >
                      {label}
                    </button>
                  ))}
                </div>
              </>
            )}

            <div className="flex items-center rounded bg-black/40 border border-white/10">
              <button
                type="button"
                onClick={() => setZoom((z) => Math.max(1, z - 1))}
                className="p-1.5 text-slate-300 hover:text-white"
              >
                <ZoomOut className="w-3.5 h-3.5" />
              </button>
              <span className="px-2 text-[11px] font-mono text-white">{zoom}x</span>
              <button
                type="button"
                onClick={() => setZoom((z) => Math.min(5, z + 1))}
                className="p-1.5 text-slate-300 hover:text-white"
              >
                <ZoomIn className="w-3.5 h-3.5" />
              </button>
            </div>

            <button
              type="button"
              onClick={() => {
                if (sheetCanvasRef.current) {
                  downloadCanvasPng(sheetCanvasRef.current, `keen4_${tab}_sheet.png`);
                }
              }}
              className="px-2.5 py-1 rounded bg-[#55FFFF]/15 border border-[#55FFFF]/40 text-[#55FFFF] text-xs font-medium flex items-center gap-1"
            >
              <Download className="w-3.5 h-3.5" />
              Sheet PNG
            </button>
          </div>
        </div>

        {/* Scrollable 18-Column Sheet */}
        <div className="flex-1 overflow-auto p-6 checker-dark">
          <div className="inline-block rounded-lg border border-white/15 shadow-2xl bg-black/20">
            <canvas
              ref={sheetCanvasRef}
              onClick={(e) => {
                const c = sheetCanvasRef.current;
                if (!c) return;
                const rect = c.getBoundingClientRect();
                const gx = Math.floor(((e.clientX - rect.left) / rect.width) * cols);
                const gy = Math.floor(((e.clientY - rect.top) / rect.height) * rows);
                const id = gy * cols + gx;
                if (id >= 0 && id < totalCount) setSelectedIdx(id);
              }}
              style={{
                width: cols * tilePx * zoom,
                height: rows * tilePx * zoom,
              }}
              className="pixelated block cursor-pointer"
            />
          </div>
        </div>
      </div>

      {/* Right Tile Inspector */}
      <aside className="w-80 shrink-0 border-l border-white/10 bg-[#11141C] p-3 space-y-3 overflow-y-auto">
        <div className="rounded-lg border border-white/10 bg-[#171B26] p-3 space-y-2.5">
          <div className="flex items-center justify-between">
            <span className="text-xs font-semibold text-white">
              {tab.toUpperCase()} #{safeIdx}
            </span>
            {selectedImg && (
              <button
                type="button"
                onClick={() => downloadImageDataPng(selectedImg, `keen4_${tab}_${safeIdx}.png`)}
                className="px-2 py-0.5 rounded bg-[#55FFFF]/15 border border-[#55FFFF]/40 text-[#55FFFF] text-[11px] font-mono flex items-center gap-1"
              >
                <Download className="w-3 h-3" /> PNG
              </button>
            )}
          </div>

          <div className="h-32 rounded-lg border border-white/10 checker-dark flex items-center justify-center p-2">
            {selectedImg ? (
              <img
                src={imageDataToDataUrl(selectedImg)}
                alt=""
                className="w-24 h-24 pixelated"
              />
            ) : (
              <span className="text-xs font-mono text-slate-500">Transparent / Empty (0xFFFFFF)</span>
            )}
          </div>

          <div className="text-[11px] font-mono text-slate-400 flex justify-between">
            <span>EGAGRAPH Chunk:</span>
            <span className="text-[#55FFFF]">
              {tab === 'tile16'
                ? EGA_CHUNK_LAYOUT.START_TILE16 + safeIdx
                : tab === 'tile16m'
                  ? EGA_CHUNK_LAYOUT.START_TILE16M + safeIdx
                  : tab === 'tile8'
                    ? EGA_CHUNK_LAYOUT.CHUNK_TILE8
                    : EGA_CHUNK_LAYOUT.CHUNK_TILE8M}
            </span>
          </div>
        </div>

        <BitplaneInspector
          masked={tab === 'tile16m' || tab === 'tile8m'}
          planeFilter={planeFilter}
          onChange={setPlaneFilter}
        />

        {animChain.length > 1 && (
          <div className="rounded-lg border border-white/10 bg-[#171B26] p-3 space-y-2">
            <div className="text-xs font-semibold text-white flex items-center gap-1.5">
              <Film className="w-3.5 h-3.5 text-emerald-400" />
              Animation Cycle ({animChain.length} frames)
            </div>
            <div className="flex flex-wrap gap-1.5">
              {animChain.map((step, i) => {
                const img =
                  tab === 'tile16m'
                    ? archive.ega.getTile16mImageData(step.tile, palette)
                    : archive.ega.getTile16ImageData(step.tile, palette);
                return (
                  <button
                    key={`${step.tile}-${i}`}
                    type="button"
                    onClick={() => setSelectedIdx(step.tile)}
                    className="p-1 rounded bg-black/40 border border-white/10 hover:border-[#55FFFF] flex flex-col items-center gap-0.5"
                  >
                    {img && (
                      <img src={imageDataToDataUrl(img)} alt="" className="w-8 h-8 pixelated" />
                    )}
                    <span className="text-[9px] font-mono text-slate-400">
                      #{step.tile} ({step.delayTicks}t)
                    </span>
                  </button>
                );
              })}
            </div>
          </div>
        )}

        {tab === 'tile16m' && (
          <div className="rounded-lg border border-white/10 bg-[#171B26] p-3 space-y-2">
            <div className="text-xs font-semibold text-white flex items-center gap-1.5">
              <Shield className="w-3.5 h-3.5 text-[#55FF55]" />
              Tileinfo Flags
            </div>
            {(() => {
              const ti = archive.maps.tileInfo;
              const raw = ti.fgIntile[safeIdx];
              const special = raw & 0x7f;
              const prio = (raw & 0x80) !== 0;
              return (
                <div className="space-y-1.5 text-[11px] font-mono">
                  <div className="grid grid-cols-2 gap-1">
                    <div className="bg-black/30 px-2 py-1 rounded">North: {ti.northWall[safeIdx]}</div>
                    <div className="bg-black/30 px-2 py-1 rounded">South: {ti.southWall[safeIdx]}</div>
                    <div className="bg-black/30 px-2 py-1 rounded">West: {ti.westWall[safeIdx]}</div>
                    <div className="bg-black/30 px-2 py-1 rounded">East: {ti.eastWall[safeIdx]}</div>
                  </div>
                  <div className="flex justify-between pt-1">
                    <span className="text-slate-400">Intile ({special}):</span>
                    <span className="text-[#55FFFF]">
                      {SPECIAL_TILE_TYPES[special] ?? `Type #${special}`}
                    </span>
                  </div>
                  <div className="flex justify-between">
                    <span className="text-slate-400">Priority Bit:</span>
                    <span className={prio ? 'text-[#FF55FF]' : 'text-slate-400'}>
                      {prio ? 'Foreground' : 'Normal'}
                    </span>
                  </div>
                </div>
              );
            })()}
          </div>
        )}
      </aside>
    </div>
  );
};
