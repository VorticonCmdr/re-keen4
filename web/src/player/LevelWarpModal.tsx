import React, { useState } from 'react';
import { CheckCircle2, Compass, Play, X } from 'lucide-react';
import type { DifficultyMode, LevelMeta } from './types';

interface LevelWarpModalProps {
  open: boolean;
  levels: LevelMeta[];
  currentMap: number;
  completedLevels: boolean[];
  difficulty: DifficultyMode;
  onClose: () => void;
  onWarp: (mapIdx: number, difficulty: DifficultyMode) => void;
  onStartNewGame: (difficulty: DifficultyMode) => void;
}

export const LevelWarpModal: React.FC<LevelWarpModalProps> = ({
  open,
  levels,
  currentMap,
  completedLevels,
  difficulty,
  onClose,
  onWarp,
  onStartNewGame,
}) => {
  const [pickedDiff, setPickedDiff] = useState<DifficultyMode>(difficulty);
  // Re-sync the selector to the running game's difficulty every time the dialog opens
  // (adjusting state during render, as React recommends, instead of an effect).
  const [wasOpen, setWasOpen] = useState(open);
  if (open !== wasOpen) {
    setWasOpen(open);
    if (open) setPickedDiff(difficulty);
  }

  if (!open) return null;

  return (
    <div className="fixed inset-0 z-50 flex items-center justify-center p-4 bg-black/70 backdrop-blur-sm">
      <div className="w-full max-w-4xl rounded-2xl border border-white/12 bg-[#0E121B] shadow-2xl overflow-hidden flex flex-col max-h-[86vh]">
        <div className="px-5 py-4 border-b border-white/10 flex flex-wrap items-center justify-between gap-3">
          <div className="flex items-center gap-2.5">
            <Compass className="w-4 h-4 text-[#55FFFF]" />
            <div>
              <h2 className="text-sm font-semibold text-white">Shadowlands Atlas & Level Warp</h2>
              <p className="text-[11px] text-slate-400">
                Jump directly into any of the 20 maps from GAMEMAPS.CK4
              </p>
            </div>
          </div>

          <div className="flex items-center gap-2">
            <div className="flex items-center bg-black/40 border border-white/10 rounded-lg p-0.5 text-xs">
              {(['easy', 'normal', 'hard'] as DifficultyMode[]).map((d) => (
                <button
                  key={d}
                  type="button"
                  onClick={() => setPickedDiff(d)}
                  className={`px-2.5 py-1 rounded-md capitalize transition cursor-pointer ${
                    pickedDiff === d
                      ? 'bg-[#55FFFF]/20 text-[#55FFFF] font-medium'
                      : 'text-slate-400 hover:text-white'
                  }`}
                >
                  {d}
                </button>
              ))}
            </div>

            <button
              type="button"
              onClick={() => {
                onStartNewGame(pickedDiff);
                onClose();
              }}
              className="inline-flex items-center gap-1.5 px-3 py-1.5 rounded-lg bg-[#FFFF55]/20 hover:bg-[#FFFF55]/30 border border-[#FFFF55]/40 text-xs font-medium text-[#FFFF55] transition cursor-pointer"
            >
              <Play className="w-3 h-3 fill-current" />
              New Campaign
            </button>

            <button
              type="button"
              onClick={onClose}
              className="p-1.5 rounded-lg hover:bg-white/10 text-slate-400 hover:text-white transition cursor-pointer"
            >
              <X className="w-4 h-4" />
            </button>
          </div>
        </div>

        <div className="p-5 grid grid-cols-1 sm:grid-cols-2 lg:grid-cols-3 gap-3 overflow-y-auto">
          {levels.map((lvl) => {
            const isCurrent = lvl.map_index === currentMap;
            const isDone = Boolean(completedLevels[lvl.map_index]);
            return (
              <button
                key={lvl.map_index}
                type="button"
                onClick={() => {
                  onWarp(lvl.map_index, pickedDiff);
                  onClose();
                }}
                className={`p-3.5 rounded-xl border text-left transition cursor-pointer flex flex-col justify-between gap-2 ${
                  isCurrent
                    ? 'border-[#55FFFF] bg-[#55FFFF]/12'
                    : 'border-white/10 bg-[#141925] hover:border-white/25 hover:bg-[#192030]'
                }`}
              >
                <div className="flex items-start justify-between gap-2">
                  <div>
                    <div className="font-mono text-[10px] uppercase tracking-wider text-[#55FFFF]">
                      {lvl.map_index === 0 ? 'World Map' : `Map ${String(lvl.map_index).padStart(2, '0')}`}
                    </div>
                    <div className="text-sm font-semibold text-white mt-0.5">{lvl.name}</div>
                  </div>
                  {isDone && <CheckCircle2 className="w-4 h-4 text-[#55FF55] shrink-0" />}
                </div>
                {lvl.entry_text && (
                  <div className="text-[11px] text-slate-400 line-clamp-2 italic">
                    “{lvl.entry_text.replace(/\n/g, ' ')}”
                  </div>
                )}
              </button>
            );
          })}
        </div>
      </div>
    </div>
  );
};
