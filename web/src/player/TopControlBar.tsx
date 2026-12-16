import React, { useEffect, useRef, useState } from 'react';
import {
  Bookmark,
  Bug,
  Check,
  FileArchive,
  ChevronDown,
  ChevronUp,
  Compass,
  FolderOpen,
  FolderSync,
  Gamepad,
  Gamepad2,
  HelpCircle,
  Layers,
  LayoutList,
  Maximize2,
  Minimize2,
  MonitorSpeaker,
  Pause,
  Play,
  Rewind,
  RotateCcw,
  Sparkles,
  StepForward,
  Trophy,
  Volume2,
  VolumeX,
} from 'lucide-react';
import type { TelemetrySnapshot } from './types';
import { GFX_MODES, GFX_MODE_LABEL, cycleMode, packLabel, type GfxMode } from './gfx';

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

const GFX_MODE_TITLE: Record<GfxMode, string> = {
  ega: 'Original EGA graphics (F2 toggles EGA / HD)',
  hd: 'HD pack graphics (F2 toggles EGA / HD)',
  split: 'Split view: EGA left, HD right (Shift+F2)',
};

function gfxTitle(mode: GfxMode, supported: boolean, packLoaded: boolean): string {
  if (!supported) return 'HD graphics are not available in this engine build';
  const t = GFX_MODE_TITLE[mode];
  return mode !== 'ega' && !packLoaded ? `${t}. No HD pack loaded: shows EGA until one is.` : t;
}

interface GfxControlProps {
  mode: GfxMode;
  supported: boolean;
  packLoaded: boolean;
  onSetMode: (mode: GfxMode) => void;
}

/** Segmented EGA | HD | Split switch for the expanded toolbar. */
const GfxSegmented: React.FC<GfxControlProps> = ({ mode, supported, packLoaded, onSetMode }) => (
  <div
    role="group"
    aria-label="Graphics"
    title={supported ? undefined : gfxTitle(mode, false, packLoaded)}
    className={`flex items-center bg-black/40 border border-white/10 rounded-lg p-0.5 text-[11px] font-mono ${
      supported ? '' : 'opacity-50'
    }`}
  >
    {GFX_MODES.map((m) => {
      const active = m === mode;
      return (
        <button
          key={m}
          type="button"
          disabled={!supported}
          aria-pressed={active}
          onClick={() => onSetMode(m)}
          title={supported ? gfxTitle(m, true, packLoaded) : undefined}
          className={`px-2 py-1 rounded-md transition ${
            supported ? 'cursor-pointer' : 'cursor-not-allowed'
          } ${active ? 'bg-[#55FFFF]/20 text-[#55FFFF]' : 'text-slate-300 hover:bg-white/10'}`}
        >
          {GFX_MODE_LABEL[m]}
        </button>
      );
    })}
  </div>
);

/** Single cycling button for the slim strip (EGA -> HD -> Split). */
const GfxCycleButton: React.FC<GfxControlProps> = ({ mode, supported, packLoaded, onSetMode }) => (
  <button
    type="button"
    disabled={!supported}
    aria-label={`Graphics: ${GFX_MODE_LABEL[mode]}. Switch to ${GFX_MODE_LABEL[cycleMode(mode)]}`}
    onClick={() => onSetMode(cycleMode(mode))}
    title={`${gfxTitle(mode, supported, packLoaded)}. Click: ${GFX_MODE_LABEL[cycleMode(mode)]}`}
    className={`px-1.5 py-0.5 rounded text-[10px] font-semibold transition ${
      supported
        ? `cursor-pointer hover:bg-white/10 ${mode === 'ega' ? 'text-slate-300' : 'text-[#55FFFF]'}`
        : 'cursor-not-allowed opacity-50 text-slate-500'
    }`}
  >
    {GFX_MODE_LABEL[mode].toUpperCase()}
    {supported && mode !== 'ega' && !packLoaded ? '*' : ''}
  </button>
);

/** What the pack chip shows. */
export interface PackChipInfo {
  status: 'none' | 'loading' | 'loaded';
  /** Pack name when loading or loaded. */
  name: string | null;
  scale: number;
  /** Load progress, 0..100. */
  percent: number;
}

export interface PackMenuEntry {
  name: string;
  current: boolean;
}

