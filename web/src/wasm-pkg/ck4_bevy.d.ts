/* tslint:disable */
/* eslint-disable */

/**
 * Returns `[w_lo, w_hi, h_lo, h_hi, ...rgba]` for save-state PNG capture.
 */
export function capture_thumbnail_rgba(): Uint8Array;

/**
 * Effective and requested mode, pack, picture rectangle, snapped divider and timings.
 */
export function get_gfx_state_json(): string;

export function get_telemetry_json(): string;

export function grant_cheat_items(): void;

/**
 * Loads the built-in hue-shifted debug pack at `scale` (clamped to 2..=6).
 */
export function hd_debug_pack(scale: number): void;

/**
 * Drops the pack being loaded; the shown pack stays.
 */
export function hd_pack_abort(): void;

/**
 * Starts loading a pack from the text of `pack.json` (empty when there is none), aborting any
 * load in progress. Returns `{"messages":[{"severity","code","file","text"}]}`.
 */
export function hd_pack_begin(manifest_json: string): string;

/**
 * Makes the pack being loaded the shown pack. Returns the report:
 * `{"name","author","scale","coverage":{class:{"replaced","total"}},"decodedBytes","messages"}`.
 */
export function hd_pack_commit(): string;

/**
 * Adds or replaces one pack file (path relative to the pack root): in the pack being loaded,
 * else as a live edit of the committed pack. Returns `{"messages":[...]}`.
 */
export function hd_pack_put_file(path: string, bytes: Uint8Array | number[]): string;

/**
 * Removes one pack file (same routing as `hd_pack_put_file`). Returns `{"messages":[...]}`.
 */
export function hd_pack_remove_file(path: string): string;

/**
 * Unloads the HD pack; the picture goes back to EGA.
 */
export function hd_pack_unload(): void;

/**
 * Assets under a canvas point in CSS pixels, top-most first:
 * `{"items":[{"class","index","chunk","replaced","file","sheet":{"file","col","row"}|null,
 * "localX","localY"}],"x","y"}`.
 */
export function hd_pick_json(x: number, y: number): string;

/**
 * Report of the committed pack (shape as `hd_pack_commit`), or `null`.
 */
export function hd_report_json(): string;

export function hot_swap_gamemaps(maps: Uint8Array | number[]): void;

export function init_engine(exe: Uint8Array | number[], ega: Uint8Array | number[], maps: Uint8Array | number[], audio: Uint8Array | number[]): string;

export function load_state_json(json: string): void;

export function open_help_screens(): void;

export function open_high_scores(): void;

export function open_paddle_war(): void;

export function open_status_screen(): void;

export function play_demo(demo_idx: number): void;

export function play_intro_sequence(): void;

export function render_audio_samples(out: Float32Array): void;

export function return_to_world_map(): void;

export function save_state_json(): string;

export function set_assist_json(json: string): void;

export function set_audio_config_json(json: string): void;

/**
 * Sets the output sample rate of `render_audio_samples` to the browser
 * AudioContext's rate. Rates outside 8000..=192000 are ignored; an unchanged
 * rate is a no-op. Changing it restarts the current song.
 */
export function set_audio_sample_rate(rate: number): void;

export function set_cheats_json(json: string): void;

export function set_debug_json(json: string): void;

export function set_display_config_json(json: string): void;

/**
 * `song >= 0` forces that song; `song < 0` clears the force and goes back to
 * the song the game currently wants. Repeating the current setting is a no-op
 * (the web UI re-applies it after every audio settings change).
 */
export function set_force_song(song: number): void;

/**
 * `{"mode":"ega"|"hd"|"split","split":0..1,"highlightFallbacks":bool}`.
 */
export function set_gfx_json(json: string): void;

/**
 * Moves the split divider (fraction of the canvas width, 0..=1).
 */
export function set_gfx_split(split: number): void;

export function set_key_bindings_json(json: string): void;

export function set_keyboard_capture(enabled: boolean): void;

export function set_playback_state(paused: boolean, speed: number, rewinding: boolean): void;

export function set_virtual_input(mask: number): void;

export function start_bevy_app(canvas_selector: string): void;

export function start_new_game(difficulty: number): void;

export function step_single_frame(): void;

export function warp_to_level(map_idx: number, difficulty: number): void;

export function win_current_level(): void;

export type InitInput = RequestInfo | URL | Response | BufferSource | WebAssembly.Module;

