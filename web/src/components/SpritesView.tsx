import React, { useCallback, useEffect, useMemo, useRef, useState } from 'react';
import {
  ChevronLeft,
  ChevronRight,
  Crosshair,
  Download,
  Film,
  Layers,
  Pause,
  Play,
  Plus,
  Search,
  Trash2,
} from 'lucide-react';
import type { Keen4Archive } from '../formats/loader';
import { EGA_CHUNK_LAYOUT, type PlaneFilter } from '../formats/egagraph';
import { PALETTE_PRESETS, type PalettePresetId } from '../formats/palette';
import { downloadCanvasPng } from '../formats/export';
import { CanvasStage, type BackdropKind } from './CanvasStage';
import { BitplaneInspector } from './BitplaneInspector';
import { imageDataToCanvas, imageDataToDataUrl } from './assetHelpers';

interface SpritesViewProps {
  archive: Keen4Archive;
  paletteId: PalettePresetId;
  crtAspect: boolean;
  crtScanlines: boolean;
}

export const SpritesView: React.FC<SpritesViewProps> = ({
  archive,
  paletteId,
  crtAspect,
  crtScanlines,
}) => {
  const palette = PALETTE_PRESETS[paletteId];
  const [selectedIdx, setSelectedIdx] = useState(0);
  const [query, setQuery] = useState('');
  const [backdrop, setBackdrop] = useState<BackdropKind>('checker-dark');
  const [planeFilter, setPlaneFilter] = useState<PlaneFilter>('composite');
  const [showHitbox, setShowHitbox] = useState(true);

  // Animation sequencer state
  const [seqFrames, setSeqFrames] = useState<number[]>([1, 2, 3, 4]);
  const [rangeStart, setRangeStart] = useState(1);
  const [rangeEnd, setRangeEnd] = useState(4);
  const [seqPlaying, setSeqPlaying] = useState(true);
  const [seqFps, setSeqFps] = useState(10);
  const [pingPong, setPingPong] = useState(false);
  const [onionSkin, setOnionSkin] = useState(false);
  const [seqStep, setSeqStep] = useState(0);
  const seqCanvasRef = useRef<HTMLCanvasElement>(null);

  const spriteList = useMemo(() => {
    return archive.ega.spriteTable
      .map((meta, idx) => ({
        idx,
        chunkId: EGA_CHUNK_LAYOUT.START_SPRITES + idx,
        meta,
        thumbUrl: (() => {
          const d = archive.ega.getSpriteImageData(idx, palette);
          return d ? imageDataToDataUrl(d) : '';
        })(),
      }))
      .filter((s) => {
        if (!query.trim()) return true;
        const q = query.toLowerCase();
        return (
          String(s.idx).includes(q) ||
          String(s.chunkId).includes(q) ||
          `${s.meta.width}x${s.meta.height}`.includes(q)
        );
      });
  }, [archive, palette, query]);

  const activeMeta = archive.ega.spriteTable[selectedIdx];
  const activeImage = useMemo(
    () => archive.ega.getSpriteImageData(selectedIdx, palette, planeFilter),
    [archive, selectedIdx, palette, planeFilter],
  );

  const overlayRenderer = useCallback(
    (ctx: CanvasRenderingContext2D, zoom: number) => {
      if (!showHitbox || !activeMeta) return;
      const xl = (activeMeta.xl >> 4) * zoom;
      const yl = (activeMeta.yl >> 4) * zoom;
      const xh = ((activeMeta.xh >> 4) + 1) * zoom;
      const yh = ((activeMeta.yh >> 4) + 1) * zoom;

      ctx.strokeStyle = '#FF55FF';
      ctx.lineWidth = 1.5;
      ctx.strokeRect(xl + 0.5, yl + 0.5, Math.max(1, xh - xl), Math.max(1, yh - yl));
      ctx.fillStyle = 'rgba(255, 85, 255, 0.12)';
      ctx.fillRect(xl, yl, Math.max(1, xh - xl), Math.max(1, yh - yl));

      // Origin crosshair (shifts / orgx / orgy)
      const ox = (activeMeta.orgx >> 4) * zoom;
      const oy = (activeMeta.orgy >> 4) * zoom;
      ctx.strokeStyle = '#55FFFF';
      ctx.lineWidth = 1.5;
      ctx.beginPath();
      ctx.moveTo(ox - 5, oy);
      ctx.lineTo(ox + 5, oy);
      ctx.moveTo(ox, oy - 5);
      ctx.lineTo(ox, oy + 5);
      ctx.stroke();
    },
    [showHitbox, activeMeta],
  );

  // Playback sequence list (with optional ping-pong)
  const effectiveSeq = useMemo(() => {
    if (seqFrames.length <= 1 || !pingPong) return seqFrames;
    const rev = seqFrames.slice(1, -1).reverse();
    return [...seqFrames, ...rev];
  }, [seqFrames, pingPong]);

  useEffect(() => {
    if (!seqPlaying || effectiveSeq.length === 0) return;
    const interval = window.setInterval(() => {
      setSeqStep((s) => (s + 1) % effectiveSeq.length);
    }, Math.max(20, Math.round(1000 / seqFps)));
    return () => window.clearInterval(interval);
  }, [seqPlaying, seqFps, effectiveSeq.length]);

  useEffect(() => {
    const canvas = seqCanvasRef.current;
    if (!canvas || effectiveSeq.length === 0) return;
    const safeIdx = seqStep % effectiveSeq.length;
    const curId = effectiveSeq[safeIdx];
    const prevId = effectiveSeq[(safeIdx - 1 + effectiveSeq.length) % effectiveSeq.length];

    const curImg = archive.ega.getSpriteImageData(curId, palette);
    const prevImg = onionSkin ? archive.ega.getSpriteImageData(prevId, palette) : null;
    if (!curImg) return;

    const maxW = Math.max(curImg.width, prevImg?.width ?? 0, 32);
    const maxH = Math.max(curImg.height, prevImg?.height ?? 0, 32);
    canvas.width = maxW;
    canvas.height = maxH;
    const ctx = canvas.getContext('2d');
    if (!ctx) return;
    ctx.clearRect(0, 0, maxW, maxH);
    ctx.imageSmoothingEnabled = false;

    if (onionSkin && prevImg) {
      ctx.globalAlpha = 0.28;
      ctx.drawImage(
        imageDataToCanvas(prevImg),
        Math.floor((maxW - prevImg.width) / 2),
        maxH - prevImg.height,
      );
      ctx.globalAlpha = 1;
    }

    ctx.drawImage(
      imageDataToCanvas(curImg),
      Math.floor((maxW - curImg.width) / 2),
      maxH - curImg.height,
    );
  }, [archive, palette, effectiveSeq, seqStep, onionSkin]);

  const handleExportSpritesheet = () => {
    if (seqFrames.length === 0) return;
    const imgs = seqFrames
      .map((id) => archive.ega.getSpriteImageData(id, palette))
      .filter((x): x is ImageData => x !== null);
    if (imgs.length === 0) return;
    const cellW = Math.max(...imgs.map((i) => i.width));
    const cellH = Math.max(...imgs.map((i) => i.height));
    const c = document.createElement('canvas');
    c.width = cellW * imgs.length;
    c.height = cellH;
    const ctx = c.getContext('2d');
    if (!ctx) return;
    imgs.forEach((im, idx) => {
      ctx.drawImage(imageDataToCanvas(im), idx * cellW + Math.floor((cellW - im.width) / 2), cellH - im.height);
    });
    downloadCanvasPng(c, `keen4_spritesheet_${seqFrames[0]}-${seqFrames[seqFrames.length - 1]}.png`);
  };

  const applyRange = (s: number, e: number) => {
    const start = Math.max(0, Math.min(archive.ega.spriteTable.length - 1, s));
    const end = Math.max(start, Math.min(archive.ega.spriteTable.length - 1, Math.min(start + 31, e)));
    const next: number[] = [];
    for (let i = start; i <= end; i++) next.push(i);
    setSeqFrames(next);
    setSeqStep(0);
  };

  return (
    <div className="h-full flex overflow-hidden">
      {/* Left Sprite Browser */}
      <aside className="w-80 shrink-0 border-r border-white/10 bg-[#11141C] flex flex-col">
        <div className="p-2.5 border-b border-white/10 space-y-2">
          <div className="flex items-center justify-between">
            <span className="text-xs font-semibold uppercase tracking-wider text-slate-300">
              Sprites ({archive.ega.spriteTable.length})
            </span>
            <span className="text-[10px] font-mono text-slate-500">Chunks 124..520</span>
          </div>
          <div className="relative">
            <Search className="w-3.5 h-3.5 text-slate-500 absolute left-2.5 top-2.5" />
            <input
              type="text"
              value={query}
              onChange={(e) => setQuery(e.target.value)}
              placeholder="Filter #idx, chunk, WxH..."
              className="w-full pl-8 pr-3 py-1.5 rounded-lg bg-black/40 border border-white/10 text-xs text-white placeholder:text-slate-500 focus:outline-none focus:border-[#FF55FF]/60"
            />
          </div>
        </div>

        <div className="flex-1 overflow-y-auto p-2.5">
          <div className="grid grid-cols-3 gap-1.5">
            {spriteList.map((s) => {
              const active = selectedIdx === s.idx;
              return (
                <button
                  key={s.idx}
                  type="button"
                  onClick={() => setSelectedIdx(s.idx)}
                  className={`rounded-lg border p-1.5 text-left transition flex flex-col items-center gap-1 ${
                    active
                      ? 'bg-[#FF55FF]/15 border-[#FF55FF]/60'
                      : 'bg-[#171B26]/70 border-white/5 hover:border-white/20'
                  }`}
                >
                  <div className="h-14 w-full rounded checker-dark flex items-center justify-center overflow-hidden p-1">
                    <img src={s.thumbUrl} alt="" className="max-h-full max-w-full pixelated" />
                  </div>
                  <div className="w-full flex items-center justify-between text-[10px] font-mono">
                    <span className="text-white">#{s.idx}</span>
                    <span className="text-slate-400">
                      {s.meta.width}×{s.meta.height}
                    </span>
                  </div>
                </button>
              );
            })}
          </div>
        </div>
      </aside>

      {/* Center Stage + Sequencer Dock */}
      <div className="flex-1 flex flex-col min-w-0 p-3 gap-3 overflow-hidden">
        <div className="flex-1 min-h-0">
          <CanvasStage
            imageData={activeImage}
            filename={`keen4_sprite_${selectedIdx}_chunk${EGA_CHUNK_LAYOUT.START_SPRITES + selectedIdx}.png`}
            title={`Sprite #${selectedIdx}`}
            subtitle={`Chunk ${EGA_CHUNK_LAYOUT.START_SPRITES + selectedIdx} • ${activeMeta.width}×${activeMeta.height}px`}
            initialZoom={6}
            minZoom={1}
            maxZoom={16}
            backdrop={backdrop}
            onBackdropChange={setBackdrop}
            overlayRenderer={overlayRenderer}
            crtAspect={crtAspect}
            crtScanlines={crtScanlines}
            extraControls={
              <>
                <button
                  type="button"
                  onClick={() => setShowHitbox((h) => !h)}
                  className={`px-2 py-1 rounded text-xs font-medium border flex items-center gap-1 transition ${
                    showHitbox
                      ? 'bg-[#FF55FF]/15 border-[#FF55FF]/45 text-[#FF55FF]'
                      : 'bg-white/5 border-white/10 text-slate-300'
                  }`}
                >
                  <Crosshair className="w-3.5 h-3.5" />
                  Hitbox
                </button>
                <button
                  type="button"
                  onClick={() => setSeqFrames((f) => [...f, selectedIdx])}
                  className="px-2 py-1 rounded text-xs font-medium bg-white/5 border border-white/10 text-slate-200 hover:bg-white/10 flex items-center gap-1"
                  title="Append sprite to animation sequence"
                >
                  <Plus className="w-3.5 h-3.5 text-[#55FF55]" />
                  Add Frame
                </button>
              </>
            }
          />
        </div>

        {/* Animation Sequencer Dock */}
        <div className="rounded-xl border border-white/10 bg-[#11141C] p-3 flex flex-col md:flex-row items-center gap-4">
          <div className="w-24 h-24 shrink-0 rounded-lg border border-white/15 checker-dark flex items-center justify-center p-2">
            <canvas ref={seqCanvasRef} className="max-w-full max-h-full pixelated" />
          </div>

          <div className="flex-1 min-w-0 space-y-2 w-full">
            <div className="flex flex-wrap items-center justify-between gap-2">
              <div className="flex items-center gap-2">
                <Film className="w-4 h-4 text-[#FF55FF]" />
                <span className="text-xs font-semibold text-white">Animation Sequencer</span>
                <span className="text-[11px] font-mono text-slate-400">
                  Frames: [{seqFrames.join(', ')}]
                </span>
              </div>

              <div className="flex items-center gap-1.5">
                <input
                  type="number"
                  min={0}
                  max={archive.ega.spriteTable.length - 1}
                  value={rangeStart}
                  onChange={(e) => setRangeStart(Number(e.target.value))}
                  className="w-14 px-1.5 py-0.5 rounded bg-black/50 border border-white/10 text-xs font-mono text-white"
                />
                <span className="text-xs text-slate-500">..</span>
                <input
                  type="number"
                  min={0}
                  max={archive.ega.spriteTable.length - 1}
                  value={rangeEnd}
                  onChange={(e) => setRangeEnd(Number(e.target.value))}
                  className="w-14 px-1.5 py-0.5 rounded bg-black/50 border border-white/10 text-xs font-mono text-white"
                />
                <button
                  type="button"
                  onClick={() => applyRange(rangeStart, rangeEnd)}
                  className="px-2 py-1 rounded bg-white/10 text-[11px] font-medium text-white hover:bg-white/15"
                >
                  Load Range
                </button>
                <button
                  type="button"
                  onClick={handleExportSpritesheet}
                  className="px-2 py-1 rounded bg-[#55FFFF]/15 border border-[#55FFFF]/40 text-[#55FFFF] text-[11px] font-medium flex items-center gap-1"
                >
                  <Download className="w-3 h-3" /> Sheet PNG
                </button>
              </div>
            </div>

            <div className="flex flex-wrap items-center gap-2">
              <button
                type="button"
                onClick={() => {
                  setSeqPlaying(false);
                  setSeqStep((s) => (s - 1 + effectiveSeq.length) % Math.max(1, effectiveSeq.length));
                }}
                className="p-1.5 rounded bg-white/5 border border-white/10 text-slate-300 hover:text-white"
              >
                <ChevronLeft className="w-3.5 h-3.5" />
              </button>
              <button
                type="button"
                onClick={() => setSeqPlaying((p) => !p)}
                className="px-3 py-1 rounded bg-[#FF55FF]/20 border border-[#FF55FF]/50 text-[#FF55FF] text-xs font-semibold flex items-center gap-1"
              >
                {seqPlaying ? <Pause className="w-3.5 h-3.5" /> : <Play className="w-3.5 h-3.5" />}
                {seqPlaying ? 'Pause' : 'Play'}
              </button>
              <button
                type="button"
                onClick={() => {
                  setSeqPlaying(false);
                  setSeqStep((s) => (s + 1) % Math.max(1, effectiveSeq.length));
                }}
                className="p-1.5 rounded bg-white/5 border border-white/10 text-slate-300 hover:text-white"
              >
                <ChevronRight className="w-3.5 h-3.5" />
              </button>

              <label className="flex items-center gap-2 text-xs font-mono text-slate-300 ml-2">
                FPS: {seqFps}
                <input
                  type="range"
                  min={2}
                  max={35}
                  value={seqFps}
                  onChange={(e) => setSeqFps(Number(e.target.value))}
                  className="w-24 accent-[#FF55FF]"
                />
              </label>

              <button
                type="button"
                onClick={() => setPingPong((p) => !p)}
                className={`px-2 py-1 rounded text-[11px] font-medium border ${
                  pingPong
                    ? 'bg-[#55FFFF]/15 border-[#55FFFF]/40 text-[#55FFFF]'
                    : 'bg-black/30 border-white/10 text-slate-400'
                }`}
              >
                Ping-Pong
              </button>

              <button
                type="button"
                onClick={() => setOnionSkin((o) => !o)}
                className={`px-2 py-1 rounded text-[11px] font-medium border flex items-center gap-1 ${
                  onionSkin
                    ? 'bg-[#FFFF55]/15 border-[#FFFF55]/40 text-[#FFFF55]'
                    : 'bg-black/30 border-white/10 text-slate-400'
                }`}
              >
                <Layers className="w-3 h-3" /> Onion Skin
              </button>

              <button
                type="button"
                onClick={() => setSeqFrames([selectedIdx])}
                className="p-1.5 rounded bg-white/5 border border-white/10 text-slate-400 hover:text-rose-400 ml-auto"
                title="Reset sequence to current sprite"
              >
                <Trash2 className="w-3.5 h-3.5" />
              </button>
            </div>
          </div>
        </div>
      </div>

      {/* Right Inspector */}
      <aside className="w-72 shrink-0 border-l border-white/10 bg-[#11141C] p-3 space-y-3 overflow-y-auto">
        <BitplaneInspector masked planeFilter={planeFilter} onChange={setPlaneFilter} />

        {activeMeta && (
          <div className="rounded-lg border border-white/10 bg-[#171B26] p-3 space-y-2">
            <div className="text-xs font-semibold text-white">spritetable Entry #{selectedIdx}</div>
            <dl className="space-y-1.5 text-xs font-mono">
              <div className="flex justify-between">
                <dt className="text-slate-400">Size (px):</dt>
                <dd className="text-white">
                  {activeMeta.width} × {activeMeta.height}
                </dd>
              </div>
              <div className="flex justify-between">
                <dt className="text-slate-400">Origin (px):</dt>
                <dd className="text-[#55FFFF]">
                  ({activeMeta.orgx >> 4}, {activeMeta.orgy >> 4})
                </dd>
              </div>
              <div className="flex justify-between">
                <dt className="text-slate-400">Hitbox (px):</dt>
                <dd className="text-[#FF55FF]">
                  ({activeMeta.xl >> 4},{activeMeta.yl >> 4}) → ({activeMeta.xh >> 4},
                  {activeMeta.yh >> 4})
                </dd>
              </div>
              <div className="flex justify-between">
                <dt className="text-slate-400">Shifts:</dt>
                <dd className="text-slate-200">{activeMeta.shifts}</dd>
              </div>
              <div className="flex justify-between">
                <dt className="text-slate-400">Global Box:</dt>
                <dd className="text-slate-400 text-[10px]">
                  [{activeMeta.xl},{activeMeta.yl}]..[{activeMeta.xh},{activeMeta.yh}]
                </dd>
              </div>
            </dl>
          </div>
        )}
      </aside>
    </div>
  );
};
