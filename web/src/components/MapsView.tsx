import React, { useCallback, useEffect, useMemo, useRef, useState } from 'react';
import {
  Compass,
  Download,
  Eye,
  Grid,
  Layers,
  Maximize2,
  Music,
  Paintbrush,
  Play,
  Pause,
  ShieldAlert,
  Sparkles,
  ZoomIn,
  ZoomOut,
} from 'lucide-react';
import type { Keen4Archive } from '../formats/loader';
import { PALETTE_PRESETS, type PalettePresetId } from '../formats/palette';
import { SPECIAL_TILE_TYPES } from '../formats/gamemaps';
import { OFFICIAL_SONG_NAMES } from '../formats/strings';
import { downloadCanvasPng } from '../formats/export';
import { synthesizeImfMusic } from '../audio/opl2Synth';
import { audioEngine } from '../audio/audioEngine';
import { imageDataToCanvas } from './assetHelpers';

interface MapsViewProps {
  archive: Keen4Archive;
  paletteId: PalettePresetId;
  selectedMap: number;
  onSelectMap: (idx: number) => void;
  onEditMap?: (idx: number) => void;
  crtScanlines: boolean;
}

interface HoveredTile {
  x: number;
  y: number;
  bgTile: number;
  fgTile: number;
  infoVal: number;
}

