import type { EditableMap } from '../formats/gamemapsCodec';
import type { ActivePlane, BrushStamp, CellDiff, SelectionRect, UndoEntry } from './editorTypes';

export interface GridPoint {
  x: number;
  y: number;
}

export function computeLinePoints(x0: number, y0: number, x1: number, y1: number): GridPoint[] {
  const pts: GridPoint[] = [];
  let cx = x0;
  let cy = y0;
  const dx = Math.abs(x1 - x0);
  const dy = -Math.abs(y1 - y0);
  const sx = x0 < x1 ? 1 : -1;
  const sy = y0 < y1 ? 1 : -1;
  let err = dx + dy;

  while (true) {
    pts.push({ x: cx, y: cy });
    if (cx === x1 && cy === y1) break;
    const e2 = 2 * err;
    if (e2 >= dy) {
      err += dy;
      cx += sx;
    }
    if (e2 <= dx) {
      err += dx;
      cy += sy;
    }
  }
  return pts;
}

export function computeRectPoints(
  x0: number,
  y0: number,
  x1: number,
  y1: number,
  filled: boolean,
): GridPoint[] {
  const minX = Math.min(x0, x1);
  const maxX = Math.max(x0, x1);
  const minY = Math.min(y0, y1);
  const maxY = Math.max(y0, y1);
  const pts: GridPoint[] = [];

  for (let y = minY; y <= maxY; y++) {
    for (let x = minX; x <= maxX; x++) {
      if (filled || x === minX || x === maxX || y === minY || y === maxY) {
        pts.push({ x, y });
      }
    }
  }
  return pts;
}

export function computeFloodFill(
  planeData: Uint16Array,
  width: number,
  height: number,
  startX: number,
  startY: number,
  maxCells = 65536,
): number[] {
  if (startX < 0 || startY < 0 || startX >= width || startY >= height) return [];
  const startIdx = startY * width + startX;
  const targetVal = planeData[startIdx];
  const visited = new Uint8Array(width * height);
  const result: number[] = [];
  const queue: number[] = [startIdx];
  visited[startIdx] = 1;

  let head = 0;
  while (head < queue.length && result.length < maxCells) {
    const idx = queue[head++];
    result.push(idx);
    const x = idx % width;
    const y = Math.floor(idx / width);

    const neighbors = [
      x > 0 ? idx - 1 : -1,
      x + 1 < width ? idx + 1 : -1,
      y > 0 ? idx - width : -1,
      y + 1 < height ? idx + width : -1,
    ];
    for (const nIdx of neighbors) {
      if (nIdx >= 0 && !visited[nIdx] && planeData[nIdx] === targetVal) {
        visited[nIdx] = 1;
        queue.push(nIdx);
      }
    }
  }
  return result;
}

export function copyRegionAsStamp(
  map: EditableMap,
  rect: SelectionRect,
  planes: ActivePlane[],
): BrushStamp {
  const x0 = Math.max(0, rect.x);
  const y0 = Math.max(0, rect.y);
  const x1 = Math.min(map.width, rect.x + rect.w);
  const y1 = Math.min(map.height, rect.y + rect.h);
  const w = Math.max(1, x1 - x0);
  const h = Math.max(1, y1 - y0);

  const stamp: BrushStamp = { width: w, height: h };
  const extract = (planeIdx: ActivePlane) => {
    const out = new Uint16Array(w * h);
    const src = map.planes[planeIdx];
    for (let sy = 0; sy < h; sy++) {
      for (let sx = 0; sx < w; sx++) {
        out[sy * w + sx] = src[(y0 + sy) * map.width + (x0 + sx)];
      }
    }
    return out;
  };

  if (planes.includes(0)) stamp.bg = extract(0);
  if (planes.includes(1)) stamp.fg = extract(1);
  if (planes.includes(2)) stamp.info = extract(2);
  return stamp;
}

export function resizeMapPlanes(
  map: EditableMap,
  newW: number,
  newH: number,
  anchorX: 0 | 0.5 | 1,
  anchorY: 0 | 0.5 | 1,
  defaultBgTile = 0,
): [Uint16Array, Uint16Array, Uint16Array] {
  const size = newW * newH;
  const p0 = new Uint16Array(size);
  if (defaultBgTile !== 0) p0.fill(defaultBgTile);
  const p1 = new Uint16Array(size);
  const p2 = new Uint16Array(size);

  const offsetX = Math.round((newW - map.width) * anchorX);
  const offsetY = Math.round((newH - map.height) * anchorY);

  for (let oldY = 0; oldY < map.height; oldY++) {
    const ny = oldY + offsetY;
    if (ny < 0 || ny >= newH) continue;
    for (let oldX = 0; oldX < map.width; oldX++) {
      const nx = oldX + offsetX;
      if (nx < 0 || nx >= newW) continue;
      const oldIdx = oldY * map.width + oldX;
      const newIdx = ny * newW + nx;
      p0[newIdx] = map.planes[0][oldIdx];
      p1[newIdx] = map.planes[1][oldIdx];
      p2[newIdx] = map.planes[2][oldIdx];
    }
  }
  return [p0, p1, p2];
}

export function stampToDiffs(
  map: EditableMap,
  stamp: BrushStamp,
  originX: number,
  originY: number,
  pendingStrokeMap?: Map<string, CellDiff>,
): CellDiff[] {
  const newDiffs: CellDiff[] = [];
  const tryPlane = (plane: ActivePlane, arr?: Uint16Array) => {
    if (!arr) return;
    const planeBuf = map.planes[plane];
    for (let sy = 0; sy < stamp.height; sy++) {
      const ty = originY + sy;
      if (ty < 0 || ty >= map.height) continue;
      for (let sx = 0; sx < stamp.width; sx++) {
        const tx = originX + sx;
        if (tx < 0 || tx >= map.width) continue;
        const idx = ty * map.width + tx;
        const nextVal = arr[sy * stamp.width + sx];
        const curVal = planeBuf[idx];
        if (curVal === nextVal) continue;

        const key = `${plane}:${idx}`;
        if (pendingStrokeMap) {
          const existing = pendingStrokeMap.get(key);
          if (existing) {
            existing.after = nextVal;
          } else {
            pendingStrokeMap.set(key, { plane, idx, before: curVal, after: nextVal });
          }
        }
        planeBuf[idx] = nextVal;
        newDiffs.push({ plane, idx, before: curVal, after: nextVal });
      }
    }
  };

  tryPlane(0, stamp.bg);
  tryPlane(1, stamp.fg);
  tryPlane(2, stamp.info);
  return newDiffs;
}

export function applyUndoEntryInPlace(
  map: EditableMap,
  entry: UndoEntry,
  direction: 'undo' | 'redo',
): EditableMap {
  if (entry.kind === 'cells') {
    const list = direction === 'undo' ? [...entry.diffs].reverse() : entry.diffs;
    for (const d of list) {
      map.planes[d.plane][d.idx] = direction === 'undo' ? d.before : d.after;
    }
    return { ...map, dirty: true };
  }

  const snap = direction === 'undo' ? entry.before : entry.after;
  return {
    ...map,
    width: snap.width,
    height: snap.height,
    name: snap.name,
    nameBytes: snap.nameBytes.slice(),
    planes: [snap.planes[0].slice(), snap.planes[1].slice(), snap.planes[2].slice()],
    dirty: true,
  };
}
