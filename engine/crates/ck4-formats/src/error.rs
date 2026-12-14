use std::fmt;

#[derive(Debug, Clone)]
pub struct FormatError(pub String);

impl fmt::Display for FormatError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for FormatError {}

impl From<&str> for FormatError {
    fn from(s: &str) -> Self {
        Self(s.to_string())
    }
}

impl From<String> for FormatError {
    fn from(s: String) -> Self {
        Self(s)
    }
}

pub fn read_u16_le(buf: &[u8], off: usize) -> Result<u16, FormatError> {
    let slice = buf
        .get(off..off + 2)
        .ok_or_else(|| FormatError(format!("Out-of-bounds u16 read at 0x{off:x}")))?;
    Ok(u16::from_le_bytes([slice[0], slice[1]]))
}

pub fn read_i16_le(buf: &[u8], off: usize) -> Result<i16, FormatError> {
    let slice = buf
        .get(off..off + 2)
        .ok_or_else(|| FormatError(format!("Out-of-bounds i16 read at 0x{off:x}")))?;
    Ok(i16::from_le_bytes([slice[0], slice[1]]))
}

pub fn read_u32_le(buf: &[u8], off: usize) -> Result<u32, FormatError> {
    let slice = buf
        .get(off..off + 4)
        .ok_or_else(|| FormatError(format!("Out-of-bounds u32 read at 0x{off:x}")))?;
    Ok(u32::from_le_bytes([slice[0], slice[1], slice[2], slice[3]]))
}

pub fn read_u24_le(buf: &[u8], off: usize) -> Result<u32, FormatError> {
    let slice = buf
        .get(off..off + 3)
        .ok_or_else(|| FormatError(format!("Out-of-bounds u24 read at 0x{off:x}")))?;
    Ok((slice[0] as u32) | ((slice[1] as u32) << 8) | ((slice[2] as u32) << 16))
}
