//! 顶点填充核 `FUN_6f740f10`（E-0300 增补（SPLAT-EV）C 节消费·SPLAT-W 窗；执行台
//! V3/V4/V5 位级对拍＋static S18；零新 REA job）。
//!
//! # 证据契约
//!
//! `FUN_6f740f10(ecx=宿主, 槽)` ret 4——唯一写方；双通道全镜像普查（E-0300 增补十五 §B／§D.2，
//! static B1）确认恰 2 处 E8 调用站、零 DWORD 引用：`0x6f7373e7`（单槽站 `FUN_6f7373d0`）与
//! `0x6f7414e9`（刷新走查器 `FUN_6f7414b0`）。逐顶点（外环行 r0..r0+subdiv_y、
//! 内环列 c0..c0+subdiv_x；`r0＝trunc((pos.y−origin.y−y_min)×[0x6f952108]＝0.0078125)`、
//! c0 同式 x 向）：
//!
//! - 位置＝**世界 128 网格吸附**：`x ＝ x_min + col×128`、`y ＝ y_min + row×128`
//!   （未钳列/行作分子；角记录查找用 `min(col,cols)/min(row,rows)` 钳值，索引
//!   `(cols+1)×row+col`、步长 28B）；
//! - 法线＝角记录 +0x10/+0x14/+0x18 三浮点直拷；
//! - z＝`FUN_6f727a80(角记录, 7)`（全加成地形高——真体未转录，产品以角记录 +0 高显式输入
//!   承载＝执行台替身口径 `fld dword [corner]`，**不把替身语义当引擎语义**）；flags bit9
//!   （0x200 水上）∧水层存在时 `water_z ＝ f32(((角记录+4 >>9)&0x7ffe00)|0x45800000) −
//!   6144.0 + [[宿主+0x310]+0x108] + 2.0`，大于采样 z 则替换；角记录 +0xc bit3（特殊格）
//!   时 `z += 20.0`；flags bit4（0x10 恒高）支＝`z ＝ pos.z + constHeight`（跳过采样/水上/
//!   特殊格三支）；末尾 `z += z表[imageType]`（表 @0x6fb6a680 十项，唯一读站 0x6f741212）；
//! - 槽界写回：+0x30/+0x34＝x0/y0、+0x3c/+0x40＝x0+subdiv_x×128 / y0+subdiv_y×128、
//!   +0x38＝**zmin**（初 +inf @0x6f951e30）、+0x44＝**zmax**（初 −inf @0x6f98e014）。
//!   **命名勘误**：增补 C 节「+0x38 zmax／+0x44 zmin」两名字与 V3 数据互换（V3 槽界
//!   +0x38=−93＝顶点 z 最小值、+0x44=83＝最大值；AABB 交叠读 +0x30..+0x3c 亦按
//!   min/max 角结构）——消费按数据定谳，原文不改；
//! - UV（步长 8B）：`u ＝ (格线世界x − (pos.x−origin.x)) / size_x`、
//!   `v ＝ 1 − (格线世界y − (pos.y−origin.y)) / size_y`——网格吸附世界格线而非图像矩形，
//!   u/v 可越出 [0,1] 至多一格（越出后的采样语义未取证＝wrap/clamp 装载侧沿留，不处理）。
//!
//! 角记录（地形格记录：高/法线/特殊格位/水位）与水层档位在产品里都是显式输入——探针
//! V3/V4/V5 的角记录合成表由测试侧按同式生成，不自建地形采样器。尾段 bit10（0x400）
//! 逐顶点色体 `FUN_6f741330` 调用＝[`crate::render::terrain_cliff_fallback::vertex_color`]
//! （SPLAT-W2 消费；`color=None` 且 bit10 置＝契约违例，显式 panic 不静默跳）。

use crate::render::terrain_cliff_fallback::vertex_color::{fill_vertex_colors, ColorInputs};
use crate::render::terrain_cliff_fallback::{FallbackObject, SplatBounds, SLOT_WATER_ALPHA};

/// `FUN_6f740f10`。
pub const FN_VERTEX_FILL: u32 = 0x6f74_0f10;
/// 两调用站（static S4：单槽站 `FUN_6f7373d0`／走查器 `FUN_6f7414b0`）。
pub const VERTEX_FILL_STATIONS: [u32; 2] = [0x6f73_73e7, 0x6f74_14e9];
/// 网格步长（世界 128）。
pub const GRID_STEP: f32 = 128.0;
/// 格数系数 `[0x6f952108]`（＝1/128）。
pub const GRID_COEF: f32 = 0.0078125;
/// 特殊格 z 抬升 `[0x6fa59534]`。
pub const SPECIAL_Z: f32 = 20.0;
/// 水位基址回退 `[0x6fa59548]`。
pub const WATER_SUB: f32 = 6144.0;
/// 水上抬升 `[0x6f95ad98]`。
pub const WATER_LIFT: f32 = 2.0;
/// 水位位场基址（`|0x45800000`＝4096.0 指数域）。
pub const WATER_BITS_BASE: u32 = 0x4580_0000;
/// 水位位场掩码（`(角记录+4 >>9) & 0x7ffe00`）。
pub const WATER_BITS_MASK: u32 = 0x007f_fe00;
/// imageType z 抬升表地址 `0x6fb6a680`（唯一读站 0x6f741212）。
pub const Z_TABLE_ADDR: u32 = 0x6fb6_a680;
/// imageType → z 抬升表（type 0..9；`0.8＝0x3F4CCCCD`、`6.4＝0x414CCCCD`；type≥10 越界读
/// 邻数据〔e0313 增补 C〕——产品不取邻值，越界域沿留不落行为）。
pub const Z_TABLE: [f32; 10] = [1.0, 3.0, 0.0, 5.0, 0.8, 0.0, 64.0, -64.0, 6.4, 128.0];

