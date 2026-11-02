//! war3map.w3e —— 地形/环境数据
//!
//! 规格（格式版本 11，经典 TFT）：`W3E!` + 版本 + 基础地块 + 地块表 + 悬崖表 +
//! 宽+1 × 高+1 个 7 字节 tilepoint。行从南到北、列从西到东。
//!
//! 世界坐标换算：tilepoint(c, r) 的世界位置 ≈ (left + c·128, bottom + r·128)；
//! 地面高度 z = (原始值 − 8192) / 32（0x2000 为零高度，与 wc3lib 一致）。

use crate::{FormatError, Reader, Result};

/// 地块(tile)对应的世界单位数
pub const TILE_SIZE: f32 = 128.0;
/// 零高度基准值
pub const ZERO_HEIGHT: i16 = 0x2000;

/// tilepoint 标志（存于「地面纹理与标志」字节的高 4 位）
pub mod tp_flag {
    pub const RAMP: u8 = 0x10;
    pub const BLIGHT: u8 = 0x20;
    pub const WATER: u8 = 0x40;
    pub const BOUNDARY: u8 = 0x80;
}

/// 单个 tilepoint（原始字节 + 解码访问器）
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TilePoint {
    /// 地面高度原始值（8192 = 0 层）
    pub ground_height: i16,
    /// 水面高度（低 14 位）+ 视野边缘标志（0x4000）
    pub water_raw: u16,
    /// 低 4 位：地块纹理索引；高 4 位：tp_flag 标志
    pub texture_flags: u8,
    /// 低 5 位：地面变体；高 3 位：悬崖变体
    pub variations: u8,
    /// 低 4 位：层高；高 4 位：悬崖纹理索引
    pub layer_cliff: u8,
}

impl TilePoint {
    pub fn ground_texture(&self) -> u8 {
        self.texture_flags & 0x0F
    }
    pub fn flags(&self) -> u8 {
        self.texture_flags & 0xF0
    }
    pub fn is_ramp(&self) -> bool {
        self.flags() & tp_flag::RAMP != 0
    }
    pub fn is_blight(&self) -> bool {
        self.flags() & tp_flag::BLIGHT != 0
    }
    pub fn is_water(&self) -> bool {
        self.flags() & tp_flag::WATER != 0
    }
    pub fn is_boundary(&self) -> bool {
        self.flags() & tp_flag::BOUNDARY != 0
    }
    pub fn ground_variation(&self) -> u8 {
        self.variations & 0x1F
    }
    pub fn cliff_variation(&self) -> u8 {
        (self.variations & 0xE0) >> 5
    }
    pub fn layer_height(&self) -> u8 {
        self.layer_cliff & 0x0F
    }
    pub fn cliff_texture(&self) -> u8 {
        (self.layer_cliff & 0xF0) >> 4
    }
    /// 水面高度原始值（与地面高度同标度）
    pub fn water_height(&self) -> u16 {
        self.water_raw & 0x3FFF
    }
    pub fn has_view_edge(&self) -> bool {
        self.water_raw & 0x4000 != 0
    }
    /// 地面高度（世界单位）
    pub fn z_world(&self) -> f32 {
        (self.ground_height as f32 - ZERO_HEIGHT as f32) / 32.0
    }
    /// 水面高度（世界单位），无水时无意义
    pub fn water_z_world(&self) -> f32 {
        (self.water_height() as f32 - ZERO_HEIGHT as f32) / 32.0
    }
}

/// w3e 解析结果
#[derive(Debug, Clone)]
pub struct Terrain {
    pub format_version: u32,
    /// 基础地块类型字符（'A' 亚塞谷…）
    pub base_tileset: u8,
    pub custom_tileset: bool,
    /// 地面地块 rawcode 列表（如 "Adrt"）
    pub ground_tilesets: Vec<[u8; 4]>,
    /// 悬崖地块 rawcode 列表
    pub cliff_tilesets: Vec<[u8; 4]>,
    /// tilepoint 网格宽（= 地块数 + 1）
    pub width: usize,
    /// tilepoint 网格高（= 地块数 + 1）
    pub height: usize,
    /// 地图左边界相对世界原点的偏移
    pub offset_left: f32,
    /// 地图下边界相对世界原点的偏移
    pub offset_bottom: f32,
    /// 行主序（行 0 = 最南行）tilepoint
    pub cells: Vec<TilePoint>,
}

impl Terrain {
    pub fn parse(data: &[u8]) -> Result<Self> {
        let mut r = Reader::new(data);
        r.expect_magic(b"W3E!", "W3E!")?;
        let format_version = r.u32()?;
        if format_version != 11 {
            // 经典 TFT 一律为 11；其余（含 1.32+ 的实验版本）暂不接
            return Err(FormatError::UnsupportedVersion(
                format_version,
                "w3e 仅支持版本 11（经典 TFT）",
            ));
        }
        let base_tileset = r.u8()?;
        let custom_tileset = r.u32()? != 0;
        let n_ground = r.count("地面地块", 16)?;
        let ground_tilesets = (0..n_ground).map(|_| r.fourcc()).collect::<Result<_>>()?;
        let n_cliff = r.count("悬崖地块", 14)?;
        let cliff_tilesets = (0..n_cliff).map(|_| r.fourcc()).collect::<Result<_>>()?;
        let width = r.u32()? as usize;
        let height = r.u32()? as usize;
        let offset_left = r.f32()?;
        let offset_bottom = r.f32()?;
        if width == 0 || height == 0 || width > 1024 || height > 1024 {
            return Err(FormatError::Invalid(format!(
                "地形尺寸非法: {width}×{height}"
            )));
        }
        let n = width
            .checked_mul(height)
            .ok_or_else(|| FormatError::Invalid("tilepoint 数溢出".into()))?;
        let mut cells = Vec::with_capacity(n);
        for _ in 0..n {
            cells.push(TilePoint {
                ground_height: r.i16()?,
                water_raw: r.u16()?,
                texture_flags: r.u8()?,
                variations: r.u8()?,
                layer_cliff: r.u8()?,
            });
        }
        Ok(Self {
            format_version,
            base_tileset,
            custom_tileset,
            ground_tilesets,
            cliff_tilesets,
            width,
            height,
            offset_left,
            offset_bottom,
            cells,
        })
    }

