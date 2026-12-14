import React from 'react';
import { Bug, Flag, Gem, Layers, Shield, Wind, X, Zap } from 'lucide-react';
import type { CheatFlags, DebugOverlays, TelemetrySnapshot } from './types';

interface CheatDebugDrawerProps {
  open: boolean;
  cheats: CheatFlags;
  debug: DebugOverlays;
  telemetry: TelemetrySnapshot | null;
  onClose: () => void;
  onChangeCheats: (next: CheatFlags) => void;
  onChangeDebug: (next: DebugOverlays) => void;
  onGrantAllItems: () => void;
  onWinLevel: () => void;
}

export const CheatDebugDrawer: React.FC<CheatDebugDrawerProps> = ({
  open,
  cheats,
  debug,
  telemetry,
  onClose,
  onChangeCheats,
  onChangeDebug,
  onGrantAllItems,
  onWinLevel,
}) => {
  if (!open) return null;

  return (
    <div className="fixed inset-0 z-50 flex justify-end bg-black/55 backdrop-blur-xs">
      <div className="w-full max-w-sm h-full bg-[#0E121B] border-l border-white/12 flex flex-col shadow-2xl">
        <div className="px-5 py-4 border-b border-white/10 flex items-center justify-between">
          <div className="flex items-center gap-2.5">
            <Bug className="w-4 h-4 text-[#FF55FF]" />
            <h2 className="text-sm font-semibold text-white">Cheats & Engine Inspector</h2>
          </div>
          <button
            type="button"
            onClick={onClose}
            className="p-1.5 rounded-lg hover:bg-white/10 text-slate-400 hover:text-white transition cursor-pointer"
          >
            <X className="w-4 h-4" />
          </button>
        </div>

        <div className="flex-1 overflow-y-auto p-4 space-y-5">
          {/* Cheats */}
          <div className="space-y-2">
            <div className="text-[11px] font-mono uppercase tracking-wider text-slate-400">
              Classic Keen 4 Cheats (A-2-Enter Style)
            </div>
            <div className="space-y-2">
              <button
                type="button"
                onClick={() => onChangeCheats({ ...cheats, godMode: !cheats.godMode })}
                className={`w-full px-3.5 py-2.5 rounded-xl border flex items-center justify-between transition cursor-pointer ${
                  cheats.godMode
                    ? 'border-[#55FF55]/50 bg-[#55FF55]/15 text-white'
                    : 'border-white/10 bg-[#141925] text-slate-300'
                }`}
              >
                <span className="flex items-center gap-2 text-xs font-medium">
                  <Shield className="w-4 h-4 text-[#55FF55]" />
                  God Mode (Invincible + Infinite Ammo)
                </span>
                <span className="font-mono text-[11px]">
                  {cheats.godMode ? 'ON' : 'OFF'}
                </span>
              </button>

              <button
                type="button"
                onClick={() => onChangeCheats({ ...cheats, jumpCheat: !cheats.jumpCheat })}
                className={`w-full px-3.5 py-2.5 rounded-xl border flex items-center justify-between transition cursor-pointer ${
                  cheats.jumpCheat
                    ? 'border-[#55FFFF]/50 bg-[#55FFFF]/15 text-white'
                    : 'border-white/10 bg-[#141925] text-slate-300'
                }`}
              >
                <span className="flex items-center gap-2 text-xs font-medium">
                  <Zap className="w-4 h-4 text-[#55FFFF]" />
                  Jump / Pogo Moon Cheat
                </span>
                <span className="font-mono text-[11px]">
                  {cheats.jumpCheat ? 'ON' : 'OFF'}
                </span>
              </button>

              <button
                type="button"
                onClick={() => onChangeCheats({ ...cheats, noClip: !cheats.noClip })}
                className={`w-full px-3.5 py-2.5 rounded-xl border flex items-center justify-between transition cursor-pointer ${
                  cheats.noClip
                    ? 'border-[#FF55FF]/50 bg-[#FF55FF]/15 text-white'
                    : 'border-white/10 bg-[#141925] text-slate-300'
                }`}
              >
                <span className="flex items-center gap-2 text-xs font-medium">
                  <Wind className="w-4 h-4 text-[#FF55FF]" />
                  No-Clip Free Flight
                </span>
                <span className="font-mono text-[11px]">
                  {cheats.noClip ? 'ON' : 'OFF'}
                </span>
              </button>

              <div className="grid grid-cols-2 gap-2 pt-1">
                <button
                  type="button"
                  onClick={onGrantAllItems}
                  className="px-3 py-2 rounded-xl border border-[#FFFF55]/40 bg-[#FFFF55]/15 hover:bg-[#FFFF55]/25 text-xs font-medium text-[#FFFF55] flex items-center justify-center gap-1.5 transition cursor-pointer"
                >
                  <Gem className="w-3.5 h-3.5" />
                  All Gems + 99
                </button>
                <button
                  type="button"
                  onClick={onWinLevel}
                  className="px-3 py-2 rounded-xl border border-[#55FF55]/40 bg-[#55FF55]/15 hover:bg-[#55FF55]/25 text-xs font-medium text-[#55FF55] flex items-center justify-center gap-1.5 transition cursor-pointer"
                >
                  <Flag className="w-3.5 h-3.5" />
                  Instant Win
                </button>
              </div>
            </div>
          </div>

          {/* Debug Overlays */}
          <div className="space-y-2">
            <div className="text-[11px] font-mono uppercase tracking-wider text-slate-400 flex items-center gap-1.5">
              <Layers className="w-3.5 h-3.5 text-[#55FFFF]" />
              Live Engine Overlays
            </div>
            <div className="grid grid-cols-2 gap-2">
              {(
                [
                  { key: 'collisionGrid', label: 'Tile Collision' },
                  { key: 'actorHitboxes', label: 'Actor Hitboxes' },
                  { key: 'fgPriority', label: 'FG Priority Mask' },
                  { key: 'infoplaneTags', label: 'Infoplane IDs' },
                ] as const
              ).map((item) => {
                const active = debug[item.key];
                return (
                  <button
                    key={item.key}
                    type="button"
                    onClick={() => onChangeDebug({ ...debug, [item.key]: !active })}
                    className={`px-3 py-2 rounded-xl border text-xs font-medium transition cursor-pointer ${
                      active
                        ? 'border-[#55FFFF]/50 bg-[#55FFFF]/15 text-[#55FFFF]'
                        : 'border-white/10 bg-[#141925] text-slate-300 hover:border-white/25'
                    }`}
                  >
                    {item.label}
                  </button>
                );
              })}
            </div>
          </div>

          {/* Live Telemetry */}
          {telemetry && (
            <div className="space-y-2">
              <div className="text-[11px] font-mono uppercase tracking-wider text-slate-400">
                Live Simulation Telemetry
              </div>
              <div className="rounded-xl border border-white/10 bg-black/40 p-3 font-mono text-[11px] space-y-1 text-slate-300">
                <div className="flex justify-between">
                  <span className="text-slate-500">Mode</span>
                  <span className="text-[#55FFFF]">{telemetry.mode}</span>
                </div>
                <div className="flex justify-between">
                  <span className="text-slate-500">Position</span>
                  <span>
                    {Math.round(telemetry.keenX)}, {Math.round(telemetry.keenY)} px
                  </span>
                </div>
                <div className="flex justify-between">
                  <span className="text-slate-500">Action</span>
                  <span className="text-[#FFFF55]">{telemetry.keenAction}</span>
                </div>
                <div className="flex justify-between">
                  <span className="text-slate-500">Active Actors</span>
                  <span>{telemetry.activeActors}</span>
                </div>
                <div className="flex justify-between">
                  <span className="text-slate-500">Framebuffer</span>
                  <span>
                    {telemetry.frameWidth}x{telemetry.frameHeight} @ {Math.round(telemetry.fps)} FPS
                  </span>
                </div>
                <div className="flex justify-between">
                  <span className="text-slate-500">Wetsuit</span>
                  <span>{telemetry.hasWetsuit ? 'YES' : 'NO'}</span>
                </div>
              </div>
            </div>
          )}
        </div>
      </div>
    </div>
  );
};
