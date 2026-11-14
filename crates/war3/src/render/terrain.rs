//! w3e → 地形绘制输入·数据层（E-0212 刀15 引擎读法定谳消费；纯数据零 wgpu）。
//!
//! 证据链（全部在库只读，零新取证）：
//! - **E-0212 刀15 定谳**（`docs/evidence/e0212.md` 增补段；raw d15b..e +
//!   摘要 `e0212d15-w3e-w3i.txt`）：读翼 `FUN_6f72ee70` 读序——魔法
//!   「W3E!」→ 版本门 `(1<ver)&&(ver-3U<9)` 即 **ver∈[3,11]**（C 无符号
//!   回绕）→ v≥6: 1B tileset 字母 + u32 显式装载旗（0=字母路径
//!   `FUN_6f72f640`，非 0=逐 id 装载支 `FUN_6f713e40`）→ u32 tileset 数 +
//!   n×4B id → v>6: u32 引用数 + m×4B → u32 宽/高（引擎存 w-1/h-1 →
//!   ctx+0xb4/0xb8）→ v>10: 双 u32（体读后未消费，语义 UNPROVEN，raw
//!   透出）→ w×h tile。v≥0xb tile=**7B**（`FUN_6f743820` 读序 2+2+1+1+1），
//!   六图尺寸等式 tiles_off+7×w×h==文件长 全过（tiles_off∈{69,81}）。
//! - **E-0212 事实A9 × E-0231 事实A**：世界初始化 `FUN_6f76e960`
//!   （worldstart 十三段编排的世界初始化站）内 `.w3e` 走查
//!   `FUN_6f72f180`——地形数据在世界启动期进入引擎上下文，本层为其
//!   渲染消费侧结构面。
//!
//! 本层职责＝把 [`crate::mapload::W3eTerrain`]（解析产品）升为带来源与
//! 不变量的绘制输入结构 [`TerrainRenderData`]，并给出引擎位处置的机械
//! 重构（[`engine_rec3_flags`]）。**与 GPU UI 分离**：无 wgpu 依赖、无
//! DrawList 接线；网格/顶点生成在 [`super::terrain_mesh`]。
//!
//! 证据边界（本层显式不冒充的未决项，登记见任务记录）：
//! 1. `tail10` 双 u32 语义 UNPROVEN（引擎读后未消费）——raw 透传。
//! 2. 线性 idx → 行/列空间映射＝消费端问题 **UNPROVEN**（引擎仅在 rec[1]
//!    低 18 位打 idx）——本层不引入任何布局假设，布局由 mesh 层调用方
//!    显式声明。
//! 3. tileset 字母/旗只到「引擎装载路径入参」粒度：ground 下标 → 纹理
//!    文件 → UV 的链路未取证——本层不出 UV、不出纹理名。
//! 4. level nibble 的运行期钳制上限（ctx+0xf0）未取证——暴露钳制前值。
//! 5. byte9/byte10 仅到「引擎直存」粒度（byte10 覆盖默认 0xf0），渲染
//!    语义未取证。

use crate::mapload::{
    W3eTerrain, W3eTileV11, W3E_TILE_STRIDE_V11, W3E_VERSION_MAX, W3E_VERSION_MIN,
};

/// 地形绘制数据错误面（每变体锚定违反的不变量）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TerrainDataError {
    /// 版本出引擎门 `[3,11]`（FUN_6f72ee70 无符号回绕门；六图恒 11）。
    VersionOutsideEngineGate { got: u32 },
    /// 宽或高为 0（w×h 格点为空，无格网拓扑）。
    DimsZero { width: u32, height: u32 },
    /// v≥11 tile 数 ≠ w×h（引擎读满 w×h 个 7B 记录）。
    TileCountMismatch { expected: usize, got: usize },
    /// v≥11 尺寸等式破裂（六图机械闭合锚 tiles_off+7×w×h==consumed）。
    SizeEquationBroken {
        tiles_offset: usize,
        width: usize,
        height: usize,
        consumed: usize,
    },
    /// v≥11 源文件非全文件精确消费（六图锚 consumed==source_len）。
    SourceNotFullyConsumed { consumed: usize, source_len: usize },
}

impl std::fmt::Display for TerrainDataError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::VersionOutsideEngineGate { got } => {
                write!(f, "版本 {got} 出引擎门 [3,11]")
            }
            Self::DimsZero { width, height } => write!(f, "格网为空 w={width} h={height}"),
            Self::TileCountMismatch { expected, got } => {
                write!(f, "tile 数 {got}≠w×h={expected}")
            }
            Self::SizeEquationBroken {
                tiles_offset,
                width,
                height,
                consumed,
            } => write!(
                f,
                "尺寸等式破裂 {tiles_offset}+7×{width}×{height}≠{consumed}"
            ),
            Self::SourceNotFullyConsumed {
                consumed,
                source_len,
            } => {
                write!(f, "源未全消费 {consumed}/{source_len}")
            }
        }
    }
}

impl std::error::Error for TerrainDataError {}

