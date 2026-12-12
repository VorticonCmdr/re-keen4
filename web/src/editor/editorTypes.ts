import type { EditableMap } from '../formats/gamemapsCodec';

export type EditorTool =
  | 'brush'
  | 'eraser'
  | 'fill'
  | 'rect'
  | 'line'
  | 'eyedropper'
  | 'select'
  | 'link';

export type ActivePlane = 0 | 1 | 2;

export interface BrushStamp {
  width: number;
  height: number;
  bg?: Uint16Array;
  fg?: Uint16Array;
  info?: Uint16Array;
}

export interface SelectionRect {
  x: number;
  y: number;
  w: number;
  h: number;
}

export interface CellDiff {
  plane: ActivePlane;
  idx: number;
  before: number;
  after: number;
}

export type UndoEntry =
  | {
      kind: 'cells';
      mapIndex: number;
      label: string;
      diffs: CellDiff[];
    }
  | {
      kind: 'resize';
      mapIndex: number;
      label: string;
      before: {
        width: number;
        height: number;
        name: string;
        nameBytes: Uint8Array;
        planes: [Uint16Array, Uint16Array, Uint16Array];
      };
      after: {
        width: number;
        height: number;
        name: string;
        nameBytes: Uint8Array;
        planes: [Uint16Array, Uint16Array, Uint16Array];
      };
    };

export function createSingleTileStamp(plane: ActivePlane, value: number): BrushStamp {
  const arr = new Uint16Array([value]);
  return {
    width: 1,
    height: 1,
    bg: plane === 0 ? arr : undefined,
    fg: plane === 1 ? arr : undefined,
    info: plane === 2 ? arr : undefined,
  };
}

export function cloneEditableMap(map: EditableMap): EditableMap {
  return {
    ...map,
    nameBytes: map.nameBytes.slice(),
    sigBytes: map.sigBytes.slice(),
    planes: [map.planes[0].slice(), map.planes[1].slice(), map.planes[2].slice()],
  };
}
