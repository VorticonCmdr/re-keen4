import React, { useEffect, useRef, useState } from 'react';
import { Gamepad2, Keyboard, Sparkles, X } from 'lucide-react';
import {
  CLASSIC_BINDINGS,
  RESERVED_UI_CODES,
  SUPPORTED_KEY_CODES,
  WASD_BINDINGS,
  prettyCode,
  type AssistSettings,
  type KeyBindings,
} from './types';

interface ControlsModalProps {
  open: boolean;
  bindings: KeyBindings;
  assist: AssistSettings;
  touchEnabled: boolean;
  gamepadConnected: boolean;
  onClose: () => void;
  onChangeBindings: (next: KeyBindings) => void;
  onChangeAssist: (next: AssistSettings) => void;
  onToggleTouch: (enabled: boolean) => void;
  /** Reports whether the dialog is waiting for a key to rebind (GameApp owns keyboard capture). */
  onListeningChange?: (listening: boolean) => void;
}

const ACTION_ROWS: { key: keyof KeyBindings; label: string }[] = [
  { key: 'left', label: 'Move Left' },
  { key: 'right', label: 'Move Right' },
  { key: 'up', label: 'Up / Climb / Door' },
  { key: 'down', label: 'Down / Duck / Drop' },
  { key: 'jump', label: 'Jump' },
  { key: 'pogo', label: 'Pogo Stick' },
  { key: 'fire', label: 'Neural Stunner' },
  { key: 'rewind', label: 'Hold to Rewind' },
  { key: 'pause', label: 'Pause Menu' },
];