/// w3e 地形绘制输入（结构层；原始字段+来源透传，见模块文档证据边界）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TerrainRenderData {
    /// @4 版本（引擎门 [3,11]；六图恒 11）。
    pub version: u32,
    /// u32 宽（读侧原值；引擎存 w-1 → ctx+0xb4）。
    pub width: u32,
    /// u32 高（读侧原值；引擎存 h-1 → ctx+0xb8）。
    pub height: u32,
    /// v≥6: 1B tileset 字母（旗==0 时字母路径入参；v<6 引擎默认 0）。
    pub tileset_letter: u8,
    /// v≥6: u32 显式装载旗（0=字母路径，非 0=逐 id 装载支；v<6 默认 1）。
    pub tileset_flag: u32,
    /// tileset id 表（u32 计数 + n×4B）。
    pub tileset_ids: Vec<[u8; 4]>,
    /// v>6: 引用 id 表（引擎装 0x150B 条目 @ctx+0x134）。
    pub ref_ids: Vec<[u8; 4]>,
    /// v>10: 双 u32 raw（引擎读后未消费，语义 UNPROVEN）。
    pub tail10: Option<(u32, u32)>,
    /// v≥11 tile 簇（w×h 个 7B 记录，逐字段引擎处置口径见
    /// [`W3eTileV11`]；v<11 留空＝旧版 stride UNPROVEN 不猜）。
    pub tiles: Vec<W3eTileV11>,
    /// 来源：tile 簇起始偏移（六图 69/81 两值）。
    pub tiles_offset: usize,
    /// 来源：w3e 源字节数（v≥11 须被全文件精确消费）。
    pub source_len: usize,
    /// 来源：解析消费字节数（六图锚==source_len）。
    pub source_consumed: usize,
}

impl TerrainRenderData {
    /// 从解析产品构建（克隆透传+不变量校验）。v<11 旧版 tile stride
    /// UNPROVEN：结构层接受（字段保真），tile 数/尺寸等式/全消费三校验
    /// 仅对 v≥11 施加（v<11 无语料无等式，不伪造校验）。
    pub fn from_w3e(t: &W3eTerrain, source_len: usize) -> Result<Self, TerrainDataError> {
        if !(W3E_VERSION_MIN..=W3E_VERSION_MAX).contains(&t.version) {
            return Err(TerrainDataError::VersionOutsideEngineGate { got: t.version });
        }
        if t.width == 0 || t.height == 0 {
            return Err(TerrainDataError::DimsZero {
                width: t.width,
                height: t.height,
            });
        }
        let expected = t.width as usize * t.height as usize;
        if t.version >= 11 {
            if t.tiles.len() != expected {
                return Err(TerrainDataError::TileCountMismatch {
                    expected,
                    got: t.tiles.len(),
                });
            }
            let equation = t.tiles_offset + W3E_TILE_STRIDE_V11 * expected;
            if equation != t.consumed {
                return Err(TerrainDataError::SizeEquationBroken {
                    tiles_offset: t.tiles_offset,
                    width: t.width as usize,
                    height: t.height as usize,
                    consumed: t.consumed,
                });
            }
            if t.consumed != source_len {
                return Err(TerrainDataError::SourceNotFullyConsumed {
                    consumed: t.consumed,
                    source_len,
                });
            }
        }
        Ok(Self {
            version: t.version,
            width: t.width,
            height: t.height,
            tileset_letter: t.tileset_letter,
            tileset_flag: t.tileset_flag,
            tileset_ids: t.tileset_ids.clone(),
            ref_ids: t.ref_ids.clone(),
            tail10: t.tail10,
            tiles: t.tiles.clone(),
            tiles_offset: t.tiles_offset,
            source_len,
            source_consumed: t.consumed,
        })
    }

    /// tile 总数（== width×height，构造不变量）。
    pub fn tile_count(&self) -> usize {
        self.width as usize * self.height as usize
    }
}

/// 引擎 rec[3]（u16@12）位重构（E-0212 刀15 事实③逐位机械合成）：
/// `short_b` bit14 → 0x80；`flag_byte` bit4/5/6/7 → 0x2/0x4/0x10/0x40。
/// 高于这些位的 rec[3] 值无证据来源，恒 0。
pub fn engine_rec3_flags(tile: &W3eTileV11) -> u16 {
    let mut v: u16 = 0;
    if tile.short_b_bit14() {
        v |= 0x80;
    }
    if tile.flag_bit4() {
        v |= 0x2;
    }
    if tile.flag_bit5() {
        v |= 0x4;
    }
    if tile.flag_bit6() {
        v |= 0x10;
    }
    if tile.flag_bit7() {
        v |= 0x40;
    }
    v
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rec3_flag_bits() {
        let mk = |short_b: u16, flag: u8| W3eTileV11 {
            short_a: 0,
            short_b,
            flag_byte: flag,
            byte9: 0,
            byte10: 0,
        };
        assert_eq!(engine_rec3_flags(&mk(0x0000, 0x00)), 0);
        assert_eq!(engine_rec3_flags(&mk(0x4000, 0x00)), 0x80);
        assert_eq!(engine_rec3_flags(&mk(0x0000, 0x10)), 0x2);
        assert_eq!(engine_rec3_flags(&mk(0x0000, 0x20)), 0x4);
        assert_eq!(engine_rec3_flags(&mk(0x0000, 0x40)), 0x10);
        assert_eq!(engine_rec3_flags(&mk(0x0000, 0x80)), 0x40);
        assert_eq!(engine_rec3_flags(&mk(0x4000, 0xf0)), 0xd6);
        // 非 map 位不参与（低 4 位=level nibble；short_a 无 rec[3] 位）。
        assert_eq!(engine_rec3_flags(&mk(0x2000, 0x0f)), 0);
    }
}
