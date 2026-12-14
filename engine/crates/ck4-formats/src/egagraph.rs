use crate::error::{read_i16_le, read_u16_le, read_u24_le, read_u32_le, FormatError};
use crate::huffman::{huff_expand, parse_huff_dict};

pub const STRUCT_PIC: usize = 0;
pub const STRUCT_PICM: usize = 1;
pub const STRUCT_SPRITE: usize = 2;
pub const START_FONT: usize = 3;
pub const NUM_FONTS: usize = 3;
pub const START_PICS: usize = 6;
pub const NUM_PICS: usize = 115;
pub const START_PICM: usize = 121;
pub const NUM_PICM: usize = 3;
pub const START_SPRITES: usize = 124;
pub const NUM_SPRITES: usize = 397;
pub const CHUNK_TILE8: usize = 521;
pub const CHUNK_TILE8M: usize = 522;
pub const START_TILE16: usize = 523;
pub const NUM_TILE16: usize = 1296;
pub const START_TILE16M: usize = 1819;
pub const NUM_TILE16M: usize = 2916;
pub const TOTAL_CHUNKS: usize = 4751;

/// Transparent index sentinel in decoded indexed pixel buffers.
pub const TRANSPARENT: u8 = 255;

#[derive(Debug, Clone, Copy)]
pub struct PicMeta {
    pub width_bytes: u16,
    pub width: u16,
    pub height: u16,
}

#[derive(Debug, Clone, Copy)]
pub struct SpriteMeta {
    pub width_bytes: i16,
    pub width: u16,
    pub height: u16,
    pub orgx: i16,
    pub orgy: i16,
    pub xl: i16,
    pub yl: i16,
    pub xh: i16,
    pub yh: i16,
    pub shifts: i16,
}

#[derive(Debug, Clone)]
pub struct IndexedBitmap {
    pub width: u16,
    pub height: u16,
    /// `0..=15` for EGA color, `TRANSPARENT` (`255`) for masked pixels.
    pub pixels: Vec<u8>,
}

#[derive(Debug, Clone)]
pub struct SpriteAsset {
    pub chunk_id: usize,
    pub meta: SpriteMeta,
    pub bitmap: IndexedBitmap,
}

#[derive(Debug, Clone)]
pub struct FontAsset {
    pub height: u16,
    pub locations: [u16; 256],
    pub widths: [u8; 256],
    pub raw_data: Vec<u8>,
}

impl FontAsset {
    pub fn measure_str(&self, s: &str) -> (u16, u16) {
        let mut max_w = 0u16;
        let mut line_w = 0u16;
        let mut lines = 1u16;
        for ch in s.bytes() {
            if ch == b'\n' {
                max_w = max_w.max(line_w);
                line_w = 0;
                lines += 1;
            } else {
                line_w = line_w.saturating_add(self.widths[ch as usize] as u16);
            }
        }
        max_w = max_w.max(line_w);
        (max_w, lines * self.height)
    }
}

pub struct EgaGraph {
    pub pic_table: Vec<PicMeta>,
    pub picm_table: Vec<PicMeta>,
    pub sprite_table: Vec<SpriteMeta>,
    pub fonts: Vec<FontAsset>,
    pub pics: Vec<Option<IndexedBitmap>>,
    pub picms: Vec<Option<IndexedBitmap>>,
    pub sprites: Vec<Option<SpriteAsset>>,
    /// 1296 unmasked 16x16 background tiles (`[u8; 256]` each, `TRANSPARENT` never set).
    pub tile16: Vec<[u8; 256]>,
    /// 2916 masked 16x16 foreground tiles (`[u8; 256]` each, `TRANSPARENT` for masked pixels).
    pub tile16m: Vec<[u8; 256]>,
}