export const ControlsModal: React.FC<ControlsModalProps> = ({
  open,
  bindings,
  assist,
  touchEnabled,
  gamepadConnected,
  onClose,
  onChangeBindings,
  onChangeAssist,
  onToggleTouch,
  onListeningChange,
}) => {
  const [listening, setListening] = useState<keyof KeyBindings | null>(null);
  const [notice, setNotice] = useState<string | null>(null);

  // Latest props for the key listener, so it is not re-registered on every parent render.
  const bindingsRef = useRef(bindings);
  const onChangeBindingsRef = useRef(onChangeBindings);
  useEffect(() => {
    bindingsRef.current = bindings;
    onChangeBindingsRef.current = onChangeBindings;
  });

  // Closing the dialog cancels any pending rebind and clears messages.
  useEffect(() => {
    if (!open) {
      setListening(null);
      setNotice(null);
    }
  }, [open]);

  useEffect(() => {
    onListeningChange?.(listening !== null);
  }, [listening, onListeningChange]);

  useEffect(() => {
    if (!open || !listening) return;
    const action = listening;
    const handler = (e: KeyboardEvent) => {
      e.preventDefault();
      e.stopPropagation();
      if (e.repeat) return;
      const code = e.code;
      // Drop focus from the "Press any key..." button so the keyup of Space/Enter
      // cannot click it again and restart listening.
      const finish = () => {
        if (document.activeElement instanceof HTMLElement) document.activeElement.blur();
        setListening(null);
      };
      if (code === 'Escape' && action !== 'pause') {
        finish();
        return;
      }
      if (RESERVED_UI_CODES.has(code)) {
        setNotice(`${prettyCode(code)} is reserved for a player shortcut. Press another key.`);
        return;
      }
      if (!SUPPORTED_KEY_CODES.has(code)) {
        setNotice(
          `${code || e.key || 'That key'} is not supported by the engine. Press another key.`,
        );
        return;
      }
      const current = bindingsRef.current;
      const next: KeyBindings = { ...current, [action]: code };
      const clash = ACTION_ROWS.find((r) => r.key !== action && current[r.key] === code);
      if (clash) {
        // Same key on two actions: swap, so every action keeps exactly one key.
        next[clash.key] = current[action];
        setNotice(
          `${prettyCode(code)} was used by "${clash.label}"; swapped, it now uses ${prettyCode(current[action])}.`,
        );
      } else {
        setNotice(null);
      }
      onChangeBindingsRef.current(next);
      finish();
    };
    window.addEventListener('keydown', handler, { capture: true });
    return () => window.removeEventListener('keydown', handler, { capture: true });
  }, [open, listening]);

  if (!open) return null;

  return (
    <div className="fixed inset-0 z-50 flex items-center justify-center p-4 bg-black/70 backdrop-blur-sm">
      <div className="w-full max-w-xl rounded-2xl border border-white/12 bg-[#0E121B] shadow-2xl overflow-hidden">
        <div className="px-5 py-4 border-b border-white/10 flex items-center justify-between">
          <div className="flex items-center gap-2.5">
            <Keyboard className="w-4 h-4 text-[#55FFFF]" />
            <h2 className="text-sm font-semibold text-white">Controls, Assist & Gamepad</h2>
          </div>
          <button
            type="button"
            onClick={onClose}
            className="p-1.5 rounded-lg hover:bg-white/10 text-slate-400 hover:text-white transition cursor-pointer"
          >
            <X className="w-4 h-4" />
          </button>
        </div>

        <div className="p-5 space-y-5 max-h-[80vh] overflow-y-auto">
          {/* Quick Presets */}
          <div className="flex flex-wrap items-center justify-between gap-2">
            <div className="flex items-center gap-2">
              <button
                type="button"
                onClick={() => {
                  setListening(null);
                  setNotice(null);
                  onChangeBindings(CLASSIC_BINDINGS);
                }}
                className="px-3 py-1.5 rounded-lg border border-white/12 bg-white/5 hover:bg-white/10 text-xs font-medium text-white transition cursor-pointer"
              >
                Classic DOS (Arrows + Ctrl/Alt/Space)
              </button>
              <button
                type="button"
                onClick={() => {
                  setListening(null);
                  setNotice(null);
                  onChangeBindings(WASD_BINDINGS);
                }}
                className="px-3 py-1.5 rounded-lg border border-[#55FFFF]/35 bg-[#55FFFF]/10 hover:bg-[#55FFFF]/20 text-xs font-medium text-[#55FFFF] transition cursor-pointer"
              >
                Modern WASD (WASD + J/K/L)
              </button>
            </div>

            <div
              className={`inline-flex items-center gap-1.5 px-2.5 py-1 rounded-full text-[11px] font-mono border ${
                gamepadConnected
                  ? 'border-[#55FF55]/45 bg-[#55FF55]/15 text-[#55FF55]'
                  : 'border-white/10 bg-black/30 text-slate-400'
              }`}
            >
              <Gamepad2 className="w-3.5 h-3.5" />
              {gamepadConnected ? 'Gamepad Connected' : 'Gamepad Auto-Detect Ready'}
            </div>
          </div>

          {/* Remap table */}
          <div className="rounded-xl border border-white/10 bg-[#141925] divide-y divide-white/8">
            {ACTION_ROWS.map((row) => {
              const isListening = listening === row.key;
              return (
                <div
                  key={row.key}
                  className="px-3.5 py-2.5 flex items-center justify-between gap-3"
                >
                  <span className="text-xs text-slate-200">{row.label}</span>
                  <button
                    type="button"
                    onClick={() => {
                      setNotice(null);
                      setListening(isListening ? null : row.key);
                    }}
                    className={`px-3 py-1 rounded-lg font-mono text-xs border transition cursor-pointer ${
                      isListening
                        ? 'border-[#FFFF55] bg-[#FFFF55]/20 text-[#FFFF55] animate-pulse'
                        : 'border-white/12 bg-black/40 text-[#55FFFF] hover:border-white/30'
                    }`}
                  >
                    {isListening ? 'Press any key...' : prettyCode(bindings[row.key])}
                  </button>
                </div>
              );
            })}
          </div>

          {notice && (
            <div className="rounded-lg border border-[#FFFF55]/35 bg-[#FFFF55]/10 px-3.5 py-2 text-[11px] text-[#FFFF55]">
              {notice}
            </div>
          )}

          {/* Modern Assist & Touch */}
          <div className="space-y-2">
            <div className="text-xs font-mono uppercase tracking-wider text-slate-400 flex items-center gap-1.5">
              <Sparkles className="w-3.5 h-3.5 text-[#FFFF55]" />
              Modern Feel & Accessibility
            </div>
            <div className="grid grid-cols-1 sm:grid-cols-3 gap-2">
              <button
                type="button"
                onClick={() => onChangeAssist({ ...assist, coyoteTime: !assist.coyoteTime })}
                className={`p-3 rounded-xl border text-left transition cursor-pointer ${
                  assist.coyoteTime
                    ? 'border-[#55FF55]/45 bg-[#55FF55]/12 text-white'
                    : 'border-white/10 bg-black/25 text-slate-400'
                }`}
              >
                <div className="text-xs font-semibold">Coyote Time</div>
                <div className="text-[10px] opacity-80 mt-0.5">
                  100ms grace window off ledges
                </div>
              </button>

              <button
                type="button"
                onClick={() => onChangeAssist({ ...assist, jumpBuffer: !assist.jumpBuffer })}
                className={`p-3 rounded-xl border text-left transition cursor-pointer ${
                  assist.jumpBuffer
                    ? 'border-[#55FF55]/45 bg-[#55FF55]/12 text-white'
                    : 'border-white/10 bg-black/25 text-slate-400'
                }`}
              >
                <div className="text-xs font-semibold">Jump Buffer</div>
                <div className="text-[10px] opacity-80 mt-0.5">
                  Queues early pre-landing jump
                </div>
              </button>

              <button
                type="button"
                onClick={() => onToggleTouch(!touchEnabled)}
                className={`p-3 rounded-xl border text-left transition cursor-pointer ${
                  touchEnabled
                    ? 'border-[#55FFFF]/45 bg-[#55FFFF]/12 text-white'
                    : 'border-white/10 bg-black/25 text-slate-400'
                }`}
              >
                <div className="text-xs font-semibold">Touch Overlay</div>
                <div className="text-[10px] opacity-80 mt-0.5">
                  On-screen D-Pad + Buttons
                </div>
              </button>
            </div>
          </div>

          <div className="rounded-lg border border-white/8 bg-black/30 px-3.5 py-2.5 text-[11px] text-slate-400">
            F2 (EGA / HD; Shift+F2 split view), F3, F5, F9 and F11 are reserved for player
            shortcuts. P, L, M and . only act as shortcuts while they are not bound to a game
            action.
          </div>

          <div className="rounded-lg border border-white/8 bg-black/30 px-3.5 py-2.5 text-[11px] text-slate-400">
            Gamepad mapping: D-Pad / Left Stick = Move • A/Cross = Jump • B/X = Pogo • Y/RT = Shoot • LT/Select = Rewind • Start = Pause
          </div>
        </div>
      </div>
    </div>
  );
};
