//! 逐顶点色体 `FUN_6f741330`（E-0300 增补（SPLAT-EV）E 节消费·SPLAT-W2 窗；
//! 执行台 V9/V10 位级对拍＋static S16；零新 REA job）。
//!
//! # 证据契约
//!
//! `FUN_6f741330(ecx=宿主, 槽)` ret 4——由填充体尾段在 flags bit10（0x400）时调用
//! （直接调用亦同径；V9 经 `FUN_6f740f10` 真流验证）。色数组头 {+0x80 容,+0x84 数,
//! +0x88 指}（4B/顶点，SetCount 确保顶点数项）：
//!
//! 1. 基色＝`FUN_6f7261d0(宿主,&out,槽)`＝[`crate::render::terrain_cliff_fallback::
//!    constant_color::constant_color`]（非影支 `[槽+0x48]` 直返；影支按 D.1 勘误为
//!    `magic_div(slot.color, [宿主+0x2fc] ShadowImageColor)`，无链载 `edx`）；
//! 2. 铺底 `色[i]=基色` 逐顶点；
//! 3. bit7（0x80 雾）→`FUN_6f725d90(&雾色,&顶点 pos)`（已按 E-0300 增补十五 §C4b／E8 转录于
//!    [`crate::render::terrain_fog_lut::fow_vertex_color`]，本结构以 [`ColorInputs::fog_at`]
//!    回调承载，既可直连真体亦可注入测试替身）＋`FUN_6f63e110(out, edx=&基色, &雾色)` 四通道
//!    magic 除法覆写＝`色[i]=magic_div_argb(基色, 雾(pos_i))`；
//! 4. bit9∧bit10 同置→`FUN_6f231a0 网格号/FUN_6f727ca0 水深/FUN_6f742f80 深度色 LUT`
//!    （**水深两体未转录**→[`ColorInputs::water_lut_at`] 显式输入，返 LUT 色）→**仅 A 通道**
//!    `A＝magic_div_byte(A_基, A_LUT)`，RGB 保持（V10 want `0x80203040`＝基 RGB ＋
//!    `0xFF×0x80/255=0x80`）。
//!
//! 尾调后 `[+0x84]==[+0x54]` ⇒ 绘制色分支走逐顶点 stride 4（勘误②消费链自动生效）。
//! 支序＝铺底→雾→水 alpha（E 节文序；V9/V10 各单支，双支同置的组合序沿 E 节文序落）。

use crate::render::terrain_cliff_fallback::constant_color::{
    constant_color, magic_div_argb, magic_div_byte,
};
use crate::render::terrain_cliff_fallback::{
    FallbackObject, SLOT_FOG, SLOT_SUB200, SLOT_WATER_ALPHA,
};

/// `FUN_6f741330`。
pub const FN_VERTEX_COLOR: u32 = 0x6f74_1330;

/// 逐顶点色的显式输入（采纳 D.1 勘误：退役虚假 `chain_edx` 并把 `[宿主+0x2fc]` 正名为
/// `shadow_image_color`；`fog_at` 可直连 [`crate::render::terrain_fog_lut::fow_vertex_color`]
/// 或测试替身）。
pub struct ColorInputs<'a> {
    /// `[CTerrain+0x2fc]`：`[FogOfWar] ShadowImageColor`（基准语料 `0xaa00_0000`；`FUN_6f7261d0`
    /// 影支第二操作数，D.1 正名）。
    pub shadow_image_color: u32,
    /// `FUN_6f725d90(&雾色,&顶点 pos)`（bit7 雾支；可直连 [`crate::render::terrain_fog_lut::fow_vertex_color`]）。
    pub fog_at: &'a dyn Fn([f32; 3]) -> u32,
    /// `FUN_6f231a0→FUN_6f727ca0→FUN_6f742f80` 链（bit9∧bit10 支；替身口径返 LUT 色，
    /// 本体取其 A 通道）。
    pub water_lut_at: &'a dyn Fn([f32; 3]) -> u32,
}

/// `FUN_6f741330` 本体：铺底→bit7 雾覆写→bit9∧bit10 水 alpha 覆写；
/// 写 `[+0x84]` 色计数＝顶点数、`[+0x88]` 色数组。flags 不动（bit 门只读）。
pub fn fill_vertex_colors(slot: &mut FallbackObject, inputs: &ColorInputs) {
    let nv = slot.vertex_count as usize;
    let base = constant_color(slot.color, slot.class, inputs.shadow_image_color);
    slot.vertex_colors.clear();
    slot.vertex_colors.resize(nv, base);
    slot.color_count = nv as u32;
    if slot.flags & SLOT_FOG != 0 {
        for (i, color) in slot.vertex_colors.iter_mut().enumerate() {
            let fog = (inputs.fog_at)(slot.positions[i]);
            *color = magic_div_argb(base, fog);
        }
    }
    if slot.flags & SLOT_SUB200 != 0 && slot.flags & SLOT_WATER_ALPHA != 0 {
        for (i, color) in slot.vertex_colors.iter_mut().enumerate() {
            let lut = (inputs.water_lut_at)(slot.positions[i]);
            let a = magic_div_byte((base >> 24) as u8, (lut >> 24) as u8);
            *color = (*color & 0x00ff_ffff) | ((a as u32) << 24);
        }
    }
}
