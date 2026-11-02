//! war3map.imp —— 导入文件清单
//!
//! 规格：wc3-file-formats「imp」。版本 0=RoC（条目无标志字节）、1=TFT。
//! 路径解释：v0 或 v1 且无 ABSOLUTE_PATH 标志时，取文件名前缀
//! `war3mapImported\`；v1 且有该标志时用完整路径。
//! 6.83d 归档无此文件（保护图改名，仅合成测试）。

use crate::{FormatError, Reader, Result};

/// 条目标志位
pub mod imp_flag {
    /// 1 = 路径为完整路径（非标准位置）；0 = 相对 war3mapImported\
    pub const ABSOLUTE_PATH: u8 = 0x01;
}

#[derive(Debug, Clone)]
pub struct ImportEntry {
    /// 版本 0 恒 0
    pub flags: u8,
    /// 原始路径字符串
    pub path: String,
}

impl ImportEntry {
    /// 归档内实际使用的路径
    pub fn resolved_path(&self, format_version: u32) -> String {
        let absolute = format_version >= 1 && self.flags & imp_flag::ABSOLUTE_PATH != 0;
        if absolute {
            self.path.clone()
        } else {
            let name = self.path.rsplit(['\\', '/']).next().unwrap_or(&self.path);
            format!("war3mapImported\\{name}")
        }
    }
}

#[derive(Debug, Clone)]
pub struct ImportList {
    pub format_version: u32,
    pub entries: Vec<ImportEntry>,
}

impl ImportList {
    pub fn parse(data: &[u8]) -> Result<Self> {
        let mut r = Reader::new(data);
        let format_version = r.u32()?;
        if !(0..=1).contains(&format_version) {
            return Err(FormatError::UnsupportedVersion(
                format_version,
                "imp 版本应为 0（RoC）/1（TFT）",
            ));
        }
        let n = r.count("导入文件", 65536)?;
        let mut entries = Vec::with_capacity(n);
        for _ in 0..n {
            let flags = if format_version >= 1 { r.u8()? } else { 0 };
            entries.push(ImportEntry {
                flags,
                path: r.cstring()?,
            });
        }
        Ok(Self {
            format_version,
            entries,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn roundtrip_and_path_resolution() {
        // TFT：完整路径与相对路径混排
        let mut b = Vec::new();
        b.extend_from_slice(&1u32.to_le_bytes());
        b.extend_from_slice(&3u32.to_le_bytes());
        b.push(imp_flag::ABSOLUTE_PATH);
        b.extend_from_slice(b"war3mapImported\\loading.blp\0");
        b.push(imp_flag::ABSOLUTE_PATH);
        b.extend_from_slice(b"units\\CommandButtons\\BTNhero.blp\0");
        b.push(0); // 相对：只取文件名
        b.extend_from_slice(b"war3mapImported\\icon.tga\0");

        let l = ImportList::parse(&b).unwrap();
        assert_eq!(l.entries.len(), 3);
        assert_eq!(
            l.entries[0].resolved_path(1),
            "war3mapImported\\loading.blp"
        );
        assert_eq!(
            l.entries[1].resolved_path(1),
            "units\\CommandButtons\\BTNhero.blp"
        );
        // 无 ABSOLUTE_PATH：取文件名重新拼前缀
        assert_eq!(l.entries[2].resolved_path(1), "war3mapImported\\icon.tga");
        // RoC：恒取文件名
        assert_eq!(
            l.entries[1].resolved_path(0),
            "war3mapImported\\BTNhero.blp"
        );
    }

    #[test]
    fn rejects_bad_version() {
        let mut b = Vec::new();
        b.extend_from_slice(&2u32.to_le_bytes());
        b.extend_from_slice(&0i32.to_le_bytes());
        assert!(ImportList::parse(&b).is_err());
    }
}
