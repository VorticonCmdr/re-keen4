import React, { useRef, useState } from 'react';
import {
  CheckCircle2,
  Cpu,
  FolderOpen,
  Gamepad2,
  HardDrive,
  Play,
  Sparkles,
  Upload,
} from 'lucide-react';

export interface LoadedFileSet {
  exe: Uint8Array;
  ega: Uint8Array;
  maps: Uint8Array;
  audio: Uint8Array;
  sourceLabel: string;
}

interface FileVaultOverlayProps {
  workspaceAvailable: boolean;
  workspaceLoading: boolean;
  workspaceError: string | null;
  hasCachedVault: boolean;
  readyFiles: LoadedFileSet | null;
  onSelectFiles: (files: FileList | File[]) => Promise<void>;
  onLoadWorkspace: () => Promise<void>;
  onLoadCachedVault: () => Promise<void>;
  onLaunch: () => Promise<void>;
  launching: boolean;
  launchError: string | null;
}

const REQUIRED_BADGES = [
  { key: 'exe', name: 'KEEN4(E).EXE', desc: 'Executable / Dictionaries' },
  { key: 'ega', name: 'EGAGRAPH.CK4', desc: 'Tiles, Sprites & Fonts' },
  { key: 'maps', name: 'GAMEMAPS.CK4', desc: '20 Worlds & Levels' },
  { key: 'audio', name: 'AUDIO.CK4', desc: 'OPL3 Music & SFX' },
] as const;