/// 地形格角记录（28B：`+0` 高〔f32，采样显式输入〕、`+4` 水位位场、`+0xc` 特殊格旗、
/// `+0x10..+0x18` 法线）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TerrainCorner {
    /// `+0`：采样高（显式输入＝执行台替身口径；`FUN_6f727a80` 真体未消费）。
    pub height: f32,
    /// `+4`：水位位场。
    pub water_bits: u32,
    /// `+0xc`：特殊格旗（bit3＝+20.0）。
    pub special: u32,
    /// `+0x10..+0x18`：法线直拷。
    pub normal: [f32; 3],
}

/// 地形网格宿主面（`+0xb4` cols／`+0xb8` rows／`+0xc4` y_min／`+0xc8` x_min／`+0xe4`
/// 角记录数组，索引 `(cols+1)×row+col`、步长 28B）。
#[derive(Debug, Clone, PartialEq)]
pub struct TerrainGrid {
    /// `+0xb4` 格列数。
    pub cols: u32,
    /// `+0xb8` 格行数。
    pub rows: u32,
    /// `+0xc8` 网格 x_min。
    pub x_min: f32,
    /// `+0xc4` 网格 y_min。
    pub y_min: f32,
    /// 角记录（显式输入；下标 `(cols+1)×row+col`）。
    pub corners: Vec<TerrainCorner>,
}

impl TerrainGrid {
    /// 角记录查找：`min(col,cols)/min(row,rows)` 钳值（原版无下界钳＝无界读；产品对负值
    /// 一并钳 0，U-5 类安全口径，越界域沿留登记）。
    pub fn corner(&self, row: i32, col: i32) -> &TerrainCorner {
        let r = row.clamp(0, self.rows as i32) as usize;
        let c = col.clamp(0, self.cols as i32) as usize;
        &self.corners[r * (self.cols as usize + 1) + c]
    }

    /// w3e 装载桥（E-0300 增补十六 §D/§E 消费·SPLAT-W5b；零新 REA job）：
    ///
    /// - `cols = width−1`／`rows = height−1`（`FUN_6f733490`：`[+0xb4]=w−1`、
    ///   `[+0xb8]=h−1`；角记录数 `= w×h`——w3e tile 簇即角记录簇）；
    /// - `x_min`/`y_min`＝w3e 头两 f32（`tail10` 位型直读；`FUN_6f729920`
    ///   首/末角反解与头字段恰等——真档四图机械锚，摘要 F4）；
    /// - 角高＝`FUN_6f727a80(rec,7)`（[`crate::render::terrain_normal::full_z_pass`]；
    ///   bit0 常数 −256.0＝`DAT_6fbede6c` 裁定③态、bit2 只按空集形态——增补十七
    ///   §A/§B-1）；
    /// - 法线＝装载尾部刷新环 [`crate::render::terrain_normal::loadtail_normal_pass`]
    ///   （模板 `(0,0,1)` 后 `FUN_6f73cd30` 全图刷新的装载序；边界角零初值占位
    ///   ＝E-0298 六期 T 沿留）；
    /// - `water_bits`＝`rec[4]`（`short_b<<18 | idx`；填充核 `(>>9)&0x7ffe00`
    ///   位域消费）；`special`＝`rec[0xc]` 真式（**无 0xF0 基底**——
    ///   E0300-ERRATA 裁定②）。
    ///
    /// `records` 须为 [`crate::render::terrain_normal::CornerRecordLoad::from_w3e`]
    /// 产物（真式打包）。`layer_cap`＝`[terrain+0xf0]` 钳制上界（写方沿留＝
    /// 显式入参；基线四图恒不触发，勘误 §F①）。
    ///
    /// # Panics
    /// `width`/`height` 为 0（引擎 `DIV [w]` 同形异常域）或 `records.len() != w×h`。
    #[must_use]
    pub fn from_corner_records(
        width: u32,
        height: u32,
        x_min: f32,
        y_min: f32,
        records: &[crate::render::terrain_normal::CornerRecordLoad],
        layer_cap: u8,
    ) -> Self {
        assert!(width > 0 && height > 0, "w3e 宽高 0＝引擎 DIV 异常域");
        assert_eq!(
            records.len() as u32,
            width * height,
            "角记录数＝w×h（增补十六 §D：FUN_6f733490 分配 w×h 角记录）"
        );
        let (wu, hu) = (width as usize, height as usize);
        let normals =
            crate::render::terrain_normal::loadtail_normal_pass(records, wu, hu, layer_cap);
        let corners = records
            .iter()
            .enumerate()
            .map(|(i, rec)| TerrainCorner {
                height: crate::render::terrain_normal::full_z_at(records, wu, i, layer_cap),
                water_bits: rec.rec1,
                special: u32::from(rec.flags12),
                normal: normals[i],
            })
            .collect();
        Self {
            cols: width - 1,
            rows: height - 1,
            x_min,
            y_min,
            corners,
        }
    }
}

