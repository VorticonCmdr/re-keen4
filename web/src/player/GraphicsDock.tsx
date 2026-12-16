import React, { useMemo, useState } from 'react';
import {
  Check,
  ChevronDown,
  ChevronRight,
  Copy,
  Crosshair,
  FileArchive,
  FolderOpen,
  Layers,
  RefreshCw,
  Trash2,
  X,
} from 'lucide-react';
import {
  HD_ASSET_CLASSES,
  HD_CLASS_LABEL,
  countSeverities,
  formatMegabytes,
  formatMessagesForCopy,
  formatMs,
  frameIntervalLevel,
  frameTimeLevel,
  groupMessages,
  percentOf,
  pickItemLabel,
  sheetCellLabel,
  type GfxState,
  type HdPick,
  type HdSeverity,
  type TimeLevel,
} from './gfx';
import type { GraphicsPackApi } from './useGraphicsPack';

/** Last inspect click and what the engine found there. */
export interface PickState {
  /** CSS px relative to the canvas (what hd_pick_json received). */
  x: number;
  y: number;
  /** Marker position relative to the inspect overlay. */
  markerX: number;
  markerY: number;
  result: HdPick | null;
}

interface GraphicsDockProps {
  pack: GraphicsPackApi;
  /** The engine build has the HD graphics exports. */
  hdAvailable: boolean;
  gfxState: GfxState | null;
  highlightFallbacks: boolean;
  onHighlightFallbacks: (on: boolean) => void;
  inspect: boolean;
  /** The engine build answers inspect picks. */
  pickSupported: boolean;
  onToggleInspect: () => void;
  pick: PickState | null;
  onLoadDebugPack: () => void;
  /** Opens a pack folder; null where the browser cannot pick folders. */
  onOpenFolder: (() => void) | null;
  onOpenZip: () => void;
  onClose: () => void;
  onFocusCanvas: () => void;
  onToast: (msg: string) => void;
}

const SEVERITY_CLASS: Record<HdSeverity, string> = {
  error: 'text-[#FF5555]',
  warning: 'text-[#FFFF55]',
  info: 'text-[#55FFFF]',
};

const TIME_CLASS: Record<TimeLevel, string> = {
  good: 'text-[#55FF55]',
  ok: 'text-slate-200',
  slow: 'text-[#FFFF55]',
  bad: 'text-[#FF5555]',
  none: 'text-slate-500',
};

/** "folder, live reload on" / "zip" / "dev server". */
function sourceText(kind: string, live: boolean): string {
  switch (kind) {
    case 'dev':
      return live ? 'dev server, live reload on' : 'dev server';
    case 'folder-handle':
      return live ? 'folder, live reload on' : 'folder';
    case 'files':
      return 'folder (copied, no live reload)';
    case 'zip':
      return 'zip';
    default:
      return kind;
  }
}

const CHANGE_CLASS = { ok: 'text-[#55FF55]', warning: 'text-[#FFFF55]', error: 'text-[#FF5555]' };

function timeAgo(ms: number): string {
  const s = Math.max(0, Math.round((Date.now() - ms) / 1000));
  if (s < 60) return 'just now';
  const m = Math.round(s / 60);
  if (m < 60) return `${m} min ago`;
  const h = Math.round(m / 60);
  if (h < 48) return `${h} h ago`;
  return `${Math.round(h / 24)} d ago`;
}

function clock(ms: number): string {
  return new Date(ms).toLocaleTimeString([], { hour: '2-digit', minute: '2-digit', second: '2-digit' });
}

const Section: React.FC<{ title: string; right?: React.ReactNode; children: React.ReactNode }> = ({
  title,
  right,
  children,
}) => (
  <section className="px-3 py-2 border-b border-white/5">
    <div className="flex items-center justify-between mb-1.5">
      <h3 className="text-[10px] uppercase tracking-wider text-slate-500">{title}</h3>
      {right}
    </div>
    {children}
  </section>
);

const BTN_BASE =
  'inline-flex items-center gap-1 px-2 py-0.5 rounded border text-[10px] transition cursor-pointer disabled:opacity-40 disabled:cursor-not-allowed';
const smallBtn = `${BTN_BASE} bg-white/5 hover:bg-white/10 border-white/10 text-slate-200`;
const toggleOnPink = `${BTN_BASE} bg-[#FF55FF]/20 border-[#FF55FF]/50 text-[#FF55FF]`;
const toggleOnCyan = `${BTN_BASE} bg-[#55FFFF]/20 border-[#55FFFF]/50 text-[#55FFFF]`;

