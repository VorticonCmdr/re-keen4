/**
 * PC Speaker PIT (8253/8254) synthesizer for Keen 4's 140 Hz PC sound effects.
 * Supports authentic resonant IBM PC chassis speaker filtering and raw square wave output.
 */

export type PcSpeakerTimbre = 'chassis' | 'raw';

export interface RenderedAudioResult {
  samples: Float32Array;
  sampleRate: number;
  duration: number;
}

const PIT_CLOCK = 1193182;

export function pcSampleByteToHz(byteVal: number): number {
  if (byteVal === 0) return 0;
  return PIT_CLOCK / (byteVal * 60);
}

export function synthesizePcSpeakerSfx(
  data: Uint8Array,
  timbre: PcSpeakerTimbre = 'chassis',
  sampleRate = 49716,
): RenderedAudioResult {
  const samplesPerTick = sampleRate / 140;
  const totalSamples = Math.max(1, Math.ceil(data.length * samplesPerTick));
  const out = new Float32Array(totalSamples);

  let phase = 0;
  // Simple 1-pole resonant bandpass/lowpass model for classic IBM 2.25" paper cone speaker
  let lp1 = 0;
  let lp2 = 0;
  let hp = 0;
  let prevRaw = 0;

  const hpCoeff = 0.985; // ~120 Hz DC-blocking / small cone rolloff
  const lpCoeff = 0.24; // ~2.2 kHz warmth rolloff

  for (let i = 0; i < totalSamples; i++) {
    const tickIdx = Math.min(data.length - 1, Math.floor(i / samplesPerTick));
    const byteVal = data[tickIdx];

    let raw = 0;
    if (byteVal > 0) {
      const freq = PIT_CLOCK / (byteVal * 60);
      phase += freq / sampleRate;
      if (phase >= 1) phase -= Math.floor(phase);
      raw = phase < 0.5 ? 0.42 : -0.42;
    }

    if (timbre === 'raw') {
      out[i] = raw;
    } else {
      hp = hpCoeff * (hp + raw - prevRaw);
      prevRaw = raw;
      lp1 += lpCoeff * (hp - lp1);
      lp2 += (lpCoeff * 1.4) * (lp1 - lp2);
      out[i] = Math.max(-0.95, Math.min(0.95, lp2 * 1.35));
    }
  }

  return {
    samples: out,
    sampleRate,
    duration: totalSamples / sampleRate,
  };
}
