use crate::error::{read_i16_le, read_u16_le, read_u24_le, read_u32_le, FormatError};
use crate::exe_layout::detect_exe_edition;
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
pub const START_EXTERNS: usize = 4735;
pub const NUM_TILE8: usize = 108;
pub const NUM_TILE8M: usize = 36;
pub const CHUNK_TERMINATOR_KEEN: usize = 4736;
pub const CHUNK_TERMINATOR_COMMANDER: usize = 4737;
pub const CHUNK_END_TEXT: usize = 4743;
pub const START_DEMOS: usize = 4746;
pub const NUM_DEMOS: usize = 5;
pub const TOTAL_CHUNKS: usize = 4751;

/// Transparent index sentinel in decoded indexed pixel buffers.
pub const TRANSPARENT: u8 = 255;
/// Flag set on masked pixels (`mask == 1`) that also have non-zero EGA colour bits (`c != 0`),
/// reproducing `(dest & 0x0f) | c` in `ID_VW_AE.ASM:VW_MaskBlock`.
pub const MASK_OR_FLAG: u8 = 0x10;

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
    pub widths: [i8; 256],
    pub raw_data: Vec<u8>,
}

impl FontAsset {
    pub fn measure_str(&self, s: &str) -> (u16, u16) {
        let mut max_w = 0u16;
        let mut line_w = 0u16;
        let mut lines = 1u16;
        for ch in s.chars() {
            let code = if (ch as u32) <= 0xff {
                ch as u8
            } else {
                b'?'
            };
            if code == b'\n' {
                max_w = max_w.max(line_w);
                line_w = 0;
                lines = lines.saturating_add(1);
            } else {
                line_w = line_w.saturating_add_signed(self.widths[code as usize] as i16);
            }
        }
        max_w = max_w.max(line_w);
        (max_w, lines.saturating_mul(self.height))
    }

    pub fn measure_bytes(&self, bytes: &[u8]) -> (u16, u16) {
        let mut max_w = 0u16;
        let mut line_w = 0u16;
        let mut lines = 1u16;
        for &ch in bytes {
            if ch == b'\n' {
                max_w = max_w.max(line_w);
                line_w = 0;
                lines = lines.saturating_add(1);
            } else {
                line_w = line_w.saturating_add_signed(self.widths[ch as usize] as i16);
            }
        }
        max_w = max_w.max(line_w);
        (max_w, lines.saturating_mul(self.height))
    }
}

#[derive(Debug, Clone)]
pub struct DemoChunk {
    pub map_index: u16,
    pub data: Vec<u8>,
}

#[derive(Debug, Clone)]
pub struct TerminatorOutline {
    pub height: u16,
    pub width: u16,
    pub row_spans: Vec<Vec<u16>>,
}

pub struct EgaGraph {
    pub pic_table: Vec<PicMeta>,
    pub picm_table: Vec<PicMeta>,
    pub sprite_table: Vec<SpriteMeta>,
    pub fonts: Vec<FontAsset>,
    pub pics: Vec<Option<IndexedBitmap>>,
    pub picms: Vec<Option<IndexedBitmap>>,
    pub sprites: Vec<Option<SpriteAsset>>,
    /// 108 unmasked 8x8 tiles (`[u8; 64]` each).
    pub tile8: Vec<[u8; 64]>,
    /// 36 masked 8x8 tiles (`[u8; 64]` each, `TRANSPARENT` for masked pixels).
    pub tile8m: Vec<[u8; 64]>,
    /// 1296 unmasked 16x16 background tiles (`[u8; 256]` each, `TRANSPARENT` never set).
    pub tile16: Vec<[u8; 256]>,
    /// 2916 masked 16x16 foreground tiles (`[u8; 256]` each, `TRANSPARENT` for masked pixels).
    pub tile16m: Vec<[u8; 256]>,
    /// Terminator intro RLE outlines (`4736` = KEEN, `4737` = COMMANDER).
    pub terminator_keen: Option<TerminatorOutline>,
    pub terminator_commander: Option<TerminatorOutline>,
    /// Help viewer text chunks (`[4739, 4741, 4740, 4742]`) & end text (`4743`).
    pub help_texts: [Vec<u8>; 4],
    pub end_text: Vec<u8>,
    /// Retail demo recordings (`chunks 4746..4750`: map 1, 9, 11, 15, 19).
    pub demos: Vec<DemoChunk>,
}