    /// 行主序取 tilepoint；(0,0) = 西南角
    pub fn cell(&self, col: usize, row: usize) -> &TilePoint {
        &self.cells[row * self.width + col]
    }

    /// 地块数（= tilepoint − 1）
    pub fn tile_width(&self) -> usize {
        self.width - 1
    }
    pub fn tile_height(&self) -> usize {
        self.height - 1
    }

    /// tilepoint 的世界坐标
    pub fn world_xy(&self, col: usize, row: usize) -> (f32, f32) {
        (
            self.offset_left + col as f32 * TILE_SIZE,
            self.offset_bottom + row as f32 * TILE_SIZE,
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn build() -> Vec<u8> {
        let mut b = Vec::new();
        b.extend_from_slice(b"W3E!");
        b.extend_from_slice(&11u32.to_le_bytes());
        b.push(b'A'); // 基础地块
        b.extend_from_slice(&0u32.to_le_bytes()); // 非自定义
        b.extend_from_slice(&2u32.to_le_bytes()); // 2 个地面地块
        b.extend_from_slice(b"Adrt");
        b.extend_from_slice(b"Adrd");
        b.extend_from_slice(&1u32.to_le_bytes()); // 1 个悬崖
        b.extend_from_slice(b"CLdi");
        b.extend_from_slice(&3u32.to_le_bytes()); // 宽+1 = 3
        b.extend_from_slice(&2u32.to_le_bytes()); // 高+1 = 2
        b.extend_from_slice(&(-512.0f32).to_le_bytes());
        b.extend_from_slice(&(-1024.0f32).to_le_bytes());
        // 3×2 tilepoints，手工构造含各种标志
        let mk = |h: i16, w: u16, tex: u8, var: u8, lc: u8| -> Vec<u8> {
            let mut v = Vec::with_capacity(7);
            v.extend_from_slice(&h.to_le_bytes());
            v.extend_from_slice(&w.to_le_bytes());
            v.push(tex);
            v.push(var);
            v.push(lc);
            v
        };
        b.extend(mk(8192, 0, 0x01, 0, 0)); // 平地
        b.extend(mk(8192 + 512, 0, 0x41, 0, 0)); // 水 + 纹理 1
        b.extend(mk(8192 + 1024, (0x3FFF & 8192) + 256, 0x11, 0x25, 0x21)); // 坡道
        b.extend(mk(8192, 0, 0x81, 0, 0)); // 边界
        b.extend(mk(8192, 0x4000 | 9000, 0x21, 0, 0)); // 荒芜 + 边缘标志
        b.extend(mk(0, 0, 0, 0, 0)); // 最低
        b
    }

    #[test]
    fn parse_and_decode() {
        let t = Terrain::parse(&build()).unwrap();
        assert_eq!(t.base_tileset, b'A');
        assert_eq!(t.ground_tilesets.len(), 2);
        assert_eq!(&t.ground_tilesets[0], b"Adrt");
        assert_eq!(&t.cliff_tilesets[0], b"CLdi");
        assert_eq!((t.width, t.height), (3, 2));
        assert_eq!(t.tile_width(), 2);

        let c = t.cell(0, 0);
        assert_eq!(c.z_world(), 0.0);
        assert!(!c.is_water());

        let w = t.cell(1, 0);
        assert!(w.is_water());
        assert_eq!(w.ground_texture(), 1);
        assert_eq!(w.z_world(), 16.0); // 512/32

        let ramp = t.cell(2, 0);
        assert!(ramp.is_ramp());
        assert_eq!(ramp.z_world(), 32.0);
        assert_eq!(ramp.ground_variation(), 5);
        assert_eq!(ramp.cliff_variation(), 1);
        assert_eq!(ramp.layer_height(), 1);
        assert_eq!(ramp.cliff_texture(), 2);

        assert!(t.cell(0, 1).is_boundary());
        let blight = t.cell(1, 1);
        assert!(blight.is_blight());
        assert!(blight.has_view_edge());

        assert_eq!(t.world_xy(0, 0), (-512.0, -1024.0));
        assert_eq!(t.world_xy(2, 1), (-256.0, -896.0));
    }

    #[test]
    fn rejects_bad_magic_and_version() {
        assert!(Terrain::parse(b"XXXX").is_err());
        let mut b = build();
        b[4..8].copy_from_slice(&10u32.to_le_bytes());
        assert!(Terrain::parse(&b).is_err());
    }
}
