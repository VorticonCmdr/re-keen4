import OPL3 from 'opl3/lib/opl3.js';
import type { AdLibSoundAsset, ImfCommand } from '../formats/audio';
import type { OplChannelSnapshot, OplTelemetryFrame } from './audioEngine';

export const OPL2_SAMPLE_RATE = 49716;

export interface RenderedOplResult {
  samples: Float32Array;
  sampleRate: number;
  duration: number;
  telemetry: OplTelemetryFrame[];
}

function fnumBlockToHz(fnum: number, block: number): number {
  if (fnum === 0) return 0;
  return (fnum * OPL2_SAMPLE_RATE) / (1 << (20 - block));
}

function captureSnapshot(regsA0: Uint8Array, regsB0: Uint8Array): OplChannelSnapshot[] {
  const channels: OplChannelSnapshot[] = new Array(9);
  for (let ch = 0; ch < 9; ch++) {
    const lo = regsA0[ch];
    const hi = regsB0[ch];
    const fnum = lo | ((hi & 0x03) << 8);
    const block = (hi >> 2) & 0x07;
    const keyOn = (hi & 0x20) !== 0;
    channels[ch] = {
      keyOn,
      fnum,
      block,
      freqHz: keyOn ? fnumBlockToHz(fnum, block) : 0,
    };
  }
  return channels;
}

function downmixStereoBoost(stereo: Float32Array, sampleCount: number, gain = 2.6): Float32Array {
  const mono = new Float32Array(sampleCount);
  for (let i = 0; i < sampleCount; i++) {
    const l = stereo[i * 2];
    const r = stereo[i * 2 + 1];
    const v = ((l + r) * 0.5) * gain;
    mono[i] = Math.max(-0.98, Math.min(0.98, v));
  }
  return mono;
}

/**
 * Renders a 560 Hz Keen 4 IMF music sequence using genuine YM3812/OPL2 synthesis.
 */
export function synthesizeImfMusic(commands: ImfCommand[], totalTicks: number): RenderedOplResult {
  const opl = new OPL3();
  opl.write(0, 0x01, 0x20); // Enable waveform select

  const samplesPerTick = OPL2_SAMPLE_RATE / 560;
  const totalSamples = Math.max(1, Math.ceil(totalTicks * samplesPerTick));
  const stereo = new Float32Array(totalSamples * 2);

  const regsA0 = new Uint8Array(9);
  const regsB0 = new Uint8Array(9);
  const telemetry: OplTelemetryFrame[] = [];
  const telemetryStepSamples = Math.floor(OPL2_SAMPLE_RATE / 30);
  let nextTelemetryAt = 0;

  let curSample = 0;
  let tickAccum = 0;

  const advanceSamples = (targetSample: number) => {
    while (curSample < targetSample && curSample < totalSamples) {
      const endChunk = Math.min(targetSample, totalSamples, curSample + 1024);
      const frames = endChunk - curSample;
      if (frames > 0) {
        const sub = stereo.subarray(curSample * 2, endChunk * 2);
        opl.read(sub);
        curSample = endChunk;
      }
      if (curSample >= nextTelemetryAt) {
        telemetry.push({
          timeSec: curSample / OPL2_SAMPLE_RATE,
          channels: captureSnapshot(regsA0, regsB0),
        });
        nextTelemetryAt += telemetryStepSamples;
      }
    }
  };

  for (let i = 0; i < commands.length; i++) {
    const cmd = commands[i];
    opl.write(0, cmd.reg, cmd.val);
    if (cmd.reg >= 0xa0 && cmd.reg <= 0xa8) regsA0[cmd.reg - 0xa0] = cmd.val;
    if (cmd.reg >= 0xb0 && cmd.reg <= 0xb8) regsB0[cmd.reg - 0xb0] = cmd.val;

    if (cmd.delay > 0) {
      tickAccum += cmd.delay;
      const targetSample = Math.min(totalSamples, Math.round(tickAccum * samplesPerTick));
      advanceSamples(targetSample);
    }
  }
  advanceSamples(totalSamples);

  return {
    samples: downmixStereoBoost(stereo, totalSamples, 2.8),
    sampleRate: OPL2_SAMPLE_RATE,
    duration: totalSamples / OPL2_SAMPLE_RATE,
    telemetry,
  };
}

/**
 * Renders a 140 Hz Keen 4 AdLib sound effect on OPL2 Channel 0 (mod=0, car=3),
 * matching ID_SD.C SDL_AlSetFXInst + SDL_ALSoundService.
 */
export function synthesizeAdLibSfx(sfx: AdLibSoundAsset): RenderedOplResult {
  const opl = new OPL3();
  opl.write(0, 0x01, 0x20); // Enable waveform select

  const m = 0x00;
  const c = 0x03;
  const { inst } = sfx;

  opl.write(0, 0x20 + m, inst.mChar);
  opl.write(0, 0x40 + m, inst.mScale);
  opl.write(0, 0x60 + m, inst.mAttack);
  opl.write(0, 0x80 + m, inst.mSus);
  opl.write(0, 0xe0 + m, inst.mWave);

  opl.write(0, 0x20 + c, inst.cChar);
  opl.write(0, 0x40 + c, inst.cScale);
  opl.write(0, 0x60 + c, inst.cAttack);
  opl.write(0, 0x80 + c, inst.cSus);
  opl.write(0, 0xe0 + c, inst.cWave);
  // Keen 4's SDL_AlSetFXInst leaves C0 = 0 (FM synthesis, feedback 0)
  opl.write(0, 0xc0, 0);

  const alBlock = ((sfx.block & 7) << 2) | 0x20;
  const samplesPerTick = OPL2_SAMPLE_RATE / 140;
  const tailSamples = Math.floor(OPL2_SAMPLE_RATE * 0.12); // slight release tail
  const totalSamples = Math.max(1, Math.ceil(sfx.data.length * samplesPerTick) + tailSamples);
  const stereo = new Float32Array(totalSamples * 2);

  const regsA0 = new Uint8Array(9);
  const regsB0 = new Uint8Array(9);
  const telemetry: OplTelemetryFrame[] = [];

  let curSample = 0;
  for (let tick = 0; tick < sfx.data.length; tick++) {
    const s = sfx.data[tick];
    if (s === 0) {
      opl.write(0, 0xb0, 0);
      regsB0[0] = 0;
    } else {
      opl.write(0, 0xa0, s);
      opl.write(0, 0xb0, alBlock);
      regsA0[0] = s;
      regsB0[0] = alBlock;
    }
    const target = Math.min(totalSamples, Math.round((tick + 1) * samplesPerTick));
    if (target > curSample) {
      opl.read(stereo.subarray(curSample * 2, target * 2));
      telemetry.push({
        timeSec: curSample / OPL2_SAMPLE_RATE,
        channels: captureSnapshot(regsA0, regsB0),
      });
      curSample = target;
    }
  }

  opl.write(0, 0xb0, 0);
  regsB0[0] = 0;
  if (curSample < totalSamples) {
    opl.read(stereo.subarray(curSample * 2, totalSamples * 2));
    telemetry.push({
      timeSec: curSample / OPL2_SAMPLE_RATE,
      channels: captureSnapshot(regsA0, regsB0),
    });
  }

  return {
    samples: downmixStereoBoost(stereo, totalSamples, 3.8),
    sampleRate: OPL2_SAMPLE_RATE,
    duration: totalSamples / OPL2_SAMPLE_RATE,
    telemetry,
  };
}
