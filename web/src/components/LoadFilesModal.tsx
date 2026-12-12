import React, { useState } from 'react';
import { FolderOpen, Upload, X } from 'lucide-react';
import { loadFromFileList, type Keen4Archive } from '../formats/loader';

interface LoadFilesModalProps {
  open: boolean;
  canDismiss: boolean;
  errorMessage?: string | null;
  onClose: () => void;
  onLoaded: (archive: Keen4Archive) => void;
}

export const LoadFilesModal: React.FC<LoadFilesModalProps> = ({
  open,
  canDismiss,
  errorMessage,
  onClose,
  onLoaded,
}) => {
  const [dragging, setDragging] = useState(false);
  const [err, setErr] = useState<string | null>(null);
  const [busy, setBusy] = useState(false);

  if (!open) return null;

  const processFiles = async (files: FileList | File[]) => {
    setBusy(true);
    setErr(null);
    try {
      const archive = await loadFromFileList(files);
      onLoaded(archive);
      onClose();
    } catch (e) {
      setErr(e instanceof Error ? e.message : String(e));
    } finally {
      setBusy(false);
    }
  };

  return (
    <div className="fixed inset-0 z-50 bg-black/75 backdrop-blur-sm flex items-center justify-center p-4">
      <div className="w-full max-w-lg rounded-2xl border border-white/15 bg-[#11141C] p-6 space-y-4 shadow-2xl">
        <div className="flex items-center justify-between">
          <div className="flex items-center gap-2">
            <FolderOpen className="w-5 h-5 text-[#55FFFF]" />
            <h2 className="text-base font-semibold text-white">Load Retail Keen 4 v1.4 Files</h2>
          </div>
          {canDismiss && (
            <button type="button" onClick={onClose} className="text-slate-400 hover:text-white">
              <X className="w-4 h-4" />
            </button>
          )}
        </div>

        {(errorMessage || err) && (
          <div className="rounded-lg bg-rose-500/15 border border-rose-500/40 px-3 py-2 text-xs text-rose-200">
            {err ?? errorMessage}
          </div>
        )}

        <div
          onDragOver={(e) => {
            e.preventDefault();
            setDragging(true);
          }}
          onDragLeave={() => setDragging(false)}
          onDrop={(e) => {
            e.preventDefault();
            setDragging(false);
            if (e.dataTransfer.files.length > 0) {
              void processFiles(e.dataTransfer.files);
            }
          }}
          className={`rounded-xl border-2 border-dashed p-8 text-center space-y-3 transition ${
            dragging
              ? 'border-[#55FFFF] bg-[#55FFFF]/10'
              : 'border-white/15 bg-black/30 hover:border-white/30'
          }`}
        >
          <Upload className="w-8 h-8 text-[#55FFFF] mx-auto" />
          <div className="text-sm font-medium text-white">
            Drag &amp; drop your 4 Keen 4 files here
          </div>
          <div className="text-xs font-mono text-slate-400">
            KEEN4.EXE • EGAGRAPH.CK4 • GAMEMAPS.CK4 • AUDIO.CK4
          </div>
          <label className="inline-block cursor-pointer px-4 py-2 rounded-lg bg-[#55FFFF] text-[#0B0D12] font-semibold text-xs hover:brightness-110">
            {busy ? 'Decoding Archives...' : 'Choose Files'}
            <input
              type="file"
              multiple
              className="hidden"
              onChange={(e) => {
                if (e.target.files && e.target.files.length > 0) {
                  void processFiles(e.target.files);
                }
              }}
            />
          </label>
        </div>
      </div>
    </div>
  );
};
