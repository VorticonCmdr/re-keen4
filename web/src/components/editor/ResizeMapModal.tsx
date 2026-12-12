import React, { useEffect, useState } from 'react';
import { Maximize, X } from 'lucide-react';
import type { EditableMap } from '../../formats/gamemapsCodec';

interface ResizeMapModalProps {
  open: boolean;
  map: EditableMap;
  onClose: () => void;
  onApply: (opts: {
    name: string;
    width: number;
    height: number;
    anchorX: 0 | 0.5 | 1;
    anchorY: 0 | 0.5 | 1;
    defaultBgTile: number;
  }) => void;
}

export const ResizeMapModal: React.FC<ResizeMapModalProps> = ({ open, map, onClose, onApply }) => {
  const [name, setName] = useState(map.name);
  const [width, setWidth] = useState(map.width);
  const [height, setHeight] = useState(map.height);
  const [anchorX, setAnchorX] = useState<0 | 0.5 | 1>(0);
  const [anchorY, setAnchorY] = useState<0 | 0.5 | 1>(0);
  const [defaultBgTile, setDefaultBgTile] = useState(0);

  useEffect(() => {
    if (open) {
      setName(map.name);
      setWidth(map.width);
      setHeight(map.height);
      setAnchorX(0);
      setAnchorY(0);
      setDefaultBgTile(map.planes[0][0] ?? 0);
    }
  }, [open, map]);

  if (!open) return null;

  return (
    <div
      className="fixed inset-0 z-50 bg-black/75 backdrop-blur-sm flex items-center justify-center p-4"
      onClick={onClose}
    >
      <div
        className="w-full max-w-md rounded-2xl border border-white/15 bg-[#11141C] p-5 space-y-4 shadow-2xl"
        onClick={(e) => e.stopPropagation()}
      >
        <div className="flex items-center justify-between">
          <div className="flex items-center gap-2 text-sm font-semibold text-white">
            <Maximize className="w-4 h-4 text-[#55FFFF]" />
            Level #{map.index} Properties &amp; Resize
          </div>
          <button type="button" onClick={onClose} className="text-slate-400 hover:text-white">
            <X className="w-4 h-4" />
          </button>
        </div>

        <div className="space-y-3">
          <div>
            <label className="block text-[11px] font-mono text-slate-400 mb-1">
              Internal Level Name (max 15 ASCII chars)
            </label>
            <input
              type="text"
              maxLength={15}
              value={name}
              onChange={(e) => setName(e.target.value)}
              className="w-full px-3 py-1.5 rounded-lg bg-black/50 border border-white/15 text-xs font-mono text-white focus:outline-none focus:border-[#55FFFF]"
            />
          </div>

          <div className="grid grid-cols-2 gap-3">
            <div>
              <label className="block text-[11px] font-mono text-slate-400 mb-1">
                Width (tiles, 10–255)
              </label>
              <input
                type="number"
                min={10}
                max={255}
                value={width}
                onChange={(e) => setWidth(Math.max(10, Math.min(255, Number(e.target.value) || 10)))}
                className="w-full px-3 py-1.5 rounded-lg bg-black/50 border border-white/15 text-xs font-mono text-white"
              />
            </div>
            <div>
              <label className="block text-[11px] font-mono text-slate-400 mb-1">
                Height (tiles, 10–255)
              </label>
              <input
                type="number"
                min={10}
                max={255}
                value={height}
                onChange={(e) =>
                  setHeight(Math.max(10, Math.min(255, Number(e.target.value) || 10)))
                }
                className="w-full px-3 py-1.5 rounded-lg bg-black/50 border border-white/15 text-xs font-mono text-white"
              />
            </div>
          </div>

          <div className="flex items-start justify-between gap-4 pt-1">
            <div>
              <label className="block text-[11px] font-mono text-slate-400 mb-1.5">
                Resize Anchor
              </label>
              <div className="grid grid-cols-3 gap-1 w-24">
                {([0, 0.5, 1] as const).map((ay) =>
                  ([0, 0.5, 1] as const).map((ax) => {
                    const selected = anchorX === ax && anchorY === ay;
                    return (
                      <button
                        key={`${ax}-${ay}`}
                        type="button"
                        onClick={() => {
                          setAnchorX(ax);
                          setAnchorY(ay);
                        }}
                        className={`h-6 rounded border transition ${
                          selected
                            ? 'bg-[#55FFFF]/30 border-[#55FFFF]'
                            : 'bg-black/40 border-white/15 hover:border-white/40'
                        }`}
                      />
                    );
                  }),
                )}
              </div>
            </div>

            <div className="flex-1">
              <label className="block text-[11px] font-mono text-slate-400 mb-1">
                New BG Fill Tile ID
              </label>
              <input
                type="number"
                min={0}
                max={1295}
                value={defaultBgTile}
                onChange={(e) =>
                  setDefaultBgTile(Math.max(0, Math.min(1295, Number(e.target.value) || 0)))
                }
                className="w-full px-3 py-1.5 rounded-lg bg-black/50 border border-white/15 text-xs font-mono text-white"
              />
              <div className="text-[10px] font-mono text-slate-500 mt-1">
                Total cells: {(width * height).toLocaleString()} ({width * 16}×{height * 16} px)
              </div>
            </div>
          </div>
        </div>

        <div className="flex justify-end gap-2 pt-2 border-t border-white/10">
          <button
            type="button"
            onClick={onClose}
            className="px-3 py-1.5 rounded-lg bg-white/5 text-xs text-slate-300 hover:bg-white/10"
          >
            Cancel
          </button>
          <button
            type="button"
            onClick={() => {
              onApply({ name, width, height, anchorX, anchorY, defaultBgTile });
              onClose();
            }}
            className="px-4 py-1.5 rounded-lg bg-[#55FFFF] text-[#0B0D12] font-semibold text-xs hover:brightness-110"
          >
            Apply (Undoable)
          </button>
        </div>
      </div>
    </div>
  );
};
