import React, { useEffect, useMemo, useRef, useState } from 'react';
import { Film, Pause, Play, Search } from 'lucide-react';
import type { Keen4Archive } from '../formats/loader';
import { EGA_CHUNK_LAYOUT, type PlaneFilter } from '../formats/egagraph';
import { PALETTE_PRESETS, type PalettePresetId } from '../formats/palette';
import { CanvasStage, type BackdropKind } from './CanvasStage';
import { BitplaneInspector } from './BitplaneInspector';
import { imageDataToDataUrl } from './assetHelpers';

interface GraphicsViewProps {
  archive: Keen4Archive;
  paletteId: PalettePresetId;
  crtAspect: boolean;
  crtScanlines: boolean;
}

type GraphicsCategory = 'pics' | 'picms' | 'terminator';

export const GraphicsView: React.FC<GraphicsViewProps> = ({
  archive,
  paletteId,
  crtAspect,
  crtScanlines,
}) => {
  const palette = PALETTE_PRESETS[paletteId];
  const [category, setCategory] = useState<GraphicsCategory>('pics');
  const [selectedIdx, setSelectedIdx] = useState(0);
  const [query, setQuery] = useState('');
  const [backdrop, setBackdrop] = useState<BackdropKind>('checker-dark');
  const [planeFilter, setPlaneFilter] = useState<PlaneFilter>('composite');
  const [termColorIdx, setTermColorIdx] = useState(14); // Yellow default
  const [scrollPlaying, setScrollPlaying] = useState(false);
  const scrollerCanvasRef = useRef<HTMLCanvasElement>(null);

  const picsList = useMemo(() => {
    return archive.ega.picTable
      .map((meta, idx) => ({
        idx,
        chunkId: EGA_CHUNK_LAYOUT.START_PICS + idx,
        width: meta.width,
        height: meta.height,
        slice: archive.ega.getCompressedSlice(EGA_CHUNK_LAYOUT.START_PICS + idx),
        thumbUrl: (() => {
          const d = archive.ega.getPicImageData(idx, palette);
          return d ? imageDataToDataUrl(d) : '';
        })(),
      }))
      .filter((item) => {
        if (!query.trim()) return true;
        const q = query.toLowerCase();
        return (
          String(item.idx).includes(q) ||
          String(item.chunkId).includes(q) ||
          `${item.width}x${item.height}`.includes(q)
        );
      });
  }, [archive, palette, query]);

  const picmsList = useMemo(() => {
    return archive.ega.picmTable.map((meta, idx) => ({
      idx,
      chunkId: EGA_CHUNK_LAYOUT.START_PICM + idx,
      width: meta.width,
      height: meta.height,
      slice: archive.ega.getCompressedSlice(EGA_CHUNK_LAYOUT.START_PICM + idx),
      thumbUrl: (() => {
        const d = archive.ega.getPicmImageData(idx, palette);
        return d ? imageDataToDataUrl(d) : '';
      })(),
    }));
  }, [archive, palette]);

  const termList = useMemo(() => {
    return ([0, 1] as const).map((idx) => {
      const t = archive.ega.getTerminatorBitmap(idx);
      const rgba: [number, number, number, number] = [
        palette.rgba[termColorIdx * 4],
        palette.rgba[termColorIdx * 4 + 1],
        palette.rgba[termColorIdx * 4 + 2],
        255,
      ];
      return {
        idx,
        chunkId: t.chunkId,
        title: t.title,
        width: t.width,
        height: t.height,
        slice: archive.ega.getCompressedSlice(t.chunkId),
        imgData: archive.ega.renderTerminatorToRgba(t, rgba),
      };
    });
  }, [archive, palette, termColorIdx]);

  const activeImage = useMemo(() => {
    if (category === 'pics') {
      const safe = Math.min(selectedIdx, archive.ega.picTable.length - 1);
      return archive.ega.getPicImageData(safe, palette, planeFilter);
    }
    if (category === 'picms') {
      const safe = Math.min(selectedIdx, archive.ega.picmTable.length - 1);
      return archive.ega.getPicmImageData(safe, palette, planeFilter);
    }
    const safe = Math.min(selectedIdx, termList.length - 1);
    return termList[safe].imgData;
  }, [category, selectedIdx, archive, palette, planeFilter, termList]);

  // Intro 320x200 scroller simulation when viewing Terminator bitmaps
  useEffect(() => {
    if (!scrollPlaying || category !== 'terminator') return;
    const term = termList[Math.min(selectedIdx, 1)];
    const offCanvas = document.createElement('canvas');
    offCanvas.width = term.width;
    offCanvas.height = term.height;
    offCanvas.getContext('2d')?.putImageData(term.imgData, 0, 0);

    let x = -320;
    let raf = 0;
    const step = () => {
      const target = scrollerCanvasRef.current;
      if (target) {
        const ctx = target.getContext('2d');
        if (ctx) {
          ctx.fillStyle = '#000000';
          ctx.fillRect(0, 0, 320, 200);
          ctx.imageSmoothingEnabled = false;
          ctx.drawImage(offCanvas, -x, 0);
        }
      }
      x += 3;
      if (x > term.width) x = -320;
      raf = requestAnimationFrame(step);
    };
    raf = requestAnimationFrame(step);
    return () => cancelAnimationFrame(raf);
  }, [scrollPlaying, category, selectedIdx, termList]);

  const activeMeta = (() => {
    if (category === 'pics') {
      const idx = Math.min(selectedIdx, archive.ega.picTable.length - 1);
      const m = archive.ega.picTable[idx];
      const chunkId = EGA_CHUNK_LAYOUT.START_PICS + idx;
      return {
        label: `Pic #${idx}`,
        chunkId,
        width: m.width,
        height: m.height,
        masked: false,
        compBytes: archive.ega.getCompressedSlice(chunkId)?.length ?? 0,
        expBytes: m.widthBytes * m.height * 4,
      };
    }
    if (category === 'picms') {
      const idx = Math.min(selectedIdx, archive.ega.picmTable.length - 1);
      const m = archive.ega.picmTable[idx];
      const chunkId = EGA_CHUNK_LAYOUT.START_PICM + idx;
      return {
        label: `Masked Pic #${idx}`,
        chunkId,
        width: m.width,
        height: m.height,
        masked: true,
        compBytes: archive.ega.getCompressedSlice(chunkId)?.length ?? 0,
        expBytes: m.widthBytes * m.height * 5,
      };
    }
    const t = termList[Math.min(selectedIdx, 1)];
    return {
      label: t.title,
      chunkId: t.chunkId,
      width: t.width,
      height: t.height,
      masked: false,
      compBytes: t.slice?.length ?? 0,
      expBytes: t.width * t.height,
    };
  })();

  return (
    <div className="h-full flex overflow-hidden">
      {/* Left Gallery List */}
      <aside className="w-80 shrink-0 border-r border-white/10 bg-[#11141C] flex flex-col">
        <div className="p-2.5 border-b border-white/10 space-y-2">
          <div className="grid grid-cols-3 gap-1 bg-black/40 p-1 rounded-lg border border-white/10">
            {(
              [
                ['pics', `Pics (${archive.ega.picTable.length})`],
                ['picms', `PicM (${archive.ega.picmTable.length})`],
                ['terminator', 'Intro (2)'],
              ] as const
            ).map(([id, label]) => (
              <button
                key={id}
                type="button"
                onClick={() => {
                  setCategory(id);
                  setSelectedIdx(0);
                  setScrollPlaying(false);
                  if (id === 'terminator' && planeFilter === 'mask') setPlaneFilter('composite');
                }}
                className={`py-1.5 px-2 rounded text-[11px] font-medium transition ${
                  category === id
                    ? 'bg-[#55FFFF]/20 text-[#55FFFF] border border-[#55FFFF]/40'
                    : 'text-slate-400 hover:text-white'
                }`}
              >
                {label}
              </button>
            ))}
          </div>

          {category === 'pics' && (
            <div className="relative">
              <Search className="w-3.5 h-3.5 text-slate-500 absolute left-2.5 top-2.5" />
              <input
                type="text"
                value={query}
                onChange={(e) => setQuery(e.target.value)}
                placeholder="Filter #index, chunk, or WxH..."
                className="w-full pl-8 pr-3 py-1.5 rounded-lg bg-black/40 border border-white/10 text-xs text-white placeholder:text-slate-500 focus:outline-none focus:border-[#55FFFF]/60"
              />
            </div>
          )}
        </div>

        <div className="flex-1 overflow-y-auto p-2.5">
          {category === 'pics' && (
            <div className="grid grid-cols-2 gap-2">
              {picsList.map((item) => {
                const active = selectedIdx === item.idx;
                return (
                  <button
                    key={item.idx}
                    type="button"
                    onClick={() => setSelectedIdx(item.idx)}
                    className={`rounded-lg border p-2 text-left transition flex flex-col gap-1.5 ${
                      active
                        ? 'bg-[#55FFFF]/12 border-[#55FFFF]/50'
                        : 'bg-[#171B26]/70 border-white/5 hover:border-white/20'
                    }`}
                  >
                    <div className="h-20 w-full rounded bg-black/40 flex items-center justify-center overflow-hidden p-1">
                      <img src={item.thumbUrl} alt="" className="max-h-full max-w-full pixelated" />
                    </div>
                    <div className="flex items-center justify-between text-[10px] font-mono">
                      <span className="text-white">Pic #{item.idx}</span>
                      <span className="text-slate-400">
                        {item.width}×{item.height}
                      </span>
                    </div>
                  </button>
                );
              })}
            </div>
          )}

          {category === 'picms' && (
            <div className="space-y-2">
              {picmsList.map((item) => (
                <button
                  key={item.idx}
                  type="button"
                  onClick={() => setSelectedIdx(item.idx)}
                  className={`w-full rounded-lg border p-2.5 text-left transition ${
                    selectedIdx === item.idx
                      ? 'bg-[#55FFFF]/12 border-[#55FFFF]/50'
                      : 'bg-[#171B26] border-white/5 hover:border-white/20'
                  }`}
                >
                  <div className="h-24 w-full rounded checker-dark flex items-center justify-center p-1 mb-2">
                    <img src={item.thumbUrl} alt="" className="max-h-full max-w-full pixelated" />
                  </div>
                  <div className="flex justify-between text-xs font-mono">
                    <span className="text-white">Masked Pic #{item.idx}</span>
                    <span className="text-slate-400">
                      {item.width}×{item.height}
                    </span>
                  </div>
                </button>
              ))}
            </div>
          )}

          {category === 'terminator' && (
            <div className="space-y-2">
              {termList.map((t) => (
                <button
                  key={t.idx}
                  type="button"
                  onClick={() => setSelectedIdx(t.idx)}
                  className={`w-full rounded-lg border p-3 text-left transition ${
                    selectedIdx === t.idx
                      ? 'bg-[#FFFF55]/12 border-[#FFFF55]/50'
                      : 'bg-[#171B26] border-white/5 hover:border-white/20'
                  }`}
                >
                  <div className="text-xs font-semibold text-white">{t.title}</div>
                  <div className="text-[11px] font-mono text-slate-400 mt-1">
                    Chunk #{t.chunkId} • {t.width}×{t.height} RLE scanlines
                  </div>
                </button>
              ))}
            </div>
          )}
        </div>
      </aside>

      {/* Center Canvas Stage */}
      <div className="flex-1 p-3 min-w-0 flex flex-col gap-3">
        {scrollPlaying && category === 'terminator' ? (
          <div className="flex-1 rounded-xl border border-white/10 bg-black flex flex-col items-center justify-center p-6 gap-4">
            <div className="flex items-center justify-between w-full max-w-2xl">
              <span className="text-xs font-mono text-[#FFFF55] flex items-center gap-2">
                <Film className="w-4 h-4" /> 320×200 EGA Intro Scroller Simulation
              </span>
              <button
                type="button"
                onClick={() => setScrollPlaying(false)}
                className="px-3 py-1 rounded bg-white/10 text-xs text-white hover:bg-white/20 flex items-center gap-1"
              >
                <Pause className="w-3.5 h-3.5" /> Exit Simulation
              </button>
            </div>
            <canvas
              ref={scrollerCanvasRef}
              width={320}
              height={200}
              className="w-full max-w-2xl aspect-[320/200] pixelated rounded-lg border border-white/20 shadow-2xl"
            />
          </div>
        ) : (
          <CanvasStage
            imageData={activeImage}
            filename={`keen4_${category}_${selectedIdx}_chunk${activeMeta.chunkId}.png`}
            title={activeMeta.label}
            subtitle={`Chunk ${activeMeta.chunkId} • ${activeMeta.width}×${activeMeta.height}px`}
            initialZoom={category === 'terminator' ? 1 : 2}
            minZoom={0.5}
            maxZoom={16}
            backdrop={backdrop}
            onBackdropChange={setBackdrop}
            crtAspect={crtAspect}
            crtScanlines={crtScanlines}
            extraControls={
              category === 'terminator' ? (
                <button
                  type="button"
                  onClick={() => setScrollPlaying(true)}
                  className="px-2.5 py-1 rounded bg-[#FFFF55]/15 border border-[#FFFF55]/40 text-[#FFFF55] text-xs font-medium flex items-center gap-1 hover:bg-[#FFFF55]/25"
                >
                  <Play className="w-3.5 h-3.5" />
                  Intro Scroller
                </button>
              ) : undefined
            }
          />
        )}
      </div>

      {/* Right Metadata & Bitplane Inspector */}
      <aside className="w-72 shrink-0 border-l border-white/10 bg-[#11141C] p-3 space-y-3 overflow-y-auto">
        {category !== 'terminator' ? (
          <BitplaneInspector
            masked={activeMeta.masked}
            planeFilter={planeFilter}
            onChange={setPlaneFilter}
          />
        ) : (
          <div className="rounded-lg border border-white/10 bg-[#171B26] p-3 space-y-2">
            <div className="text-xs font-semibold text-white">Terminator RLE Fill Color</div>
            <div className="grid grid-cols-8 gap-1.5">
              {palette.colorsHex.map((hex, i) => (
                <button
                  key={i}
                  type="button"
                  onClick={() => setTermColorIdx(i)}
                  className={`h-6 rounded border ${
                    termColorIdx === i ? 'border-white ring-2 ring-[#55FFFF]' : 'border-white/20'
                  }`}
                  style={{ backgroundColor: hex }}
                  title={`EGA Color ${i}`}
                />
              ))}
            </div>
          </div>
        )}

        <div className="rounded-lg border border-white/10 bg-[#171B26] p-3 space-y-2">
          <div className="text-xs font-semibold text-white">Chunk Telemetry</div>
          <dl className="space-y-1.5 text-xs font-mono">
            <div className="flex justify-between">
              <dt className="text-slate-400">EGAGRAPH Chunk:</dt>
              <dd className="text-[#55FFFF]">#{activeMeta.chunkId}</dd>
            </div>
            <div className="flex justify-between">
              <dt className="text-slate-400">Dimensions:</dt>
              <dd className="text-white">
                {activeMeta.width} × {activeMeta.height}
              </dd>
            </div>
            <div className="flex justify-between">
              <dt className="text-slate-400">Huffman Size:</dt>
              <dd className="text-slate-200">{activeMeta.compBytes} B</dd>
            </div>
            <div className="flex justify-between">
              <dt className="text-slate-400">Decoded Size:</dt>
              <dd className="text-slate-200">{activeMeta.expBytes} B</dd>
            </div>
            <div className="flex justify-between">
              <dt className="text-slate-400">Format:</dt>
              <dd className="text-slate-300">
                {category === 'terminator'
                  ? 'RLE Scanlines'
                  : activeMeta.masked
                    ? 'Planar M+BGRI'
                    : 'Planar BGRI'}
              </dd>
            </div>
          </dl>
        </div>
      </aside>
    </div>
  );
};
