import type { Keen4Archive } from './loader';
import type { GameMaps } from './gamemaps';
import type { PalettePreset } from './palette';
import { EGA_CHUNK_LAYOUT } from './egagraph';
import { imageDataToCanvas } from '../components/assetHelpers';

export interface TileAnimFrameRef {
  tile: number;
  delayTicks: number;
}

export interface TileAnimCycle {
  id: string;
  layer: 'bg' | 'fg';
  startTile: number;
  frames: TileAnimFrameRef[];
}

export interface TileBlockRect {
  col: number;
  row: number;
  w: number;
  h: number;
}

export interface BlockAnimFrame {
  frameIndex: number;
  tiles: number[]; // row-major w * h
  delayTicks: number;
  durationMs: number;
}

export interface SpritesheetFrameMeta {
  frameIndex: number;
  x: number;
  y: number;
  w: number;
  h: number;
  tiles: number[];
  delayTicks: number;
  durationMs: number;
}

export interface BlockSpritesheetResult {
  canvas: HTMLCanvasElement;
  metadata: {
    format: 'keen4-tile-block-anim-v1';
    layer: 'bg' | 'fg';
    blockCols: number;
    blockRows: number;
    frameWidth: number;
    frameHeight: number;
    scale: number;
    padding: number;
    layout: 'horizontal' | 'vertical';
    frameRateHz: 70;
    frames: SpritesheetFrameMeta[];
  };
}

export interface AllCyclesSpritesheetResult {
  canvas: HTMLCanvasElement;
  maxCols: number;
  metadata: {
    format: 'keen4-tileset-anims-v1';
    tileSize: number;
    scale: number;
    padding: number;
    frameRateHz: 70;
    shortRowMode: 'empty' | 'repeat';
    animations: {
      id: string;
      layer: 'bg' | 'fg';
      startTile: number;
      rowIndex: number;
      frameCount: number;
      frames: {
        frameIndex: number;
        tileId: number;
        x: number;
        y: number;
        w: number;
        h: number;
        delayTicks: number;
        durationMs: number;
      }[];
    }[];
  };
}

function gcd(a: number, b: number): number {
  let x = Math.abs(a);
  let y = Math.abs(b);
  while (y !== 0) {
    const t = y;
    y = x % y;
    x = t;
  }
  return x || 1;
}

function lcm(a: number, b: number): number {
  return Math.round((a * b) / gcd(a, b));
}

export function ticksToMs(ticks: number): number {
  return Math.round(((ticks || 10) / 70) * 1000);
}

/**
 * Extracts every unique canonical animation cycle (rotated so the minimum tile ID is first)
 * from either the BG Tile16 or FG Tile16M tileinfo arrays.
 */
export function extractUniqueTileAnimCycles(
  maps: GameMaps,
  layer: 'bg' | 'fg',
): TileAnimCycle[] {
  const isFg = layer === 'fg';
  const count = isFg ? EGA_CHUNK_LAYOUT.NUM_TILE16M : EGA_CHUNK_LAYOUT.NUM_TILE16;
  const seen = new Set<number>();
  const cycles: TileAnimCycle[] = [];

  for (let i = 0; i < count; i++) {
    if (seen.has(i)) continue;
    const chain = maps.getAnimChain(isFg, i);
    if (chain.length <= 1) continue;

    // Canonicalize starting at minimum tile index in the cycle
    let minPos = 0;
    for (let k = 1; k < chain.length; k++) {
      if (chain[k].tile < chain[minPos].tile) minPos = k;
    }
    const canonical = [...chain.slice(minPos), ...chain.slice(0, minPos)];
    const startTile = canonical[0].tile;
    if (seen.has(startTile)) continue;

    for (const step of canonical) {
      seen.add(step.tile);
    }

    cycles.push({
      id: `${layer}_${startTile}`,
      layer,
      startTile,
      frames: canonical,
    });
  }

  return cycles;
}

/**
 * Computes composite animation frames for an arbitrary WxH block on the 18-column tilesheet.
 */
