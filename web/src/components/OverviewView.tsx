import React, { useMemo } from 'react';
import {
  FileText,
  Film,
  Grid3X3,
  Image as ImageIcon,
  Map as MapIcon,
  Music,
  Paintbrush,
  Play,
  Sparkles,
  Type,
} from 'lucide-react';
import type { Keen4Archive } from '../formats/loader';
import { EGA_CHUNK_LAYOUT } from '../formats/egagraph';
import { OFFICIAL_SONG_NAMES } from '../formats/strings';
import { PALETTE_PRESETS, type PalettePresetId } from '../formats/palette';
import { renderBsaveToRgba } from '../formats/cp437';
import { audioEngine } from '../audio/audioEngine';
import { synthesizeImfMusic } from '../audio/opl2Synth';
import { imageDataToDataUrl } from './assetHelpers';

export type StudioTab =
  | 'overview'
  | 'maps'
  | 'editor'
  | 'graphics'
  | 'sprites'
  | 'tilesets'
  | 'audio'
  | 'fonts'
  | 'texts';

interface OverviewViewProps {
  archive: Keen4Archive;
  paletteId: PalettePresetId;
  onNavigate: (tab: StudioTab) => void;
  onOpenMap: (mapIndex: number) => void;
}

function formatBytes(n: number): string {
  if (n >= 1024 * 1024) return `${(n / (1024 * 1024)).toFixed(2)} MB`;
  if (n >= 1024) return `${(n / 1024).toFixed(1)} KB`;
  return `${n} B`;
}

