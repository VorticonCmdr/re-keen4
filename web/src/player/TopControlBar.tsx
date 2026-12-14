import React, { useEffect, useRef } from 'react';
import {
  Bookmark,
  Bug,
  Compass,
  FolderSync,
  Gamepad2,
  Maximize2,
  Minimize2,
  MonitorSpeaker,
  Pause,
  Play,
  Rewind,
  RotateCcw,
  StepForward,
  Volume2,
  VolumeX,
} from 'lucide-react';
import type { TelemetrySnapshot } from './types';

/** Shortcut labels for tooltips; null when the shortcut is inactive (key bound to a game action). */
export interface ShortcutHints {
  pause: string | null;
  step: string | null;
  warp: string | null;
  mute: string | null;
  rewind: string;
}

function withHint(text: string, hint: string | null): string {
  return hint ? `${text} (${hint})` : text;
}

interface TopControlBarProps {
  visible: boolean;
  shortcuts: ShortcutHints;
  telemetry: TelemetrySnapshot | null;
  muted: boolean;
  fullscreen: boolean;
  rewinding: boolean;
  onTogglePause: () => void;
  onStepFrame: () => void;
  onRewindHold: (active: boolean) => void;
  onCycleSpeed: () => void;
  onQuickSave: () => void;
  onQuickLoad: () => void;
  onOpenSaveDrawer: () => void;
  onOpenWarpModal: () => void;
  onOpenDisplayAudio: () => void;
  onOpenControls: () => void;
  onOpenCheats: () => void;
  onHotSwapMaps: () => void;
  onToggleMute: () => void;
  onToggleFullscreen: () => void;
  onReturnWorldMap: () => void;
}

const GEM_COLORS = ['#FF5555', '#FFFF55', '#5555FF', '#55FF55'] as const;

