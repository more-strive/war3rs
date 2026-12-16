//! U-S20 续批：地形高度采样器 `FUN_6f634b40`（转录级闭合；`AEbl` 行所引核）。
//!
//! **定位**：`FUN_6f634b40(ecx=&x, edx=&y)`＝多域地形高采样原语（E8 恰 28 callers），bare
//! ret，零间接存储（仅 `[ebp-4]` 两站＝不就地改写调用方点）。E-0310 增补三 Q3 表 `AEbl`
//! （`vt+0x418=0x6f4abe80`）行注记「取整/可走 `0x6f634b40`」所引之核——该行「计算合法落点」
//! 读法与本核真字节相抵（落点钳制不在本体），勘正候选登记于 `docs/evidence/e0310.md`
//! 消费注记四（取证原文不翻）。
//!
//! **证据锚**：
//! - E-0264 增补十三⑦（`docs/evidence/e0264.md`；RENDER-TAIL-EV R114）：extent
//!   `[0x6f634b40,0x6f634bc7)` 135B/48 条·尾垫 `cc×9`·序言与两处幻术字节钉·截断/地形高
//!   调用站·零间接存储·`×(1/32f)` 指数场−5 机械对拍 5 向量＋underflow 冲零；探针
//!   `evidence/parsers/probe_render_tail_ev.py` ⑦/⑩ 两节，摘要
//!   `evidence/summaries/render-tail-ev-20261216.txt`（306/306 PASS＝同档增补十七登记）；
//! - 幻术位门＝E-0231 WS16 正名的「浮点位域除 32（指数减 5）＋下溢归零门」——产品单源
//!   [`crate::world_runtime::motion_cluster::flush_div32`]（本核两站与其同位型，不另起炉灶）；
//! - 子原语单源 [`crate::math::softfloat`]（CONVENTIONS §1）：`soft_sub`（`FUN_6f0528b0`）、
//!   `soft_f32_to_i32`（`FUN_6f052f30`）；
//! - `mgr`＝`[0x6fbb82bc]` 全局管理器单例（E-0231）；`+0x6c/+0x70`＝地图矩形左下角世界
//!   坐标（E-0250 增补 G Z1；e0264 增补十三⑦ join E-0254 装载上下文 `[0x1b]/[0x1c]`）。
//!
//! **转录说明**：逐句照 extent 内 48 条，动作序＝真字节调用序——x 路（`0x6f0528b0` 软减
//! `mgr+0x6c` → 幻术 → `0x6f052f30` 向零截断 → `esi`）→ y 路（软减 `mgr+0x70` → 幻术 →
//! 截断 → `eax`）→ `0x6f76e560(ecx=int_x, edx=int_y, 栈=0)`。两路幻术指令编码不同（x 路
//! `lea/xor/add/sar/not/and` 于 `eax/ecx`、y 路于 `ecx/edx`）而函数同义；截断**无 floor**
//! （区别于 `player_trig_geom` 的 `trunc(floor(…))` 区域格量化）。被调体 `0x6f76e560`
//! （地形高查取）结果显式输入；本模块只承载两路换算与调用实参形。
//!
//! **显式未决**：`0x6f76e560` 体级；`AEbl` 效果体 `0x6f4abe80` 体级及其是否在本核 28
//! callers 内（Q3 表注记级，在库未登记 caller 清单）；幻术对 NaN/±inf 的域外位形照算不入
//! 本核契约（归 `flush_div32` 单源；引擎真实退化形见 `geom_region` 头注）；**零执行向量**
//! （仅静态转录＋探针内嵌机械对拍）。

use crate::math::softfloat::{soft_f32_to_i32, soft_sub};
use crate::world_runtime::motion_cluster::flush_div32;

