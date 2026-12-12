import React, { useCallback, useEffect, useRef, useState } from 'react';
import { Download, Grid, Maximize2, RotateCcw, ZoomIn, ZoomOut } from 'lucide-react';
import { downloadImageDataPng } from '../formats/export';

export type BackdropKind = 'checker-dark' | 'checker-light' | 'black' | 'ega-blue' | 'ega-cyan';

interface CanvasStageProps {
  imageData: ImageData | null;
  filename: string;
  title?: string;
  subtitle?: string;
  initialZoom?: number;
  minZoom?: number;
  maxZoom?: number;
  allowGrid?: boolean;
  backdrop?: BackdropKind;
  onBackdropChange?: (next: BackdropKind) => void;
  overlayRenderer?: (ctx: CanvasRenderingContext2D, zoom: number) => void;
  crtAspect?: boolean;
  crtScanlines?: boolean;
  extraControls?: React.ReactNode;
}

const BACKDROP_CLASS: Record<BackdropKind, string> = {
  'checker-dark': 'checker-dark',
  'checker-light': 'checker-light',
  black: 'bg-black',
  'ega-blue': 'bg-[#0000AA]',
  'ega-cyan': 'bg-[#00AAAA]',
};

export const CanvasStage: React.FC<CanvasStageProps> = ({
  imageData,
  filename,
  title,
  subtitle,
  initialZoom = 4,
  minZoom = 1,
  maxZoom = 16,
  allowGrid = true,
  backdrop = 'checker-dark',
  onBackdropChange,
  overlayRenderer,
  crtAspect = false,
  crtScanlines = false,
  extraControls,
}) => {
  const containerRef = useRef<HTMLDivElement>(null);
  const canvasRef = useRef<HTMLCanvasElement>(null);
  const overlayRef = useRef<HTMLCanvasElement>(null);

  const [zoom, setZoom] = useState(initialZoom);
  const [pan, setPan] = useState({ x: 0, y: 0 });
  const [showGrid, setShowGrid] = useState(false);
  const [isDragging, setIsDragging] = useState(false);
  const dragStartRef = useRef({ x: 0, y: 0, panX: 0, panY: 0 });

  useEffect(() => {
    setPan({ x: 0, y: 0 });
  }, [imageData?.width, imageData?.height]);

  useEffect(() => {
    const canvas = canvasRef.current;
    if (!canvas || !imageData) return;
    canvas.width = imageData.width;
    canvas.height = imageData.height;
    const ctx = canvas.getContext('2d');
    if (!ctx) return;
    ctx.putImageData(imageData, 0, 0);
  }, [imageData]);

  useEffect(() => {
    const ov = overlayRef.current;
    if (!ov || !imageData) return;
    const w = Math.max(1, Math.round(imageData.width * zoom));
    const h = Math.max(1, Math.round(imageData.height * zoom));
    ov.width = w;
    ov.height = h;
    const ctx = ov.getContext('2d');
    if (!ctx) return;
    ctx.clearRect(0, 0, w, h);

    if (showGrid && zoom >= 4) {
      ctx.strokeStyle = 'rgba(255,255,255,0.14)';
      ctx.lineWidth = 1;
      ctx.beginPath();
      for (let x = 0; x <= imageData.width; x++) {
        const px = Math.floor(x * zoom) + 0.5;
        ctx.moveTo(px, 0);
        ctx.lineTo(px, h);
      }
      for (let y = 0; y <= imageData.height; y++) {
        const py = Math.floor(y * zoom) + 0.5;
        ctx.moveTo(0, py);
        ctx.lineTo(w, py);
      }
      ctx.stroke();
    }

    if (overlayRenderer) {
      overlayRenderer(ctx, zoom);
    }
  }, [imageData, zoom, showGrid, overlayRenderer]);

  const handleFit = useCallback(() => {
    const el = containerRef.current;
    if (!el || !imageData) return;
    const pad = 48;
    const scaleX = (el.clientWidth - pad) / imageData.width;
    const scaleY = (el.clientHeight - pad) / imageData.height;
    const best = Math.max(minZoom, Math.min(maxZoom, Math.floor(Math.min(scaleX, scaleY) * 2) / 2));
    setZoom(best >= 1 ? best : Math.max(0.25, Math.min(scaleX, scaleY)));
    setPan({ x: 0, y: 0 });
  }, [imageData, minZoom, maxZoom]);

  const handleWheel = (e: React.WheelEvent) => {
    e.preventDefault();
    const factor = e.deltaY < 0 ? 1.25 : 0.8;
    setZoom((z) => {
      const next = Math.max(minZoom, Math.min(maxZoom, Number((z * factor).toFixed(2))));
      return next;
    });
  };

  const handleMouseDown = (e: React.MouseEvent) => {
    if (e.button !== 0) return;
    setIsDragging(true);
    dragStartRef.current = { x: e.clientX, y: e.clientY, panX: pan.x, panY: pan.y };
  };

  const handleMouseMove = (e: React.MouseEvent) => {
    if (!isDragging) return;
    setPan({
      x: dragStartRef.current.panX + (e.clientX - dragStartRef.current.x),
      y: dragStartRef.current.panY + (e.clientY - dragStartRef.current.y),
    });
  };

  const handleMouseUp = () => setIsDragging(false);

  return (
    <div className="flex flex-col h-full w-full overflow-hidden rounded-xl border border-white/10 bg-[#0B0D12]">
      {/* Toolbar */}
      <div className="flex flex-wrap items-center justify-between gap-2 px-3 py-2 border-b border-white/10 bg-[#11141C]">
        <div className="flex items-center gap-2 min-w-0">
          {title && <span className="text-xs font-semibold text-white truncate">{title}</span>}
          {subtitle && (
            <span className="text-[11px] font-mono text-slate-400 truncate">{subtitle}</span>
          )}
        </div>

        <div className="flex items-center gap-1.5 flex-wrap">
          {extraControls}

          {onBackdropChange && (
            <div className="flex items-center gap-1 rounded-md bg-black/40 p-0.5 border border-white/10">
              {(
                [
                  ['checker-dark', 'bg-[#1b202e]', 'Dark Checker'],
                  ['checker-light', 'bg-slate-200', 'Light Checker'],
                  ['black', 'bg-black', 'Black'],
                  ['ega-blue', 'bg-[#0000AA]', 'EGA Blue'],
                  ['ega-cyan', 'bg-[#00AAAA]', 'EGA Cyan'],
                ] as const
              ).map(([id, cls, label]) => (
                <button
                  key={id}
                  type="button"
                  title={label}
                  onClick={() => onBackdropChange(id)}
                  className={`w-4 h-4 rounded-sm border transition ${cls} ${
                    backdrop === id
                      ? 'border-[#55FFFF] ring-1 ring-[#55FFFF]/60'
                      : 'border-white/20 opacity-75 hover:opacity-100'
                  }`}
                />
              ))}
            </div>
          )}

          {allowGrid && (
            <button
              type="button"
              onClick={() => setShowGrid((g) => !g)}
              title="Toggle pixel grid (visible at >= 4x zoom)"
              className={`px-2 py-1 rounded text-xs font-medium flex items-center gap-1 border transition ${
                showGrid
                  ? 'bg-[#55FFFF]/15 text-[#55FFFF] border-[#55FFFF]/40'
                  : 'bg-white/5 text-slate-300 border-white/10 hover:bg-white/10'
              }`}
            >
              <Grid className="w-3.5 h-3.5" />
              Grid
            </button>
          )}

          <div className="flex items-center rounded-md bg-white/5 border border-white/10">
            <button
              type="button"
              onClick={() => setZoom((z) => Math.max(minZoom, Number((z / 1.5).toFixed(2))))}
              className="p-1.5 text-slate-300 hover:text-white"
              title="Zoom out"
            >
              <ZoomOut className="w-3.5 h-3.5" />
            </button>
            <span className="px-2 text-[11px] font-mono text-slate-200 min-w-[44px] text-center">
              {zoom}x
            </span>
            <button
              type="button"
              onClick={() => setZoom((z) => Math.min(maxZoom, Number((z * 1.5).toFixed(2))))}
              className="p-1.5 text-slate-300 hover:text-white"
              title="Zoom in"
            >
              <ZoomIn className="w-3.5 h-3.5" />
            </button>
          </div>

          <button
            type="button"
            onClick={handleFit}
            className="p-1.5 rounded bg-white/5 border border-white/10 text-slate-300 hover:text-white hover:bg-white/10"
            title="Fit to viewport"
          >
            <Maximize2 className="w-3.5 h-3.5" />
          </button>

          <button
            type="button"
            onClick={() => {
              setZoom(initialZoom);
              setPan({ x: 0, y: 0 });
            }}
            className="p-1.5 rounded bg-white/5 border border-white/10 text-slate-300 hover:text-white hover:bg-white/10"
            title="Reset zoom & pan"
          >
            <RotateCcw className="w-3.5 h-3.5" />
          </button>

          {imageData && (
            <button
              type="button"
              onClick={() => downloadImageDataPng(imageData, filename)}
              className="px-2.5 py-1 rounded bg-[#55FFFF]/15 border border-[#55FFFF]/40 text-[#55FFFF] hover:bg-[#55FFFF]/25 text-xs font-medium flex items-center gap-1.5 transition"
            >
              <Download className="w-3.5 h-3.5" />
              PNG
            </button>
          )}
        </div>
      </div>

      {/* Viewport */}
      <div
        ref={containerRef}
        onWheel={handleWheel}
        onMouseDown={handleMouseDown}
        onMouseMove={handleMouseMove}
        onMouseUp={handleMouseUp}
        onMouseLeave={handleMouseUp}
        className={`relative flex-1 overflow-hidden flex items-center justify-center select-none ${
          isDragging ? 'cursor-grabbing' : 'cursor-grab'
        } ${BACKDROP_CLASS[backdrop]}`}
      >
        {imageData ? (
          <div
            className="relative shadow-2xl ring-1 ring-white/15"
            style={{
              width: imageData.width * zoom,
              height: imageData.height * zoom * (crtAspect ? 1.2 : 1),
              transform: `translate(${pan.x}px, ${pan.y}px)`,
            }}
          >
            <canvas
              ref={canvasRef}
              className="w-full h-full pixelated block"
              style={{ width: '100%', height: '100%' }}
            />
            <canvas
              ref={overlayRef}
              className="absolute inset-0 w-full h-full pointer-events-none"
            />
            {crtScanlines && <div className="absolute inset-0 crt-scanlines" />}
          </div>
        ) : (
          <div className="text-xs font-mono text-slate-500">Empty / Missing Chunk</div>
        )}
      </div>
    </div>
  );
};
