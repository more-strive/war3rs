//! 索引/分配体 `FUN_6f7176c0`（E-0300 增补（SPLAT-EV）B 节消费·SPLAT-W 窗；执行台 V2a/V2b 位级对拍；
//! 零新 REA job）。
//!
//! # 证据契约（`evidence/summaries/splat-ev-emu.txt` V2a/V2b＋static S18）
//!
//! `FUN_6f7176c0(ecx=宿主, {槽, &size})` ret 8，恰 3 调用站（S4：建站 0x6f71336a／克隆 0x6f721fa1／
//! 尺寸 setter 0x6f73ca01）：
//!
//! - subdiv ＝ `2 − trunc(size × [0x6fa580cc]＝−0.0078125)`（cvttss2si 向零截断）→ `[+0x28]/[+0x2c]`
//!   （与游戏侧半边 `world_runtime::fx_env::image_splat::ImageRecord::calc_subdiv` 同式；
//!   该半边 E5 既有对拍面只读不改；R3 起本注释不再走 intra-doc 链接，避免渲染层
//!   在 rustdoc 面反向引用世界层内部模块）；
//! - 三数组按顶点数 `(subdiv_x+1)×(subdiv_y+1)` SetCount 零填：位置 12B {+0x50 容,+0x54 数,+0x58 指}、
//!   法线 12B {+0x60..}、UV 8B {+0x70..}（e0313 增补 A 节头布局）；
//! - u16 索引 {+0x90 容, +0x94 数, +0x98 指}：`n ＝ 2×((H−1)×W + H) − 2`（W=subdiv_x+1 列数、
//!   H=subdiv_y+1 行数）＝`2(H−1)(W+1)`；逐行模式 `[rb, rb, rb+W, rb+1, rb+W+1, …, rb+W−1,
//!   rb+2W−1]`（rb＝r×W；行首 `[rb,rb]` 行尾 `[rb+2W−1,rb+2W−1]` 各一退化点，每行 2W+2 项、
//!   共 H−1 行——V2a `sx=4,sy=3→n=36`／V2b `sx=2,sy=2→n=16` 逐项全同）；
//! - 容量不足按粒度 pow2≤0x80（`FUN_6f0d6b50`）经 `FUN_6f0de110` 重分配保内容——引擎分配粒度
//!   在产品由 `Vec` 增长显式承载，粒度常数不落行为（沿留登记）。

use crate::render::terrain_cliff_fallback::FallbackObject;
use crate::math::cvtt::cvttss2si_i32;

/// `FUN_6f7176c0`。
pub const FN_INDEX_BODY: u32 = 0x6f71_76c0;
/// 三调用站（static S4：建站/克隆/尺寸 setter）。
pub const INDEX_BODY_STATIONS: [u32; 3] = [0x6f71_336a, 0x6f72_1fa1, 0x6f73_ca01];
/// 细分系数 `[0x6fa580cc]`。
pub const SUBDIV_COEF: f32 = -0.0078125;

/// `2 − trunc(size × −0.0078125)`（cvttss2si 向零截断；`512→6, 128→3, 100→2, 64→2`）。
#[inline]
pub fn subdiv(size: f32) -> i32 {
    2i32.wrapping_sub(cvttss2si_i32(size * SUBDIV_COEF))
}

/// 顶点数 `(subdiv_x+1)×(subdiv_y+1)`（`[+0x54]`）。
#[inline]
pub fn vertex_count(sx: i32, sy: i32) -> usize {
    ((sx + 1) as usize) * ((sy + 1) as usize)
}

/// u16 索引数 `2×((H−1)×W + H) − 2`（`[+0x94]`；W=subdiv_x+1、H=subdiv_y+1）。
#[inline]
pub fn index_count(sx: i32, sy: i32) -> usize {
    let (w, h) = ((sx + 1) as usize, (sy + 1) as usize);
    2 * ((h - 1) * w + h) - 2
}

/// 逐行三角带（行首 `[rb,rb]`、行尾 `[rb+2W−1,rb+2W−1]` 退化点；rb＝r×W）。
pub fn indices(sx: i32, sy: i32) -> Vec<u16> {
    let w = (sx + 1) as usize;
    let mut out = Vec::with_capacity(index_count(sx, sy));
    let mut rb = 0usize;
    for _ in 0..sy {
        out.push(rb as u16);
        for c in 0..w {
            out.push((rb + c) as u16);
            out.push((rb + w + c) as u16);
        }
        out.push((rb + 2 * w - 1) as u16);
        rb += w;
    }
    out
}

/// `FUN_6f7176c0` 本体：写 subdiv→三数组零填→u16 索引（数组以 `Vec` 显式承载 Storm
/// SetCount 原语；`+0x84` 色计数不在本体内——逐顶点色体 `FUN_6f741330` 的 SetCount，
/// SPLAT-W2 面）。
pub fn build(slot: &mut FallbackObject) {
    let sx = subdiv(slot.size_xy[0]);
    let sy = subdiv(slot.size_xy[1]);
    slot.subdiv_xy = [sx, sy];
    let nv = vertex_count(sx, sy);
    slot.vertex_count = nv as u32;
    slot.positions = vec![[0.0; 3]; nv];
    slot.normals = vec![[0.0; 3]; nv];
    slot.uvs = vec![[0.0; 2]; nv];
    slot.index_count = index_count(sx, sy) as u32;
    slot.indices = indices(sx, sy);
}
