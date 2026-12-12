import { useEffect, useState } from 'react';

export interface OplChannelSnapshot {
  keyOn: boolean;
  fnum: number;
  block: number;
  freqHz: number;
}

export interface OplTelemetryFrame {
  timeSec: number;
  channels: OplChannelSnapshot[]; // 9 OPL2 channels
}

export type AudioSourceKind = 'imf' | 'adlib-sfx' | 'pc-chassis' | 'pc-raw';

export interface LoadedTrackMeta {
  id: string;
  title: string;
  subtitle: string;
  kind: AudioSourceKind;
  chunkId: number;
  duration: number;
  sampleRate: number;
  samples: Float32Array;
  telemetry?: OplTelemetryFrame[];
}

export interface AudioEngineSnapshot {
  track: LoadedTrackMeta | null;
  isPlaying: boolean;
  currentTime: number;
  duration: number;
  loop: boolean;
  volume: number;
}

class AudioEngine {
  private ctx: AudioContext | null = null;
  private gainNode: GainNode | null = null;
  private analyser: AnalyserNode | null = null;
  private sourceNode: AudioBufferSourceNode | null = null;

  private track: LoadedTrackMeta | null = null;
  private audioBuffer: AudioBuffer | null = null;
  private isPlaying = false;
  private startedAtCtxTime = 0;
  private pauseOffset = 0;
  private loop = false;
  private volume = 0.85;
  private rafId: number | null = null;
  private listeners = new Set<() => void>();

  private ensureContext(): AudioContext {
    if (!this.ctx) {
      this.ctx = new AudioContext();
      this.gainNode = this.ctx.createGain();
      this.gainNode.gain.value = this.volume;
      this.analyser = this.ctx.createAnalyser();
      this.analyser.fftSize = 1024;
      this.gainNode.connect(this.analyser);
      this.analyser.connect(this.ctx.destination);
    }
    if (this.ctx.state === 'suspended') {
      void this.ctx.resume();
    }
    return this.ctx;
  }

  subscribe(fn: () => void): () => void {
    this.listeners.add(fn);
    return () => {
      this.listeners.delete(fn);
    };
  }

  private emit(): void {
    for (const fn of this.listeners) fn();
  }

  private startTicker(): void {
    if (this.rafId !== null) return;
    const tick = () => {
      if (!this.isPlaying) {
        this.rafId = null;
        return;
      }
      this.emit();
      this.rafId = requestAnimationFrame(tick);
    };
    this.rafId = requestAnimationFrame(tick);
  }

  private stopTicker(): void {
    if (this.rafId !== null) {
      cancelAnimationFrame(this.rafId);
      this.rafId = null;
    }
  }

  getCurrentTime(): number {
    if (!this.track) return 0;
    if (!this.isPlaying || !this.ctx) {
      return Math.min(this.track.duration, Math.max(0, this.pauseOffset));
    }
    const elapsed = this.ctx.currentTime - this.startedAtCtxTime;
    if (this.loop && this.track.duration > 0) {
      return ((elapsed % this.track.duration) + this.track.duration) % this.track.duration;
    }
    return Math.min(this.track.duration, Math.max(0, elapsed));
  }

  getSnapshot(): AudioEngineSnapshot {
    return {
      track: this.track,
      isPlaying: this.isPlaying,
      currentTime: this.getCurrentTime(),
      duration: this.track?.duration ?? 0,
      loop: this.loop,
      volume: this.volume,
    };
  }

  getAnalyserWaveform(target: Float32Array<ArrayBuffer>): boolean {
    if (!this.analyser || !this.isPlaying) return false;
    this.analyser.getFloatTimeDomainData(target);
    return true;
  }

