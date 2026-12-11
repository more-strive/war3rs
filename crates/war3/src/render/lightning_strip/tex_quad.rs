//! 闪电条带·E13n slot5 除数门真值表＋装配段转录＋E13i sqrt 语境与 quad 半宽基
//! （SPLAT-STRIP-EV4 §B／EV3 §D；2026-12-11 自 `lightning_strip.rs` 外移）。

use super::vertex_math::translate_column_accum;
// ── E13n slot5 除数门真值表＋装配段转录（SPLAT-STRIP-EV4 §B；EV3 §A 记法勘正采纳） ──

/// 除数门 lahf 站 `0x6f87afd3`（`9f`；AH bit6=ZF/bit2=PF/bit0=CF）。
pub const ST_TEX_DIVISOR_LAHF: u32 = 0x6f87_afd3;
/// 除数门 `test ah,0x44` 站 `0x6f87afd4`（`f6c444`＝ZF|PF 位合取）。
pub const ST_TEX_DIVISOR_TEST44: u32 = 0x6f87_afd4;
/// 除数门 `jp 0x6f87afe1` 站 `0x6f87afd7`（`7a08`＝跳过重载＝保原值）。
pub const ST_TEX_DIVISOR_JP: u32 = 0x6f87_afd7;
/// slot5←slot0 恒等三行 movdqu（EV4 §2.1/§2.3：源行/装载站/存储站/目标行；
/// 16b8/16c8/16d8→17ac/17bc/17cc）。
pub const SLOT5_IDENT_COPY_ROWS: [(u32, u32, u32, u32); 3] = [
    (0x6fbf_16b8, 0x6f87_b004, 0x6f87_b013, 0x6fbf_17ac),
    (0x6fbf_16c8, 0x6f87_b01b, 0x6f87_b029, 0x6fbf_17bc),
    (0x6fbf_16d8, 0x6f87_b031, 0x6f87_b039, 0x6fbf_17cc),
];

/// **slot5 除数门真值表转录**（E13n；EV4 §2.2 lahf/test ah,0x44/jp 四 outcome 机械
/// 真值表，站 [`ST_TEX_DIVISOR_UCOMISS`]..[`ST_TEX_DIVISOR_JP`]）：ucomiss
/// TexCoordScale,0.0f → lahf → `test ah,0x44` → jp＝popcount(ah&0x44) 偶则跳（跳过
/// 重载＝保原值）：有序>支（AH&0x44=0x00 偶）→保原值；有序<支（CF1→0x00 偶）→
/// 保原值；有序=支 ±0.0（ZF1→0x40 奇）→**替换 1.0f**（[`ST_TEX_DIVISOR_SUBST_1`]）；
/// 无序 NaN（0x44 偶）→保原值。定谳＝`den = (TexCoordScale==±0.0f)?1.0f:
/// TexCoordScale`（C 比较语义 NaN==0 为假 ⇒ 保 NaN；除零守卫惯用法）。EV3 §A
/// 「无序(NaN)保原值/其余替换 1.0f」压缩记法对有序非零两支读反＝勘正采纳（机械
/// 真值表为准，W3 勘正候选②闭合）。
pub fn tex_divisor(tex_coord_scale: f32) -> f32 {
    if tex_coord_scale == 0.0 {
        // 有序等值支恰 ±0.0f 两态＝替换臂（afd9 movss xmm0,[0x6f950d8c]=1.0f）
        1.0
    } else {
        // 保原值臂＝{有序> ∪ 有序< ∪ 无序}（jp 取→afe1 前不重装 xmm0）
        tex_coord_scale
    }
}

/// **slot5 纹理平移阵装配转录**（E13n；EV4 §2.1 装配段 [0x6f87afc6, 0x6f87b04f)）：
/// ①slot5←slot0 恒等三行 movdqu（[`SLOT5_IDENT_COPY_ROWS`]）；②相位 `[esi+0x7c]`
/// ÷除数（[`tex_divisor`] 真值表；[`ST_TEX_PHASE_LOAD`]／[`ST_TEX_PHASE_DIV`]）；
/// ③v≡start 出参缓冲 `[esp+0x3c]` 就地改写＝x 保留 start.x／y←−相位（b023，
/// xorps −0.0 mask 符号翻转）／z←0（[`ST_TEX_V_CLEAR_Z`]）／第 4 dword 清零
/// （[`ST_TEX_V_CLEAR_PAD`]）→[`translate_column_accum`]（[`ST_SLOT3_M_PUSH`] 族外
/// 站 0x6f87b041，M=slot5）。返回后调用方按链序续走 vt+0x5c 槽带卸载。
pub fn slot5_texture_phase_matrix(
    slot0: &[f32; 12],
    slot5: &mut [f32; 12],
    start_x: f32,
    tex_coord_scale: f32,
    uv_phase: f32,
) {
    *slot5 = *slot0; // b004/b01b/b031→b013/b029/b039 恒等三行 movdqu
    let phase = uv_phase / tex_divisor(tex_coord_scale); // afe1/afea（真值表除数）
    let v = [start_x, -phase, 0.0]; // [esp+0x3c]=start.x 残留／0x40=−相位／0x44=0
    translate_column_accum(slot5, &v); // b041 call FUN_6f1ab2d0（pad 0x48=0 不入参）
}

// ── E13i sqrt 调用语境与条带 quad 半宽基（SPLAT-STRIP-EV3 §D） ──

