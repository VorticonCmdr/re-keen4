import React, { useMemo, useState } from 'react';
import {
  CheckCircle2,
  Copy,
  Download,
  FileJson,
  FileUp,
  RotateCcw,
  ShieldCheck,
  X,
} from 'lucide-react';
import {
  parseEditableMapSet,
  parseMapHeadFile,
  parseSingleLevelJson,
  serializeGameMaps,
  serializeSingleLevelJson,
  sha256HexSync,
  type EditableMapSet,
} from '../../formats/gamemapsCodec';
import { triggerDownload } from '../../formats/export';

interface ImportExportModalProps {
  open: boolean;
  onClose: () => void;
  mapSet: EditableMapSet;
  selectedMapIndex: number;
  onReplaceMapSet: (next: EditableMapSet) => void;
  onReplaceSingleMap: (mapIdx: number, nextMap: EditableMapSet['maps'][number]) => void;
  onResetToOriginal: () => void;
}

export const ImportExportModal: React.FC<ImportExportModalProps> = ({
  open,
  onClose,
  mapSet,
  selectedMapIndex,
  onReplaceMapSet,
  onReplaceSingleMap,
  onResetToOriginal,
}) => {
  const [tab, setTab] = useState<'export' | 'import'>('export');
  const [roundTripReport, setRoundTripReport] = useState<{
    ms: number;
    sha256: string;
    exact: boolean;
  } | null>(null);
  const [importGamemapsFile, setImportGamemapsFile] = useState<File | null>(null);
  const [importMapheadFile, setImportMapheadFile] = useState<File | null>(null);
  const [importError, setImportError] = useState<string | null>(null);
  const [importSuccess, setImportSuccess] = useState<string | null>(null);
  const [copiedPatch, setCopiedPatch] = useState(false);

  const serialized = useMemo(() => {
    if (!open) return null;
    const t0 = performance.now();
    const res = serializeGameMaps(mapSet);
    const sha256 = sha256HexSync(res.gamemaps);
    const elapsedMs = Math.round(performance.now() - t0);
    return { ...res, sha256, elapsedMs };
  }, [open, mapSet]);

  if (!open || !serialized) return null;

  const isByteExact = serialized.sha256 === mapSet.originalSha256;
  const dirtyCount = mapSet.maps.filter((m) => m.dirty).length;
  const byteDelta = serialized.gamemaps.length - mapSet.originalSize;
  const currentMap = mapSet.maps.find((m) => m.index === selectedMapIndex) ?? mapSet.maps[0];

  const handleRunRoundTripCheck = () => {
    const t0 = performance.now();
    // Re-parse our serialized GAMEMAPS + MAPHEAD offsets, then re-serialize again!
    const reparsed = parseEditableMapSet(
      serialized.gamemaps,
      serialized.mapheadOffsets,
      mapSet.rlewTag,
      mapSet.tileInfoBytes,
    );
    const reserialized = serializeGameMaps(reparsed);
    const reHash = sha256HexSync(reserialized.gamemaps);
    setRoundTripReport({
      ms: Math.round(performance.now() - t0),
      sha256: reHash,
      exact: reHash === serialized.sha256,
    });
  };

  const handleImportPack = async () => {
    if (!importGamemapsFile) return;
    setImportError(null);
    setImportSuccess(null);
    try {
      const gmBuf = new Uint8Array(await importGamemapsFile.arrayBuffer());
      let headerOffsets: Uint32Array | null = null;
      let rlewTag = mapSet.rlewTag;
      let tileInfoBytes = mapSet.tileInfoBytes;

      if (importMapheadFile) {
        const mhBuf = new Uint8Array(await importMapheadFile.arrayBuffer());
        const mh = parseMapHeadFile(mhBuf);
        headerOffsets = mh.headerOffsets;
        rlewTag = mh.rlewTag;
        if (mh.tileInfoBytes) tileInfoBytes = mh.tileInfoBytes;
      }

      const nextSet = parseEditableMapSet(gmBuf, headerOffsets, rlewTag, tileInfoBytes);
      onReplaceMapSet(nextSet);
      setImportSuccess(
        `Loaded ${nextSet.maps.length} levels (${gmBuf.length.toLocaleString()} B, SHA-256 ${nextSet.originalSha256.slice(0, 12)}...).`,
      );
    } catch (e) {
      setImportError(e instanceof Error ? e.message : String(e));
    }
  };

  const handleImportJson = async (file: File) => {
    setImportError(null);
    setImportSuccess(null);
    try {
      const text = await file.text();
      const imported = parseSingleLevelJson(text, currentMap.index, currentMap.sigBytes);
      onReplaceSingleMap(currentMap.index, imported);
      setImportSuccess(`Imported "${imported.name}" into Level #${currentMap.index}.`);
    } catch (e) {
      setImportError(e instanceof Error ? e.message : String(e));
    }
  };

  const ck4PatchSnippet = `%ext ck4\n%maphead MAPHEAD.CK4\n%gamemaps GAMEMAPS.CK4\n%end`;

  return (
    <div
      className="fixed inset-0 z-50 bg-black/75 backdrop-blur-sm flex items-center justify-center p-4"
      onClick={onClose}
    >
      <div
        className="w-full max-w-2xl rounded-2xl border border-white/15 bg-[#11141C] shadow-2xl overflow-hidden flex flex-col max-h-[90vh]"
        onClick={(e) => e.stopPropagation()}
      >
        {/* Header */}
        <div className="px-5 py-3.5 border-b border-white/10 flex items-center justify-between">
          <div className="flex items-center gap-3">
            <h2 className="text-sm font-semibold text-white">
              Import &amp; Export Level Archives
            </h2>
            {isByteExact ? (
              <span className="inline-flex items-center gap-1 px-2 py-0.5 rounded-full bg-emerald-500/15 border border-emerald-500/40 text-emerald-300 text-[11px] font-mono">
                <CheckCircle2 className="w-3 h-3" /> BYTE-EXACT MATCH
              </span>
            ) : (
              <span className="inline-flex items-center gap-1 px-2 py-0.5 rounded-full bg-[#FFFF55]/15 border border-[#FFFF55]/40 text-[#FFFF55] text-[11px] font-mono">
                {dirtyCount} Level(s) Modified ({byteDelta >= 0 ? `+${byteDelta}` : byteDelta} B)
              </span>
            )}
          </div>
          <button type="button" onClick={onClose} className="text-slate-400 hover:text-white">
            <X className="w-4 h-4" />
          </button>
        </div>

        {/* Tabs */}
        <div className="px-5 pt-3 flex items-center gap-2 border-b border-white/10">
          <button
            type="button"
            onClick={() => setTab('export')}
            className={`px-3 py-2 text-xs font-semibold border-b-2 transition ${
              tab === 'export'
                ? 'border-[#55FFFF] text-[#55FFFF]'
                : 'border-transparent text-slate-400 hover:text-white'
            }`}
          >
            Export Binary &amp; Verify SHA-256
          </button>
          <button
            type="button"
            onClick={() => setTab('import')}
            className={`px-3 py-2 text-xs font-semibold border-b-2 transition ${
              tab === 'import'
                ? 'border-[#55FFFF] text-[#55FFFF]'
                : 'border-transparent text-slate-400 hover:text-white'
            }`}
          >
            Import GAMEMAPS / Level JSON
          </button>
        </div>

        {/* Content */}
        <div className="flex-1 overflow-y-auto p-5 space-y-4">
          {tab === 'export' ? (
            <>
              {/* Byte-Exact Verification Card */}
              <div className="rounded-xl border border-white/10 bg-black/35 p-4 space-y-2.5">
                <div className="flex items-center justify-between">
                  <span className="text-xs font-semibold text-white flex items-center gap-1.5">
                    <ShieldCheck className="w-4 h-4 text-emerald-400" />
                    Carmack + RLEW Serialization Integrity
                  </span>
                  <span className="text-[11px] font-mono text-slate-400">
                    Built in {serialized.elapsedMs} ms
                  </span>
                </div>

                <div className="grid grid-cols-1 gap-1.5 text-[11px] font-mono">
                  <div className="flex justify-between gap-2 bg-black/40 px-2.5 py-1.5 rounded">
                    <span className="text-slate-400">Baseline SHA-256:</span>
                    <span className="text-slate-200 truncate">{mapSet.originalSha256}</span>
                  </div>
                  <div className="flex justify-between gap-2 bg-black/40 px-2.5 py-1.5 rounded">
                    <span className="text-slate-400">Current Output SHA-256:</span>
                    <span className={isByteExact ? 'text-emerald-300 truncate' : 'text-[#FFFF55] truncate'}>
                      {serialized.sha256}
                    </span>
                  </div>
                  <div className="flex justify-between gap-2 bg-black/40 px-2.5 py-1.5 rounded">
                    <span className="text-slate-400">Output Size:</span>
                    <span className="text-white">
                      {serialized.gamemaps.length.toLocaleString()} B (Baseline:{' '}
                      {mapSet.originalSize.toLocaleString()} B)
                    </span>
                  </div>
                </div>

                <div className="flex flex-wrap items-center gap-2 pt-1">
                  <button
                    type="button"
                    onClick={handleRunRoundTripCheck}
                    className="px-3 py-1.5 rounded-lg bg-emerald-500/15 border border-emerald-500/40 text-emerald-300 text-xs font-medium hover:bg-emerald-500/25"
                  >
                    Verify Decompress → Recompress Round-Trip
                  </button>
                  {dirtyCount > 0 && (
                    <button
                      type="button"
                      onClick={() => {
                        onResetToOriginal();
                        setRoundTripReport(null);
                      }}
                      className="px-3 py-1.5 rounded-lg bg-rose-500/15 border border-rose-500/40 text-rose-300 text-xs font-medium flex items-center gap-1 hover:bg-rose-500/25"
                    >
                      <RotateCcw className="w-3.5 h-3.5" /> Revert All Edits
                    </button>
                  )}
                </div>

                {roundTripReport && (
                  <div className="text-[11px] font-mono px-3 py-2 rounded bg-emerald-500/10 border border-emerald-500/30 text-emerald-200">
                    {roundTripReport.exact ? 'PASS' : 'DIFF'}: Full 20-level parse + recompress in{' '}
                    {roundTripReport.ms} ms • SHA-256 {roundTripReport.sha256.slice(0, 16)}...
                  </div>
                )}
              </div>

              {/* Download Actions */}
              <div className="grid grid-cols-1 sm:grid-cols-2 gap-2.5">
                <button
                  type="button"
                  onClick={() =>
                    triggerDownload(
                      new Blob([new Uint8Array(serialized.gamemaps)], {
                        type: 'application/octet-stream',
                      }),
                      'GAMEMAPS.CK4',
                    )
                  }
                  className="p-3 rounded-xl bg-[#55FFFF]/15 border border-[#55FFFF]/45 text-left hover:bg-[#55FFFF]/25 transition"
                >
                  <div className="flex items-center justify-between text-xs font-semibold text-[#55FFFF]">
                    <span>Download GAMEMAPS.CK4</span>
                    <Download className="w-4 h-4" />
                  </div>
                  <div className="text-[11px] font-mono text-slate-300 mt-1">
                    {serialized.gamemaps.length.toLocaleString()} bytes • 20 levels
                  </div>
                </button>

                <button
                  type="button"
                  onClick={() =>
                    triggerDownload(
                      new Blob([new Uint8Array(serialized.maphead402)], {
                        type: 'application/octet-stream',
                      }),
                      'MAPHEAD.CK4',
                    )
                  }
                  className="p-3 rounded-xl bg-[#55FF55]/15 border border-[#55FF55]/45 text-left hover:bg-[#55FF55]/25 transition"
                >
                  <div className="flex items-center justify-between text-xs font-semibold text-[#55FF55]">
                    <span>Download MAPHEAD.CK4 (Header)</span>
                    <Download className="w-4 h-4" />
                  </div>
                  <div className="text-[11px] font-mono text-slate-300 mt-1">
                    402 bytes • RLEW + 100 pointers (CK4Patch)
                  </div>
                </button>

                <button
                  type="button"
                  onClick={() =>
                    triggerDownload(
                      new Blob([new Uint8Array(serialized.mapheadFull)], {
                        type: 'application/octet-stream',
                      }),
                      'MAPHEAD_FULL.CK4',
                    )
                  }
                  className="p-3 rounded-xl bg-white/5 border border-white/15 text-left hover:bg-white/10 transition"
                >
                  <div className="flex items-center justify-between text-xs font-semibold text-white">
                    <span>Download Full MAPHEAD (+Tileinfo)</span>
                    <Download className="w-4 h-4" />
                  </div>
                  <div className="text-[11px] font-mono text-slate-400 mt-1">
                    {serialized.mapheadFull.length.toLocaleString()} bytes • includes 23 KB tileinfo
                  </div>
                </button>

                <button
                  type="button"
                  onClick={() =>
                    triggerDownload(
                      new Blob([serializeSingleLevelJson(currentMap)], {
                        type: 'application/json',
                      }),
                      `keen4_level_${String(currentMap.index).padStart(2, '0')}_${currentMap.name.replace(/\s+/g, '_')}.json`,
                    )
                  }
                  className="p-3 rounded-xl bg-white/5 border border-white/15 text-left hover:bg-white/10 transition"
                >
                  <div className="flex items-center justify-between text-xs font-semibold text-white">
                    <span>Export Level #{currentMap.index} JSON</span>
                    <FileJson className="w-4 h-4 text-[#FF55FF]" />
                  </div>
                  <div className="text-[11px] font-mono text-slate-400 mt-1">
                    {currentMap.name} ({currentMap.width}×{currentMap.height})
                  </div>
                </button>
              </div>

              {/* CK4Patch Snippet */}
              <div className="rounded-xl border border-white/10 bg-black/30 p-3 flex items-center justify-between gap-3">
                <pre className="text-[11px] font-mono text-slate-300 leading-snug">
                  {ck4PatchSnippet}
                </pre>
                <button
                  type="button"
                  onClick={() => {
                    void navigator.clipboard.writeText(ck4PatchSnippet);
                    setCopiedPatch(true);
                    setTimeout(() => setCopiedPatch(false), 1500);
                  }}
                  className="px-2.5 py-1.5 rounded bg-white/10 text-xs text-white flex items-center gap-1 shrink-0"
                >
                  <Copy className="w-3.5 h-3.5" />
                  {copiedPatch ? 'Copied' : 'Copy .PAT'}
                </button>
              </div>
            </>
          ) : (
            <div className="space-y-4">
              {importError && (
                <div className="rounded-lg bg-rose-500/15 border border-rose-500/40 px-3 py-2 text-xs text-rose-200">
                  {importError}
                </div>
              )}
              {importSuccess && (
                <div className="rounded-lg bg-emerald-500/15 border border-emerald-500/40 px-3 py-2 text-xs text-emerald-200">
                  {importSuccess}
                </div>
              )}

              <div className="rounded-xl border border-white/10 bg-black/30 p-4 space-y-3">
                <div className="text-xs font-semibold text-white flex items-center gap-2">
                  <FileUp className="w-4 h-4 text-[#55FFFF]" />
                  Import Full GAMEMAPS.CK4 (+ Optional MAPHEAD.CK4)
                </div>
                <p className="text-xs text-slate-400">
                  Supply <code className="text-slate-200">GAMEMAPS.CK4</code> by itself (we
                  auto-scan <code className="text-slate-200">!ID!</code> headers) or pair it with a
                  matching <code className="text-slate-200">MAPHEAD.CK4</code>.
                </p>

                <div className="grid grid-cols-1 sm:grid-cols-2 gap-3 text-xs">
                  <label className="rounded-lg border border-dashed border-white/20 p-3 cursor-pointer hover:border-[#55FFFF]/60">
                    <div className="font-semibold text-slate-200">1. GAMEMAPS.CK4 (Required)</div>
                    <div className="text-[11px] font-mono text-slate-400 mt-1 truncate">
                      {importGamemapsFile ? importGamemapsFile.name : 'Choose GAMEMAPS.CK4...'}
                    </div>
                    <input
                      type="file"
                      className="hidden"
                      onChange={(e) => setImportGamemapsFile(e.target.files?.[0] ?? null)}
                    />
                  </label>

                  <label className="rounded-lg border border-dashed border-white/20 p-3 cursor-pointer hover:border-[#55FFFF]/60">
                    <div className="font-semibold text-slate-200">2. MAPHEAD.CK4 (Optional)</div>
                    <div className="text-[11px] font-mono text-slate-400 mt-1 truncate">
                      {importMapheadFile ? importMapheadFile.name : 'Auto-scan !ID! headers'}
                    </div>
                    <input
                      type="file"
                      className="hidden"
                      onChange={(e) => setImportMapheadFile(e.target.files?.[0] ?? null)}
                    />
                  </label>
                </div>

                <button
                  type="button"
                  disabled={!importGamemapsFile}
                  onClick={() => void handleImportPack()}
                  className="px-4 py-2 rounded-lg bg-[#55FFFF] text-[#0B0D12] font-semibold text-xs disabled:opacity-40"
                >
                  Load Level Pack into Editor
                </button>
              </div>

              <div className="rounded-xl border border-white/10 bg-black/30 p-4 space-y-2.5">
                <div className="text-xs font-semibold text-white flex items-center gap-2">
                  <FileJson className="w-4 h-4 text-[#FF55FF]" />
                  Import Single Level JSON into Slot #{currentMap.index} ({currentMap.name})
                </div>
                <label className="inline-block px-3 py-1.5 rounded-lg bg-white/10 text-xs font-medium text-white hover:bg-white/15 cursor-pointer">
                  Choose Level .json
                  <input
                    type="file"
                    accept=".json,application/json"
                    className="hidden"
                    onChange={(e) => {
                      const f = e.target.files?.[0];
                      if (f) void handleImportJson(f);
                    }}
                  />
                </label>
              </div>
            </div>
          )}
        </div>
      </div>
    </div>
  );
};
