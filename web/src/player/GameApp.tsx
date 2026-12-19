import {
  useCallback,
  useEffect,
  useMemo,
  useRef,
  useState,
  type PointerEvent as ReactPointerEvent,
} from 'react';
import {
  applyAssist,
  applyAudioSettings,
  applyCheats,
  applyDebug,
  applyDisplaySettings,
  applyKeyBindings,
  getGfxState,
  getTelemetry,
  grantCheatItems,
  hdDebugPack,
  hdPick,
  hdPickSupported,
  hdSupported,
  hasVaultFilesInIdb,
  hotSwapGamemaps,
  initEngineAndStart,
  loadStateJson,
  loadVaultFilesFromIdb,
  openHelpScreens,
  openHighScores,
  openPaddleWar,
  openStatusScreen,
  playIntroSequence,
  returnToWorldMap,
  saveStateWithThumbnail,
  saveVaultFilesToIdb,
  setGfx as setEngineGfx,
  setKeyboardCapture,
  setPlayback,
  setVirtualInputMask,
  startNewGame,
  stepSingleFrame,
  warpToLevel,
  winCurrentLevel,
} from './bridge';
import { webAudioStreamer } from './audioBridge';
import { PALETTE_PRESETS, type PalettePresetId } from '../formats/palette';
import { CheatDebugDrawer } from './CheatDebugDrawer';
import { ControlsModal } from './ControlsModal';
import { DisplayAudioModal } from './DisplayAudioModal';
import { FileVaultOverlay, type LoadedFileSet } from './FileVaultOverlay';
import { GraphicsDock, type PickState } from './GraphicsDock';
import { LevelWarpModal } from './LevelWarpModal';
import { SaveStateDrawer } from './SaveStateDrawer';
import { SplitHandle } from './SplitHandle';
import {
  GFX_MODE_LABEL,
  nextModeForToggle,
  percentOf,
  readGfxLs,
  toggleSplit,
  writeGfxLs,
  type GfxMode,
  type GfxSettings,
  type GfxState,
} from './gfx';
import {
  collectDroppedItems,
  filesFromDirectoryEntry,
  hasDirectoryPicker,
  hasWebkitDirectory,
  itemsFromInputFiles,
  pickDirectory,
  routeDrop,
  type DroppedItem,
} from './packFolder';
import {
  TopControlBar,
  type PackChipActions,
  type PackChipInfo,
  type PackMenuEntry,
  type ShortcutHints,
} from './TopControlBar';
import { TouchControls } from './TouchControls';
import { useGraphicsPack } from './useGraphicsPack';
import {
  CLASSIC_BINDINGS,
  DEFAULT_ASSIST_SETTINGS,
  DEFAULT_AUDIO_SETTINGS,
  DEFAULT_DISPLAY_SETTINGS,
  RESERVED_UI_CODES,
  SUPPORTED_KEY_CODES,
  prettyCode,
  type AspectMode,
  type AssistSettings,
  type AudioSettings,
  type CheatFlags,
  type DebugOverlays,
  type DifficultyMode,
  type DisplaySettings,
  type InitMetadata,
  type KeyBindings,
  type SaveSlotRecord,
  type SfxMode,
  type TelemetrySnapshot,
} from './types';

const LS_BINDINGS = 'oracle_ck4_bindings_v1';
const LS_DISPLAY = 'oracle_ck4_display_v1';
const LS_AUDIO = 'oracle_ck4_audio_v1';
const LS_ASSIST = 'oracle_ck4_assist_v1';
const LS_SLOTS = 'oracle_ck4_saveslots_v1';

const SLOT_COUNT = 6;
const CANVAS_ID = 'ck4-canvas';

// ---------------------------------------------------------------------------
// localStorage helpers (reads are sanitised, writes never throw)
// ---------------------------------------------------------------------------

type LsObject = Record<string, unknown>;

function readLsObject(key: string): LsObject | null {
  try {
    const raw = localStorage.getItem(key);
    if (!raw) return null;
    const parsed: unknown = JSON.parse(raw);
    return parsed && typeof parsed === 'object' && !Array.isArray(parsed)
      ? (parsed as LsObject)
      : null;
  } catch {
    return null;
  }
}

/** Returns false when the value could not be stored (quota, storage disabled). */
function writeLs(key: string, value: unknown): boolean {
  try {
    localStorage.setItem(key, JSON.stringify(value));
    return true;
  } catch (err) {
    console.warn(`Could not write ${key} to localStorage:`, err);
    return false;
  }
}

const bool = (v: unknown, d: boolean) => (typeof v === 'boolean' ? v : d);
const unit = (v: unknown, d: number) =>
  typeof v === 'number' && Number.isFinite(v) ? Math.min(1, Math.max(0, v)) : d;
function oneOf<T extends string>(v: unknown, allowed: readonly T[], d: T): T {
  return typeof v === 'string' && (allowed as readonly string[]).includes(v) ? (v as T) : d;
}

const ASPECT_MODES: readonly AspectMode[] = [
  'auto',
  'widescreen16x9',
  'classic4x3',
  'crt4x3',
  'integer',
];
const SFX_MODES: readonly SfxMode[] = ['adlib', 'pc-speaker', 'off'];
const BINDING_ACTIONS = Object.keys(CLASSIC_BINDINGS) as (keyof KeyBindings)[];

function readDisplayLs(): DisplaySettings {
  const o = readLsObject(LS_DISPLAY) ?? {};
  const d = DEFAULT_DISPLAY_SETTINGS;
  return {
    widescreen: bool(o.widescreen, d.widescreen),
    palette: oneOf(o.palette, Object.keys(PALETTE_PRESETS) as PalettePresetId[], d.palette),
    aspectMode: oneOf(o.aspectMode, ASPECT_MODES, d.aspectMode),
    showScorebox: bool(o.showScorebox, d.showScorebox),
    crtScanlines: bool(o.crtScanlines, d.crtScanlines),
    crtBezel: bool(o.crtBezel, d.crtBezel),
  };
}

function readAudioLs(): AudioSettings {
  const o = readLsObject(LS_AUDIO) ?? {};
  const d = DEFAULT_AUDIO_SETTINGS;
  return {
    masterVolume: unit(o.masterVolume, d.masterVolume),
    musicVolume: unit(o.musicVolume, d.musicVolume),
    sfxVolume: unit(o.sfxVolume, d.sfxVolume),
    muted: bool(o.muted, d.muted),
    sfxMode: oneOf(o.sfxMode, SFX_MODES, d.sfxMode),
    musicEnabled: bool(o.musicEnabled, d.musicEnabled),
    forceSong:
      typeof o.forceSong === 'number' && Number.isInteger(o.forceSong) && o.forceSong >= -1
        ? o.forceSong
        : d.forceSong,
  };
}

function readAssistLs(): AssistSettings {
  const o = readLsObject(LS_ASSIST) ?? {};
  return {
    coyoteTime: bool(o.coyoteTime, DEFAULT_ASSIST_SETTINGS.coyoteTime),
    jumpBuffer: bool(o.jumpBuffer, DEFAULT_ASSIST_SETTINGS.jumpBuffer),
  };
}

function isBindableCode(v: unknown): v is string {
  return typeof v === 'string' && SUPPORTED_KEY_CODES.has(v) && !RESERVED_UI_CODES.has(v);
}

function readBindingsLs(): KeyBindings {
  const o = readLsObject(LS_BINDINGS) ?? {};
  const next = { ...CLASSIC_BINDINGS };
  for (const action of BINDING_ACTIONS) {
    const v = o[action];
    if (isBindableCode(v)) next[action] = v;
  }
  // Every action must have its own key; if fallbacks produced a clash, use the preset.
  const codes = BINDING_ACTIONS.map((a) => next[a]);
  return new Set(codes).size === codes.length ? next : { ...CLASSIC_BINDINGS };
}

