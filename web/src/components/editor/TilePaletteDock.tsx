import React, { useEffect, useMemo, useRef, useState } from 'react';
import { Eraser, Link2, Search, Sparkles } from 'lucide-react';
import type { Keen4Archive } from '../../formats/loader';
import type { EditableMap } from '../../formats/gamemapsCodec';
import type { PalettePreset } from '../../formats/palette';
import { EGA_CHUNK_LAYOUT } from '../../formats/egagraph';
import { INFOPLANE_CATALOG, INFOPLANE_BY_ID } from '../../formats/infoplaneCatalog';
import { createSingleTileStamp, type ActivePlane, type BrushStamp } from '../../editor/editorTypes';
import { imageDataToCanvas, imageDataToDataUrl } from '../assetHelpers';

interface TilePaletteDockProps {
  archive: Keen4Archive;
  palette: PalettePreset;
  activePlane: ActivePlane;
  currentMap: EditableMap;
  brush: BrushStamp;
  recentTiles: { bg: number[]; fg: number[]; info: number[] };
  onSelectBrush: (stamp: BrushStamp, label?: string) => void;
  onActivateLinkTool: () => void;
}

type TileFilter = 'all' | 'used' | 'animated' | 'solid' | 'special';

export const TilePaletteDock: React.FC<TilePaletteDockProps> = ({
  archive,
  palette,
  activePlane,
  currentMap,
  brush,
  recentTiles,
  onSelectBrush,
  onActivateLinkTool,
}) => {
  const [tileZoom, setTileZoom] = useState<1 | 1.5 | 2>(1);
  const [filter, setFilter] = useState<TileFilter>('all');
  const [infoSearch, setInfoSearch] = useState('');
  const [infoCategory, setInfoCategory] = useState<string>('All');
  const [customInfoInput, setCustomInfoInput] = useState('0');
  const [linkX, setLinkX] = useState(0);
  const [linkY, setLinkY] = useState(0);

  const canvasRef = useRef<HTMLCanvasElement>(null);
  const [dragSel, setDragSel] = useState<{ sx: number; sy: number; ex: number; ey: number } | null>(
    null,
  );

  const cols = 18;
  const totalTiles =
    activePlane === 0 ? EGA_CHUNK_LAYOUT.NUM_TILE16 : EGA_CHUNK_LAYOUT.NUM_TILE16M;
  const rows = Math.ceil(totalTiles / cols);

  // Sync custom info input when brush changes on plane 2
  useEffect(() => {
    if (activePlane === 2 && brush.info && brush.info.length > 0) {
      const val = brush.info[0];
      setCustomInfoInput(String(val));
      if (val > 0xff) {
        setLinkX((val >> 8) & 0xff);
        setLinkY(val & 0xff);
      }
    }
  }, [activePlane, brush]);

  const usedSet = useMemo(() => {
    if (activePlane === 2) return new Set<number>();
    return new Set<number>(currentMap.planes[activePlane]);
  }, [currentMap, activePlane]);

  const tileCanvases = useMemo(() => {
    const map = new Map<number, HTMLCanvasElement>();
    if (activePlane === 2) return map;
    for (let i = 0; i < totalTiles; i++) {
      const img =
        activePlane === 0
          ? archive.ega.getTile16ImageData(i, palette)
          : archive.ega.getTile16mImageData(i, palette);
      if (img) map.set(i, imageDataToCanvas(img));
    }
    return map;
  }, [archive, palette, activePlane, totalTiles]);

  const tileMatchesFilter = (id: number): boolean => {
    if (filter === 'all') return true;
    if (filter === 'used') return usedSet.has(id);
    const ti = archive.maps.tileInfo;
    if (activePlane === 0) {
      return filter === 'animated' ? ti.bgAnim[id] !== 0 : true;
    }
    if (filter === 'animated') return ti.fgAnim[id] !== 0;
    if (filter === 'solid') {
      return (
        ti.northWall[id] > 0 ||
        ti.southWall[id] > 0 ||
        ti.westWall[id] > 0 ||
        ti.eastWall[id] > 0
      );
    }
    if (filter === 'special') return (ti.fgIntile[id] & 0x7f) !== 0;
    return true;
  };

  useEffect(() => {
    if (activePlane === 2) return;
    const c = canvasRef.current;
    if (!c) return;
    c.width = cols * 16;
    c.height = rows * 16;
    const ctx = c.getContext('2d');
    if (!ctx) return;
    ctx.clearRect(0, 0, c.width, c.height);
    ctx.imageSmoothingEnabled = false;

    for (let i = 0; i < totalTiles; i++) {
      const col = i % cols;
      const row = Math.floor(i / cols);
      const px = col * 16;
      const py = row * 16;
      const tc = tileCanvases.get(i);
      if (tc) ctx.drawImage(tc, px, py);

      if (filter !== 'all' && !tileMatchesFilter(i)) {
        ctx.fillStyle = 'rgba(7, 9, 13, 0.8)';
        ctx.fillRect(px, py, 16, 16);
      }
    }

    // Highlight dragged selection or current stamp selection
    if (dragSel) {
      const minX = Math.min(dragSel.sx, dragSel.ex);
      const maxX = Math.max(dragSel.sx, dragSel.ex);
      const minY = Math.min(dragSel.sy, dragSel.ey);
      const maxY = Math.max(dragSel.sy, dragSel.ey);
      ctx.strokeStyle = '#FFFF55';
      ctx.lineWidth = 1.5;
      ctx.strokeRect(minX * 16 + 0.75, minY * 16 + 0.75, (maxX - minX + 1) * 16 - 1.5, (maxY - minY + 1) * 16 - 1.5);
    } else {
      const stampArr = activePlane === 0 ? brush.bg : brush.fg;
      if (stampArr && stampArr.length === 1) {
        const tid = stampArr[0];
        if (tid >= 0 && tid < totalTiles) {
          const cx = (tid % cols) * 16;
          const cy = Math.floor(tid / cols) * 16;
          ctx.strokeStyle = '#55FFFF';
          ctx.lineWidth = 1.5;
          ctx.strokeRect(cx + 0.75, cy + 0.75, 14.5, 14.5);
        }
      }
    }
  }, [activePlane, tileCanvases, totalTiles, rows, filter, usedSet, dragSel, brush]);

  const pickCellFromMouse = (e: React.MouseEvent<HTMLCanvasElement>): { gx: number; gy: number } | null => {
    const c = canvasRef.current;
    if (!c) return null;
    const rect = c.getBoundingClientRect();
    const gx = Math.max(0, Math.min(cols - 1, Math.floor(((e.clientX - rect.left) / rect.width) * cols)));
    const gy = Math.max(0, Math.min(rows - 1, Math.floor(((e.clientY - rect.top) / rect.height) * rows)));
    return { gx, gy };
  };

  const commitSheetSelection = (sx: number, sy: number, ex: number, ey: number) => {
    const minX = Math.min(sx, ex);
    const maxX = Math.max(sx, ex);
    const minY = Math.min(sy, ey);
    const maxY = Math.max(sy, ey);
    const w = maxX - minX + 1;
    const h = maxY - minY + 1;
    const arr = new Uint16Array(w * h);
    for (let y = 0; y < h; y++) {
      for (let x = 0; x < w; x++) {
        const tid = (minY + y) * cols + (minX + x);
        arr[y * w + x] = tid < totalTiles ? tid : 0;
      }
    }
    const stamp: BrushStamp =
      activePlane === 0 ? { width: w, height: h, bg: arr } : { width: w, height: h, fg: arr };
    onSelectBrush(stamp);
  };

  const filteredInfoEntries = useMemo(() => {
    const q = infoSearch.trim().toLowerCase();
    return INFOPLANE_CATALOG.filter((item) => {
      if (infoCategory !== 'All' && item.category !== infoCategory) return false;
      if (!q) return true;
      return (
        item.label.toLowerCase().includes(q) ||
        item.short.toLowerCase().includes(q) ||
        String(item.id).includes(q)
      );
    });
  }, [infoSearch, infoCategory]);

  const activeSingleTile =
    activePlane === 0 ? brush.bg?.[0] : activePlane === 1 ? brush.fg?.[0] : brush.info?.[0];

  const recentList =
    activePlane === 0 ? recentTiles.bg : activePlane === 1 ? recentTiles.fg : recentTiles.info;

  return (
    <aside className="w-[340px] shrink-0 border-l border-white/10 bg-[#11141C] flex flex-col overflow-hidden">
      {/* Header */}
      <div className="px-3 py-2.5 border-b border-white/10 flex items-center justify-between gap-2">
        <div>
          <div className="text-xs font-semibold text-white">
            {activePlane === 0
              ? 'Plane 0: Background Tiles'
              : activePlane === 1
                ? 'Plane 1: Foreground Tiles'
                : 'Plane 2: Infoplane Entities'}
          </div>
          <div className="text-[10px] font-mono text-slate-400">
            {activePlane === 2
              ? 'Sprites, switches, hazards & coord links'
              : 'Click tile or drag rectangle for multi-tile stamp'}
          </div>
        </div>
        <button
          type="button"
          onClick={() => onSelectBrush(createSingleTileStamp(activePlane, 0))}
          className="px-2 py-1 rounded bg-white/5 border border-white/10 text-[11px] font-mono text-slate-300 hover:text-white flex items-center gap-1"
          title="Select Empty / Tile 0"
        >
          <Eraser className="w-3 h-3" /> 0
        </button>
      </div>

      {/* Recent Tiles Strip */}
      {recentList.length > 0 && (
        <div className="px-3 py-2 border-b border-white/10 bg-black/20">
          <div className="text-[10px] font-mono uppercase tracking-wider text-slate-400 mb-1.5">
            Recent
          </div>
          <div className="flex flex-wrap gap-1.5">
            {recentList.slice(0, 10).map((val) => {
              const selected = brush.width === 1 && brush.height === 1 && activeSingleTile === val;
              if (activePlane === 2) {
                const meta = INFOPLANE_BY_ID.get(val);
                return (
                  <button
                    key={val}
                    type="button"
                    onClick={() => onSelectBrush(createSingleTileStamp(2, val))}
                    className={`px-2 py-1 rounded text-[10px] font-mono border ${
                      selected
                        ? 'bg-[#FFFF55]/20 border-[#FFFF55] text-[#FFFF55]'
                        : 'bg-black/40 border-white/10 text-slate-300 hover:border-white/30'
                    }`}
                  >
                    {meta ? meta.short : val}
                  </button>
                );
              }
              const img =
                activePlane === 0
                  ? archive.ega.getTile16ImageData(val, palette)
                  : archive.ega.getTile16mImageData(val, palette);
              return (
                <button
                  key={val}
                  type="button"
                  onClick={() => onSelectBrush(createSingleTileStamp(activePlane, val))}
                  className={`w-7 h-7 rounded border checker-dark flex items-center justify-center overflow-hidden ${
                    selected ? 'border-[#55FFFF] ring-1 ring-[#55FFFF]' : 'border-white/15'
                  }`}
                  title={`Tile #${val}`}
                >
                  {img ? (
                    <img src={imageDataToDataUrl(img)} alt="" className="w-full h-full pixelated" />
                  ) : (
                    <span className="text-[9px] font-mono text-slate-500">{val}</span>
                  )}
                </button>
              );
            })}
          </div>
        </div>
      )}

      {/* Body: Tilesheet vs Infoplane Catalog */}
      {activePlane !== 2 ? (
        <>
          <div className="px-3 py-2 border-b border-white/10 flex flex-wrap items-center justify-between gap-1.5 bg-[#151923]">
            <div className="flex items-center gap-1 flex-wrap">
              {(
                [
                  ['all', 'All'],
                  ['used', 'In Map'],
                  ['animated', 'Anim'],
                  ...(activePlane === 1
                    ? ([
                        ['solid', 'Solid'],
                        ['special', 'Special'],
                      ] as const)
                    : []),
                ] as const
              ).map(([id, label]) => (
                <button
                  key={id}
                  type="button"
                  onClick={() => setFilter(id as TileFilter)}
                  className={`px-2 py-0.5 rounded text-[11px] font-medium ${
                    filter === id
                      ? 'bg-[#55FFFF]/20 text-[#55FFFF] border border-[#55FFFF]/40'
                      : 'text-slate-400 hover:text-white'
                  }`}
                >
                  {label}
                </button>
              ))}
            </div>

            <div className="flex items-center gap-0.5 bg-black/40 p-0.5 rounded border border-white/10">
              {([1, 1.5, 2] as const).map((z) => (
                <button
                  key={z}
                  type="button"
                  onClick={() => setTileZoom(z)}
                  className={`px-1.5 py-0.5 rounded text-[10px] font-mono ${
                    tileZoom === z ? 'bg-white/15 text-white' : 'text-slate-400'
                  }`}
                >
                  {z}x
                </button>
              ))}
            </div>
          </div>

          <div className="flex-1 overflow-auto p-3 checker-dark">
            <canvas
              ref={canvasRef}
              onMouseDown={(e) => {
                const pt = pickCellFromMouse(e);
                if (pt) setDragSel({ sx: pt.gx, sy: pt.gy, ex: pt.gx, ey: pt.gy });
              }}
              onMouseMove={(e) => {
                if (!dragSel) return;
                const pt = pickCellFromMouse(e);
                if (pt) setDragSel((prev) => (prev ? { ...prev, ex: pt.gx, ey: pt.gy } : null));
              }}
              onMouseUp={(e) => {
                if (!dragSel) return;
                const pt = pickCellFromMouse(e) ?? { gx: dragSel.ex, gy: dragSel.ey };
                commitSheetSelection(dragSel.sx, dragSel.sy, pt.gx, pt.gy);
                setDragSel(null);
              }}
              onMouseLeave={() => {
                if (dragSel) {
                  commitSheetSelection(dragSel.sx, dragSel.sy, dragSel.ex, dragSel.ey);
                  setDragSel(null);
                }
              }}
              style={{
                width: cols * 16 * tileZoom,
                height: rows * 16 * tileZoom,
              }}
              className="pixelated block cursor-crosshair rounded border border-white/15"
            />
          </div>
        </>
      ) : (
        <div className="flex-1 flex flex-col overflow-hidden">
          {/* Search + Category + Custom/Link Value */}
          <div className="p-3 border-b border-white/10 space-y-2.5 bg-[#151923]">
            <div className="relative">
              <Search className="w-3.5 h-3.5 text-slate-500 absolute left-2.5 top-2" />
              <input
                type="text"
                value={infoSearch}
                onChange={(e) => setInfoSearch(e.target.value)}
                placeholder="Search Keen 4 entities or ID..."
                className="w-full pl-8 pr-2.5 py-1 rounded bg-black/40 border border-white/10 text-xs text-white placeholder:text-slate-500 focus:outline-none focus:border-[#FFFF55]/60"
              />
            </div>

            <div className="flex flex-wrap gap-1">
              {['All', 'Player & World', 'Creatures', 'Items & Keys', 'Platforms & Doors', 'Markers'].map(
                (cat) => (
                  <button
                    key={cat}
                    type="button"
                    onClick={() => setInfoCategory(cat)}
                    className={`px-2 py-0.5 rounded text-[10px] font-medium ${
                      infoCategory === cat
                        ? 'bg-[#FFFF55]/20 text-[#FFFF55] border border-[#FFFF55]/40'
                        : 'bg-black/30 text-slate-400 hover:text-white'
                    }`}
                  >
                    {cat === 'Platforms & Doors' ? 'Platforms' : cat}
                  </button>
                ),
              )}
            </div>

            {/* Raw Custom Value + Coordinate Link Builder */}
            <div className="rounded-lg bg-black/40 border border-white/10 p-2 space-y-2">
              <div className="flex items-center gap-1.5">
                <span className="text-[10px] font-mono text-slate-400">Raw ID:</span>
                <input
                  type="text"
                  value={customInfoInput}
                  onChange={(e) => setCustomInfoInput(e.target.value)}
                  className="flex-1 px-2 py-0.5 rounded bg-black/60 border border-white/10 text-xs font-mono text-[#FFFF55]"
                />
                <button
                  type="button"
                  onClick={() => {
                    const parsed = customInfoInput.trim().toLowerCase().startsWith('0x')
                      ? parseInt(customInfoInput, 16)
                      : parseInt(customInfoInput, 10);
                    if (!Number.isNaN(parsed) && parsed >= 0 && parsed <= 0xffff) {
                      onSelectBrush(createSingleTileStamp(2, parsed));
                    }
                  }}
                  className="px-2 py-0.5 rounded bg-white/10 text-[11px] font-mono text-white hover:bg-white/20"
                >
                  Set
                </button>
              </div>

              <div className="flex items-center gap-1.5 pt-1 border-t border-white/5">
                <span className="text-[10px] font-mono text-slate-400">Target:</span>
                <input
                  type="number"
                  min={0}
                  max={255}
                  value={linkX}
                  onChange={(e) => setLinkX(Math.max(0, Math.min(255, Number(e.target.value) || 0)))}
                  className="w-12 px-1.5 py-0.5 rounded bg-black/60 border border-white/10 text-[11px] font-mono text-white"
                  title="Target X tile"
                />
                <input
                  type="number"
                  min={0}
                  max={255}
                  value={linkY}
                  onChange={(e) => setLinkY(Math.max(0, Math.min(255, Number(e.target.value) || 0)))}
                  className="w-12 px-1.5 py-0.5 rounded bg-black/60 border border-white/10 text-[11px] font-mono text-white"
                  title="Target Y tile"
                />
                <button
                  type="button"
                  onClick={() => onSelectBrush(createSingleTileStamp(2, (linkX << 8) | linkY))}
                  className="px-2 py-0.5 rounded bg-[#FFFF55]/15 border border-[#FFFF55]/40 text-[#FFFF55] text-[10px] font-mono"
                >
                  0x{((linkX << 8) | linkY).toString(16).toUpperCase().padStart(4, '0')}
                </button>
                <button
                  type="button"
                  onClick={onActivateLinkTool}
                  title="Switch to visual Link Tool (K)"
                  className="p-1 rounded bg-[#55FFFF]/15 border border-[#55FFFF]/40 text-[#55FFFF] ml-auto"
                >
                  <Link2 className="w-3 h-3" />
                </button>
              </div>
            </div>
          </div>

          <div className="flex-1 overflow-y-auto p-2 space-y-1">
            {filteredInfoEntries.map((item) => {
              const selected = brush.info?.[0] === item.id && brush.width === 1;
              return (
                <button
                  key={item.id}
                  type="button"
                  onClick={() => onSelectBrush(createSingleTileStamp(2, item.id))}
                  className={`w-full text-left px-2.5 py-1.5 rounded-lg border transition flex items-center justify-between gap-2 ${
                    selected
                      ? 'bg-[#FFFF55]/12 border-[#FFFF55]/50 text-white'
                      : 'bg-[#171B26]/60 border-white/5 hover:border-white/20 text-slate-300'
                  }`}
                >
                  <div className="flex items-center gap-2 min-w-0">
                    <span
                      className="px-1.5 py-0.5 rounded text-[10px] font-mono font-bold text-[#0B0D12] shrink-0"
                      style={{ backgroundColor: item.color }}
                    >
                      {item.short}
                    </span>
                    <div className="min-w-0">
                      <div className="text-xs font-medium truncate">{item.label}</div>
                      {item.notes && (
                        <div className="text-[10px] text-slate-500 truncate">{item.notes}</div>
                      )}
                    </div>
                  </div>
                  <span className="text-[10px] font-mono text-slate-400 shrink-0">#{item.id}</span>
                </button>
              );
            })}
          </div>
        </div>
      )}

      {/* Active Stamp Summary */}
      <div className="px-3 py-2 border-t border-white/10 bg-[#0D1017] flex items-center justify-between text-[11px] font-mono text-slate-400">
        <span className="flex items-center gap-1.5">
          <Sparkles className="w-3 h-3 text-[#55FFFF]" />
          Stamp: {brush.width}×{brush.height}
        </span>
        <span className="text-slate-300">
          {brush.width === 1 && brush.height === 1
            ? `Value: ${activeSingleTile ?? 0}`
            : `${brush.width * brush.height} cells`}
        </span>
      </div>
    </aside>
  );
};
