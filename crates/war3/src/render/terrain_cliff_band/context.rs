// ── 地形 ctx 的带消费域 ──

use super::*;

/// 地形 ctx 的带消费域（显式输入；`records`／`normals` 为引擎 `ctx+0xe4` 记录数组与其
/// `+0x10` 法线载荷，`origin`＝`ctx+0xc8`／`ctx+0xc4`＝世界 x／y 下界＝w3e 头原点）。
#[derive(Debug, Clone, Copy)]
pub struct CliffBandCtx<'a> {
    /// 角点记录（行主序 `row·width+col`；步 0x1c）。
    pub records: &'a [CornerRecordLoad],
    /// 角点法线载荷（`rec+0x10`，三 f32）。
    pub normals: &'a [Vec3],
    /// 角点列数（＝引擎 `ctx+0xb4`+1）。
    pub width: u32,
    /// 角点行数（＝引擎 `ctx+0xb8`+1）。
    pub height: u32,
    /// 世界 x／y 下界（`ctx+0xc8`／`ctx+0xc4`）。
    pub origin: (f32, f32),
    /// 层号上限（`ctx+0x988`；矩形层号 min 的初值）。
    pub layer_cap: u32,
}

/// ctx 构造失败面。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BandCtxError {
    /// 宽或高为 0。
    EmptyDims,
    /// 记录数≠宽×高。
    RecordCount {
        /// 实得记录数。
        got: usize,
        /// 期望记录数（宽×高）。
        expect: usize,
    },
    /// 法线载荷数≠记录数。
    NormalCount {
        /// 实得载荷数。
        got: usize,
        /// 期望载荷数（＝记录数）。
        expect: usize,
    },
}

impl fmt::Display for BandCtxError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::EmptyDims => write!(f, "角点宽或高为 0"),
            Self::RecordCount { got, expect } => {
                write!(f, "角点记录数 {got} ≠ 宽×高 {expect}")
            }
            Self::NormalCount { got, expect } => {
                write!(f, "法线载荷数 {got} ≠ 角点记录数 {expect}")
            }
        }
    }
}

impl std::error::Error for BandCtxError {}

impl<'a> CliffBandCtx<'a> {
    /// 构造并校验域维。
    pub fn new(
        records: &'a [CornerRecordLoad],
        normals: &'a [Vec3],
        width: u32,
        height: u32,
        origin: (f32, f32),
        layer_cap: u32,
    ) -> Result<Self, BandCtxError> {
        if width == 0 || height == 0 {
            return Err(BandCtxError::EmptyDims);
        }
        let expect = width as usize * height as usize;
        if records.len() != expect {
            return Err(BandCtxError::RecordCount {
                got: records.len(),
                expect,
            });
        }
        if normals.len() != expect {
            return Err(BandCtxError::NormalCount {
                got: normals.len(),
                expect,
            });
        }
        Ok(Self {
            records,
            normals,
            width,
            height,
            origin,
            layer_cap,
        })
    }

    /// 格列数 W（＝`ctx+0xb4`）。
    pub fn w(&self) -> u32 {
        self.width - 1
    }

    /// 格行数 H（＝`ctx+0xb8`）。
    pub fn h(&self) -> u32 {
        self.height - 1
    }
}

/// 取角点记录（调用方保证域内）。
pub(super) fn rec<'a>(ctx: &CliffBandCtx<'a>, row: usize, col: usize) -> &'a CornerRecordLoad {
    &ctx.records[row * ctx.width as usize + col]
}

/// 取角点法线载荷（调用方保证域内）。
pub(super) fn payload<'a>(ctx: &CliffBandCtx<'a>, row: usize, col: usize) -> &'a Vec3 {
    &ctx.normals[row * ctx.width as usize + col]
}

/// E 节 2：`FUN_6f722900` 世界→格键。截断取整；无符号 `col>W ∨ row>H`→None（引擎 −1）。
pub fn world_to_cell(ctx: &CliffBandCtx, x: f32, y: f32) -> Option<u32> {
    let col = cvttss2si((x - ctx.origin.0) * INV_CELL);
    let row = cvttss2si((y - ctx.origin.1) * INV_CELL);
    if (col as u32) > ctx.w() || (row as u32) > ctx.h() {
        return None;
    }
    Some(record_cell_key(rec(ctx, row as usize, col as usize)))
}
