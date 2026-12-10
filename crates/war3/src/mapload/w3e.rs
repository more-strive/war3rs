//! war3map.w3e 引擎读法解析族（E-0212 未决① 定谳消费，刀15）。
//!
//! 依赖：游标与错误面见 [`super::fmt`]；魔法常量 [`super::W3E_MAGIC`]（根格式头族）。
use super::fmt::{FmtCursor, MapFmtError};
use super::W3E_MAGIC;

pub mod legacy;
pub use legacy::{parse_w3e_terrain_legacy, W3eLegacyError, W3eTerrainLegacy, W3eTileLegacy};

/// w3e 引擎版本门下缘（FUN_6f72ee70：`(1 < ver) && (ver - 3 < 9)`）。
pub const W3E_VERSION_MIN: u32 = 3;
/// w3e 引擎版本门上缘（同上；语料六图恒 11）。
pub const W3E_VERSION_MAX: u32 = 11;
/// w3e v≥11 每 tile 字节数（FUN_6f743820 读序 2+2+1+1+1；六图尺寸等式闭合）。
pub const W3E_TILE_STRIDE_V11: usize = 7;

/// w3e v≥11 tile 记录（7B；FUN_6f743820 读序，字段名=引擎目标位置中性名）。
///
/// 语义边界（引擎处置，均出自伪码）：`short_a` 低 14 位入 rec[0]；`short_b`
/// 整体 <<18 入 rec[1]、bit14 → rec[3] u16@12 置 0x80；`flag_byte` 低 4 位为
/// level nibble（ctx+0xf0 上限钳制：上限 ≤ nibble 则清零）、bit4/5/6/7 →
/// rec[3] 置 0x2/0x4/0x10/0x40；`byte9`/`byte10` 直存（byte10 引擎默认 0xf0
/// 被本字节覆盖）。命名不引入引擎体外的语义假设（texture/detail 等俗称不采）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct W3eTileV11 {
    pub short_a: u16,
    pub short_b: u16,
    pub flag_byte: u8,
    pub byte9: u8,
    pub byte10: u8,
}

impl W3eTileV11 {
    /// rec[0] 存储口径：short_a & 0x3fff。
    pub fn ground14(&self) -> u16 {
        self.short_a & 0x3fff
    }

    /// short_b bit14 → rec[3] u16@12 |= 0x80。
    pub fn short_b_bit14(&self) -> bool {
        self.short_b & 0x4000 != 0
    }

    /// rec[1] 载荷：short_b << 18（16 位域内移位结果）。
    pub fn short_b_shifted18(&self) -> u32 {
        (self.short_b as u32) << 18
    }

    /// level nibble（引擎按 ctx+0xf0 上限钳制后入 rec[2] byte8 低 4 位）。
    pub fn level_nibble(&self) -> u8 {
        self.flag_byte & 0xf
    }

    /// flag_byte bit4 → rec[3] |= 0x2。
    pub fn flag_bit4(&self) -> bool {
        self.flag_byte & 0x10 != 0
    }

    /// flag_byte bit5 → rec[3] |= 0x4。
    pub fn flag_bit5(&self) -> bool {
        self.flag_byte & 0x20 != 0
    }

    /// flag_byte bit6 → rec[3] |= 0x10。
    pub fn flag_bit6(&self) -> bool {
        self.flag_byte & 0x40 != 0
    }

    /// flag_byte bit7 → rec[3] |= 0x40。
    pub fn flag_bit7(&self) -> bool {
        self.flag_byte & 0x80 != 0
    }
}