/// 条带体内 sqrt 调用站恰 1（0x6f87ad13＝[`STRIP_BODY_STATIONS`] seq7；thunk E8 全库
/// caller 普查＝CRT 通用 sqrt thunk 全图共用〔摘要 §4.1 机械计数 173 站；档面 §D
/// 「150 站」＝转录笔误候选，以摘要为准〕——「唯一导入触点」读法勘正＝导入表项唯一
/// ≠调用站唯一）。
pub const STRIP_SQRT_STATION: u32 = 0x6f87_ad13;
/// sqrt IAT 槽 `[0x6f94e424]`（＝[`SQRT_IMPORT_TARGET`]；在档 thunk 0x6f771f7a
/// `ff2524e4946f` re-pin）。
pub const SQRT_IAT_SLOT: u32 = 0x6f94_e424;
/// sqrt 语境转录窗口（EV3 §D [0x6f87acb1, 0x6f87ada8)；ada8 以远＝体尾段
/// **[`STRIP_TAIL_BEGIN`, [`STRIP_TAIL_END`) 已由 E13ab/EV6 §E 转录闭合**
/// （[`TAIL_STATION_ROLES`] 十二站表），不再是缺席面）。
pub const SQRT_CONTEXT_BEGIN: u32 = 0x6f87_acb1;
pub const SQRT_CONTEXT_END: u32 = 0x6f87_ada8;
/// 0.001f 守卫常量 `[0x6f956678]`（位型 `6f12833a`＝LE 0x3A83126F；jbe＝CF|ZF
/// 含无序→NaN len 走退化支）。
pub const ADDR_SQRT_GUARD_0_001: u32 = 0x6f95_6678;
/// f32 常量带锚（EV3 §D）：1.0f=`[0x6f950d8c]`／0.5f=`[0x6f950d88]`／0.0f=
/// `[0x6f950d84]`／255.0f=`[0x6f956ab0]`（SetLightningColor 打包常量对合）／
/// −0.0 mask=`[0x6f95a590]`（00000080×4 lane）。
pub const ADDR_F32_1_0: u32 = 0x6f95_0d8c;
pub const ADDR_F32_0_5: u32 = 0x6f95_0d88;
pub const ADDR_F32_0_0: u32 = 0x6f95_0d84;
pub const ADDR_F32_255_0: u32 = 0x6f95_6ab0;
pub const ADDR_NEG_ZERO_MASK: u32 = 0x6f95_a590;
/// 记录宽度域偏移 `[rec+0x1c]`（半宽基乘数；写方＝EV4 §A SLK 域定谳＝创建体写站
/// 0x6f87a3ad，`fx_env::lightning` `ST_WIDTH_WRITE_CREATE` 注记常量承载）。
pub const REC_WIDTH_OFF: u32 = 0x1c;

/// **条带 quad 半宽基转录**（E13i；EV3 §D 调用语境 [0x6f87acb1, 0x6f87ada8) 机械
/// 转录）：`dx = end.x−start.x`、`dy = end.y−start.y`（XY 平面段向量；出参缓冲槽位
/// ＝EV2 §B 分派协议对合）→ −dy（xorps −0.0 mask）→ `dy²+dx²+0`（mulss×2＋addss×2
/// 序）→ **cvtps2pd 升 f64 → CRT `_libm_sse2_sqrt_precise` → cvtsd2ss 回 f32＝双精度
/// 域精确 sqrt**（非 f32 sqrtss 路）→ comiss 守卫 `0.001f`（`jbe`＝CF|ZF：≤ 或无序
/// →退化支，NaN len 保持原始 dx,−dy 且 z=0）→ 归一化 `inv=1.0f/len`＋
/// `z = inv×0.0f`＝**XY 单位垂直向量 z 恒 0** → ×[rec+0x1c] 宽度＝**条带 quad 半宽
/// 基**（体尾段沿法线加/减双顶点偏移＝[`TAIL_STATION_ROLES`] 站表承载〔E13ab/EV6 §E
/// 转录定谳：第二顶点行/±支双 12B 顶点写/游标 +0x18/段循环回边/出口装载〕；
/// 0.5f=[0x6f950d88] 对配常量在档）。返回 `(半宽基 [f32;3], len)`。
pub fn strip_quad_half_width(start: &[f32; 2], end: &[f32; 2], width: f32) -> ([f32; 3], f32) {
    let dx = end[0] - start[0]; // 0x6f87acc7 subss
    let dy = end[1] - start[1]; // 0x6f87acd7 subss
    let ndy = -dy; // 0x6f87aced xorps [0x6f95a590]（−0.0×4 lane mask）
    let l2 = ndy * ndy + dx * dx + 0.0; // 0x6f87acfd..ad0c mulss×2＋addss×2 序
                                        // 0x6f87ad10 cvtps2pd → 0x6f87ad13 CRT sqrt → 0x6f87ad24 cvtsd2ss（f64 域精确）
    let len = (f64::from(l2).sqrt()) as f32;
    // 0x6f87ad28 comiss [0x6f956678]=0.001f ＋ 0x6f87ad2f jbe（CF|ZF：≤ 或无序→退化支）
    let (nx, ny, nz) = if len > 0.001 {
        let inv = 1.0f32 / len; // 0x6f87ad31/ad39 movss 1.0f＋divss
        (dx * inv, ndy * inv, inv * 0.0) // ad40/ad44/ad4c（z＝inv×0.0f 恒 0）
    } else {
        // 0x6f87ad52 退化支＝原始 dx,−dy＋z=0（[esp+0x28] 存值）
        (dx, ndy, 0.0)
    };
    let half = [nx * width, ny * width, nz * width]; // 0x6f87ad58..ad75 ×[rec+0x1c]
    (half, len)
}
