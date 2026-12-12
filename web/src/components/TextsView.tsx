import React, { useMemo, useState } from 'react';
import {
  ChevronLeft,
  ChevronRight,
  Copy,
  Download,
  FileText,
  Gamepad2,
  Map as MapIcon,
  Monitor,
  ScrollText,
} from 'lucide-react';
import type { Keen4Archive } from '../formats/loader';
import { PALETTE_PRESETS, type PalettePresetId } from '../formats/palette';
import { bsaveToPlainText, renderBsaveToRgba } from '../formats/cp437';
import { downloadImageDataPng } from '../formats/export';
import { drawKeenTextOnImageData, imageDataToDataUrl, measureKeenTextWidth } from './assetHelpers';

interface TextsViewProps {
  archive: Keen4Archive;
  paletteId: PalettePresetId;
  crtAspect: boolean;
  crtScanlines: boolean;
  onOpenMap: (mapIndex: number) => void;
}

type TextsSubTab = 'ansi' | 'help' | 'strings' | 'demos';

function renderHelpPageImage(
  archive: Keen4Archive,
  pageMarkup: string,
  paletteId: PalettePresetId,
): ImageData {
  const palette = PALETTE_PRESETS[paletteId];
  const img = new ImageData(320, 200);
  const pal = palette.rgba;

  // Keen Help Book background defaults to EGA Red (4) or Light Gray / Black depending on ^p vs ^P; use EGA Red (4) border or classic Keen 4 dark backdrop
  const fillBg = (colorIdx: number) => {
    const r = pal[colorIdx * 4];
    const g = pal[colorIdx * 4 + 1];
    const b = pal[colorIdx * 4 + 2];
    for (let i = 0; i < img.data.length; i += 4) {
      img.data[i] = r;
      img.data[i + 1] = g;
      img.data[i + 2] = b;
      img.data[i + 3] = 255;
    }
  };
  fillBg(0);

  const font0 = archive.ega.getFont(0);
  const blitPic = (picIdx: number, x: number, y: number) => {
    const pic = archive.ega.getPicImageData(picIdx, palette);
    if (!pic) return;
    for (let py = 0; py < pic.height; py++) {
      const dy = y + py;
      if (dy < 0 || dy >= 200) continue;
      for (let px = 0; px < pic.width; px++) {
        const dx = x + px;
        if (dx < 0 || dx >= 320) continue;
        const si = (py * pic.width + px) * 4;
        const di = (dy * 320 + dx) * 4;
        img.data[di] = pic.data[si];
        img.data[di + 1] = pic.data[si + 1];
        img.data[di + 2] = pic.data[si + 2];
        img.data[di + 3] = 255;
      }
    }
  };

  let curX = 12;
  let curY = 10;
  let curColor = 15;
  let centered = false;

  const lines = pageMarkup.split('\n');
  for (const rawLine of lines) {
    let line = rawLine.trimEnd();
    if (line.startsWith('^B')) {
      const nums = line
        .slice(2)
        .split(',')
        .map((n) => parseInt(n.trim(), 10));
      if (nums.length >= 5 && !nums.some(Number.isNaN)) {
        const [by, bx, bw, bh, bc] = nums;
        const c = Math.max(0, Math.min(15, bc));
        for (let py = by; py < Math.min(200, by + bh); py++) {
          for (let px = bx; px < Math.min(320, bx + bw); px++) {
            const p = (py * 320 + px) * 4;
            img.data[p] = pal[c * 4];
            img.data[p + 1] = pal[c * 4 + 1];
            img.data[p + 2] = pal[c * 4 + 2];
            img.data[p + 3] = 255;
          }
        }
      }
      continue;
    }

    if (line.startsWith('^G')) {
      const nums = line
        .slice(2)
        .split(',')
        .map((n) => parseInt(n.trim(), 10));
      if (nums.length >= 3 && !nums.some(Number.isNaN)) {
        const [gy, gx, chunkNum] = nums;
        blitPic(chunkNum - 6, gx, gy);
      }
      continue;
    }

    if (line.startsWith('^T')) {
      const nums = line
        .slice(2)
        .split(',')
        .map((n) => parseInt(n.trim(), 10));
      if (nums.length >= 3 && !nums.some(Number.isNaN)) {
        const [ty, tx, chunkNum] = nums;
        blitPic(chunkNum - 6, tx, ty);
      }
      continue;
    }

    if (line.startsWith('^L')) {
      const nums = line
        .slice(2)
        .split(',')
        .map((n) => parseInt(n.trim(), 10));
      if (nums.length >= 2 && !nums.some(Number.isNaN)) {
        curY = nums[0];
        curX = nums[1];
      }
      continue;
    }

    // Inline color & centering tags (^C / ^c / ^E)
    let textOnly = '';
    for (let i = 0; i < line.length; i++) {
      if (line[i] === '^' && i + 1 < line.length) {
        const tag = line[i + 1];
        if ((tag === 'c' || tag === 'C') && i + 2 < line.length) {
          const parsed = parseInt(line[i + 2], 16);
          if (!Number.isNaN(parsed)) curColor = parsed;
          if (tag === 'C') centered = true;
          i += 2;
          continue;
        }
        if (tag === 'E' || tag === 'P' || tag === 'p') {
          i += 1;
          continue;
        }
      }
      textOnly += line[i];
    }

    if (textOnly.length > 0) {
      const drawX = centered
        ? Math.max(8, Math.floor((320 - measureKeenTextWidth(font0, textOnly)) / 2))
        : curX;
      drawKeenTextOnImageData(
        img,
        font0,
        textOnly,
        drawX,
        curY,
        [pal[curColor * 4], pal[curColor * 4 + 1], pal[curColor * 4 + 2], 255],
        null,
      );
      centered = false;
    }
    curY += font0.height;
  }

  return img;
}

