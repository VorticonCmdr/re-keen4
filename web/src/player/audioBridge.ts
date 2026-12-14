/**
 * Streams the engine's audio to Web Audio.
 *
 * The engine can only be called on the main thread
 * (`render_audio_samples(out)` fills interleaved stereo L,R,L,R...), so:
 *
 *  - Preferred path: an AudioWorkletNode (`audioRingWorklet.js`) plays from a
 *    ring buffer on the audio thread and reports its fill level. A main-thread
 *    producer keeps ~TARGET_MS queued by pulling from the engine and posting
 *    chunks. Underrun -> the worklet outputs silence. Overrun -> the worklet
 *    drops the oldest frames beyond CAP_MS, so latency stays bounded.
 *  - Fallback: ScriptProcessorNode (deprecated, main-thread pull) for browsers
 *    without AudioWorklet or when the worklet module fails to load.
 */

export interface AudioStartOptions {
  /**
   * When given, the AudioContext is created at the browser's native rate and
   * this is called with the real rate before any samples are pulled.
   * When omitted, the context is requested at 44100 Hz (the engine's default).
   */
  onSampleRate?: (rate: number) => void;
}

const ENGINE_DEFAULT_RATE = 44100;
/** Queue level the producer aims for. */
const TARGET_MS = 100;
/** Producer never tops the (estimated) queue above this. */
const HIGH_WATER_MS = 120;
/** Hard cap enforced inside the worklet (oldest frames dropped beyond it). */
const CAP_MS = 250;
/** Fallback timer for the producer; fill reports from the worklet also drive it. */
const PUMP_INTERVAL_MS = 15;
const QUANTUM = 128;

type PullFn = (out: Float32Array) => void;

interface FillReport {
  type: 'fill';
  fill: number;
  received: number;
  time: number;
  underruns: number;
  dropped: number;
}

export class WebAudioStreamer {
  private ctx: AudioContext | null = null;
  private processor: ScriptProcessorNode | null = null;
  private worklet: AudioWorkletNode | null = null;
  private pumpTimer: ReturnType<typeof setInterval> | null = null;
  private interleaved: Float32Array = new Float32Array(2048 * 2);
  private pullSamples: PullFn | null = null;
  /** Bumped on stop() so an in-flight async worklet setup can tell it is stale. */
  private generation = 0;
  private pullErrorLogged = false;

  // Producer bookkeeping (frames).
  private postedTotal = 0;
  private lastFill = 0;
  private lastReceived = 0;
  private lastReportTime = 0;

  /** Diagnostics from the last worklet report. */
  underruns = 0;
  dropped = 0;

  get sampleRate(): number | null {
    return this.ctx ? this.ctx.sampleRate : null;
  }

  start(pullFn: PullFn, options: AudioStartOptions = {}): void {
    this.pullSamples = pullFn;
    if (!this.ctx) {
      const ctx = createContext(options.onSampleRate ? undefined : ENGINE_DEFAULT_RATE);
      this.ctx = ctx;
      if (options.onSampleRate) {
        options.onSampleRate(ctx.sampleRate);
      } else if (ctx.sampleRate !== ENGINE_DEFAULT_RATE) {
        console.warn(
          `[audio] AudioContext runs at ${ctx.sampleRate} Hz but the engine assumes ${ENGINE_DEFAULT_RATE} Hz; pitch will be off.`,
        );
      }
      const gen = ++this.generation;
      if (typeof AudioWorkletNode !== 'undefined' && ctx.audioWorklet) {
        void this.setupWorklet(ctx, gen);
      } else {
        this.setupScriptProcessor(ctx);
      }
    }
    if (this.ctx.state === 'suspended') {
      void this.ctx.resume().catch(() => {});
    }
  }

  resumeIfNeeded(): void {
    if (this.ctx && this.ctx.state === 'suspended') {
      void this.ctx.resume().catch(() => {});
    }
  }

  stop(): void {
    this.generation++;
    if (this.pumpTimer !== null) {
      clearInterval(this.pumpTimer);
      this.pumpTimer = null;
    }
    if (this.worklet) {
      this.worklet.port.onmessage = null;
      this.worklet.port.close();
      this.worklet.disconnect();
      this.worklet = null;
    }
    if (this.processor) {
      this.processor.onaudioprocess = null;
      this.processor.disconnect();
      this.processor = null;
    }
    if (this.ctx) {
      void this.ctx.close().catch(() => {});
      this.ctx = null;
    }
    this.pullSamples = null;
  }

  // ---------------------------------------------------------------------------
  // AudioWorklet path

