import React, { useEffect, useMemo, useRef, useState } from 'react';
import { FileText, Map as MapIcon, Music, Search, Volume2, X } from 'lucide-react';
import type { Keen4Archive } from '../formats/loader';
import { OFFICIAL_SONG_NAMES } from '../formats/strings';
import { SFX_NAMES } from '../formats/audio';
import { HELP_DOC_TITLES } from '../formats/egagraph';
import type { StudioTab } from './OverviewView';

export interface SpotlightAction {
  id: string;
  category: string;
  label: string;
  detail: string;
  tab: StudioTab;
  mapIndex?: number;
  songIndex?: number;
  sfxIndex?: number;
}

interface SpotlightModalProps {
  open: boolean;
  onClose: () => void;
  archive: Keen4Archive;
  onSelect: (action: SpotlightAction) => void;
}

export const SpotlightModal: React.FC<SpotlightModalProps> = ({
  open,
  onClose,
  archive,
  onSelect,
}) => {
  const [query, setQuery] = useState('');
  const [cursor, setCursor] = useState(0);
  const inputRef = useRef<HTMLInputElement>(null);

  useEffect(() => {
    if (open) {
      setQuery('');
      setCursor(0);
      setTimeout(() => inputRef.current?.focus(), 10);
    }
  }, [open]);

  const items = useMemo<SpotlightAction[]>(() => {
    const all: SpotlightAction[] = [];

    archive.strings.levels.forEach((lvl) => {
      all.push({
        id: `map-${lvl.mapIndex}`,
        category: 'Map',
        label: lvl.name,
        detail: `Level #${lvl.mapIndex}`,
        tab: 'maps',
        mapIndex: lvl.mapIndex,
      });
    });

    OFFICIAL_SONG_NAMES.forEach((song) => {
      all.push({
        id: `song-${song.index}`,
        category: 'Music',
        label: song.title,
        detail: `IMF Track #${song.index} • ${song.composer}`,
        tab: 'audio',
        songIndex: song.index,
      });
    });

    SFX_NAMES.forEach((name, idx) => {
      all.push({
        id: `sfx-${idx}`,
        category: 'SFX',
        label: name,
        detail: `Sound #${idx} (AdLib + PC Speaker)`,
        tab: 'audio',
        sfxIndex: idx,
      });
    });

    Object.entries(HELP_DOC_TITLES).forEach(([chunkId, title]) => {
      all.push({
        id: `help-${chunkId}`,
        category: 'Doc',
        label: title,
        detail: `Help Chunk #${chunkId}`,
        tab: 'texts',
      });
    });

    all.push(
      { id: 'studio-editor', category: 'Studio', label: 'Level Editor (Oracle Forge)', detail: '3-Plane Editor + Byte-Exact GAMEMAPS Import/Export', tab: 'editor' },
      { id: 'studio-pics', category: 'Studio', label: 'Pics & Terminator Intros', detail: '115 Pics + 3 PicM + 2 Scrollers', tab: 'graphics' },
      { id: 'studio-spr', category: 'Studio', label: 'Sprites & Animation Sequencer', detail: '397 Masked Sprites', tab: 'sprites' },
      { id: 'studio-tiles', category: 'Studio', label: '18-Column Tilesheets & Tileinfo', detail: '4,336 BG & FG Tiles', tab: 'tilesets' },
      { id: 'studio-fonts', category: 'Studio', label: 'Proportional EGA Fonts Playground', detail: '3 Bitmap Fonts', tab: 'fonts' },
    );

    return all;
  }, [archive]);

  const filtered = useMemo(() => {
    if (!query.trim()) return items.slice(0, 14);
    const q = query.toLowerCase();
    return items
      .filter(
        (i) =>
          i.label.toLowerCase().includes(q) ||
          i.detail.toLowerCase().includes(q) ||
          i.category.toLowerCase().includes(q),
      )
      .slice(0, 16);
  }, [items, query]);

  if (!open) return null;

  return (
    <div
      className="fixed inset-0 z-50 bg-black/70 backdrop-blur-sm flex items-start justify-center pt-20 p-4"
      onClick={onClose}
    >
      <div
        className="w-full max-w-xl rounded-2xl border border-white/15 bg-[#11141C] shadow-2xl overflow-hidden"
        onClick={(e) => e.stopPropagation()}
      >
        <div className="flex items-center gap-3 px-4 py-3 border-b border-white/10">
          <Search className="w-4 h-4 text-[#55FFFF]" />
          <input
            ref={inputRef}
            type="text"
            value={query}
            onChange={(e) => {
              setQuery(e.target.value);
              setCursor(0);
            }}
            onKeyDown={(e) => {
              if (e.key === 'Escape') onClose();
              if (e.key === 'ArrowDown') {
                e.preventDefault();
                setCursor((c) => Math.min(filtered.length - 1, c + 1));
              }
              if (e.key === 'ArrowUp') {
                e.preventDefault();
                setCursor((c) => Math.max(0, c - 1));
              }
              if (e.key === 'Enter' && filtered[cursor]) {
                onSelect(filtered[cursor]);
                onClose();
              }
            }}
            placeholder="Jump to any level, song, SFX, graphic, font, or document..."
            className="flex-1 bg-transparent text-sm text-white placeholder:text-slate-500 focus:outline-none"
          />
          <button type="button" onClick={onClose} className="text-slate-400 hover:text-white">
            <X className="w-4 h-4" />
          </button>
        </div>

        <div className="max-h-96 overflow-y-auto p-2 space-y-0.5">
          {filtered.map((item, idx) => (
            <button
              key={item.id}
              type="button"
              onClick={() => {
                onSelect(item);
                onClose();
              }}
              className={`w-full text-left px-3 py-2 rounded-lg flex items-center justify-between gap-3 transition ${
                idx === cursor ? 'bg-[#55FFFF]/15 text-white' : 'text-slate-300 hover:bg-white/5'
              }`}
            >
              <div className="flex items-center gap-2.5 min-w-0">
                {item.category === 'Map' ? (
                  <MapIcon className="w-4 h-4 text-[#55FF55] shrink-0" />
                ) : item.category === 'Music' ? (
                  <Music className="w-4 h-4 text-[#FFFF55] shrink-0" />
                ) : item.category === 'SFX' ? (
                  <Volume2 className="w-4 h-4 text-[#FF55FF] shrink-0" />
                ) : (
                  <FileText className="w-4 h-4 text-[#55FFFF] shrink-0" />
                )}
                <div className="min-w-0">
                  <div className="text-xs font-semibold truncate">{item.label}</div>
                  <div className="text-[11px] font-mono text-slate-400 truncate">{item.detail}</div>
                </div>
              </div>
              <span className="text-[10px] font-mono px-2 py-0.5 rounded bg-black/40 border border-white/10 text-slate-400 shrink-0">
                {item.category}
              </span>
            </button>
          ))}
        </div>
      </div>
    </div>
  );
};
