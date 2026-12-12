import React, { useEffect, useMemo, useRef, useState } from 'react';
import {
  Download,
  FileJson,
  Film,
  Pause,
  Play,
  Shield,
  Sparkles,
  ZoomIn,
  ZoomOut,
} from 'lucide-react';
import type { Keen4Archive } from '../formats/loader';
import { EGA_CHUNK_LAYOUT, type PlaneFilter } from '../formats/egagraph';
import { PALETTE_PRESETS, type PalettePresetId } from '../formats/palette';
import { SPECIAL_TILE_TYPES } from '../formats/gamemaps';
import { downloadCanvasPng, downloadImageDataPng, triggerDownload } from '../formats/export';
import {
  computeBlockAnimFrames,
  renderBlockAnimSpritesheet,
  type TileBlockRect,
} from '../formats/tileAnimExport';
import { BitplaneInspector } from './BitplaneInspector';
import { TilesetAnimExportModal } from './TilesetAnimExportModal';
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
  const [blockSel, setBlockSel] = useState<TileBlockRect>({ col: 0, row: 0, w: 1, h: 1 });
  const [dragAnchor, setDragAnchor] = useState<{ gx: number; gy: number } | null>(null);

  const [zoom, setZoom] = useState(2);
  const [animate, setAnimate] = useState(true);
  const [filterMode, setFilterMode] = useState<TileFilterMode>('all');
  const [planeFilter, setPlaneFilter] = useState<PlaneFilter>('composite');
  const [animPhase, setAnimPhase] = useState(0);

  // Animation Strip Export Options
  const [stripLayout, setStripLayout] = useState<'horizontal' | 'vertical'>('horizontal');
  const [stripScale, setStripScale] = useState<1 | 2 | 4>(2);
  const [stripPadding, setStripPadding] = useState<0 | 1 | 2>(0);
  const [showAllAnimModal, setShowAllAnimModal] = useState(false);

  const sheetCanvasRef = useRef<HTMLCanvasElement>(null);
  const blockPreviewCanvasRef = useRef<HTMLCanvasElement>(null);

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
    }

    // Highlight active 1x1 or WxH block selection
    if (tab === 'tile16' || tab === 'tile16m') {
      ctx.strokeStyle = '#55FFFF';
      ctx.lineWidth = 1.5;
      ctx.strokeRect(
        blockSel.col * tilePx + 0.75,
        blockSel.row * tilePx + 0.75,
        blockSel.w * tilePx - 1.5,
        blockSel.h * tilePx - 1.5,
      );
    } else {
      const col = selectedIdx % cols;
      const row = Math.floor(selectedIdx / cols);
      ctx.strokeStyle = '#55FFFF';
      ctx.lineWidth = 1;
      ctx.strokeRect(col * tilePx + 0.5, row * tilePx + 0.5, tilePx - 1, tilePx - 1);
    }
  }, [
    tileCanvases,
    cols,
    rows,
    tilePx,
    totalCount,
    selectedIdx,
    blockSel,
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

  const blockAnimFrames = useMemo(() => {
    if (tab !== 'tile16' && tab !== 'tile16m') return [];
    return computeBlockAnimFrames(archive.maps, tab === 'tile16m' ? 'fg' : 'bg', blockSel);
  }, [archive, tab, blockSel]);

  const animChain = useMemo(() => {
    if (tab !== 'tile16' && tab !== 'tile16m') return [];
    return archive.maps.getAnimChain(tab === 'tile16m', safeIdx);
  }, [archive, tab, safeIdx]);

  // Live Animated Composite Block Preview
  useEffect(() => {
    const c = blockPreviewCanvasRef.current;
    if (!c || (tab !== 'tile16' && tab !== 'tile16m') || blockAnimFrames.length === 0) return;
    c.width = blockSel.w * 16;
    c.height = blockSel.h * 16;
    const ctx = c.getContext('2d');
    if (!ctx) return;
    ctx.imageSmoothingEnabled = false;
    ctx.clearRect(0, 0, c.width, c.height);

    const frame = blockAnimFrames[animPhase % blockAnimFrames.length];
    for (let ry = 0; ry < blockSel.h; ry++) {
      for (let rx = 0; rx < blockSel.w; rx++) {
        const tid = frame.tiles[ry * blockSel.w + rx];
        const tc = tileCanvases.get(tid);
        if (tc) ctx.drawImage(tc, rx * 16, ry * 16);
      }
    }
  }, [blockAnimFrames, blockSel, animPhase, tileCanvases, tab]);

  const pickGridFromEvent = (e: React.MouseEvent<HTMLCanvasElement>) => {
    const c = sheetCanvasRef.current;
    if (!c) return null;
    const rect = c.getBoundingClientRect();
    const gx = Math.max(0, Math.min(cols - 1, Math.floor(((e.clientX - rect.left) / rect.width) * cols)));
    const gy = Math.max(0, Math.min(rows - 1, Math.floor(((e.clientY - rect.top) / rect.height) * rows)));
    return { gx, gy };
  };

  const applySelectionRect = (ax: number, ay: number, bx: number, by: number) => {
    const col = Math.min(ax, bx);
    const row = Math.min(ay, by);
    const w = Math.abs(bx - ax) + 1;
    const h = Math.abs(by - ay) + 1;
    setBlockSel({ col, row, w, h });
    const id = row * cols + col;
    if (id >= 0 && id < totalCount) setSelectedIdx(id);
  };

  const handleExportBlockStrip = (format: 'png' | 'json') => {
    if (tab !== 'tile16' && tab !== 'tile16m') return;
    const layer = tab === 'tile16m' ? 'fg' : 'bg';
    const res = renderBlockAnimSpritesheet(archive, palette, layer, blockSel, {
      layout: stripLayout,
      scale: stripScale,
      padding: stripPadding,
    });
    const baseName =
      blockSel.w === 1 && blockSel.h === 1
        ? `keen4_${layer}_tile_${safeIdx}_anim_${stripScale}x`
        : `keen4_${layer}_block_${blockSel.w}x${blockSel.h}_tile${safeIdx}_anim_${stripScale}x`;
    if (format === 'png') {
      downloadCanvasPng(res.canvas, `${baseName}.png`);
    } else {
      triggerDownload(
        new Blob([JSON.stringify(res.metadata, null, 2)], { type: 'application/json' }),
        `${baseName}.json`,
      );
    }
  };

  const isTile16Layer = tab === 'tile16' || tab === 'tile16m';
  const hasBlockAnim = blockAnimFrames.length > 1;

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
                  setBlockSel({ col: 0, row: 0, w: 1, h: 1 });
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
            {isTile16Layer && (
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

            {isTile16Layer && (
              <button
                type="button"
                onClick={() => setShowAllAnimModal(true)}
                className="px-2.5 py-1 rounded bg-emerald-500/15 border border-emerald-400/45 text-emerald-300 text-xs font-semibold flex items-center gap-1.5 hover:bg-emerald-500/25"
              >
                <Sparkles className="w-3.5 h-3.5" />
                Export Animations Sheet
              </button>
            )}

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
              onMouseDown={(e) => {
                const pt = pickGridFromEvent(e);
                if (!pt) return;
                if (isTile16Layer) {
                  setDragAnchor(pt);
                  applySelectionRect(pt.gx, pt.gy, pt.gx, pt.gy);
                } else {
                  const id = pt.gy * cols + pt.gx;
                  if (id >= 0 && id < totalCount) setSelectedIdx(id);
                }
              }}
              onMouseMove={(e) => {
                if (!dragAnchor || !isTile16Layer) return;
                const pt = pickGridFromEvent(e);
                if (pt) applySelectionRect(dragAnchor.gx, dragAnchor.gy, pt.gx, pt.gy);
              }}
              onMouseUp={() => setDragAnchor(null)}
              onMouseLeave={() => setDragAnchor(null)}
              style={{
                width: cols * tilePx * zoom,
                height: rows * tilePx * zoom,
              }}
              className="pixelated block cursor-crosshair"
            />
          </div>
        </div>
      </div>

      {/* Right Tile & Animation Strip Inspector */}
      <aside className="w-80 shrink-0 border-l border-white/10 bg-[#11141C] p-3 space-y-3 overflow-y-auto">
        <div className="rounded-lg border border-white/10 bg-[#171B26] p-3 space-y-2.5">
          <div className="flex items-center justify-between">
            <span className="text-xs font-semibold text-white">
              {blockSel.w > 1 || blockSel.h > 1
                ? `${tab.toUpperCase()} Block ${blockSel.w}×${blockSel.h} (#${safeIdx})`
                : `${tab.toUpperCase()} #${safeIdx}`}
            </span>
            {selectedImg && (
              <button
                type="button"
                onClick={() => downloadImageDataPng(selectedImg, `keen4_${tab}_${safeIdx}.png`)}
                className="px-2 py-0.5 rounded bg-[#55FFFF]/15 border border-[#55FFFF]/40 text-[#55FFFF] text-[11px] font-mono flex items-center gap-1"
              >
                <Download className="w-3 h-3" /> Tile PNG
              </button>
            )}
          </div>

          <div className="h-32 rounded-lg border border-white/10 checker-dark flex items-center justify-center p-2">
            {isTile16Layer && (blockSel.w > 1 || blockSel.h > 1 || hasBlockAnim) ? (
              <canvas
                ref={blockPreviewCanvasRef}
                className="max-h-28 max-w-full pixelated"
                style={{
                  width: Math.min(112, blockSel.w * 48),
                  height: Math.min(112, blockSel.h * 48),
                }}
              />
            ) : selectedImg ? (
              <img src={imageDataToDataUrl(selectedImg)} alt="" className="w-24 h-24 pixelated" />
            ) : (
              <span className="text-xs font-mono text-slate-500">Transparent / Empty (0xFFFFFF)</span>
            )}
          </div>

          <div className="text-[11px] font-mono text-slate-400 flex justify-between">
            <span>
              {blockSel.w > 1 || blockSel.h > 1
                ? 'Block Size:'
                : 'EGAGRAPH Chunk:'}
            </span>
            <span className="text-[#55FFFF]">
              {blockSel.w > 1 || blockSel.h > 1
                ? `${blockSel.w * 16}×${blockSel.h * 16} px`
                : tab === 'tile16'
                  ? EGA_CHUNK_LAYOUT.START_TILE16 + safeIdx
                  : tab === 'tile16m'
                    ? EGA_CHUNK_LAYOUT.START_TILE16M + safeIdx
                    : tab === 'tile8'
                      ? EGA_CHUNK_LAYOUT.CHUNK_TILE8
                      : EGA_CHUNK_LAYOUT.CHUNK_TILE8M}
            </span>
          </div>
          {isTile16Layer && (
            <div className="text-[10px] text-slate-500">
              Tip: Drag a rectangle across the sheet to select multi-tile animations (like 2×2 torches or waterfalls).
            </div>
          )}
        </div>

        {/* Animation Strip Exporter Card */}
        {isTile16Layer && hasBlockAnim && (
          <div className="rounded-lg border border-emerald-500/30 bg-[#171B26] p-3 space-y-2.5">
            <div className="flex items-center justify-between">
              <div className="text-xs font-semibold text-white flex items-center gap-1.5">
                <Film className="w-3.5 h-3.5 text-emerald-400" />
                Animation Spritesheet ({blockAnimFrames.length}f)
              </div>
              <span className="text-[10px] font-mono text-emerald-300">70 Hz</span>
            </div>

            {animChain.length > 1 && blockSel.w === 1 && blockSel.h === 1 && (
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
                      onClick={() => {
                        setSelectedIdx(step.tile);
                        setBlockSel({
                          col: step.tile % cols,
                          row: Math.floor(step.tile / cols),
                          w: 1,
                          h: 1,
                        });
                      }}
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
            )}

            <div className="grid grid-cols-2 gap-1.5 text-[10px] font-mono">
              <div className="flex items-center bg-black/40 p-0.5 rounded border border-white/10">
                {(['horizontal', 'vertical'] as const).map((l) => (
                  <button
                    key={l}
                    type="button"
                    onClick={() => setStripLayout(l)}
                    className={`flex-1 py-1 rounded ${
                      stripLayout === l ? 'bg-white/15 text-white' : 'text-slate-400'
                    }`}
                  >
                    {l === 'horizontal' ? 'Horiz' : 'Vert'}
                  </button>
                ))}
              </div>

              <div className="flex items-center bg-black/40 p-0.5 rounded border border-white/10">
                {([1, 2, 4] as const).map((s) => (
                  <button
                    key={s}
                    type="button"
                    onClick={() => setStripScale(s)}
                    className={`flex-1 py-1 rounded ${
                      stripScale === s ? 'bg-white/15 text-white' : 'text-slate-400'
                    }`}
                  >
                    {s}×
                  </button>
                ))}
              </div>
            </div>

            <div className="flex items-center justify-between text-[10px] font-mono text-slate-400">
              <span>Frame Padding:</span>
              <div className="flex items-center gap-1">
                {([0, 1, 2] as const).map((p) => (
                  <button
                    key={p}
                    type="button"
                    onClick={() => setStripPadding(p)}
                    className={`px-1.5 py-0.5 rounded border ${
                      stripPadding === p
                        ? 'bg-white/15 border-white/30 text-white'
                        : 'bg-black/30 border-white/10 text-slate-400'
                    }`}
                  >
                    {p}px
                  </button>
                ))}
              </div>
            </div>

            <div className="grid grid-cols-2 gap-2 pt-0.5">
              <button
                type="button"
                onClick={() => handleExportBlockStrip('png')}
                className="py-1.5 rounded bg-emerald-500/20 border border-emerald-400/50 text-emerald-300 text-[11px] font-semibold flex items-center justify-center gap-1 hover:bg-emerald-500/30"
              >
                <Download className="w-3.5 h-3.5" /> Strip PNG
              </button>
              <button
                type="button"
                onClick={() => handleExportBlockStrip('json')}
                className="py-1.5 rounded bg-white/10 border border-white/15 text-white text-[11px] font-semibold flex items-center justify-center gap-1 hover:bg-white/15"
              >
                <FileJson className="w-3.5 h-3.5 text-[#FF55FF]" /> JSON
              </button>
            </div>
          </div>
        )}

        <BitplaneInspector
          masked={tab === 'tile16m' || tab === 'tile8m'}
          planeFilter={planeFilter}
          onChange={setPlaneFilter}
        />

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
                    <div className="bg-black/30 px-2 py-1 rounded">
                      North: {ti.northWall[safeIdx]}
                    </div>
                    <div className="bg-black/30 px-2 py-1 rounded">
                      South: {ti.southWall[safeIdx]}
                    </div>
                    <div className="bg-black/30 px-2 py-1 rounded">
                      West: {ti.westWall[safeIdx]}
                    </div>
                    <div className="bg-black/30 px-2 py-1 rounded">
                      East: {ti.eastWall[safeIdx]}
                    </div>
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

      {/* All-Animations Spritesheet Export Modal */}
      <TilesetAnimExportModal
        open={showAllAnimModal}
        onClose={() => setShowAllAnimModal(false)}
        archive={archive}
        palette={palette}
        initialLayer={tab === 'tile16m' ? 'fg' : 'bg'}
      />
    </div>
  );
};
