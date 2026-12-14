import React, { useRef } from 'react';
import { Bookmark, Download, FolderUp, Trash2, Upload, X } from 'lucide-react';
import type { SaveSlotRecord } from './types';

interface SaveStateDrawerProps {
  open: boolean;
  slots: (SaveSlotRecord | null)[];
  onClose: () => void;
  onSaveSlot: (slot: number) => void;
  onLoadSlot: (slot: number) => void;
  onDeleteSlot: (slot: number) => void;
  onExportSlot: (slot: number) => void;
  onImportJson: (slot: number, jsonText: string) => void;
  onImportError?: (message: string) => void;
}

export const SaveStateDrawer: React.FC<SaveStateDrawerProps> = ({
  open,
  slots,
  onClose,
  onSaveSlot,
  onLoadSlot,
  onDeleteSlot,
  onExportSlot,
  onImportJson,
  onImportError,
}) => {
  const importInputRef = useRef<HTMLInputElement>(null);
  const importTargetSlot = useRef<number>(0);

  if (!open) return null;

  return (
    <div className="fixed inset-0 z-50 flex justify-end bg-black/60 backdrop-blur-sm">
      <div className="w-full max-w-md h-full bg-[#0E121B] border-l border-white/12 flex flex-col shadow-2xl">
        <div className="px-5 py-4 border-b border-white/10 flex items-center justify-between">
          <div className="flex items-center gap-2.5">
            <Bookmark className="w-4 h-4 text-[#FFFF55]" />
            <div>
              <h2 className="text-sm font-semibold text-white">Visual Save States</h2>
              <p className="text-[11px] text-slate-400">
                Slot 0 = Quick Save (F5 / F9) • Stored locally in browser
              </p>
            </div>
          </div>
          <button
            type="button"
            onClick={onClose}
            className="p-1.5 rounded-lg hover:bg-white/10 text-slate-400 hover:text-white transition cursor-pointer"
          >
            <X className="w-4 h-4" />
          </button>
        </div>

        <input
          ref={importInputRef}
          type="file"
          accept=".ck4save,.json"
          className="hidden"
          onChange={async (e) => {
            const input = e.target;
            const f = input.files?.[0];
            input.value = '';
            if (!f) return;
            let text: string;
            try {
              text = await f.text();
            } catch (err) {
              onImportError?.(
                `Could not read ${f.name}: ${err instanceof Error ? err.message : String(err)}`,
              );
              return;
            }
            onImportJson(importTargetSlot.current, text);
          }}
        />

        <div className="flex-1 overflow-y-auto p-4 space-y-3">
          {slots.map((rec, idx) => (
            <div
              key={idx}
              className="rounded-xl border border-white/10 bg-[#141925] overflow-hidden"
            >
              <div className="px-3.5 py-2 border-b border-white/8 flex items-center justify-between">
                <span className="font-mono text-xs font-semibold text-white">
                  {idx === 0 ? 'SLOT 0 (QUICK SAVE)' : `SLOT ${idx}`}
                </span>
                {rec && (
                  <span className="font-mono text-[10px] text-slate-400">
                    {new Date(rec.timestamp).toLocaleString()}
                  </span>
                )}
              </div>

              {rec ? (
                <div className="p-3 flex gap-3">
                  <img
                    src={rec.thumbnailUrl}
                    alt={rec.mapName}
                    className="w-28 h-16 object-cover rounded-lg border border-white/10 pixelated bg-black shrink-0"
                  />
                  <div className="flex-1 min-w-0 flex flex-col justify-between">
                    <div>
                      <div className="text-xs font-medium text-white truncate">{rec.mapName}</div>
                      <div className="font-mono text-[11px] text-slate-400 mt-0.5">
                        Score {rec.score.toLocaleString()} • Lives {rec.lives}
                      </div>
                    </div>
                    <div className="flex flex-wrap items-center gap-1.5 pt-2">
                      <button
                        type="button"
                        onClick={() => onLoadSlot(idx)}
                        className="inline-flex items-center gap-1 px-2.5 py-1 rounded bg-[#55FFFF]/20 hover:bg-[#55FFFF]/30 border border-[#55FFFF]/40 text-[11px] font-medium text-[#55FFFF] transition cursor-pointer"
                      >
                        <Upload className="w-3 h-3" />
                        Load
                      </button>
                      <button
                        type="button"
                        onClick={() => onSaveSlot(idx)}
                        className="px-2.5 py-1 rounded bg-white/10 hover:bg-white/15 text-[11px] text-white transition cursor-pointer"
                      >
                        Overwrite
                      </button>
                      <button
                        type="button"
                        onClick={() => onExportSlot(idx)}
                        title="Download .ck4save"
                        className="p-1 rounded bg-white/5 hover:bg-white/10 text-slate-300 transition cursor-pointer"
                      >
                        <Download className="w-3.5 h-3.5" />
                      </button>
                      <button
                        type="button"
                        onClick={() => onDeleteSlot(idx)}
                        title="Delete slot"
                        className="p-1 rounded bg-white/5 hover:bg-[#FF5555]/20 text-slate-400 hover:text-[#FF5555] transition cursor-pointer"
                      >
                        <Trash2 className="w-3.5 h-3.5" />
                      </button>
                    </div>
                  </div>
                </div>
              ) : (
                <div className="p-3.5 flex items-center justify-between">
                  <span className="text-xs text-slate-500">Empty slot</span>
                  <div className="flex items-center gap-2">
                    <button
                      type="button"
                      onClick={() => {
                        importTargetSlot.current = idx;
                        importInputRef.current?.click();
                      }}
                      className="inline-flex items-center gap-1 px-2.5 py-1 rounded bg-white/5 hover:bg-white/10 border border-white/10 text-[11px] text-slate-300 transition cursor-pointer"
                    >
                      <FolderUp className="w-3 h-3" />
                      Import
                    </button>
                    <button
                      type="button"
                      onClick={() => onSaveSlot(idx)}
                      className="px-3 py-1 rounded bg-[#FFFF55]/20 hover:bg-[#FFFF55]/30 border border-[#FFFF55]/40 text-[11px] font-medium text-[#FFFF55] transition cursor-pointer"
                    >
                      Save Here
                    </button>
                  </div>
                </div>
              )}
            </div>
          ))}
        </div>
      </div>
    </div>
  );
};
