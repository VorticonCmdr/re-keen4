use crate::error::{read_u16_le, FormatError};

/// Decompresses an LZEXE 0.91 packed `KEEN4.EXE`, or returns the raw load image
/// if an already-unpacked `keen4.bin` / `KEEN4U.EXE` was supplied.
pub fn unpack_load_image(data: &[u8]) -> Result<Vec<u8>, FormatError> {
    if data.len() >= 0x20 && data[0] == b'M' && data[1] == b'Z' {
        if &data[0x1c..0x20] == b"LZ91" {
            return unpack_lzexe91(data);
        }
        // Uncompressed MZ executable (e.g. KEEN4U.EXE)
        let hdr_paras = read_u16_le(data, 8)? as usize;
        let base = hdr_paras * 16;
        if base >= data.len() {
            return Err("Invalid MZ header paragraphs".into());
        }
        return Ok(data[base..].to_vec());
    }
    Ok(data.to_vec())
}

pub fn unpack_lzexe91(data: &[u8]) -> Result<Vec<u8>, FormatError> {
    if data.len() < 0x20 || data[0] != b'M' || data[1] != b'Z' {
        return Err("Not a valid MZ executable".into());
    }
    if &data[0x1c..0x20] != b"LZ91" {
        return Err(FormatError(format!(
            "Expected LZ91 signature in KEEN4.EXE, found {:?}",
            &data[0x1c..0x20]
        )));
    }

    let hdr_paras = read_u16_le(data, 8)? as usize;
    let cs = read_u16_le(data, 22)? as usize;
    let base = hdr_paras * 16;
    let stub = base + cs * 16;

    let comp_size_paras = read_u16_le(data, stub + 8)? as usize;
    let mut pos = stub
        .checked_sub(comp_size_paras * 16)
        .ok_or_else(|| FormatError("Invalid LZEXE compressed image offset".into()))?;

    let read_byte = |pos: &mut usize| -> Result<u8, FormatError> {
        let b = *data
            .get(*pos)
            .ok_or_else(|| FormatError("Unexpected EOF in LZEXE stream".into()))?;
        *pos += 1;
        Ok(b)
    };
    let read_word = |pos: &mut usize| -> Result<u16, FormatError> {
        let lo = read_byte(pos)? as u16;
        let hi = read_byte(pos)? as u16;
        Ok(lo | (hi << 8))
    };

    let mut buf = read_word(&mut pos)?;
    let mut cnt: u8 = 16;

    let mut read_bit = |pos: &mut usize| -> Result<u16, FormatError> {
        let b = buf & 1;
        buf >>= 1;
        cnt -= 1;
        if cnt == 0 {
            buf = read_word(pos)?;
            cnt = 16;
        }
        Ok(b)
    };

    let mut out = Vec::with_capacity(260_000);
    loop {
        if read_bit(&mut pos)? != 0 {
            out.push(read_byte(&mut pos)?);
            continue;
        }
        let ln: usize;
        let span: isize;
        if read_bit(&mut pos)? == 0 {
            let b0 = read_bit(&mut pos)? as usize;
            let b1 = read_bit(&mut pos)? as usize;
            ln = b0 * 2 + b1 + 2;
            span = (read_byte(&mut pos)? as isize) - 0x100;
        } else {
            let lo = read_byte(&mut pos)? as isize;
            let hi = read_byte(&mut pos)? as isize;
            span = (lo | ((hi & 0xf8) << 5) | 0xe000) - 0x10000;
            let raw_ln = (hi & 7) as usize;
            if raw_ln == 0 {
                let ext = read_byte(&mut pos)? as usize;
                if ext == 0 {
                    break;
                }
                if ext == 1 {
                    continue;
                }
                ln = ext + 1;
            } else {
                ln = raw_ln + 2;
            }
        }
        let p = (out.len() as isize) + span;
        if p < 0 || (p as usize) >= out.len() {
            return Err(FormatError(format!(
                "Invalid LZEXE back reference at offset {}",
                out.len()
            )));
        }
        let start = p as usize;
        for i in 0..ln {
            let b = out[start + i];
            out.push(b);
        }
    }

    Ok(out)
}