/** Other pack sources, offered in the chip menu. */
export interface PackChipActions {
  /** Opens a folder (picker or webkitdirectory input); null where the browser has neither. */
  onOpenFolder: (() => void) | null;
  onOpenZip: () => void;
  /** A remembered folder that needs a click to be read again. */
  reconnectName: string | null;
  onReconnect: () => void;
}

interface PackChipProps {
  info: PackChipInfo;
  packs: PackMenuEntry[];
  actions: PackChipActions;
  dockOpen: boolean;
  compact?: boolean;
  onToggleDock: () => void;
  onSelectPack: (name: string) => void;
  onDebugPack: (scale: number) => void;
}

/** Scales of the built-in debug pack offered in the chip menu. */
const DEBUG_PACK_SCALES = [4, 6] as const;

const RING_R = 5.5;
const RING_C = 2 * Math.PI * RING_R;

const ProgressRing: React.FC<{ percent: number }> = ({ percent }) => (
  <svg viewBox="0 0 14 14" className="w-3.5 h-3.5 -rotate-90 shrink-0" aria-hidden>
    <circle cx="7" cy="7" r={RING_R} fill="none" stroke="rgba(255,255,255,0.15)" strokeWidth="2" />
    <circle
      cx="7"
      cy="7"
      r={RING_R}
      fill="none"
      stroke="#55FFFF"
      strokeWidth="2"
      strokeDasharray={RING_C}
      strokeDashoffset={RING_C * (1 - Math.min(100, Math.max(0, percent)) / 100)}
    />
  </svg>
);

function chipLabel(info: PackChipInfo): string {
  if (info.status === 'loading') return `${info.name ?? 'Pack'} ${info.percent}%`;
  if (info.status === 'loaded') return packLabel(info.name ?? 'HD pack', info.scale);
  return 'No HD pack';
}

/**
 * HD pack chip: the label opens or closes the graphics dock; the arrow opens a
 * menu of the packs found plus the debug pack. Lives inside the toolbar header,
 * so the header's focus guard keeps the game focused.
 */