export const FileVaultOverlay: React.FC<FileVaultOverlayProps> = ({
  workspaceAvailable,
  workspaceLoading,
  workspaceError,
  hasCachedVault,
  readyFiles,
  onSelectFiles,
  onLoadWorkspace,
  onLoadCachedVault,
  onLaunch,
  launching,
  launchError,
}) => {
  const inputRef = useRef<HTMLInputElement>(null);
  const [dragOver, setDragOver] = useState(false);
  // dragenter/dragleave also fire when the pointer crosses child elements, so
  // track nesting depth instead of toggling on every leave.
  const dragDepth = useRef(0);

  const isFileDrag = (e: React.DragEvent) => Array.from(e.dataTransfer.types).includes('Files');

  const handleDragEnter = (e: React.DragEvent) => {
    if (!isFileDrag(e)) return;
    e.preventDefault();
    dragDepth.current += 1;
    setDragOver(true);
  };

  const handleDragOver = (e: React.DragEvent) => {
    if (!isFileDrag(e)) return;
    e.preventDefault();
    e.dataTransfer.dropEffect = 'copy';
    // Covers a dragenter that was missed (e.g. drag started over a child).
    if (!dragOver) setDragOver(true);
  };

  const handleDragLeave = (e: React.DragEvent) => {
    if (!isFileDrag(e)) return;
    dragDepth.current = Math.max(0, dragDepth.current - 1);
    if (dragDepth.current === 0) setDragOver(false);
  };

  const handleDrop = (e: React.DragEvent) => {
    e.preventDefault();
    dragDepth.current = 0;
    setDragOver(false);
    if (e.dataTransfer.files.length > 0) {
      void onSelectFiles(Array.from(e.dataTransfer.files));
    }
  };

  return (
    <div
      className="fixed inset-0 z-40 flex items-center justify-center p-4 bg-[#07090D]/92 backdrop-blur-xl overflow-y-auto"
      onDragEnter={handleDragEnter}
      onDragOver={handleDragOver}
      onDragLeave={handleDragLeave}
      onDrop={handleDrop}
    >
      <div
        className={`relative w-full max-w-2xl rounded-2xl border transition-all duration-200 bg-[#0E121B]/95 shadow-[0_24px_80px_rgba(0,0,0,0.75)] overflow-hidden ${
          dragOver ? 'border-[#55FFFF] ring-2 ring-[#55FFFF]/30 scale-[1.01]' : 'border-white/10'
        }`}
      >
        {/* Top glowing accent strip */}
        <div className="h-1 w-full bg-gradient-to-r from-[#55FFFF] via-[#5555FF] to-[#FF55FF]" />

        <div className="p-7 space-y-6">
          {/* Header */}
          <div className="flex items-start justify-between gap-4">
            <div className="space-y-1.5">
              <div className="inline-flex items-center gap-2 px-2.5 py-1 rounded-full bg-[#55FFFF]/10 border border-[#55FFFF]/30 text-[#55FFFF] text-[11px] font-mono tracking-wider uppercase">
                <Cpu className="w-3.5 h-3.5" />
                Rust + Bevy WebGL2 + Nuked-OPL3
              </div>
              <h1 className="text-2xl sm:text-3xl font-bold tracking-tight text-white">
                ORACLE PLAY <span className="text-[#55FFFF]">//</span> CK4
              </h1>
              <p className="text-sm text-slate-400">
                Load your original <span className="text-slate-200 font-medium">Commander Keen 4</span>{' '}
                files to play directly in the browser with OPL3 synthesis, widescreen 16:9, rewind, and visual save states.
              </p>
            </div>
            <a
              href="./index.html"
              className="shrink-0 inline-flex items-center gap-1.5 px-3 py-1.5 rounded-lg border border-white/10 bg-white/5 hover:bg-white/10 text-xs text-slate-300 transition"
            >
              Asset Studio
            </a>
          </div>

          {/* File checklist */}
          <div className="grid grid-cols-2 sm:grid-cols-4 gap-2.5">
            {REQUIRED_BADGES.map((item) => {
              const present = Boolean(readyFiles?.[item.key]);
              return (
                <div
                  key={item.key}
                  className={`rounded-xl border px-3 py-2.5 transition ${
                    present
                      ? 'border-[#55FF55]/40 bg-[#55FF55]/10'
                      : 'border-white/10 bg-black/30'
                  }`}
                >
                  <div className="flex items-center justify-between gap-1">
                    <span className="font-mono text-[11px] font-semibold text-white truncate">
                      {item.name}
                    </span>
                    <CheckCircle2
                      className={`w-3.5 h-3.5 shrink-0 ${
                        present ? 'text-[#55FF55]' : 'text-slate-600'
                      }`}
                    />
                  </div>
                  <div className="text-[11px] text-slate-400 mt-0.5 truncate">{item.desc}</div>
                </div>
              );
            })}
          </div>

          {/* Drop zone / actions */}
          <div
            className={`rounded-xl border border-dashed p-5 text-center transition ${
              dragOver
                ? 'border-[#55FFFF] bg-[#55FFFF]/10'
                : 'border-white/15 bg-black/25 hover:border-white/25'
            }`}
          >
            <input
              ref={inputRef}
              type="file"
              multiple
              className="hidden"
              onChange={(e) => {
                // Copy first: clearing the input below empties its FileList.
                const files = e.target.files ? Array.from(e.target.files) : [];
                // Reset so choosing the same file(s) again still fires onChange.
                e.target.value = '';
                if (files.length > 0) {
                  void onSelectFiles(files);
                }
              }}
            />
            <div className="flex flex-col items-center gap-2.5">
              <div className="w-10 h-10 rounded-full bg-[#55FFFF]/10 border border-[#55FFFF]/30 flex items-center justify-center text-[#55FFFF]">
                <Upload className="w-5 h-5" />
              </div>
              <div className="text-sm text-slate-200 font-medium">
                Drag & drop all 4 retail files here, or browse from disk
              </div>
              <div className="flex flex-wrap items-center justify-center gap-2.5 pt-1">
                <button
                  type="button"
                  onClick={() => inputRef.current?.click()}
                  className="inline-flex items-center gap-2 px-4 py-2 rounded-lg bg-white/10 hover:bg-white/15 border border-white/15 text-xs font-medium text-white transition cursor-pointer"
                >
                  <FolderOpen className="w-4 h-4 text-[#55FFFF]" />
                  Select Retail Files
                </button>

                {workspaceAvailable && (
                  <button
                    type="button"
                    disabled={workspaceLoading}
                    onClick={() => void onLoadWorkspace()}
                    className="inline-flex items-center gap-2 px-4 py-2 rounded-lg bg-[#55FFFF]/15 hover:bg-[#55FFFF]/25 border border-[#55FFFF]/40 text-xs font-medium text-[#55FFFF] transition cursor-pointer disabled:opacity-50"
                  >
                    <Sparkles className="w-4 h-4" />
                    {workspaceLoading ? 'Loading Local Workspace...' : 'Load Local game/ Files'}
                  </button>
                )}

                {hasCachedVault && !readyFiles && (
                  <button
                    type="button"
                    onClick={() => void onLoadCachedVault()}
                    className="inline-flex items-center gap-2 px-4 py-2 rounded-lg bg-[#FFFF55]/15 hover:bg-[#FFFF55]/25 border border-[#FFFF55]/40 text-xs font-medium text-[#FFFF55] transition cursor-pointer"
                  >
                    <HardDrive className="w-4 h-4" />
                    Restore Vault Cache
                  </button>
                )}
              </div>
            </div>
          </div>

          {(workspaceError || launchError) && (
            <div className="rounded-lg border border-[#FF5555]/40 bg-[#FF5555]/10 px-3.5 py-2.5 text-xs text-[#FF8888] font-mono">
              {launchError ?? workspaceError}
            </div>
          )}

          {/* Launch Bar */}
          <div className="flex flex-col sm:flex-row sm:items-center justify-between gap-4 pt-1 border-t border-white/10">
            <div className="flex items-center gap-2 text-xs text-slate-400">
              <Gamepad2 className="w-4 h-4 text-slate-500" />
              <span>
                {readyFiles
                  ? `Ready from ${readyFiles.sourceLabel} — click Launch to unlock Web Audio & WebGL2.`
                  : 'Waiting for KEEN4.EXE / KEEN4E.EXE, EGAGRAPH.CK4, GAMEMAPS.CK4, AUDIO.CK4.'}
              </span>
            </div>

            <button
              type="button"
              disabled={!readyFiles || launching}
              onClick={() => void onLaunch()}
              className={`inline-flex items-center justify-center gap-2.5 px-6 py-3 rounded-xl font-semibold text-sm transition cursor-pointer ${
                readyFiles
                  ? 'bg-gradient-to-r from-[#55FFFF] to-[#55AAFF] text-[#07090D] shadow-[0_0_24px_rgba(85,255,255,0.4)] hover:brightness-110'
                  : 'bg-white/5 text-slate-500 border border-white/10 cursor-not-allowed'
              }`}
            >
              <Play className="w-4 h-4 fill-current" />
              {launching ? 'Booting Bevy Engine...' : 'Launch Keen 4'}
            </button>
          </div>
        </div>
      </div>
    </div>
  );
};
