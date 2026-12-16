import type { PalettePresetId } from '../formats/palette';

export type DifficultyMode = 'easy' | 'normal' | 'hard';
export type AspectMode = 'auto' | 'widescreen16x9' | 'classic4x3' | 'crt4x3' | 'integer';
export type SfxMode = 'adlib' | 'pc-speaker' | 'off';

export interface LevelMeta {
  map_index: number;
  name: string;
  entry_text: string;
  song_index: number;
}

export interface InitMetadata {
  levels: LevelMeta[];
  songNames: string[];
  introStory: string;
  spriteCount: number;
  tile16Count: number;
  tile16mCount: number;
}

export interface TelemetrySnapshot {
  mode: string;
  difficulty: DifficultyMode;
  mapIndex: number;
  mapName: string;
  score: number;
  lives: number;
  ammo: number;
  drops: number;
  gems: [number, number, number, number];
  councilRescued: number;
  completedLevels: boolean[];
  hasWetsuit: boolean;
  keenX: number;
  keenY: number;
  keenAction: string;
  activeActors: number;
  songIndex: number | null;
  sfxMode: SfxMode;
  musicEnabled: boolean;
  hoveredWorldLevel: number | null;
  hoveredWorldName: string | null;
  dialogTitle: string | null;
  dialogBody: string | null;
  rewindDepth: number;
  rewindMax: number;
  paused: boolean;
  speed: number;
  fps: number;
  gamepadConnected: boolean;
  frameWidth: number;
  frameHeight: number;
}

export interface KeyBindings {
  left: string;
  right: string;
  up: string;
  down: string;
  jump: string;
  pogo: string;
  fire: string;
  rewind: string;
  pause: string;
}

export interface DisplaySettings {
  widescreen: boolean;
  palette: PalettePresetId;
  aspectMode: AspectMode;
  showScorebox: boolean;
  crtScanlines: boolean;
  crtBezel: boolean;
}

export interface AudioSettings {
  masterVolume: number;
  musicVolume: number;
  sfxVolume: number;
  muted: boolean;
  sfxMode: SfxMode;
  musicEnabled: boolean;
  forceSong: number; // -1 auto, 0..5 manual
}

export interface AssistSettings {
  coyoteTime: boolean;
  jumpBuffer: boolean;
}

export interface CheatFlags {
  godMode: boolean;
  jumpCheat: boolean;
  noClip: boolean;
}

export interface DebugOverlays {
  collisionGrid: boolean;
  actorHitboxes: boolean;
  fgPriority: boolean;
  infoplaneTags: boolean;
}

export interface SaveSlotRecord {
  slot: number;
  timestamp: number;
  mapIndex: number;
  mapName: string;
  score: number;
  lives: number;
  thumbnailUrl: string;
  stateJson: string;
}

export const CLASSIC_BINDINGS: KeyBindings = {
  left: 'ArrowLeft',
  right: 'ArrowRight',
  up: 'ArrowUp',
  down: 'ArrowDown',
  jump: 'ControlLeft',
  pogo: 'AltLeft',
  fire: 'Space',
  rewind: 'Backspace',
  pause: 'Escape',
};

export const WASD_BINDINGS: KeyBindings = {
  left: 'KeyA',
  right: 'KeyD',
  up: 'KeyW',
  down: 'KeyS',
  jump: 'KeyJ',
  pogo: 'KeyK',
  fire: 'KeyL',
  rewind: 'Backspace',
  pause: 'Escape',
};

/** Every `KeyboardEvent.code` the engine can map to a game action. */
export const SUPPORTED_KEY_CODES: ReadonlySet<string> = new Set([
  ...Array.from({ length: 26 }, (_, i) => `Key${String.fromCharCode(65 + i)}`),
  ...Array.from({ length: 10 }, (_, i) => `Digit${i}`),
  ...Array.from({ length: 12 }, (_, i) => `F${i + 1}`),
  ...Array.from({ length: 10 }, (_, i) => `Numpad${i}`),
  'ArrowLeft',
  'ArrowRight',
  'ArrowUp',
  'ArrowDown',
  'Space',
  'Enter',
  'Escape',
  'Backspace',
  'Tab',
  'ShiftLeft',
  'ShiftRight',
  'ControlLeft',
  'ControlRight',
  'AltLeft',
  'AltRight',
  'MetaLeft',
  'MetaRight',
  'NumpadAdd',
  'NumpadSubtract',
  'NumpadMultiply',
  'NumpadDivide',
  'NumpadDecimal',
  'NumpadEnter',
  'Minus',
  'Equal',
  'BracketLeft',
  'BracketRight',
  'Backslash',
  'Semicolon',
  'Quote',
  'Backquote',
  'Comma',
  'Period',
  'Slash',
  'CapsLock',
  'Insert',
  'Delete',
  'Home',
  'End',
  'PageUp',
  'PageDown',
]);

/** Keys owned by fixed UI shortcuts; they can never be bound to an action. */
export const RESERVED_UI_CODES: ReadonlySet<string> = new Set([
  'F2',
  'F3',
  'F5',
  'F9',
  'F11',
]);

const PRETTY_CODES: Record<string, string> = {
  ArrowLeft: 'Arrow Left',
  ArrowRight: 'Arrow Right',
  ArrowUp: 'Arrow Up',
  ArrowDown: 'Arrow Down',
  ControlLeft: 'Left Ctrl',
  ControlRight: 'Right Ctrl',
  AltLeft: 'Left Alt',
  AltRight: 'Right Alt',
  ShiftLeft: 'Left Shift',
  ShiftRight: 'Right Shift',
  MetaLeft: 'Left Meta',
  MetaRight: 'Right Meta',
  Escape: 'Esc',
  CapsLock: 'Caps Lock',
  PageUp: 'Page Up',
  PageDown: 'Page Down',
  NumpadAdd: 'Num +',
  NumpadSubtract: 'Num -',
  NumpadMultiply: 'Num *',
  NumpadDivide: 'Num /',
  NumpadDecimal: 'Num .',
  NumpadEnter: 'Num Enter',
  Minus: '-',
  Equal: '=',
  BracketLeft: '[',
  BracketRight: ']',
  Backslash: '\\',
  Semicolon: ';',
  Quote: "'",
  Backquote: '`',
  Comma: ',',
  Period: '.',
  Slash: '/',
};

/** Human-readable label for a `KeyboardEvent.code`. */
export function prettyCode(code: string): string {
  if (PRETTY_CODES[code]) return PRETTY_CODES[code];
  if (/^Key[A-Z]$/.test(code)) return code.slice(3);
  if (/^Digit\d$/.test(code)) return code.slice(5);
  if (/^Numpad\d$/.test(code)) return `Num ${code.slice(6)}`;
  return code;
}

export const DEFAULT_DISPLAY_SETTINGS: DisplaySettings = {
  widescreen: true,
  palette: 'ega',
  aspectMode: 'auto',
  showScorebox: true,
  crtScanlines: false,
  crtBezel: true,
};

export const DEFAULT_AUDIO_SETTINGS: AudioSettings = {
  masterVolume: 0.85,
  musicVolume: 0.72,
  sfxVolume: 0.9,
  muted: false,
  sfxMode: 'adlib',
  musicEnabled: true,
  forceSong: -1,
};

export const DEFAULT_ASSIST_SETTINGS: AssistSettings = {
  coyoteTime: false,
  jumpBuffer: false,
};
