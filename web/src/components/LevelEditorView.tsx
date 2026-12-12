import React, { useCallback, useEffect, useMemo, useRef, useState } from 'react';
import {
  BoxSelect,
  CheckCircle2,
  Download,
  Eraser,
  FolderSync,
  Link2,
  Maximize,
  Maximize2,
  Minus,
  Monitor,
  Music,
  PaintBucket,
  Paintbrush,
  Pause,
  Pipette,
  Play,
  Redo2,
  SlidersHorizontal,
  Square,
  Undo2,
  ZoomIn,
  ZoomOut,
} from 'lucide-react';
import type { Keen4Archive } from '../formats/loader';
import {
  encodeMapNameBytes,
  type EditableMap,
  type EditableMapSet,
} from '../formats/gamemapsCodec';
import { formatInfoplaneLabel, INFOPLANE_BY_ID } from '../formats/infoplaneCatalog';
import { PALETTE_PRESETS, type PalettePresetId } from '../formats/palette';
import { OFFICIAL_SONG_NAMES } from '../formats/strings';
import { downloadCanvasPng } from '../formats/export';
import { synthesizeImfMusic } from '../audio/opl2Synth';
import { audioEngine } from '../audio/audioEngine';
import {
  createSingleTileStamp,
  type ActivePlane,
  type BrushStamp,
  type CellDiff,
  type EditorTool,
  type SelectionRect,
  type UndoEntry,
} from '../editor/editorTypes';
import {
  applyUndoEntryInPlace,
  computeFloodFill,
  computeLinePoints,
  computeRectPoints,
  copyRegionAsStamp,
  resizeMapPlanes,
  stampToDiffs,
} from '../editor/editorOps';
import { imageDataToCanvas } from './assetHelpers';
import { TilePaletteDock } from './editor/TilePaletteDock';
import { ImportExportModal } from './editor/ImportExportModal';
import { ResizeMapModal } from './editor/ResizeMapModal';

interface LevelEditorViewProps {
  archive: Keen4Archive;
  paletteId: PalettePresetId;
  crtScanlines: boolean;
  mapSet: EditableMapSet;
  selectedMap: number;
  onSelectMap: (idx: number) => void;
  onUpdateMapSet: (updater: (prev: EditableMapSet) => EditableMapSet) => void;
  onResetMapSet: () => void;
}

const TOOL_LIST: {
  id: EditorTool;
  label: string;
  keyHint: string;
  icon: React.ComponentType<{ className?: string }>;
}[] = [
  { id: 'brush', label: 'Brush / Stamp', keyHint: 'B', icon: Paintbrush },
  { id: 'eraser', label: 'Eraser', keyHint: 'E', icon: Eraser },
  { id: 'fill', label: 'Flood Fill', keyHint: 'G', icon: PaintBucket },
  { id: 'rect', label: 'Rectangle', keyHint: 'R', icon: Square },
  { id: 'line', label: 'Line', keyHint: 'L', icon: Minus },
  { id: 'eyedropper', label: 'Eyedropper', keyHint: 'I', icon: Pipette },
  { id: 'select', label: 'Select / Copy', keyHint: 'M', icon: BoxSelect },
  { id: 'link', label: 'Coord Linker', keyHint: 'K', icon: Link2 },
];