export interface InitOutput {
    readonly memory: WebAssembly.Memory;
    readonly capture_thumbnail_rgba: () => [number, number];
    readonly get_gfx_state_json: () => [number, number];
    readonly get_telemetry_json: () => [number, number];
    readonly grant_cheat_items: () => void;
    readonly hd_debug_pack: (a: number) => void;
    readonly hd_pack_abort: () => void;
    readonly hd_pack_begin: (a: number, b: number) => [number, number];
    readonly hd_pack_commit: () => [number, number];
    readonly hd_pack_put_file: (a: number, b: number, c: number, d: number) => [number, number];
    readonly hd_pack_remove_file: (a: number, b: number) => [number, number];
    readonly hd_pack_unload: () => void;
    readonly hd_pick_json: (a: number, b: number) => [number, number];
    readonly hd_report_json: () => [number, number];
    readonly hot_swap_gamemaps: (a: number, b: number) => [number, number];
    readonly init_engine: (a: number, b: number, c: number, d: number, e: number, f: number, g: number, h: number) => [number, number, number, number];
    readonly load_state_json: (a: number, b: number) => [number, number];
    readonly open_help_screens: () => void;
    readonly open_high_scores: () => void;
    readonly open_paddle_war: () => void;
    readonly open_status_screen: () => void;
    readonly play_demo: (a: number) => void;
    readonly play_intro_sequence: () => void;
    readonly render_audio_samples: (a: number, b: number, c: any) => void;
    readonly return_to_world_map: () => void;
    readonly save_state_json: () => [number, number, number, number];
    readonly set_assist_json: (a: number, b: number) => [number, number];
    readonly set_audio_config_json: (a: number, b: number) => [number, number];
    readonly set_audio_sample_rate: (a: number) => void;
    readonly set_cheats_json: (a: number, b: number) => [number, number];
    readonly set_debug_json: (a: number, b: number) => [number, number];
    readonly set_display_config_json: (a: number, b: number) => [number, number];
    readonly set_force_song: (a: number) => void;
    readonly set_gfx_json: (a: number, b: number) => [number, number];
    readonly set_gfx_split: (a: number) => void;
    readonly set_key_bindings_json: (a: number, b: number) => [number, number];
    readonly set_keyboard_capture: (a: number) => void;
    readonly set_playback_state: (a: number, b: number, c: number) => void;
    readonly set_virtual_input: (a: number) => void;
    readonly start_bevy_app: (a: number, b: number) => void;
    readonly start_new_game: (a: number) => void;
    readonly step_single_frame: () => void;
    readonly warp_to_level: (a: number, b: number) => void;
    readonly win_current_level: () => void;
    readonly wasm_bindgen_70d1b2bcb7a7720f___convert__closures_____invoke___js_sys_85869127f6f2bf48___Array__web_sys_37828488da830abb___features__gen_ResizeObserver__ResizeObserver______true_: (a: number, b: number, c: any, d: any) => void;
    readonly wasm_bindgen_70d1b2bcb7a7720f___convert__closures_____invoke___wasm_bindgen_70d1b2bcb7a7720f___JsValue__core_d941ad8722425d2e___result__Result_____wasm_bindgen_70d1b2bcb7a7720f___JsError___true_: (a: number, b: number, c: any) => [number, number];
    readonly wasm_bindgen_70d1b2bcb7a7720f___convert__closures_____invoke___wasm_bindgen_70d1b2bcb7a7720f___JsValue______true_: (a: number, b: number, c: any) => void;
    readonly wasm_bindgen_70d1b2bcb7a7720f___convert__closures_____invoke___wasm_bindgen_70d1b2bcb7a7720f___JsValue______true__46: (a: number, b: number, c: any) => void;
    readonly wasm_bindgen_70d1b2bcb7a7720f___convert__closures_____invoke___wasm_bindgen_70d1b2bcb7a7720f___JsValue______true__47: (a: number, b: number, c: any) => void;
    readonly wasm_bindgen_70d1b2bcb7a7720f___convert__closures_____invoke___wasm_bindgen_70d1b2bcb7a7720f___JsValue______true__48: (a: number, b: number, c: any) => void;
    readonly wasm_bindgen_70d1b2bcb7a7720f___convert__closures_____invoke___wasm_bindgen_70d1b2bcb7a7720f___JsValue______true__49: (a: number, b: number, c: any) => void;
    readonly wasm_bindgen_70d1b2bcb7a7720f___convert__closures_____invoke___wasm_bindgen_70d1b2bcb7a7720f___JsValue______true__50: (a: number, b: number, c: any) => void;
    readonly wasm_bindgen_70d1b2bcb7a7720f___convert__closures_____invoke___wasm_bindgen_70d1b2bcb7a7720f___JsValue______true__51: (a: number, b: number, c: any) => void;
    readonly wasm_bindgen_70d1b2bcb7a7720f___convert__closures_____invoke___wasm_bindgen_70d1b2bcb7a7720f___JsValue______true__52: (a: number, b: number, c: any) => void;
    readonly wasm_bindgen_70d1b2bcb7a7720f___convert__closures_____invoke_______true_: (a: number, b: number) => void;
    readonly __wbindgen_malloc: (a: number, b: number) => number;
    readonly __wbindgen_realloc: (a: number, b: number, c: number, d: number) => number;
    readonly __wbindgen_free: (a: number, b: number, c: number) => void;
    readonly __externref_table_alloc: () => number;
    readonly __wbindgen_externrefs: WebAssembly.Table;
    readonly __wbindgen_exn_store: (a: number) => void;
    readonly __wbindgen_destroy_closure: (a: number, b: number) => void;
    readonly __externref_table_dealloc: (a: number) => void;
    readonly __wbindgen_start: () => void;
}

export type SyncInitInput = BufferSource | WebAssembly.Module;

/**
 * Instantiates the given `module`, which can either be bytes or
 * a precompiled `WebAssembly.Module`.
 *
 * @param {{ module: SyncInitInput }} module - Passing `SyncInitInput` directly is deprecated.
 *
 * @returns {InitOutput}
 */
export function initSync(module: { module: SyncInitInput } | SyncInitInput): InitOutput;

/**
 * If `module_or_path` is {RequestInfo} or {URL}, makes a request and
 * for everything else, calls `WebAssembly.instantiate` directly.
 *
 * @param {{ module_or_path: InitInput | Promise<InitInput> }} module_or_path - Passing `InitInput` directly is deprecated.
 *
 * @returns {Promise<InitOutput>}
 */
export default function __wbg_init (module_or_path?: { module_or_path: InitInput | Promise<InitInput> } | InitInput | Promise<InitInput>): Promise<InitOutput>;