/**
 * Docked HD pack panel. Not a modal: the game keeps the keyboard, Escape stays the
 * game's key, and every control hands focus back to the canvas after its action.
 * Must be a flex sibling of the stage inside the element that goes fullscreen.
 */
export const GraphicsDock: React.FC<GraphicsDockProps> = ({
  pack,
  hdAvailable,
  gfxState,
  highlightFallbacks,
  onHighlightFallbacks,
  inspect,
  pickSupported,
  onToggleInspect,
  pick,
  onLoadDebugPack,
  onOpenFolder,
  onOpenZip,
  onClose,
  onFocusCanvas,
  onToast,
}) => {
  const [openGroups, setOpenGroups] = useState<Set<string>>(() => new Set());
  const { report, loaded, progress } = pack;
  const messages = useMemo(() => report?.messages ?? [], [report]);
  const groups = useMemo(() => groupMessages(messages), [messages]);
  const totals = useMemo(() => countSeverities(messages), [messages]);

  /** Runs a control's action, then gives the keyboard back to the game. */
  const act = (fn: () => void) => () => {
    fn();
    onFocusCanvas();
  };

  const copy = (text: string, what: string) => {
    const done = () => onToast(`Copied ${what}`);
    const fail = (err?: unknown) => {
      console.warn('Clipboard write failed:', err);
      onToast('Could not copy to the clipboard');
    };
    try {
      if (!navigator.clipboard) return fail();
      navigator.clipboard.writeText(text).then(done, fail);
    } catch (err) {
      fail(err);
    }
  };

  const toggleGroup = (code: string) =>
    setOpenGroups((prev) => {
      const next = new Set(prev);
      if (next.has(code)) next.delete(code);
      else next.add(code);
      return next;
    });

  const packLabel = report?.name || loaded?.name || gfxState?.packName || null;
  const scale = loaded?.scale || report?.scale || gfxState?.scale || 0;
  const livePack = Boolean(loaded) || Boolean(gfxState?.packLoaded);

  return (
    <aside
      aria-label="HD graphics pack"
      // Keep the game focused: no control here may take focus on mousedown. Text
      // marked data-selectable (messages, file names) can still be selected.
      onMouseDown={(e) => {
        if (!(e.target as HTMLElement).closest('[data-selectable]')) e.preventDefault();
      }}
      onMouseUp={() => {
        const sel = window.getSelection();
        if (!sel || sel.isCollapsed) onFocusCanvas();
      }}
      className="shrink-0 w-full h-[42vh] border-t md:w-[340px] md:h-auto md:border-t-0 md:border-l border-white/10 bg-[#0B0F17] flex flex-col min-h-0 text-[11px] font-mono text-slate-300 z-20"
    >
      <div className="flex items-center justify-between px-3 h-8 shrink-0 border-b border-white/10">
        <div className="flex items-center gap-1.5 text-slate-200">
          <Layers className="w-3.5 h-3.5 text-[#55FFFF]" />
          <span className="font-semibold">HD graphics</span>
        </div>
        <button
          type="button"
          onClick={act(onClose)}
          title="Close the HD graphics panel"
          className="p-1 rounded hover:bg-white/10 text-slate-400 cursor-pointer"
        >
          <X className="w-3.5 h-3.5" />
        </button>
      </div>

      <div className="flex-1 min-h-0 overflow-y-auto">
        {!hdAvailable && (
          <p className="px-3 py-2 text-slate-400">This engine build has no HD graphics.</p>
        )}
        {hdAvailable && !pack.canLoad && (
          <p className="px-3 py-2 text-slate-400">
            This engine build cannot load pack files yet; only the built-in debug pack works.
          </p>
        )}
        {pack.skippedAutoLoad && (
          <p className="mx-3 my-2 px-2 py-1.5 rounded bg-[#FFFF55]/10 border border-[#FFFF55]/30 text-[#FFFF55]">
            The last pack load did not finish; load it manually.
          </p>
        )}
        {pack.error && (
          <p
            data-selectable
            className="mx-3 my-2 px-2 py-1.5 rounded bg-[#FF5555]/10 border border-[#FF5555]/30 text-[#FF5555] select-text"
          >
            {pack.error}
          </p>
        )}

        {pack.storedFolder && (
          <div className="mx-3 my-2 px-2 py-1.5 rounded bg-[#FFFF55]/10 border border-[#FFFF55]/30 text-[#FFFF55]">
            <p>
              {pack.storedFolder.state === 'missing'
                ? `Folder ${pack.storedFolder.name} was not found (moved, renamed or deleted).`
                : `Folder ${pack.storedFolder.name} needs your permission to be read again.`}
            </p>
            <div className="mt-1 flex gap-1.5">
              {pack.storedFolder.state === 'prompt' && (
                <button type="button" onClick={act(pack.reconnectFolder)} className={smallBtn}>
                  <FolderOpen className="w-3 h-3" />
                  Reconnect folder
                </button>
              )}
              <button type="button" onClick={act(pack.forgetStored)} className={smallBtn}>
                <Trash2 className="w-3 h-3" />
                Forget the folder
              </button>
            </div>
          </div>
        )}

        {progress && (
          <Section title="Loading">
            <div className="flex justify-between text-slate-200">
              <span className="truncate">{progress.pack}</span>
              <span>
                {progress.done}/{progress.total} ({percentOf(progress.done, progress.total)} %)
              </span>
            </div>
            <div className="mt-1 h-1.5 rounded bg-white/10 overflow-hidden">
              <div
                className="h-full bg-[#55FFFF]"
                style={{ width: `${percentOf(progress.done, progress.total)}%` }}
              />
            </div>
            <div className="mt-1 text-[10px] text-slate-500 truncate">{progress.currentPath}</div>
          </Section>
        )}

        <Section
          title="Packs"
          right={
            <button
              type="button"
              onClick={act(() => void pack.refreshList())}
              title="Look for packs again in build/hdpacks/"
              className={smallBtn}
            >
              <RefreshCw className="w-3 h-3" />
              Refresh
            </button>
          }
        >
          <div className="flex flex-wrap gap-1.5 mb-1.5">
            {onOpenFolder && (
              <button
                type="button"
                disabled={!pack.canLoad}
                onClick={act(onOpenFolder)}
                title="Load an HD pack folder from your disk"
                className={smallBtn}
              >
                <FolderOpen className="w-3 h-3" />
                Open folder…
              </button>
            )}
            <button
              type="button"
              disabled={!pack.canLoad}
              onClick={act(onOpenZip)}
              title="Load an HD pack from a .zip file"
              className={smallBtn}
            >
              <FileArchive className="w-3 h-3" />
              Open .zip…
            </button>
          </div>
          <p className="mb-1.5 text-[10px] text-slate-500">You can also drop a pack folder or .zip on the game.</p>
          {pack.packs.length === 0 ? (
            <p className="text-slate-500">
              No dev-server packs. With the dev server, packs are the folders in build/hdpacks/ (make
              one with npm run hdpack -- template).
            </p>
          ) : (
            <ul className="flex flex-col gap-0.5">
              {pack.packs.map((p) => {
                const current = loaded?.name === p.name;
                return (
                  <li key={p.name}>
                    <button
                      type="button"
                      disabled={!pack.canLoad}
                      onClick={act(() => void pack.loadPack(p.name))}
                      title={current ? 'Loaded; click to load it again' : `Load ${p.name}`}
                      className={`w-full flex items-center gap-1.5 px-1.5 py-1 rounded text-left transition cursor-pointer disabled:cursor-not-allowed disabled:opacity-50 ${
                        current ? 'bg-[#55FFFF]/10 text-[#55FFFF]' : 'hover:bg-white/5 text-slate-200'
                      }`}
                    >
                      <span className="w-3 shrink-0">{current && <Check className="w-3 h-3" />}</span>
                      <span className="flex-1 min-w-0">
                        <span className="block truncate">{p.name}</span>
                        {p.manifest === 'none' && (
                          <span className="block text-[10px] text-[#FFFF55]">no pack.json: scale inferred</span>
                        )}
                      </span>
                      <span className="text-[10px] text-slate-500 shrink-0">
                        {p.files.length} files · {timeAgo(p.mtimeMs)}
                      </span>
                    </button>
                  </li>
                );
              })}
            </ul>
          )}
          <button
            type="button"
            disabled={!hdAvailable}
            onClick={act(onLoadDebugPack)}
            title="Built-in debug pack (hue-shifted, gridded tiles and sprites) at 4x"
            className="mt-1.5 text-[10px] text-[#FF55FF] hover:underline cursor-pointer disabled:opacity-40 disabled:cursor-not-allowed"
          >
            Debug pack 4x
          </button>
        </Section>

        <Section
          title="Loaded pack"
          right={
            <div className="flex gap-1">
              <button
                type="button"
                disabled={!pack.canLoad || (!loaded && pack.packs.length === 0)}
                onClick={act(() => void pack.reload())}
                title="Load the pack again from disk"
                className={smallBtn}
              >
                <RefreshCw className="w-3 h-3" />
                Reload
              </button>
              <button
                type="button"
                disabled={!livePack && !progress}
                onClick={act(pack.unload)}
                title="Unload the pack (the game shows EGA)"
                className={smallBtn}
              >
                <Trash2 className="w-3 h-3" />
                Unload
              </button>
            </div>
          }
        >
          {packLabel ? (
            <dl data-selectable className="grid grid-cols-[auto_1fr] gap-x-3 gap-y-0.5 select-text">
              <dt className="text-slate-500">Name</dt>
              <dd className="text-slate-100 truncate">{packLabel}</dd>
              <dt className="text-slate-500">Author</dt>
              <dd className="truncate">{report?.author || '–'}</dd>
              <dt className="text-slate-500">Scale</dt>
              <dd>
                {scale ? `${scale}x` : '–'}
                {loaded?.inferred && <span className="text-[#FFFF55]"> (no pack.json: inferred)</span>}
              </dd>
              {loaded && (
                <>
                  <dt className="text-slate-500">Source</dt>
                  <dd data-testid="hd-pack-source" className="truncate">
                    {sourceText(loaded.kind, loaded.live)}
                  </dd>
                </>
              )}
            </dl>
          ) : (
            <p className="text-slate-500">No HD pack loaded: HD and Split show EGA.</p>
          )}
        </Section>

        {report && (
          <Section title="Coverage">
            <div className="flex flex-col gap-1">
              {HD_ASSET_CLASSES.map((c) => {
                const e = report.coverage[c];
                if (!e || e.total <= 0) return null;
                const pct = percentOf(e.replaced, e.total);
                return (
                  <div key={c} className="grid grid-cols-[88px_1fr_76px] items-center gap-2">
                    <span className="text-slate-400 truncate">{HD_CLASS_LABEL[c]}</span>
                    <div className="h-1.5 rounded bg-white/10 overflow-hidden">
                      <div
                        className={pct === 100 ? 'h-full bg-[#55FF55]' : 'h-full bg-[#55FFFF]'}
                        style={{ width: `${pct}%` }}
                      />
                    </div>
                    <span className="text-right text-[10px] text-slate-400">
                      {e.replaced}/{e.total}
                    </span>
                  </div>
                );
              })}
            </div>
          </Section>
        )}

        <Section title="Performance">
          <div className="grid grid-cols-2 gap-x-3 gap-y-0.5">
            <span className="text-slate-500">Decoded art</span>
            <span>{report ? formatMegabytes(report.decodedBytes) : '–'}</span>
            <span className="text-slate-500" title="Decoded art plus the HD frame buffer">
              HD memory
            </span>
            <span>{gfxState ? formatMegabytes(gfxState.hdBytes) : '–'}</span>
            {(
              [
                ['Render', gfxState?.renderMs ?? 0],
                ['Copy', gfxState?.copyMs ?? 0],
                ['Frame', gfxState?.frameMs ?? 0],
              ] as const
            ).map(([label, ms]) => (
              <React.Fragment key={label}>
                <span className="text-slate-500">{label}</span>
                <span
                  className={
                    TIME_CLASS[label === 'Frame' ? frameIntervalLevel(ms) : frameTimeLevel(ms)]
                  }
                >
                  {formatMs(ms)}
                </span>
              </React.Fragment>
            ))}
          </div>
        </Section>

        <Section title="Live reload">
          {pack.lastChange ? (
            <p data-selectable className={`select-text ${CHANGE_CLASS[pack.lastChange.level]}`}>
              <span className="text-slate-500">{clock(pack.lastChange.at)} </span>
              {pack.lastChange.text}
            </p>
          ) : (
            <p className="text-slate-500">
              {loaded?.live
                ? 'Save a file of the pack to see it here.'
                : loaded
                  ? 'Not for this source: open the folder (Chrome, Edge) or use the dev server.'
                  : 'Works for folders opened with Open folder… (Chrome, Edge) and dev-server packs.'}
            </p>
          )}
        </Section>

        <Section title="Tools">
          <div className="flex flex-wrap gap-1.5">
            <button
              type="button"
              aria-pressed={highlightFallbacks}
              disabled={!hdAvailable}
              onClick={act(() => onHighlightFallbacks(!highlightFallbacks))}
              title="Tint everything that is still drawn from EGA art"
              className={highlightFallbacks ? toggleOnPink : smallBtn}
            >
              Highlight fallbacks
            </button>
            <button
              type="button"
              aria-pressed={inspect}
              disabled={!pickSupported}
              onClick={act(onToggleInspect)}
              title={
                pickSupported
                  ? 'Click the game to list the assets under the cursor'
                  : 'This engine build cannot inspect yet'
              }
              className={inspect ? toggleOnCyan : smallBtn}
            >
              <Crosshair className="w-3 h-3" />
              Inspect
            </button>
          </div>
          {inspect && (
            <div className="mt-2">
              {!pick ? (
                <p className="text-slate-500">Click the game picture.</p>
              ) : !pick.result ? (
                <p className="text-slate-500">The engine gave no answer for that point.</p>
              ) : pick.result.items.length === 0 ? (
                <p className="text-slate-500">Nothing drawn from an asset there.</p>
              ) : (
                <ol className="flex flex-col gap-1">
                  {pick.result.items.map((it, i) => (
                    <li
                      key={`${it.class}-${it.index}-${i}`}
                      className="px-2 py-1 rounded bg-white/5 border border-white/5"
                    >
                      <div className="flex items-center justify-between gap-2">
                        <span className="text-slate-100">
                          {pickItemLabel(it)}
                          <span className="text-slate-500"> · chunk {it.chunk}</span>
                        </span>
                        <span
                          className={`text-[10px] ${it.replaced ? 'text-[#55FF55]' : 'text-[#FFFF55]'}`}
                        >
                          {it.replaced ? 'replaced' : 'EGA fallback'}
                        </span>
                      </div>
                      <div className="flex items-center gap-1.5 mt-0.5">
                        <span data-selectable className="flex-1 truncate select-text text-[#55FFFF]">
                          {it.file || '–'}
                        </span>
                        {it.file && (
                          <button
                            type="button"
                            onClick={act(() => copy(it.file, it.file))}
                            title="Copy the file path"
                            className="p-0.5 rounded hover:bg-white/10 text-slate-400 cursor-pointer"
                          >
                            <Copy className="w-3 h-3" />
                          </button>
                        )}
                      </div>
                      {it.sheet && (
                        <div data-selectable className="text-[10px] text-slate-400 select-text">
                          or sheet cell {sheetCellLabel(it.sheet)}
                        </div>
                      )}
                      <div className="text-[10px] text-slate-500">
                        at {it.localX}, {it.localY} in the asset
                      </div>
                    </li>
                  ))}
                </ol>
              )}
            </div>
          )}
        </Section>

        <Section
          title={`Messages${messages.length ? ` (${messages.length})` : ''}`}
          right={
            messages.length > 0 && (
              <button
                type="button"
                onClick={act(() => copy(formatMessagesForCopy(messages), 'all messages'))}
                title="Copy every message as text"
                className={smallBtn}
              >
                <Copy className="w-3 h-3" />
                Copy all
              </button>
            )
          }
        >
          {messages.length === 0 ? (
            <p className="text-slate-500">{report ? 'No messages.' : 'Messages appear after a pack loads.'}</p>
          ) : (
            <>
              <p className="mb-1 text-[10px]">
                <span className={SEVERITY_CLASS.error}>{totals.error} errors</span>
                <span className="text-slate-500"> · </span>
                <span className={SEVERITY_CLASS.warning}>{totals.warning} warnings</span>
                <span className="text-slate-500"> · </span>
                <span className={SEVERITY_CLASS.info}>{totals.info} info</span>
              </p>
              <ul className="flex flex-col gap-0.5">
                {groups.map((g) => {
                  const open = openGroups.has(g.code);
                  return (
                    <li key={g.code}>
                      <button
                        type="button"
                        aria-expanded={open}
                        onClick={act(() => toggleGroup(g.code))}
                        className="w-full flex items-center gap-1 px-1 py-0.5 rounded hover:bg-white/5 text-left cursor-pointer"
                      >
                        {open ? (
                          <ChevronDown className="w-3 h-3 shrink-0" />
                        ) : (
                          <ChevronRight className="w-3 h-3 shrink-0" />
                        )}
                        <span className={`flex-1 truncate ${SEVERITY_CLASS[g.severity]}`}>{g.code}</span>
                        <span className="text-[10px] text-slate-500">{g.count}</span>
                      </button>
                      {open && (
                        <ul data-selectable className="ml-4 mb-1 flex flex-col gap-0.5 select-text">
                          {g.messages.map((m, i) => (
                            <li key={i} className="leading-snug">
                              <span className={SEVERITY_CLASS[m.severity] ?? ''}>●</span>{' '}
                              {m.file && <span className="text-[#55FFFF]">{m.file}: </span>}
                              <span className="text-slate-300">{m.text}</span>
                            </li>
                          ))}
                        </ul>
                      )}
                    </li>
                  );
                })}
              </ul>
            </>
          )}
        </Section>
      </div>
    </aside>
  );
};