/// w3e 引擎读法全解析（FUN_6f72ee70 + FUN_6f733230 + FUN_6f733490 读序转录）。
///
/// 域序（引擎定谳，见 [`w3e_engine`]）：魔法 4×1B 查表 → 版本 u32 → v≥6:
/// 1B 字母 + u32 旗 → u32 tileset 数 + n×4B id → v>6: u32 引用数 + m×4B →
/// u32 宽 + u32 高（引擎存 w-1/h-1）→ v>10: 2×u32（引擎体未消费，语义
/// UNPROVEN，raw 透出）→ w×h 个 tile。v<6 分支引擎默认 letter=0/flag=1（不读
/// 流）；v<11 tile stride 未取语料（FUN_6f7438d0 旧版径在库，不猜），tiles 留空。
pub fn parse_w3e_terrain(buf: &[u8]) -> Result<W3eTerrain, MapFmtError> {
    let mut c = FmtCursor::new(buf);
    let mut magic = [0u8; 4];
    for i in 0..4 {
        magic[i] = c.u8().ok_or(MapFmtError::UnexpectedEof {
            need: 1,
            at: c.position(),
            len: buf.len(),
        })?;
    }
    if magic != W3E_MAGIC {
        return Err(MapFmtError::W3eMagicMismatch { got: magic });
    }
    let version = c.need_u32()?;
    // 引擎门 C 语义：(1 < ver) && (ver - 3U < 9)——无符号回绕（ver<3 时减法回绕为巨数）。
    if !(version > 1 && version.wrapping_sub(3) < 9) {
        return Err(MapFmtError::W3eVersionOutside { got: version });
    }
    // v≥6：字母+旗；v<6：引擎默认（不读流）。
    let (tileset_letter, tileset_flag) = if version >= 6 {
        let letter = c.u8().ok_or(MapFmtError::UnexpectedEof {
            need: 1,
            at: c.position(),
            len: buf.len(),
        })?;
        (letter, c.need_u32()?)
    } else {
        (0, 1)
    };
    let n_ids = c.need_u32()?;
    let mut tileset_ids = Vec::new();
    for _ in 0..n_ids {
        tileset_ids.push(c.fourcc().ok_or(MapFmtError::UnexpectedEof {
            need: 4,
            at: c.position(),
            len: buf.len(),
        })?);
    }
    let mut ref_ids = Vec::new();
    if version > 6 {
        let n_refs = c.need_u32()?;
        for _ in 0..n_refs {
            ref_ids.push(c.fourcc().ok_or(MapFmtError::UnexpectedEof {
                need: 4,
                at: c.position(),
                len: buf.len(),
            })?);
        }
    }
    let width = c.need_u32()?;
    let height = c.need_u32()?;
    let tail10 = if version > 10 {
        let a = c.need_u32()?;
        let b = c.need_u32()?;
        Some((a, b))
    } else {
        None
    };
    let tiles_offset = c.position();
    let mut tiles = Vec::new();
    if version > 10 {
        let total = width as usize * height as usize;
        tiles.reserve(total);
        for i in 0..total {
            let short_a = c.u16().ok_or(MapFmtError::UnexpectedEof {
                need: 2,
                at: c.position(),
                len: buf.len(),
            })?;
            let short_b = c.u16().ok_or(MapFmtError::UnexpectedEof {
                need: 2,
                at: c.position(),
                len: buf.len(),
            })?;
            let flag_byte = c.u8().ok_or(MapFmtError::UnexpectedEof {
                need: 1,
                at: c.position(),
                len: buf.len(),
            })?;
            let byte9 = c.u8().ok_or(MapFmtError::UnexpectedEof {
                need: 1,
                at: c.position(),
                len: buf.len(),
            })?;
            let byte10 = c.u8().ok_or(MapFmtError::UnexpectedEof {
                need: 1,
                at: c.position(),
                len: buf.len(),
            })?;
            tiles.push(W3eTileV11 {
                short_a,
                short_b,
                flag_byte,
                byte9,
                byte10,
            });
            let _ = i;
        }
    }
    Ok(W3eTerrain {
        version,
        tileset_letter,
        tileset_flag,
        tileset_ids,
        ref_ids,
        width,
        height,
        tail10,
        tiles_offset,
        tiles,
        consumed: c.position(),
    })
}

/// w3e 引擎读法解析产物（见 [`parse_w3e_terrain`]）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct W3eTerrain {
    /// @4 版本（引擎门 [3,11]；六图恒 11）。
    pub version: u32,
    /// v≥6: 1B tileset 字母（旗==0 时引擎字母路径 FUN_6f72f640 入参；v<6 默认 0）。
    pub tileset_letter: u8,
    /// v≥6: u32 显式 tileset 装载旗（0=字母路径；非0=逐 id 装载支；v<6 默认 1）。
    pub tileset_flag: u32,
    /// u32 计数 + n×4B tileset id。
    pub tileset_ids: Vec<[u8; 4]>,
    /// v>6: u32 计数 + m×4B 引用 id（引擎装 0x150B 条目 @ctx+0x134）。
    pub ref_ids: Vec<[u8; 4]>,
    /// u32 宽（引擎存 w-1 → ctx+0xb4）。
    pub width: u32,
    /// u32 高（引擎存 h-1 → ctx+0xb8）。
    pub height: u32,
    /// v>10: 两个 raw u32（引擎体读后未消费，语义 UNPROVEN）。
    pub tail10: Option<(u32, u32)>,
    /// tile 簇起始偏移（=头消费尾；六图 69/81 两值，见摘要锚）。
    pub tiles_offset: usize,
    /// v≥11 tile 簇（w×h 个 7B 记录）；v<11 留空（旧版 stride UNPROVEN）。
    pub tiles: Vec<W3eTileV11>,
    /// 头+簇消费字节数（良构语料==文件长；摘要走查锚六图全等）。
    pub consumed: usize,
}

impl W3eTerrain {
    /// 尺寸等式（六图机械闭合锚）：tiles_offset + 7×w×h == consumed。
    pub fn v11_size_equation(&self) -> bool {
        self.version > 10
            && self.tiles_offset + W3E_TILE_STRIDE_V11 * self.width as usize * self.height as usize
                == self.consumed
    }
}