export const OverviewView: React.FC<OverviewViewProps> = ({
  archive,
  paletteId,
  onNavigate,
  onOpenMap,
}) => {
  const palette = PALETTE_PRESETS[paletteId];

  const previews = useMemo(() => {
    // Pic #97 (chunk 103) is the 320x200 Keen 4 EGA Title Screen
    const titlePic = archive.ega.getPicImageData(97, palette) ?? archive.ega.getPicImageData(0, palette);
    const keenSprites = [0, 1, 2, 10, 18, 25]
      .map((i) => archive.ega.getSpriteImageData(i, palette))
      .filter((x): x is ImageData => x !== null)
      .map(imageDataToDataUrl);
    const ansiMini = imageDataToDataUrl(
      renderBsaveToRgba(archive.ega.getBsaveScreen(0), palette),
    );
    const termMini = imageDataToDataUrl(
      archive.ega.renderTerminatorToRgba(archive.ega.getTerminatorBitmap(0), [
        palette.rgba[14 * 4],
        palette.rgba[14 * 4 + 1],
        palette.rgba[14 * 4 + 2],
        255,
      ]),
    );
    return {
      titleUrl: titlePic ? imageDataToDataUrl(titlePic) : null,
      keenSprites,
      ansiMini,
      termMini,
    };
  }, [archive, palette]);

  const totalBytes =
    archive.sizes.egaBytes +
    archive.sizes.mapsBytes +
    archive.sizes.audioBytes +
    archive.sizes.exeOrBinBytes;

  const segments = [
    {
      label: 'EGAGRAPH.CK4',
      bytes: archive.sizes.egaBytes,
      color: 'bg-[#55FFFF]',
      desc: `${EGA_CHUNK_LAYOUT.TOTAL_CHUNKS} Huffman chunks`,
    },
    {
      label: archive.sizes.sourceKind === 'workspace' ? 'KEEN4 binary image' : 'KEEN4.EXE',
      bytes: archive.sizes.exeOrBinBytes,
      color: 'bg-[#FF55FF]',
      desc: 'Offsets, Huffman dicts & tileinfo',
    },
    {
      label: 'GAMEMAPS.CK4',
      bytes: archive.sizes.mapsBytes,
      color: 'bg-[#55FF55]',
      desc: '20 Carmack + RLEW levels',
    },
    {
      label: 'AUDIO.CK4',
      bytes: archive.sizes.audioBytes,
      color: 'bg-[#FFFF55]',
      desc: '52 PC + 52 AdLib SFX + 6 IMF tracks',
    },
  ];

  const handlePlayOverworld = () => {
    const track = archive.audio.musicTracks[0];
    const res = synthesizeImfMusic(track.commands, track.totalTicks);
    audioEngine.playTrack(
      {
        id: `imf-${track.index}`,
        title: OFFICIAL_SONG_NAMES[0].title,
        subtitle: `IMF Track #0 • Chunk ${track.chunkId} • 560 Hz AdLib OPL2`,
        kind: 'imf',
        chunkId: track.chunkId,
        duration: res.duration,
        sampleRate: res.sampleRate,
        samples: res.samples,
        telemetry: res.telemetry,
      },
      { loop: true },
    );
  };

  return (
    <div className="h-full overflow-y-auto p-6 space-y-6">
      {/* Hero Banner */}
      <div className="relative overflow-hidden rounded-2xl border border-white/10 bg-gradient-to-br from-[#141926] via-[#11141C] to-[#0B0D12] p-6">
        <div className="flex flex-col lg:flex-row lg:items-center justify-between gap-6">
          <div className="space-y-3 max-w-2xl">
            <div className="inline-flex items-center gap-2 px-2.5 py-1 rounded-full bg-[#55FFFF]/10 border border-[#55FFFF]/30 text-[#55FFFF] text-[11px] font-mono">
              <Sparkles className="w-3.5 h-3.5" />
              EGA 16-COLOR • YM3812 ADLIB OPL2 • CARMACK + RLEW + HUFFMAN
            </div>
            <h1 className="text-2xl sm:text-3xl font-bold tracking-tight text-white">
              Commander Keen IV: <span className="text-[#FFFF55]">Secret of the Oracle</span>
            </h1>
            <p className="text-sm text-slate-300 leading-relaxed">
              Every graphic, masked sprite, EGA tileset, 3-plane Carmack/RLEW level, PC Speaker &amp;
              AdLib OPL2 sound effect, IMF music sequence, proportional bitmap font, DOS ANSI screen,
              help document, and recorded demo decoded straight from the retail v1.4 binary archives.
            </p>
            <div className="flex flex-wrap gap-2 pt-1">
              <button
                type="button"
                onClick={() => onOpenMap(0)}
                className="px-4 py-2 rounded-lg bg-[#55FFFF] text-[#0B0D12] font-semibold text-xs hover:brightness-110 transition flex items-center gap-2"
              >
                <MapIcon className="w-4 h-4" />
                Explore Shadowlands Map
              </button>
              <button
                type="button"
                onClick={() => onNavigate('editor')}
                className="px-4 py-2 rounded-lg bg-[#55FF55]/20 border border-[#55FF55]/45 text-[#55FF55] font-semibold text-xs hover:bg-[#55FF55]/30 transition flex items-center gap-2"
              >
                <Paintbrush className="w-4 h-4" />
                Launch Level Editor
              </button>
              <button
                type="button"
                onClick={handlePlayOverworld}
                className="px-4 py-2 rounded-lg bg-white/10 border border-white/15 text-white font-semibold text-xs hover:bg-white/15 transition flex items-center gap-2"
              >
                <Play className="w-4 h-4 text-[#FFFF55]" />
                Play Overworld Theme (OPL2)
              </button>
            </div>
          </div>

          {previews.titleUrl && (
            <div className="shrink-0 rounded-xl border border-white/10 bg-black/50 p-3 flex flex-col items-center gap-2">
              <img
                src={previews.titleUrl}
                alt="Keen 4 EGA Graphic"
                className="pixelated max-h-40 rounded border border-white/10"
              />
              <span className="text-[10px] font-mono text-slate-400">
                EGAGRAPH Title / Story Art Preview
              </span>
            </div>
          )}
        </div>
      </div>

      {/* Studio Cards */}
      <div className="grid grid-cols-1 md:grid-cols-2 xl:grid-cols-3 gap-4">
        <button
          type="button"
          onClick={() => onNavigate('maps')}
          className="text-left group rounded-xl border border-white/10 bg-[#11141C] hover:border-[#55FF55]/50 hover:bg-[#151A25] p-5 transition"
        >
          <div className="flex items-center justify-between mb-3">
            <div className="p-2 rounded-lg bg-[#55FF55]/10 text-[#55FF55]">
              <MapIcon className="w-5 h-5" />
            </div>
            <span className="text-xs font-mono px-2 py-0.5 rounded bg-white/5 text-slate-300">
              20 Levels
            </span>
          </div>
          <h3 className="text-base font-semibold text-white group-hover:text-[#55FF55] transition">
            World &amp; Level Maps
          </h3>
          <p className="text-xs text-slate-400 mt-1 leading-relaxed">
            Shadowlands overworld, villages, pyramids, underwater Well of Wishes, and BWB Megarocket
            with animated tiles, infoplane links, and tileinfo collision overlay.
          </p>
        </button>

        <button
          type="button"
          onClick={() => onNavigate('sprites')}
          className="text-left group rounded-xl border border-white/10 bg-[#11141C] hover:border-[#FF55FF]/50 hover:bg-[#151A25] p-5 transition"
        >
          <div className="flex items-center justify-between mb-3">
            <div className="p-2 rounded-lg bg-[#FF55FF]/10 text-[#FF55FF]">
              <Film className="w-5 h-5" />
            </div>
            <span className="text-xs font-mono px-2 py-0.5 rounded bg-white/5 text-slate-300">
              397 Sprites
            </span>
          </div>
          <h3 className="text-base font-semibold text-white group-hover:text-[#FF55FF] transition">
            Sprites &amp; Animation Sequencer
          </h3>
          <p className="text-xs text-slate-400 mt-1 leading-relaxed">
            Every Keen, Dopefish, Bounder, Lick, Poison Slug &amp; Council sprite with hitbox/origin
            crosshairs, 5-plane X-Ray, and custom frame-range animation player.
          </p>
          <div className="flex items-center gap-2 mt-3 pt-2 border-t border-white/5 overflow-hidden">
            {previews.keenSprites.map((src, idx) => (
              <img key={idx} src={src} alt="" className="h-8 pixelated" />
            ))}
          </div>
        </button>

        <button
          type="button"
          onClick={() => onNavigate('audio')}
          className="text-left group rounded-xl border border-white/10 bg-[#11141C] hover:border-[#FFFF55]/50 hover:bg-[#151A25] p-5 transition"
        >
          <div className="flex items-center justify-between mb-3">
            <div className="p-2 rounded-lg bg-[#FFFF55]/10 text-[#FFFF55]">
              <Music className="w-5 h-5" />
            </div>
            <span className="text-xs font-mono px-2 py-0.5 rounded bg-white/5 text-slate-300">
              110 Chunks
            </span>
          </div>
          <h3 className="text-base font-semibold text-white group-hover:text-[#FFFF55] transition">
            AdLib OPL2 &amp; PC Speaker Studio
          </h3>
          <p className="text-xs text-slate-400 mt-1 leading-relaxed">
            6 Bobby Prince IMF songs + 52 paired AdLib &amp; PC Speaker SFX synthesized live via YM3812
            emulation, 9-channel FM meter, ADSR envelope graph, and WAV export.
          </p>
        </button>

        <button
          type="button"
          onClick={() => onNavigate('graphics')}
          className="text-left group rounded-xl border border-white/10 bg-[#11141C] hover:border-[#55FFFF]/50 hover:bg-[#151A25] p-5 transition"
        >
          <div className="flex items-center justify-between mb-3">
            <div className="p-2 rounded-lg bg-[#55FFFF]/10 text-[#55FFFF]">
              <ImageIcon className="w-5 h-5" />
            </div>
            <span className="text-xs font-mono px-2 py-0.5 rounded bg-white/5 text-slate-300">
              118 Pics + 2 Intro
            </span>
          </div>
          <h3 className="text-base font-semibold text-white group-hover:text-[#55FFFF] transition">
            Pics, Masked Art &amp; Terminator Intros
          </h3>
          <p className="text-xs text-slate-400 mt-1 leading-relaxed">
            Title screens, Wristwatch Computer UI, Star Wars story banners, and the giant RLE-encoded
            COMMANDER / KEEN intro scroller bitmaps.
          </p>
          <div className="mt-3 pt-2 border-t border-white/5">
            <img src={previews.termMini} alt="" className="h-7 pixelated opacity-80" />
          </div>
        </button>

        <button
          type="button"
          onClick={() => onNavigate('tilesets')}
          className="text-left group rounded-xl border border-white/10 bg-[#11141C] hover:border-[#55FFFF]/50 hover:bg-[#151A25] p-5 transition"
        >
          <div className="flex items-center justify-between mb-3">
            <div className="p-2 rounded-lg bg-[#5555FF]/15 text-[#7799FF]">
              <Grid3X3 className="w-5 h-5" />
            </div>
            <span className="text-xs font-mono px-2 py-0.5 rounded bg-white/5 text-slate-300">
              4,336 Tiles
            </span>
          </div>
          <h3 className="text-base font-semibold text-white group-hover:text-[#7799FF] transition">
            18-Column Tilesheets &amp; Tileinfo
          </h3>
          <p className="text-xs text-slate-400 mt-1 leading-relaxed">
            1,296 BG Tile16 + 2,916 FG Tile16M + 104 Tile8 + 20 Tile8M with live animated filmstrips
            and collision slope / priority overlays.
          </p>
        </button>

        <button
          type="button"
          onClick={() => onNavigate('texts')}
          className="text-left group rounded-xl border border-white/10 bg-[#11141C] hover:border-[#FF5555]/50 hover:bg-[#151A25] p-5 transition"
        >
          <div className="flex items-center justify-between mb-3">
            <div className="p-2 rounded-lg bg-[#FF5555]/10 text-[#FF7777]">
              <FileText className="w-5 h-5" />
            </div>
            <span className="text-xs font-mono px-2 py-0.5 rounded bg-white/5 text-slate-300">
              ANSI / Help / Demos
            </span>
          </div>
          <h3 className="text-base font-semibold text-white group-hover:text-[#FF7777] transition">
            ANSI Screens, Help Book &amp; Demos
          </h3>
          <p className="text-xs text-slate-400 mt-1 leading-relaxed">
            Pixel-perfect 80×25 DOS Exit/OOM ANSI screens, full 320×200 EGA Help book with embedded
            pics, level strings, and 5 recorded demo input timelines.
          </p>
          <div className="mt-3 pt-2 border-t border-white/5 flex items-center gap-3">
            <img src={previews.ansiMini} alt="" className="h-10 rounded border border-white/10 pixelated" />
            <span className="inline-flex items-center gap-1 text-[11px] text-slate-400">
              <Type className="w-3.5 h-3.5" /> + 3 Proportional EGA Fonts
            </span>
          </div>
        </button>
      </div>

      {/* Binary Archive Breakdown */}
      <div className="rounded-xl border border-white/10 bg-[#11141C] p-5 space-y-4">
        <div className="flex items-center justify-between">
          <div>
            <h2 className="text-sm font-semibold text-white">Loaded Retail v1.4 Archive Footprint</h2>
            <p className="text-xs text-slate-400">
              Total decoded payload across 4 retail files: {formatBytes(totalBytes)}
            </p>
          </div>
          <span className="text-xs font-mono px-2.5 py-1 rounded-md bg-emerald-500/10 border border-emerald-500/30 text-emerald-300">
            Source: {archive.sizes.sourceKind === 'workspace' ? 'Local CK4 Workspace' : 'Uploaded Files'}
          </span>
        </div>

        <div className="h-3 w-full rounded-full overflow-hidden flex bg-black/50 border border-white/10">
          {segments.map((seg) => (
            <div
              key={seg.label}
              className={`${seg.color} h-full transition-all`}
              style={{ width: `${(seg.bytes / totalBytes) * 100}%` }}
              title={`${seg.label}: ${formatBytes(seg.bytes)}`}
            />
          ))}
        </div>

        <div className="grid grid-cols-1 sm:grid-cols-2 lg:grid-cols-4 gap-3">
          {segments.map((seg) => (
            <div key={seg.label} className="rounded-lg bg-black/30 border border-white/5 p-3">
              <div className="flex items-center gap-2">
                <span className={`w-2.5 h-2.5 rounded-sm ${seg.color}`} />
                <span className="text-xs font-mono font-semibold text-white">{seg.label}</span>
              </div>
              <div className="text-sm font-mono text-slate-200 mt-1">{formatBytes(seg.bytes)}</div>
              <div className="text-[11px] text-slate-400 mt-0.5">{seg.desc}</div>
            </div>
          ))}
        </div>
      </div>
    </div>
  );
};
