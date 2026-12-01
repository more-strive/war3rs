//! 地形块 z 界、AABB 与包围球（BlockZBounds；E-0300 增补十一 A／F.1 节消费·W13 写码窗；
//! 零新 REA job）。
//!
//! # 证据契约（Game.dll `e04d1716…` 真字节 `uc_emu32` 对拍；摘要
//! `evidence/summaries/e0300-w12-zbounds-predicates.txt` 一节，6 组向量 0 不符）
//!
//! | 体 | 式 | 本层转录 |
//! |---|---|---|
//! | `FUN_6f71f370(block)` 块 z 界唯一写方 | 全 `.text` 恰 2 调用站：`FUN_6f717820@0x6f7178b3`（首建／0x8000）与 `FUN_6f741770@0x6f7417b3`（脏 bit0 刷新）。调 `FUN_6f725030` 取 `[a,b]×[c,d]`；初值 `[+0x40]=+inf`、`[+0x44]=-inf`；**闭区间**遍历 `x∈a..=b`（外环）、`y∈c..=d`（内环，4×4 块即 5×5＝25 角）：地形高 `gz=FUN_6f727a80(host,rec,7)`；水面门 `FUN_6f72e430(host,rec,0,0.0f)`（`[host+0x30c]!=0 ∧ (flags12&0x10)!=0 ∧ (water_z-gz)>0.0f`），命中再更新 `z_min/z_max`；包围球半径 `[+0x48]=(f32)sqrt((f64)(256²+256²+((z_max-z_min)*0.5)²))`；同步更新 `[host+0xd4/+0xd8]` | [`block_z_bounds`]·[`water_height_if_above`] |
//! | `FUN_6f726430(block,out_min,out_max)` 块 AABB | 可见性剔除 `FUN_6f721b70` 消费：`([+38]-128,[+3c]-128,[+40]) .. (([+38]+512)+128,([+3c]+512)+128,[+44])`（`128.0f@[0x6f95d80c]`、`512.0f@[0x6fb6a674]`） | [`block_aabb`] |
//! | `FUN_6f726500(block,out_center,out_radius)` 块包围球 | 水体提交 `FUN_6f714040` 消费：`center=([+38]+256,[+3c]+256,([+44]+[+40])*0.5)`、`radius=[+48]` | [`block_sphere`] |
//!
//! # 边界（如实）
//!
//! - 附加形变层 `host+0x790`（`FUN_6f7279d0` bit2）沿既有空集形态（`full_z_at` 恒 0）；
//!   非空域沿留，不猜测。
//! - `0x94` 块元素 ctor `FUN_6f70db60` 不写 `+0x40/+0x44/+0x48`；本模块只承载计算与消费式。

use crate::render::terrain_cliff_shadow::block_rect;
use crate::render::terrain_normal::{full_z_at, CornerRecordLoad};

// ── 地址与常量锚 ──

/// `FUN_6f71f370`（块 `+0x40/+0x44/+0x48` 唯一写方；506 B，`0x6f71f370..0x6f71f56a`）。
pub const FN_BLOCK_Z_BOUNDS: u32 = 0x6f71_f370;
/// `FUN_6f726430`（块 AABB 读者；被可见性剔除 `FUN_6f721b70` 调用）。
pub const FN_BLOCK_AABB: u32 = 0x6f72_6430;
/// `FUN_6f726500`（块包围球读者；被水体提交 `FUN_6f714040` 调用）。
pub const FN_BLOCK_SPHERE: u32 = 0x6f72_6500;
/// `FUN_6f72e430`（角点水面高度检查）。
pub const FN_WATER_HEIGHT_CHECK: u32 = 0x6f72_e430;

