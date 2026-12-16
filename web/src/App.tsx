import React, { useEffect, useState } from 'react';
import {
  FileText,
  Film,
  FolderOpen,
  Grid3X3,
  Image as ImageIcon,
  LayoutDashboard,
  Map as MapIcon,
  Monitor,
  Music,
  Paintbrush,
  Play,
  Search,
  Tv,
  Type,
} from 'lucide-react';
import { loadFromLocalMiddleware, type Keen4Archive } from './formats/loader';
import { parseEditableMapSet, type EditableMapSet } from './formats/gamemapsCodec';
import { PALETTE_PRESETS, type PalettePresetId } from './formats/palette';
import { OverviewView, type StudioTab } from './components/OverviewView';
import { MapsView } from './components/MapsView';
import { LevelEditorView } from './components/LevelEditorView';
import { GraphicsView } from './components/GraphicsView';
import { SpritesView } from './components/SpritesView';
import { TilesetsView } from './components/TilesetsView';
import { AudioView } from './components/AudioView';
import { FontsView } from './components/FontsView';
import { TextsView } from './components/TextsView';
import { MiniAudioDock } from './components/MiniAudioDock';
import { SpotlightModal, type SpotlightAction } from './components/SpotlightModal';
import { LoadFilesModal } from './components/LoadFilesModal';
import { audioEngine } from './audio/audioEngine';
import { synthesizeAdLibSfx, synthesizeImfMusic } from './audio/opl2Synth';
import { OFFICIAL_SONG_NAMES } from './formats/strings';
import { SFX_NAMES } from './formats/audio';

const NAV_ITEMS: {
  id: StudioTab;
  label: string;
  badge?: string;
  icon: React.ComponentType<{ className?: string }>;
}[] = [
  { id: 'overview', label: 'Overview', icon: LayoutDashboard },
  { id: 'maps', label: 'Maps', badge: '20', icon: MapIcon },
  { id: 'editor', label: 'Level Editor', badge: 'FORGE', icon: Paintbrush },
  { id: 'graphics', label: 'Graphics', badge: '120', icon: ImageIcon },
  { id: 'sprites', label: 'Sprites', badge: '397', icon: Film },
  { id: 'tilesets', label: 'Tilesets', badge: '4.3k', icon: Grid3X3 },
  { id: 'audio', label: 'Audio', badge: '110', icon: Music },
  { id: 'fonts', label: 'Fonts', badge: '3', icon: Type },
  { id: 'texts', label: 'Texts & Demos', icon: FileText },
];

