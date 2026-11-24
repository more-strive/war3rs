//! w3e 装载形态→Terrain geoset 输入的单一装配源（E-0300 增补三 J2/增补四
//! P 消费·w42 第②轮；零新 REA job）。
//!
//! # 证据契约（逐段对应）
//!
//! - **tile 字节**（+8）：低 nibble=w3e `flag&0xf` 经装载钳制（FUN_6f733490：
//!   `ctx+0xf0 ≤ nibble`→清 0）；高 nibble 装载态=`FUN_6f741980` 重建终段
//!   asm（E-0300 增补四 K）：值≥ctx+0x130（ref 计数）→`rec[8]|=0xe0`。本层
//!   落码=「普通角形」`0xe0|低 nibble`——cliff/water 角的重建支（序依赖扫描
//!   +ref 行 fourCC 列映射）=[`crate::render::terrain_geoset::
//!   GeosetUnsupported::CliffWaterNibbleRebuild`]（声明沿留，不注入缺省值）。
//! - **位置**（FUN_6f740ac0，J2 asm）：`x=f32(rec0>>9&0x7fc000|0x47800000)
//!   −98304`、`y=f32(rec0&0x7fc000|0x47800000)−98304`（E-0300 J2 与第①轮
//!   `decode_x/decode_y` 同式）、`z=FUN_6f727a80(rec,7)`（全加成=基面+bit0
//!   水层+bit1 cliff 角型 'H'/'R' 两档——[`crate::render::terrain_normal::
//!   CornerRecordLoad::full_z`]；'S' 三档=沿留 0）。
//! - **法线**（rec+0x10 三浮点直拷）：源=`FUN_6f73cd30` 装载尾部全图刷新环
//!   （E-0298 事实②③）——第①轮逐角坐标重写后的
//!   [`crate::render::terrain_normal::loadtail_normal_pass`]（内部角
//!   dx≡dy≡256、装载期即真值；边界角跳过保持零初值）。
//! - **变体/层字节**（+9/+0xa）：w3e byte9/byte10 直传（FUN_6f743820 直存）。
//!
//! # 边界声明
//!
//! 本层=装载形态（v11、原点在 128 网格）的确定性装配；不建模装载钳制前的
//! v<11 支与编辑带改写。特殊格谓词/UV 参数/变体旗等仍为
//! [`crate::render::terrain_geoset::GeosetBuildInput`] 的显式入参（注册表
//! 口径）——本层只供角网格。

use crate::mapload::w3e::W3eTileV11;
use crate::render::terrain_geoset::CornerGrid;
use crate::render::terrain_normal::{loadtail_normal_pass, CornerRecordLoad};

/// 装载钳制后角 tile 字节（FUN_6f733490 钳制+FUN_6f741980 终段 0xe0 支）。
///
/// `tileset_count`=w3e tileset_ids 计数（=引擎 ctx+0xf0）。
pub fn corner_tile_byte(tileset_count: usize, tile: &W3eTileV11) -> u8 {
    let nib = if tileset_count <= usize::from(tile.level_nibble()) {
        0
    } else {
        tile.level_nibble()
    };
    0xe0 | nib
}

/// 装载形态角网格装配错误面。
#[derive(Debug, Clone, PartialEq)]
pub enum GeosetSourceError {
    /// 原点不在 128 网格（量化式 `(origin+col×128)/128+256` 的无损域前提；
    /// E-0300 增补四 P 逐角坐标式在非整倍原点上截断——偏离语料事实，拒）。
    OriginOffGrid([f32; 2]),
    /// 角网格构造不变量（[`CornerGrid::new`]）。
    Grid(String),
    /// 宽或高为 0（DIV 除数=0）。
    EmptyDims,
}

impl std::fmt::Display for GeosetSourceError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::OriginOffGrid(o) => write!(f, "原点 {o:?} 不在 128 网格（非整倍量化未证）"),
            Self::Grid(e) => write!(f, "角网格构造失败：{e}"),
            Self::EmptyDims => write!(f, "w3e 宽/高为 0（DIV 除数=0）"),
        }
    }
}

impl std::error::Error for GeosetSourceError {}

/// `W3eTerrain` 装载形态→[`CornerGrid`]（E-0300 增补三 J2 + 增补四 P）。
///
/// 输出域：tile_byte（普通角形，见上）、variant_byte（byte9）、layer_byte
/// （byte10）、position（decode_x/y 位域+full_z）、normal（法线刷新环，
/// 边界角=零初值）。原点须 128 网格（语料事实断言；非整倍=量化截断形未证
/// ——显式拒，不静默）。
pub fn corner_grid_from_w3e(
    width: u32,
    height: u32,
    origin: (f32, f32),
    tileset_count: usize,
    tiles: &[W3eTileV11],
) -> Result<CornerGrid, GeosetSourceError> {
    if width == 0 || height == 0 {
        return Err(GeosetSourceError::EmptyDims);
    }
    for o in [origin.0, origin.1] {
        if (o / 128.0).fract() != 0.0 {
            return Err(GeosetSourceError::OriginOffGrid([origin.0, origin.1]));
        }
    }
    let count = width as usize * height as usize;
    if tiles.len() != count {
        return Err(GeosetSourceError::Grid(format!(
            "tile 簇长度 {} ≠ w×h={count}",
            tiles.len()
        )));
    }
    // 装载形态记录（第①轮逐角坐标量化：X9/Y10=DIV 余数/商→截断量化）。
    let records: Vec<CornerRecordLoad> = tiles
        .iter()
        .enumerate()
        .map(|(i, t)| CornerRecordLoad::from_w3e(i as u32, width, t, origin))
        .collect();
    // FUN_6f73cd30 装载尾部全图刷新（边界角跳过=零初值）。
    let normals = loadtail_normal_pass(&records, width as usize, height as usize);
    let mut tile_byte = Vec::with_capacity(count);
    let mut variant_byte = Vec::with_capacity(count);
    let mut layer_byte = Vec::with_capacity(count);
    let mut position = Vec::with_capacity(count);
    for (rec, t) in records.iter().zip(tiles) {
        tile_byte.push(corner_tile_byte(tileset_count, t));
        variant_byte.push(t.byte9);
        layer_byte.push(t.byte10);
        // FUN_6f740ac0：x/y=位域解码（≡origin+128×col/row——第①轮位级断言）、
        // z=FUN_6f727a80(rec,7) 全加成（full_z：基面+bit0 水层+bit1 cliff 角型）。
        position.push([rec.decode_x(), rec.decode_y(), rec.full_z()]);
    }
    CornerGrid::new(
        width,
        height,
        tile_byte,
        variant_byte,
        layer_byte,
        position,
        normals,
    )
    .map_err(|e| GeosetSourceError::Grid(e.to_string()))
}