function readSlotsLs(): (SaveSlotRecord | null)[] {
  try {
    const raw = localStorage.getItem(LS_SLOTS);
    const parsed: unknown = raw ? JSON.parse(raw) : null;
    const arr = Array.isArray(parsed) ? parsed : [];
    return Array.from({ length: SLOT_COUNT }, (_, i) => {
      const rec = arr[i] as SaveSlotRecord | null | undefined;
      return rec && typeof rec === 'object' && typeof rec.stateJson === 'string' ? rec : null;
    });
  } catch {
    return Array(SLOT_COUNT).fill(null);
  }
}

// ---------------------------------------------------------------------------
// Misc helpers
// ---------------------------------------------------------------------------

function errMsg(err: unknown): string {
  return err instanceof Error ? err.message : String(err);
}

function focusCanvas() {
  document.getElementById(CANVAS_ID)?.focus({ preventScroll: true });
}

/** Wait for the engine to render the next frames (thumbnail is captured from the last frame). */
function nextFrames(n: number): Promise<void> {
  return new Promise((resolve) => {
    const tick = (left: number) => {
      if (left <= 0) resolve();
      else requestAnimationFrame(() => tick(left - 1));
    };
    tick(n);
  });
}

/** Codes bound to game actions (the pause binding is a UI action, handled here). */
function gameActionCodes(b: KeyBindings): Set<string> {
  return new Set(BINDING_ACTIONS.filter((a) => a !== 'pause').map((a) => b[a]));
}

// Workspace auto-detect validation
const MIN_ASSET_BYTES = 16 * 1024; // smallest real file (AUDIO.CK4) is ~33 KB

function looksLikeHtml(bytes: Uint8Array): boolean {
  const head = new TextDecoder('latin1')
    .decode(bytes.subarray(0, 256))
    .trimStart()
    .toLowerCase();
  return (
    head.startsWith('<!doctype') ||
    head.startsWith('<html') ||
    head.startsWith('<head') ||
    head.startsWith('<script')
  );
}

async function fetchWorkspaceAsset(name: string, requireMz = false): Promise<Uint8Array> {
  const res = await fetch(`/@keen4-assets/${name}`);
  if (!res.ok) throw new Error(`HTTP ${res.status} fetching ${name}`);
  if (/text\/html/i.test(res.headers.get('content-type') ?? '')) {
    throw new Error(`${name}: server returned an HTML page, not game data`);
  }
  const bytes = new Uint8Array(await res.arrayBuffer());
  if (bytes.length < MIN_ASSET_BYTES) throw new Error(`${name}: too small (${bytes.length} B)`);
  if (looksLikeHtml(bytes)) throw new Error(`${name}: content is HTML`);
  if (requireMz && !(bytes[0] === 0x4d && bytes[1] === 0x5a)) {
    throw new Error(`${name}: not a DOS executable`);
  }
  return bytes;
}

// File selection
type FileRole = 'exe' | 'ega' | 'maps' | 'audio';
const FILE_ROLES: FileRole[] = ['exe', 'ega', 'maps', 'audio'];
const FILE_ROLE_LABEL: Record<FileRole, string> = {
  exe: 'KEEN4.EXE / KEEN4E.EXE',
  ega: 'EGAGRAPH.CK4',
  maps: 'GAMEMAPS.CK4',
  audio: 'AUDIO.CK4',
};

function fileRole(name: string): FileRole | null {
  switch (name.toUpperCase()) {
    case 'KEEN4.EXE':
    case 'KEEN4E.EXE':
    case 'KEEN4U.EXE':
    case 'KEEN4.BIN':
      return 'exe';
    case 'EGAGRAPH.CK4':
      return 'ega';
    case 'GAMEMAPS.CK4':
      return 'maps';
    case 'AUDIO.CK4':
      return 'audio';
    default:
      return null;
  }
}

type DialogId = 'cheats' | 'controls' | 'displayAudio' | 'warp' | 'save';