impl EgaGraph {
    pub fn parse(bin: &[u8], raw_ega: &[u8]) -> Result<Self, FormatError> {
        let gr_dict = parse_huff_dict(bin, 0x2f350 + 0x6a86)?;

        let mut offsets = Vec::with_capacity(4752);
        for i in 0..4752 {
            offsets.push(read_u24_le(bin, 0x21560 + i * 3)?);
        }

        let decode_explicit = |chunk_id: usize| -> Result<Option<Vec<u8>>, FormatError> {
            let Some((start, len)) = compressed_slice(&offsets, raw_ega.len(), chunk_id) else {
                return Ok(None);
            };
            if len < 4 {
                return Ok(None);
            }
            let exp_len = read_u32_le(raw_ega, start)? as usize;
            Ok(Some(huff_expand(raw_ega, start + 4, exp_len, &gr_dict)?))
        };

        let decode_implicit = |chunk_id: usize, out_len: usize| -> Result<Option<Vec<u8>>, FormatError> {
            let Some((start, len)) = compressed_slice(&offsets, raw_ega.len(), chunk_id) else {
                return Ok(None);
            };
            if len == 0 {
                return Ok(None);
            }
            Ok(Some(huff_expand(raw_ega, start, out_len, &gr_dict)?))
        };

        let pic_raw = decode_explicit(STRUCT_PIC)?
            .ok_or_else(|| FormatError("Missing STRUCT_PIC chunk 0".into()))?;
        let mut pic_table = Vec::with_capacity(pic_raw.len() / 4);
        for i in 0..(pic_raw.len() / 4) {
            let wb = read_u16_le(&pic_raw, i * 4)?;
            let h = read_u16_le(&pic_raw, i * 4 + 2)?;
            pic_table.push(PicMeta {
                width_bytes: wb,
                width: wb.saturating_mul(8),
                height: h,
            });
        }

        let picm_raw = decode_explicit(STRUCT_PICM)?
            .ok_or_else(|| FormatError("Missing STRUCT_PICM chunk 1".into()))?;
        let mut picm_table = Vec::with_capacity(picm_raw.len() / 4);
        for i in 0..(picm_raw.len() / 4) {
            let wb = read_u16_le(&picm_raw, i * 4)?;
            let h = read_u16_le(&picm_raw, i * 4 + 2)?;
            picm_table.push(PicMeta {
                width_bytes: wb,
                width: wb.saturating_mul(8),
                height: h,
            });
        }

        let spr_raw = decode_explicit(STRUCT_SPRITE)?
            .ok_or_else(|| FormatError("Missing STRUCT_SPRITE chunk 2".into()))?;
        let mut sprite_table = Vec::with_capacity(spr_raw.len() / 18);
        for i in 0..(spr_raw.len() / 18) {
            let o = i * 18;
            let wb = read_i16_le(&spr_raw, o)?;
            let h = read_i16_le(&spr_raw, o + 2)?.max(0) as u16;
            sprite_table.push(SpriteMeta {
                width_bytes: wb,
                width: (wb.max(0) as u16).saturating_mul(8),
                height: h,
                orgx: read_i16_le(&spr_raw, o + 4)?,
                orgy: read_i16_le(&spr_raw, o + 6)?,
                xl: read_i16_le(&spr_raw, o + 8)?,
                yl: read_i16_le(&spr_raw, o + 10)?,
                xh: read_i16_le(&spr_raw, o + 12)?,
                yh: read_i16_le(&spr_raw, o + 14)?,
                shifts: read_i16_le(&spr_raw, o + 16)?,
            });
        }

        // Fonts 0..2
        let mut fonts = Vec::with_capacity(NUM_FONTS);
        for idx in 0..NUM_FONTS {
            if let Some(raw_data) = decode_explicit(START_FONT + idx)? {
                let height = read_u16_le(&raw_data, 0)?;
                let mut locations = [0u16; 256];
                for (c, slot) in locations.iter_mut().enumerate() {
                    *slot = read_u16_le(&raw_data, 2 + c * 2)?;
                }
                let mut widths = [0u8; 256];
                if raw_data.len() >= 770 {
                    widths.copy_from_slice(&raw_data[514..770]);
                }
                fonts.push(FontAsset {
                    height,
                    locations,
                    widths,
                    raw_data,
                });
            }
        }

        // Pics 0..115 (chunks 6..120)
        let mut pics = Vec::with_capacity(NUM_PICS);
        for idx in 0..NUM_PICS {
            let chunk_id = START_PICS + idx;
            let meta = pic_table.get(idx).copied();
            let bmp = match (meta, decode_explicit(chunk_id)?) {
                (Some(m), Some(data)) if m.width_bytes > 0 && m.height > 0 => {
                    Some(decode_planar(&data, m.width_bytes as usize, m.height as usize, false))
                }
                _ => None,
            };
            pics.push(bmp);
        }

        // PicMs 0..3 (chunks 121..123)
        let mut picms = Vec::with_capacity(NUM_PICM);
        for idx in 0..NUM_PICM {
            let chunk_id = START_PICM + idx;
            let meta = picm_table.get(idx).copied();
            let bmp = match (meta, decode_explicit(chunk_id)?) {
                (Some(m), Some(data)) if m.width_bytes > 0 && m.height > 0 => {
                    Some(decode_planar(&data, m.width_bytes as usize, m.height as usize, true))
                }
                _ => None,
            };
            picms.push(bmp);
        }

        // Sprites 0..397 (chunks 124..520)
        let mut sprites = Vec::with_capacity(NUM_SPRITES);
        for idx in 0..NUM_SPRITES {
            let chunk_id = START_SPRITES + idx;
            let meta = sprite_table.get(idx).copied();
            let spr = match (meta, decode_explicit(chunk_id)?) {
                (Some(m), Some(data)) if m.width_bytes > 0 && m.height > 0 => {
                    let bitmap =
                        decode_planar(&data, m.width_bytes as usize, m.height as usize, true);
                    Some(SpriteAsset {
                        chunk_id,
                        meta: m,
                        bitmap,
                    })
                }
                _ => None,
            };
            sprites.push(spr);
        }

        // TILE16 (1296 unmasked 16x16 = 128 bytes each)
        let mut tile16 = Vec::with_capacity(NUM_TILE16);
        for idx in 0..NUM_TILE16 {
            let mut pixels = [0u8; 256];
            if let Some(data) = decode_implicit(START_TILE16 + idx, 128)? {
                let bmp = decode_planar(&data, 2, 16, false);
                pixels.copy_from_slice(&bmp.pixels[..256]);
            }
            tile16.push(pixels);
        }

        // TILE16M (2916 masked 16x16 = 160 bytes each)
        let mut tile16m = Vec::with_capacity(NUM_TILE16M);
        for idx in 0..NUM_TILE16M {
            let mut pixels = [TRANSPARENT; 256];
            if let Some(data) = decode_implicit(START_TILE16M + idx, 160)? {
                let bmp = decode_planar(&data, 2, 16, true);
                pixels.copy_from_slice(&bmp.pixels[..256]);
            }
            tile16m.push(pixels);
        }

        Ok(Self {
            pic_table,
            picm_table,
            sprite_table,
            fonts,
            pics,
            picms,
            sprites,
            tile16,
            tile16m,
        })
    }

