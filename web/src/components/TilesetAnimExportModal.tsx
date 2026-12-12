import React, { useEffect, useMemo, useRef, useState } from 'react';
import { Download, FileJson, Film, X } from 'lucide-react';
import type { Keen4Archive } from '../formats/loader';
import type { PalettePreset } from '../formats/palette';
import { downloadCanvasPng, triggerDownload } from '../formats/export';
import {
  extractUniqueTileAnimCycles,
  renderAllCyclesSpritesheet,
} from '../formats/tileAnimExport';

interface TilesetAnimExportModalProps {
  open: boolean;
  onClose: () => void;
  archive: Keen4Archive;
  palette: PalettePreset;
  initialLayer: 'bg' | 'fg';
}

type LayerChoice = 'bg' | 'fg' | 'both';

export const TilesetAnimExportModal: React.FC<TilesetAnimExportModalProps> = ({
  open,
  onClose,
  archive,
  palette,
  initialLayer,
}) => {
  const [layer, setLayer] = useState<LayerChoice>(initialLayer);
  const [lengthFilter, setLengthFilter] = useState<number | 'all'>('all');
  const [scale, setScale] = useState<1 | 2 | 4>(2);
  const [padding, setPadding] = useState<0 | 1 | 2>(1);
  const [shortRowMode, setShortRowMode] = useState<'empty' | 'repeat'>('empty');
  const previewCanvasRef = useRef<HTMLCanvasElement>(null);

  useEffect(() => {
    if (open) setLayer(initialLayer);
  }, [open, initialLayer]);

  const allCycles = useMemo(() => {
    const bg = extractUniqueTileAnimCycles(archive.maps, 'bg');
    const fg = extractUniqueTileAnimCycles(archive.maps, 'fg');
    return { bg, fg };
  }, [archive]);

  const filteredCycles = useMemo(() => {
    const base =
      layer === 'bg'
        ? allCycles.bg
        : layer === 'fg'
          ? allCycles.fg
          : [...allCycles.bg, ...allCycles.fg];
    if (lengthFilter === 'all') return base;
    return base.filter((c) => c.frames.length === lengthFilter);
  }, [allCycles, layer, lengthFilter]);

  const sheetResult = useMemo(() => {
    if (!open || filteredCycles.length === 0) return null;
    return renderAllCyclesSpritesheet(archive, palette, filteredCycles, {
      scale,
      padding,
      shortRowMode,
    });
  }, [open, archive, palette, filteredCycles, scale, padding, shortRowMode]);

  useEffect(() => {
    const dst = previewCanvasRef.current;
    if (!dst || !sheetResult) return;
    const src = sheetResult.canvas;
    dst.width = src.width;
    dst.height = src.height;
    const ctx = dst.getContext('2d');
    if (!ctx) return;
    ctx.imageSmoothingEnabled = false;
    ctx.clearRect(0, 0, dst.width, dst.height);
    ctx.drawImage(src, 0, 0);
  }, [sheetResult]);

  if (!open) return null;

  const availableLengths = Array.from(
    new Set(
      (layer === 'bg'
        ? allCycles.bg
        : layer === 'fg'
          ? allCycles.fg
          : [...allCycles.bg, ...allCycles.fg]
      ).map((c) => c.frames.length),
    ),
  ).sort((a, b) => a - b);

  const filePrefix = `keen4_${layer === 'both' ? 'all' : layer}_tile_anims_${scale}x`;

  return (
    <div
      className="fixed inset-0 z-50 bg-black/75 backdrop-blur-sm flex items-center justify-center p-4"
      onClick={onClose}
    >
      <div
        className="w-full max-w-4xl rounded-2xl border border-white/15 bg-[#11141C] shadow-2xl overflow-hidden flex flex-col max-h-[90vh]"
        onClick={(e) => e.stopPropagation()}
      >
        {/* Header */}
        <div className="px-5 py-3.5 border-b border-white/10 flex items-center justify-between">
          <div className="flex items-center gap-2.5">
            <Film className="w-4 h-4 text-emerald-400" />
            <h2 className="text-sm font-semibold text-white">
              Export All Tileset Animations as Spritesheet
            </h2>
          </div>
          <button type="button" onClick={onClose} className="text-slate-400 hover:text-white">
            <X className="w-4 h-4" />
          </button>
        </div>

        {/* Options Bar */}
        <div className="px-5 py-3 border-b border-white/10 bg-[#151923] flex flex-wrap items-center justify-between gap-3">
          <div className="flex flex-wrap items-center gap-2">
            {/* Layer selector */}
            <div className="flex items-center bg-black/40 p-0.5 rounded-lg border border-white/10">
              {(
                [
                  ['bg', `BG (${allCycles.bg.length})`],
                  ['fg', `FG (${allCycles.fg.length})`],
                  ['both', `Both (${allCycles.bg.length + allCycles.fg.length})`],
                ] as const
              ).map(([id, label]) => (
                <button
                  key={id}
                  type="button"
                  onClick={() => {
                    setLayer(id);
                    setLengthFilter('all');
                  }}
                  className={`px-2.5 py-1 rounded text-xs font-medium ${
                    layer === id
                      ? 'bg-[#55FFFF]/20 text-[#55FFFF] border border-[#55FFFF]/40'
                      : 'text-slate-400 hover:text-white'
                  }`}
                >
                  {label}
                </button>
              ))}
            </div>

            {/* Length filter */}
            <div className="flex items-center bg-black/40 p-0.5 rounded-lg border border-white/10">
              <button
                type="button"
                onClick={() => setLengthFilter('all')}
                className={`px-2 py-1 rounded text-[11px] font-mono ${
                  lengthFilter === 'all' ? 'bg-[#FFFF55]/20 text-[#FFFF55]' : 'text-slate-400'
                }`}
              >
                All
              </button>
              {availableLengths.map((len) => (
                <button
                  key={len}
                  type="button"
                  onClick={() => setLengthFilter(len)}
                  className={`px-2 py-1 rounded text-[11px] font-mono ${
                    lengthFilter === len ? 'bg-[#FFFF55]/20 text-[#FFFF55]' : 'text-slate-400'
                  }`}
                >
                  {len}f
                </button>
              ))}
            </div>
          </div>

          <div className="flex flex-wrap items-center gap-2">
            {/* Scale */}
            <div className="flex items-center gap-1 bg-black/40 px-2 py-1 rounded border border-white/10 text-[11px] font-mono">
              <span className="text-slate-400">Scale:</span>
              {([1, 2, 4] as const).map((s) => (
                <button
                  key={s}
                  type="button"
                  onClick={() => setScale(s)}
                  className={`px-1.5 py-0.5 rounded ${
                    scale === s ? 'bg-white/20 text-white' : 'text-slate-400 hover:text-white'
                  }`}
                >
                  {s}×
                </button>
              ))}
            </div>

            {/* Padding */}
            <div className="flex items-center gap-1 bg-black/40 px-2 py-1 rounded border border-white/10 text-[11px] font-mono">
              <span className="text-slate-400">Pad:</span>
              {([0, 1, 2] as const).map((p) => (
                <button
                  key={p}
                  type="button"
                  onClick={() => setPadding(p)}
                  className={`px-1.5 py-0.5 rounded ${
                    padding === p ? 'bg-white/20 text-white' : 'text-slate-400 hover:text-white'
                  }`}
                >
                  {p}px
                </button>
              ))}
            </div>

            {/* Short rows */}
            <button
              type="button"
              onClick={() => setShortRowMode((m) => (m === 'empty' ? 'repeat' : 'empty'))}
              className="px-2.5 py-1 rounded bg-black/40 border border-white/10 text-[11px] font-mono text-slate-300 hover:text-white"
              title="How shorter animation rows fill remaining columns"
            >
              Short rows: {shortRowMode === 'empty' ? 'Transparent' : 'Loop'}
            </button>
          </div>
        </div>

        {/* Live Spritesheet Preview */}
        <div className="flex-1 overflow-auto p-5 checker-dark flex items-start justify-center min-h-[260px]">
          {sheetResult ? (
            <div className="inline-block rounded-lg border border-white/15 bg-black/30 p-2 shadow-2xl">
              <canvas ref={previewCanvasRef} className="pixelated block" />
            </div>
          ) : (
            <div className="text-xs font-mono text-slate-500 self-center">
              No animations match filter.
            </div>
          )}
        </div>

        {/* Footer */}
        <div className="px-5 py-3 border-t border-white/10 bg-[#11141C] flex flex-wrap items-center justify-between gap-3">
          <div className="text-xs font-mono text-slate-400">
            {filteredCycles.length} rows (1 animation per row) × {sheetResult?.maxCols ?? 0} cols •{' '}
            {sheetResult ? `${sheetResult.canvas.width}×${sheetResult.canvas.height} px` : '0×0 px'}
          </div>

          <div className="flex items-center gap-2">
            {sheetResult && (
              <>
                <button
                  type="button"
                  onClick={() =>
                    triggerDownload(
                      new Blob([JSON.stringify(sheetResult.metadata, null, 2)], {
                        type: 'application/json',
                      }),
                      `${filePrefix}.json`,
                    )
                  }
                  className="px-3.5 py-1.5 rounded-lg bg-white/10 border border-white/15 text-xs font-semibold text-white hover:bg-white/15 flex items-center gap-1.5"
                >
                  <FileJson className="w-3.5 h-3.5 text-[#FF55FF]" />
                  Export JSON
                </button>
                <button
                  type="button"
                  onClick={() => downloadCanvasPng(sheetResult.canvas, `${filePrefix}.png`)}
                  className="px-4 py-1.5 rounded-lg bg-[#55FFFF] text-[#0B0D12] text-xs font-semibold hover:brightness-110 flex items-center gap-1.5"
                >
                  <Download className="w-3.5 h-3.5" />
                  Export Spritesheet PNG
                </button>
              </>
            )}
          </div>
        </div>
      </div>
    </div>
  );
};
