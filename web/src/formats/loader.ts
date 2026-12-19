import { AudioArchive } from './audio';
import { EgaGraph } from './egagraph';
import { detectExeLayout } from './exeLayout';
import { GameMaps } from './gamemaps';
import { extractKeen4Strings, type Keen4Strings } from './strings';
import { unpackLzexe91 } from './unlz91';

export interface Keen4FileSizes {
  exeOrBinBytes: number;
  egaBytes: number;
  mapsBytes: number;
  audioBytes: number;
  sourceKind: 'workspace' | 'uploaded';
}

export interface Keen4Archive {
  ega: EgaGraph;
  maps: GameMaps;
  audio: AudioArchive;
  strings: Keen4Strings;
  sizes: Keen4FileSizes;
  loadedAt: number;
}

async function fetchBinary(url: string): Promise<Uint8Array> {
  const res = await fetch(url);
  if (!res.ok) {
    throw new Error(`HTTP ${res.status} fetching ${url}`);
  }
  return new Uint8Array(await res.arrayBuffer());
}

export function buildArchiveFromBuffers(
  binOrExe: Uint8Array,
  egaBuf: Uint8Array,
  mapsBuf: Uint8Array,
  audioBuf: Uint8Array,
  sourceKind: 'workspace' | 'uploaded',
): Keen4Archive {
  const exeOrBinBytes = binOrExe.length;
  let loadImage = binOrExe;

  // Unpack KEEN4.EXE if an MZ/LZ91 executable was supplied instead of work/keen4.bin
  if (binOrExe.length >= 0x20 && binOrExe[0] === 0x4d && binOrExe[1] === 0x5a) {
    loadImage = unpackLzexe91(binOrExe);
  }

  detectExeLayout(loadImage);

  const ega = new EgaGraph(loadImage, egaBuf);
  const maps = new GameMaps(loadImage, mapsBuf);
  const audio = new AudioArchive(loadImage, audioBuf);
  const strings = extractKeen4Strings(loadImage);

  return {
    ega,
    maps,
    audio,
    strings,
    sizes: {
      exeOrBinBytes,
      egaBytes: egaBuf.length,
      mapsBytes: mapsBuf.length,
      audioBytes: audioBuf.length,
      sourceKind,
    },
    loadedAt: Date.now(),
  };
}

export async function loadFromLocalMiddleware(): Promise<Keen4Archive> {
  // Prefer local KEEN4.EXE / KEEN4E.EXE (or work/keen4.bin fallback) alongside the .CK4 data files
  const binPromise = fetchBinary('/@keen4-assets/keen4.bin')
    .catch(() => fetchBinary('/@keen4-assets/KEEN4.EXE'))
    .catch(() => fetchBinary('/@keen4-assets/KEEN4E.EXE'));
  const [binOrExe, egaBuf, mapsBuf, audioBuf] = await Promise.all([
    binPromise,
    fetchBinary('/@keen4-assets/EGAGRAPH.CK4'),
    fetchBinary('/@keen4-assets/GAMEMAPS.CK4'),
    fetchBinary('/@keen4-assets/AUDIO.CK4'),
  ]);
  return buildArchiveFromBuffers(binOrExe, egaBuf, mapsBuf, audioBuf, 'workspace');
}

export async function loadFromFileList(files: FileList | File[]): Promise<Keen4Archive> {
  const byUpperName = new Map<string, File>();
  for (const f of Array.from(files)) {
    byUpperName.set(f.name.toUpperCase(), f);
  }

  const exeFile =
    byUpperName.get('KEEN4.EXE') ??
    byUpperName.get('KEEN4E.EXE') ??
    byUpperName.get('KEEN4U.EXE') ??
    byUpperName.get('KEEN4.BIN');
  const egaFile = byUpperName.get('EGAGRAPH.CK4');
  const mapsFile = byUpperName.get('GAMEMAPS.CK4');
  const audioFile = byUpperName.get('AUDIO.CK4');

  const missing: string[] = [];
  if (!exeFile) missing.push('KEEN4.EXE / KEEN4E.EXE (or keen4.bin)');
  if (!egaFile) missing.push('EGAGRAPH.CK4');
  if (!mapsFile) missing.push('GAMEMAPS.CK4');
  if (!audioFile) missing.push('AUDIO.CK4');

  if (missing.length > 0) {
    throw new Error(`Missing required file(s): ${missing.join(', ')}`);
  }

  const [b0, b1, b2, b3] = await Promise.all([
    exeFile!.arrayBuffer().then((b) => new Uint8Array(b)),
    egaFile!.arrayBuffer().then((b) => new Uint8Array(b)),
    mapsFile!.arrayBuffer().then((b) => new Uint8Array(b)),
    audioFile!.arrayBuffer().then((b) => new Uint8Array(b)),
  ]);

  return buildArchiveFromBuffers(b0, b1, b2, b3, 'uploaded');
}
