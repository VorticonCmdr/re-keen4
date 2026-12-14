import React from 'react';
import { Monitor, Music, Palette, Volume2, X } from 'lucide-react';
import { PALETTE_PRESETS, type PalettePresetId } from '../formats/palette';
import type { AspectMode, AudioSettings, DisplaySettings, SfxMode } from './types';

interface DisplayAudioModalProps {
  open: boolean;
  display: DisplaySettings;
  audio: AudioSettings;
  songNames: string[];
  activeSong: number | null;
  onClose: () => void;
  onChangeDisplay: (next: DisplaySettings) => void;
  onChangeAudio: (next: AudioSettings) => void;
}

const ASPECT_OPTIONS: { id: AspectMode; label: string; desc: string }[] = [
  { id: 'auto', label: 'Auto Fit', desc: 'Crisp full-stage fit' },
  { id: 'widescreen16x9', label: '16:9 Wide', desc: '426x240 native pixel ratio' },
  { id: 'crt4x3', label: 'CRT 1.2x', desc: 'Authentic DOS 320x200 4:3' },
  { id: 'classic4x3', label: '4:3 Square', desc: 'Stretched 4:3 box' },
  { id: 'integer', label: 'Integer', desc: 'Exact pixel multiple' },
];

export const DisplayAudioModal: React.FC<DisplayAudioModalProps> = ({
  open,
  display,
  audio,
  songNames,
  activeSong,
  onClose,
  onChangeDisplay,
  onChangeAudio,
}) => {
  if (!open) return null;

  return (
    <div className="fixed inset-0 z-50 flex items-center justify-center p-4 bg-black/70 backdrop-blur-sm">
      <div className="w-full max-w-2xl rounded-2xl border border-white/12 bg-[#0E121B] shadow-2xl overflow-hidden">
        <div className="px-5 py-4 border-b border-white/10 flex items-center justify-between">
          <div className="flex items-center gap-2.5">
            <Monitor className="w-4 h-4 text-[#55FFFF]" />
            <h2 className="text-sm font-semibold text-white">Display, CRT & Audio Studio</h2>
          </div>
          <button
            type="button"
            onClick={onClose}
            className="p-1.5 rounded-lg hover:bg-white/10 text-slate-400 hover:text-white transition cursor-pointer"
          >
            <X className="w-4 h-4" />
          </button>
        </div>

        <div className="p-5 grid grid-cols-1 md:grid-cols-2 gap-6 max-h-[80vh] overflow-y-auto">
          {/* Display column */}
          <div className="space-y-4">
            <div className="text-xs font-mono uppercase tracking-wider text-slate-400 flex items-center gap-1.5">
              <Palette className="w-3.5 h-3.5 text-[#55FFFF]" />
              Video & Viewport
            </div>

            {/* Widescreen toggle */}
            <div className="rounded-xl border border-white/10 bg-[#141925] p-3 flex items-center justify-between">
              <div>
                <div className="text-xs font-medium text-white">16:9 Widescreen Canvas</div>
                <div className="text-[11px] text-slate-400">
                  {display.widescreen ? '426x240 expanded view' : '320x200 original DOS'}
                </div>
              </div>
              <button
                type="button"
                onClick={() => onChangeDisplay({ ...display, widescreen: !display.widescreen })}
                className={`px-3 py-1 rounded-lg text-xs font-mono font-semibold transition cursor-pointer ${
                  display.widescreen
                    ? 'bg-[#55FFFF]/20 text-[#55FFFF] border border-[#55FFFF]/45'
                    : 'bg-white/10 text-slate-300 border border-white/10'
                }`}
              >
                {display.widescreen ? '16:9 ON' : '4:3 DOS'}
              </button>
            </div>

            {/* Aspect scaling */}
            <div className="space-y-1.5">
              <label className="text-[11px] text-slate-400">Scaling Mode</label>
              <div className="grid grid-cols-2 gap-1.5">
                {ASPECT_OPTIONS.map((opt) => (
                  <button
                    key={opt.id}
                    type="button"
                    onClick={() => onChangeDisplay({ ...display, aspectMode: opt.id })}
                    className={`p-2 rounded-lg border text-left transition cursor-pointer ${
                      display.aspectMode === opt.id
                        ? 'border-[#55FFFF]/50 bg-[#55FFFF]/12 text-white'
                        : 'border-white/10 bg-black/25 text-slate-400 hover:text-white'
                    }`}
                  >
                    <div className="text-xs font-medium">{opt.label}</div>
                    <div className="text-[10px] opacity-75">{opt.desc}</div>
                  </button>
                ))}
              </div>
            </div>

            {/* CRT & Scorebox switches */}
            <div className="grid grid-cols-3 gap-2">
              {(
                [
                  { key: 'crtScanlines', label: 'Scanlines' },
                  { key: 'crtBezel', label: 'CRT Bezel' },
                  { key: 'showScorebox', label: 'Scorebox' },
                ] as const
              ).map((item) => {
                const active = display[item.key];
                return (
                  <button
                    key={item.key}
                    type="button"
                    onClick={() => onChangeDisplay({ ...display, [item.key]: !active })}
                    className={`px-2.5 py-2 rounded-lg border text-xs font-medium transition cursor-pointer ${
                      active
                        ? 'border-[#55FFFF]/45 bg-[#55FFFF]/15 text-[#55FFFF]'
                        : 'border-white/10 bg-black/25 text-slate-400 hover:text-white'
                    }`}
                  >
                    {item.label}
                  </button>
                );
              })}
            </div>

            {/* EGA Palette Preset */}
            <div className="space-y-1.5">
              <label className="text-[11px] text-slate-400">EGA / Phosphor Palette</label>
              <div className="space-y-1.5">
                {(Object.keys(PALETTE_PRESETS) as PalettePresetId[]).map((pid) => {
                  const preset = PALETTE_PRESETS[pid];
                  const active = display.palette === pid;
                  return (
                    <button
                      key={pid}
                      type="button"
                      onClick={() => onChangeDisplay({ ...display, palette: pid })}
                      className={`w-full px-3 py-2 rounded-lg border flex items-center justify-between transition cursor-pointer ${
                        active
                          ? 'border-[#55FFFF]/50 bg-[#55FFFF]/12 text-white'
                          : 'border-white/10 bg-black/25 text-slate-300 hover:border-white/25'
                      }`}
                    >
                      <span className="text-xs font-medium">{preset.label}</span>
                      <div className="flex items-center gap-0.5">
                        {[1, 2, 3, 4, 11, 14].map((c) => (
                          <span
                            key={c}
                            className="w-2.5 h-2.5 rounded-xs"
                            style={{ backgroundColor: preset.colorsHex[c] }}
                          />
                        ))}
                      </div>
                    </button>
                  );
                })}
              </div>
            </div>
          </div>

          {/* Audio column */}
          <div className="space-y-4">
            <div className="text-xs font-mono uppercase tracking-wider text-slate-400 flex items-center gap-1.5">
              <Volume2 className="w-3.5 h-3.5 text-[#FFFF55]" />
              Nuked-OPL3 & PC Speaker Mixer
            </div>

            {/* SFX Hardware Mode */}
            <div className="space-y-1.5">
              <label className="text-[11px] text-slate-400">SFX Hardware</label>
              <div className="grid grid-cols-3 gap-1.5">
                {(
                  [
                    { id: 'adlib', label: 'AdLib FM' },
                    { id: 'pc-speaker', label: 'PC Speaker' },
                    { id: 'off', label: 'SFX Off' },
                  ] as { id: SfxMode; label: string }[]
                ).map((m) => (
                  <button
                    key={m.id}
                    type="button"
                    onClick={() => onChangeAudio({ ...audio, sfxMode: m.id })}
                    className={`py-2 px-2 rounded-lg border text-xs font-medium transition cursor-pointer ${
                      audio.sfxMode === m.id
                        ? 'border-[#FFFF55]/50 bg-[#FFFF55]/15 text-[#FFFF55]'
                        : 'border-white/10 bg-black/25 text-slate-400 hover:text-white'
                    }`}
                  >
                    {m.label}
                  </button>
                ))}
              </div>
            </div>

            {/* Volume sliders */}
            <div className="rounded-xl border border-white/10 bg-[#141925] p-3.5 space-y-3">
              {[
                { key: 'masterVolume' as const, label: 'Master' },
                { key: 'musicVolume' as const, label: 'AdLib IMF Music' },
                { key: 'sfxVolume' as const, label: 'Sound Effects' },
              ].map((s) => (
                <div key={s.key} className="space-y-1">
                  <div className="flex justify-between text-xs">
                    <span className="text-slate-300">{s.label}</span>
                    <span className="font-mono text-[#55FFFF]">
                      {Math.round(audio[s.key] * 100)}%
                    </span>
                  </div>
                  <input
                    type="range"
                    min={0}
                    max={1}
                    step={0.01}
                    value={audio[s.key]}
                    onChange={(e) =>
                      onChangeAudio({ ...audio, [s.key]: parseFloat(e.target.value) })
                    }
                    className="w-full accent-[#55FFFF]"
                  />
                </div>
              ))}

              <div className="flex items-center justify-between pt-1">
                <span className="text-xs text-slate-300">Background Music</span>
                <button
                  type="button"
                  onClick={() => onChangeAudio({ ...audio, musicEnabled: !audio.musicEnabled })}
                  className={`px-2.5 py-1 rounded text-[11px] font-mono transition cursor-pointer ${
                    audio.musicEnabled
                      ? 'bg-[#55FF55]/20 text-[#55FF55] border border-[#55FF55]/40'
                      : 'bg-white/10 text-slate-400'
                  }`}
                >
                  {audio.musicEnabled ? 'ENABLED' : 'OFF'}
                </button>
              </div>
            </div>

            {/* IMF Jukebox override */}
            <div className="space-y-1.5">
              <div className="flex items-center justify-between">
                <span className="text-[11px] text-slate-400 flex items-center gap-1">
                  <Music className="w-3 h-3 text-[#FF55FF]" />
                  IMF Soundtrack Jukebox
                </span>
                {activeSong !== null && (
                  <span className="text-[10px] font-mono text-[#55FFFF]">
                    Playing #{activeSong + 1}
                  </span>
                )}
              </div>
              <div className="space-y-1">
                <button
                  type="button"
                  onClick={() => onChangeAudio({ ...audio, forceSong: -1 })}
                  className={`w-full px-2.5 py-1.5 rounded-lg border text-left text-xs transition cursor-pointer ${
                    audio.forceSong === -1
                      ? 'border-[#55FFFF]/45 bg-[#55FFFF]/12 text-[#55FFFF]'
                      : 'border-white/10 bg-black/25 text-slate-400 hover:text-white'
                  }`}
                >
                  Auto (Match Current Level)
                </button>
                {songNames.map((title, idx) => (
                  <button
                    key={title}
                    type="button"
                    onClick={() => onChangeAudio({ ...audio, forceSong: idx })}
                    className={`w-full px-2.5 py-1.5 rounded-lg border text-left text-xs flex items-center justify-between transition cursor-pointer ${
                      audio.forceSong === idx
                        ? 'border-[#FF55FF]/45 bg-[#FF55FF]/15 text-white'
                        : 'border-white/10 bg-black/25 text-slate-300 hover:border-white/25'
                    }`}
                  >
                    <span className="truncate">{title}</span>
                    <span className="font-mono text-[10px] text-slate-500">IMF {idx}</span>
                  </button>
                ))}
              </div>
            </div>
          </div>
        </div>
      </div>
    </div>
  );
};