export const TopControlBar: React.FC<TopControlBarProps> = ({
  visible,
  shortcuts,
  telemetry,
  muted,
  fullscreen,
  rewinding,
  onTogglePause,
  onStepFrame,
  onRewindHold,
  onCycleSpeed,
  onQuickSave,
  onQuickLoad,
  onOpenSaveDrawer,
  onOpenWarpModal,
  onOpenDisplayAudio,
  onOpenControls,
  onOpenCheats,
  onHotSwapMaps,
  onToggleMute,
  onToggleFullscreen,
  onReturnWorldMap,
}) => {
  const rewindPct = telemetry && telemetry.rewindMax > 0
    ? Math.round((telemetry.rewindDepth / telemetry.rewindMax) * 100)
    : 0;

  // Only release a rewind hold that this button actually started.
  const rewindHeldRef = useRef(false);
  const onRewindHoldRef = useRef(onRewindHold);
  useEffect(() => {
    onRewindHoldRef.current = onRewindHold;
  });
  useEffect(
    () => () => {
      if (rewindHeldRef.current) onRewindHoldRef.current(false);
    },
    [],
  );
  const releaseRewind = () => {
    if (!rewindHeldRef.current) return;
    rewindHeldRef.current = false;
    onRewindHold(false);
  };

  return (
    <header
      // Clicking a toolbar button must not move focus off the game canvas; otherwise
      // the next Space/Enter would re-activate the button instead of reaching the game.
      onMouseDown={(e) => {
        if ((e.target as HTMLElement).closest('button')) e.preventDefault();
      }}
      className={`fixed top-3 left-1/2 -translate-x-1/2 z-30 w-[calc(100%-1.5rem)] max-w-6xl transition-all duration-300 ${
        visible
          ? 'opacity-100 translate-y-0 pointer-events-auto'
          : 'opacity-0 -translate-y-4 pointer-events-none'
      }`}
    >
      <div className="rounded-2xl border border-white/15 bg-[#0B0E15]/92 backdrop-blur-xl px-3.5 py-2 shadow-[0_12px_40px_rgba(0,0,0,0.75)] flex flex-wrap items-center justify-between gap-2">
        {/* Left: Brand & Level Badge */}
        <div className="flex items-center gap-2.5 min-w-0">
          <a
            href="/index.html"
            title="Open ORACLE // CK4 Asset Studio & Level Editor"
            className="inline-flex items-center gap-1.5 px-2.5 py-1 rounded-lg bg-white/5 hover:bg-white/10 border border-white/10 text-[11px] font-mono text-slate-300 transition shrink-0"
          >
            <span className="w-2 h-2 rounded-full bg-[#55FFFF] shadow-[0_0_8px_#55FFFF]" />
            STUDIO
          </a>

          <button
            type="button"
            onClick={onOpenWarpModal}
            className="flex items-center gap-2 px-2.5 py-1 rounded-lg bg-[#141926] hover:bg-[#1b2234] border border-white/10 text-left transition cursor-pointer min-w-0"
            title={withHint('Level Select & Warp', shortcuts.warp)}
          >
            <Compass className="w-3.5 h-3.5 text-[#55FFFF] shrink-0" />
            <span className="text-xs font-medium text-white truncate max-w-[160px]">
              {telemetry ? telemetry.mapName : 'Loading...'}
            </span>
            <span className="font-mono text-[10px] text-slate-400 shrink-0">
              #{telemetry?.mapIndex ?? 0}
            </span>
          </button>

          {telemetry && telemetry.mapIndex !== 0 && (
            <button
              type="button"
              onClick={onReturnWorldMap}
              title="Exit back to Shadowlands World Map"
              className="hidden md:inline-flex items-center gap-1 px-2 py-1 rounded-lg bg-white/5 hover:bg-white/10 border border-white/10 text-[11px] text-slate-300 transition cursor-pointer"
            >
              <RotateCcw className="w-3 h-3" />
              Map
            </button>
          )}
        </div>

        {/* Center: Clean Modern HUD Counters */}
        {telemetry && (
          <div className="hidden lg:flex items-center gap-3 px-3 py-1 rounded-xl bg-black/35 border border-white/8 font-mono text-xs">
            <div className="flex items-center gap-1.5">
              <span className="text-[10px] uppercase text-slate-500">Score</span>
              <span className="text-[#FFFF55] font-semibold">
                {telemetry.score.toLocaleString()}
              </span>
            </div>
            <div className="w-px h-3.5 bg-white/10" />
            <div className="flex items-center gap-1.5">
              <span className="text-[10px] uppercase text-slate-500">Lives</span>
              <span className="text-[#55FF55] font-semibold">{Math.max(0, telemetry.lives)}</span>
            </div>
            <div className="w-px h-3.5 bg-white/10" />
            <div className="flex items-center gap-1.5">
              <span className="text-[10px] uppercase text-slate-500">Ammo</span>
              <span className="text-[#55FFFF] font-semibold">{telemetry.ammo}</span>
            </div>
            <div className="w-px h-3.5 bg-white/10" />
            <div className="flex items-center gap-1" title="Keygems (R / Y / B / G)">
              {GEM_COLORS.map((hex, idx) => {
                const count = telemetry.gems[idx] ?? 0;
                return (
                  <span
                    key={hex}
                    className="w-2.5 h-2.5 rounded-sm border transition"
                    style={{
                      backgroundColor: count > 0 ? hex : 'transparent',
                      borderColor: count > 0 ? hex : 'rgba(255,255,255,0.2)',
                      boxShadow: count > 0 ? `0 0 8px ${hex}` : 'none',
                    }}
                  />
                );
              })}
            </div>
            <div className="w-px h-3.5 bg-white/10" />
            <div className="flex items-center gap-1.5" title="Council Members Rescued">
              <span className="text-[10px] uppercase text-slate-500">Council</span>
              <span className="text-white font-semibold">{telemetry.councilRescued}/8</span>
            </div>
          </div>
        )}

        {/* Right: Playback, QoL & Tool Triggers */}
        <div className="flex items-center gap-1.5">
          {/* Playback controls */}
          <div className="flex items-center bg-black/40 border border-white/10 rounded-lg p-0.5">
            <button
              type="button"
              onClick={onTogglePause}
              title={withHint('Pause / Resume', shortcuts.pause)}
              className="p-1.5 rounded-md hover:bg-white/10 text-slate-200 transition cursor-pointer"
            >
              {telemetry?.paused ? (
                <Play className="w-3.5 h-3.5 text-[#55FF55]" />
              ) : (
                <Pause className="w-3.5 h-3.5" />
              )}
            </button>
            {telemetry?.paused && (
              <button
                type="button"
                onClick={onStepFrame}
                title={withHint('Step Single Frame', shortcuts.step)}
                className="p-1.5 rounded-md hover:bg-white/10 text-[#55FFFF] transition cursor-pointer"
              >
                <StepForward className="w-3.5 h-3.5" />
              </button>
            )}
            <button
              type="button"
              onPointerDown={(e) => {
                e.preventDefault();
                if (rewindHeldRef.current) return;
                rewindHeldRef.current = true;
                onRewindHold(true);
              }}
              onPointerUp={releaseRewind}
              onPointerCancel={releaseRewind}
              onPointerLeave={releaseRewind}
              title={`Hold to Rewind (${rewindPct}% buffer, or hold ${shortcuts.rewind})`}
              className={`inline-flex items-center gap-1 px-2 py-1 rounded-md text-[11px] font-mono transition cursor-pointer ${
                rewinding
                  ? 'bg-[#FF55FF]/25 text-[#FF55FF]'
                  : 'hover:bg-white/10 text-slate-300'
              }`}
            >
              <Rewind className="w-3.5 h-3.5" />
              <span className="hidden sm:inline">{rewindPct}%</span>
            </button>
            <button
              type="button"
              onClick={onCycleSpeed}
              title="Cycle Speed (0.5x / 1x / 2x)"
              className="px-2 py-1 rounded-md hover:bg-white/10 text-[11px] font-mono text-[#FFFF55] transition cursor-pointer"
            >
              {telemetry?.speed ?? 1}x
            </button>
          </div>

          {/* Quick Save / Load / Slots */}
          <div className="hidden sm:flex items-center bg-black/40 border border-white/10 rounded-lg p-0.5 text-[11px] font-mono">
            <button
              type="button"
              onClick={onQuickSave}
              title="Quick Save (F5)"
              className="px-2 py-1 rounded-md hover:bg-white/10 text-slate-300 transition cursor-pointer"
            >
              F5
            </button>
            <button
              type="button"
              onClick={onQuickLoad}
              title="Quick Load (F9)"
              className="px-2 py-1 rounded-md hover:bg-white/10 text-slate-300 transition cursor-pointer"
            >
              F9
            </button>
          </div>

          <button
            type="button"
            onClick={onOpenSaveDrawer}
            title="Visual Save States (6 Slots + Export)"
            className="p-1.5 rounded-lg bg-white/5 hover:bg-white/10 border border-white/10 text-slate-200 transition cursor-pointer"
          >
            <Bookmark className="w-3.5 h-3.5 text-[#FFFF55]" />
          </button>

          <button
            type="button"
            onClick={onHotSwapMaps}
            title="Hot-Swap Custom GAMEMAPS.CK4 (from Level Editor)"
            className="hidden md:inline-flex p-1.5 rounded-lg bg-white/5 hover:bg-white/10 border border-white/10 text-slate-200 transition cursor-pointer"
          >
            <FolderSync className="w-3.5 h-3.5 text-[#55FF55]" />
          </button>

          <button
            type="button"
            onClick={onOpenDisplayAudio}
            title="Display, Widescreen, CRT & Audio Mixer"
            className="p-1.5 rounded-lg bg-white/5 hover:bg-white/10 border border-white/10 text-slate-200 transition cursor-pointer"
          >
            <MonitorSpeaker className="w-3.5 h-3.5 text-[#55FFFF]" />
          </button>

          <button
            type="button"
            onClick={onOpenControls}
            title="Controls, Assist & Gamepad"
            className={`p-1.5 rounded-lg border transition cursor-pointer ${
              telemetry?.gamepadConnected
                ? 'bg-[#55FF55]/15 border-[#55FF55]/40 text-[#55FF55]'
                : 'bg-white/5 hover:bg-white/10 border-white/10 text-slate-200'
            }`}
          >
            <Gamepad2 className="w-3.5 h-3.5" />
          </button>

          <button
            type="button"
            onClick={onOpenCheats}
            title="Cheats & Debug Overlays (F3)"
            className="p-1.5 rounded-lg bg-white/5 hover:bg-white/10 border border-white/10 text-slate-200 transition cursor-pointer"
          >
            <Bug className="w-3.5 h-3.5 text-[#FF55FF]" />
          </button>

          <button
            type="button"
            onClick={onToggleMute}
            title={withHint('Mute / Unmute Audio', shortcuts.mute)}
            className="p-1.5 rounded-lg bg-white/5 hover:bg-white/10 border border-white/10 text-slate-200 transition cursor-pointer"
          >
            {muted ? (
              <VolumeX className="w-3.5 h-3.5 text-[#FF5555]" />
            ) : (
              <Volume2 className="w-3.5 h-3.5 text-[#55FFFF]" />
            )}
          </button>

          <button
            type="button"
            onClick={onToggleFullscreen}
            title="Toggle Fullscreen (F11)"
            className="p-1.5 rounded-lg bg-white/5 hover:bg-white/10 border border-white/10 text-slate-200 transition cursor-pointer"
          >
            {fullscreen ? (
              <Minimize2 className="w-3.5 h-3.5" />
            ) : (
              <Maximize2 className="w-3.5 h-3.5" />
            )}
          </button>
        </div>
      </div>
    </header>
  );
};