  getOplTelemetryAt(timeSec: number): OplChannelSnapshot[] | null {
    const frames = this.track?.telemetry;
    if (!frames || frames.length === 0) return null;
    // Binary search last frame <= timeSec
    let lo = 0;
    let hi = frames.length - 1;
    while (lo < hi) {
      const mid = (lo + hi + 1) >> 1;
      if (frames[mid].timeSec <= timeSec) lo = mid;
      else hi = mid - 1;
    }
    return frames[lo].channels;
  }

  playTrack(meta: LoadedTrackMeta, options?: { loop?: boolean; startOffset?: number }): void {
    const ctx = this.ensureContext();
    this.stopSourceNode();

    const buf = ctx.createBuffer(1, meta.samples.length, meta.sampleRate);
    buf.getChannelData(0).set(meta.samples);

    this.track = meta;
    this.audioBuffer = buf;
    if (options?.loop !== undefined) {
      this.loop = options.loop;
    }
    this.pauseOffset = options?.startOffset ?? 0;
    this.startPlaybackFromOffset(this.pauseOffset);
  }

  private stopSourceNode(): void {
    if (this.sourceNode) {
      this.sourceNode.onended = null;
      try {
        this.sourceNode.stop();
      } catch {
        // ignore if already stopped
      }
      this.sourceNode.disconnect();
      this.sourceNode = null;
    }
  }

  private startPlaybackFromOffset(offset: number): void {
    if (!this.audioBuffer || !this.track) return;
    const ctx = this.ensureContext();
    this.stopSourceNode();

    const src = ctx.createBufferSource();
    src.buffer = this.audioBuffer;
    src.loop = this.loop;
    src.connect(this.gainNode!);

    const safeOffset = Math.max(0, Math.min(offset, Math.max(0, this.track.duration - 0.001)));
    this.startedAtCtxTime = ctx.currentTime - safeOffset;
    this.isPlaying = true;
    this.sourceNode = src;

    src.onended = () => {
      if (this.sourceNode !== src) return;
      if (!this.loop) {
        this.isPlaying = false;
        this.pauseOffset = 0;
        this.sourceNode = null;
        this.stopTicker();
        this.emit();
      }
    };

    src.start(0, safeOffset);
    this.startTicker();
    this.emit();
  }

  togglePlayPause(): void {
    if (!this.track) return;
    if (this.isPlaying) {
      this.pauseOffset = this.getCurrentTime();
      this.stopSourceNode();
      this.isPlaying = false;
      this.stopTicker();
      this.emit();
    } else {
      const startAt = this.pauseOffset >= (this.track.duration - 0.01) ? 0 : this.pauseOffset;
      this.startPlaybackFromOffset(startAt);
    }
  }

  stop(): void {
    this.stopSourceNode();
    this.isPlaying = false;
    this.pauseOffset = 0;
    this.stopTicker();
    this.emit();
  }

  seek(timeSec: number): void {
    if (!this.track) return;
    const clamped = Math.max(0, Math.min(this.track.duration, timeSec));
    this.pauseOffset = clamped;
    if (this.isPlaying) {
      this.startPlaybackFromOffset(clamped);
    } else {
      this.emit();
    }
  }

  setLoop(nextLoop: boolean): void {
    this.loop = nextLoop;
    if (this.sourceNode) {
      this.sourceNode.loop = nextLoop;
    }
    this.emit();
  }

  setVolume(nextVol: number): void {
    this.volume = Math.max(0, Math.min(1, nextVol));
    if (this.gainNode && this.ctx) {
      this.gainNode.gain.setValueAtTime(this.volume, this.ctx.currentTime);
    }
    this.emit();
  }
}

export const audioEngine = new AudioEngine();

export function useAudioEngine(): AudioEngineSnapshot {
  const [snap, setSnap] = useState<AudioEngineSnapshot>(() => audioEngine.getSnapshot());

  useEffect(() => {
    setSnap(audioEngine.getSnapshot());
    return audioEngine.subscribe(() => {
      setSnap(audioEngine.getSnapshot());
    });
  }, []);

  return snap;
}
