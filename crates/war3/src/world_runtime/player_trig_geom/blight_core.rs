//! blight 地形写方域核（E-0278 增补（JGAP-EV）§Q5 消费，2026-12-07 JGAP-Q6-W）。
//!
//! **证据契约**：
//! ① 定位：`SetBlightLoc` 写方核 `FUN_6f472160`（SetBlight 同体）、blight tile
//!    核 `FUN_6f473180` 调用站、荒地刷写原语 `0x6f473a70`（E-0327 U3 两写方核
//!    共驱）的站级转录与记录面。
//! ② 证据锚：`evidence/summaries/jgap-ev-static.txt` §Q5（786..839 行）＋
//!    `docs/evidence/e0278.md` 增补（JGAP-EV）＋`docs/evidence/e0327.md` §4
//!    C8.1/U3＋`evidence/summaries/e0328-supp1-static-asm.txt`（三体前段＋
//!    SetBlight 本体）；JGAP-Q6-W 消费窗零桥 capstone 补录（0x6f1f3f80 全 32 条、
//!    FUN_6f472160 尾段至 ret 0xc、0x6f473a70 全 69 条、0x6f1f4030 全 35 条、
//!    FUN_6f472530 至 ret 8、FUN_6f472320 尾）——读数入 e0278.md 消费注记。
//! ③ 机械转录：坐标/半径对齐走 `geom_region::align_blight_coord` 单源
//!    （±64/128 软浮点形）＋本档 `align_blight_radius`（恒 +64 形，无符号门）；
//!    掩码=`1u16<<(slot&31)` 16 位移位 movzx；刷写原语=负→0＋上界钳
//!    （cmovb 无符号）＋flag 分支行循环；全软浮点走 `math::softfloat`。
//! ④ 显式沿留：tile 核体未逐（内部 7 刷写站＝依赖接口登记）；行填两 callee
//!    `FUN_6f2332d0`/`FUN_6f2334f0` 体未逐（行站记录承载）；`0x6f1ce680` 网格
//!    对象原点/缩放未取（格量化沿既有 U-M12 口径）；布防事件 `0x4fb0000`/
//!    回调 `FUN_6f472880`＝记录承载不点火；`0x6fbb81e0`（tile 核前段第二
//!    软乘常量）值未取。

use crate::math::softfloat::{soft_add, soft_div, soft_f32_to_i32, soft_fmod, soft_mul, soft_sub};
use crate::world_runtime::camera_fog::fog_map::bresenham_circle_spans;
use crate::world_runtime::player_trig_geom::geom_region::{
    align_blight_coord, BLIGHT_HALF_STEP, BLIGHT_STEP,
};
use crate::world_runtime::softfloat::int_to_f32;

pub mod ev6_contracts;
// ── 子模块注记：blight 写方域核按证据窗分文件承载（2026-12-11 第三轮拆分班）——
// w2（BLIGHT-W2：C-B1..C-B7）/w3（BLIGHT-W3：C-B8..C-B14）/w4（BLIGHT-W4：C-B15..C-B23）/
// w5（BLIGHT-W5：C-B24..C-B29）；JGAP-Q6 首段（刷写/定位核与锚常量）留根；
// 对外路径经 glob 再导出零变更 ──
mod w2;
mod w3;
mod w4;
mod w5;
pub use ev6_contracts::*;
pub use w2::*;
pub use w3::*;
pub use w4::*;
pub use w5::*;

/// `SetBlightLoc` 写方核入口 `FUN_6f472160`（SetBlight 0x6f1f3f20 共体）。
pub const FN_BLIGHT_LOC_CORE: u32 = 0x6f47_2160;
/// blight tile 核入口 `FUN_6f473180`（唯一 E8 调用者=0x6f472288∈FUN_6f472160，
/// jgap-ev-static §Q5 站位对合）。
pub const FN_BLIGHT_TILE_CORE: u32 = 0x6f47_3180;
/// 荒地刷写原语 `0x6f473a70`（E-0327 U3：SetBlightLoc/SetBlightRect 两写方核
/// 共驱＋tile 核体内自驱）。
pub const FN_BLIGHT_BRUSH: u32 = 0x6f47_3a70;
/// 刷写调用面（jgap §Q5＋本窗补录归属勘正：0x6f4724ca∈`FUN_6f472320`
/// SetBlightPoint 核——摘要原记「∈FUN_6f472160」为归属失准；0x6f472765∈
/// `FUN_6f472530` SetBlightRect 核）。
pub const FN_BLIGHT_POINT_CORE: u32 = 0x6f47_2320;
pub const FN_BLIGHT_RECT_CORE: u32 = 0x6f47_2530;
/// tile 核刷写站表（jgap-ev-static §Q5 直录；R160 勘正：体内恰 6 站＝esi==2
/// 五站＋单格一站，第 7 站 0x6f473a5a∉FUN_6f473180∈FUN_6f473a10——粗区间
/// 归并勘误已归档，数组保留 7 站值＝原直录面）。
pub const TILE_CORE_BRUSH_SITES: [u32; 7] = [
    0x6f47_3355,
    0x6f47_336e,
    0x6f47_3382,
    0x6f47_339e,
    0x6f47_33b3,
    0x6f47_3983,
    0x6f47_3a5a,
];
/// 布防事件 ID `0x4fb0000`（loc/rect/point 三核共用）。
pub const BLIGHT_EVENT_4FB0000: u32 = 0x04fb_0000;
/// 布防回调 `FUN_6f472880`（消费域＝事件系统，沿留）。
pub const FN_BLIGHT_EVENT_CALLBACK: u32 = 0x6f47_2880;
/// 移除路 stat 写 tag 对（`FUN_6f02f230` edx 实参；FUN_6f472160/FUN_6f472320
/// 两核同形直录）。
pub const BLIGHT_REMOVE_STAT_TAGS: [u32; 2] = [0x6f47_2bd0, 0x6f47_2bf0];
/// 置位行填原语（0x6f473a70 flag≠0 支行循环体）。
pub const FN_BRUSH_ROW_FILL_SET: u32 = 0x6f23_32d0;
/// 清位行填原语（flag==0 支行循环体）。
pub const FN_BRUSH_ROW_FILL_CLEAR: u32 = 0x6f23_34f0;

