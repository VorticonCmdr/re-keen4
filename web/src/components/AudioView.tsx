import React, { useEffect, useMemo, useRef, useState } from 'react';
import {
  Activity,
  Download,
  Map as MapIcon,
  Music,
  Pause,
  Play,
  Radio,
  Repeat,
  Search,
  Speaker,
  Volume2,
} from 'lucide-react';
import type { Keen4Archive } from '../formats/loader';
import { SFX_NAMES, type AdLibSoundAsset } from '../formats/audio';
import { OFFICIAL_SONG_NAMES } from '../formats/strings';
import { downloadWav } from '../formats/export';
import { audioEngine, useAudioEngine } from '../audio/audioEngine';
import { synthesizeAdLibSfx, synthesizeImfMusic } from '../audio/opl2Synth';
import { pcSampleByteToHz, synthesizePcSpeakerSfx, type PcSpeakerTimbre } from '../audio/pcSpeakerSynth';

interface AudioViewProps {
  archive: Keen4Archive;
  onOpenMap: (mapIndex: number) => void;
}

type AudioMode = 'music' | 'sfx';

const NOTE_NAMES = ['C', 'C#', 'D', 'D#', 'E', 'F', 'F#', 'G', 'G#', 'A', 'A#', 'B'];
function hzToNoteName(hz: number): string {
  if (hz <= 15) return '—';
  const midi = Math.round(69 + 12 * Math.log2(hz / 440));
  const note = NOTE_NAMES[((midi % 12) + 12) % 12];
  const oct = Math.floor(midi / 12) - 1;
  return `${note}${oct}`;
}

function formatTime(sec: number): string {
  const m = Math.floor(sec / 60);
  const s = Math.floor(sec % 60);
  const ms = Math.floor((sec % 1) * 10);
  if (m > 0) return `${m}:${String(s).padStart(2, '0')}`;
  return `${s}.${ms}s`;
}

function AdsrSvg({ inst }: { inst: AdLibSoundAsset['inst'] }) {
  const renderCurve = (attackByte: number, susByte: number) => {
    const ar = (attackByte >> 4) & 0x0f;
    const dr = attackByte & 0x0f;
    const sl = (susByte >> 4) & 0x0f;
    const rr = susByte & 0x0f;
    const ax = Math.max(4, (15 - ar) * 3.2);
    const dx = ax + Math.max(6, (15 - dr) * 3.5);
    const sy = 4 + (sl / 15) * 44;
    const rx = Math.min(180, dx + 26 + (15 - rr) * 3);
    return `M 2 50 L ${ax.toFixed(1)} 4 L ${dx.toFixed(1)} ${sy.toFixed(1)} L ${(dx + 22).toFixed(1)} ${sy.toFixed(1)} L ${rx.toFixed(1)} 50`;
  };

  return (
    <svg viewBox="0 0 184 54" className="w-full h-16 rounded bg-black/50 border border-white/10">
      <line x1="0" y1="27" x2="184" y2="27" stroke="rgba(255,255,255,0.06)" strokeWidth="1" />
      <path
        d={renderCurve(inst.mAttack, inst.mSus)}
        fill="none"
        stroke="#FF55FF"
        strokeWidth="1.75"
      />
      <path
        d={renderCurve(inst.cAttack, inst.cSus)}
        fill="none"
        stroke="#55FFFF"
        strokeWidth="1.75"
      />
    </svg>
  );
}