export const MapsView: React.FC<MapsViewProps> = ({
  archive,
  paletteId,
  selectedMap,
  onSelectMap,
  onEditMap,
  crtScanlines,
}) => {
  const palette = PALETTE_PRESETS[paletteId];
  const viewportRef = useRef<HTMLDivElement>(null);
  const canvasRef = useRef<HTMLCanvasElement>(null);
  const minimapRef = useRef<HTMLCanvasElement>(null);

  const [showBg, setShowBg] = useState(true);
  const [showFg, setShowFg] = useState(true);
  const [showInfo, setShowInfo] = useState(false);
  const [showCollision, setShowCollision] = useState(false);
  const [showGrid, setShowGrid] = useState(false);
  const [animateTiles, setAnimateTiles] = useState(true);

  const [zoom, setZoom] = useState(1.5);
  const [pan, setPan] = useState({ x: 24, y: 24 });
  const [isDragging, setIsDragging] = useState(false);
  const dragRef = useRef({ x: 0, y: 0, panX: 0, panY: 0, moved: false });
  const [hovered, setHovered] = useState<HoveredTile | null>(null);
  const [pinned, setPinned] = useState<HoveredTile | null>(null);

  const mapList = useMemo(() => {
    const items = [];
    for (let i = 0; i < archive.maps.mapCount; i++) {
      const meta = archive.maps.getMapMeta(i);
      const str = archive.strings.levels[i];
      items.push({
        index: i,
        width: meta.width,
        height: meta.height,
        internalName: meta.name,
        title: str?.name ?? meta.name,
        entryText: str?.entryText ?? '',
        songIndex: str?.songIndex ?? -1,
      });
    }
    return items;
  }, [archive]);

  const decodedMap = useMemo(() => archive.maps.getMap(selectedMap), [archive, selectedMap]);

  // Pre-build animated tile caches for this palette
  const tileCache = useMemo(() => {
    const bgCanvases = new Map<number, HTMLCanvasElement>();
    const fgCanvases = new Map<number, HTMLCanvasElement>();
    return {
      getBg(id: number): HTMLCanvasElement | null {
        if (bgCanvases.has(id)) return bgCanvases.get(id)!;
        const img = archive.ega.getTile16ImageData(id, palette);
        if (!img) return null;
        const c = imageDataToCanvas(img);
        bgCanvases.set(id, c);
        return c;
      },
      getFg(id: number): HTMLCanvasElement | null {
        if (fgCanvases.has(id)) return fgCanvases.get(id)!;
        const img = archive.ega.getTile16mImageData(id, palette);
        if (!img) return null;
        const c = imageDataToCanvas(img);
        fgCanvases.set(id, c);
        return c;
      },
    };
  }, [archive, palette]);

  // Compute current animated tile resolution tables (rebuilt every animation tick)
  const animLookupRef = useRef<{ bg: Uint16Array; fg: Uint16Array }>({
    bg: new Uint16Array(1296),
    fg: new Uint16Array(2916),
  });
  const [animTick, setAnimTick] = useState(0);

  // Initialize default identity mapping + animation state
  useEffect(() => {
    const bgState = Array.from({ length: 1296 }, (_, i) => ({
      tile: i,
      rem: archive.maps.tileInfo.bgSpeed[i] || 0,
    }));
    const fgState = Array.from({ length: 2916 }, (_, i) => ({
      tile: i,
      rem: archive.maps.tileInfo.fgSpeed[i] || 0,
    }));

    for (let i = 0; i < 1296; i++) animLookupRef.current.bg[i] = i;
    for (let i = 0; i < 2916; i++) animLookupRef.current.fg[i] = i;

    if (!animateTiles) {
      setAnimTick((t) => t + 1);
      return;
    }

    // Keen 4 runs tile animations on 70 Hz tics; step ~17.5 Hz (every 57ms = 4 tics) for smooth crisp perf
    const timer = window.setInterval(() => {
      const { bgAnim, bgSpeed, fgAnim, fgSpeed } = archive.maps.tileInfo;
      let changed = false;

      for (let i = 0; i < 1296; i++) {
        const cur = bgState[i].tile;
        const delta = bgAnim[cur];
        if (delta === 0) continue;
        bgState[i].rem -= 4;
        if (bgState[i].rem <= 0) {
          const next = cur + delta;
          if (next >= 0 && next < 1296) {
            bgState[i].tile = next;
            bgState[i].rem = bgSpeed[next] || 10;
            animLookupRef.current.bg[i] = next;
            changed = true;
          }
        }
      }

      for (let i = 0; i < 2916; i++) {
        const cur = fgState[i].tile;
        const delta = fgAnim[cur];
        if (delta === 0) continue;
        fgState[i].rem -= 4;
        if (fgState[i].rem <= 0) {
          const next = cur + delta;
          if (next >= 0 && next < 2916) {
            fgState[i].tile = next;
            fgState[i].rem = fgSpeed[next] || 10;
            animLookupRef.current.fg[i] = next;
            changed = true;
          }
        }
      }

      if (changed) setAnimTick((t) => t + 1);
    }, 57);

    return () => window.clearInterval(timer);
  }, [archive, animateTiles]);

  // Fit map when changing map
  const fitMap = useCallback(() => {
    const vp = viewportRef.current;
    if (!vp) return;
    const mapPxW = decodedMap.width * 16;
    const mapPxH = decodedMap.height * 16;
    const s = Math.min((vp.clientWidth - 48) / mapPxW, (vp.clientHeight - 48) / mapPxH);
    const clamped = Math.max(0.25, Math.min(3, Math.round(s * 20) / 20));
    setZoom(clamped);
    setPan({
      x: Math.round((vp.clientWidth - mapPxW * clamped) / 2),
      y: Math.round((vp.clientHeight - mapPxH * clamped) / 2),
    });
  }, [decodedMap.width, decodedMap.height]);

  useEffect(() => {
    fitMap();
    setHovered(null);
    setPinned(null);
  }, [selectedMap, fitMap]);

  // Render full map canvas (1:1 pixels = width*16 x height*16)
  useEffect(() => {
    const canvas = canvasRef.current;
    if (!canvas) return;
    const pxW = decodedMap.width * 16;
    const pxH = decodedMap.height * 16;
    if (canvas.width !== pxW || canvas.height !== pxH) {
      canvas.width = pxW;
      canvas.height = pxH;
    }
    const ctx = canvas.getContext('2d');
    if (!ctx) return;
    ctx.imageSmoothingEnabled = false;
    ctx.fillStyle = '#07090d';
    ctx.fillRect(0, 0, pxW, pxH);

    const [p0, p1, p2] = decodedMap.planes;
    const { width, height } = decodedMap;
    const { northWall, eastWall, southWall, westWall, fgIntile } = archive.maps.tileInfo;
    const bgMap = animLookupRef.current.bg;
    const fgMap = animLookupRef.current.fg;

    for (let y = 0; y < height; y++) {
      const rowOff = y * width;
      const py = y * 16;
      for (let x = 0; x < width; x++) {
        const idx = rowOff + x;
        const px = x * 16;

        if (showBg) {
          const bgId = animateTiles ? bgMap[p0[idx]] ?? p0[idx] : p0[idx];
          const tc = tileCache.getBg(bgId);
          if (tc) ctx.drawImage(tc, px, py);
        }

        if (showFg) {
          const rawFg = p1[idx];
          if (rawFg > 0) {
            const fgId = animateTiles ? fgMap[rawFg] ?? rawFg : rawFg;
            const tc = tileCache.getFg(fgId);
            if (tc) ctx.drawImage(tc, px, py);
          }
        }

        if (showCollision) {
          const fgId = p1[idx];
          if (fgId > 0 && fgId < 2916) {
            const n = northWall[fgId];
            const s = southWall[fgId];
            const w = westWall[fgId];
            const e = eastWall[fgId];
            const intile = fgIntile[fgId];
            const special = intile & 0x7f;
            const hasPriority = (intile & 0x80) !== 0;

            if (special === 3 || special === 7) {
              ctx.fillStyle = 'rgba(255, 55, 55, 0.35)';
              ctx.fillRect(px, py, 16, 16);
            } else if (special === 1) {
              ctx.fillStyle = 'rgba(255, 255, 85, 0.32)';
              ctx.fillRect(px + 5, py, 6, 16);
            } else if (special > 0) {
              ctx.fillStyle = 'rgba(85, 255, 255, 0.28)';
              ctx.fillRect(px, py, 16, 16);
            }
            if (hasPriority) {
              ctx.fillStyle = 'rgba(255, 85, 255, 0.25)';
              ctx.fillRect(px + 11, py + 1, 4, 4);
            }
            ctx.fillStyle = '#55FF55';
            if (n > 0) ctx.fillRect(px, py, 16, 2);
            if (s > 0) ctx.fillRect(px, py + 14, 16, 2);
            if (w > 0) ctx.fillRect(px, py, 2, 16);
            if (e > 0) ctx.fillRect(px + 14, py, 2, 16);
          }
        }

        if (showInfo) {
          const iv = p2[idx];
          if (iv !== 0) {
            ctx.fillStyle = 'rgba(0, 0, 0, 0.62)';
            ctx.fillRect(px + 1, py + 1, 14, 14);
            ctx.strokeStyle = iv <= 120 ? '#FFFF55' : '#55FFFF';
            ctx.lineWidth = 1;
            ctx.strokeRect(px + 0.5, py + 0.5, 15, 15);
            ctx.fillStyle = iv <= 120 ? '#FFFF55' : '#55FFFF';
            ctx.font = 'bold 7px monospace';
            ctx.textAlign = 'center';
            ctx.textBaseline = 'middle';
            const label = iv > 255 ? iv.toString(16).toUpperCase() : String(iv);
            ctx.fillText(label.slice(0, 4), px + 8, py + 8);
          }
        }
      }
    }

    if (showGrid) {
      ctx.strokeStyle = 'rgba(255, 255, 255, 0.14)';
      ctx.lineWidth = 1;
      ctx.beginPath();
      for (let x = 0; x <= width; x++) {
        ctx.moveTo(x * 16 + 0.5, 0);
        ctx.lineTo(x * 16 + 0.5, pxH);
      }
      for (let y = 0; y <= height; y++) {
        ctx.moveTo(0, y * 16 + 0.5);
        ctx.lineTo(pxW, y * 16 + 0.5);
      }
      ctx.stroke();
    }

    // Highlight active inspected cell + infoplane coordinate link arrow
    const active = pinned ?? hovered;
    if (active) {
      ctx.strokeStyle = pinned ? '#FF55FF' : '#55FFFF';
      ctx.lineWidth = 2;
      ctx.strokeRect(active.x * 16 + 1, active.y * 16 + 1, 14, 14);

      if (active.infoVal > 0xff) {
        const tx = (active.infoVal >> 8) & 0xff;
        const ty = active.infoVal & 0xff;
        if (tx < width && ty < height) {
          const x1 = active.x * 16 + 8;
          const y1 = active.y * 16 + 8;
          const x2 = tx * 16 + 8;
          const y2 = ty * 16 + 8;
          ctx.strokeStyle = '#FFFF55';
          ctx.lineWidth = 2;
          ctx.beginPath();
          ctx.moveTo(x1, y1);
          ctx.lineTo(x2, y2);
          ctx.stroke();
          ctx.strokeRect(tx * 16 + 1, ty * 16 + 1, 14, 14);
        }
      }
    }
  }, [
    decodedMap,
    tileCache,
    showBg,
    showFg,
    showInfo,
    showCollision,
    showGrid,
    animateTiles,
    animTick,
    hovered,
    pinned,
    archive,
  ]);

  // Minimap sync
  useEffect(() => {
    const mini = minimapRef.current;
    const main = canvasRef.current;
    if (!mini || !main) return;
    const maxMiniW = 160;
    const scale = maxMiniW / main.width;
    mini.width = maxMiniW;
    mini.height = Math.max(40, Math.round(main.height * scale));
    const ctx = mini.getContext('2d');
    if (!ctx) return;
    ctx.imageSmoothingEnabled = false;
    ctx.clearRect(0, 0, mini.width, mini.height);
    ctx.drawImage(main, 0, 0, mini.width, mini.height);

    const vp = viewportRef.current;
    if (vp) {
      const vx = (-pan.x / zoom) * scale;
      const vy = (-pan.y / zoom) * scale;
      const vw = (vp.clientWidth / zoom) * scale;
      const vh = (vp.clientHeight / zoom) * scale;
      ctx.strokeStyle = '#55FFFF';
      ctx.lineWidth = 1.5;
      ctx.strokeRect(vx, vy, vw, vh);
    }
  }, [decodedMap, pan, zoom, animTick, showBg, showFg, showInfo, showCollision]);

  const handleWheel = (e: React.WheelEvent) => {
    e.preventDefault();
    const vp = viewportRef.current;
    if (!vp) return;
    const rect = vp.getBoundingClientRect();
    const mx = e.clientX - rect.left;
    const my = e.clientY - rect.top;

    const factor = e.deltaY < 0 ? 1.2 : 0.84;
    const nextZoom = Math.max(0.25, Math.min(6, Number((zoom * factor).toFixed(3))));
    const worldX = (mx - pan.x) / zoom;
    const worldY = (my - pan.y) / zoom;
    setZoom(nextZoom);
    setPan({
      x: mx - worldX * nextZoom,
      y: my - worldY * nextZoom,
    });
  };

  const pickTileAtClient = (clientX: number, clientY: number): HoveredTile | null => {
    const vp = viewportRef.current;
    if (!vp) return null;
    const rect = vp.getBoundingClientRect();
    const worldX = (clientX - rect.left - pan.x) / zoom;
    const worldY = (clientY - rect.top - pan.y) / zoom;
    const tx = Math.floor(worldX / 16);
    const ty = Math.floor(worldY / 16);
    if (tx < 0 || ty < 0 || tx >= decodedMap.width || ty >= decodedMap.height) return null;
    const idx = ty * decodedMap.width + tx;
    return {
      x: tx,
      y: ty,
      bgTile: decodedMap.planes[0][idx],
      fgTile: decodedMap.planes[1][idx],
      infoVal: decodedMap.planes[2][idx],
    };
  };

  const activeInfo = pinned ?? hovered;
  const activeBgPreview = useMemo(() => {
    if (!activeInfo) return null;
    const img = archive.ega.getTile16ImageData(activeInfo.bgTile, palette);
    return img ? imageDataToCanvas(img).toDataURL() : null;
  }, [activeInfo, archive, palette]);

  const activeFgPreview = useMemo(() => {
    if (!activeInfo || activeInfo.fgTile === 0) return null;
    const img = archive.ega.getTile16mImageData(activeInfo.fgTile, palette);
    return img ? imageDataToCanvas(img).toDataURL() : null;
  }, [activeInfo, archive, palette]);

  const levelStr = archive.strings.levels[selectedMap];
  const songIdx = levelStr?.songIndex ?? -1;

  const handlePlayLevelMusic = () => {
    if (songIdx < 0 || songIdx >= archive.audio.musicTracks.length) return;
    const track = archive.audio.musicTracks[songIdx];
    const res = synthesizeImfMusic(track.commands, track.totalTicks);
    const songMeta = OFFICIAL_SONG_NAMES[songIdx];
    audioEngine.playTrack(
      {
        id: `imf-${track.index}`,
        title: songMeta?.title ?? `Track ${songIdx}`,
        subtitle: `${levelStr?.name ?? decodedMap.name} • IMF Track #${songIdx}`,
        kind: 'imf',
        chunkId: track.chunkId,
        duration: res.duration,
        sampleRate: res.sampleRate,
        samples: res.samples,
        telemetry: res.telemetry,
      },
      { loop: true },
    );
  };

  return (
    <div className="h-full flex overflow-hidden">
      {/* Left Map List */}
      <aside className="w-64 shrink-0 border-r border-white/10 bg-[#11141C] flex flex-col">
        <div className="px-3 py-2.5 border-b border-white/10 flex items-center justify-between">
          <span className="text-xs font-semibold uppercase tracking-wider text-slate-300">
            Levels (20)
          </span>
          <span className="text-[11px] font-mono text-slate-500">RLEW 0xABCD</span>
        </div>
        <div className="flex-1 overflow-y-auto p-2 space-y-1">
          {mapList.map((m) => {
            const active = m.index === selectedMap;
            return (
              <button
                key={m.index}
                type="button"
                onClick={() => onSelectMap(m.index)}
                className={`w-full text-left px-2.5 py-2 rounded-lg border transition ${
                  active
                    ? 'bg-[#55FFFF]/12 border-[#55FFFF]/45 text-white'
                    : 'bg-transparent border-transparent hover:bg-white/5 text-slate-300'
                }`}
              >
                <div className="flex items-center justify-between gap-2">
                  <span className="text-xs font-semibold truncate">
                    <span className="font-mono text-[#55FFFF] mr-1.5">
                      {String(m.index).padStart(2, '0')}
                    </span>
                    {m.title}
                  </span>
                  <span className="text-[10px] font-mono text-slate-500 shrink-0">
                    {m.width}×{m.height}
                  </span>
                </div>
                <div className="text-[10px] font-mono text-slate-500 truncate mt-0.5">
                  {m.internalName}
                  {m.songIndex >= 0 ? ` • ♪ Track ${m.songIndex}` : ''}
                </div>
              </button>
            );
          })}
        </div>
      </aside>

      {/* Center Map Viewport */}
      <div className="flex-1 flex flex-col min-w-0 bg-[#07090D]">
        {/* Toolbar */}
        <div className="flex flex-wrap items-center justify-between gap-2 px-3 py-2 border-b border-white/10 bg-[#11141C]">
          <div className="flex items-center gap-2 min-w-0">
            <h2 className="text-sm font-semibold text-white truncate">
              {levelStr?.name ?? decodedMap.name}
            </h2>
            <span className="text-[11px] font-mono text-slate-400">
              {decodedMap.width}×{decodedMap.height} tiles ({decodedMap.width * 16}×
              {decodedMap.height * 16} px)
            </span>
          </div>

          <div className="flex flex-wrap items-center gap-1.5">
            {(
              [
                ['BG', showBg, () => setShowBg((v) => !v), '#55FF55'],
                ['FG', showFg, () => setShowFg((v) => !v), '#55FFFF'],
                ['Infoplane', showInfo, () => setShowInfo((v) => !v), '#FFFF55'],
                ['Collision', showCollision, () => setShowCollision((v) => !v), '#FF55FF'],
                ['Grid', showGrid, () => setShowGrid((v) => !v), '#FFFFFF'],
              ] as const
            ).map(([label, active, toggle, color]) => (
              <button
                key={label}
                type="button"
                onClick={toggle}
                className={`px-2 py-1 rounded text-xs font-medium border transition flex items-center gap-1 ${
                  active
                    ? 'bg-white/12 border-white/30 text-white'
                    : 'bg-black/30 border-white/10 text-slate-400 hover:text-white'
                }`}
              >
                <span
                  className="w-2 h-2 rounded-full"
                  style={{ backgroundColor: active ? color : '#3b4252' }}
                />
                {label}
              </button>
            ))}

            <button
              type="button"
              onClick={() => setAnimateTiles((a) => !a)}
              className={`px-2 py-1 rounded text-xs font-medium border transition flex items-center gap-1 ${
                animateTiles
                  ? 'bg-emerald-500/15 border-emerald-400/40 text-emerald-300'
                  : 'bg-black/30 border-white/10 text-slate-400'
              }`}
            >
              {animateTiles ? <Pause className="w-3 h-3" /> : <Play className="w-3 h-3" />}
              Animate
            </button>

            {songIdx >= 0 && (
              <button
                type="button"
                onClick={handlePlayLevelMusic}
                className="px-2.5 py-1 rounded text-xs font-medium bg-[#FFFF55]/15 border border-[#FFFF55]/40 text-[#FFFF55] hover:bg-[#FFFF55]/25 flex items-center gap-1"
              >
                <Music className="w-3.5 h-3.5" />
                Level Music
              </button>
            )}

            {onEditMap && (
              <button
                type="button"
                onClick={() => onEditMap(selectedMap)}
                className="px-2.5 py-1 rounded text-xs font-medium bg-[#55FF55]/15 border border-[#55FF55]/45 text-[#55FF55] hover:bg-[#55FF55]/25 flex items-center gap-1"
              >
                <Paintbrush className="w-3.5 h-3.5" />
                Edit Level
              </button>
            )}

            <div className="flex items-center rounded bg-black/40 border border-white/10">
              <button
                type="button"
                onClick={() => setZoom((z) => Math.max(0.25, Number((z / 1.3).toFixed(2))))}
                className="p-1.5 text-slate-300 hover:text-white"
              >
                <ZoomOut className="w-3.5 h-3.5" />
              </button>
              <span className="px-1.5 text-[11px] font-mono text-slate-200">
                {Math.round(zoom * 100)}%
              </span>
              <button
                type="button"
                onClick={() => setZoom((z) => Math.min(6, Number((z * 1.3).toFixed(2))))}
                className="p-1.5 text-slate-300 hover:text-white"
              >
                <ZoomIn className="w-3.5 h-3.5" />
              </button>
            </div>

            <button
              type="button"
              onClick={fitMap}
              className="p-1.5 rounded bg-white/5 border border-white/10 text-slate-300 hover:text-white"
              title="Fit map to screen"
            >
              <Maximize2 className="w-3.5 h-3.5" />
            </button>

            <button
              type="button"
              onClick={() => {
                if (canvasRef.current) {
                  downloadCanvasPng(
                    canvasRef.current,
                    `keen4_map_${String(selectedMap).padStart(2, '0')}_${decodedMap.name.replace(/\s+/g, '_')}.png`,
                  );
                }
              }}
              className="px-2.5 py-1 rounded bg-[#55FFFF]/15 border border-[#55FFFF]/40 text-[#55FFFF] text-xs font-medium flex items-center gap-1 hover:bg-[#55FFFF]/25"
            >
              <Download className="w-3.5 h-3.5" />
              PNG
            </button>
          </div>
        </div>

        {/* Pan/Zoom Canvas */}
        <div
          ref={viewportRef}
          onWheel={handleWheel}
          onMouseDown={(e) => {
            if (e.button !== 0) return;
            setIsDragging(true);
            dragRef.current = { x: e.clientX, y: e.clientY, panX: pan.x, panY: pan.y, moved: false };
          }}
          onMouseMove={(e) => {
            if (isDragging) {
              const dx = e.clientX - dragRef.current.x;
              const dy = e.clientY - dragRef.current.y;
              if (Math.abs(dx) > 3 || Math.abs(dy) > 3) dragRef.current.moved = true;
              setPan({ x: dragRef.current.panX + dx, y: dragRef.current.panY + dy });
            } else {
              setHovered(pickTileAtClient(e.clientX, e.clientY));
            }
          }}
          onMouseUp={(e) => {
            if (isDragging && !dragRef.current.moved) {
              const picked = pickTileAtClient(e.clientX, e.clientY);
              if (picked) {
                setPinned((prev) =>
                  prev && prev.x === picked.x && prev.y === picked.y ? null : picked,
                );
              }
            }
            setIsDragging(false);
          }}
          onMouseLeave={() => setIsDragging(false)}
          className={`relative flex-1 overflow-hidden select-none ${
            isDragging ? 'cursor-grabbing' : 'cursor-crosshair'
          }`}
        >
          <div
            className="absolute top-0 left-0 origin-top-left shadow-2xl"
            style={{
              transform: `translate(${pan.x}px, ${pan.y}px) scale(${zoom})`,
            }}
          >
            <canvas ref={canvasRef} className="pixelated block" />
            {crtScanlines && <div className="absolute inset-0 crt-scanlines" />}
          </div>

          {/* Minimap */}
          <div className="absolute bottom-3 right-3 rounded-lg border border-white/20 bg-[#0B0D12]/90 backdrop-blur p-1.5 shadow-xl">
            <canvas
              ref={minimapRef}
              onClick={(e) => {
                e.stopPropagation();
                const mini = minimapRef.current;
                const vp = viewportRef.current;
                if (!mini || !vp) return;
                const rect = mini.getBoundingClientRect();
                const rx = (e.clientX - rect.left) / rect.width;
                const ry = (e.clientY - rect.top) / rect.height;
                const worldX = rx * decodedMap.width * 16;
                const worldY = ry * decodedMap.height * 16;
                setPan({
                  x: vp.clientWidth / 2 - worldX * zoom,
                  y: vp.clientHeight / 2 - worldY * zoom,
                });
              }}
              className="pixelated block cursor-pointer rounded-sm"
            />
          </div>
        </div>
      </div>

      {/* Right Tile & Infoplane Inspector */}
      <aside className="w-72 shrink-0 border-l border-white/10 bg-[#11141C] overflow-y-auto p-3 space-y-3">
        <div className="rounded-lg border border-white/10 bg-[#171B26] p-3">
          <div className="flex items-center justify-between mb-1">
            <span className="text-xs font-semibold text-white flex items-center gap-1.5">
              <Compass className="w-3.5 h-3.5 text-[#55FFFF]" />
              {pinned ? 'Pinned Cell' : 'Hover Cell'}
            </span>
            {pinned && (
              <button
                type="button"
                onClick={() => setPinned(null)}
                className="text-[10px] font-mono text-[#FF55FF] hover:underline"
              >
                Unpin
              </button>
            )}
          </div>
          {activeInfo ? (
            <div className="text-xs font-mono text-slate-300">
              Coord: ({activeInfo.x}, {activeInfo.y}) • Pixel ({activeInfo.x * 16},{' '}
              {activeInfo.y * 16})
            </div>
          ) : (
            <div className="text-xs text-slate-500">
              Hover or click any tile on the map to inspect its BG, FG, and Infoplane values.
            </div>
          )}
        </div>

        {activeInfo && (
          <>
            {/* BG & FG Previews */}
            <div className="grid grid-cols-2 gap-2">
              <div className="rounded-lg border border-white/10 bg-[#171B26] p-2.5 flex flex-col items-center gap-1.5">
                <span className="text-[10px] font-mono text-slate-400">BG Tile #{activeInfo.bgTile}</span>
                {activeBgPreview && (
                  <img
                    src={activeBgPreview}
                    alt=""
                    className="w-12 h-12 pixelated rounded border border-white/10"
                  />
                )}
                <span className="text-[10px] font-mono text-slate-500">
                  Anim Δ {archive.maps.tileInfo.bgAnim[activeInfo.bgTile]}
                </span>
              </div>

              <div className="rounded-lg border border-white/10 bg-[#171B26] p-2.5 flex flex-col items-center gap-1.5">
                <span className="text-[10px] font-mono text-slate-400">FG Tile #{activeInfo.fgTile}</span>
                {activeFgPreview ? (
                  <img
                    src={activeFgPreview}
                    alt=""
                    className="w-12 h-12 pixelated rounded border border-white/10 checker-dark"
                  />
                ) : (
                  <div className="w-12 h-12 rounded border border-white/10 checker-dark flex items-center justify-center text-[10px] font-mono text-slate-500">
                    None
                  </div>
                )}
                <span className="text-[10px] font-mono text-slate-500">
                  Anim Δ {archive.maps.tileInfo.fgAnim[activeInfo.fgTile] ?? 0}
                </span>
              </div>
            </div>

            {/* Tileinfo Flags */}
            {activeInfo.fgTile > 0 && (
              <div className="rounded-lg border border-white/10 bg-[#171B26] p-3 space-y-2">
                <div className="text-xs font-semibold text-white flex items-center gap-1.5">
                  <ShieldAlert className="w-3.5 h-3.5 text-[#55FF55]" />
                  FG Tileinfo Physics
                </div>
                <div className="grid grid-cols-2 gap-1.5 text-[11px] font-mono">
                  <div className="bg-black/30 rounded px-2 py-1">
                    North: {archive.maps.tileInfo.northWall[activeInfo.fgTile]}
                  </div>
                  <div className="bg-black/30 rounded px-2 py-1">
                    South: {archive.maps.tileInfo.southWall[activeInfo.fgTile]}
                  </div>
                  <div className="bg-black/30 rounded px-2 py-1">
                    West: {archive.maps.tileInfo.westWall[activeInfo.fgTile]}
                  </div>
                  <div className="bg-black/30 rounded px-2 py-1">
                    East: {archive.maps.tileInfo.eastWall[activeInfo.fgTile]}
                  </div>
                </div>
                {(() => {
                  const rawIntile = archive.maps.tileInfo.fgIntile[activeInfo.fgTile];
                  const prio = (rawIntile & 0x80) !== 0;
                  const special = rawIntile & 0x7f;
                  return (
                    <div className="text-[11px] space-y-1 pt-1 border-t border-white/5">
                      <div className="flex justify-between font-mono">
                        <span className="text-slate-400">Type ({special}):</span>
                        <span className="text-[#55FFFF]">
                          {SPECIAL_TILE_TYPES[special] ?? `Custom #${special}`}
                        </span>
                      </div>
                      <div className="flex justify-between font-mono">
                        <span className="text-slate-400">Foreground Prio:</span>
                        <span className={prio ? 'text-[#FF55FF]' : 'text-slate-400'}>
                          {prio ? 'Yes (In Front)' : 'No'}
                        </span>
                      </div>
                    </div>
                  );
                })()}
              </div>
            )}

            {/* Infoplane Value */}
            <div className="rounded-lg border border-white/10 bg-[#171B26] p-3 space-y-1.5">
              <div className="text-xs font-semibold text-white flex items-center gap-1.5">
                <Sparkles className="w-3.5 h-3.5 text-[#FFFF55]" />
                Plane 2 (Infoplane)
              </div>
              <div className="text-xs font-mono text-slate-200">
                Value: <span className="text-[#FFFF55]">{activeInfo.infoVal}</span> (0x
                {activeInfo.infoVal.toString(16).toUpperCase().padStart(4, '0')})
              </div>
              {activeInfo.infoVal > 0xff && (
                <div className="text-[11px] font-mono text-slate-400">
                  Coord Link: ({(activeInfo.infoVal >> 8) & 0xff}, {activeInfo.infoVal & 0xff})
                </div>
              )}
            </div>
          </>
        )}

        {/* Entry Message */}
        {levelStr?.entryText && (
          <div className="rounded-lg border border-white/10 bg-[#171B26] p-3 space-y-1.5">
            <div className="text-xs font-semibold text-white flex items-center gap-1.5">
              <Eye className="w-3.5 h-3.5 text-slate-400" />
              Level Entry Message
            </div>
            <p className="text-xs text-slate-300 whitespace-pre-line font-mono leading-relaxed">
              {levelStr.entryText}
            </p>
          </div>
        )}

        <div className="rounded-lg border border-white/10 bg-[#171B26] p-3 space-y-1.5 text-[11px] text-slate-400">
          <div className="font-semibold text-slate-200 flex items-center gap-1.5">
            <Layers className="w-3.5 h-3.5" />
            Controls
          </div>
          <div>• Scroll wheel: zoom around cursor</div>
          <div>• Drag: pan canvas</div>
          <div>• Click tile: pin / inspect coordinate links</div>
          <div>• Click minimap: jump viewport</div>
          <div className="flex items-center gap-1 pt-1 text-[10px] font-mono text-slate-500">
            <Grid className="w-3 h-3" /> Carmack + RLEW 3-Plane Map
          </div>
        </div>
      </aside>
    </div>
  );
};
