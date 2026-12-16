/**
 * Keeps the last pack the user picked (not dev-server packs) across page
 * reloads, in the vault database's 'files' store: a zip Blob (picked folders
 * are kept as a stored-method zip) or a folder handle, plus a meta record that
 * is written last, so a half-written save is never restored.
 */
import { vaultGetMany, vaultWrite } from './bridge';

export const IDB_PACK_META = 'hdpack:meta';
export const IDB_PACK_ZIP = 'hdpack:zip';
export const IDB_PACK_DIR = 'hdpack:dir';

export type StoredPackKind = 'zip' | 'files' | 'folder-handle';

export interface StoredPackMeta {
  kind: StoredPackKind;
  name: string;
  savedAt: number;
}

export type StoredPack =
  | { meta: StoredPackMeta & { kind: 'zip' | 'files' }; zip: Blob }
  | { meta: StoredPackMeta & { kind: 'folder-handle' }; dir: FileSystemDirectoryHandle };

function isMeta(v: unknown): v is StoredPackMeta {
  if (!v || typeof v !== 'object') return false;
  const o = v as Record<string, unknown>;
  return (
    (o.kind === 'zip' || o.kind === 'files' || o.kind === 'folder-handle') &&
    typeof o.name === 'string' &&
    typeof o.savedAt === 'number'
  );
}

/** The stored pack, or null (nothing stored, incomplete, or IndexedDB unavailable). */
export async function readStoredPack(): Promise<StoredPack | null> {
  try {
    const [meta, zip, dir] = await vaultGetMany([IDB_PACK_META, IDB_PACK_ZIP, IDB_PACK_DIR]);
    if (!isMeta(meta)) return null;
    if ((meta.kind === 'zip' || meta.kind === 'files') && zip instanceof Blob) {
      return { meta: meta as StoredPackMeta & { kind: 'zip' | 'files' }, zip };
    }
    if (meta.kind === 'folder-handle' && dir && typeof dir === 'object' && (dir as FileSystemHandle).kind === 'directory') {
      return { meta: meta as StoredPackMeta & { kind: 'folder-handle' }, dir: dir as FileSystemDirectoryHandle };
    }
    return null;
  } catch (err) {
    console.warn('Could not read the stored HD pack:', err);
    return null;
  }
}

/** Stores a zip (or a folder repacked as one). Resolves false on failure. */
export async function storeZipPack(kind: 'zip' | 'files', name: string, zip: Blob): Promise<boolean> {
  try {
    const meta: StoredPackMeta = { kind, name, savedAt: Date.now() };
    await vaultWrite(
      [
        [IDB_PACK_ZIP, zip],
        [IDB_PACK_META, meta],
      ],
      [IDB_PACK_META, IDB_PACK_DIR],
    );
    return true;
  } catch (err) {
    console.warn('Could not keep the HD pack in IndexedDB:', err);
    return false;
  }
}

/** Stores a folder handle. Resolves false on failure. */
export async function storeFolderPack(handle: FileSystemDirectoryHandle): Promise<boolean> {
  try {
    const meta: StoredPackMeta = { kind: 'folder-handle', name: handle.name, savedAt: Date.now() };
    await vaultWrite(
      [
        [IDB_PACK_DIR, handle],
        [IDB_PACK_META, meta],
      ],
      [IDB_PACK_META, IDB_PACK_ZIP],
    );
    return true;
  } catch (err) {
    console.warn('Could not keep the HD pack folder in IndexedDB:', err);
    return false;
  }
}

/** Forgets the stored pack. */
export async function forgetStoredPack(): Promise<void> {
  try {
    await vaultWrite([], [IDB_PACK_META, IDB_PACK_ZIP, IDB_PACK_DIR]);
  } catch (err) {
    console.warn('Could not forget the stored HD pack:', err);
  }
}
