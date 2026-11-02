//! war3map.wpm —— 寻路图（服务器寻路的直接数据源）
//!
//! `MP3W` + 版本 + 宽/高（= 地块数 × 4，即每地块 4×4 个寻路格，每格 32 世界单位）
//! + 逐格标志字节。行从南到北、列从西到东。

use crate::{Reader, Result};

/// 寻路格对应的世界单位数
pub const CELL_SIZE: f32 = 32.0;

/// 寻路格标志
pub mod pf_flag {
    /// 不可通行（地面单位）
    pub const CANT_WALK: u8 = 0x02;
    /// 不可飞行
    pub const CANT_FLY: u8 = 0x04;
    /// 不可建造
    pub const CANT_BUILD: u8 = 0x08;
    /// 荒芜（不死族地面）
    pub const BLIGHT: u8 = 0x20;
    /// 不可游泳（两栖？）
    pub const CANT_SWIM: u8 = 0x40;
    /// 地图边界
    pub const BORDER: u8 = 0x80;
}

#[derive(Debug, Clone)]
pub struct PathingMap {
    pub format_version: u32,
    /// 寻路格宽（= 地块宽 × 4）
    pub width: usize,
    /// 寻路格高（= 地块高 × 4）
    pub height: usize,
    /// 行主序（行 0 = 最南行）逐格标志
    pub cells: Vec<u8>,
}

impl PathingMap {
    pub fn parse(data: &[u8]) -> Result<Self> {
        let mut r = Reader::new(data);
        r.expect_magic(b"MP3W", "MP3W")?;
        let format_version = r.u32()?;
        let width = r.u32()? as usize;
        let height = r.u32()? as usize;
        if width == 0 || height == 0 || width > 4096 || height > 4096 {
            return Err(crate::FormatError::Invalid(format!(
                "寻路图尺寸非法: {width}×{height}"
            )));
        }
        let n = width
            .checked_mul(height)
            .ok_or_else(|| crate::FormatError::Invalid("寻路格数溢出".into()))?;
        let cells = r.take(n)?.to_vec();
        Ok(Self {
            format_version,
            width,
            height,
            cells,
        })
    }

    /// (0,0) = 西南角
    pub fn cell(&self, x: usize, y: usize) -> u8 {
        self.cells[y * self.width + x]
    }

    pub fn walkable(&self, x: usize, y: usize) -> bool {
        self.cell(x, y) & pf_flag::CANT_WALK == 0
    }

    pub fn flyable(&self, x: usize, y: usize) -> bool {
        self.cell(x, y) & pf_flag::CANT_FLY == 0
    }

    pub fn buildable(&self, x: usize, y: usize) -> bool {
        self.cell(x, y) & pf_flag::CANT_BUILD == 0
    }

    /// 可行走格占比（粗筛数据合理性用）
    pub fn walkable_ratio(&self) -> f64 {
        let n = self.cells.len();
        if n == 0 {
            return 0.0;
        }
        let walk = self
            .cells
            .iter()
            .filter(|c| *c & pf_flag::CANT_WALK == 0)
            .count();
        walk as f64 / n as f64
    }

    /// 寻路格中心的世界坐标
    pub fn world_xy(&self, x: usize, y: usize) -> (f32, f32) {
        (
            x as f32 * CELL_SIZE + CELL_SIZE / 2.0,
            y as f32 * CELL_SIZE + CELL_SIZE / 2.0,
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_small() {
        let mut b = Vec::new();
        b.extend_from_slice(b"MP3W");
        b.extend_from_slice(&0u32.to_le_bytes());
        b.extend_from_slice(&4u32.to_le_bytes()); // 宽
        b.extend_from_slice(&2u32.to_le_bytes()); // 高
        b.extend_from_slice(&[
            0x00, 0x02, 0x04, 0x08, // 行 0
            0x20, 0x40, 0x80, 0xA2, // 行 1
        ]);
        let m = PathingMap::parse(&b).unwrap();
        assert_eq!((m.width, m.height), (4, 2));
        assert!(m.walkable(0, 0));
        assert!(!m.walkable(1, 0));
        assert!(!m.flyable(2, 0));
        assert!(!m.buildable(3, 0));
        assert!(m.cell(0, 1) & pf_flag::BLIGHT != 0);
        assert!(!m.walkable(3, 1)); // 0xA2 = 边界+荒芜+禁走
                                    // 8 格中仅 0x02 与 0xA2 不可走（禁飞/禁建/边界不影响行走）→ 6/8
        assert!((m.walkable_ratio() - 6.0 / 8.0).abs() < 1e-9);
        assert_eq!(m.world_xy(0, 0), (16.0, 16.0));
    }

    #[test]
    fn rejects_garbage() {
        assert!(PathingMap::parse(b"MP3X").is_err());
        assert!(PathingMap::parse(b"MP3W\x00\x00\x00").is_err());
    }
}