/// `[player+0x30]` slot byte → 玩家掩码（本体 0x6f1f3f95..0x6f1f3fa1 直录：
/// `mov edx,1; shl dx,cl; movzx esi,dx`——16 位移位 count 掩 &31，slot≥16 全
/// 位移出＝0；slot<16 常规位；**C-B23 EV4 复钉站=[`BIT15_WRITE_SLOT_SITE`]/
/// [`BIT15_WRITE_SHL_SITE`]/[`BIT15_WRITE_MOVZX_SITE`]＝bits0..15=玩家
/// 0..15 定谳承载**）。
#[inline]
pub fn blight_slot_mask(slot: i32) -> u32 {
    let k = (slot as u32) & 31;
    if k >= 16 {
        0
    } else {
        u32::from(1u16 << k)
    }
}

/// blight 半径 128 对齐（FUN_6f472160 第三软算 0x6f472225..0x6f472258 直录）：
/// **恒 `+64`**（无中心符号门——与 `align_blight_coord` 的 ±64 门分立），
/// `t = soft_add(v, 64.0); soft_sub(t, soft_fmod(t, 128.0))`。向量：0→0.0f、
/// 1→0.0f、128→128.0f、256→256.0f（位型）。
#[inline]
pub fn align_blight_radius(v: f32) -> f32 {
    let t = soft_add(v, BLIGHT_HALF_STEP);
    let rem = soft_fmod(t, BLIGHT_STEP);
    soft_sub(t, rem)
}

/// `0x6f473a70` 荒地刷写原语站级转录记录（JGAP-Q6-W 补录全 69 条；`ret 0x18`
/// ＝6 栈参）。行填两 callee 体未逐＝行站实参记录承载。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BlightBrushCall {
    /// `[ebp+8]` 分支旗（true=置位行填 `FUN_6f2332d0`／false=清位
    /// `FUN_6f2334f0`；0x6f473ab3 `cmp [ebp+8],0; je` 直录）。
    pub add: bool,
    /// `[ebp+0xc]` 行填值（三核调用面=玩家掩码 `1<<slot`）。
    pub value: u32,
    /// 入参四角 `(x0,y0,x1,y1)`（格界，未钳原值）。
    pub cells_in: [i32; 4],
    /// 钳后四角（负→0〔test+cmovs〕；上界 `[this+0x60]-1`/`[this+0x6c]-1`
    /// 〔cmp+cmovb 无符号〕）。
    pub cells_clamped: [i32; 4],
    /// 网格宽高界 `(W, H)`（this 槽 `[+0x60]`/`[+0x6c]`——宿主显式供给）。
    pub grid_wh: (i32, i32),
    /// 行填原语 VA（true=`0x6f2332d0`／false=`0x6f2334f0`）。
    pub row_fill_fn: u32,
    /// 逐行站实参 `(row, x0, x1)`（行序 y0..=y1 含端〔inc/cmp/jbe 回环直录〕；
    /// 空＝y0>y1 跳过〔cmp/ja 无符号〕或零宽）。
    pub row_calls: Vec<(i32, i32, i32)>,
}