const PackChip: React.FC<PackChipProps> = ({
  info,
  packs,
  dockOpen,
  compact = false,
  onToggleDock,
  onSelectPack,
  onDebugPack,
  actions,
}) => {
  const [menuOpen, setMenuOpen] = useState(false);
  const rootRef = useRef<HTMLDivElement>(null);

  useEffect(() => {
    if (!menuOpen) return;
    const onDown = (e: PointerEvent) => {
      if (!rootRef.current?.contains(e.target as Node)) setMenuOpen(false);
    };
    document.addEventListener('pointerdown', onDown);
    return () => document.removeEventListener('pointerdown', onDown);
  }, [menuOpen]);

  const label = chipLabel(info);
  const tone =
    info.status === 'loaded'
      ? 'text-[#55FFFF] border-[#55FFFF]/30 bg-[#55FFFF]/10'
      : 'text-slate-300 border-white/10 bg-white/5';
  const title =
    (info.status === 'none'
      ? 'HD and Split show the original EGA graphics until an HD pack is loaded. '
      : '') + `${dockOpen ? 'Close' : 'Open'} the HD graphics panel`;

  return (
    <div ref={rootRef} className="relative flex items-center shrink-0">
      <button
        type="button"
        onClick={onToggleDock}
        aria-pressed={dockOpen}
        title={title}
        className={`inline-flex items-center gap-1 border font-mono transition cursor-pointer hover:bg-white/10 ${tone} ${
          compact
            ? 'px-1.5 py-0.5 rounded text-[10px]'
            : 'px-1.5 py-0.5 rounded-l text-[10px] border-r-0'
        }`}
      >
        {info.status === 'loading' ? (
          <ProgressRing percent={info.percent} />
        ) : (
          <Layers className="w-3 h-3 shrink-0" />
        )}
        <span className={`truncate ${compact ? 'max-w-[110px]' : 'max-w-[150px]'}`}>{label}</span>
      </button>
      {!compact && (
        <button
          type="button"
          onClick={() => setMenuOpen((o) => !o)}
          aria-haspopup="menu"
          aria-expanded={menuOpen}
          title="Choose an HD pack"
          className={`px-1 py-0.5 rounded-r border font-mono text-[10px] transition cursor-pointer hover:bg-white/10 ${tone}`}
        >
          <ChevronDown className="w-3 h-3" />
        </button>
      )}
      {actions.reconnectName && (
        <button
          type="button"
          onClick={actions.onReconnect}
          title={`Allow reading the HD pack folder ${actions.reconnectName} again`}
          className="ml-1 inline-flex items-center gap-1 px-1.5 py-0.5 rounded border border-[#FFFF55]/40 bg-[#FFFF55]/10 text-[#FFFF55] font-mono text-[10px] cursor-pointer hover:bg-[#FFFF55]/20"
        >
          <FolderOpen className="w-3 h-3 shrink-0" />
          <span className="truncate max-w-[140px]">Reconnect folder {actions.reconnectName}</span>
        </button>
      )}
      {menuOpen && (
        <div
          role="menu"
          className="absolute right-0 top-full mt-1 z-40 min-w-[200px] max-h-[60vh] overflow-y-auto rounded-lg border border-white/10 bg-[#0E131D] shadow-xl py-1 text-[11px] font-mono"
        >
          {actions.onOpenFolder && (
            <button
              type="button"
              role="menuitem"
              onClick={() => {
                setMenuOpen(false);
                actions.onOpenFolder?.();
              }}
              title="Load an HD pack folder from your disk"
              className="w-full flex items-center gap-2 px-3 py-1 text-left text-slate-200 hover:bg-white/10 cursor-pointer"
            >
              <FolderOpen className="w-3 h-3 shrink-0" />
              Open folder…
            </button>
          )}
          <button
            type="button"
            role="menuitem"
            onClick={() => {
              setMenuOpen(false);
              actions.onOpenZip();
            }}
            title="Load an HD pack from a .zip file"
            className="w-full flex items-center gap-2 px-3 py-1 text-left text-slate-200 hover:bg-white/10 cursor-pointer"
          >
            <FileArchive className="w-3 h-3 shrink-0" />
            Open .zip…
          </button>
          <div className="my-1 border-t border-white/10" />
          {packs.length === 0 ? (
            <div className="px-3 py-1.5 text-slate-500">No packs in build/hdpacks/</div>
          ) : (
            packs.map((p) => (
              <button
                key={p.name}
                type="button"
                role="menuitemradio"
                aria-checked={p.current}
                onClick={() => {
                  setMenuOpen(false);
                  onSelectPack(p.name);
                }}
                className="w-full flex items-center gap-2 px-3 py-1 text-left text-slate-200 hover:bg-white/10 cursor-pointer"
              >
                <span className="w-3 shrink-0">{p.current && <Check className="w-3 h-3 text-[#55FFFF]" />}</span>
                <span className="truncate">{p.name}</span>
              </button>
            ))
          )}
          <div className="my-1 border-t border-white/10" />
          {DEBUG_PACK_SCALES.map((scale) => (
            <button
              key={scale}
              type="button"
              role="menuitem"
              onClick={() => {
                setMenuOpen(false);
                onDebugPack(scale);
              }}
              title={`Built-in debug pack (hue-shifted, gridded tiles and sprites) at ${scale}x`}
              className="w-full flex items-center gap-2 px-3 py-1 text-left text-[#FF55FF] hover:bg-white/10 cursor-pointer"
            >
              <span className="w-3 shrink-0" />
              Debug pack {scale}x
            </button>
          ))}
        </div>
      )}
    </div>
  );
};

interface TopControlBarProps {
  visible: boolean;
  expanded: boolean;
  onToggleExpanded: () => void;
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
  onOpenStatus: () => void;
  onOpenHelp: () => void;
  onOpenPaddleWar: () => void;
  onOpenHighScores: () => void;
  onPlayIntro: () => void;
  /** Requested graphics mode (the engine shows EGA while no pack is loaded). */
  gfxMode: GfxMode;
  /** The engine build has the HD exports. */
  hdSupported: boolean;
  /** An HD pack is live in the engine. */
  hdPackLoaded: boolean;
  onSetGfxMode: (mode: GfxMode) => void;
  /** Loads the engine's built-in debug pack at `scale` (dev aid). */
  onHdDebugPack: (scale: number) => void;
  packChip: PackChipInfo;
  packMenu: PackMenuEntry[];
  dockOpen: boolean;
  onToggleDock: () => void;
  onSelectPack: (name: string) => void;
  packActions: PackChipActions;
}