/// 地形高度采样器入口（extent `[0x6f634b40,0x6f634bc7)` 135B/48 条，bare ret，尾垫 `cc×9`）。
pub const FN_TERRAIN_HEIGHT_SAMPLE: u32 = 0x6F63_4B40;
/// extent 尾（开区间）。
pub const EXTENT_END: u32 = 0x6F63_4BC7;
/// extent 指令数。
pub const EXTENT_INSNS: usize = 48;
/// extent 后尾垫 `cc` 字节数。
pub const EXTENT_PAD_CC: usize = 9;
/// 全 `.text` E8 直达调用站数（多域 caller 谱；清单未在库登记）。
pub const E8_CALLER_COUNT: usize = 28;
/// 全局管理器单例指针槽 `[0x6fbb82bc]`（E-0231）。
pub const MGR_SINGLETON_PTR: u32 = 0x6FBB_82BC;
/// `mgr+0x6c`＝地图矩形左下角 x（x 路被减数；E-0250 增补 G Z1）。
pub const MGR_MAP_LEFT_OFF: u32 = 0x6C;
/// `mgr+0x70`＝地图矩形左下角 y（y 路被减数）。
pub const MGR_MAP_BOTTOM_OFF: u32 = 0x70;
/// 软浮点减（[`crate::math::softfloat::soft_sub`] 同锚）。
pub const FN_SOFT_SUB: u32 = 0x6F05_28B0;
/// f32→i32 向零截断（[`crate::math::softfloat::soft_f32_to_i32`] 同锚）。
pub const FN_SOFT_F32_TO_I32: u32 = 0x6F05_2F30;
/// 地形高查取 `0x6f76e560(int_x, int_y, 0)`（体级未展开，结果显式输入）。
pub const FN_TERRAIN_HEIGHT_LOOKUP: u32 = 0x6F76_E560;
/// 地形高查取的栈参（`push 0`）。
pub const LOOKUP_STACK_ARG: u32 = 0;
/// 五处 E8 调用站（地址序＝x 路软减／x 路截断／y 路软减／y 路截断／地形高查取）。
pub const CALL_SITES: [u32; 5] = [
    0x6F63_4B56,
    0x6F63_4B78,
    0x6F63_4B8E,
    0x6F63_4BB1,
    0x6F63_4BBC,
];
/// 地形高查取的实参准备站（`push 0; mov edx,eax; mov ecx,esi`，11B 含调用）。
pub const LOOKUP_PREP_SITE: u32 = 0x6F63_4BB6;
/// 两处内联幻术站（x 路／y 路）。
pub const SCALE_SITES: [u32; 2] = [0x6F63_4B5B, 0x6F63_4B93];

/// 采样动作（顺序＝真字节调用序）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TerrainSampleStep {
    /// `0x6f0528b0(ecx=&[ebp-4], edx=&x, 栈=&mgr[+0x6c])`：`[ebp-4] = [x] − [mgr+0x6c]`。
    SoftSubX,
    /// x 路幻术（`lea/xor/add/sar/not/and`，`eax/ecx` 编码）＝`flush_div32`。
    ScaleX,
    /// `0x6f052f30(&[ebp-4])` → `eax` → `esi`（`int_x`）。
    TruncX,
    /// `0x6f0528b0(ecx=&[ebp-4], edx=&y, 栈=&mgr[+0x70])`：`[ebp-4] = [y] − [mgr+0x70]`。
    SoftSubY,
    /// y 路幻术（同义，`ecx/edx` 编码）。
    ScaleY,
    /// `0x6f052f30(&[ebp-4])` → `eax`（`int_y`）。
    TruncY,
    /// `0x6f76e560(ecx=int_x, edx=int_y, 栈=0)`。
    Lookup,
}

/// 真字节动作序。
pub const TERRAIN_SAMPLE_STEPS: [TerrainSampleStep; 7] = [
    TerrainSampleStep::SoftSubX,
    TerrainSampleStep::ScaleX,
    TerrainSampleStep::TruncX,
    TerrainSampleStep::SoftSubY,
    TerrainSampleStep::ScaleY,
    TerrainSampleStep::TruncY,
    TerrainSampleStep::Lookup,
];

/// 单轴采样下标：`0x6f052f30(flush_div32(bits(soft_sub(v, origin))))`（向零截断，无 floor）。
pub fn sample_index(v: f32, origin: f32) -> i32 {
    let rel = soft_sub(v, origin);
    soft_f32_to_i32(f32::from_bits(flush_div32(rel.to_bits())))
}

/// 采样器的中间量（两路位型与下标）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TerrainSamplePlan {
    /// x 路软减结果位型（`[ebp-4]` 幻术前）。
    pub rel_x_bits: u32,
    /// x 路幻术结果位型（`[ebp-4]` 截断前）。
    pub scaled_x_bits: u32,
    /// `int_x`（`esi`）。
    pub int_x: i32,
    /// y 路软减结果位型。
    pub rel_y_bits: u32,
    /// y 路幻术结果位型。
    pub scaled_y_bits: u32,
    /// `int_y`（`eax`）。
    pub int_y: i32,
}

