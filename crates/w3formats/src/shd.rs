//! war3map.shd —— 静态阴影图
//!
//! 规格：wc3-file-formats「shd」，无文件头，字节数恒为 16·w·h
//! （w/h 为地块数）——即每地块 4×4 阴影格、每格 1 字节，**与寻路图 wpm
//! 同分辨率同布局**（规格书里 16×16 大格的说法是渲染模型，不是文件尺寸；
//! 6.83d 实测 262,144 B = 512×512 格佐证）。每字节 0=无阴影、>0=有阴影。
//! 行从南往北、列从西往东，与 w3e/wpm 同约定。地块尺寸须由 w3e 提供。

use crate::{FormatError, Result};

/// 每地块边长的阴影格数
pub const SHADOWS_PER_TILE: usize = 4;

#[derive(Debug, Clone)]
pub struct ShadowMap {
    /// 阴影格宽度（= 地块数 × 16）
    pub width: usize,
    /// 阴影格高度（= 地块数 × 16）
    pub height: usize,
    /// 行优先（从南往北），每格一字节
    cells: Vec<u8>,
}

impl ShadowMap {
    /// `width`/`height` 为地块数（来自 w3e）
    pub fn parse(data: &[u8], width: usize, height: usize) -> Result<Self> {
        let (w, h) = (width * SHADOWS_PER_TILE, height * SHADOWS_PER_TILE);
        let need = w * h;
        if data.len() != need {
            return Err(FormatError::Invalid(format!(
                "shd 大小不符：{w}×{h} 应为 {need} B，实际 {} B",
                data.len()
            )));
        }
        Ok(Self {
            width: w,
            height: h,
            cells: data.to_vec(),
        })
    }

    /// 阴影格值（0=无影）。越界返回 0
    pub fn cell(&self, col: usize, row: usize) -> u8 {
        if col >= self.width || row >= self.height {
            return 0;
        }
        self.cells[row * self.width + col]
    }

    pub fn has_shadow(&self, col: usize, row: usize) -> bool {
        self.cell(col, row) > 0
    }

    /// 有阴影格占比（0.0~1.0）
    pub fn shadowed_ratio(&self) -> f64 {
        if self.cells.is_empty() {
            return 0.0;
        }
        let n = self.cells.iter().filter(|c| **c > 0).count();
        n as f64 / self.cells.len() as f64
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_small() {
        // 1×1 地块 → 4×4 格（16 B）
        let data = vec![0u8; 4 * 4];
        let s = ShadowMap::parse(&data, 1, 1).unwrap();
        assert_eq!((s.width, s.height), (4, 4));
        assert!(!s.has_shadow(3, 3));
        assert_eq!(s.shadowed_ratio(), 0.0);
        // 越界安全
        assert!(!s.has_shadow(999, 999));
    }

    #[test]
    fn rejects_wrong_size() {
        let err = ShadowMap::parse(&[0u8; 10], 1, 1).unwrap_err();
        assert!(err.to_string().contains("shd 大小不符"));
        // 2×3 地块 → 8×12 = 96 B
        assert!(ShadowMap::parse(&[1u8; 8 * 12], 2, 3).is_ok());
        let s = ShadowMap::parse(&[7u8; 8 * 12], 2, 3).unwrap();
        assert_eq!(s.shadowed_ratio(), 1.0);
        assert!(s.has_shadow(7, 11));
    }
}
