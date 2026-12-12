import React, { useMemo, useState } from 'react';
import { Download, Type } from 'lucide-react';
import type { Keen4Archive } from '../formats/loader';
import { PALETTE_PRESETS, type PalettePresetId } from '../formats/palette';
import { downloadImageDataPng } from '../formats/export';
import { imageDataToDataUrl, renderKeenTextCanvasImage } from './assetHelpers';

interface FontsViewProps {
  archive: Keen4Archive;
  paletteId: PalettePresetId;
}

export const FontsView: React.FC<FontsViewProps> = ({ archive, paletteId }) => {
  const palette = PALETTE_PRESETS[paletteId];
  const [fontIdx, setFontIdx] = useState(0);
  const [sampleText, setSampleText] = useState(
    'Commander Keen in\n"Goodbye, Galaxy!"\nScore: 0014200  Lives: 3',
  );
  const [fgColor, setFgColor] = useState(14);
  const [bgColor, setBgColor] = useState<number | null>(1);
  const [zoom, setZoom] = useState(3);
  const [shadow, setShadow] = useState(true);
  const [selectedChar, setSelectedChar] = useState(65); // 'A'

  const font = useMemo(() => archive.ega.getFont(fontIdx), [archive, fontIdx]);

  const previewImg = useMemo(
    () => renderKeenTextCanvasImage(font, sampleText, palette, fgColor, bgColor, shadow),
    [font, sampleText, palette, fgColor, bgColor, shadow],
  );
  const previewUrl = useMemo(() => imageDataToDataUrl(previewImg), [previewImg]);

  const activeGlyphs = useMemo(() => {
    const out: { code: number; width: number; url: string }[] = [];
    for (let code = 32; code < 128; code++) {
      const gw = font.widths[code];
      if (gw === 0) continue;
      const gImg = renderKeenTextCanvasImage(
        font,
        String.fromCharCode(code),
        palette,
        15,
        null,
        false,
      );
      out.push({ code, width: gw, url: imageDataToDataUrl(gImg) });
    }
    return out;
  }, [font, palette]);

  const selectedGlyphRows = useMemo(() => {
    const gw = font.widths[selectedChar];
    const loc = font.locations[selectedChar];
    if (!gw) return [];
    const rb = Math.ceil(gw / 8);
    const rows: boolean[][] = [];
    for (let y = 0; y < font.height; y++) {
      const row: boolean[] = [];
      for (let s = 0; s < rb; s++) {
        const b = font.rawData[loc + y * rb + s] ?? 0;
        const maxBit = Math.min(8, gw - s * 8);
        for (let bit = 0; bit < maxBit; bit++) {
          row.push((b & (0x80 >> bit)) !== 0);
        }
      }
      rows.push(row);
    }
    return rows;
  }, [font, selectedChar]);

  return (
    <div className="h-full flex overflow-hidden">
      <div className="flex-1 flex flex-col min-w-0 p-4 gap-4 overflow-y-auto">
        {/* Font Switcher + Type Playground */}
        <div className="rounded-xl border border-white/10 bg-[#11141C] p-4 space-y-4">
          <div className="flex flex-wrap items-center justify-between gap-3">
            <div className="flex items-center gap-1 bg-black/40 p-1 rounded-lg border border-white/10">
              {[0, 1, 2].map((i) => {
                const f = archive.ega.getFont(i);
                return (
                  <button
                    key={i}
                    type="button"
                    onClick={() => setFontIdx(i)}
                    className={`px-3 py-1.5 rounded text-xs font-medium transition ${
                      fontIdx === i
                        ? 'bg-[#55FFFF]/20 text-[#55FFFF] border border-[#55FFFF]/45'
                        : 'text-slate-400 hover:text-white'
                    }`}
                  >
                    Font #{i} ({f.height}px)
                  </button>
                );
              })}
            </div>

            <div className="flex flex-wrap items-center gap-2">
              <button
                type="button"
                onClick={() => setShadow((s) => !s)}
                className={`px-2.5 py-1 rounded text-xs font-medium border ${
                  shadow
                    ? 'bg-[#FFFF55]/15 border-[#FFFF55]/40 text-[#FFFF55]'
                    : 'bg-black/30 border-white/10 text-slate-400'
                }`}
              >
                Drop Shadow
              </button>

              <label className="flex items-center gap-2 text-xs font-mono text-slate-300">
                {zoom}x
                <input
                  type="range"
                  min={1}
                  max={6}
                  value={zoom}
                  onChange={(e) => setZoom(Number(e.target.value))}
                  className="w-20 accent-[#55FFFF]"
                />
              </label>

              <button
                type="button"
                onClick={() => downloadImageDataPng(previewImg, `keen4_font_${fontIdx}_text.png`)}
                className="px-2.5 py-1 rounded bg-[#55FFFF]/15 border border-[#55FFFF]/40 text-[#55FFFF] text-xs font-medium flex items-center gap-1"
              >
                <Download className="w-3.5 h-3.5" /> PNG
              </button>
            </div>
          </div>

          <textarea
            value={sampleText}
            onChange={(e) => setSampleText(e.target.value)}
            rows={3}
            className="w-full rounded-lg bg-black/50 border border-white/10 p-3 text-sm font-mono text-white focus:outline-none focus:border-[#55FFFF]/60"
            placeholder="Type text to render with Keen 4's bitmap font..."
          />

          <div className="flex flex-wrap items-center gap-6">
            <div className="space-y-1">
              <span className="text-[11px] font-mono text-slate-400">Foreground EGA Color</span>
              <div className="flex gap-1">
                {palette.colorsHex.map((hex, i) => (
                  <button
                    key={i}
                    type="button"
                    onClick={() => setFgColor(i)}
                    className={`w-5 h-5 rounded border ${
                      fgColor === i ? 'border-white ring-2 ring-[#55FFFF]' : 'border-white/20'
                    }`}
                    style={{ backgroundColor: hex }}
                  />
                ))}
              </div>
            </div>

            <div className="space-y-1">
              <span className="text-[11px] font-mono text-slate-400">Background</span>
              <div className="flex gap-1 items-center">
                <button
                  type="button"
                  onClick={() => setBgColor(null)}
                  className={`px-2 h-5 rounded text-[10px] font-mono border ${
                    bgColor === null
                      ? 'border-[#55FFFF] text-[#55FFFF]'
                      : 'border-white/20 text-slate-400'
                  }`}
                >
                  Clear
                </button>
                {palette.colorsHex.slice(0, 8).map((hex, i) => (
                  <button
                    key={i}
                    type="button"
                    onClick={() => setBgColor(i)}
                    className={`w-5 h-5 rounded border ${
                      bgColor === i ? 'border-white ring-2 ring-[#55FFFF]' : 'border-white/20'
                    }`}
                    style={{ backgroundColor: hex }}
                  />
                ))}
              </div>
            </div>
          </div>

          <div className="rounded-lg border border-white/10 checker-dark p-6 overflow-auto flex items-center justify-center min-h-[140px]">
            <img
              src={previewUrl}
              alt=""
              style={{ width: previewImg.width * zoom, height: previewImg.height * zoom }}
              className="pixelated shadow-xl"
            />
          </div>
        </div>

        {/* Full Glyph Atlas */}
        <div className="rounded-xl border border-white/10 bg-[#11141C] p-4 space-y-3">
          <div className="flex items-center justify-between">
            <h3 className="text-xs font-semibold text-white flex items-center gap-1.5">
              <Type className="w-4 h-4 text-[#55FFFF]" />
              Populated Glyph Atlas ({activeGlyphs.length} ASCII glyphs)
            </h3>
            <span className="text-[11px] font-mono text-slate-400">
              Chunk #{font.chunkId} • Click glyph to inspect bit matrix
            </span>
          </div>

          <div className="grid grid-cols-6 sm:grid-cols-10 md:grid-cols-12 gap-1.5">
            {activeGlyphs.map((g) => (
              <button
                key={g.code}
                type="button"
                onClick={() => setSelectedChar(g.code)}
                className={`p-2 rounded-lg border flex flex-col items-center gap-1 transition ${
                  selectedChar === g.code
                    ? 'bg-[#55FFFF]/15 border-[#55FFFF]/60'
                    : 'bg-[#171B26] border-white/5 hover:border-white/20'
                }`}
              >
                <div className="h-8 flex items-center justify-center">
                  <img src={g.url} alt="" className="max-h-full pixelated" />
                </div>
                <span className="text-[10px] font-mono text-slate-400">
                  {g.code === 32 ? 'SPC' : String.fromCharCode(g.code)} ({g.width}px)
                </span>
              </button>
            ))}
          </div>
        </div>
      </div>

      {/* Right Bit Matrix Inspector */}
      <aside className="w-72 shrink-0 border-l border-white/10 bg-[#11141C] p-4 space-y-3 overflow-y-auto">
        <div className="rounded-lg border border-white/10 bg-[#171B26] p-3 space-y-2">
          <div className="text-xs font-semibold text-white">
            Glyph 0x{selectedChar.toString(16).toUpperCase()} ({String.fromCharCode(selectedChar)})
          </div>
          <div className="text-[11px] font-mono text-slate-400">
            Width: {font.widths[selectedChar]}px • Height: {font.height}px • Offset:{' '}
            {font.locations[selectedChar]}
          </div>

          <div className="pt-2 flex flex-col gap-0.5 bg-black/50 p-2.5 rounded border border-white/10 overflow-x-auto">
            {selectedGlyphRows.map((row, ry) => (
              <div key={ry} className="flex gap-0.5">
                {row.map((bit, rx) => (
                  <div
                    key={rx}
                    className={`w-2.5 h-2.5 rounded-[1px] ${
                      bit ? 'bg-[#55FFFF]' : 'bg-white/[0.04]'
                    }`}
                  />
                ))}
              </div>
            ))}
          </div>
        </div>
      </aside>
    </div>
  );
};
