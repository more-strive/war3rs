//! MDLX 分节的定点字节读取原语。

use super::MdlxError;

pub(super) fn u32_at(b: &[u8], off: usize) -> u32 {
    u32::from_le_bytes([b[off], b[off + 1], b[off + 2], b[off + 3]])
}

pub(super) fn f32_at(b: &[u8], off: usize) -> f32 {
    f32::from_bits(u32_at(b, off))
}

pub(super) fn read_vec3(b: &[u8], p: &mut usize) -> Result<[f32; 3], MdlxError> {
    if *p + 12 > b.len() {
        return Err(MdlxError::Truncated { offset: *p });
    }
    let v = [f32_at(b, *p), f32_at(b, *p + 4), f32_at(b, *p + 8)];
    *p += 12;
    Ok(v)
}

pub(super) fn fixed_str_at(b: &[u8], off: usize, n: usize) -> String {
    b.get(off..off + n)
        .map(|s| {
            s.split(|&c| c == 0)
                .next()
                .unwrap_or(&[])
                .iter()
                .map(|&c| c as char)
                .collect()
        })
        .unwrap_or_default()
}