export const AudioView: React.FC<AudioViewProps> = ({ archive, onOpenMap }) => {
  const audioSnap = useAudioEngine();
  const [mode, setMode] = useState<AudioMode>('music');
  const [selectedSongIdx, setSelectedSongIdx] = useState(0);
  const [selectedSfxIdx, setSelectedSfxIdx] = useState(2); // Jump default
  const [sfxQuery, setSfxQuery] = useState('');
  const [pcTimbre, setPcTimbre] = useState<PcSpeakerTimbre>('chassis');
  const scopeCanvasRef = useRef<HTMLCanvasElement>(null);

  // Cache rendered IMF tracks cleanly on demand
  const imfCacheRef = useRef<Map<number, ReturnType<typeof synthesizeImfMusic>>>(new Map());
  const getRenderedSong = (idx: number) => {
    const hit = imfCacheRef.current.get(idx);
    if (hit) return hit;
    const tr = archive.audio.musicTracks[idx];
    const res = synthesizeImfMusic(tr.commands, tr.totalTicks);
    imfCacheRef.current.set(idx, res);
    return res;
  };

  const playSong = (idx: number) => {
    const tr = archive.audio.musicTracks[idx];
    const res = getRenderedSong(idx);
    const meta = OFFICIAL_SONG_NAMES[idx];
    setSelectedSongIdx(idx);
    audioEngine.playTrack(
      {
        id: `imf-${idx}`,
        title: meta?.title ?? `Track ${idx}`,
        subtitle: `IMF Track #${idx} • Chunk ${tr.chunkId} • 560 Hz AdLib OPL2`,
        kind: 'imf',
        chunkId: tr.chunkId,
        duration: res.duration,
        sampleRate: res.sampleRate,
        samples: res.samples,
        telemetry: res.telemetry,
      },
      { loop: true },
    );
  };

  const playAdLibSfx = (idx: number) => {
    const sfx = archive.audio.adLibSounds[idx];
    const res = synthesizeAdLibSfx(sfx);
    setSelectedSfxIdx(idx);
    audioEngine.playTrack(
      {
        id: `adlib-sfx-${idx}`,
        title: `${SFX_NAMES[idx] ?? `SFX ${idx}`} (AdLib OPL2)`,
        subtitle: `Chunk ${sfx.chunkId} • Priority ${sfx.priority} • 140 Hz`,
        kind: 'adlib-sfx',
        chunkId: sfx.chunkId,
        duration: res.duration,
        sampleRate: res.sampleRate,
        samples: res.samples,
        telemetry: res.telemetry,
      },
      { loop: false },
    );
  };

  const playPcSfx = (idx: number) => {
    const sfx = archive.audio.pcSounds[idx];
    const res = synthesizePcSpeakerSfx(sfx.data, pcTimbre);
    setSelectedSfxIdx(idx);
    audioEngine.playTrack(
      {
        id: `pc-sfx-${idx}`,
        title: `${SFX_NAMES[idx] ?? `SFX ${idx}`} (PC Speaker)`,
        subtitle: `Chunk ${sfx.chunkId} • ${pcTimbre === 'chassis' ? 'IBM Chassis' : 'Raw Square'} • 140 Hz`,
        kind: pcTimbre === 'chassis' ? 'pc-chassis' : 'pc-raw',
        chunkId: sfx.chunkId,
        duration: res.duration,
        sampleRate: res.sampleRate,
        samples: res.samples,
      },
      { loop: false },
    );
  };

  // Keyboard shortcuts for A/B compare in SFX mode
  useEffect(() => {
    if (mode !== 'sfx') return;
    const onKey = (e: KeyboardEvent) => {
      if (e.target instanceof HTMLInputElement || e.target instanceof HTMLTextAreaElement) return;
      if (e.key.toLowerCase() === 'a') playAdLibSfx(selectedSfxIdx);
      if (e.key.toLowerCase() === 'p') playPcSfx(selectedSfxIdx);
    };
    window.addEventListener('keydown', onKey);
    return () => window.removeEventListener('keydown', onKey);
  });

  // Live Oscilloscope rendering
  useEffect(() => {
    let raf = 0;
    const buf = new Float32Array(1024);
    const draw = () => {
      const c = scopeCanvasRef.current;
      if (c) {
        const ctx = c.getContext('2d');
        if (ctx) {
          const w = c.width;
          const h = c.height;
          ctx.fillStyle = '#07090D';
          ctx.fillRect(0, 0, w, h);

          ctx.strokeStyle = 'rgba(255,255,255,0.06)';
          ctx.lineWidth = 1;
          ctx.beginPath();
          ctx.moveTo(0, h / 2);
          ctx.lineTo(w, h / 2);
          ctx.stroke();

          const active = audioEngine.getAnalyserWaveform(buf);
          ctx.strokeStyle = active ? '#55FFFF' : 'rgba(85,255,255,0.28)';
          ctx.lineWidth = 2;
          ctx.beginPath();
          for (let i = 0; i < buf.length; i++) {
            const x = (i / (buf.length - 1)) * w;
            const y = h / 2 - (active ? buf[i] : 0) * (h * 0.42);
            if (i === 0) ctx.moveTo(x, y);
            else ctx.lineTo(x, y);
          }
          ctx.stroke();
        }
      }
      raf = requestAnimationFrame(draw);
    };
    raf = requestAnimationFrame(draw);
    return () => cancelAnimationFrame(raf);
  }, []);

  const songLevels = useMemo(() => {
    const mapBySong = new Map<number, { index: number; name: string }[]>();
    for (let i = 0; i < 6; i++) mapBySong.set(i, []);
    archive.strings.levels.forEach((lvl) => {
      if (lvl.songIndex >= 0 && mapBySong.has(lvl.songIndex)) {
        mapBySong.get(lvl.songIndex)!.push({ index: lvl.mapIndex, name: lvl.name });
      }
    });
    return mapBySong;
  }, [archive]);

  const filteredSfx = useMemo(() => {
    return archive.audio.adLibSounds
      .map((al, i) => ({
        index: i,
        name: SFX_NAMES[i] ?? `Sound #${i}`,
        al,
        pc: archive.audio.pcSounds[i],
      }))
      .filter((item) => {
        if (!sfxQuery.trim()) return true;
        const q = sfxQuery.toLowerCase();
        return (
          item.name.toLowerCase().includes(q) ||
          String(item.index).includes(q) ||
          String(item.al.chunkId).includes(q)
        );
      });
  }, [archive, sfxQuery]);

  const activeOplChannels = audioEngine.getOplTelemetryAt(audioSnap.currentTime);
  const selectedAdLib = archive.audio.adLibSounds[selectedSfxIdx];
  const selectedPc = archive.audio.pcSounds[selectedSfxIdx];

  return (
    <div className="h-full flex flex-col overflow-hidden">
      {/* Top Sub-Mode Bar */}
      <div className="px-4 py-2.5 border-b border-white/10 bg-[#11141C] flex flex-wrap items-center justify-between gap-3">
        <div className="flex items-center gap-1 bg-black/40 p-1 rounded-lg border border-white/10">
          <button
            type="button"
            onClick={() => setMode('music')}
            className={`px-3 py-1.5 rounded text-xs font-semibold flex items-center gap-1.5 transition ${
              mode === 'music'
                ? 'bg-[#FFFF55]/20 text-[#FFFF55] border border-[#FFFF55]/45'
                : 'text-slate-400 hover:text-white'
            }`}
          >
            <Music className="w-3.5 h-3.5" />
            AdLib IMF Music (6)
          </button>
          <button
            type="button"
            onClick={() => setMode('sfx')}
            className={`px-3 py-1.5 rounded text-xs font-semibold flex items-center gap-1.5 transition ${
              mode === 'sfx'
                ? 'bg-[#55FFFF]/20 text-[#55FFFF] border border-[#55FFFF]/45'
                : 'text-slate-400 hover:text-white'
            }`}
          >
            <Volume2 className="w-3.5 h-3.5" />
            SFX A/B Comparator (52 Paired)
          </button>
        </div>

        <div className="flex items-center gap-2 text-xs">
          <span className="text-slate-400">PC Speaker Timbre:</span>
          <div className="flex items-center bg-black/40 p-0.5 rounded border border-white/10">
            <button
              type="button"
              onClick={() => setPcTimbre('chassis')}
              className={`px-2 py-1 rounded text-[11px] font-medium ${
                pcTimbre === 'chassis' ? 'bg-[#55FF55]/20 text-[#55FF55]' : 'text-slate-400'
              }`}
            >
              IBM Chassis Cone
            </button>
            <button
              type="button"
              onClick={() => setPcTimbre('raw')}
              className={`px-2 py-1 rounded text-[11px] font-medium ${
                pcTimbre === 'raw' ? 'bg-[#55FFFF]/20 text-[#55FFFF]' : 'text-slate-400'
              }`}
            >
              Raw Square
            </button>
          </div>
        </div>
      </div>

      {/* Main Content */}
      <div className="flex-1 flex overflow-hidden">
        {/* Left / Main Selector */}
        <div className="flex-1 overflow-y-auto p-4 space-y-4 min-w-0">
          {mode === 'music' ? (
            <div className="grid grid-cols-1 xl:grid-cols-2 gap-3">
              {archive.audio.musicTracks.map((tr) => {
                const info = OFFICIAL_SONG_NAMES[tr.index];
                const isSelected = selectedSongIdx === tr.index;
                const isCurrent = audioSnap.track?.id === `imf-${tr.index}`;
                const usedIn = songLevels.get(tr.index) ?? [];
                return (
                  <div
                    key={tr.index}
                    onClick={() => setSelectedSongIdx(tr.index)}
                    className={`rounded-xl border p-4 transition cursor-pointer ${
                      isCurrent || isSelected
                        ? 'bg-[#171B26] border-[#FFFF55]/50'
                        : 'bg-[#11141C] border-white/10 hover:border-white/25'
                    }`}
                  >
                    <div className="flex items-start justify-between gap-3">
                      <div className="min-w-0">
                        <div className="flex items-center gap-2">
                          <span className="text-[11px] font-mono px-1.5 py-0.5 rounded bg-[#FFFF55]/15 text-[#FFFF55]">
                            TRACK {tr.index}
                          </span>
                          <span className="text-[11px] font-mono text-slate-400">
                            Chunk #{tr.chunkId} • {tr.commands.length} OPL cmds
                          </span>
                        </div>
                        <h3 className="text-sm font-semibold text-white mt-1.5 truncate">
                          {info?.title ?? `Track ${tr.index}`}
                        </h3>
                        <p className="text-xs text-slate-400">
                          {info?.composer} • Duration {tr.durationSec.toFixed(1)}s @ 560 Hz
                        </p>
                      </div>

                      <div className="flex items-center gap-1.5 shrink-0">
                        <button
                          type="button"
                          onClick={(e) => {
                            e.stopPropagation();
                            if (isCurrent) audioEngine.togglePlayPause();
                            else playSong(tr.index);
                          }}
                          className="p-2.5 rounded-lg bg-[#FFFF55] text-[#0B0D12] hover:brightness-110 transition"
                          title={isCurrent && audioSnap.isPlaying ? 'Pause' : 'Play IMF Track'}
                        >
                          {isCurrent && audioSnap.isPlaying ? (
                            <Pause className="w-4 h-4" />
                          ) : (
                            <Play className="w-4 h-4" />
                          )}
                        </button>
                        <button
                          type="button"
                          onClick={(e) => {
                            e.stopPropagation();
                            const res = getRenderedSong(tr.index);
                            downloadWav(res.samples, res.sampleRate, `keen4_music_${tr.index}.wav`);
                          }}
                          className="p-2.5 rounded-lg bg-white/5 border border-white/10 text-slate-300 hover:text-white"
                          title="Export WAV"
                        >
                          <Download className="w-4 h-4" />
                        </button>
                      </div>
                    </div>

                    {usedIn.length > 0 && (
                      <div className="flex flex-wrap gap-1.5 mt-3 pt-2.5 border-t border-white/5">
                        {usedIn.map((lvl) => (
                          <button
                            key={lvl.index}
                            type="button"
                            onClick={(e) => {
                              e.stopPropagation();
                              onOpenMap(lvl.index);
                            }}
                            className="inline-flex items-center gap-1 px-2 py-0.5 rounded bg-black/40 border border-white/10 hover:border-[#55FFFF]/50 text-[10px] font-mono text-slate-300 hover:text-[#55FFFF]"
                          >
                            <MapIcon className="w-2.5 h-2.5" />
                            {lvl.name}
                          </button>
                        ))}
                      </div>
                    )}
                  </div>
                );
              })}
            </div>
          ) : (
            <div className="space-y-3">
              <div className="flex flex-wrap items-center justify-between gap-2">
                <div className="relative flex-1 min-w-[220px] max-w-sm">
                  <Search className="w-3.5 h-3.5 text-slate-500 absolute left-2.5 top-2.5" />
                  <input
                    type="text"
                    value={sfxQuery}
                    onChange={(e) => setSfxQuery(e.target.value)}
                    placeholder="Filter sound name or #index..."
                    className="w-full pl-8 pr-3 py-1.5 rounded-lg bg-[#11141C] border border-white/10 text-xs text-white placeholder:text-slate-500 focus:outline-none focus:border-[#55FFFF]/60"
                  />
                </div>
                <div className="text-[11px] font-mono text-slate-400">
                  Tip: Press <kbd className="px-1.5 py-0.5 rounded bg-white/10 text-white">A</kbd> for AdLib or{' '}
                  <kbd className="px-1.5 py-0.5 rounded bg-white/10 text-white">P</kbd> for PC Speaker
                </div>
              </div>

              <div className="rounded-xl border border-white/10 bg-[#11141C] divide-y divide-white/5">
                {filteredSfx.map((item) => {
                  const selected = selectedSfxIdx === item.index;
                  return (
                    <div
                      key={item.index}
                      onClick={() => setSelectedSfxIdx(item.index)}
                      className={`px-3 py-2 flex items-center justify-between gap-3 cursor-pointer transition ${
                        selected ? 'bg-[#55FFFF]/10' : 'hover:bg-white/[0.03]'
                      }`}
                    >
                      <div className="flex items-center gap-3 min-w-0">
                        <span className="w-8 text-xs font-mono text-slate-400">
                          #{String(item.index).padStart(2, '0')}
                        </span>
                        <div className="min-w-0">
                          <div className="text-xs font-semibold text-white truncate">{item.name}</div>
                          <div className="text-[10px] font-mono text-slate-500">
                            Prio {item.al.priority} • {Math.round(item.al.durationSec * 1000)} ms • Oct{' '}
                            {item.al.block}
                          </div>
                        </div>
                      </div>

                      <div className="flex items-center gap-1.5 shrink-0">
                        <button
                          type="button"
                          onClick={(e) => {
                            e.stopPropagation();
                            playAdLibSfx(item.index);
                          }}
                          className="px-2.5 py-1 rounded bg-[#FF55FF]/15 border border-[#FF55FF]/40 text-[#FF55FF] hover:bg-[#FF55FF]/25 text-[11px] font-mono flex items-center gap-1"
                        >
                          <Radio className="w-3 h-3" /> AdLib
                        </button>
                        <button
                          type="button"
                          onClick={(e) => {
                            e.stopPropagation();
                            playPcSfx(item.index);
                          }}
                          className="px-2.5 py-1 rounded bg-[#55FF55]/15 border border-[#55FF55]/40 text-[#55FF55] hover:bg-[#55FF55]/25 text-[11px] font-mono flex items-center gap-1"
                        >
                          <Speaker className="w-3 h-3" /> PC
                        </button>
                      </div>
                    </div>
                  );
                })}
              </div>
            </div>
          )}
        </div>

        {/* Right Live Synthesizer & Inspector */}
        <aside className="w-96 shrink-0 border-l border-white/10 bg-[#11141C] p-3.5 space-y-3 overflow-y-auto">
          {/* Oscilloscope & Transport */}
          <div className="rounded-xl border border-white/10 bg-[#171B26] p-3 space-y-2.5">
            <div className="flex items-center justify-between">
              <span className="text-xs font-semibold text-white flex items-center gap-1.5">
                <Activity className="w-3.5 h-3.5 text-[#55FFFF]" />
                Live Output Oscilloscope
              </span>
              <span className="text-[10px] font-mono text-slate-400">
                {formatTime(audioSnap.currentTime)} / {formatTime(audioSnap.duration)}
              </span>
            </div>

            <canvas
              ref={scopeCanvasRef}
              width={320}
              height={76}
              className="w-full h-20 rounded-lg border border-white/10 block"
            />

            <div className="flex items-center gap-2">
              <button
                type="button"
                disabled={!audioSnap.track}
                onClick={() => audioEngine.togglePlayPause()}
                className="p-2 rounded-lg bg-[#55FFFF]/20 border border-[#55FFFF]/40 text-[#55FFFF] disabled:opacity-30"
              >
                {audioSnap.isPlaying ? <Pause className="w-3.5 h-3.5" /> : <Play className="w-3.5 h-3.5" />}
              </button>
              <input
                type="range"
                min={0}
                max={Math.max(0.01, audioSnap.duration)}
                step={0.05}
                value={audioSnap.currentTime}
                disabled={!audioSnap.track}
                onChange={(e) => audioEngine.seek(Number(e.target.value))}
                className="flex-1 accent-[#55FFFF]"
              />
              <button
                type="button"
                onClick={() => audioEngine.setLoop(!audioSnap.loop)}
                className={`p-2 rounded-lg border ${
                  audioSnap.loop
                    ? 'bg-[#FFFF55]/15 border-[#FFFF55]/45 text-[#FFFF55]'
                    : 'bg-black/30 border-white/10 text-slate-400'
                }`}
                title="Loop"
              >
                <Repeat className="w-3.5 h-3.5" />
              </button>
            </div>
          </div>

          {/* 9-Channel OPL2 Live Telemetry */}
          <div className="rounded-xl border border-white/10 bg-[#171B26] p-3 space-y-2">
            <div className="flex items-center justify-between">
              <span className="text-xs font-semibold text-white">9-Channel YM3812 OPL2 Meter</span>
              <span className="text-[10px] font-mono text-slate-400">49,716 Hz</span>
            </div>
            <div className="space-y-1">
              {Array.from({ length: 9 }, (_, ch) => {
                const st = activeOplChannels?.[ch];
                const on = Boolean(st?.keyOn && audioSnap.isPlaying);
                const pct = on ? Math.min(100, Math.max(12, Math.log2(Math.max(30, st!.freqHz) / 30) * 16)) : 0;
                return (
                  <div key={ch} className="flex items-center gap-2 text-[10px] font-mono">
                    <span className="w-7 text-slate-400">CH{ch}</span>
                    <span
                      className={`w-2 h-2 rounded-full ${
                        on ? 'bg-[#55FF55] shadow-[0_0_6px_#55FF55]' : 'bg-slate-700'
                      }`}
                    />
                    <div className="flex-1 h-2.5 rounded bg-black/50 overflow-hidden border border-white/5">
                      <div
                        className="h-full bg-gradient-to-r from-[#55FFFF] to-[#FF55FF] transition-all duration-75"
                        style={{ width: `${pct}%` }}
                      />
                    </div>
                    <span className="w-16 text-right text-slate-300">
                      {on && st ? `${hzToNoteName(st.freqHz)} ${Math.round(st.freqHz)}` : '—'}
                    </span>
                  </div>
                );
              })}
            </div>
          </div>

          {/* Selected SFX Deep Inspector */}
          {selectedAdLib && selectedPc && (
            <div className="rounded-xl border border-white/10 bg-[#171B26] p-3 space-y-2.5">
              <div className="flex items-center justify-between">
                <span className="text-xs font-semibold text-white">
                  SFX #{selectedSfxIdx}: {SFX_NAMES[selectedSfxIdx]}
                </span>
              </div>

              <AdsrSvg inst={selectedAdLib.inst} />

              <div className="flex items-center justify-between text-[10px] font-mono">
                <span className="text-[#FF55FF]">— Modulator ADSR</span>
                <span className="text-[#55FFFF]">— Carrier ADSR</span>
              </div>

              {/* Frequency contour comparison */}
              <svg viewBox="0 0 184 44" className="w-full h-12 rounded bg-black/50 border border-white/10">
                {(() => {
                  const pts = Array.from(selectedPc.data)
                    .slice(0, 120)
                    .map((b, i, arr) => {
                      const hz = pcSampleByteToHz(b);
                      const x = arr.length > 1 ? (i / (arr.length - 1)) * 180 + 2 : 2;
                      const y = hz === 0 ? 40 : 40 - Math.min(36, Math.log2(Math.max(40, hz) / 40) * 6.5);
                      return `${x.toFixed(1)},${y.toFixed(1)}`;
                    })
                    .join(' ');
                  return <polyline fill="none" stroke="#55FF55" strokeWidth="1.4" points={pts} />;
                })()}
              </svg>

              <div className="grid grid-cols-2 gap-1.5 text-[10px] font-mono text-slate-300">
                <div className="bg-black/30 rounded px-2 py-1">
                  mChar/Scale: {selectedAdLib.inst.mChar.toString(16)} /{' '}
                  {selectedAdLib.inst.mScale.toString(16)}
                </div>
                <div className="bg-black/30 rounded px-2 py-1">
                  cChar/Scale: {selectedAdLib.inst.cChar.toString(16)} /{' '}
                  {selectedAdLib.inst.cScale.toString(16)}
                </div>
                <div className="bg-black/30 rounded px-2 py-1">
                  Wave M/C: {selectedAdLib.inst.mWave & 3} / {selectedAdLib.inst.cWave & 3}
                </div>
                <div className="bg-black/30 rounded px-2 py-1">Block: {selectedAdLib.block}</div>
              </div>

              <div className="grid grid-cols-2 gap-2 pt-1">
                <button
                  type="button"
                  onClick={() => {
                    const res = synthesizeAdLibSfx(selectedAdLib);
                    downloadWav(res.samples, res.sampleRate, `keen4_sfx_${selectedSfxIdx}_adlib.wav`);
                  }}
                  className="py-1.5 rounded bg-[#FF55FF]/15 border border-[#FF55FF]/40 text-[#FF55FF] text-[11px] font-medium flex items-center justify-center gap-1"
                >
                  <Download className="w-3 h-3" /> AdLib WAV
                </button>
                <button
                  type="button"
                  onClick={() => {
                    const res = synthesizePcSpeakerSfx(selectedPc.data, pcTimbre);
                    downloadWav(res.samples, res.sampleRate, `keen4_sfx_${selectedSfxIdx}_pc.wav`);
                  }}
                  className="py-1.5 rounded bg-[#55FF55]/15 border border-[#55FF55]/40 text-[#55FF55] text-[11px] font-medium flex items-center justify-center gap-1"
                >
                  <Download className="w-3 h-3" /> PC WAV
                </button>
              </div>
            </div>
          )}
        </aside>
      </div>
    </div>
  );
};