    pub fn pic_by_chunk(&self, chunk_id: usize) -> Option<&IndexedBitmap> {
        let idx = chunk_id.checked_sub(START_PICS)?;
        self.pics.get(idx)?.as_ref()
    }

    pub fn sprite_by_chunk(&self, chunk_id: usize) -> Option<&SpriteAsset> {
        let idx = chunk_id.checked_sub(START_SPRITES)?;
        self.sprites.get(idx)?.as_ref()
    }
}

fn compressed_slice(offsets: &[u32], raw_len: usize, chunk_id: usize) -> Option<(usize, usize)> {
    let start = *offsets.get(chunk_id)? as usize;
    if start == 0x00ff_ffff || start >= raw_len {
        return None;
    }
    let mut next_idx = chunk_id + 1;
    while next_idx < offsets.len() && offsets[next_idx] == 0x00ff_ffff {
        next_idx += 1;
    }
    let end = if next_idx < offsets.len() {
        (offsets[next_idx] as usize).min(raw_len)
    } else {
        raw_len
    };
    Some((start, end.saturating_sub(start)))
}

fn decode_planar(data: &[u8], width_bytes: usize, height: usize, masked: bool) -> IndexedBitmap {
    let width = width_bytes * 8;
    let plane_size = width_bytes * height;
    let mut pixels = vec![TRANSPARENT; width * height];

    let needed = plane_size * if masked { 5 } else { 4 };
    if data.len() < needed {
        return IndexedBitmap {
            width: width as u16,
            height: height as u16,
            pixels,
        };
    }

    let b_off = if masked { plane_size } else { 0 };
    let g_off = b_off + plane_size;
    let r_off = g_off + plane_size;
    let i_off = r_off + plane_size;

    for y in 0..height {
        let row_off = y * width_bytes;
        for xb in 0..width_bytes {
            let idx = row_off + xb;
            let m_byte = if masked { data[idx] } else { 0 };
            let b_byte = data[b_off + idx];
            let g_byte = data[g_off + idx];
            let r_byte = data[r_off + idx];
            let i_byte = data[i_off + idx];

            for bit in 0..8 {
                let mask_bit = 0x80u8 >> bit;
                let x = xb * 8 + bit;
                let p = y * width + x;
                if masked && (m_byte & mask_bit) != 0 {
                    pixels[p] = TRANSPARENT;
                } else {
                    let c = u8::from((b_byte & mask_bit) != 0)
                        | (u8::from((g_byte & mask_bit) != 0) << 1)
                        | (u8::from((r_byte & mask_bit) != 0) << 2)
                        | (u8::from((i_byte & mask_bit) != 0) << 3);
                    pixels[p] = c;
                }
            }
        }
    }

    IndexedBitmap {
        width: width as u16,
        height: height as u16,
        pixels,
    }
}