export function computeBlockAnimFrames(
  maps: GameMaps,
  layer: 'bg' | 'fg',
  rect: TileBlockRect,
  cols = 18,
): BlockAnimFrame[] {
  const isFg = layer === 'fg';
  const maxTiles = isFg ? EGA_CHUNK_LAYOUT.NUM_TILE16M : EGA_CHUNK_LAYOUT.NUM_TILE16;

  const cellChains: TileAnimFrameRef[][] = [];
  let frameCount = 1;

  for (let ry = 0; ry < rect.h; ry++) {
    for (let rx = 0; rx < rect.w; rx++) {
      const tileId = (rect.row + ry) * cols + (rect.col + rx);
      if (tileId < 0 || tileId >= maxTiles) {
        cellChains.push([{ tile: 0, delayTicks: 10 }]);
        continue;
      }
      const chain = maps.getAnimChain(isFg, tileId);
      const normalized = chain.length > 0 ? chain : [{ tile: tileId, delayTicks: 10 }];
      cellChains.push(normalized);
      if (normalized.length > 1) {
        frameCount = Math.min(24, lcm(frameCount, normalized.length));
      }
    }
  }

  const frames: BlockAnimFrame[] = [];
  for (let f = 0; f < frameCount; f++) {
    const tiles: number[] = [];
    let delayTicks = 0;
    for (const chain of cellChains) {
      const step = chain[f % chain.length];
      tiles.push(step.tile);
      if (chain.length > 1 && delayTicks === 0) {
        delayTicks = step.delayTicks;
      }
    }
    if (delayTicks === 0) delayTicks = 10;
    frames.push({
      frameIndex: f,
      tiles,
      delayTicks,
      durationMs: ticksToMs(delayTicks),
    });
  }

  return frames;
}

function getTileCanvasMap(
  archive: Keen4Archive,
  palette: PalettePreset,
  layer: 'bg' | 'fg',
  tileIds: Iterable<number>,
): Map<number, HTMLCanvasElement> {
  const cache = new Map<number, HTMLCanvasElement>();
  for (const tid of tileIds) {
    if (cache.has(tid)) continue;
    const img =
      layer === 'bg'
        ? archive.ega.getTile16ImageData(tid, palette)
        : archive.ega.getTile16mImageData(tid, palette);
    if (img) cache.set(tid, imageDataToCanvas(img));
  }
  return cache;
}

export function renderBlockAnimSpritesheet(
  archive: Keen4Archive,
  palette: PalettePreset,
  layer: 'bg' | 'fg',
  rect: TileBlockRect,
  opts: { layout: 'horizontal' | 'vertical'; scale: number; padding: number },
): BlockSpritesheetResult {
  const frames = computeBlockAnimFrames(archive.maps, layer, rect);
  const allTileIds = frames.flatMap((f) => f.tiles);
  const tileCanvases = getTileCanvasMap(archive, palette, layer, allTileIds);

  const cellTilePx = 16 * opts.scale;
  const frameW = rect.w * cellTilePx;
  const frameH = rect.h * cellTilePx;
  const n = frames.length;

  const canvasW =
    opts.layout === 'horizontal'
      ? Math.max(1, n * frameW + Math.max(0, n - 1) * opts.padding)
      : frameW;
  const canvasH =
    opts.layout === 'vertical'
      ? Math.max(1, n * frameH + Math.max(0, n - 1) * opts.padding)
      : frameH;

  const canvas = document.createElement('canvas');
  canvas.width = canvasW;
  canvas.height = canvasH;
  const ctx = canvas.getContext('2d')!;
  ctx.imageSmoothingEnabled = false;

  const frameMetas: SpritesheetFrameMeta[] = [];

  frames.forEach((f, idx) => {
    const ox = opts.layout === 'horizontal' ? idx * (frameW + opts.padding) : 0;
    const oy = opts.layout === 'vertical' ? idx * (frameH + opts.padding) : 0;

    for (let ry = 0; ry < rect.h; ry++) {
      for (let rx = 0; rx < rect.w; rx++) {
        const tid = f.tiles[ry * rect.w + rx];
        const tc = tileCanvases.get(tid);
        if (tc) {
          ctx.drawImage(
            tc,
            ox + rx * cellTilePx,
            oy + ry * cellTilePx,
            cellTilePx,
            cellTilePx,
          );
        }
      }
    }

    frameMetas.push({
      frameIndex: idx,
      x: ox,
      y: oy,
      w: frameW,
      h: frameH,
      tiles: f.tiles,
      delayTicks: f.delayTicks,
      durationMs: f.durationMs,
    });
  });

  return {
    canvas,
    metadata: {
      format: 'keen4-tile-block-anim-v1',
      layer,
      blockCols: rect.w,
      blockRows: rect.h,
      frameWidth: frameW,
      frameHeight: frameH,
      scale: opts.scale,
      padding: opts.padding,
      layout: opts.layout,
      frameRateHz: 70,
      frames: frameMetas,
    },
  };
}

