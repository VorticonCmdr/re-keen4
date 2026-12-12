export type PalettePresetId = 'ega' | 'dimmed' | 'green-crt' | 'amber-crt';

export interface PalettePreset {
  id: PalettePresetId;
  label: string;
  colorsHex: readonly string[];
  rgba: Uint8ClampedArray; // 16 * 4 bytes
}

const EGA_NAMES = [
  'Black',
  'Blue',
  'Green',
  'Cyan',
  'Red',
  'Magenta',
  'Brown',
  'Light Gray',
  'Dark Gray',
  'Light Blue',
  'Light Green',
  'Light Cyan',
  'Light Red',
  'Light Magenta',
  'Yellow',
  'White',
] as const;

export const EGA_COLOR_NAMES = EGA_NAMES;

const BASE_EGA_RGB: readonly [number, number, number][] = [
  [0x00, 0x00, 0x00], // 0 Black
  [0x00, 0x00, 0xaa], // 1 Blue
  [0x00, 0xaa, 0x00], // 2 Green
  [0x00, 0xaa, 0xaa], // 3 Cyan
  [0xaa, 0x00, 0x00], // 4 Red
  [0xaa, 0x00, 0xaa], // 5 Magenta
  [0xaa, 0x55, 0x00], // 6 Brown
  [0xaa, 0xaa, 0xaa], // 7 Light Gray
  [0x55, 0x55, 0x55], // 8 Dark Gray
  [0x55, 0x55, 0xff], // 9 Light Blue
  [0x55, 0xff, 0x55], // 10 Light Green
  [0x55, 0xff, 0xff], // 11 Light Cyan
  [0xff, 0x55, 0x55], // 12 Light Red
  [0xff, 0x55, 0xff], // 13 Light Magenta
  [0xff, 0xff, 0x55], // 14 Yellow
  [0xff, 0xff, 0xff], // 15 White
];

function buildPreset(
  id: PalettePresetId,
  label: string,
  mapColor: (rgb: readonly [number, number, number], idx: number) => [number, number, number],
): PalettePreset {
  const rgba = new Uint8ClampedArray(16 * 4);
  const colorsHex: string[] = [];
  for (let i = 0; i < 16; i++) {
    const [r, g, b] = mapColor(BASE_EGA_RGB[i], i);
    rgba[i * 4] = r;
    rgba[i * 4 + 1] = g;
    rgba[i * 4 + 2] = b;
    rgba[i * 4 + 3] = 255;
    colorsHex.push(
      `#${r.toString(16).padStart(2, '0')}${g.toString(16).padStart(2, '0')}${b.toString(16).padStart(2, '0')}`,
    );
  }
  return { id, label, colorsHex, rgba };
}

export const PALETTE_PRESETS: Record<PalettePresetId, PalettePreset> = {
  ega: buildPreset('ega', 'Standard EGA', ([r, g, b]) => [r, g, b]),
  dimmed: buildPreset('dimmed', 'Lights Out (Cave Dark)', ([r, g, b], idx) => {
    if (idx === 0) return [0, 0, 0];
    return [Math.round(r * 0.35), Math.round(g * 0.35), Math.round(b * 0.45)];
  }),
  'green-crt': buildPreset('green-crt', 'P39 Green Phosphor', ([r, g, b]) => {
    const lum = (0.299 * r + 0.587 * g + 0.114 * b) / 255;
    return [Math.round(lum * 36), Math.round(lum * 255), Math.round(lum * 84)];
  }),
  'amber-crt': buildPreset('amber-crt', 'P3 Amber CRT', ([r, g, b]) => {
    const lum = (0.299 * r + 0.587 * g + 0.114 * b) / 255;
    return [Math.round(lum * 255), Math.round(lum * 176), Math.round(lum * 32)];
  }),
};
