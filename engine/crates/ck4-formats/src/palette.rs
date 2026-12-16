use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum PalettePreset {
    #[default]
    Ega,
    Dimmed,
    GreenCrt,
    AmberCrt,
}

pub const BASE_EGA_RGB: [[u8; 3]; 16] = [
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

impl PalettePreset {
    pub fn rgba_table(self) -> [[u8; 4]; 16] {
        let mut table = [[0u8; 4]; 16];
        for (i, [r, g, b]) in BASE_EGA_RGB.iter().copied().enumerate() {
            let mapped = match self {
                PalettePreset::Ega => [r, g, b],
                PalettePreset::Dimmed => {
                    if i == 0 {
                        [0, 0, 0]
                    } else {
                        [
                            ((r as f32) * 0.35).round() as u8,
                            ((g as f32) * 0.35).round() as u8,
                            ((b as f32) * 0.45).round() as u8,
                        ]
                    }
                }
                PalettePreset::GreenCrt => {
                    let lum = (0.299 * r as f32 + 0.587 * g as f32 + 0.114 * b as f32) / 255.0;
                    [
                        (lum * 36.0).round() as u8,
                        (lum * 255.0).round() as u8,
                        (lum * 84.0).round() as u8,
                    ]
                }
                PalettePreset::AmberCrt => {
                    let lum = (0.299 * r as f32 + 0.587 * g as f32 + 0.114 * b as f32) / 255.0;
                    [
                        (lum * 255.0).round() as u8,
                        (lum * 176.0).round() as u8,
                        (lum * 32.0).round() as u8,
                    ]
                }
            };
            table[i] = [mapped[0], mapped[1], mapped[2], 255];
        }
        table
    }

    /// Converts an EGA mode 0x0D palette register (0..=0x3F) into its 16-color
    /// CGA/EGA palette index (0..=15): bits 0..2 select B/G/R, bit 4 (0x10)
    /// supplies intensity.
    pub fn remap_ega_registers(self, regs: &[u8; 16]) -> [[u8; 4]; 16] {
        let base = self.rgba_table();
        let mut out = [[0u8; 4]; 16];
        for (i, &r) in regs.iter().enumerate() {
            let idx = ((r & 0x07) | if (r & 0x10) != 0 { 8 } else { 0 }) as usize;
            out[i] = base[idx];
        }
        out
    }
}