export const LevelEditorView: React.FC<LevelEditorViewProps> = ({
  archive,
  paletteId,
  crtScanlines,
  mapSet,
  selectedMap,
  onSelectMap,
  onUpdateMapSet,
  onResetMapSet,
}) => {
  const palette = PALETTE_PRESETS[paletteId];

  const viewportRef = useRef<HTMLDivElement>(null);
  const mapCanvasRef = useRef<HTMLCanvasElement>(null);
  const overlayCanvasRef = useRef<HTMLCanvasElement>(null);
  const minimapRef = useRef<HTMLCanvasElement>(null);

  const [tool, setTool] = useState<EditorTool>('brush');
  const [activePlane, setActivePlane] = useState<ActivePlane>(1);
  const [rectFilled, setRectFilled] = useState(true);
  const [brush, setBrush] = useState<BrushStamp>(() => createSingleTileStamp(1, 0));
  const [recentTiles, setRecentTiles] = useState<{ bg: number[]; fg: number[]; info: number[] }>({
    bg: [143, 144, 155, 169],
    fg: [127, 128, 129, 0],
    info: [1, 4, 11, 31, 61, 67, 68],
  });

  // Visibility / Assist flags
  const [showBg, setShowBg] = useState(true);
  const [showFg, setShowFg] = useState(true);
  const [showInfo, setShowInfo] = useState(true);
  const [showCollision, setShowCollision] = useState(false);
  const [showGrid, setShowGrid] = useState(true);
  const [animateTiles, setAnimateTiles] = useState(false);
  const [dimInactive, setDimInactive] = useState(false);
  const [showDosCam, setShowDosCam] = useState(false);

  // Camera & Interaction state
  const [zoom, setZoom] = useState(1.5);
  const [pan, setPan] = useState({ x: 32, y: 32 });
  const [spaceDown, setSpaceDown] = useState(false);
  const [isPanning, setIsPanning] = useState(false);
  const panStartRef = useRef({ x: 0, y: 0, panX: 0, panY: 0 });
  const [hoverCell, setHoverCell] = useState<{ x: number; y: number } | null>(null);

  // Drawing / Shape / Selection state
  const [paintVersion, setPaintVersion] = useState(0);
  const isDrawingRef = useRef(false);
  const lastCellRef = useRef<{ x: number; y: number } | null>(null);
  const shapeAnchorRef = useRef<{ x: number; y: number } | null>(null);
  const [shapePreviewEnd, setShapePreviewEnd] = useState<{ x: number; y: number } | null>(null);
  const pendingStrokeRef = useRef<Map<string, CellDiff>>(new Map());
  const [selection, setSelection] = useState<SelectionRect | null>(null);

  // Undo / Redo Stacks
  const [undoStack, setUndoStack] = useState<UndoEntry[]>([]);
  const [redoStack, setRedoStack] = useState<UndoEntry[]>([]);

  // Modals
  const [showImportExport, setShowImportExport] = useState(false);
  const [showResizeModal, setShowResizeModal] = useState(false);

  const currentMap: EditableMap = useMemo(
    () => mapSet.maps.find((m) => m.index === selectedMap) ?? mapSet.maps[0],
    [mapSet, selectedMap],
  );

  // Pre-build tile canvas cache for current palette
  const tileCache = useMemo(() => {
    const bg = new Map<number, HTMLCanvasElement>();
    const fg = new Map<number, HTMLCanvasElement>();
    return {
      getBg(id: number): HTMLCanvasElement | null {
        if (bg.has(id)) return bg.get(id)!;
        const img = archive.ega.getTile16ImageData(id, palette);
        if (!img) return null;
        const c = imageDataToCanvas(img);
        bg.set(id, c);
        return c;
      },
      getFg(id: number): HTMLCanvasElement | null {
        if (fg.has(id)) return fg.get(id)!;
        const img = archive.ega.getTile16mImageData(id, palette);
        if (!img) return null;
        const c = imageDataToCanvas(img);
        fg.set(id, c);
        return c;
      },
    };
  }, [archive, palette]);

  // Animation lookup state
  const animLookupRef = useRef<{ bg: Uint16Array; fg: Uint16Array }>({
    bg: new Uint16Array(1296),
    fg: new Uint16Array(2916),
  });
  const [animTick, setAnimTick] = useState(0);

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

    const timer = window.setInterval(() => {
      const { bgAnim, bgSpeed, fgAnim, fgSpeed } = archive.maps.tileInfo;
      let changed = false;
      for (let i = 0; i < 1296; i++) {
        const cur = bgState[i].tile;
        const d = bgAnim[cur];
        if (d === 0) continue;
        bgState[i].rem -= 4;
        if (bgState[i].rem <= 0) {
          const next = cur + d;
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
        const d = fgAnim[cur];
        if (d === 0) continue;
        fgState[i].rem -= 4;
        if (fgState[i].rem <= 0) {
          const next = cur + d;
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

  const fitMap = useCallback(() => {
    const vp = viewportRef.current;
    if (!vp) return;
    const pxW = currentMap.width * 16;
    const pxH = currentMap.height * 16;
    const s = Math.min((vp.clientWidth - 48) / pxW, (vp.clientHeight - 48) / pxH);
    const clamped = Math.max(0.25, Math.min(2.5, Math.round(s * 20) / 20));
    setZoom(clamped);
    setPan({
      x: Math.round((vp.clientWidth - pxW * clamped) / 2),
      y: Math.round((vp.clientHeight - pxH * clamped) / 2),
    });
  }, [currentMap.width, currentMap.height]);

  useEffect(() => {
    fitMap();
    setSelection(null);
  }, [selectedMap, fitMap]);

  const recordRecent = useCallback((plane: ActivePlane, value: number) => {
    setRecentTiles((prev) => {
      const key = plane === 0 ? 'bg' : plane === 1 ? 'fg' : 'info';
      const next = [value, ...prev[key].filter((v) => v !== value)].slice(0, 12);
      return { ...prev, [key]: next };
    });
  }, []);

  const pushUndoEntry = useCallback((entry: UndoEntry) => {
    setUndoStack((s) => [...s.slice(-99), entry]);
    setRedoStack([]);
  }, []);

  const handleUndo = useCallback(() => {
    setUndoStack((stack) => {
      if (stack.length === 0) return stack;
      const entry = stack[stack.length - 1];
      onUpdateMapSet((prev) => ({
        ...prev,
        maps: prev.maps.map((m) =>
          m.index === entry.mapIndex ? applyUndoEntryInPlace(m, entry, 'undo') : m,
        ),
      }));
      onSelectMap(entry.mapIndex);
      setRedoStack((r) => [...r, entry]);
      setPaintVersion((v) => v + 1);
      return stack.slice(0, -1);
    });
  }, [onUpdateMapSet, onSelectMap]);

  const handleRedo = useCallback(() => {
    setRedoStack((stack) => {
      if (stack.length === 0) return stack;
      const entry = stack[stack.length - 1];
      onUpdateMapSet((prev) => ({
        ...prev,
        maps: prev.maps.map((m) =>
          m.index === entry.mapIndex ? applyUndoEntryInPlace(m, entry, 'redo') : m,
        ),
      }));
      onSelectMap(entry.mapIndex);
      setUndoStack((u) => [...u, entry]);
      setPaintVersion((v) => v + 1);
      return stack.slice(0, -1);
    });
  }, [onUpdateMapSet, onSelectMap]);

  const handlePlaneChange = useCallback(
    (plane: ActivePlane) => {
      setActivePlane(plane);
      const fallback = recentTiles[plane === 0 ? 'bg' : plane === 1 ? 'fg' : 'info'][0] ?? 0;
      setBrush(createSingleTileStamp(plane, fallback));
    },
    [recentTiles],
  );

  // Keyboard shortcuts
  useEffect(() => {
    const onKeyDown = (e: KeyboardEvent) => {
      if (e.target instanceof HTMLInputElement || e.target instanceof HTMLTextAreaElement || e.target instanceof HTMLSelectElement) {
        return;
      }
      if (e.code === 'Space') {
        e.preventDefault();
        setSpaceDown(true);
        return;
      }
      if ((e.metaKey || e.ctrlKey) && e.key.toLowerCase() === 'z') {
        e.preventDefault();
        if (e.shiftKey) handleRedo();
        else handleUndo();
        return;
      }
      if ((e.metaKey || e.ctrlKey) && e.key.toLowerCase() === 'y') {
        e.preventDefault();
        handleRedo();
        return;
      }
      if ((e.metaKey || e.ctrlKey) && e.key.toLowerCase() === 'c' && selection) {
        e.preventDefault();
        const planes: ActivePlane[] = [];
        if (showBg) planes.push(0);
        if (showFg) planes.push(1);
        if (showInfo) planes.push(2);
        const copied = copyRegionAsStamp(
          currentMap,
          selection,
          planes.length > 0 ? planes : [activePlane],
        );
        setBrush(copied);
        setTool('brush');
        return;
      }
      if ((e.key === 'Delete' || e.key === 'Backspace') && selection) {
        e.preventDefault();
        const diffs: CellDiff[] = [];
        const pBuf = currentMap.planes[activePlane];
        for (let y = selection.y; y < selection.y + selection.h; y++) {
          for (let x = selection.x; x < selection.x + selection.w; x++) {
            const idx = y * currentMap.width + x;
            if (pBuf[idx] !== 0) {
              diffs.push({ plane: activePlane, idx, before: pBuf[idx], after: 0 });
              pBuf[idx] = 0;
            }
          }
        }
        if (diffs.length > 0) {
          pushUndoEntry({ kind: 'cells', mapIndex: currentMap.index, label: 'Clear Selection', diffs });
          onUpdateMapSet((prev) => ({
            ...prev,
            maps: prev.maps.map((m) => (m.index === currentMap.index ? { ...m, dirty: true } : m)),
          }));
          setPaintVersion((v) => v + 1);
        }
        return;
      }

      const lower = e.key.toLowerCase();
      if (lower === 'b') setTool('brush');
      else if (lower === 'e') setTool('eraser');
      else if (lower === 'g') setTool('fill');
      else if (lower === 'r') setTool('rect');
      else if (lower === 'l') setTool('line');
      else if (lower === 'i') setTool('eyedropper');
      else if (lower === 'm') setTool('select');
      else if (lower === 'k') {
        setActivePlane(2);
        setTool('link');
      } else if (lower === '1') handlePlaneChange(0);
      else if (lower === '2') handlePlaneChange(1);
      else if (lower === '3') handlePlaneChange(2);
      else if (lower === 'f') fitMap();
      else if (lower === 'escape') setSelection(null);
    };

    const onKeyUp = (e: KeyboardEvent) => {
      if (e.code === 'Space') setSpaceDown(false);
    };

    window.addEventListener('keydown', onKeyDown);
    window.addEventListener('keyup', onKeyUp);
    return () => {
      window.removeEventListener('keydown', onKeyDown);
      window.removeEventListener('keyup', onKeyUp);
    };
  }, [
    handleUndo,
    handleRedo,
    handlePlaneChange,
    fitMap,
    selection,
    currentMap,
    activePlane,
    showBg,
    showFg,
    showInfo,
    pushUndoEntry,
    onUpdateMapSet,
  ]);

  // Render Base Map Canvas
  useEffect(() => {
    const canvas = mapCanvasRef.current;
    if (!canvas) return;
    const { width, height, planes } = currentMap;
    const pxW = width * 16;
    const pxH = height * 16;
    if (canvas.width !== pxW || canvas.height !== pxH) {
      canvas.width = pxW;
      canvas.height = pxH;
    }
    const ctx = canvas.getContext('2d');
    if (!ctx) return;
    ctx.imageSmoothingEnabled = false;
    ctx.fillStyle = '#07090D';
    ctx.fillRect(0, 0, pxW, pxH);

    const [p0, p1, p2] = planes;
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
          ctx.globalAlpha = dimInactive && activePlane !== 0 ? 0.42 : 1;
          const bgId = animateTiles ? bgMap[p0[idx]] ?? p0[idx] : p0[idx];
          const tc = tileCache.getBg(bgId);
          if (tc) ctx.drawImage(tc, px, py);
        }

        if (showFg && p1[idx] > 0) {
          ctx.globalAlpha = dimInactive && activePlane !== 1 ? 0.42 : 1;
          const fgId = animateTiles ? fgMap[p1[idx]] ?? p1[idx] : p1[idx];
          const tc = tileCache.getFg(fgId);
          if (tc) ctx.drawImage(tc, px, py);
        }

        ctx.globalAlpha = 1;

        if (showCollision && p1[idx] > 0 && p1[idx] < 2916) {
          const fgId = p1[idx];
          const special = fgIntile[fgId] & 0x7f;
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
          ctx.fillStyle = '#55FF55';
          if (northWall[fgId] > 0) ctx.fillRect(px, py, 16, 2);
          if (southWall[fgId] > 0) ctx.fillRect(px, py + 14, 16, 2);
          if (westWall[fgId] > 0) ctx.fillRect(px, py, 2, 16);
          if (eastWall[fgId] > 0) ctx.fillRect(px + 14, py, 2, 16);
        }

        if (showInfo && p2[idx] !== 0) {
          const iv = p2[idx];
          const meta = INFOPLANE_BY_ID.get(iv);
          const color = meta?.color ?? (iv > 0xff ? '#FFFF55' : '#55FFFF');
          ctx.fillStyle = 'rgba(7, 9, 13, 0.68)';
          ctx.fillRect(px + 1, py + 1, 14, 14);
          ctx.strokeStyle = color;
          ctx.lineWidth = 1;
          ctx.strokeRect(px + 0.5, py + 0.5, 15, 15);
          ctx.fillStyle = color;
          ctx.font = 'bold 6.5px monospace';
          ctx.textAlign = 'center';
          ctx.textBaseline = 'middle';
          ctx.fillText(formatInfoplaneLabel(iv).slice(0, 4), px + 8, py + 8);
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
  }, [
    currentMap,
    tileCache,
    showBg,
    showFg,
    showInfo,
    showCollision,
    showGrid,
    animateTiles,
    animTick,
    dimInactive,
    activePlane,
    paintVersion,
    archive,
  ]);

  // Render Interactive Ghost / Selection / Link / Camera Overlay
  useEffect(() => {
    const ov = overlayCanvasRef.current;
    if (!ov) return;
    const pxW = currentMap.width * 16;
    const pxH = currentMap.height * 16;
    if (ov.width !== pxW || ov.height !== pxH) {
      ov.width = pxW;
      ov.height = pxH;
    }
    const ctx = ov.getContext('2d');
    if (!ctx) return;
    ctx.clearRect(0, 0, pxW, pxH);
    ctx.imageSmoothingEnabled = false;

    // Selection marching box
    if (selection) {
      ctx.fillStyle = 'rgba(85, 255, 255, 0.16)';
      ctx.fillRect(selection.x * 16, selection.y * 16, selection.w * 16, selection.h * 16);
      ctx.strokeStyle = '#55FFFF';
      ctx.lineWidth = 1.5;
      ctx.setLineDash([4, 3]);
      ctx.strokeRect(
        selection.x * 16 + 0.75,
        selection.y * 16 + 0.75,
        selection.w * 16 - 1.5,
        selection.h * 16 - 1.5,
      );
      ctx.setLineDash([]);
    }

    // Active Shape Preview (Rect / Line / Select drag / Link arrow)
    if (shapeAnchorRef.current && shapePreviewEnd) {
      const a = shapeAnchorRef.current;
      const b = shapePreviewEnd;
      if (tool === 'link') {
        ctx.strokeStyle = '#FFFF55';
        ctx.lineWidth = 2;
        ctx.beginPath();
        ctx.moveTo(a.x * 16 + 8, a.y * 16 + 8);
        ctx.lineTo(b.x * 16 + 8, b.y * 16 + 8);
        ctx.stroke();
        ctx.strokeRect(a.x * 16 + 1, a.y * 16 + 1, 14, 14);
        ctx.strokeRect(b.x * 16 + 1, b.y * 16 + 1, 14, 14);
      } else if (tool === 'rect' || tool === 'line') {
        const pts =
          tool === 'line'
            ? computeLinePoints(a.x, a.y, b.x, b.y)
            : computeRectPoints(a.x, a.y, b.x, b.y, rectFilled);
        ctx.fillStyle = 'rgba(85, 255, 255, 0.36)';
        for (const p of pts) {
          ctx.fillRect(p.x * 16, p.y * 16, 16, 16);
        }
      }
    }

    // Hover Brush Stamp Ghost + Infoplane Coord Link
    if (hoverCell) {
      if (tool === 'brush') {
        ctx.globalAlpha = 0.68;
        for (let sy = 0; sy < brush.height; sy++) {
          for (let sx = 0; sx < brush.width; sx++) {
            const tx = hoverCell.x + sx;
            const ty = hoverCell.y + sy;
            if (tx >= currentMap.width || ty >= currentMap.height) continue;
            const bi = sy * brush.width + sx;
            if (brush.bg) {
              const tc = tileCache.getBg(brush.bg[bi]);
              if (tc) ctx.drawImage(tc, tx * 16, ty * 16);
            }
            if (brush.fg && brush.fg[bi] > 0) {
              const tc = tileCache.getFg(brush.fg[bi]);
              if (tc) ctx.drawImage(tc, tx * 16, ty * 16);
            }
          }
        }
        ctx.globalAlpha = 1;
        ctx.strokeStyle = '#55FFFF';
        ctx.lineWidth = 1.5;
        ctx.strokeRect(
          hoverCell.x * 16 + 0.75,
          hoverCell.y * 16 + 0.75,
          brush.width * 16 - 1.5,
          brush.height * 16 - 1.5,
        );
      } else if (tool !== 'select') {
        ctx.strokeStyle = tool === 'eraser' ? '#FF5555' : '#FFFF55';
        ctx.lineWidth = 1.5;
        ctx.strokeRect(hoverCell.x * 16 + 0.75, hoverCell.y * 16 + 0.75, 14.5, 14.5);
      }

      // Draw coordinate link arrow if hovered cell has 0xXXYY pointer
      const hvIdx = hoverCell.y * currentMap.width + hoverCell.x;
      const iv = currentMap.planes[2][hvIdx];
      if (iv > 0xff) {
        const tx = (iv >> 8) & 0xff;
        const ty = iv & 0xff;
        if (tx < currentMap.width && ty < currentMap.height) {
          ctx.strokeStyle = '#FFFF55';
          ctx.lineWidth = 2;
          ctx.beginPath();
          ctx.moveTo(hoverCell.x * 16 + 8, hoverCell.y * 16 + 8);
          ctx.lineTo(tx * 16 + 8, ty * 16 + 8);
          ctx.stroke();
          ctx.strokeRect(tx * 16 + 1, ty * 16 + 1, 14, 14);
        }
      }

      if (showDosCam) {
        ctx.strokeStyle = 'rgba(255, 85, 255, 0.85)';
        ctx.lineWidth = 2;
        ctx.setLineDash([6, 4]);
        ctx.strokeRect(
          hoverCell.x * 16 - 160 + 8,
          hoverCell.y * 16 - 100 + 8,
          320,
          200,
        );
        ctx.setLineDash([]);
      }
    }
  }, [
    currentMap,
    hoverCell,
    tool,
    brush,
    selection,
    shapePreviewEnd,
    rectFilled,
    showDosCam,
    tileCache,
    paintVersion,
  ]);

  // Minimap Sync
  useEffect(() => {
    const mini = minimapRef.current;
    const main = mapCanvasRef.current;
    if (!mini || !main) return;
    const maxMiniW = 156;
    const scale = maxMiniW / main.width;
    mini.width = maxMiniW;
    mini.height = Math.max(36, Math.round(main.height * scale));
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
  }, [currentMap, pan, zoom, paintVersion, showBg, showFg, showInfo, animTick]);

  const cellFromMouse = (e: React.MouseEvent): { x: number; y: number } | null => {
    const vp = viewportRef.current;
    if (!vp) return null;
    const rect = vp.getBoundingClientRect();
    const wx = (e.clientX - rect.left - pan.x) / zoom;
    const wy = (e.clientY - rect.top - pan.y) / zoom;
    const x = Math.floor(wx / 16);
    const y = Math.floor(wy / 16);
    if (x < 0 || y < 0 || x >= currentMap.width || y >= currentMap.height) return null;
    return { x, y };
  };

  const applyBrushPoint = (pt: { x: number; y: number }, erase = false) => {
    const stamp = erase ? createSingleTileStamp(activePlane, 0) : brush;
    const diffs = stampToDiffs(currentMap, stamp, pt.x, pt.y, pendingStrokeRef.current);
    if (diffs.length > 0) {
      setPaintVersion((v) => v + 1);
    }
  };

  const commitStroke = (label: string) => {
    if (pendingStrokeRef.current.size === 0) return;
    const diffs = Array.from(pendingStrokeRef.current.values());
    pendingStrokeRef.current.clear();
    pushUndoEntry({ kind: 'cells', mapIndex: currentMap.index, label, diffs });
    onUpdateMapSet((prev) => ({
      ...prev,
      maps: prev.maps.map((m) => (m.index === currentMap.index ? { ...m, dirty: true } : m)),
    }));
  };

  const pickEyedropper = (pt: { x: number; y: number }) => {
    const idx = pt.y * currentMap.width + pt.x;
    const val = currentMap.planes[activePlane][idx];
    setBrush(createSingleTileStamp(activePlane, val));
    recordRecent(activePlane, val);
  };

  const handleCanvasMouseDown = (e: React.MouseEvent) => {
    // Middle click or Space+Left click -> Pan
    if (e.button === 1 || (e.button === 0 && spaceDown)) {
      e.preventDefault();
      setIsPanning(true);
      panStartRef.current = { x: e.clientX, y: e.clientY, panX: pan.x, panY: pan.y };
      return;
    }

    const pt = cellFromMouse(e);
    if (!pt) return;

    // Right click -> Instant Eyedropper
    if (e.button === 2) {
      e.preventDefault();
      pickEyedropper(pt);
      return;
    }

    if (e.button !== 0) return;

    if (tool === 'eyedropper') {
      pickEyedropper(pt);
      setTool('brush');
      return;
    }

    if (tool === 'fill') {
      const targetCells = computeFloodFill(
        currentMap.planes[activePlane],
        currentMap.width,
        currentMap.height,
        pt.x,
        pt.y,
      );
      const fillVal =
        (activePlane === 0
          ? brush.bg?.[0]
          : activePlane === 1
            ? brush.fg?.[0]
            : brush.info?.[0]) ?? 0;
      const pBuf = currentMap.planes[activePlane];
      const diffs: CellDiff[] = [];
      for (const idx of targetCells) {
        if (pBuf[idx] !== fillVal) {
          diffs.push({ plane: activePlane, idx, before: pBuf[idx], after: fillVal });
          pBuf[idx] = fillVal;
        }
      }
      if (diffs.length > 0) {
        pushUndoEntry({ kind: 'cells', mapIndex: currentMap.index, label: 'Flood Fill', diffs });
        onUpdateMapSet((prev) => ({
          ...prev,
          maps: prev.maps.map((m) => (m.index === currentMap.index ? { ...m, dirty: true } : m)),
        }));
        recordRecent(activePlane, fillVal);
        setPaintVersion((v) => v + 1);
      }
      return;
    }

    if (tool === 'rect' || tool === 'line' || tool === 'select' || tool === 'link') {
      isDrawingRef.current = true;
      shapeAnchorRef.current = pt;
      setShapePreviewEnd(pt);
      if (tool === 'select') {
        setSelection({ x: pt.x, y: pt.y, w: 1, h: 1 });
      }
      return;
    }

    // Brush / Eraser
    isDrawingRef.current = true;
    lastCellRef.current = pt;
    pendingStrokeRef.current.clear();
    applyBrushPoint(pt, tool === 'eraser');
    if (tool === 'brush' && brush.width === 1 && brush.height === 1) {
      const v = activePlane === 0 ? brush.bg?.[0] : activePlane === 1 ? brush.fg?.[0] : brush.info?.[0];
      if (v !== undefined) recordRecent(activePlane, v);
    }
  };

  const handleCanvasMouseMove = (e: React.MouseEvent) => {
    if (isPanning) {
      setPan({
        x: panStartRef.current.panX + (e.clientX - panStartRef.current.x),
        y: panStartRef.current.panY + (e.clientY - panStartRef.current.y),
      });
      return;
    }

    const pt = cellFromMouse(e);
    setHoverCell(pt);
    if (!isDrawingRef.current || !pt) return;

    if (tool === 'rect' || tool === 'line' || tool === 'link') {
      setShapePreviewEnd(pt);
      return;
    }
    if (tool === 'select' && shapeAnchorRef.current) {
      const a = shapeAnchorRef.current;
      setSelection({
        x: Math.min(a.x, pt.x),
        y: Math.min(a.y, pt.y),
        w: Math.abs(pt.x - a.x) + 1,
        h: Math.abs(pt.y - a.y) + 1,
      });
      return;
    }

    // Interpolate brush / eraser smoothly between mouse samples
    const prev = lastCellRef.current ?? pt;
    const linePts = computeLinePoints(prev.x, prev.y, pt.x, pt.y);
    for (const lp of linePts) {
      applyBrushPoint(lp, tool === 'eraser');
    }
    lastCellRef.current = pt;
  };

  const handleCanvasMouseUp = () => {
    if (isPanning) {
      setIsPanning(false);
      return;
    }
    if (!isDrawingRef.current) return;
    isDrawingRef.current = false;
    lastCellRef.current = null;

    if (shapeAnchorRef.current && shapePreviewEnd) {
      const a = shapeAnchorRef.current;
      const b = shapePreviewEnd;
      if (tool === 'rect' || tool === 'line') {
        const pts =
          tool === 'line'
            ? computeLinePoints(a.x, a.y, b.x, b.y)
            : computeRectPoints(a.x, a.y, b.x, b.y, rectFilled);
        const val =
          (activePlane === 0
            ? brush.bg?.[0]
            : activePlane === 1
              ? brush.fg?.[0]
              : brush.info?.[0]) ?? 0;
        const pBuf = currentMap.planes[activePlane];
        const diffs: CellDiff[] = [];
        for (const p of pts) {
          const idx = p.y * currentMap.width + p.x;
          if (pBuf[idx] !== val) {
            diffs.push({ plane: activePlane, idx, before: pBuf[idx], after: val });
            pBuf[idx] = val;
          }
        }
        if (diffs.length > 0) {
          pushUndoEntry({
            kind: 'cells',
            mapIndex: currentMap.index,
            label: tool === 'line' ? 'Draw Line' : 'Draw Rectangle',
            diffs,
          });
          onUpdateMapSet((prev) => ({
            ...prev,
            maps: prev.maps.map((m) => (m.index === currentMap.index ? { ...m, dirty: true } : m)),
          }));
          recordRecent(activePlane, val);
          setPaintVersion((v) => v + 1);
        }
      } else if (tool === 'link') {
        const srcIdx = a.y * currentMap.width + a.x;
        const encoded = ((b.x & 0xff) << 8) | (b.y & 0xff);
        const prevVal = currentMap.planes[2][srcIdx];
        if (prevVal !== encoded) {
          currentMap.planes[2][srcIdx] = encoded;
          pushUndoEntry({
            kind: 'cells',
            mapIndex: currentMap.index,
            label: 'Set Coordinate Link',
            diffs: [{ plane: 2, idx: srcIdx, before: prevVal, after: encoded }],
          });
          onUpdateMapSet((prev) => ({
            ...prev,
            maps: prev.maps.map((m) => (m.index === currentMap.index ? { ...m, dirty: true } : m)),
          }));
          setPaintVersion((v) => v + 1);
        }
      }
      shapeAnchorRef.current = null;
      setShapePreviewEnd(null);
      return;
    }

    shapeAnchorRef.current = null;
    setShapePreviewEnd(null);
    commitStroke(tool === 'eraser' ? 'Erase Tiles' : 'Paint Tiles');
  };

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
    setPan({ x: mx - worldX * nextZoom, y: my - worldY * nextZoom });
  };

  const dirtyCount = mapSet.maps.filter((m) => m.dirty).length;
  const levelStr = archive.strings.levels[currentMap.index];
  const songIdx = levelStr?.songIndex ?? -1;

  const hoverVals = useMemo(() => {
    if (!hoverCell) return null;
    const idx = hoverCell.y * currentMap.width + hoverCell.x;
    return {
      x: hoverCell.x,
      y: hoverCell.y,
      bg: currentMap.planes[0][idx],
      fg: currentMap.planes[1][idx],
      info: currentMap.planes[2][idx],
    };
  }, [hoverCell, currentMap, paintVersion]);

  const handlePlayMusic = () => {
    if (songIdx < 0 || songIdx >= archive.audio.musicTracks.length) return;
    const tr = archive.audio.musicTracks[songIdx];
    const res = synthesizeImfMusic(tr.commands, tr.totalTicks);
    audioEngine.playTrack(
      {
        id: `imf-${tr.index}`,
        title: OFFICIAL_SONG_NAMES[songIdx]?.title ?? `Track ${songIdx}`,
        subtitle: `${currentMap.name} • IMF Track #${songIdx}`,
        kind: 'imf',
        chunkId: tr.chunkId,
        duration: res.duration,
        sampleRate: res.sampleRate,
        samples: res.samples,
        telemetry: res.telemetry,
      },
      { loop: true },
    );
  };

  return (
    <div className="h-full flex flex-col overflow-hidden bg-[#07090D]">
      {/* Top Studio Bar */}
      <div className="px-3 py-2 border-b border-white/10 bg-[#11141C] flex flex-wrap items-center justify-between gap-2">
        <div className="flex items-center gap-2 flex-wrap">
          {/* Level Selector */}
          <select
            value={currentMap.index}
            onChange={(e) => onSelectMap(Number(e.target.value))}
            className="px-2.5 py-1 rounded-lg bg-black/50 border border-white/15 text-xs font-semibold text-white focus:outline-none focus:border-[#55FFFF]"
          >
            {mapSet.maps.map((m) => (
              <option key={m.index} value={m.index}>
                {String(m.index).padStart(2, '0')} — {archive.strings.levels[m.index]?.name ?? m.name}{' '}
                ({m.width}×{m.height}){m.dirty ? ' *' : ''}
              </option>
            ))}
          </select>

          <button
            type="button"
            onClick={() => setShowResizeModal(true)}
            className="px-2 py-1 rounded bg-white/5 border border-white/10 text-xs text-slate-300 hover:text-white flex items-center gap-1"
            title="Level Name & Resize"
          >
            <Maximize className="w-3.5 h-3.5 text-[#55FFFF]" />
            {currentMap.width}×{currentMap.height}
          </button>

          {/* Active Edit Plane Switcher */}
          <div className="flex items-center bg-black/50 p-0.5 rounded-lg border border-white/10">
            {(
              [
                [0, '1: BG', '#55FF55'],
                [1, '2: FG', '#55FFFF'],
                [2, '3: Info', '#FFFF55'],
              ] as const
            ).map(([p, label, col]) => (
              <button
                key={p}
                type="button"
                onClick={() => handlePlaneChange(p)}
                className={`px-2.5 py-1 rounded text-xs font-mono font-semibold transition flex items-center gap-1.5 ${
                  activePlane === p
                    ? 'bg-white/15 text-white border border-white/25'
                    : 'text-slate-400 hover:text-white'
                }`}
              >
                <span className="w-2 h-2 rounded-full" style={{ backgroundColor: col }} />
                {label}
              </button>
            ))}
          </div>

          {/* Undo / Redo */}
          <div className="flex items-center rounded bg-black/40 border border-white/10">
            <button
              type="button"
              disabled={undoStack.length === 0}
              onClick={handleUndo}
              title="Undo (Cmd/Ctrl+Z)"
              className="p-1.5 text-slate-300 hover:text-white disabled:opacity-30"
            >
              <Undo2 className="w-3.5 h-3.5" />
            </button>
            <button
              type="button"
              disabled={redoStack.length === 0}
              onClick={handleRedo}
              title="Redo (Cmd/Ctrl+Shift+Z)"
              className="p-1.5 text-slate-300 hover:text-white disabled:opacity-30"
            >
              <Redo2 className="w-3.5 h-3.5" />
            </button>
          </div>
        </div>

        {/* Layer Visibilities + Import/Export */}
        <div className="flex items-center gap-1.5 flex-wrap">
          {(
            [
              ['BG', showBg, () => setShowBg((v) => !v), '#55FF55'],
              ['FG', showFg, () => setShowFg((v) => !v), '#55FFFF'],
              ['Info', showInfo, () => setShowInfo((v) => !v), '#FFFF55'],
              ['Phys', showCollision, () => setShowCollision((v) => !v), '#FF55FF'],
              ['Grid', showGrid, () => setShowGrid((v) => !v), '#FFFFFF'],
            ] as const
          ).map(([lbl, active, toggle, col]) => (
            <button
              key={lbl}
              type="button"
              onClick={toggle}
              className={`px-2 py-1 rounded text-[11px] font-medium border flex items-center gap-1 ${
                active
                  ? 'bg-white/10 border-white/25 text-white'
                  : 'bg-black/30 border-white/10 text-slate-500'
              }`}
            >
              <span
                className="w-1.5 h-1.5 rounded-full"
                style={{ backgroundColor: active ? col : '#475569' }}
              />
              {lbl}
            </button>
          ))}

          <button
            type="button"
            onClick={() => setDimInactive((d) => !d)}
            title="Dim inactive planes while editing"
            className={`px-2 py-1 rounded text-[11px] font-medium border flex items-center gap-1 ${
              dimInactive
                ? 'bg-[#FF55FF]/15 border-[#FF55FF]/40 text-[#FF55FF]'
                : 'bg-black/30 border-white/10 text-slate-400'
            }`}
          >
            <SlidersHorizontal className="w-3 h-3" /> Dim
          </button>

          <button
            type="button"
            onClick={() => setShowDosCam((c) => !c)}
            title="Show 320x200 DOS camera bounds around cursor"
            className={`px-2 py-1 rounded text-[11px] font-medium border flex items-center gap-1 ${
              showDosCam
                ? 'bg-[#FF55FF]/15 border-[#FF55FF]/40 text-[#FF55FF]'
                : 'bg-black/30 border-white/10 text-slate-400'
            }`}
          >
            <Monitor className="w-3 h-3" /> 320×200
          </button>

          <button
            type="button"
            onClick={() => setAnimateTiles((a) => !a)}
            className={`px-2 py-1 rounded text-[11px] font-medium border flex items-center gap-1 ${
              animateTiles
                ? 'bg-emerald-500/15 border-emerald-400/40 text-emerald-300'
                : 'bg-black/30 border-white/10 text-slate-400'
            }`}
          >
            {animateTiles ? <Pause className="w-3 h-3" /> : <Play className="w-3 h-3" />}
            Anim
          </button>

          {songIdx >= 0 && (
            <button
              type="button"
              onClick={handlePlayMusic}
              className="p-1.5 rounded bg-[#FFFF55]/15 border border-[#FFFF55]/40 text-[#FFFF55] hover:bg-[#FFFF55]/25"
              title="Play Level Music"
            >
              <Music className="w-3.5 h-3.5" />
            </button>
          )}

          <button
            type="button"
            onClick={() => {
              if (mapCanvasRef.current) {
                downloadCanvasPng(
                  mapCanvasRef.current,
                  `keen4_edited_map_${String(currentMap.index).padStart(2, '0')}.png`,
                );
              }
            }}
            className="p-1.5 rounded bg-white/5 border border-white/10 text-slate-300 hover:text-white"
            title="Export Map Image PNG"
          >
            <Download className="w-3.5 h-3.5" />
          </button>

          <button
            type="button"
            onClick={() => setShowImportExport(true)}
            className={`px-3 py-1 rounded-lg text-xs font-semibold flex items-center gap-1.5 border transition ${
              dirtyCount === 0
                ? 'bg-emerald-500/15 border-emerald-500/45 text-emerald-300 hover:bg-emerald-500/25'
                : 'bg-[#55FFFF] border-[#55FFFF] text-[#0B0D12] hover:brightness-110'
            }`}
          >
            {dirtyCount === 0 ? (
              <CheckCircle2 className="w-3.5 h-3.5" />
            ) : (
              <FolderSync className="w-3.5 h-3.5" />
            )}
            Import / Export {dirtyCount > 0 ? `(${dirtyCount})` : ''}
          </button>
        </div>
      </div>

      {/* Main Studio Workspace */}
      <div className="flex-1 flex min-h-0 overflow-hidden">
        {/* Left Vertical Tool Rail */}
        <div className="w-12 shrink-0 border-r border-white/10 bg-[#11141C] py-2 flex flex-col items-center gap-1.5">
          {TOOL_LIST.map((t) => {
            const Icon = t.icon;
            const active = tool === t.id;
            return (
              <button
                key={t.id}
                type="button"
                onClick={() => {
                  if (t.id === 'link') setActivePlane(2);
                  setTool(t.id);
                }}
                title={`${t.label} (${t.keyHint})`}
                className={`w-9 h-9 rounded-lg flex items-center justify-center border transition relative ${
                  active
                    ? 'bg-[#55FFFF]/20 border-[#55FFFF] text-[#55FFFF]'
                    : 'bg-transparent border-transparent text-slate-400 hover:bg-white/5 hover:text-white'
                }`}
              >
                <Icon className="w-4 h-4" />
                <span className="absolute bottom-0.5 right-1 text-[8px] font-mono opacity-60">
                  {t.keyHint}
                </span>
              </button>
            );
          })}

          {tool === 'rect' && (
            <button
              type="button"
              onClick={() => setRectFilled((f) => !f)}
              title="Toggle Filled vs Outline Rectangle"
              className="mt-2 px-1 py-1 rounded border border-white/15 text-[9px] font-mono text-slate-300 bg-black/40"
            >
              {rectFilled ? 'FILL' : 'LINE'}
            </button>
          )}

          <div className="mt-auto flex flex-col items-center gap-1 pt-2 border-t border-white/10 w-full">
            <button
              type="button"
              onClick={() => setZoom((z) => Math.min(6, Number((z * 1.25).toFixed(2))))}
              className="p-1.5 text-slate-400 hover:text-white"
              title="Zoom In"
            >
              <ZoomIn className="w-4 h-4" />
            </button>
            <button
              type="button"
              onClick={() => setZoom((z) => Math.max(0.25, Number((z / 1.25).toFixed(2))))}
              className="p-1.5 text-slate-400 hover:text-white"
              title="Zoom Out"
            >
              <ZoomOut className="w-4 h-4" />
            </button>
            <button
              type="button"
              onClick={fitMap}
              className="p-1.5 text-slate-400 hover:text-white"
              title="Fit Map (F)"
            >
              <Maximize2 className="w-4 h-4" />
            </button>
          </div>
        </div>

        {/* Center Interactive Map Canvas */}
        <div
          ref={viewportRef}
          onWheel={handleWheel}
          onContextMenu={(e) => e.preventDefault()}
          onMouseDown={handleCanvasMouseDown}
          onMouseMove={handleCanvasMouseMove}
          onMouseUp={handleCanvasMouseUp}
          onMouseLeave={() => {
            setHoverCell(null);
            if (isPanning) setIsPanning(false);
          }}
          className={`relative flex-1 overflow-hidden select-none ${
            isPanning || spaceDown ? 'cursor-grabbing' : 'cursor-crosshair'
          }`}
        >
          <div
            className="absolute top-0 left-0 origin-top-left shadow-2xl"
            style={{
              transform: `translate(${pan.x}px, ${pan.y}px) scale(${zoom})`,
            }}
          >
            <canvas ref={mapCanvasRef} className="pixelated block" />
            <canvas
              ref={overlayCanvasRef}
              className="absolute inset-0 pixelated pointer-events-none block"
            />
            {crtScanlines && <div className="absolute inset-0 crt-scanlines" />}
          </div>

          {/* Bottom-left Coordinate & Stamp HUD */}
          <div className="absolute bottom-3 left-3 rounded-lg border border-white/15 bg-[#0B0D12]/90 backdrop-blur px-3 py-1.5 text-[11px] font-mono text-slate-300 flex items-center gap-3 shadow-xl pointer-events-none">
            <span>
              {hoverVals ? `(${hoverVals.x}, ${hoverVals.y})` : '(-, -)'}
            </span>
            {hoverVals && (
              <>
                <span className="text-[#55FF55]">BG:{hoverVals.bg}</span>
                <span className="text-[#55FFFF]">FG:{hoverVals.fg}</span>
                <span className="text-[#FFFF55]">
                  INF:{hoverVals.info}
                  {hoverVals.info > 0xff
                    ? ` (${(hoverVals.info >> 8) & 0xff},${hoverVals.info & 0xff})`
                    : ''}
                </span>
              </>
            )}
            <span className="text-slate-400">{Math.round(zoom * 100)}%</span>
            <span className="hidden md:inline text-slate-500">
              Right-click: Pick • Space+Drag: Pan
            </span>
          </div>

          {/* Bottom-right Interactive Minimap */}
          <div className="absolute bottom-3 right-3 rounded-lg border border-white/20 bg-[#0B0D12]/90 backdrop-blur p-1.5 shadow-xl">
            <canvas
              ref={minimapRef}
              onMouseDown={(e) => e.stopPropagation()}
              onClick={(e) => {
                e.stopPropagation();
                const mini = minimapRef.current;
                const vp = viewportRef.current;
                if (!mini || !vp) return;
                const rect = mini.getBoundingClientRect();
                const rx = (e.clientX - rect.left) / rect.width;
                const ry = (e.clientY - rect.top) / rect.height;
                const wx = rx * currentMap.width * 16;
                const wy = ry * currentMap.height * 16;
                setPan({
                  x: vp.clientWidth / 2 - wx * zoom,
                  y: vp.clientHeight / 2 - wy * zoom,
                });
              }}
              className="pixelated block cursor-pointer rounded-sm"
            />
          </div>
        </div>

        {/* Right Tile & Infoplane Palette Dock */}
        <TilePaletteDock
          archive={archive}
          palette={palette}
          activePlane={activePlane}
          currentMap={currentMap}
          brush={brush}
          recentTiles={recentTiles}
          onSelectBrush={(stamp) => {
            setBrush(stamp);
            if (tool === 'eraser' || tool === 'eyedropper' || tool === 'select' || tool === 'link') {
              setTool('brush');
            }
          }}
          onActivateLinkTool={() => {
            setActivePlane(2);
            setTool('link');
          }}
        />
      </div>

      {/* Modals */}
      <ImportExportModal
        open={showImportExport}
        onClose={() => setShowImportExport(false)}
        mapSet={mapSet}
        selectedMapIndex={currentMap.index}
        onReplaceMapSet={(nextSet) => {
          onUpdateMapSet(() => nextSet);
          setUndoStack([]);
          setRedoStack([]);
          onSelectMap(nextSet.maps[0].index);
          setPaintVersion((v) => v + 1);
        }}
        onReplaceSingleMap={(mapIdx, nextMap) => {
          onUpdateMapSet((prev) => ({
            ...prev,
            maps: prev.maps.map((m) => (m.index === mapIdx ? nextMap : m)),
          }));
          setPaintVersion((v) => v + 1);
        }}
        onResetToOriginal={() => {
          onResetMapSet();
          setUndoStack([]);
          setRedoStack([]);
          setPaintVersion((v) => v + 1);
        }}
      />

      <ResizeMapModal
        open={showResizeModal}
        map={currentMap}
        onClose={() => setShowResizeModal(false)}
        onApply={({ name, width, height, anchorX, anchorY, defaultBgTile }) => {
          const nextPlanes = resizeMapPlanes(
            currentMap,
            width,
            height,
            anchorX,
            anchorY,
            defaultBgTile,
          );
          const nextNameBytes =
            name === currentMap.name ? currentMap.nameBytes.slice() : encodeMapNameBytes(name);
          const entry: UndoEntry = {
            kind: 'resize',
            mapIndex: currentMap.index,
            label: 'Resize / Rename Level',
            before: {
              width: currentMap.width,
              height: currentMap.height,
              name: currentMap.name,
              nameBytes: currentMap.nameBytes.slice(),
              planes: [
                currentMap.planes[0].slice(),
                currentMap.planes[1].slice(),
                currentMap.planes[2].slice(),
              ],
            },
            after: {
              width,
              height,
              name,
              nameBytes: nextNameBytes,
              planes: nextPlanes,
            },
          };
          pushUndoEntry(entry);
          onUpdateMapSet((prev) => ({
            ...prev,
            maps: prev.maps.map((m) =>
              m.index === currentMap.index
                ? {
                    ...m,
                    width,
                    height,
                    name,
                    nameBytes: nextNameBytes.slice(),
                    planes: [nextPlanes[0].slice(), nextPlanes[1].slice(), nextPlanes[2].slice()],
                    dirty: true,
                  }
                : m,
            ),
          }));
          setPaintVersion((v) => v + 1);
        }}
      />
    </div>
  );
};