impl EgaGraph {
    pub fn parse(bin: &[u8], raw_ega: &[u8]) -> Result<Self, FormatError> {
        let layout = detect_exe_edition(bin)?;
        let gr_dict = parse_huff_dict(bin, layout.dgroup_base + layout.egadict_dgroup)?;

        let raw_count = layout.ega_raw_chunks + 1;
        let mut raw_offsets = Vec::with_capacity(raw_count);
        for i in 0..raw_count {
            raw_offsets.push(read_u24_le(bin, layout.egahead_offset + i * 3)?);
        }
        let offsets = if let Some((gap_pic_idx, gap_len)) = layout.pic_gap_at {
            let chunk_gap = START_PICS + gap_pic_idx;
            let mut norm = Vec::with_capacity(raw_count + gap_len);
            norm.extend_from_slice(&raw_offsets[..chunk_gap]);
            norm.extend(std::iter::repeat_n(0x00ff_ffff, gap_len));
            norm.extend_from_slice(&raw_offsets[chunk_gap..]);
            norm
        } else {
            raw_offsets
        };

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

        let decode_fixed_explicit = |chunk_id: usize, out_len: usize| -> Result<Option<Vec<u8>>, FormatError> {
            let Some((start, len)) = compressed_slice(&offsets, raw_ega.len(), chunk_id) else {
                return Ok(None);
            };
            if len < 4 {
                return Ok(None);
            }
            Ok(Some(huff_expand(raw_ega, start + 4, out_len, &gr_dict)?))
        };

        let pic_raw = decode_fixed_explicit(STRUCT_PIC, layout.ega_raw_pics * 4)?
            .ok_or_else(|| FormatError("Missing STRUCT_PIC chunk 0".into()))?;
        let mut pic_table = Vec::with_capacity(NUM_PICS);
        for i in 0..layout.ega_raw_pics {
            if let Some((gap_pic_idx, gap_len)) = layout.pic_gap_at {
                if i == gap_pic_idx {
                    pic_table.extend(std::iter::repeat_n(
                        PicMeta {
                            width_bytes: 0,
                            width: 0,
                            height: 0,
                        },
                        gap_len,
                    ));
                }
            }
            let wb = read_u16_le(&pic_raw, i * 4)?;
            let h = read_u16_le(&pic_raw, i * 4 + 2)?;
            pic_table.push(PicMeta {
                width_bytes: wb,
                width: wb.saturating_mul(8),
                height: h,
            });
        }

        let picm_raw = decode_fixed_explicit(STRUCT_PICM, NUM_PICM * 4)?
            .ok_or_else(|| FormatError("Missing STRUCT_PICM chunk 1".into()))?;
        let mut picm_table = Vec::with_capacity(NUM_PICM);
        for i in 0..NUM_PICM {
            let wb = read_u16_le(&picm_raw, i * 4)?;
            let h = read_u16_le(&picm_raw, i * 4 + 2)?;
            picm_table.push(PicMeta {
                width_bytes: wb,
                width: wb.saturating_mul(8),
                height: h,
            });
        }

        let spr_raw = decode_fixed_explicit(STRUCT_SPRITE, NUM_SPRITES * 18)?
            .ok_or_else(|| FormatError("Missing STRUCT_SPRITE chunk 2".into()))?;
        let mut sprite_table = Vec::with_capacity(NUM_SPRITES);
        for i in 0..NUM_SPRITES {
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
                let mut widths = [0i8; 256];
                if raw_data.len() >= 770 {
                    for (slot, &b) in widths.iter_mut().zip(&raw_data[514..770]) {
                        *slot = b as i8;
                    }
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
                    Some(decode_planar(&data, m.width_bytes as usize, m.height as usize, false)?)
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
                    Some(decode_planar(&data, m.width_bytes as usize, m.height as usize, true)?)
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
                        decode_planar(&data, m.width_bytes as usize, m.height as usize, true)?;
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

        // TILE8 (108 unmasked 8x8 tiles, implicit 108 * 32 = 3456 bytes)
        let mut tile8 = Vec::with_capacity(NUM_TILE8);
        if let Some(t8_raw) = decode_implicit(CHUNK_TILE8, NUM_TILE8 * 32)? {
            for idx in 0..NUM_TILE8 {
                let mut pixels = [0u8; 64];
                let bmp = decode_planar(&t8_raw[idx * 32..(idx + 1) * 32], 1, 8, false)?;
                pixels.copy_from_slice(&bmp.pixels[..64]);
                tile8.push(pixels);
            }
        }

        // TILE8M (36 masked 8x8 tiles, implicit 36 * 40 = 1440 bytes)
        let mut tile8m = Vec::with_capacity(NUM_TILE8M);
        if let Some(t8m_raw) = decode_implicit(CHUNK_TILE8M, NUM_TILE8M * 40)? {
            for idx in 0..NUM_TILE8M {
                let mut pixels = [TRANSPARENT; 64];
                let bmp = decode_planar(&t8m_raw[idx * 40..(idx + 1) * 40], 1, 8, true)?;
                pixels.copy_from_slice(&bmp.pixels[..64]);
                tile8m.push(pixels);
            }
        }

        // TILE16 (1296 unmasked 16x16 = 128 bytes each)
        let mut tile16 = Vec::with_capacity(NUM_TILE16);
        for idx in 0..NUM_TILE16 {
            let mut pixels = [0u8; 256];
            if let Some(data) = decode_implicit(START_TILE16 + idx, 128)? {
                let bmp = decode_planar(&data, 2, 16, false)?;
                pixels.copy_from_slice(&bmp.pixels[..256]);
            }
            tile16.push(pixels);
        }

        // TILE16M (2916 masked 16x16 = 160 bytes each)
        let mut tile16m = Vec::with_capacity(NUM_TILE16M);
        for idx in 0..NUM_TILE16M {
            let mut pixels = [TRANSPARENT; 256];
            if let Some(data) = decode_implicit(START_TILE16M + idx, 160)? {
                let bmp = decode_planar(&data, 2, 16, true)?;
                pixels.copy_from_slice(&bmp.pixels[..256]);
            }
            tile16m.push(pixels);
        }

        // Terminator intro outlines (chunks 4736, 4737)
        let terminator_keen = decode_explicit(CHUNK_TERMINATOR_KEEN)?
            .and_then(|d| parse_terminator_outline(&d));
        let terminator_commander = decode_explicit(CHUNK_TERMINATOR_COMMANDER)?
            .and_then(|d| parse_terminator_outline(&d));

        // Help articles [0x1283, 0x1285, 0x1284, 0x1286] = [4739, 4741, 4740, 4742] & EndText 4743
        let decode_text_chunk = |cid: usize| -> Result<Vec<u8>, FormatError> {
            Ok(decode_explicit(cid)?.unwrap_or_default())
        };
        let help_texts = [
            decode_text_chunk(4739)?,
            decode_text_chunk(4741)?,
            decode_text_chunk(4740)?,
            decode_text_chunk(4742)?,
        ];
        let end_text = decode_text_chunk(CHUNK_END_TEXT)?;

        // Demo chunks 4746..4750 (0x128A..0x128E)
        let mut demos = Vec::with_capacity(NUM_DEMOS);
        for d in 0..NUM_DEMOS {
            if let Some(raw) = decode_explicit(START_DEMOS + d)? {
                if raw.len() >= 4 {
                    let map_index = read_u16_le(&raw, 0)?;
                    let demo_size = read_u16_le(&raw, 2)? as usize;
                    let end = (4 + demo_size).min(raw.len());
                    demos.push(DemoChunk {
                        map_index,
                        data: raw[4..end].to_vec(),
                    });
                }
            }
        }

        Ok(Self {
            pic_table,
            picm_table,
            sprite_table,
            fonts,
            pics,
            picms,
            sprites,
            tile8,
            tile8m,
            tile16,
            tile16m,
            terminator_keen,
            terminator_commander,
            help_texts,
            end_text,
            demos,
        })
    }

    pub fn pic_by_chunk(&self, chunk_id: usize) -> Option<&IndexedBitmap> {
        let idx = chunk_id.checked_sub(START_PICS)?;
        self.pics.get(idx)?.as_ref()
    }

    pub fn picm_by_chunk(&self, chunk_id: usize) -> Option<&IndexedBitmap> {
        let idx = chunk_id.checked_sub(START_PICM)?;
        self.picms.get(idx)?.as_ref()
    }

    pub fn sprite_by_chunk(&self, chunk_id: usize) -> Option<&SpriteAsset> {
        let idx = chunk_id.checked_sub(START_SPRITES)?;
        self.sprites.get(idx)?.as_ref()
    }
}

fn parse_terminator_outline(data: &[u8]) -> Option<TerminatorOutline> {
    if data.len() < 4 + 200 * 2 {
        return None;
    }
    let height = read_u16_le(data, 0).ok()?;
    let width = read_u16_le(data, 2).ok()?;
    let rows = (height as usize).min(200);
    let mut row_spans = Vec::with_capacity(rows);
    for r in 0..rows {
        let mut off = read_u16_le(data, 4 + r * 2).ok()? as usize;
        let mut spans = Vec::new();
        while off + 1 < data.len() {
            let v = read_u16_le(data, off).ok()?;
            off += 2;
            if v == 0xffff {
                break;
            }
            spans.push(v);
        }
        row_spans.push(spans);
    }
    Some(TerminatorOutline {
        height,
        width,
        row_spans,
    })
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

const MAX_BITMAP_PIXELS: usize = 4 * 1024 * 1024;

pub(crate) fn decode_planar(
    data: &[u8],
    width_bytes: usize,
    height: usize,
    masked: bool,
) -> Result<IndexedBitmap, FormatError> {
    let width = width_bytes
        .checked_mul(8)
        .ok_or_else(|| FormatError("Bitmap width overflow".into()))?;
    let plane_size = width_bytes
        .checked_mul(height)
        .ok_or_else(|| FormatError("Bitmap plane size overflow".into()))?;
    let pixel_count = width
        .checked_mul(height)
        .ok_or_else(|| FormatError("Bitmap pixel count overflow".into()))?;
    if pixel_count > MAX_BITMAP_PIXELS {
        return Err(FormatError(format!(
            "Bitmap pixel count {pixel_count} exceeds limit {MAX_BITMAP_PIXELS}"
        )));
    }
    let needed = plane_size
        .checked_mul(if masked { 5 } else { 4 })
        .ok_or_else(|| FormatError("Bitmap required bytes overflow".into()))?;

    if data.len() < needed {
        return Err(FormatError(format!(
            "Truncated planar bitmap: need {needed} bytes for {width}x{height} (masked={masked}), got {}",
            data.len()
        )));
    }

    let mut pixels = vec![TRANSPARENT; pixel_count];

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
                let c = u8::from((b_byte & mask_bit) != 0)
                    | (u8::from((g_byte & mask_bit) != 0) << 1)
                    | (u8::from((r_byte & mask_bit) != 0) << 2)
                    | (u8::from((i_byte & mask_bit) != 0) << 3);
                if masked && (m_byte & mask_bit) != 0 {
                    pixels[p] = if c == 0 { TRANSPARENT } else { MASK_OR_FLAG | c };
                } else {
                    pixels[p] = c;
                }
            }
        }
    }

    Ok(IndexedBitmap {
        width: width as u16,
        height: height as u16,
        pixels,
    })
}
