//! war3map.mmp —— 小地图预览图标
//!
//! 规格：wc3-file-formats「mmp」。版本 0；每图标 16 B。
//! **坐标原点在左上角**（x 向东、y 向南，0~255 覆盖全图），
//! 与 w3e/wpm/shd 的「南起」约定不同！DotA 6.83d 实测 25 个图标：
//! 14 商店 + 11 出生点（10 玩家色 + 1 观察位）。

use crate::{FormatError, Reader, Result};

/// 图标类型
pub mod icon_type {
    /// 金矿
    pub const GOLD_MINE: u32 = 0;
    /// 中立建筑（商店等）
    pub const NEUTRAL_BUILDING: u32 = 1;
    /// 出生点
    pub const START_POSITION: u32 = 2;
    /// 小型中立营地
    pub const CAMP: u32 = 3;
    /// 小型中立营地（另一种）
    pub const CAMP2: u32 = 4;
}

#[derive(Debug, Clone)]
pub struct MinimapIcon {
    /// 见 [icon_type]
    pub ty: u32,
    /// 0~255，左起
    pub x: i32,
    /// 0~255，**上起**（向南增长）
    pub y: i32,
    /// BGRA
    pub bgra: [u8; 4],
}

#[derive(Debug, Clone)]
pub struct MinimapPreview {
    pub format_version: u32,
    pub icons: Vec<MinimapIcon>,
}

impl MinimapPreview {
    pub fn parse(data: &[u8]) -> Result<Self> {
        let mut r = Reader::new(data);
        let format_version = r.u32()?;
        if format_version != 0 {
            return Err(FormatError::UnsupportedVersion(
                format_version,
                "mmp 版本应为 0",
            ));
        }
        let n = r.count("小地图图标", 1024)?;
        let mut icons = Vec::with_capacity(n);
        for _ in 0..n {
            icons.push(MinimapIcon {
                ty: r.u32()?,
                x: r.i32()?,
                y: r.i32()?,
                bgra: [r.u8()?, r.u8()?, r.u8()?, r.u8()?],
            });
        }
        Ok(Self {
            format_version,
            icons,
        })
    }

    pub fn count_of(&self, ty: u32) -> usize {
        self.icons.iter().filter(|i| i.ty == ty).count()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn roundtrip() {
        let mut b = Vec::new();
        b.extend_from_slice(&0u32.to_le_bytes());
        b.extend_from_slice(&2u32.to_le_bytes());
        // 金矿
        b.extend_from_slice(&icon_type::GOLD_MINE.to_le_bytes());
        b.extend_from_slice(&10i32.to_le_bytes());
        b.extend_from_slice(&20i32.to_le_bytes());
        b.extend_from_slice(&[255, 255, 0, 255]); // BGRA
                                                  // 出生点
        b.extend_from_slice(&icon_type::START_POSITION.to_le_bytes());
        b.extend_from_slice(&200i32.to_le_bytes());
        b.extend_from_slice(&30i32.to_le_bytes());
        b.extend_from_slice(&[0, 0, 255, 255]);

        let m = MinimapPreview::parse(&b).unwrap();
        assert_eq!(m.icons.len(), 2);
        assert_eq!(m.count_of(icon_type::START_POSITION), 1);
        assert_eq!((m.icons[0].x, m.icons[0].y), (10, 20));
        assert_eq!(m.icons[1].bgra, [0, 0, 255, 255]);
    }

    #[test]
    fn rejects_garbage() {
        assert!(MinimapPreview::parse(&[]).is_err());
        // 版本 1 不支持
        let mut b = Vec::new();
        b.extend_from_slice(&1u32.to_le_bytes());
        b.extend_from_slice(&0u32.to_le_bytes());
        assert!(MinimapPreview::parse(&b).is_err());
    }
}
