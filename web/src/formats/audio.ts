import { detectExeLayout } from './exeLayout';
import { huffExpand, parseHuffDict, type HuffNode } from './huffman';

export interface PcSoundAsset {
  index: number;
  chunkId: number;
  priority: number;
  data: Uint8Array;
  durationSec: number;
}

export interface AdLibInstrument {
  mChar: number;
  cChar: number;
  mScale: number;
  cScale: number;
  mAttack: number;
  cAttack: number;
  mSus: number;
  cSus: number;
  mWave: number;
  cWave: number;
  nConn: number;
  voice: number;
  mode: number;
}

export interface AdLibSoundAsset {
  index: number;
  chunkId: number;
  priority: number;
  inst: AdLibInstrument;
  block: number;
  data: Uint8Array;
  durationSec: number;
}

export interface ImfCommand {
  reg: number;
  val: number;
  delay: number;
}

export interface ImfMusicAsset {
  index: number;
  chunkId: number;
  commands: ImfCommand[];
  totalTicks: number;
  durationSec: number;
}

export const SFX_NAMES: readonly string[] = [
  'Walk 1',
  'Walk 2',
  'Jump',
  'Land',
  'Stunner Fire',
  'Stunner Hit',
  'Shot Hits Wall',
  'Pogo Bounce',
  'Pickup 100 / Candy',
  'Pickup Score',
  'Pickup Extra Life',
  'Pickup Keygem',
  'Score Tick',
  'Switch Flip',
  'Keygem Door Open',
  'Stunned Creature',
  'Keen Dies',
  'Flag Land / Flip',
  'Shot / Splash',
  'Cant Do / Bump',
  'World Map Step',
  'Enter Level',
  'Switch / Gate',
  'Poison Slug Slime',
  'Lick Fire',
  'Bounder Bounce',
  'Berkeloid Fireball',
  'Berkeloid Hurl',
  'Mimrock Jump',
  'Dopefish Burp',
  'Dope / Thunder?',
  'Treasure Chest / Hint',
  'Council Member Rescued',
  'Foot / Item',
  'Sprite Sound 34',
  'Menu Move',
  'Menu Select',
  'Menu Back / Escape',
  'Keen High Score?',
  'Sprite Sound 39',
  'Sprite Sound 40',
  'Wormouth Snap',
  'Dopefish Swim / Chomp',
  'Blue Bird Chirp',
  'Mad Mushroom Bounce',
  'Smirky Teleport',
  'Ancient / Oracle',
  'Thunder / Lightning',
  'Sprite Sound 48',
  'Extra Life Fanfare',
  'Swim Stroke',
  'Level Complete',
];

export class AudioArchive {
  readonly offsets: Uint32Array;
  readonly audDict: HuffNode[];
  readonly pcSounds: PcSoundAsset[] = [];
  readonly adLibSounds: AdLibSoundAsset[] = [];
  readonly musicTracks: ImfMusicAsset[] = [];

  private readonly rawAudio: Uint8Array;

  constructor(bin: Uint8Array, rawAudio: Uint8Array) {
    this.rawAudio = rawAudio;
    const layout = detectExeLayout(bin);
    this.audDict = parseHuffDict(bin, layout.dgroupBase + layout.audiodictDgroup);

    const view = new DataView(bin.buffer, bin.byteOffset, bin.byteLength);
    this.offsets = new Uint32Array(163);
    for (let i = 0; i < 163; i++) {
      this.offsets[i] = view.getUint32(layout.audiohedOffset + i * 4, true);
    }

    // 0..51: PC Speaker SFX
    for (let i = 0; i < 52; i++) {
      const dec = this.decodeChunk(i);
      const dv = new DataView(dec.buffer, dec.byteOffset, dec.byteLength);
      const len = dv.getUint32(0, true);
      const priority = dv.getUint16(4, true);
      const data = dec.subarray(6, 6 + len);
      this.pcSounds.push({
        index: i,
        chunkId: i,
        priority,
        data,
        durationSec: len / 140,
      });
    }

    // 52..103: AdLib SFX
    for (let i = 0; i < 52; i++) {
      const chunkId = 52 + i;
      const dec = this.decodeChunk(chunkId);
      const dv = new DataView(dec.buffer, dec.byteOffset, dec.byteLength);
      const len = dv.getUint32(0, true);
      const priority = dv.getUint16(4, true);
      const inst: AdLibInstrument = {
        mChar: dec[6],
        cChar: dec[7],
        mScale: dec[8],
        cScale: dec[9],
        mAttack: dec[10],
        cAttack: dec[11],
        mSus: dec[12],
        cSus: dec[13],
        mWave: dec[14],
        cWave: dec[15],
        nConn: dec[16],
        voice: dec[17],
        mode: dec[18],
      };
      const block = dec[22];
      const data = dec.subarray(23, 23 + len);
      this.adLibSounds.push({
        index: i,
        chunkId,
        priority,
        inst,
        block,
        data,
        durationSec: len / 140,
      });
    }

    // 156..161: IMF AdLib Music Tracks (note: offsets 104..155 are empty digitized stubs)
    for (let i = 0; i < 6; i++) {
      const chunkId = 156 + i;
      const dec = this.decodeChunk(chunkId);
      const dv = new DataView(dec.buffer, dec.byteOffset, dec.byteLength);
      const musicLen = dv.getUint16(0, true);
      const commands: ImfCommand[] = [];
      let totalTicks = 0;
      for (let pos = 2; pos + 3 < 2 + musicLen && pos + 3 < dec.length; pos += 4) {
        const reg = dec[pos];
        const val = dec[pos + 1];
        const delay = dv.getUint16(pos + 2, true);
        commands.push({ reg, val, delay });
        totalTicks += delay;
      }
      this.musicTracks.push({
        index: i,
        chunkId,
        commands,
        totalTicks,
        durationSec: totalTicks / 560,
      });
    }
  }

  private decodeChunk(chunkId: number): Uint8Array {
    const start = this.offsets[chunkId];
    const view = new DataView(this.rawAudio.buffer, this.rawAudio.byteOffset + start, 4);
    const expLen = view.getUint32(0, true);
    return huffExpand(this.rawAudio, start + 4, expLen, this.audDict);
  }
}