/// 块边长 `512.0`（`[0x6fb6a674]`，4 tile × 128）。
pub const BLOCK_EXTENT: f32 = 512.0;
/// 块半边长 `256.0`（`DAT_6fbede94 = DAT_6fbede98 = 512.0 * 0.5`，CRT `@0x6f017bf0/c10`）。
pub const HALF_BLOCK_EXTENT: f32 = 256.0;
/// 块 AABB XY 外扩量 `128.0`（`[0x6f95d80c]`）。
pub const AABB_XY_PAD: f32 = 128.0;
/// 水面高度原始位域减项 `6144.0`（`[0x6fa59548]`）。
pub const WATER_Z_OFFSET: f32 = 6144.0;
/// 角点记录 `+0xc` 水域标志位（bit4 = `0x10`）。
pub const WATER_FLAG_BIT: u16 = 0x10;

/// 块 z 界与全局地形 z 界更新结果（`FUN_6f71f370` 写回域）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BlockZBounds {
    /// 块最小 z（`[block+0x40]`）。
    pub z_min: f32,
    /// 块最大 z（`[block+0x44]`）。
    pub z_max: f32,
    /// 块包围球半径（`[block+0x48]`）。
    pub sphere_radius: f32,
    /// 更新后的全局地形最小 z（`[host+0xd4]`）。
    pub host_z_min: f32,
    /// 更新后的全局地形最大 z（`[host+0xd8]`）。
    pub host_z_max: f32,
}

/// 块 AABB（`FUN_6f726430` 输出）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BlockAabb {
    /// 最小角 `(ox-128, oy-128, z_min)`。
    pub min: [f32; 3],
    /// 最大角 `((512+ox)+128, (512+oy)+128, z_max)`。
    pub max: [f32; 3],
}

/// 块包围球（`FUN_6f726500` 输出）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BlockSphere {
    /// 球心 `(ox+256, oy+256, (z_max+z_min)*0.5)`。
    pub center: [f32; 3],
    /// 半径（`[block+0x48]`）。
    pub radius: f32,
}

/// 解码角点记录 `+4`（`rec1`）的水面原始高度：
/// `f32(((rec1 >> 9) & 0x7ffe00) | 0x45800000) - 6144.0`。
pub fn decode_water_raw_z(rec1: u32) -> f32 {
    f32::from_bits(((rec1 >> 9) & 0x007f_fe00) | 0x4580_0000) - WATER_Z_OFFSET
}

/// `FUN_6f72e430(host, rec, 0, 0.0f)`：若水层非空（`water_count != 0`）、角点带水域标志
/// （`flags12 & 0x10 != 0`）且水面绝对高度 `water_z = decode_water_raw_z(rec1) + layer0_height`
/// 严格高于地面高度 `gz`（`water_z - gz > 0.0`），返回 `Some(water_z)`，否则 `None`。
pub fn water_height_if_above(
    rec: &CornerRecordLoad,
    gz: f32,
    water_count: u32,
    layer0_height: f32,
) -> Option<f32> {
    if water_count == 0 || (rec.flags12 & WATER_FLAG_BIT) == 0 {
        return None;
    }
    let wz = decode_water_raw_z(rec.rec1) + layer0_height;
    if (wz - gz) > 0.0 {
        Some(wz)
    } else {
        None
    }
}

