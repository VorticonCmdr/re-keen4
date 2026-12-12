import React from 'react';
import { Layers } from 'lucide-react';
import type { PlaneFilter } from '../formats/egagraph';

interface BitplaneInspectorProps {
  masked: boolean;
  planeFilter: PlaneFilter;
  onChange: (filter: PlaneFilter) => void;
}

const PLANE_OPTIONS: {
  id: PlaneFilter;
  label: string;
  short: string;
  swatch: string;
  requiresMask?: boolean;
}[] = [
  { id: 'composite', label: 'Composite', short: 'ALL', swatch: 'bg-gradient-to-tr from-[#5555FF] via-[#55FF55] to-[#FF5555]' },
  { id: 'mask', label: 'AND Mask', short: 'MSK', swatch: 'bg-[#FF55FF]', requiresMask: true },
  { id: 'blue', label: 'Plane 0: Blue', short: 'B', swatch: 'bg-[#3366FF]' },
  { id: 'green', label: 'Plane 1: Green', short: 'G', swatch: 'bg-[#33DD55]' },
  { id: 'red', label: 'Plane 2: Red', short: 'R', swatch: 'bg-[#FF4444]' },
  { id: 'intensity', label: 'Plane 3: Intensity', short: 'I', swatch: 'bg-white' },
];

export const BitplaneInspector: React.FC<BitplaneInspectorProps> = ({
  masked,
  planeFilter,
  onChange,
}) => {
  const options = PLANE_OPTIONS.filter((o) => !o.requiresMask || masked);

  return (
    <div className="rounded-lg border border-white/10 bg-[#171B26] p-3">
      <div className="flex items-center justify-between mb-2">
        <div className="flex items-center gap-1.5 text-xs font-semibold text-slate-200">
          <Layers className="w-3.5 h-3.5 text-[#55FFFF]" />
          EGA Bitplane X-Ray
        </div>
        <span className="text-[10px] font-mono text-slate-400">
          {masked ? '5 Planes (M+BGRI)' : '4 Planes (BGRI)'}
        </span>
      </div>
      <div className="grid grid-cols-3 gap-1.5">
        {options.map((opt) => {
          const active = planeFilter === opt.id;
          return (
            <button
              key={opt.id}
              type="button"
              onClick={() => onChange(opt.id)}
              className={`flex items-center gap-1.5 px-2 py-1.5 rounded text-[11px] font-mono border transition ${
                active
                  ? 'bg-[#55FFFF]/15 border-[#55FFFF]/50 text-[#55FFFF]'
                  : 'bg-black/30 border-white/10 text-slate-300 hover:bg-white/5'
              }`}
              title={opt.label}
            >
              <span className={`w-2.5 h-2.5 rounded-sm shrink-0 ${opt.swatch}`} />
              <span className="truncate">{opt.short}</span>
            </button>
          );
        })}
      </div>
    </div>
  );
};
