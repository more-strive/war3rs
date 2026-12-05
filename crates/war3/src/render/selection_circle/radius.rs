//! 选圈半径乘链（E-0264 增补节 ②；执行台 §1 23 例逐位一致）。
//!
//! `FUN_6f635d00(ecx=obj)`：
//! `st0 = FUN_6f3260b0(ecx=[obj+0x30])`（`FUN_6f327020(edx='scaleFactor'@0x6f98a970)` 命中→
//! `fld [node+0x54]`、未命中→`fld1`）→`fstp s`→`st0 = FUN_6f02a2f0('SelectionCircle',
//! 'ScaleFactor',0)`（GEAR：注册表优先／Profile 文档双源 float getter——显式输入）→`fmul s`→
//! `fadd st(0),st(0)`；调用方 `fstp m32` 单次舍入 ⇒
//! **半径＝f32((GEAR·外观定义['scaleFactor'].+0x54)×2)**，查表未命中系数 1.0。
//!
//! 外观定义字段的值一律作显式输入——外观定义查表本体（`FUN_6f327020`）＝E-0333 H21，不在此实现。

/// 半径体（FUN_6f635d00：ecx=obj）。
pub const FN_RADIUS: u32 = 0x6f63_5d00;
/// 比例读（FUN_6f3260b0：ecx=外观定义配置）。
pub const FN_SCALE_OF_APPEARANCE: u32 = 0x6f32_60b0;
/// 外观定义查表（FUN_6f327020——E-0333 H21 归属；仅锚地址）。
pub const FN_APPEARANCE_LOOKUP: u32 = 0x6f32_7020;
/// GEAR 双源 float getter（FUN_6f02a2f0：'SelectionCircle'/'ScaleFactor'）。
pub const FN_GEAR_GETTER: u32 = 0x6f02_a2f0;
/// 外观定义键串 'scaleFactor'@0x6f98a970。
pub const STR_APPEARANCE_SCALE_FACTOR: u32 = 0x6f98_a970;
/// GEAR 键串 'ScaleFactor'@0x6f98dc78（节名 'SelectionCircle' 见
/// [`super::anchors::STR_SELECTIONCIRCLE`]）。
pub const STR_GEAR_KEY: u32 = 0x6f98_dc78;
/// 外观定义配置槽 `[obj+0x30]`。
pub const APPEARANCE_CONFIG_SLOT: u32 = 0x30;
/// 外观定义节点字段 `[node+0x54]`。
pub const APPEARANCE_FIELD_SCALE_FACTOR: u32 = 0x54;
/// 查表未命中系数（`fld1`）。
pub const LOOKUP_MISS_SCALE: f32 = 1.0;

/// `FUN_6f3260b0`：查表未命中→1.0（`fld1`）；命中→`[node+0x54]`。
pub fn scale_factor_of(appearance_54: Option<f32>) -> f32 {
    appearance_54.unwrap_or(LOOKUP_MISS_SCALE)
}

/// 半径＝f32((gear·scale)×2)——精确积×2 的单次 f32「最近偶」舍入（两个 f32 的积在 f64 内精确、
/// ×2 不舍入，收尾一次舍入）。inf／NaN 操作数的 x87 结果位型不在执行台建模集（§1 用例限正号
/// 有限值）；本面按 IEEE 乘法语义给出，符号＝操作数符号异或。
pub fn selection_radius(gear: f32, appearance_54: Option<f32>) -> f32 {
    let scale = scale_factor_of(appearance_54);
    ((gear as f64) * (scale as f64) * 2.0) as f32
}