/// `0x6f473a70` 全体转录（JGAP-Q6-W 补录 3）：负→0；钳 `[0,W-1]×[0,H-1]`；
/// `flag≠0→FUN_6f2332d0`／`==0→FUN_6f2334f0` 行循环 `y0..=y1`（y0>y1 零行）。
/// `grid_wh`＝宿主供给的网格界（引擎 this 槽字段读形）。
pub fn blight_brush_6f473a70(
    grid_wh: (i32, i32),
    add: bool,
    value: u32,
    cells: [i32; 4],
) -> BlightBrushCall {
    let clamp_axis = |v: i32, bound: i32| -> i32 {
        let v = if v < 0 { 0 } else { v }; // test+cmovs
        if (bound as u32) < (v as u32) {
            bound // cmp+cmovb（无符号比较小者胜）
        } else {
            v
        }
    };
    let (w_m1, h_m1) = (grid_wh.0.wrapping_sub(1), grid_wh.1.wrapping_sub(1));
    let clamped = [
        clamp_axis(cells[0], w_m1),
        clamp_axis(cells[1], h_m1),
        clamp_axis(cells[2], w_m1),
        clamp_axis(cells[3], h_m1),
    ];
    let (x0, y0, x1, y1) = (clamped[0], clamped[1], clamped[2], clamped[3]);
    let mut row_calls = Vec::new();
    // cmp esi,edi; ja skip → y0>y1（无符号）零行；否则 do-while y0..=y1。
    if (y0 as u32) <= (y1 as u32) {
        let mut row = y0;
        loop {
            row_calls.push((row, x0, x1));
            if row == y1 {
                break;
            }
            row += 1;
        }
    }
    BlightBrushCall {
        add,
        value,
        cells_in: cells,
        cells_clamped: clamped,
        grid_wh,
        row_fill_fn: if add {
            FN_BRUSH_ROW_FILL_SET
        } else {
            FN_BRUSH_ROW_FILL_CLEAR
        },
        row_calls,
    }
}

/// tile 核调用站记录（FUN_6f472288 推参序直录：ecx=grid、栈 add/mask/
/// &{ax,ay,0}/&r'；体未逐＝依赖接口沿留，内部 7 刷写站见
/// [`TILE_CORE_BRUSH_SITES`]）。
#[derive(Debug, Clone, PartialEq)]
pub struct BlightTileCoreCall {
    pub add: bool,
    pub player_mask: u32,
    /// 对齐中心（`&{ax,ay,0}` 三元前两域；tile 核 [ebp+0x10]→[esi]/[esi+4] 读形）。
    pub center_aligned: [f32; 2],
    /// 对齐半径（`&r'`；tile 核 [ebp+0x14] 域读形）。
    pub radius_aligned: f32,
}

/// `FUN_6f472160` SetBlightLoc 写方核站级转录记录（e0278 面⑦＋JGAP-Q6-W
/// 补录 1/2；SetBlight 0x6f1f3f20 共体——同一核，产品 SetBlight 臂格效果同
/// 口径已落 E-0328 域）。
#[derive(Debug, Clone, PartialEq)]
pub struct BlightLocWriteRecord {
    /// `[player+0x30]` slot byte → 掩码（[`blight_slot_mask`] 形）。
    pub player_mask: u32,
    /// 域钳后中心（0x6f02f150→核 ECX 对）。
    pub center_in: [f32; 2],
    /// 两轴 128 对齐中心（`align_blight_coord` 单源）。
    pub center_aligned: [f32; 2],
    /// radius 实参（edx 直通；本体 0x6f1f3fc1 `mov edx,[ebp+0x10]`）。
    pub radius_in: f32,
    /// 恒 +64 形 128 对齐半径（[`align_blight_radius`]）。
    pub radius_aligned: f32,
    /// add 分支旗（本体 `[ebp+0x14]`；native 签名 `(Hplayer;Hlocation;RB)V`
    /// 第四参）。
    pub add: bool,
    /// tile 核调用站（FUN_6f472288；**add 两支共达**——分支在核返回后
    /// `test esi,esi`）。
    pub tile_core: BlightTileCoreCall,
    /// add≠0：布防（0x6f02f3c0 七推形：esi、callback、0、0、0x4fb0000、0、
    /// &r'；ecx=&ax、edx=&ay）＝true；add==0：false。
    pub event_armed: bool,
    /// add==0：移除路 stat 写 tag 对（FUN_6f3f7f90 walk→FUN_6f02f230(0x6f472bd0)
    /// →FUN_6f472d60→FUN_6f02f230(0x6f472bf0)）；add≠0：None。
    pub remove_stat_tags: Option<[u32; 2]>,
}

/// `FUN_6f472160` 写方核转录（ecx=&点、edx=radius、栈 add/mask/0；JGAP-Q6-W
/// 补录 2 全 138 条站级）。纯函数——格效果与日志落库由臂侧编排
/// （apply_blight_cells 单源）。
pub fn blight_loc_write_6f472160(
    slot: i32,
    center_in: [f32; 2],
    radius_in: f32,
    add: bool,
) -> BlightLocWriteRecord {
    let mask = blight_slot_mask(slot);
    let ax = align_blight_coord(center_in[0]);
    let ay = align_blight_coord(center_in[1]);
    let r = align_blight_radius(radius_in);
    BlightLocWriteRecord {
        player_mask: mask,
        center_in,
        center_aligned: [ax, ay],
        radius_in,
        radius_aligned: r,
        add,
        tile_core: BlightTileCoreCall {
            add,
            player_mask: mask,
            center_aligned: [ax, ay],
            radius_aligned: r,
        },
        event_armed: add,
        remove_stat_tags: if add {
            None
        } else {
            Some(BLIGHT_REMOVE_STAT_TAGS)
        },
    }
}