/// `FUN_6f71f370(block)`：计算块 `[+0x40/+0x44/+0x48]` 并同步更新 `[host+0xd4/+0xd8]`。
///
/// - `width_cells`／`height_cells`：`ctx+0xb4`／`ctx+0xb8`（格数，角点宽＝`width_cells + 1`）；
/// - `block_col`／`block_row`：块坐标（`[block+0x30]`／`[block+0x34]`）；
/// - `water_count`：`[host+0x30c]`；`layer0_height`：`f32[[host+0x310]+0x108]`（第 0 水层基高）；
/// - `host_z_min`／`host_z_max`：调用前 `[host+0xd4]`／`[host+0xd8]`。
#[allow(clippy::too_many_arguments)]
pub fn block_z_bounds(
    records: &[CornerRecordLoad],
    width_cells: u32,
    height_cells: u32,
    block_col: u32,
    block_row: u32,
    layer_cap: u8,
    water_count: u32,
    layer0_height: f32,
    host_z_min: f32,
    host_z_max: f32,
) -> BlockZBounds {
    let (a, b, c, d) = block_rect(width_cells, height_cells, block_col, block_row);
    let mut z_min = f32::INFINITY;
    let mut z_max = f32::NEG_INFINITY;
    let stride = width_cells as usize + 1;

    // 闭区间 5×5 角（x 外环、y 内环），与 FUN_6f71f370 逐指令同序。
    for x in a..=b {
        for y in c..=d {
            let idx = y as usize * stride + x as usize;
            let gz = full_z_at(records, stride, idx, layer_cap);
            if !(gz > z_min) {
                z_min = gz;
            }
            if !(z_max > gz) {
                z_max = gz;
            }
            if let Some(wz) = water_height_if_above(&records[idx], gz, water_count, layer0_height) {
                if !(wz > z_min) {
                    z_min = wz;
                }
                if !(z_max > wz) {
                    z_max = wz;
                }
            }
        }
    }

    let half_z = (z_max - z_min) * 0.5f32;
    let hx = HALF_BLOCK_EXTENT;
    let hy = HALF_BLOCK_EXTENT;
    let sum_sq = (hy * hy + hx * hx) + half_z * half_z;
    // `_libm_sse2_sqrt_precise`：f32→f64 开方后转回 f32。
    let sphere_radius = f64::from(sum_sq).sqrt() as f32;

    let new_host_z_min = if !(z_min > host_z_min) {
        z_min
    } else {
        host_z_min
    };
    let new_host_z_max = if host_z_max > z_max {
        host_z_max
    } else {
        z_max
    };

    BlockZBounds {
        z_min,
        z_max,
        sphere_radius,
        host_z_min: new_host_z_min,
        host_z_max: new_host_z_max,
    }
}

/// `FUN_6f726430(block, out_min, out_max)`：块 AABB（XY 向外各扩 128.0）。
pub fn block_aabb(origin: [f32; 2], z_min: f32, z_max: f32) -> BlockAabb {
    BlockAabb {
        min: [origin[0] - AABB_XY_PAD, origin[1] - AABB_XY_PAD, z_min],
        max: [
            (BLOCK_EXTENT + origin[0]) + AABB_XY_PAD,
            (BLOCK_EXTENT + origin[1]) + AABB_XY_PAD,
            z_max,
        ],
    }
}

/// `FUN_6f726500(block, out_center, out_radius)`：块包围球。
pub fn block_sphere(origin: [f32; 2], z_min: f32, z_max: f32, radius: f32) -> BlockSphere {
    BlockSphere {
        center: [
            origin[0] + HALF_BLOCK_EXTENT,
            origin[1] + HALF_BLOCK_EXTENT,
            (z_max + z_min) * 0.5f32,
        ],
        radius,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn flat_block_radius_and_aabb_sphere() {
        let rec = CornerRecordLoad {
            rec0: 0x2000,
            rec1: 0,
            byte8: 0,
            byte9: 0,
            byte10: 2,
            flags12: 0,
        };
        let recs = vec![rec; 25];
        let zb = block_z_bounds(&recs, 4, 4, 0, 0, 15, 0, 0.0, 1000.0, -1000.0);
        assert_eq!(zb.z_min.to_bits(), 0x0000_0000);
        assert_eq!(zb.z_max.to_bits(), 0x0000_0000);
        assert_eq!(zb.sphere_radius.to_bits(), 0x43b5_04f3);
        let aabb = block_aabb([-512.0, -512.0], zb.z_min, zb.z_max);
        assert_eq!(aabb.min, [-640.0, -640.0, 0.0]);
        assert_eq!(aabb.max, [128.0, 128.0, 0.0]);
        let sph = block_sphere([-512.0, -512.0], zb.z_min, zb.z_max, zb.sphere_radius);
        assert_eq!(sph.center, [-256.0, -256.0, 0.0]);
        assert_eq!(sph.radius.to_bits(), 0x43b5_04f3);
    }
}