export function GameApp() {
  const stageRef = useRef<HTMLDivElement>(null);
  const hotSwapInputRef = useRef<HTMLInputElement>(null);
  const packZipInputRef = useRef<HTMLInputElement>(null);
  const packFolderInputRef = useRef<HTMLInputElement>(null);
  /** A file is being dragged over the page while the game runs. */
  const [packDropActive, setPackDropActive] = useState(false);

  const [workspaceAvailable, setWorkspaceAvailable] = useState(false);
  const [workspaceLoading, setWorkspaceLoading] = useState(true);
  const [workspaceError, setWorkspaceError] = useState<string | null>(null);
  const [hasCachedVault, setHasCachedVault] = useState(false);
  const [readyFiles, setReadyFiles] = useState<LoadedFileSet | null>(null);
  const pendingFilesRef = useRef<Partial<Record<FileRole, File>>>({});

  const [engineRunning, setEngineRunning] = useState(false);
  const engineRunningRef = useRef(false);
  const [launching, setLaunching] = useState(false);
  const [launchError, setLaunchError] = useState<string | null>(null);
  const [meta, setMeta] = useState<InitMetadata | null>(null);
  const [telemetry, setTelemetry] = useState<TelemetrySnapshot | null>(null);
  const telemetryRef = useRef<TelemetrySnapshot | null>(null);
  const [toast, setToast] = useState<string | null>(null);
  const toastTimerRef = useRef<number | null>(null);

  const [bindings, setBindings] = useState<KeyBindings>(readBindingsLs);
  const [display, setDisplay] = useState<DisplaySettings>(readDisplayLs);
  const [audio, setAudio] = useState<AudioSettings>(readAudioLs);
  const audioRef = useRef(audio);
  const [assist, setAssist] = useState<AssistSettings>(readAssistLs);
  const [cheats, setCheats] = useState<CheatFlags>({
    godMode: false,
    jumpCheat: false,
    noClip: false,
  });
  const [debug, setDebug] = useState<DebugOverlays>({
    collisionGrid: false,
    actorHitboxes: false,
    fgPriority: false,
    infoplaneTags: false,
  });

  const [saveSlots, setSaveSlots] = useState<(SaveSlotRecord | null)[]>(readSlotsLs);
  const slotsRef = useRef(saveSlots);
  const [paused, setPaused] = useState(false);
  const pausedRef = useRef(false);
  const speedRef = useRef(1); // UI shows telemetry.speed; this is what we last sent
  const [rewinding, setRewinding] = useState(false); // toolbar hold
  const rewindingRef = useRef(false);
  const [keyRewinding, setKeyRewinding] = useState(false); // bound rewind key held
  const [fullscreen, setFullscreen] = useState(false);
  const [touchEnabled, setTouchEnabled] = useState(false);

  const [hudExpanded, setHudExpanded] = useState(false);

  // HD graphics: requested settings (persisted), engine state (polled while it matters).
  const [gfx, setGfxSettings] = useState<GfxSettings>(readGfxLs);
  const gfxRef = useRef(gfx);
  const lastNonSplitModeRef = useRef<GfxMode>(gfx.mode === 'split' ? 'hd' : gfx.mode);
  const [gfxState, setGfxState] = useState<GfxState | null>(null);
  const gfxStateRef = useRef<GfxState | null>(null);
  const gfxStateJsonRef = useRef('');
  const [hdAvailable, setHdAvailable] = useState(false);
  const hdAvailableRef = useRef(false);
  /** True while an HD pack load is in progress: keeps the graphics state poll running. */
  const hdPackBusyRef = useRef(false);
  const [pickAvailable, setPickAvailable] = useState(false);
  /** Inspect mode: clicks on the game list the assets under the cursor (not persisted). */
  const [inspect, setInspect] = useState(false);
  const [pick, setPick] = useState<PickState | null>(null);

  const [saveDrawerOpen, setSaveDrawerOpen] = useState(false);
  const [warpModalOpen, setWarpModalOpen] = useState(false);
  const [displayAudioOpen, setDisplayAudioOpen] = useState(false);
  const [controlsOpen, setControlsOpen] = useState(false);
  const [cheatsOpen, setCheatsOpen] = useState(false);
  const [rebindListening, setRebindListening] = useState(false);
  const virtualMaskRef = useRef(0);

  const anyModalOpen =
    saveDrawerOpen || warpModalOpen || displayAudioOpen || controlsOpen || cheatsOpen;
  const rewindActive = rewinding || keyRewinding;

  const showToast = useCallback((msg: string) => {
    setToast(msg);
    if (toastTimerRef.current !== null) window.clearTimeout(toastTimerRef.current);
    toastTimerRef.current = window.setTimeout(
      () => {
        toastTimerRef.current = null;
        setToast(null);
      },
      msg.length > 60 ? 4500 : 2400,
    );
  }, []);

  useEffect(
    () => () => {
      if (toastTimerRef.current !== null) window.clearTimeout(toastTimerRef.current);
    },
    [],
  );

  /**
   * Run a bridge call only once the engine is running; failures become a toast
   * (or just a console warning when `quiet`). Never rejects.
   */
  const runEngine = useCallback(
    async (label: string, call: () => Promise<unknown>, quiet = false): Promise<boolean> => {
      if (!engineRunningRef.current) return false;
      try {
        await call();
        return true;
      } catch (err) {
        console.warn(`${label} failed:`, err);
        if (!quiet) showToast(`${label} failed: ${errMsg(err)}`);
        return false;
      }
    },
    [showToast],
  );

  // ----- HD graphics -------------------------------------------------------

  /** Reads the engine's graphics state; re-renders only when it changed. */
  const pullGfxState = useCallback(() => {
    const st = getGfxState();
    const json = st ? JSON.stringify(st) : '';
    if (json === gfxStateJsonRef.current) return;
    gfxStateJsonRef.current = json;
    gfxStateRef.current = st;
    setGfxState(st);
  }, []);

  /** One state read once the engine has rendered with the latest settings. */
  const refreshGfxStateSoon = useCallback(() => {
    void nextFrames(2).then(() => {
      if (engineRunningRef.current) pullGfxState();
    });
  }, [pullGfxState]);

  /** Sends graphics settings to the engine (no-op when unsupported or not running). */
  const applyGfx = useCallback((s: GfxSettings) => {
    if (!engineRunningRef.current) return;
    try {
      setEngineGfx({ mode: s.mode, split: s.split, highlightFallbacks: s.highlightFallbacks });
    } catch (err) {
      console.warn('Graphics settings failed:', err);
    }
  }, []);

  /** Merges, persists and applies graphics settings. */
  const updateGfx = useCallback(
    (patch: Partial<GfxSettings>) => {
      const next = { ...gfxRef.current, ...patch };
      if (next.mode !== 'split') lastNonSplitModeRef.current = next.mode;
      gfxRef.current = next;
      setGfxSettings(next);
      writeGfxLs(next);
      applyGfx(next);
      refreshGfxStateSoon();
    },
    [applyGfx, refreshGfxStateSoon],
  );

  /** Switches the requested mode and says so in the toast. */
  const setGfxMode = useCallback(
    (mode: GfxMode) => {
      if (!hdAvailableRef.current) {
        showToast('HD graphics are not available in this engine build');
        return;
      }
      updateGfx({ mode });
      const noPack = mode !== 'ega' && !gfxStateRef.current?.packLoaded;
      showToast(`Graphics: ${GFX_MODE_LABEL[mode]}${noPack ? ' (no HD pack loaded: showing EGA)' : ''}`);
    },
    [updateGfx, showToast],
  );

  /** Split handle: live updates go to the engine only; the final value is persisted. */
  const handleSplitChange = useCallback(
    (split: number, final: boolean) => {
      if (final) {
        updateGfx({ split });
      } else {
        gfxRef.current = { ...gfxRef.current, split };
        applyGfx(gfxRef.current);
      }
    },
    [updateGfx, applyGfx],
  );

  /** Marks an HD pack load as running (the state poll runs meanwhile) or finished. */
  const setHdPackBusy = useCallback(
    (busy: boolean) => {
      hdPackBusyRef.current = busy;
      if (!busy) refreshGfxStateSoon();
    },
    [refreshGfxStateSoon],
  );

  const getGfx = useCallback(() => gfxRef.current, []);
  const graphicsPack = useGraphicsPack({
    engineRunning,
    hdAvailable,
    getGfx,
    updateGfx,
    setHdPackBusy,
    refreshGfxStateSoon,
    showToast,
  });
  const { unload: unloadPack, refreshReport: refreshPackReport, refreshList: refreshPackList } =
    graphicsPack;

  /** Dev aid: the engine's built-in debug pack (replaces any loaded pack). */
  const handleHdDebugPack = useCallback(
    (scale: number) => {
      if (!engineRunningRef.current) return;
      unloadPack();
      setHdPackBusy(true);
      let ok = false;
      try {
        ok = hdDebugPack(scale);
      } catch (err) {
        console.warn('Debug pack failed:', err);
      }
      if (ok && gfxRef.current.mode === 'ega') updateGfx({ mode: 'hd' });
      showToast(ok ? `Debug pack ${scale}x loaded` : 'Could not load the debug pack');
      void nextFrames(2).then(() => {
        setHdPackBusy(false);
        refreshPackReport();
      });
    },
    [unloadPack, setHdPackBusy, updateGfx, showToast, refreshPackReport],
  );

  const toggleDock = useCallback(() => {
    const open = !gfxRef.current.dockOpen;
    updateGfx({ dockOpen: open });
    if (!open) {
      setInspect(false);
      setPick(null);
    }
  }, [updateGfx]);

  // ----- HD pack sources: pickers and drag-and-drop ---------------------------

  const { openZip, openFolderHandle, openFolderFiles } = graphicsPack;

  /** After a picker or a drop the window and then the game get the keyboard back. */
  const refocusGame = useCallback(() => {
    window.focus();
    focusCanvas();
  }, []);

  const canOpenFolder = useMemo(() => hasDirectoryPicker() || hasWebkitDirectory(), []);

  /** Must run inside a click handler: the picker needs the user activation. */
  const handleOpenFolder = useCallback(() => {
    if (!hasDirectoryPicker()) {
      packFolderInputRef.current?.click();
      return;
    }
    pickDirectory().then(
      (handle) => {
        refocusGame();
        if (handle) void openFolderHandle(handle);
      },
      (err: unknown) => {
        // E.g. a SecurityError inside a cross-origin frame: use the file input instead.
        console.warn('Directory picker failed:', err);
        if (hasWebkitDirectory()) packFolderInputRef.current?.click();
        else showToast(`Could not open the folder: ${errMsg(err)}`);
      },
    );
  }, [openFolderHandle, refocusGame, showToast]);

  const handleOpenZip = useCallback(() => packZipInputRef.current?.click(), []);

  // Dev-only: browser automation cannot drive the directory picker, but it can
  // hand over any directory handle (e.g. one from the origin-private file system).
  useEffect(() => {
    if (!import.meta.env.DEV) return;
    const hook = (window as unknown as { __ck4?: Record<string, unknown> }).__ck4;
    if (hook) hook.openPackFolderHandle = openFolderHandle;
  }, [openFolderHandle]);

  const handlePackDrop = useCallback(
    async (items: DroppedItem[]) => {
      const route = await routeDrop(items);
      switch (route.kind) {
        case 'zip':
          await openZip(route.file);
          break;
        case 'folder-handle':
          await openFolderHandle(route.handle);
          break;
        case 'entry': {
          const files = await filesFromDirectoryEntry(route.entry);
          await openFolderFiles(route.entry.name, files);
          break;
        }
        case 'images':
          showToast('Drop the pack folder or a zip, not single images');
          break;
        default:
          showToast('Drop an HD pack folder or a .zip here to load it');
      }
    },
    [openZip, openFolderHandle, openFolderFiles, showToast],
  );
  const handlePackDropRef = useRef(handlePackDrop);
  handlePackDropRef.current = handlePackDrop;

  // While the game runs, a file dropped anywhere on the page must not navigate
  // away (and lose the session): it is routed to the HD pack loader instead.
  // Before launch the file overlay handles its own drops.
  useEffect(() => {
    if (!engineRunning) return;
    let depth = 0;
    const isFileDrag = (e: DragEvent) => Array.from(e.dataTransfer?.types ?? []).includes('Files');
    const onEnter = (e: DragEvent) => {
      if (!isFileDrag(e)) return;
      e.preventDefault();
      depth++;
      setPackDropActive(true);
    };
    const onOver = (e: DragEvent) => {
      if (!isFileDrag(e)) return;
      e.preventDefault();
      if (e.dataTransfer) e.dataTransfer.dropEffect = 'copy';
      setPackDropActive(true);
    };
    const onLeave = (e: DragEvent) => {
      if (!isFileDrag(e)) return;
      depth = Math.max(0, depth - 1);
      if (depth === 0) setPackDropActive(false);
    };
    const onDrop = (e: DragEvent) => {
      e.preventDefault();
      depth = 0;
      setPackDropActive(false);
      if (!e.dataTransfer || !isFileDrag(e)) return;
      // Every item is captured now: DataTransfer is emptied after the event returns.
      const items = collectDroppedItems(e.dataTransfer);
      refocusGame();
      void handlePackDropRef
        .current(items)
        .catch((err: unknown) => showToast(`Could not load the dropped pack: ${errMsg(err)}`))
        .finally(refocusGame);
    };
    window.addEventListener('dragenter', onEnter);
    window.addEventListener('dragover', onOver);
    window.addEventListener('dragleave', onLeave);
    window.addEventListener('drop', onDrop);
    return () => {
      window.removeEventListener('dragenter', onEnter);
      window.removeEventListener('dragover', onOver);
      window.removeEventListener('dragleave', onLeave);
      window.removeEventListener('drop', onDrop);
      setPackDropActive(false);
    };
  }, [engineRunning, refocusGame, showToast]);

  // Look for new packs whenever the dock opens.
  useEffect(() => {
    if (engineRunning && gfx.dockOpen) void refreshPackList();
  }, [engineRunning, gfx.dockOpen, refreshPackList]);

  /** Inspect click: CSS px relative to the canvas go to the engine; focus stays on the game. */
  const handleInspectPointer = useCallback(
    (e: ReactPointerEvent<HTMLDivElement>) => {
      e.preventDefault();
      const canvas = document.getElementById(CANVAS_ID);
      if (!canvas) return;
      const c = canvas.getBoundingClientRect();
      const o = e.currentTarget.getBoundingClientRect();
      const x = e.clientX - c.left;
      const y = e.clientY - c.top;
      setPick({ x, y, markerX: e.clientX - o.left, markerY: e.clientY - o.top, result: hdPick(x, y) });
      focusCanvas();
    },
    [],
  );

  // Auto-detect local Vite workspace assets. Anything that is not real game data
  // (e.g. the SPA fallback index.html of a production build) counts as unavailable.
  const loadFromWorkspace = useCallback(async (auto = false) => {
    setWorkspaceLoading(true);
    setWorkspaceError(null);
    try {
      const exePromise = fetchWorkspaceAsset('KEEN4.EXE', true)
        .catch(() => fetchWorkspaceAsset('KEEN4E.EXE', true))
        .catch(() => fetchWorkspaceAsset('keen4.bin'));
      const [exe, ega, maps, aud] = await Promise.all([
        exePromise,
        fetchWorkspaceAsset('EGAGRAPH.CK4'),
        fetchWorkspaceAsset('GAMEMAPS.CK4'),
        fetchWorkspaceAsset('AUDIO.CK4'),
      ]);
      const ws: LoadedFileSet = {
        exe,
        ega,
        maps,
        audio: aud,
        sourceLabel: 'local game/ workspace',
      };
      setWorkspaceAvailable(true);
      // The automatic probe must not replace files the user picked in the meantime.
      setReadyFiles((prev) => (auto && prev ? prev : ws));
    } catch (err) {
      console.info('Local game/ workspace not available:', errMsg(err));
      setWorkspaceAvailable(false);
    } finally {
      setWorkspaceLoading(false);
    }
  }, []);

  useEffect(() => {
    void loadFromWorkspace(true);
    hasVaultFilesInIdb()
      .then(setHasCachedVault)
      .catch((err) => console.warn('Vault check failed:', err));
    if ('ontouchstart' in window && window.innerWidth < 900) {
      setTouchEnabled(true);
    }
  }, [loadFromWorkspace]);

  // Successive picks/drops accumulate until all four files are present.
  const handleSelectFiles = useCallback(async (files: FileList | File[]) => {
    setWorkspaceError(null);
    const pending = { ...pendingFilesRef.current };
    const ignored: string[] = [];
    for (const f of Array.from(files)) {
      const role = fileRole(f.name);
      if (role) pending[role] = f;
      else ignored.push(f.name);
    }
    pendingFilesRef.current = pending;

    const missing = FILE_ROLES.filter((r) => !pending[r]);
    if (missing.length > 0) {
      const have = FILE_ROLES.filter((r) => pending[r]).map((r) => pending[r]!.name);
      let msg = `Still missing: ${missing.map((r) => FILE_ROLE_LABEL[r]).join(', ')}.`;
      if (have.length > 0) msg += ` Already selected: ${have.join(', ')}; add the rest.`;
      if (ignored.length > 0) msg += ` Ignored: ${ignored.join(', ')}.`;
      setWorkspaceError(msg);
      return;
    }

    try {
      const [exe, ega, maps, aud] = await Promise.all(
        FILE_ROLES.map((r) => pending[r]!.arrayBuffer().then((b) => new Uint8Array(b))),
      );
      pendingFilesRef.current = {};
      setReadyFiles({ exe, ega, maps, audio: aud, sourceLabel: 'uploaded retail files' });
      try {
        await saveVaultFilesToIdb({ exe, ega, maps, audio: aud });
        setHasCachedVault(true);
      } catch (err) {
        console.warn('Could not cache files in IndexedDB:', err);
      }
    } catch (err) {
      pendingFilesRef.current = {};
      setWorkspaceError(`Could not read the selected files: ${errMsg(err)}. Please select them again.`);
    }
  }, []);

  const handleLoadCachedVault = useCallback(async () => {
    try {
      const cached = await loadVaultFilesFromIdb();
      if (!cached) {
        setWorkspaceError('Vault cache empty.');
        return;
      }
      setReadyFiles({ ...cached, sourceLabel: 'browser IndexedDB vault' });
    } catch (err) {
      setWorkspaceError(`Could not read the browser vault: ${errMsg(err)}`);
    }
  }, []);

  const handleLaunch = async () => {
    if (!readyFiles || launching) return;
    // Before any await: asking for a remembered pack folder needs this click.
    graphicsPack.requestStoredPermission();
    setLaunching(true);
    setLaunchError(null);
    try {
      const m = await initEngineAndStart(
        readyFiles.exe,
        readyFiles.ega,
        readyFiles.maps,
        readyFiles.audio,
        `#${CANVAS_ID}`,
      );
      setMeta(m);
      engineRunningRef.current = true;
      setEngineRunning(true);
      // Apply each saved setting independently: one failure must not skip the others.
      const applied = await Promise.all([
        runEngine('Applying key bindings', () => applyKeyBindings(bindings), true),
        runEngine('Applying display settings', () => applyDisplaySettings(display), true),
        runEngine('Applying audio settings', () => applyAudioSettings(audio), true),
        runEngine('Applying assist settings', () => applyAssist(assist), true),
        runEngine('Applying cheats', () => applyCheats(cheats), true),
        runEngine('Applying debug overlays', () => applyDebug(debug), true),
        runEngine('Applying graphics settings', async () => applyGfx(gfxRef.current), true),
      ]);
      const hdOk = hdSupported();
      hdAvailableRef.current = hdOk;
      setHdAvailable(hdOk);
      setPickAvailable(hdPickSupported());
      refreshGfxStateSoon();
      showToast(
        applied.every(Boolean)
          ? 'Engine booted — Press Space or Enter to begin!'
          : 'Engine booted, but some saved settings could not be applied (see console).',
      );
    } catch (err) {
      setLaunchError(errMsg(err));
    } finally {
      setLaunching(false);
    }
  };

  // Sync telemetry at 15 Hz when engine is running
  useEffect(() => {
    if (!engineRunning) return;
    const id = window.setInterval(async () => {
      try {
        const t = await getTelemetry();
        if (t) {
          telemetryRef.current = t;
          setTelemetry(t);
          if (
            t.sfxMode !== audioRef.current.sfxMode ||
            t.musicEnabled !== audioRef.current.musicEnabled
          ) {
            const synced: AudioSettings = {
              ...audioRef.current,
              sfxMode: t.sfxMode,
              musicEnabled: t.musicEnabled,
            };
            audioRef.current = synced;
            setAudio(synced);
            writeLs(LS_AUDIO, synced);
          }
        }
      } catch {
        // Ignore transient lock frames
      }
      if (gfxRef.current.mode === 'split' || gfxRef.current.dockOpen || hdPackBusyRef.current) {
        pullGfxState();
      }
    }, 66);
    return () => window.clearInterval(id);
  }, [engineRunning, pullGfxState]);

  // GameApp is the single owner of keyboard capture.
  const captureWanted = engineRunning && !anyModalOpen && !rebindListening;
  useEffect(() => {
    if (!engineRunning) return;
    void runEngine('Keyboard capture', () => setKeyboardCapture(captureWanted), true);
  }, [engineRunning, captureWanted, runEngine]);

  // Keys only reach the engine while the canvas has focus: give it back after
  // launch and whenever the last dialog closes.
  useEffect(() => {
    if (engineRunning && !anyModalOpen) focusCanvas();
  }, [engineRunning, anyModalOpen]);

  useEffect(() => {
    if (anyModalOpen) setKeyRewinding(false);
  }, [anyModalOpen]);

  // ----- Save slots -------------------------------------------------------

  /** Applies `update` to the latest slots (never a stale closure) and persists. */
  const commitSlots = useCallback(
    (update: (prev: (SaveSlotRecord | null)[]) => (SaveSlotRecord | null)[]): boolean => {
      const next = update(slotsRef.current);
      slotsRef.current = next;
      setSaveSlots(next);
      return writeLs(LS_SLOTS, next);
    },
    [],
  );

  /** Saves the running game into `slot`, labelled from fresh engine telemetry. Rejects on failure. */
  const saveToSlot = useCallback(
    async (slot: number, doneMsg: string) => {
      const { stateJson, thumbnailUrl } = await saveStateWithThumbnail();
      let t: TelemetrySnapshot | null = null;
      try {
        t = await getTelemetry();
      } catch (err) {
        console.warn('Telemetry for save slot failed:', err);
      }
      t = t ?? telemetryRef.current;
      const rec: SaveSlotRecord = {
        slot,
        timestamp: Date.now(),
        mapIndex: t?.mapIndex ?? 0,
        mapName: t?.mapName ?? 'Commander Keen 4',
        score: t?.score ?? 0,
        lives: t?.lives ?? 3,
        thumbnailUrl,
        stateJson,
      };
      const stored = commitSlots((prev) => {
        const next = [...prev];
        next[slot] = rec;
        return next;
      });
      showToast(
        stored
          ? doneMsg
          : `${doneMsg}, but browser storage is full: this save will be gone after a reload.`,
      );
    },
    [commitSlots, showToast],
  );

  const handleSaveSlot = useCallback(
    (slot: number) => {
      if (!engineRunningRef.current) return;
      saveToSlot(slot, slot === 0 ? 'Quick Saved (Slot 0)' : `Saved to Slot ${slot}`).catch(
        (err) => {
          console.warn('Save failed:', err);
          showToast(`Save failed: ${errMsg(err)}`);
        },
      );
    },
    [saveToSlot, showToast],
  );

  const handleLoadSlot = useCallback(
    (slot: number) => {
      if (!engineRunningRef.current) return;
      const rec = slotsRef.current[slot];
      const name = slot === 0 ? 'quick save' : `Slot ${slot}`;
      if (!rec) {
        showToast(`No ${name} to load`);
        return;
      }
      loadStateJson(rec.stateJson).then(
        () => showToast(slot === 0 ? 'Quick Loaded (Slot 0)' : `Loaded Slot ${slot}`),
        (err) => {
          console.warn('Load failed:', err);
          showToast(`Could not load ${name}: ${errMsg(err)}`);
        },
      );
    },
    [showToast],
  );

  const handleImportJson = useCallback(
    async (slot: number, jsonText: string) => {
      if (!engineRunningRef.current) return;
      try {
        await loadStateJson(jsonText);
      } catch (err) {
        showToast(`Invalid .ck4save: ${errMsg(err)}`);
        return;
      }
      try {
        // Let the engine render the loaded state so the thumbnail matches it.
        await nextFrames(2);
        await saveToSlot(slot, `Imported into Slot ${slot}`);
        setSaveDrawerOpen(false);
      } catch (err) {
        console.warn('Storing imported save failed:', err);
        showToast(`Save loaded, but storing it in Slot ${slot} failed: ${errMsg(err)}`);
      }
    },
    [saveToSlot, showToast],
  );

  // ----- Settings ---------------------------------------------------------

  const updateDisplay = useCallback(
    (next: DisplaySettings) => {
      setDisplay(next);
      writeLs(LS_DISPLAY, next);
      void runEngine('Display settings', () => applyDisplaySettings(next));
    },
    [runEngine],
  );

  const updateAudio = useCallback(
    (next: AudioSettings) => {
      const prev = audioRef.current;
      const patch: Partial<AudioSettings> = {};
      if (next.masterVolume !== prev.masterVolume) patch.masterVolume = next.masterVolume;
      if (next.musicVolume !== prev.musicVolume) patch.musicVolume = next.musicVolume;
      if (next.sfxVolume !== prev.sfxVolume) patch.sfxVolume = next.sfxVolume;
      if (next.muted !== prev.muted) patch.muted = next.muted;
      if (next.sfxMode !== prev.sfxMode) patch.sfxMode = next.sfxMode;
      if (next.musicEnabled !== prev.musicEnabled) patch.musicEnabled = next.musicEnabled;
      if (next.forceSong !== prev.forceSong) patch.forceSong = next.forceSong;
      audioRef.current = next;
      setAudio(next);
      writeLs(LS_AUDIO, next);
      if (Object.keys(patch).length > 0) {
        void runEngine('Audio settings', () => applyAudioSettings(patch));
      }
    },
    [runEngine],
  );

  const updateBindings = useCallback(
    (next: KeyBindings) => {
      setBindings(next);
      writeLs(LS_BINDINGS, next);
      void runEngine('Key bindings', () => applyKeyBindings(next));
    },
    [runEngine],
  );

  const updateAssist = useCallback(
    (next: AssistSettings) => {
      setAssist(next);
      writeLs(LS_ASSIST, next);
      void runEngine('Assist settings', () => applyAssist(next));
    },
    [runEngine],
  );

  const updateCheats = (next: CheatFlags) => {
    setCheats(next);
    void runEngine('Cheats', () => applyCheats(next));
  };

  const updateDebug = (next: DebugOverlays) => {
    setDebug(next);
    void runEngine('Debug overlays', () => applyDebug(next));
  };

  // ----- Playback & toolbar actions ----------------------------------------

  const togglePause = useCallback(() => {
    const next = !pausedRef.current;
    pausedRef.current = next;
    setPaused(next);
    void runEngine('Pause', () => setPlayback(next, speedRef.current, rewindingRef.current));
  }, [runEngine]);

  const stepFrame = useCallback(() => {
    void runEngine('Frame step', stepSingleFrame);
  }, [runEngine]);

  const setRewindHold = useCallback(
    (active: boolean) => {
      rewindingRef.current = active;
      setRewinding(active);
      void runEngine('Rewind', () => setPlayback(pausedRef.current, speedRef.current, active));
    },
    [runEngine],
  );

  const cycleSpeed = useCallback(() => {
    const cur = speedRef.current;
    const next = cur === 1 ? 2 : cur === 2 ? 0.5 : 1;
    speedRef.current = next;
    void runEngine('Speed', () => setPlayback(pausedRef.current, next, rewindingRef.current));
    showToast(`Speed: ${next}x`);
  }, [runEngine, showToast]);

  const toggleMute = useCallback(() => {
    const cur = audioRef.current;
    updateAudio({ ...cur, muted: !cur.muted });
  }, [updateAudio]);

  const toggleFullscreen = useCallback(() => {
    const p = document.fullscreenElement
      ? document.exitFullscreen()
      : stageRef.current?.requestFullscreen();
    p?.catch((err: unknown) => console.warn('Fullscreen toggle failed:', err));
  }, []);

  const closeTopDialog = useCallback((open: Record<DialogId, boolean>) => {
    // F3 can open the cheats drawer on top of another dialog, so close it first.
    if (open.cheats) setCheatsOpen(false);
    else if (open.controls) setControlsOpen(false);
    else if (open.displayAudio) setDisplayAudioOpen(false);
    else if (open.warp) setWarpModalOpen(false);
    else if (open.save) setSaveDrawerOpen(false);
  }, []);

  // ----- Global keyboard shortcuts ------------------------------------------

  // Latest UI state for the window key listener (registered once).
  const uiRef = useRef({
    bindings,
    anyModalOpen,
    rebindListening,
    mode: telemetry?.mode ?? '',
    dialogs: { cheats: false, controls: false, displayAudio: false, warp: false, save: false },
  });
  useEffect(() => {
    uiRef.current = {
      bindings,
      anyModalOpen,
      rebindListening,
      mode: telemetry?.mode ?? '',
      dialogs: {
        cheats: cheatsOpen,
        controls: controlsOpen,
        displayAudio: displayAudioOpen,
        warp: warpModalOpen,
        save: saveDrawerOpen,
      },
    };
  });

  // F2 EGA/HD (Shift+F2 split), F5 Quick Save, F9 Quick Load, F3 Cheats, F11 Fullscreen
  // (reserved, never bindable);
  // pause binding (+ P), "." frame step, L Level Warp, M Mute only when not bound to a game action.
  useEffect(() => {
    if (!engineRunning) return;
    const onKeyDown = (e: KeyboardEvent) => {
      webAudioStreamer.resumeIfNeeded();
      const ui = uiRef.current;
      // While the Controls dialog listens for a key it owns the keyboard.
      if (ui.rebindListening) return;
      const code = e.code;

      if (ui.anyModalOpen && code === 'Escape') {
        e.preventDefault();
        if (!e.repeat) closeTopDialog(ui.dialogs);
        return;
      }

      const gameKeys = gameActionCodes(ui.bindings);
      if (gameKeys.has(code)) {
        if (
          code === ui.bindings.rewind &&
          !ui.anyModalOpen &&
          document.activeElement?.id === CANVAS_ID
        ) {
          setKeyRewinding(true);
        }
        return; // a bound game key never triggers a UI shortcut
      }

      if (RESERVED_UI_CODES.has(code)) {
        e.preventDefault(); // also on auto-repeat, so F5 never reloads the page
        if (e.repeat) return;
        if (code === 'F5') handleSaveSlot(0);
        else if (code === 'F9') handleLoadSlot(0);
        else if (code === 'F3') setCheatsOpen((o) => !o);
        else if (code === 'F11') toggleFullscreen();
        else if (code === 'F2') {
          const cur = gfxRef.current.mode;
          setGfxMode(
            e.shiftKey ? toggleSplit(cur, lastNonSplitModeRef.current) : nextModeForToggle(cur),
          );
        }
        return;
      }

      if (ui.anyModalOpen) return;

      if (code === 'F1') {
        e.preventDefault();
        return;
      }

      const mode = ui.mode;
      const inGameMenuOrTyping =
        mode === 'help-viewer' ||
        mode === 'status-screen' ||
        mode === 'paddle-war' ||
        mode === 'high-scores' ||
        mode === 'control-panel' ||
        mode === 'end-text';
      if (inGameMenuOrTyping) {
        return;
      }

      if (code === ui.bindings.pause || code === 'KeyP') {
        e.preventDefault();
        if (!e.repeat) togglePause();
      } else if (code === 'Period' && pausedRef.current) {
        e.preventDefault();
        if (!e.repeat) stepFrame();
      } else if (code === 'KeyL') {
        e.preventDefault();
        if (!e.repeat) setWarpModalOpen(true);
      } else if (code === 'KeyM') {
        e.preventDefault();
        if (!e.repeat) toggleMute();
      }
    };
    const onKeyUp = (e: KeyboardEvent) => {
      if (e.code === uiRef.current.bindings.rewind) setKeyRewinding(false);
    };
    const onBlur = () => setKeyRewinding(false);
    window.addEventListener('keydown', onKeyDown);
    window.addEventListener('keyup', onKeyUp);
    window.addEventListener('blur', onBlur);
    return () => {
      window.removeEventListener('keydown', onKeyDown);
      window.removeEventListener('keyup', onKeyUp);
      window.removeEventListener('blur', onBlur);
    };
  }, [
    engineRunning,
    closeTopDialog,
    handleSaveSlot,
    handleLoadSlot,
    toggleFullscreen,
    togglePause,
    stepFrame,
    toggleMute,
    setGfxMode,
  ]);

  // Tooltip hints that tell the truth about which shortcuts are active.
  const shortcutHints = useMemo<ShortcutHints>(() => {
    const gameKeys = gameActionCodes(bindings);
    const free = (code: string) => (gameKeys.has(code) ? null : prettyCode(code));
    const pauseKeys = [prettyCode(bindings.pause)];
    if (bindings.pause !== 'KeyP' && !gameKeys.has('KeyP')) pauseKeys.push('P');
    return {
      pause: pauseKeys.join(' / '),
      step: free('Period'),
      warp: free('KeyL'),
      mute: free('KeyM'),
      rewind: prettyCode(bindings.rewind),
    };
  }, [bindings]);

  useEffect(() => {
    const onFs = () => setFullscreen(Boolean(document.fullscreenElement));
    document.addEventListener('fullscreenchange', onFs);
    return () => document.removeEventListener('fullscreenchange', onFs);
  }, []);

  const handleTouchMask = useCallback(
    (bit: number, pressed: boolean) => {
      webAudioStreamer.resumeIfNeeded();
      if (pressed) {
        virtualMaskRef.current |= 1 << bit;
      } else {
        virtualMaskRef.current &= ~(1 << bit);
      }
      const mask = virtualMaskRef.current;
      void runEngine('Touch input', () => setVirtualInputMask(mask), true);
    },
    [runEngine],
  );

  // HD pack chip in the toolbar.
  const { progress: packProgress, loaded: packLoaded, report: packReport, packs: devPacks } =
    graphicsPack;
  const packChip = useMemo<PackChipInfo>(() => {
    if (packProgress) {
      return {
        status: 'loading',
        name: packProgress.pack,
        scale: 0,
        percent: percentOf(packProgress.done, packProgress.total),
      };
    }
    if (packLoaded) {
      return {
        status: 'loaded',
        name: packReport?.name || packLoaded.name,
        scale: packLoaded.scale || gfxState?.scale || 0,
        percent: 100,
      };
    }
    if (gfxState?.packLoaded) {
      return { status: 'loaded', name: gfxState.packName, scale: gfxState.scale, percent: 100 };
    }
    return { status: 'none', name: null, scale: 0, percent: 0 };
  }, [packProgress, packLoaded, packReport, gfxState]);
  const packMenu = useMemo<PackMenuEntry[]>(
    () => devPacks.map((p) => ({ name: p.name, current: packLoaded?.name === p.name })),
    [devPacks, packLoaded],
  );

  const { storedFolder, reconnectFolder } = graphicsPack;
  const packActions = useMemo<PackChipActions>(
    () => ({
      onOpenFolder: canOpenFolder ? handleOpenFolder : null,
      onOpenZip: handleOpenZip,
      reconnectName: storedFolder?.state === 'prompt' ? storedFolder.name : null,
      onReconnect: () => {
        reconnectFolder();
        focusCanvas();
      },
    }),
    [canOpenFolder, handleOpenFolder, handleOpenZip, storedFolder, reconnectFolder],
  );

  /** Toolbar actions that do not open a dialog hand focus back to the game. */
  const refocusAfter = (fn: () => void) => () => {
    fn();
    focusCanvas();
  };

  return (
    <div
      ref={stageRef}
      className="relative flex flex-col w-screen h-screen bg-[#07090D] overflow-hidden select-none"
    >
      {/* Hidden input for custom GAMEMAPS.CK4 hot-swap */}
      <input
        ref={hotSwapInputRef}
        type="file"
        accept=".ck4,.CK4"
        className="hidden"
        onChange={async (e) => {
          const input = e.target;
          const f = input.files?.[0];
          input.value = '';
          focusCanvas();
          if (!f || !engineRunningRef.current) return;
          try {
            const buf = new Uint8Array(await f.arrayBuffer());
            await hotSwapGamemaps(buf);
            showToast(`Hot-swapped ${f.name} live!`);
          } catch (err) {
            showToast(`Failed to load ${f.name}: ${errMsg(err)}`);
          }
        }}
      />

      {/* Hidden inputs for HD packs: a .zip, or a folder (webkitdirectory) */}
      <input
        ref={packZipInputRef}
        type="file"
        accept=".zip,application/zip"
        className="hidden"
        data-testid="hd-pack-zip-input"
        onChange={(e) => {
          const input = e.target;
          const f = input.files?.[0];
          input.value = '';
          refocusGame();
          if (f) void openZip(f).finally(refocusGame);
        }}
      />
      <input
        ref={(el) => {
          packFolderInputRef.current = el;
          if (el) el.webkitdirectory = true;
        }}
        type="file"
        multiple
        className="hidden"
        data-testid="hd-pack-folder-input"
        onChange={(e) => {
          const input = e.target;
          const picked = input.files ? itemsFromInputFiles(input.files) : null;
          input.value = '';
          refocusGame();
          if (picked) void openFolderFiles(picked.name, picked.items).finally(refocusGame);
        }}
      />

      {/* Ambient theater backdrop glow */}
      <div className="pointer-events-none absolute inset-0 bg-[radial-gradient(circle_at_center,rgba(85,255,255,0.08)_0%,rgba(7,9,13,0)_65%)]" />

      {/* Docked Slim Control Bar strictly outside/above the game canvas */}
      {engineRunning && (
        <TopControlBar
          visible={!fullscreen || hudExpanded || paused || anyModalOpen || rewindActive}
          expanded={hudExpanded || paused || anyModalOpen}
          onToggleExpanded={refocusAfter(() => setHudExpanded((v) => !v))}
          shortcuts={shortcutHints}
          telemetry={telemetry}
          muted={audio.muted}
          fullscreen={fullscreen}
          rewinding={rewindActive}
          onTogglePause={refocusAfter(togglePause)}
          onStepFrame={refocusAfter(stepFrame)}
          onRewindHold={(active) => {
            setRewindHold(active);
            if (!active) focusCanvas();
          }}
          onCycleSpeed={refocusAfter(cycleSpeed)}
          onQuickSave={refocusAfter(() => handleSaveSlot(0))}
          onQuickLoad={refocusAfter(() => handleLoadSlot(0))}
          onOpenSaveDrawer={() => setSaveDrawerOpen(true)}
          onOpenWarpModal={() => setWarpModalOpen(true)}
          onOpenDisplayAudio={() => setDisplayAudioOpen(true)}
          onOpenControls={() => setControlsOpen(true)}
          onOpenCheats={() => setCheatsOpen(true)}
          onHotSwapMaps={() => hotSwapInputRef.current?.click()}
          onToggleMute={refocusAfter(toggleMute)}
          onToggleFullscreen={refocusAfter(toggleFullscreen)}
          onReturnWorldMap={refocusAfter(
            () => void runEngine('Return to world map', returnToWorldMap),
          )}
          onOpenStatus={refocusAfter(() => void runEngine('Open status screen', openStatusScreen))}
          onOpenHelp={refocusAfter(() => void runEngine('Open help viewer', openHelpScreens))}
          onOpenPaddleWar={refocusAfter(() => void runEngine('Open Paddle War', openPaddleWar))}
          onOpenHighScores={refocusAfter(() => void runEngine('Open high scores', openHighScores))}
          onPlayIntro={refocusAfter(() => void runEngine('Play intro sequence', playIntroSequence))}
          gfxMode={gfx.mode}
          hdSupported={hdAvailable}
          hdPackLoaded={gfxState?.packLoaded ?? false}
          onSetGfxMode={(m) => {
            setGfxMode(m);
            focusCanvas();
          }}
          onHdDebugPack={(scale) => {
            handleHdDebugPack(scale);
            focusCanvas();
          }}
          packChip={packChip}
          packMenu={packMenu}
          dockOpen={gfx.dockOpen}
          onToggleDock={refocusAfter(toggleDock)}
          onSelectPack={(name) => {
            void graphicsPack.loadPack(name);
            focusCanvas();
          }}
          packActions={packActions}
        />
      )}

      {/* Stage and the docked HD panel (right on wide screens, a bottom sheet below 768 px) */}
      <div className="relative flex-1 min-h-0 w-full flex flex-col md:flex-row">
        {/* Game Stage Frame filling remaining space below the bar */}
        <div
          className={`relative flex-1 min-h-0 min-w-0 flex items-center justify-center p-1 sm:p-2 transition-all ${
            display.crtBezel ? 'sm:p-4' : ''
          }`}
        >
          <div
            className={`relative w-full h-full max-w-[1440px] max-h-[900px] overflow-hidden flex items-center justify-center ${
              display.crtBezel
                ? 'rounded-2xl border border-white/12 bg-black shadow-[0_0_80px_rgba(0,0,0,0.9),inset_0_0_40px_rgba(0,0,0,0.6)]'
                : 'bg-black'
            }`}
          >
            <canvas
              id={CANVAS_ID}
              tabIndex={0}
              onClick={() => {
                webAudioStreamer.resumeIfNeeded();
                focusCanvas();
              }}
              className="w-full h-full block outline-none pixelated"
            />

            {/* EGA/HD split grip; the engine draws the divider line itself */}
            {engineRunning &&
              hdAvailable &&
              gfx.mode === 'split' &&
              (gfxState?.mode ?? 'split') === 'split' && (
                <SplitHandle
                  state={gfxState}
                  split={gfx.split}
                  logicalWidth={telemetry?.frameWidth ?? null}
                  touchControls={touchEnabled}
                  onSplitChange={handleSplitChange}
                  onFocusCanvas={focusCanvas}
                />
              )}

            {/* Inspect: clicks go to the pick, keys still go to the game */}
            {engineRunning && inspect && (
              <div
                className="absolute inset-0 z-20 cursor-crosshair"
                onPointerDown={handleInspectPointer}
                title="Inspect: click to list the assets under the cursor"
              >
                {pick && (
                  <span
                    className="absolute w-3.5 h-3.5 -ml-[7px] -mt-[7px] rounded-full border-2 border-[#FF55FF] shadow-[0_0_6px_#FF55FF] pointer-events-none"
                    style={{ left: pick.markerX, top: pick.markerY }}
                  />
                )}
              </div>
            )}

            {/* Drop target for HD packs while a file is dragged over the page */}
            {engineRunning && packDropActive && (
              <div
                data-testid="hd-pack-drop-highlight"
                className="absolute inset-0 z-30 pointer-events-none flex items-center justify-center border-4 border-dashed border-[#55FFFF] bg-[#55FFFF]/10"
              >
                <span className="px-3 py-1.5 rounded-full bg-[#111622]/95 border border-[#55FFFF]/40 text-xs font-mono text-[#55FFFF]">
                  Drop an HD pack folder or .zip
                </span>
              </div>
            )}

            {/* Optional CRT Scanlines & Vignette */}
            {display.crtScanlines && (
              <div className="crt-scanlines absolute inset-0 pointer-events-none opacity-80" />
            )}
            {display.crtBezel && (
              <div
                className="absolute inset-0 pointer-events-none"
                style={{
                  background:
                    'radial-gradient(circle at center, transparent 68%, rgba(0,0,0,0.48) 100%)',
                }}
              />
            )}
          </div>
        </div>

        {engineRunning && gfx.dockOpen && (
          <GraphicsDock
            pack={graphicsPack}
            hdAvailable={hdAvailable}
            gfxState={gfxState}
            highlightFallbacks={gfx.highlightFallbacks}
            onHighlightFallbacks={(on) => updateGfx({ highlightFallbacks: on })}
            inspect={inspect}
            pickSupported={pickAvailable}
            onToggleInspect={() => {
              setInspect((v) => !v);
              setPick(null);
            }}
            pick={pick}
            onLoadDebugPack={() => handleHdDebugPack(4)}
            onOpenFolder={canOpenFolder ? handleOpenFolder : null}
            onOpenZip={handleOpenZip}
            onClose={toggleDock}
            onFocusCanvas={focusCanvas}
            onToast={showToast}
          />
        )}
      </div>

      {/* Subtle status toast */}
      {toast && (
        <div className="fixed bottom-6 left-1/2 -translate-x-1/2 z-50 px-4 py-2 rounded-full bg-[#111622]/95 border border-[#55FFFF]/40 text-xs font-mono text-[#55FFFF] shadow-xl pointer-events-none">
          {toast}
        </div>
      )}

      {/* Optional Touch Overlay */}
      {engineRunning && <TouchControls visible={touchEnabled} onMaskChange={handleTouchMask} />}

      {/* File Vault Launch Overlay */}
      {!engineRunning && (
        <FileVaultOverlay
          workspaceAvailable={workspaceAvailable}
          workspaceLoading={workspaceLoading}
          workspaceError={workspaceError}
          hasCachedVault={hasCachedVault}
          readyFiles={readyFiles}
          onSelectFiles={handleSelectFiles}
          onLoadWorkspace={() => loadFromWorkspace(false)}
          onLoadCachedVault={handleLoadCachedVault}
          onLaunch={handleLaunch}
          launching={launching}
          launchError={launchError}
        />
      )}

      {/* Modals & Drawers */}
      <SaveStateDrawer
        open={saveDrawerOpen}
        slots={saveSlots}
        onClose={() => setSaveDrawerOpen(false)}
        onSaveSlot={handleSaveSlot}
        onLoadSlot={handleLoadSlot}
        onDeleteSlot={(s) => {
          const stored = commitSlots((prev) => {
            const next = [...prev];
            next[s] = null;
            return next;
          });
          if (!stored) showToast('Could not update browser storage; the slot may reappear.');
        }}
        onExportSlot={(s) => {
          const rec = slotsRef.current[s];
          if (!rec) return;
          const blob = new Blob([rec.stateJson], { type: 'application/json' });
          const url = URL.createObjectURL(blob);
          const a = document.createElement('a');
          a.href = url;
          a.download = `keen4-slot${s}-map${rec.mapIndex}.ck4save`;
          a.click();
          window.setTimeout(() => URL.revokeObjectURL(url), 0);
        }}
        onImportJson={(s, jsonText) => void handleImportJson(s, jsonText)}
        onImportError={showToast}
      />

      <LevelWarpModal
        open={warpModalOpen}
        levels={meta?.levels ?? []}
        currentMap={telemetry?.mapIndex ?? 0}
        completedLevels={telemetry?.completedLevels ?? []}
        difficulty={telemetry?.difficulty ?? 'normal'}
        onClose={() => setWarpModalOpen(false)}
        onWarp={(idx, diff) => {
          void runEngine('Level warp', () => warpToLevel(idx, diff)).then(
            (ok) => ok && showToast(`Warped to Map #${idx}`),
          );
        }}
        onStartNewGame={(diff: DifficultyMode) => {
          void runEngine('New game', () => startNewGame(diff)).then(
            (ok) => ok && showToast(`Started New ${diff.toUpperCase()} Campaign`),
          );
        }}
      />

      <DisplayAudioModal
        open={displayAudioOpen}
        display={display}
        audio={audio}
        songNames={meta?.songNames ?? []}
        activeSong={telemetry?.songIndex ?? null}
        onClose={() => setDisplayAudioOpen(false)}
        onChangeDisplay={updateDisplay}
        onChangeAudio={updateAudio}
      />

      <ControlsModal
        open={controlsOpen}
        bindings={bindings}
        assist={assist}
        touchEnabled={touchEnabled}
        gamepadConnected={telemetry?.gamepadConnected ?? false}
        onClose={() => setControlsOpen(false)}
        onChangeBindings={updateBindings}
        onChangeAssist={updateAssist}
        onToggleTouch={setTouchEnabled}
        onListeningChange={setRebindListening}
      />

      <CheatDebugDrawer
        open={cheatsOpen}
        cheats={cheats}
        debug={debug}
        telemetry={telemetry}
        onClose={() => setCheatsOpen(false)}
        onChangeCheats={updateCheats}
        onChangeDebug={updateDebug}
        onGrantAllItems={() => {
          void runEngine('Grant items', grantCheatItems).then(
            (ok) => ok && showToast('Granted All Gems, Wetsuit & 99 Ammo'),
          );
        }}
        onWinLevel={() => {
          setCheatsOpen(false);
          void runEngine('Win level', winCurrentLevel).then(
            (ok) => ok && showToast('Level Completed!'),
          );
        }}
      />
    </div>
  );
}
