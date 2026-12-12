import React from 'react';
import { Music, Pause, Play, Repeat, Square, Volume2 } from 'lucide-react';
import { audioEngine, useAudioEngine } from '../audio/audioEngine';

interface MiniAudioDockProps {
  onOpenAudioStudio: () => void;
}

export const MiniAudioDock: React.FC<MiniAudioDockProps> = ({ onOpenAudioStudio }) => {
  const snap = useAudioEngine();
  if (!snap.track) return null;

  return (
    <div className="h-12 shrink-0 border-t border-white/10 bg-[#11141C] px-4 flex items-center justify-between gap-4">
      <button
        type="button"
        onClick={onOpenAudioStudio}
        className="flex items-center gap-2.5 min-w-0 text-left group"
      >
        <div className="p-1.5 rounded-lg bg-[#FFFF55]/15 text-[#FFFF55]">
          <Music className="w-4 h-4" />
        </div>
        <div className="min-w-0">
          <div className="text-xs font-semibold text-white group-hover:text-[#FFFF55] truncate">
            {snap.track.title}
          </div>
          <div className="text-[10px] font-mono text-slate-400 truncate">{snap.track.subtitle}</div>
        </div>
      </button>

      <div className="flex items-center gap-2 flex-1 max-w-md">
        <button
          type="button"
          onClick={() => audioEngine.togglePlayPause()}
          className="p-1.5 rounded-lg bg-[#55FFFF] text-[#0B0D12] hover:brightness-110"
        >
          {snap.isPlaying ? <Pause className="w-3.5 h-3.5" /> : <Play className="w-3.5 h-3.5" />}
        </button>
        <button
          type="button"
          onClick={() => audioEngine.stop()}
          className="p-1.5 rounded-lg bg-white/5 border border-white/10 text-slate-300 hover:text-white"
        >
          <Square className="w-3.5 h-3.5" />
        </button>
        <input
          type="range"
          min={0}
          max={Math.max(0.01, snap.duration)}
          step={0.05}
          value={snap.currentTime}
          onChange={(e) => audioEngine.seek(Number(e.target.value))}
          className="flex-1 accent-[#55FFFF]"
        />
        <span className="text-[10px] font-mono text-slate-400 w-20 text-right">
          {snap.currentTime.toFixed(1)}s / {snap.duration.toFixed(1)}s
        </span>
      </div>

      <div className="flex items-center gap-2 shrink-0">
        <button
          type="button"
          onClick={() => audioEngine.setLoop(!snap.loop)}
          className={`p-1.5 rounded border ${
            snap.loop
              ? 'bg-[#FFFF55]/15 border-[#FFFF55]/45 text-[#FFFF55]'
              : 'bg-white/5 border-white/10 text-slate-400'
          }`}
          title="Loop playback"
        >
          <Repeat className="w-3.5 h-3.5" />
        </button>
        <Volume2 className="w-3.5 h-3.5 text-slate-400" />
        <input
          type="range"
          min={0}
          max={1}
          step={0.02}
          value={snap.volume}
          onChange={(e) => audioEngine.setVolume(Number(e.target.value))}
          className="w-20 accent-[#55FFFF]"
        />
      </div>
    </div>
  );
};