export function App() {
  const [archive, setArchive] = useState<Keen4Archive | null>(null);
  const [loading, setLoading] = useState(true);
  const [loadError, setLoadError] = useState<string | null>(null);
  const [showLoadModal, setShowLoadModal] = useState(false);

  const [activeTab, setActiveTab] = useState<StudioTab>('overview');
  const [selectedMap, setSelectedMap] = useState(0);
  const [editableMapSet, setEditableMapSet] = useState<EditableMapSet | null>(null);
  const [paletteId, setPaletteId] = useState<PalettePresetId>('ega');
  const [crtAspect, setCrtAspect] = useState(false);
  const [crtScanlines, setCrtScanlines] = useState(false);
  const [spotlightOpen, setSpotlightOpen] = useState(false);

  const createFreshEditableMapSet = (arc: Keen4Archive): EditableMapSet =>
    parseEditableMapSet(
      arc.maps.rawMaps,
      arc.maps.headerOffsets,
      arc.maps.rlewTag,
      arc.maps.rawTileInfo,
    );

  useEffect(() => {
    let cancelled = false;
    loadFromLocalMiddleware()
      .then((arc) => {
        if (!cancelled) {
          setArchive(arc);
          setEditableMapSet(createFreshEditableMapSet(arc));
          setLoading(false);
        }
      })
      .catch((err) => {
        if (!cancelled) {
          setLoadError(err instanceof Error ? err.message : String(err));
          setLoading(false);
          setShowLoadModal(true);
        }
      });
    return () => {
      cancelled = true;
    };
  }, []);

  // Global Cmd+K / Ctrl+K Spotlight shortcut
  useEffect(() => {
    const onKey = (e: KeyboardEvent) => {
      if ((e.metaKey || e.ctrlKey) && e.key.toLowerCase() === 'k') {
        e.preventDefault();
        setSpotlightOpen((o) => !o);
      }
    };
    window.addEventListener('keydown', onKey);
    return () => window.removeEventListener('keydown', onKey);
  }, []);

  const handleOpenMap = (mapIdx: number) => {
    setSelectedMap(mapIdx);
    setActiveTab('maps');
  };

  const handleSpotlightSelect = (action: SpotlightAction) => {
    setActiveTab(action.tab);
    if (action.mapIndex !== undefined) {
      setSelectedMap(action.mapIndex);
    }
    if (action.songIndex !== undefined && archive) {
      const tr = archive.audio.musicTracks[action.songIndex];
      const res = synthesizeImfMusic(tr.commands, tr.totalTicks);
      audioEngine.playTrack(
        {
          id: `imf-${tr.index}`,
          title: OFFICIAL_SONG_NAMES[tr.index]?.title ?? `Track ${tr.index}`,
          subtitle: `IMF Track #${tr.index} • Chunk ${tr.chunkId}`,
          kind: 'imf',
          chunkId: tr.chunkId,
          duration: res.duration,
          sampleRate: res.sampleRate,
          samples: res.samples,
          telemetry: res.telemetry,
        },
        { loop: true },
      );
    }
    if (action.sfxIndex !== undefined && archive) {
      const sfx = archive.audio.adLibSounds[action.sfxIndex];
      const res = synthesizeAdLibSfx(sfx);
      audioEngine.playTrack(
        {
          id: `adlib-sfx-${action.sfxIndex}`,
          title: `${SFX_NAMES[action.sfxIndex] ?? `SFX ${action.sfxIndex}`} (AdLib OPL2)`,
          subtitle: `Chunk ${sfx.chunkId} • 140 Hz`,
          kind: 'adlib-sfx',
          chunkId: sfx.chunkId,
          duration: res.duration,
          sampleRate: res.sampleRate,
          samples: res.samples,
          telemetry: res.telemetry,
        },
        { loop: false },
      );
    }
  };

  return (
    <div className="h-screen w-screen flex flex-col bg-[#0B0D12] text-[#E6E9F0] overflow-hidden">
      {/* Top Command Bar */}
      <header className="h-12 shrink-0 border-b border-white/10 bg-[#11141C] px-3 flex items-center justify-between gap-3">
        <div className="flex items-center gap-3">
          <div className="flex items-center gap-2">
            <span className="px-2 py-0.5 rounded bg-[#55FFFF]/15 border border-[#55FFFF]/40 text-[#55FFFF] text-xs font-mono font-bold tracking-wider">
              ORACLE // CK4
            </span>
            <span className="hidden md:inline text-xs text-slate-400">
              Commander Keen 4 v1.4 EGA Asset Studio
            </span>
          </div>
        </div>

        {/* Spotlight Trigger */}
        {archive && (
          <button
            type="button"
            onClick={() => setSpotlightOpen(true)}
            className="flex items-center justify-between gap-6 px-3 py-1.5 rounded-lg bg-black/40 border border-white/10 hover:border-[#55FFFF]/50 text-xs text-slate-400 hover:text-white transition min-w-[210px] sm:min-w-[290px]"
          >
            <span className="flex items-center gap-2">
              <Search className="w-3.5 h-3.5 text-[#55FFFF]" />
              Search maps, SFX, songs, sprites...
            </span>
            <kbd className="px-1.5 py-0.5 rounded bg-white/10 text-[10px] font-mono text-slate-300">
              ⌘K
            </kbd>
          </button>
        )}

        {/* Display & File Controls */}
        <div className="flex items-center gap-1.5">
          <select
            value={paletteId}
            onChange={(e) => setPaletteId(e.target.value as PalettePresetId)}
            className="px-2 py-1 rounded bg-black/40 border border-white/10 text-xs text-slate-200 focus:outline-none"
            title="EGA Color Palette Preset"
          >
            {Object.values(PALETTE_PRESETS).map((p) => (
              <option key={p.id} value={p.id}>
                {p.label}
              </option>
            ))}
          </select>

          <button
            type="button"
            onClick={() => setCrtAspect((a) => !a)}
            title="Toggle authentic 4:3 CRT pixel aspect ratio (1.2x vertical)"
            className={`px-2 py-1 rounded text-xs font-mono border flex items-center gap-1 ${
              crtAspect
                ? 'bg-[#FFFF55]/15 border-[#FFFF55]/45 text-[#FFFF55]'
                : 'bg-black/30 border-white/10 text-slate-400 hover:text-white'
            }`}
          >
            <Tv className="w-3.5 h-3.5" />
            4:3
          </button>

          <button
            type="button"
            onClick={() => setCrtScanlines((s) => !s)}
            title="Toggle CRT scanlines"
            className={`px-2 py-1 rounded text-xs font-mono border flex items-center gap-1 ${
              crtScanlines
                ? 'bg-[#55FFFF]/15 border-[#55FFFF]/45 text-[#55FFFF]'
                : 'bg-black/30 border-white/10 text-slate-400 hover:text-white'
            }`}
          >
            <Monitor className="w-3.5 h-3.5" />
            CRT
          </button>

          <button
            type="button"
            onClick={() => setShowLoadModal(true)}
            className="px-2.5 py-1 rounded bg-white/5 border border-white/10 text-xs text-slate-200 hover:bg-white/10 flex items-center gap-1.5"
            title="Load retail Keen 4 files manually"
          >
            <FolderOpen className="w-3.5 h-3.5 text-[#55FFFF]" />
            <span className="hidden sm:inline">Load Files</span>
          </button>

          <a
            href="./game.html"
            className="px-2.5 py-1 rounded bg-[#55FFFF]/15 border border-[#55FFFF]/45 text-xs font-semibold text-[#55FFFF] hover:bg-[#55FFFF]/25 flex items-center gap-1.5 transition shadow-[0_0_12px_rgba(85,255,255,0.2)]"
            title="Launch ORACLE PLAY // CK4 (Rust + Bevy WASM)"
          >
            <Play className="w-3.5 h-3.5 fill-current" />
            <span className="hidden sm:inline">Play Keen 4</span>
          </a>
        </div>
      </header>

      {/* Workspace Body */}
      <div className="flex-1 flex min-h-0 overflow-hidden">
        {/* Left Navigation Rail */}
        <nav className="w-44 shrink-0 border-r border-white/10 bg-[#11141C] p-2 flex flex-col gap-1 overflow-y-auto">
          {NAV_ITEMS.map((item) => {
            const Icon = item.icon;
            const active = activeTab === item.id;
            return (
              <button
                key={item.id}
                type="button"
                disabled={!archive}
                onClick={() => setActiveTab(item.id)}
                className={`w-full px-2.5 py-2 rounded-lg text-xs font-medium flex items-center justify-between gap-2 transition ${
                  active
                    ? 'bg-[#55FFFF]/15 text-[#55FFFF] border border-[#55FFFF]/40'
                    : 'text-slate-300 hover:bg-white/5 border border-transparent disabled:opacity-40'
                }`}
              >
                <span className="flex items-center gap-2 truncate">
                  <Icon className="w-4 h-4 shrink-0" />
                  <span className="truncate">{item.label}</span>
                </span>
                {item.badge && (
                  <span className="text-[10px] font-mono px-1.5 py-0.2 rounded bg-black/40 text-slate-400">
                    {item.badge}
                  </span>
                )}
              </button>
            );
          })}
        </nav>

        {/* Active Studio Canvas */}
        <main className="flex-1 min-w-0 min-h-0 overflow-hidden bg-[#0B0D12]">
          {loading && (
            <div className="h-full flex flex-col items-center justify-center gap-3 text-slate-400">
              <div className="w-8 h-8 rounded-full border-2 border-[#55FFFF] border-t-transparent animate-spin" />
              <div className="text-xs font-mono">Unpacking Keen 4 binary archives...</div>
            </div>
          )}

          {!loading && !archive && (
            <div className="h-full flex flex-col items-center justify-center gap-3 p-6 text-center">
              <div className="text-sm font-semibold text-white">No Keen 4 Archives Loaded</div>
              <p className="text-xs text-slate-400 max-w-md">{loadError}</p>
              <button
                type="button"
                onClick={() => setShowLoadModal(true)}
                className="px-4 py-2 rounded-lg bg-[#55FFFF] text-[#0B0D12] font-semibold text-xs"
              >
                Load KEEN4 Files
              </button>
            </div>
          )}

          {archive && activeTab === 'overview' && (
            <OverviewView
              archive={archive}
              paletteId={paletteId}
              onNavigate={setActiveTab}
              onOpenMap={handleOpenMap}
            />
          )}
          {archive && activeTab === 'maps' && (
            <MapsView
              archive={archive}
              paletteId={paletteId}
              selectedMap={selectedMap}
              onSelectMap={setSelectedMap}
              onEditMap={(idx) => {
                setSelectedMap(idx);
                setActiveTab('editor');
              }}
              crtScanlines={crtScanlines}
            />
          )}
          {archive && editableMapSet && activeTab === 'editor' && (
            <LevelEditorView
              archive={archive}
              paletteId={paletteId}
              crtScanlines={crtScanlines}
              mapSet={editableMapSet}
              selectedMap={selectedMap}
              onSelectMap={setSelectedMap}
              onUpdateMapSet={(updater) =>
                setEditableMapSet((prev) => (prev ? updater(prev) : prev))
              }
              onResetMapSet={() => setEditableMapSet(createFreshEditableMapSet(archive))}
            />
          )}
          {archive && activeTab === 'graphics' && (
            <GraphicsView
              archive={archive}
              paletteId={paletteId}
              crtAspect={crtAspect}
              crtScanlines={crtScanlines}
            />
          )}
          {archive && activeTab === 'sprites' && (
            <SpritesView
              archive={archive}
              paletteId={paletteId}
              crtAspect={crtAspect}
              crtScanlines={crtScanlines}
            />
          )}
          {archive && activeTab === 'tilesets' && (
            <TilesetsView archive={archive} paletteId={paletteId} />
          )}
          {archive && activeTab === 'audio' && (
            <AudioView archive={archive} onOpenMap={handleOpenMap} />
          )}
          {archive && activeTab === 'fonts' && (
            <FontsView archive={archive} paletteId={paletteId} />
          )}
          {archive && activeTab === 'texts' && (
            <TextsView
              archive={archive}
              paletteId={paletteId}
              crtAspect={crtAspect}
              crtScanlines={crtScanlines}
              onOpenMap={handleOpenMap}
            />
          )}
        </main>
      </div>

      {/* Persistent Audio Dock */}
      <MiniAudioDock onOpenAudioStudio={() => setActiveTab('audio')} />

      {/* Modals */}
      {archive && (
        <SpotlightModal
          open={spotlightOpen}
          onClose={() => setSpotlightOpen(false)}
          archive={archive}
          onSelect={handleSpotlightSelect}
        />
      )}

      <LoadFilesModal
        open={showLoadModal}
        canDismiss={archive !== null}
        errorMessage={archive ? null : loadError}
        onClose={() => setShowLoadModal(false)}
        onLoaded={(arc) => {
          setArchive(arc);
          setEditableMapSet(createFreshEditableMapSet(arc));
          setLoadError(null);
        }}
      />
    </div>
  );
}

export default App;
