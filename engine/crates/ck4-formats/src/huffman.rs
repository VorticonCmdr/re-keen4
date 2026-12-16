use crate::error::{read_u16_le, FormatError};

#[derive(Debug, Clone, Copy)]
pub struct HuffNode {
    pub bit0: u16,
    pub bit1: u16,
}

pub fn parse_huff_dict(bin: &[u8], offset: usize) -> Result<[HuffNode; 255], FormatError> {
    let mut nodes = [HuffNode { bit0: 0, bit1: 0 }; 255];
    for (i, slot) in nodes.iter_mut().enumerate() {
        *slot = HuffNode {
            bit0: read_u16_le(bin, offset + i * 4)?,
            bit1: read_u16_le(bin, offset + i * 4 + 2)?,
        };
    }
    Ok(nodes)
}

pub const MAX_HUFF_OUTPUT: usize = 4 * 1024 * 1024;

pub fn huff_expand(
    src: &[u8],
    src_offset: usize,
    out_len: usize,
    nodes: &[HuffNode; 255],
) -> Result<Vec<u8>, FormatError> {
    if out_len > MAX_HUFF_OUTPUT {
        return Err(FormatError(format!(
            "Huffman output length {out_len} exceeds limit {MAX_HUFF_OUTPUT}"
        )));
    }
    if out_len == 0 {
        return Ok(Vec::new());
    }
    let mut out = vec![0u8; out_len];
    let mut node: usize = 254;
    let mut bit: u8 = 0;
    let mut byte_idx = src_offset;
    let mut out_idx = 0;
    let mut depth = 0usize;
    let mut cur_byte = *src
        .get(byte_idx)
        .ok_or_else(|| FormatError(format!("Truncated Huffman stream at offset 0x{byte_idx:x}")))?;

    while out_idx < out_len {
        if bit == 8 {
            bit = 0;
            byte_idx += 1;
            cur_byte = *src.get(byte_idx).ok_or_else(|| {
                FormatError(format!("Truncated Huffman stream at offset 0x{byte_idx:x}"))
            })?;
        }
        let b = (cur_byte >> bit) & 1;
        bit += 1;
        let next = if b == 0 {
            nodes[node].bit0
        } else {
            nodes[node].bit1
        };
        if next < 256 {
            out[out_idx] = next as u8;
            out_idx += 1;
            node = 254;
            depth = 0;
        } else {
            depth += 1;
            if depth > 255 {
                return Err(FormatError("Cyclic Huffman dictionary".into()));
            }
            let next_node = (next as isize) - 256;
            if !(0..255).contains(&next_node) {
                return Err(FormatError(format!("Invalid Huffman node index {next_node}")));
            }
            node = next_node as usize;
        }
    }

    Ok(out)
}