  private async setupWorklet(ctx: AudioContext, gen: number): Promise<void> {
    try {
      await ctx.audioWorklet.addModule(new URL('./audioRingWorklet.js', import.meta.url));
    } catch (err) {
      if (gen !== this.generation || this.ctx !== ctx) return;
      console.warn('[audio] AudioWorklet module failed to load; falling back to ScriptProcessorNode.', err);
      this.setupScriptProcessor(ctx);
      return;
    }
    if (gen !== this.generation || this.ctx !== ctx) return;

    let node: AudioWorkletNode;
    try {
      node = new AudioWorkletNode(ctx, 'ck4-ring-player', {
        numberOfInputs: 0,
        numberOfOutputs: 1,
        outputChannelCount: [2],
        processorOptions: {
          capacityFrames: Math.ceil((ctx.sampleRate * CAP_MS) / 1000),
          reportEveryQuanta: 4,
        },
      });
    } catch (err) {
      console.warn('[audio] AudioWorkletNode creation failed; falling back to ScriptProcessorNode.', err);
      this.setupScriptProcessor(ctx);
      return;
    }

    this.worklet = node;
    this.postedTotal = 0;
    this.lastFill = 0;
    this.lastReceived = 0;
    this.lastReportTime = ctx.currentTime;

    node.port.onmessage = (ev: MessageEvent<FillReport>) => {
      const msg = ev.data;
      if (!msg || msg.type !== 'fill') return;
      this.lastFill = msg.fill;
      this.lastReceived = msg.received;
      this.lastReportTime = msg.time;
      this.underruns = msg.underruns;
      this.dropped = msg.dropped;
      this.pump();
    };
    node.connect(ctx.destination);

    // Prime the queue, then keep it topped up. Fill reports drive the pump
    // while the context runs; the timer covers startup and suspended states.
    this.pump();
    this.pumpTimer = setInterval(() => this.pump(), PUMP_INTERVAL_MS);
  }

  /** Estimated frames queued in the worklet right now. */
  private estimateQueued(ctx: AudioContext): number {
    const inFlight = this.postedTotal - this.lastReceived;
    const elapsed =
      ctx.state === 'running' ? Math.max(0, ctx.currentTime - this.lastReportTime) * ctx.sampleRate : 0;
    return Math.max(0, this.lastFill + inFlight - elapsed);
  }

  private pump(): void {
    const ctx = this.ctx;
    const node = this.worklet;
    if (!ctx || !node) return;
    const rate = ctx.sampleRate;
    const target = (rate * TARGET_MS) / 1000;
    const high = (rate * HIGH_WATER_MS) / 1000;
    const queued = this.estimateQueued(ctx);
    if (queued >= target) return;
    let frames = Math.ceil((target - queued) / QUANTUM) * QUANTUM;
    if (queued + frames > high) frames = Math.floor((high - queued) / QUANTUM) * QUANTUM;
    if (frames <= 0) return;

    const chunk = new Float32Array(frames * 2);
    this.pullInto(chunk);
    this.postedTotal += frames;
    node.port.postMessage({ type: 'chunk', data: chunk }, [chunk.buffer]);
  }

  // ---------------------------------------------------------------------------
  // ScriptProcessorNode fallback

  private setupScriptProcessor(ctx: AudioContext): void {
    if (this.processor) return;
    const bufSize = 1024;
    this.interleaved = new Float32Array(bufSize * 2);
    const processor = ctx.createScriptProcessor(bufSize, 0, 2);
    processor.onaudioprocess = (ev) => {
      const left = ev.outputBuffer.getChannelData(0);
      const right = ev.outputBuffer.getChannelData(1);
      const n = left.length;
      if (this.interleaved.length < n * 2) {
        this.interleaved = new Float32Array(n * 2);
      }
      const sub = this.interleaved.subarray(0, n * 2);
      this.pullInto(sub);
      for (let i = 0; i < n; i++) {
        left[i] = sub[i * 2];
        right[i] = sub[i * 2 + 1];
      }
    };
    processor.connect(ctx.destination);
    this.processor = processor;
  }

  // ---------------------------------------------------------------------------

  private pullInto(out: Float32Array): void {
    if (!this.pullSamples) {
      out.fill(0);
      return;
    }
    try {
      this.pullSamples(out);
    } catch (err) {
      out.fill(0);
      if (!this.pullErrorLogged) {
        this.pullErrorLogged = true;
        console.error('[audio] engine audio pull failed; outputting silence.', err);
      }
    }
  }
}

function createContext(sampleRate: number | undefined): AudioContext {
  const AudioCtx =
    window.AudioContext ||
    (window as unknown as { webkitAudioContext: typeof AudioContext }).webkitAudioContext;
  if (sampleRate !== undefined) {
    try {
      return new AudioCtx({ sampleRate });
    } catch {
      // Some browsers/devices reject a forced rate; use the native one.
    }
  }
  return new AudioCtx();
}

export const webAudioStreamer = new WebAudioStreamer();
