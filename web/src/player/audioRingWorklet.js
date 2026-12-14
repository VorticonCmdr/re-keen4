// AudioWorklet processor: plays interleaved stereo (L,R,L,R...) from a ring
// buffer fed by the main thread, and reports its fill level back.
//
// Plain JS on purpose: it is loaded with `new URL('./audioRingWorklet.js',
// import.meta.url)` and must run as-is in the AudioWorkletGlobalScope
// (no imports, no TypeScript). tsconfig does not type-check .js files.
//
// Messages in (port):
//   { type: 'chunk', data: Float32Array }   interleaved stereo frames to queue
//   { type: 'reset' }                       drop everything queued
// Messages out (port), roughly every `reportEveryQuanta` render quanta:
//   { type: 'fill', fill, received, time, underruns, dropped }
//     fill      frames currently queued
//     received  total frames ever received (lets the producer account for
//               chunks still in flight)
//     time      worklet currentTime (seconds) at the report
//     underruns render quanta that were (partly) filled with silence
//     dropped   frames discarded because the queue exceeded its cap

class Ck4RingPlayer extends AudioWorkletProcessor {
  constructor(options) {
    super();
    const opts = (options && options.processorOptions) || {};
    // Hard cap on queued audio. Anything beyond it is dropped (oldest first)
    // so latency can never grow without bound.
    const capFrames = Math.max(1024, Math.floor(opts.capacityFrames || sampleRate * 0.25));
    this.capacity = capFrames;
    this.buf = new Float32Array(capFrames * 2);
    this.readPos = 0; // in frames
    this.fill = 0; // in frames
    this.received = 0;
    this.underruns = 0;
    this.dropped = 0;
    this.started = false; // do not count underruns before the first chunk
    this.reportEvery = Math.max(1, opts.reportEveryQuanta || 4);
    this.quanta = 0;
    this.port.onmessage = (ev) => this.onMessage(ev.data);
  }

  onMessage(msg) {
    if (!msg) return;
    if (msg.type === 'chunk' && msg.data instanceof Float32Array) {
      this.push(msg.data);
    } else if (msg.type === 'reset') {
      this.readPos = 0;
      this.fill = 0;
      this.started = false;
    }
  }

  push(data) {
    let frames = data.length >> 1;
    this.received += frames;
    let src = 0;
    if (frames > this.capacity) {
      // Chunk alone exceeds the cap: keep only its newest part.
      const skip = frames - this.capacity;
      this.dropped += skip;
      src = skip * 2;
      frames = this.capacity;
    }
    const overflow = this.fill + frames - this.capacity;
    if (overflow > 0) {
      // Drop the oldest queued frames to make room.
      this.readPos = (this.readPos + overflow) % this.capacity;
      this.fill -= overflow;
      this.dropped += overflow;
    }
    let writePos = (this.readPos + this.fill) % this.capacity;
    let remaining = frames;
    while (remaining > 0) {
      const n = Math.min(remaining, this.capacity - writePos);
      this.buf.set(data.subarray(src, src + n * 2), writePos * 2);
      src += n * 2;
      writePos = (writePos + n) % this.capacity;
      remaining -= n;
    }
    this.fill += frames;
    this.started = true;
  }

  process(_inputs, outputs) {
    const out = outputs[0];
    const left = out[0];
    const right = out.length > 1 ? out[1] : null;
    if (left) {
      const n = left.length;
      const avail = Math.min(n, this.fill);
      let rp = this.readPos;
      const buf = this.buf;
      const cap = this.capacity;
      for (let i = 0; i < avail; i++) {
        const j = rp * 2;
        left[i] = buf[j];
        if (right) right[i] = buf[j + 1];
        rp++;
        if (rp === cap) rp = 0;
      }
      if (avail < n) {
        // Underrun: pad with silence rather than repeating stale samples.
        left.fill(0, avail);
        if (right) right.fill(0, avail);
        if (this.started) this.underruns++;
      }
      this.readPos = rp;
      this.fill -= avail;
    }

    this.quanta++;
    if (this.quanta >= this.reportEvery) {
      this.quanta = 0;
      this.port.postMessage({
        type: 'fill',
        fill: this.fill,
        received: this.received,
        time: currentTime,
        underruns: this.underruns,
        dropped: this.dropped,
      });
    }
    return true;
  }
}

registerProcessor('ck4-ring-player', Ck4RingPlayer);