export const TextsView: React.FC<TextsViewProps> = ({
  archive,
  paletteId,
  crtAspect,
  crtScanlines,
  onOpenMap,
}) => {
  const palette = PALETTE_PRESETS[paletteId];
  const [subTab, setSubTab] = useState<TextsSubTab>('ansi');
  const [ansiIdx, setAnsiIdx] = useState<0 | 1>(0);
  const [helpIdx, setHelpIdx] = useState(0);
  const [helpPageIdx, setHelpPageIdx] = useState(0);
  const [helpRawMode, setHelpRawMode] = useState(false);
  const [demoIdx, setDemoIdx] = useState(0);

  const bsaveScreen = useMemo(() => archive.ega.getBsaveScreen(ansiIdx), [archive, ansiIdx]);
  const bsaveImage = useMemo(
    () => renderBsaveToRgba(bsaveScreen, palette),
    [bsaveScreen, palette],
  );
  const bsaveUrl = useMemo(() => imageDataToDataUrl(bsaveImage), [bsaveImage]);

  const helpDoc = useMemo(() => archive.ega.getHelpDoc(helpIdx), [archive, helpIdx]);
  const helpPages = useMemo(() => {
    const pages = helpDoc.rawText.split(/\^P|\^p/).filter((p) => p.trim().length > 0);
    return pages.length > 0 ? pages : [helpDoc.rawText];
  }, [helpDoc]);

  const safeHelpPage = Math.min(helpPageIdx, helpPages.length - 1);
  const helpPageImage = useMemo(
    () => renderHelpPageImage(archive, helpPages[safeHelpPage] ?? '', paletteId),
    [archive, helpPages, safeHelpPage, paletteId],
  );

  const demos = useMemo(
    () => Array.from({ length: 5 }, (_, i) => archive.ega.getDemo(i)),
    [archive],
  );
  const activeDemo = demos[demoIdx];

  return (
    <div className="h-full flex flex-col overflow-hidden">
      {/* Top Sub-tabs */}
      <div className="px-4 py-2.5 border-b border-white/10 bg-[#11141C] flex items-center gap-2">
        <div className="flex items-center gap-1 bg-black/40 p-1 rounded-lg border border-white/10">
          {(
            [
              ['ansi', 'DOS ANSI Screens (2)', Monitor],
              ['help', 'Help & Story Docs (7)', ScrollText],
              ['strings', 'Level Texts & Lore', FileText],
              ['demos', 'Recorded Demos (5)', Gamepad2],
            ] as const
          ).map(([id, label, Icon]) => (
            <button
              key={id}
              type="button"
              onClick={() => setSubTab(id)}
              className={`px-3 py-1.5 rounded text-xs font-semibold flex items-center gap-1.5 transition ${
                subTab === id
                  ? 'bg-[#FF5555]/20 text-[#FF8888] border border-[#FF5555]/45'
                  : 'text-slate-400 hover:text-white'
              }`}
            >
              <Icon className="w-3.5 h-3.5" />
              {label}
            </button>
          ))}
        </div>
      </div>

      {/* Body */}
      <div className="flex-1 overflow-y-auto p-4">
        {subTab === 'ansi' && (
          <div className="max-w-5xl mx-auto space-y-4">
            <div className="flex flex-wrap items-center justify-between gap-2">
              <div className="flex items-center gap-2">
                {([0, 1] as const).map((i) => {
                  const s = archive.ega.getBsaveScreen(i);
                  return (
                    <button
                      key={i}
                      type="button"
                      onClick={() => setAnsiIdx(i)}
                      className={`px-3 py-1.5 rounded-lg text-xs font-medium border ${
                        ansiIdx === i
                          ? 'bg-[#55FFFF]/15 border-[#55FFFF]/45 text-[#55FFFF]'
                          : 'bg-[#11141C] border-white/10 text-slate-300'
                      }`}
                    >
                      Chunk {s.chunkId}: {s.title}
                    </button>
                  );
                })}
              </div>

              <div className="flex items-center gap-2">
                <button
                  type="button"
                  onClick={() => navigator.clipboard.writeText(bsaveToPlainText(bsaveScreen))}
                  className="px-3 py-1.5 rounded-lg bg-white/5 border border-white/10 text-xs text-slate-200 hover:bg-white/10 flex items-center gap-1.5"
                >
                  <Copy className="w-3.5 h-3.5" /> Copy Text
                </button>
                <button
                  type="button"
                  onClick={() =>
                    downloadImageDataPng(bsaveImage, `keen4_ansi_chunk_${bsaveScreen.chunkId}.png`)
                  }
                  className="px-3 py-1.5 rounded-lg bg-[#55FFFF]/15 border border-[#55FFFF]/45 text-[#55FFFF] text-xs font-medium flex items-center gap-1.5"
                >
                  <Download className="w-3.5 h-3.5" /> Export 640×400 PNG
                </button>
              </div>
            </div>

            <div className="rounded-xl border border-white/15 bg-black p-4 flex justify-center overflow-auto">
              <div className="relative">
                <img
                  src={bsaveUrl}
                  alt={bsaveScreen.title}
                  className={`pixelated max-w-full rounded ${crtAspect ? 'crt-aspect my-6' : ''}`}
                />
                {crtScanlines && <div className="absolute inset-0 crt-scanlines" />}
              </div>
            </div>
          </div>
        )}

        {subTab === 'help' && (
          <div className="max-w-6xl mx-auto flex flex-col lg:flex-row gap-4">
            <aside className="w-full lg:w-72 shrink-0 space-y-1.5">
              {Array.from({ length: 7 }, (_, i) => {
                const doc = archive.ega.getHelpDoc(i);
                return (
                  <button
                    key={doc.chunkId}
                    type="button"
                    onClick={() => {
                      setHelpIdx(i);
                      setHelpPageIdx(0);
                    }}
                    className={`w-full text-left px-3 py-2.5 rounded-lg border transition ${
                      helpIdx === i
                        ? 'bg-[#55FFFF]/15 border-[#55FFFF]/50 text-white'
                        : 'bg-[#11141C] border-white/10 text-slate-300 hover:border-white/25'
                    }`}
                  >
                    <div className="text-xs font-semibold">{doc.title}</div>
                    <div className="text-[10px] font-mono text-slate-400 mt-0.5">
                      Chunk #{doc.chunkId} • {doc.rawText.length} chars
                    </div>
                  </button>
                );
              })}
            </aside>

            <div className="flex-1 rounded-xl border border-white/10 bg-[#11141C] p-4 space-y-3">
              <div className="flex flex-wrap items-center justify-between gap-2">
                <div>
                  <h3 className="text-sm font-semibold text-white">{helpDoc.title}</h3>
                  <span className="text-[11px] font-mono text-slate-400">
                    Page {safeHelpPage + 1} of {helpPages.length}
                  </span>
                </div>

                <div className="flex items-center gap-1.5">
                  <button
                    type="button"
                    disabled={safeHelpPage === 0}
                    onClick={() => setHelpPageIdx((p) => Math.max(0, p - 1))}
                    className="p-1.5 rounded bg-white/5 border border-white/10 text-slate-300 disabled:opacity-30"
                  >
                    <ChevronLeft className="w-4 h-4" />
                  </button>
                  <button
                    type="button"
                    disabled={safeHelpPage >= helpPages.length - 1}
                    onClick={() => setHelpPageIdx((p) => Math.min(helpPages.length - 1, p + 1))}
                    className="p-1.5 rounded bg-white/5 border border-white/10 text-slate-300 disabled:opacity-30"
                  >
                    <ChevronRight className="w-4 h-4" />
                  </button>
                  <button
                    type="button"
                    onClick={() => setHelpRawMode((r) => !r)}
                    className={`px-2.5 py-1 rounded text-xs font-medium border ${
                      helpRawMode
                        ? 'bg-[#FFFF55]/15 border-[#FFFF55]/40 text-[#FFFF55]'
                        : 'bg-black/30 border-white/10 text-slate-300'
                    }`}
                  >
                    {helpRawMode ? 'Rendered EGA Page' : 'Raw ^Markup'}
                  </button>
                  <button
                    type="button"
                    onClick={() =>
                      downloadImageDataPng(
                        helpPageImage,
                        `keen4_help_${helpDoc.chunkId}_p${safeHelpPage + 1}.png`,
                      )
                    }
                    className="px-2.5 py-1 rounded bg-[#55FFFF]/15 border border-[#55FFFF]/40 text-[#55FFFF] text-xs font-medium flex items-center gap-1"
                  >
                    <Download className="w-3.5 h-3.5" /> PNG
                  </button>
                </div>
              </div>

              {helpRawMode ? (
                <pre className="p-4 rounded-lg bg-black/60 border border-white/10 text-xs font-mono text-slate-200 whitespace-pre-wrap max-h-[520px] overflow-auto">
                  {helpPages[safeHelpPage]}
                </pre>
              ) : (
                <div className="rounded-lg bg-black border border-white/10 p-4 flex justify-center">
                  <div className="relative">
                    <img
                      src={imageDataToDataUrl(helpPageImage)}
                      alt=""
                      style={{ width: 640, height: 400 }}
                      className={`pixelated max-w-full rounded border border-white/15 ${
                        crtAspect ? 'crt-aspect my-6' : ''
                      }`}
                    />
                    {crtScanlines && <div className="absolute inset-0 crt-scanlines" />}
                  </div>
                </div>
              )}
            </div>
          </div>
        )}

        {subTab === 'strings' && (
          <div className="max-w-5xl mx-auto space-y-5">
            <div className="rounded-xl border border-white/10 bg-[#11141C] p-5 space-y-2">
              <h3 className="text-sm font-semibold text-[#FFFF55]">
                Intro Story Scroller (KEEN4 Image @ 0x1F320)
              </h3>
              <p className="text-xs font-mono text-slate-200 whitespace-pre-line leading-relaxed">
                {archive.strings.introStory}
              </p>
            </div>

            <div className="rounded-xl border border-white/10 bg-[#11141C] p-5 space-y-3">
              <h3 className="text-sm font-semibold text-[#55FFFF]">
                Council Janitor Ending Dialogue (0x1FA60)
              </h3>
              <div className="grid grid-cols-1 md:grid-cols-2 gap-3">
                {archive.strings.janitorDialogue.map((line, i) => (
                  <div
                    key={i}
                    className="rounded-lg bg-black/40 border border-white/10 p-3 text-xs font-mono text-slate-200 whitespace-pre-line"
                  >
                    {line}
                  </div>
                ))}
              </div>
            </div>

            <div className="rounded-xl border border-white/10 bg-[#11141C] overflow-hidden">
              <div className="px-5 py-3 border-b border-white/10">
                <h3 className="text-sm font-semibold text-white">
                  Level Names &amp; Entry Texts (0..19)
                </h3>
              </div>
              <div className="divide-y divide-white/5">
                {archive.strings.levels.map((lvl) => (
                  <div
                    key={lvl.mapIndex}
                    className="px-5 py-3 flex flex-col sm:flex-row sm:items-center justify-between gap-3"
                  >
                    <div className="space-y-0.5">
                      <div className="text-xs font-semibold text-white">
                        <span className="font-mono text-[#55FFFF] mr-2">
                          #{String(lvl.mapIndex).padStart(2, '0')}
                        </span>
                        {lvl.name}
                      </div>
                      <div className="text-xs font-mono text-slate-400 whitespace-pre-line">
                        {lvl.entryText}
                      </div>
                    </div>
                    <button
                      type="button"
                      onClick={() => onOpenMap(lvl.mapIndex)}
                      className="shrink-0 px-3 py-1.5 rounded-lg bg-[#55FF55]/15 border border-[#55FF55]/40 text-[#55FF55] text-xs font-medium flex items-center gap-1.5 hover:bg-[#55FF55]/25"
                    >
                      <MapIcon className="w-3.5 h-3.5" /> Open Map
                    </button>
                  </div>
                ))}
              </div>
            </div>
          </div>
        )}

        {subTab === 'demos' && activeDemo && (
          <div className="max-w-5xl mx-auto space-y-4">
            <div className="flex flex-wrap items-center justify-between gap-2">
              <div className="flex flex-wrap gap-1.5">
                {demos.map((d) => (
                  <button
                    key={d.chunkId}
                    type="button"
                    onClick={() => setDemoIdx(d.index)}
                    className={`px-3 py-1.5 rounded-lg text-xs font-medium border ${
                      demoIdx === d.index
                        ? 'bg-[#55FFFF]/15 border-[#55FFFF]/50 text-[#55FFFF]'
                        : 'bg-[#11141C] border-white/10 text-slate-300'
                    }`}
                  >
                    Demo #{d.index} ({archive.strings.levels[d.mapNum]?.name ?? `Map ${d.mapNum}`})
                  </button>
                ))}
              </div>

              <button
                type="button"
                onClick={() => onOpenMap(activeDemo.mapNum)}
                className="px-3 py-1.5 rounded-lg bg-[#55FF55]/15 border border-[#55FF55]/40 text-[#55FF55] text-xs font-medium flex items-center gap-1.5"
              >
                <MapIcon className="w-3.5 h-3.5" /> View Map #{activeDemo.mapNum}
              </button>
            </div>

            <div className="rounded-xl border border-white/10 bg-[#11141C] p-4 space-y-3">
              <div className="flex flex-wrap items-center justify-between gap-2">
                <div className="text-xs font-mono text-slate-300">
                  Chunk #{activeDemo.chunkId} • Map #{activeDemo.mapNum} (
                  {archive.strings.levels[activeDemo.mapNum]?.name}) • {activeDemo.events.length}{' '}
                  RLE frames • {activeDemo.totalTicks} ticks ({(activeDemo.totalTicks / 70).toFixed(1)}s @ 70 Hz)
                </div>
              </div>

              {/* Input Piano-Roll Timeline */}
              <div className="space-y-1.5 pt-2">
                {(
                  [
                    ['Left (dx=-1)', (e: (typeof activeDemo.events)[0]) => e.dx < 0, '#55FFFF'],
                    ['Right (dx=+1)', (e: (typeof activeDemo.events)[0]) => e.dx > 0, '#55FF55'],
                    ['Up/Down (dy)', (e: (typeof activeDemo.events)[0]) => e.dy !== 0, '#7799FF'],
                    ['Jump', (e: (typeof activeDemo.events)[0]) => e.jump, '#FFFF55'],
                    ['Pogo', (e: (typeof activeDemo.events)[0]) => e.pogo, '#FF55FF'],
                    ['Fire Stunner', (e: (typeof activeDemo.events)[0]) => e.fire, '#FF5555'],
                  ] as const
                ).map(([label, pred, color]) => (
                  <div key={label} className="flex items-center gap-3">
                    <span className="w-28 text-[11px] font-mono text-slate-400 shrink-0">
                      {label}
                    </span>
                    <div className="flex-1 h-5 rounded bg-black/50 border border-white/10 overflow-hidden flex">
                      {activeDemo.events.map((ev, idx) => (
                        <div
                          key={idx}
                          style={{
                            width: `${(ev.ticks / Math.max(1, activeDemo.totalTicks)) * 100}%`,
                            backgroundColor: pred(ev) ? color : 'transparent',
                          }}
                          title={`Tick span: ${ev.ticks}`}
                        />
                      ))}
                    </div>
                  </div>
                ))}
              </div>
            </div>
          </div>
        )}
      </div>
    </div>
  );
};