export function renderAllCyclesSpritesheet(
  archive: Keen4Archive,
  palette: PalettePreset,
  cycles: TileAnimCycle[],
  opts: { scale: number; padding: number; shortRowMode: 'empty' | 'repeat' },
): AllCyclesSpritesheetResult {
  const maxCols = Math.max(1, ...cycles.map((c) => c.frames.length));
  const bgIds = cycles.filter((c) => c.layer === 'bg').flatMap((c) => c.frames.map((f) => f.tile));
  const fgIds = cycles.filter((c) => c.layer === 'fg').flatMap((c) => c.frames.map((f) => f.tile));
  const bgCache = getTileCanvasMap(archive, palette, 'bg', bgIds);
  const fgCache = getTileCanvasMap(archive, palette, 'fg', fgIds);

  const cellPx = 16 * opts.scale;
  const rows = Math.max(1, cycles.length);
  const canvasW = maxCols * cellPx + Math.max(0, maxCols - 1) * opts.padding;
  const canvasH = rows * cellPx + Math.max(0, rows - 1) * opts.padding;

  const canvas = document.createElement('canvas');
  canvas.width = canvasW;
  canvas.height = canvasH;
  const ctx = canvas.getContext('2d')!;
  ctx.imageSmoothingEnabled = false;

  const animations: AllCyclesSpritesheetResult['metadata']['animations'] = [];

  cycles.forEach((cycle, rowIndex) => {
    const oy = rowIndex * (cellPx + opts.padding);
    const cache = cycle.layer === 'bg' ? bgCache : fgCache;
    const colsToDraw = opts.shortRowMode === 'repeat' ? maxCols : cycle.frames.length;
    const rowFrames: AllCyclesSpritesheetResult['metadata']['animations'][number]['frames'] = [];

    for (let col = 0; col < colsToDraw; col++) {
      const step = cycle.frames[col % cycle.frames.length];
      const ox = col * (cellPx + opts.padding);
      const tc = cache.get(step.tile);
      if (tc) {
        ctx.drawImage(tc, ox, oy, cellPx, cellPx);
      }
      if (col < cycle.frames.length) {
        rowFrames.push({
          frameIndex: col,
          tileId: step.tile,
          x: ox,
          y: oy,
          w: cellPx,
          h: cellPx,
          delayTicks: step.delayTicks,
          durationMs: ticksToMs(step.delayTicks),
        });
      }
    }

    animations.push({
      id: cycle.id,
      layer: cycle.layer,
      startTile: cycle.startTile,
      rowIndex,
      frameCount: cycle.frames.length,
      frames: rowFrames,
    });
  });

  return {
    canvas,
    maxCols,
    metadata: {
      format: 'keen4-tileset-anims-v1',
      tileSize: cellPx,
      scale: opts.scale,
      padding: opts.padding,
      frameRateHz: 70,
      shortRowMode: opts.shortRowMode,
      animations,
    },
  };
}
