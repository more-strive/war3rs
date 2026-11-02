//! war3map.w3r —— 地图区域（region）
//!
//! 规格：wc3-file-formats「w3r」。经典 TFT = 版本 5（RoC 旧布局不支持；
//! 6.83d 归档无此文件——保护图改名，无真图语料，仅合成测试）。
//! 区域被触发器（区域进入/离开事件、天气、环境音）大量使用。

use crate::{FormatError, Reader, Result};

#[derive(Debug, Clone)]
pub struct Region {
    /// 西边界（世界坐标）
    pub left: f32,
    /// 南边界
    pub bottom: f32,
    /// 东边界
    pub right: f32,
    /// 北边界
    pub top: f32,
    pub name: String,
    /// 区域编号（触发器引用）
    pub area: i32,
    /// 天气效果 rawcode（如 "RAhr"），全 0 = 无
    pub weather: [u8; 4],
    /// 背景音效路径
    pub sound: String,
    /// BGRA（编辑器里的区域颜色）
    pub bgra: [u8; 4],
}

#[derive(Debug, Clone)]
pub struct RegionFile {
    pub format_version: u32,
    pub regions: Vec<Region>,
}

impl RegionFile {
    pub fn parse(data: &[u8]) -> Result<Self> {
        let mut r = Reader::new(data);
        let format_version = r.u32()?;
        if format_version != 5 {
            return Err(FormatError::UnsupportedVersion(
                format_version,
                "w3r 仅支持经典 TFT（版本 5）",
            ));
        }
        let n = r.count("区域", 4096)?;
        let mut regions = Vec::with_capacity(n);
        for _ in 0..n {
            regions.push(Region {
                left: r.f32()?,
                bottom: r.f32()?,
                right: r.f32()?,
                top: r.f32()?,
                name: r.cstring()?,
                area: r.i32()?,
                weather: r.fourcc()?,
                sound: r.cstring()?,
                bgra: [r.u8()?, r.u8()?, r.u8()?, r.u8()?],
            });
        }
        Ok(Self {
            format_version,
            regions,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn roundtrip() {
        let mut b = Vec::new();
        b.extend_from_slice(&5u32.to_le_bytes());
        b.extend_from_slice(&2u32.to_le_bytes());
        for i in 0..2i32 {
            b.extend_from_slice(&(-100.0 - i as f32).to_le_bytes());
            b.extend_from_slice(&(-200.0f32).to_le_bytes());
            b.extend_from_slice(&(300.0 + i as f32).to_le_bytes());
            b.extend_from_slice(&400.0f32.to_le_bytes());
            b.extend_from_slice(format!("region{i}\0").as_bytes());
            b.extend_from_slice(&(i + 1).to_le_bytes());
            b.extend_from_slice(b"RAhr"); // 雨
            b.extend_from_slice(b"Sound\\Ambient\\Rain1.wav\0");
            b.extend_from_slice(&[255, 0, 0, 255]); // BGRA
        }
        let f = RegionFile::parse(&b).unwrap();
        assert_eq!(f.regions.len(), 2);
        let r0 = &f.regions[0];
        assert_eq!(r0.name, "region0");
        assert_eq!(r0.area, 1);
        assert_eq!(&r0.weather, b"RAhr");
        assert_eq!(r0.sound, "Sound\\Ambient\\Rain1.wav");
        assert_eq!(r0.left, -100.0);
        assert_eq!(f.regions[1].area, 2);
    }

    #[test]
    fn rejects_bad_version() {
        let mut b = Vec::new();
        b.extend_from_slice(&4u32.to_le_bytes());
        b.extend_from_slice(&0u32.to_le_bytes());
        assert!(RegionFile::parse(&b).is_err());
    }
}