/// `FUN_6f740f10` 填充核：`water_level`＝`Some([[宿主+0x310]+0x108])`（水层存在＝
/// `[宿主+0x30c]≠0`）。读 flags bit9/bit4 与 imageType（＝`slot.class`），写位置/法线/UV
/// 三数组与槽界 +0x30..+0x44；flags 不动（清脏位是走查器站，D 节）。尾段 bit10（0x400）
/// 时调用逐顶点色体（E 节；V9 真流路径）——`color` 须带 [`ColorInputs`]（None＋bit10
/// ＝契约违例 panic；引擎该支无条件尾调，不造静默跳过）。
pub fn fill(
    slot: &mut FallbackObject,
    grid: &TerrainGrid,
    water_level: Option<f32>,
    color: Option<&ColorInputs>,
) {
    let (sx, sy) = (slot.subdiv_xy[0], slot.subdiv_xy[1]);
    let px_ox = slot.pos[0] - slot.origin_xy[0];
    let py_oy = slot.pos[1] - slot.origin_xy[1];
    let c0 = cvttss((px_ox - grid.x_min) * GRID_COEF);
    let r0 = cvttss((py_oy - grid.y_min) * GRID_COEF);
    let x0 = grid.x_min + c0 as f32 * GRID_STEP;
    let y0 = grid.y_min + r0 as f32 * GRID_STEP;
    let frac_x = px_ox - x0;
    let frac_y = py_oy - y0;
    let const_height = slot.flags & crate::render::terrain_cliff_fallback::SLOT_CONST_HEIGHT != 0;
    let above_water = slot.flags & crate::render::terrain_cliff_fallback::SLOT_SUB200 != 0;
    let dz = Z_TABLE.get(slot.class as usize).copied();
    let (size_x, size_y) = (slot.size_xy[0], slot.size_xy[1]);
    let nv = ((sx + 1) * (sy + 1)) as usize;
    assert_eq!(
        slot.positions.len(),
        nv,
        "填充前提＝索引体已按 subdiv 分配（FUN_6f7176c0）"
    );
    let mut zmin = f32::INFINITY;
    let mut zmax = f32::NEG_INFINITY;
    for jr in 0..=sy {
        for jc in 0..=sx {
            let i = (jr * (sx + 1) + jc) as usize;
            let col = c0 + jc;
            let row = r0 + jr;
            let x = grid.x_min + col as f32 * GRID_STEP;
            let y = grid.y_min + row as f32 * GRID_STEP;
            let corner = grid.corner(row, col);
            let mut z;
            if const_height {
                // 恒高支：跳过采样/水上/特殊格三支
                z = slot.pos[2] + slot.const_height;
            } else {
                z = corner.height;
                if above_water {
                    if let Some(level) = water_level {
                        let bits = ((corner.water_bits >> 9) & WATER_BITS_MASK) | WATER_BITS_BASE;
                        let wz = f32::from_bits(bits) - WATER_SUB + level + WATER_LIFT;
                        if wz > z {
                            z = wz;
                        }
                    }
                }
                if corner.special & 8 != 0 {
                    z += SPECIAL_Z;
                }
            }
            if let Some(d) = dz {
                z += d;
            }
            zmin = zmin.min(z);
            zmax = zmax.max(z);
            slot.positions[i] = [x, y, z];
            slot.normals[i] = corner.normal;
            let u = (jc as f32 * GRID_STEP) / size_x - frac_x / size_x;
            let v = 1.0 + frac_y / size_y - (jr as f32 * GRID_STEP) / size_y;
            slot.uvs[i] = [u, v];
        }
    }
    slot.bounds = SplatBounds {
        x0,
        y0,
        zmin,
        x1: x0 + sx as f32 * GRID_STEP,
        y1: y0 + sy as f32 * GRID_STEP,
        zmax,
    };
    // 尾段（C 节＋E 节）：bit10 时调用逐顶点色体 FUN_6f741330（直接调用亦同径）
    if slot.flags & SLOT_WATER_ALPHA != 0 {
        let inputs = color.expect("bit10 置＝填充尾调逐顶点色体需要 ColorInputs（E 节契约）");
        fill_vertex_colors(slot, inputs);
    }
}

/// cvttss2si 向零截断（f32 域；与游戏侧 [`crate::math::cvtt::cvttss2si_i32`]
/// 同语义的本地薄封装，格数域无 NaN/溢出输入）。
#[inline]
fn cvttss(v: f32) -> i32 {
    crate::math::cvtt::cvttss2si_i32(v)
}
