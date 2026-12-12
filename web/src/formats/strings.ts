/**
 * Extracts level names, entry texts, intro story, janitor dialogue, and song table
 * from Keen 4 v1.4's unpacked load image.
 */

export interface LevelTextEntry {
  mapIndex: number;
  name: string;
  entryText: string;
  songIndex: number;
}

export interface Keen4Strings {
  introStory: string;
  levels: LevelTextEntry[];
  janitorDialogue: string[];
  songMapping: number[];
}

function readCString(bin: Uint8Array, offset: number): string {
  let end = offset;
  while (end < bin.length && bin[end] !== 0) {
    end += 1;
  }
  const bytes = bin.subarray(offset, end);
  let out = '';
  for (let i = 0; i < bytes.length; i++) {
    out += String.fromCharCode(bytes[i]);
  }
  return out;
}

function scanStringsInRange(bin: Uint8Array, start: number, end: number): string[] {
  const result: string[] = [];
  let i = start;
  while (i < end) {
    if (bin[i] !== 0) {
      const s = readCString(bin, i);
      if (s.trim().length > 0) {
        result.push(s);
      }
      i += s.length + 1;
      // Align past null padding
      while (i < end && bin[i] === 0) i += 1;
    } else {
      i += 1;
    }
  }
  return result;
}

export const SONG_TITLES: readonly string[] = [
  'Shadowlands (Too Hot / Overworld)',
  "Kick in the Pants (Hillville / Sand Yego / Oasis)",
  "Too Hot to Handle (Caves / Pyramids / Isle of Tar)",
  'Eat Your Veggies (Villages / Crystalus / BWB)',
  'You Gotta Eat Your Vegetables (Border Village)',
  'Welcome to a Keen 4 Mystery (High Scores / Ending?)',
];

export const OFFICIAL_SONG_NAMES: readonly { index: number; title: string; composer: string }[] = [
  { index: 0, title: 'Shadows Don\'t Scare Commander Keen', composer: 'Bobby Prince' },
  { index: 1, title: 'Kick In The Pants', composer: 'Bobby Prince' },
  { index: 2, title: 'Too Hot To Handle', composer: 'Bobby Prince' },
  { index: 3, title: 'You\'ve Got to Eat Your Vegetables!', composer: 'Bobby Prince' },
  { index: 4, title: 'The Omegamatic / Border Village', composer: 'Bobby Prince' },
  { index: 5, title: 'Fanfare / Mystery Theme', composer: 'Bobby Prince' },
];

export function extractKeen4Strings(bin: Uint8Array): Keen4Strings {
  const view = new DataView(bin.buffer, bin.byteOffset, bin.byteLength);

  // DGROUP + 0x0396 = 0x2F6E6: 20 int16 song indices for maps 0..19
  const songMapping: number[] = [];
  for (let i = 0; i < 20; i++) {
    songMapping.push(view.getInt16(0x2f6e6 + i * 2, true));
  }

  const introStory = readCString(bin, 0x1f320);
  const levelNames = scanStringsInRange(bin, 0x1f520, 0x1f6d0);
  const entryTexts = scanStringsInRange(bin, 0x1f6d0, 0x1fa60);
  const janitorDialogue = scanStringsInRange(bin, 0x1fa60, 0x1fb60);

  const levels: LevelTextEntry[] = [];
  for (let i = 0; i < 20; i++) {
    levels.push({
      mapIndex: i,
      name: (levelNames[i] ?? (i === 19 ? 'High Scores' : `Level ${i}`)).replace(/\n/g, ' '),
      entryText: entryTexts[i] ?? (i === 19 ? 'High Scores Screen' : ''),
      songIndex: songMapping[i] ?? -1,
    });
  }

  return {
    introStory,
    levels,
    janitorDialogue,
    songMapping,
  };
}