/// 两路换算（x 路先于 y 路，各自＝软减 → 幻术 → 截断）。
pub fn terrain_sample_plan(map_left: f32, map_bottom: f32, x: f32, y: f32) -> TerrainSamplePlan {
    let rel_x = soft_sub(x, map_left).to_bits();
    let scaled_x = flush_div32(rel_x);
    let rel_y = soft_sub(y, map_bottom).to_bits();
    let scaled_y = flush_div32(rel_y);
    TerrainSamplePlan {
        rel_x_bits: rel_x,
        scaled_x_bits: scaled_x,
        int_x: soft_f32_to_i32(f32::from_bits(scaled_x)),
        rel_y_bits: rel_y,
        scaled_y_bits: scaled_y,
        int_y: soft_f32_to_i32(f32::from_bits(scaled_y)),
    }
}

/// `FUN_6f634b40(ecx=&x, edx=&y)`：地形高度采样器（两路换算后调地形高查取）。
///
/// `map_left`/`map_bottom`＝`[mgr+0x6c]`/`[mgr+0x70]`；`terrain_height`＝`0x6f76e560`
/// 的显式输入（实参 `(int_x, int_y, 0)`）。
pub fn terrain_height_sample(
    map_left: f32,
    map_bottom: f32,
    x: f32,
    y: f32,
    terrain_height: impl FnOnce(i32, i32, i32) -> f32,
) -> f32 {
    let plan = terrain_sample_plan(map_left, map_bottom, x, y);
    terrain_height(plan.int_x, plan.int_y, LOOKUP_STACK_ARG as i32)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn idiom_matches_e0264_vectors() {
        // 探针 ⑩ 内嵌 5 向量（E-0264 增补十三⑦）：位型逐位。
        assert_eq!(flush_div32(0x3f80_0000), 0x3d00_0000, "1.0 → 1/32");
        assert_eq!(flush_div32(0x3fc0_0000), 0x3d40_0000, "1.5 → 1.5/32");
        assert_eq!(flush_div32(0x4049_0fdb), 0x3dc9_0fdb, "π → π/32");
        assert_eq!(flush_div32(0xc040_0000), 0xbdc0_0000, "−3 → −3/32");
        assert_eq!(flush_div32(0x4b80_0000), 0x4900_0000, "2^24 → 2^19");
        // underflow 段冲零。
        assert_eq!(flush_div32(0x0080_0000), 0);
    }

    #[test]
    fn sample_scenes_hand_derived() {
        // 原点 (0,0)：320/32=10、−64/32=−2。
        let p = terrain_sample_plan(0.0, 0.0, 320.0, -64.0);
        assert_eq!((p.int_x, p.int_y), (10, -2));
        assert_eq!(p.scaled_x_bits, 0x4120_0000, "10.0f");
        assert_eq!(p.scaled_y_bits, 0xc000_0000, "−2.0f");
        // 格内向零截断（无 floor）：9.996875→9、0.996875→0。
        let p = terrain_sample_plan(0.0, 0.0, 319.9, 31.9);
        assert_eq!((p.int_x, p.int_y), (9, 0));
        // 与原点重合：软减得 0 → 幻术冲零 → 0。
        let p = terrain_sample_plan(-12544.0, -6400.0, -12544.0, -6400.0);
        assert_eq!((p.rel_x_bits, p.rel_y_bits), (0, 0));
        assert_eq!((p.int_x, p.int_y), (0, 0));
        // 地图外负向：−40/32=−1.25→−1（floor 会得 −2）；−1/32→−0.03125→0。
        let p = terrain_sample_plan(0.0, 0.0, -40.0, -1.0);
        assert_eq!((p.int_x, p.int_y), (-1, 0));
    }

    #[test]
    fn sample_calls_lookup_with_zero_stack_arg() {
        // E-0250 增补 G Booty Bay 四角链锚（0/768/384/767/383）：左下角 (−12544,−6400)。
        let mut seen = None;
        let h = terrain_height_sample(
            -12544.0,
            -6400.0,
            -12544.0 + 24544.0,
            -6400.0 + 12256.0,
            |ix, iy, a| {
                seen = Some((ix, iy, a));
                7.5
            },
        );
        assert_eq!(h, 7.5);
        assert_eq!(seen, Some((767, 383, 0)));
        assert_eq!(sample_index(12032.0, -12544.0), 768);
        assert_eq!(sample_index(5888.0, -6400.0), 384);
    }
}
