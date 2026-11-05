//! MPQ 压缩数据解码（按首字节掩码分派）
//!
//! ADR-0001：zlib + PKWARE DCL（explode，84 张 RoC 图 wts 实测命中后补）；
//! 其余算法明确报错。

use crate::error::{MpqError, Result};
use flate2::read::{DeflateDecoder, ZlibDecoder};
use std::io::Read;

/// 掩码值（wowdev.wiki 规范）
pub mod mask {
    pub const HUFFMAN: u8 = 0x01;
    pub const ZLIB: u8 = 0x02;
    pub const PKWARE_DCL: u8 = 0x08;
    pub const BZIP2: u8 = 0x10;
    pub const LZMA: u8 = 0x12;
    pub const SPARSE: u8 = 0x20;
    pub const ADPCM_MONO: u8 = 0x40;
    pub const ADPCM_STEREO: u8 = 0x80;
}

fn algo_name(mask: u8) -> &'static str {
    match mask {
        mask::HUFFMAN => "Huffman",
        mask::PKWARE_DCL => "PKWARE DCL",
        mask::BZIP2 => "BZip2",
        mask::LZMA => "LZMA",
        mask::SPARSE => "Sparse",
        mask::ADPCM_MONO | mask::ADPCM_STEREO => "ADPCM",
        _ => "未知",
    }
}

/// 解压一个压缩单元（含首字节掩码）。`expected` 是期望输出字节数——
/// DCL 扇区流可能无显式 EOF 标记，靠尺寸封口（见 [`crate::explode`]）。
pub fn decompress_masked(payload: &[u8], expected: usize) -> Result<Vec<u8>> {
    let Some((&mask, rest)) = payload.split_first() else {
        return Err(MpqError::Corrupt("压缩数据为空".into()));
    };
    match mask {
        mask::ZLIB => zlib(rest),
        mask::PKWARE_DCL => crate::explode::explode(rest, expected),
        other => Err(MpqError::UnsupportedCompression(other, algo_name(other))),
    }
}

/// zlib 流解压；raw deflate 兜底（两种封装在野都存在）
fn zlib(data: &[u8]) -> Result<Vec<u8>> {
    let mut out = Vec::new();
    match ZlibDecoder::new(data).read_to_end(&mut out) {
        Ok(_) => Ok(out),
        Err(_) => {
            let mut alt = Vec::new();
            DeflateDecoder::new(data).read_to_end(&mut alt)?;
            Ok(alt)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use flate2::write::ZlibEncoder;
    use flate2::Compression;
    use std::io::Write;

    #[test]
    fn zlib_roundtrip() {
        let data = b"war3map.j hello world ".repeat(100);
        let mut enc = ZlibEncoder::new(Vec::new(), Compression::default());
        enc.write_all(&data).unwrap();
        let z = enc.finish().unwrap();
        let mut payload = vec![mask::ZLIB];
        payload.extend_from_slice(&z);
        assert_eq!(decompress_masked(&payload, data.len()).unwrap(), data);
    }

    #[test]
    fn unsupported_mask_errors() {
        let err = decompress_masked(&[mask::BZIP2, 0, 0], 16).unwrap_err();
        assert!(matches!(
            err,
            MpqError::UnsupportedCompression(0x10, "BZip2")
        ));
    }

    #[test]
    fn dcl_mask_routes_to_explode() {
        // 过短的 DCL 流：走 explode 报「流过短」，证明 0x08 臂已接（旧口径是
        // UnsupportedCompression——84 张 RoC 图 wts 曾在此止步）
        let err = decompress_masked(&[mask::PKWARE_DCL, 0, 0, 0, 0], 16).unwrap_err();
        assert!(err.to_string().contains("DCL 流过短"));
    }
}