const GEM_COLORS = ['#FF5555', '#FFFF55', '#5555FF', '#55FF55'] as const;

export const TopControlBar: React.FC<TopControlBarProps> = ({
  visible,
  expanded,
  onToggleExpanded,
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
  onOpenStatus,
  onOpenHelp,
  onOpenPaddleWar,
  onOpenHighScores,
  onPlayIntro,
  gfxMode,
  hdSupported,
  hdPackLoaded,
  onSetGfxMode,
  onHdDebugPack,
  packChip,
  packMenu,
  dockOpen,
  onToggleDock,
  onSelectPack,
  packActions,
}) => {
  const gfxProps: GfxControlProps = {
    mode: gfxMode,
    supported: hdSupported,
    packLoaded: hdPackLoaded,
    onSetMode: onSetGfxMode,
  };
  const rewindPct =
    telemetry && telemetry.rewindMax > 0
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

  if (!visible) return null;

  return (
    <header
      // Clicking a toolbar button must not move focus off the game canvas; otherwise
      // the next Space/Enter would re-activate the button instead of reaching the game.
      onMouseDown={(e) => {
        if ((e.target as HTMLElement).closest('button')) e.preventDefault();
      }}
      className="w-full shrink-0 border-b border-white/10 bg-[#090C12] z-30"
    >
      {!expanded ? (
        /* Ultra-slim minimized strip strictly outside/above the game canvas */
        <div className="h-7 px-2.5 flex items-center justify-between gap-2 text-[11px] font-mono text-slate-400">
          <div className="flex items-center gap-2 min-w-0">
            <a
              href="./index.html"
              title="Open ORACLE // CK4 Asset Studio & Level Editor"
              className="inline-flex items-center gap-1.5 px-1.5 py-0.5 rounded bg-white/5 hover:bg-white/10 text-[10px] text-slate-300 transition shrink-0"
            >
              <span className="w-1.5 h-1.5 rounded-full bg-[#55FFFF]" />
              STUDIO
            </a>
            <button
              type="button"
              onClick={onOpenWarpModal}
              title={withHint('Level Select & Warp', shortcuts.warp)}
              className="inline-flex items-center gap-1.5 px-1.5 py-0.5 rounded hover:bg-white/10 text-slate-200 transition cursor-pointer min-w-0"
            >
              <span className="truncate max-w-[180px]">
                {telemetry ? telemetry.mapName : 'Loading...'}
              </span>
              <span className="text-[10px] text-slate-500">#{telemetry?.mapIndex ?? 0}</span>
            </button>
          </div>

          <div className="flex items-center gap-1.5 shrink-0">
            {rewinding && (
              <span className="px-1.5 py-0.5 rounded bg-[#FF55FF]/20 text-[#FF55FF] text-[10px] font-semibold animate-pulse">
                REWINDING
              </span>
            )}
            {telemetry && (
              <span className="hidden sm:inline text-[10px] text-slate-500 mr-1">
                {telemetry.score.toLocaleString()} pts · {Math.max(0, telemetry.lives)}L ·{' '}
                {telemetry.ammo}A
              </span>
            )}
            {hdSupported && (
              <span className="hidden sm:flex">
                <PackChip
                  compact
                  info={packChip}
                  packs={packMenu}
                  dockOpen={dockOpen}
                  onToggleDock={onToggleDock}
                  onSelectPack={onSelectPack}
                  onDebugPack={onHdDebugPack}
                  actions={packActions}
                />
              </span>
            )}
            <GfxCycleButton {...gfxProps} />
            <button
              type="button"
              onClick={onTogglePause}
              title={withHint('Pause / Resume', shortcuts.pause)}
              className="p-1 rounded hover:bg-white/10 text-slate-300 transition cursor-pointer"
            >
              {telemetry?.paused ? (
                <Play className="w-3 h-3 text-[#55FF55]" />
              ) : (
                <Pause className="w-3 h-3" />
              )}
            </button>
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
              className={`p-1 rounded transition cursor-pointer ${
                rewinding ? 'bg-[#FF55FF]/25 text-[#FF55FF]' : 'hover:bg-white/10 text-slate-300'
              }`}
            >
              <Rewind className="w-3 h-3" />
            </button>
            <button
              type="button"
              onClick={onToggleMute}
              title={withHint('Mute / Unmute Audio', shortcuts.mute)}
              className="p-1 rounded hover:bg-white/10 text-slate-300 transition cursor-pointer"
            >
              {muted ? (
                <VolumeX className="w-3 h-3 text-[#FF5555]" />
              ) : (
                <Volume2 className="w-3 h-3 text-[#55FFFF]" />
              )}
            </button>
            <button
              type="button"
              onClick={onToggleFullscreen}
              title="Toggle Fullscreen (F11)"
              className="p-1 rounded hover:bg-white/10 text-slate-300 transition cursor-pointer"
            >
              {fullscreen ? (
                <Minimize2 className="w-3 h-3" />
              ) : (
                <Maximize2 className="w-3 h-3" />
              )}
            </button>
            <button
              type="button"
              onClick={onToggleExpanded}
              title="Expand Toolbar"
              className="inline-flex items-center gap-0.5 px-1.5 py-0.5 rounded bg-white/5 hover:bg-white/10 text-slate-300 transition cursor-pointer"
            >
              <ChevronDown className="w-3 h-3" />
            </button>
          </div>
        </div>
      ) : (
        /* Expanded full docked toolbar outside/above the canvas */
        <div className="px-3 py-1.5 flex flex-wrap items-center justify-between gap-2">
          {/* Left: Brand & Level Badge */}
          <div className="flex items-center gap-2 min-w-0">
            <a
              href="./index.html"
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
                <span className="text-[#55FF55] font-semibold">
                  {Math.max(0, telemetry.lives)}
                </span>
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
            {rewinding && (
              <span className="px-2 py-0.5 rounded bg-[#FF55FF]/20 text-[#FF55FF] font-mono text-[10px] font-semibold animate-pulse">
                REWINDING
              </span>
            )}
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

            <GfxSegmented {...gfxProps} />
            {hdSupported && (
              <PackChip
                info={packChip}
                packs={packMenu}
                dockOpen={dockOpen}
                onToggleDock={onToggleDock}
                onSelectPack={onSelectPack}
                onDebugPack={onHdDebugPack}
                actions={packActions}
              />
            )}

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
              onClick={onOpenStatus}
              title="Status Screen (Enter)"
              className="hidden md:inline-flex p-1.5 rounded-lg bg-white/5 hover:bg-white/10 border border-white/10 text-slate-200 transition cursor-pointer"
            >
              <LayoutList className="w-3.5 h-3.5 text-[#55FF55]" />
            </button>

            <button
              type="button"
              onClick={onOpenHelp}
              title="Help & Story (F1)"
              className="hidden md:inline-flex p-1.5 rounded-lg bg-white/5 hover:bg-white/10 border border-white/10 text-slate-200 transition cursor-pointer"
            >
              <HelpCircle className="w-3.5 h-3.5 text-[#FFFF55]" />
            </button>

            <button
              type="button"
              onClick={onOpenPaddleWar}
              title="Play Paddle War Minigame"
              className="hidden lg:inline-flex p-1.5 rounded-lg bg-white/5 hover:bg-white/10 border border-white/10 text-slate-200 transition cursor-pointer"
            >
              <Gamepad className="w-3.5 h-3.5 text-[#55FFFF]" />
            </button>

            <button
              type="button"
              onClick={onOpenHighScores}
              title="High Scores"
              className="hidden lg:inline-flex p-1.5 rounded-lg bg-white/5 hover:bg-white/10 border border-white/10 text-slate-200 transition cursor-pointer"
            >
              <Trophy className="w-3.5 h-3.5 text-[#FFFF55]" />
            </button>

            <button
              type="button"
              onClick={onPlayIntro}
              title="Play Intro & Demo Loop"
              className="hidden lg:inline-flex p-1.5 rounded-lg bg-white/5 hover:bg-white/10 border border-white/10 text-slate-200 transition cursor-pointer"
            >
              <Sparkles className="w-3.5 h-3.5 text-[#FF55FF]" />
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

            <button
              type="button"
              onClick={onToggleExpanded}
              title="Minimize Toolbar"
              className="p-1.5 rounded-lg bg-white/5 hover:bg-white/10 border border-white/10 text-slate-300 transition cursor-pointer"
            >
              <ChevronUp className="w-3.5 h-3.5" />
            </button>
          </div>
        </div>
      )}
    </header>
  );
};
