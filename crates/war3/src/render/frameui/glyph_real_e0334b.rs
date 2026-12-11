//! 真字体度量链与 `GlyphTable` 三元组适配器（E-0334 增补契约 C12；2026-12-06
//! M-TEXT-3 纯消费写码窗，零新取证）。
//!
//! 权威面＝`docs/evidence/e0334.md`「增补（M-TEXT-EV2）」D 节与摘要
//! `evidence/summaries/e0334b-menu-text-ev2-emu.txt` E 节（E1–E4 真字节向量
//! ＋静态字节门）：
//!
//! - **度量链 `FUN_6f0e1200`**（真体窗 0x6f0e1282..0x6f0e137a）：
//!   `+0xa4`＝trunc(半元取整(max(请求 `+0x1bc`, 2.0/`DAT_6fbbd358`))) 钳 ≤32
//!   （半元取整＝`FUN_6f0d0310` 形 `trunc(x×Y ± 0.5)`，截断＝`FUN_6f7712e0`；
//!   站 0x6f0e128e）；**`+0xa8`＝`+0xa4`，斜体位（`+0x1b8` 位 0）且 >2 时
//!   −2**（站 0x6f0e1287 门）；**`+0x1b0`＝`+0xa4` 直拷**（站 0x6f0e133c
//!   `89 97 B0 01 00 00`——E-0224 互证节落定）；**`+0x1b4`＝trunc(ascender/
//!   (ascender+|descender|)×`+0xa4`＋0.5)**（movsx word [face+0x46]/[face+0x48]
//!   ＋`FUN_6f0d0430` 符号链——e0236 勘误注记逐位复核）；**`+0x1c4`＝
//!   x_ppem(word[size+0xc]) ÷ unitsPerEm(word[face+0x44])**（站 0x6f0e136d
//!   `F3 0F 11 8F C4 01 00 00`；ppem 写站＝`FUN_6f7c3d30` FT_Request_Size 形）。
//!   `+0x1c0`＝请求原值存储（floor 门只进 `+0xa4` 计算前的 xmm0——E 节末行）。
//! - **字形条目生成站 `FUN_6f0d9360`**（站 0x6f0d9424/0x6f0d9453）：
//!   `+0x28`＝取整宽 int（`FT_Bitmap.width`）、`+0x30`＝同值（`+0x1b8` bit0
//!   →+2；mask 0x1，站 0x6f0d942a——FONT-EV4 站钉勘正旧「位 1」标签）、
//!   `+0x34`＝**advance f32**（`(float)(int)[slot+0x40]×1/64` 26.6 整型转
//!   像素；slot 标准尾序 slot+0x40=advance.x／0x44=advance.y／0x48=format／
//!   0x4c=bitmap——FONT-EV4 三重锚定谳，勘正旧「原宽 f32」标签；见
//!   e0334.md FONT-EV4 裁决登记节）。
//! - **kern 原始单位＝字体单位**（未决⑤闭）：对步进缺项路 0x6f0d775a
//!   `call FUN_6f7c1ac0(mode=2)`＝驱动级 get_kerning 原始值（mode 2 在
//!   `FUN_6f7c2630` 缩放与 `(x+0x20)&~0x3F` 舍入〔mode 0 形〕之前直返）；
//!   kern 门＝face[+8]&0x40；引擎 `cmovs` 只取负值后 ×`+0x1c4`（sc）换算
//!   像素——e0334 合成 (kern −64, sc 1/64)＝−1px 与此一致。
//! - **三元组语义**＝`(取整宽, advance)＝GLYPHBITMAPDATA +0x28/+0x34（像素）`
//!   ——C12 读法按 FONT-EV4 勘正，旧「(取整宽, 原宽)」标签作废；
//!   `kern＝驱动级原始值（字体单位）×[CGxFont+0x1c4]`。
//!
//! 产品栅格通道供给现状（[`crate::font::raster`]，只读盘点）：`GlyphEntry`
//! `.width`＝FT slot bitmap.width＝`+0x28` **同源**；**advance `+0x34`**
//! （换算式 FONT-EV4 已闭＝`(float)(int)[slot+0x40]×1/64`，产品栅格通道不
//! 产出 slot advance 面）与 **kern 原始值**（`FUN_6f7c1ac0` 驱动级分派）
//! 产品通道不产出——适配器取**显式输入**供给，不猜值、不冒充真字体度量；
//! 所需输入/输出接线点登记见消费注记（e0334.md 消费注记二＋FONT-EV4 裁决
//! 登记节）。

use super::fit_e0334::{scale_s, GlyphTable};

/// 度量链输入（`FUN_6f0e1200` 的 face/size 字段面显式输入）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MetricChainInput {
    /// 请求高（`+0x1bc`；UI 域 y 单位——半元取整原语内乘 Y）。
    pub request: f32,
    /// 视口高 Y（`DAT_6fbbd358`；int32 读形 cvtdq2ps——坑实录 §3）。
    pub y: f32,
    /// 斜体/OUTLINE 位（`+0x1b8` 位 0；站 0x6f0e1287 门）。
    pub outline: bool,
    /// x_ppem（word[size+0xc]；`FUN_6f7c3d30` 写站出参）。
    pub x_ppem: u16,
    /// unitsPerEm（word[face+0x44]）。
    pub units_per_em: u16,
    /// ascender（word[face+0x46]；movsx 有符号）。
    pub ascender: i16,
    /// descender（word[face+0x48]；movsx 有符号，常负）。
    pub descender: i16,
}

/// 度量链输出（`FUN_6f0e1200` 写站字段面；`+0x1c0` 请求原值存储不入核——
/// floor 门只进 `+0xa4` 计算前 xmm0，E 节末行）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MetricChain {
    /// `+0xa4`＝像素高（cap 32）。
    pub a4: i32,
    /// `+0xa8`＝OUTLINE 面高（斜体位且 >2 时 a4−2，否则 =a4）。
    pub a8: i32,
    /// `+0x1b0`＝a4 直拷（站 0x6f0e133c）。
    pub b0: i32,
    /// `+0x1b4`＝ascender 占比×a4 半元取整（站 0x6f0e1336）。
    pub b4: i32,
    /// `+0x1c4`＝x_ppem÷unitsPerEm（站 0x6f0e136d；sc——kern/条目宽换算因子）。
    pub sc: f32,
}

/// 字号链上限（0x20＝32；站 0x6f0e128e 前钳）。
pub const METRIC_CHAIN_HEIGHT_CAP: i32 = 32;

/// 度量链真体（E1–E4 逐位：0.012@600→7；0.022→13、b4=10；sc=13/1000 位级
/// 0x3c54fdf4；斜体 a8=a4−2；48px→cap 32）。face 加和/除按 SSE f32 逐指令
/// （addss/divss 在档 e0236⑤ 汇编窗）；半元项＋0.5＝`FUN_6f0d0430`×0.5f
/// x87 通道、截断＝`FUN_6f7712e0`。除零域（unitsPerEm=0→sc=inf）＝真体
/// divss 语义透传，不钳（定义域外注记）。
pub fn metric_chain_e0334b(inp: &MetricChainInput) -> MetricChain {
    // +0xa4＝trunc(半元取整(max(请求, 2.0/Y)))，钳 ≤32（floor 门只进此计算）。
    let floor_req = if inp.request > 2.0 / inp.y {
        inp.request
    } else {
        2.0 / inp.y
    };
    let a4 = {
        let rounded = scale_s(false, floor_req, inp.y); // trunc(y×h ± 0.5)
        (rounded as i32).min(METRIC_CHAIN_HEIGHT_CAP)
    };
    // +0xa8＝+0xa4（斜体位 0 且 >2 时 −2）。
    let a8 = if inp.outline && a4 > 2 { a4 - 2 } else { a4 };
    // +0x1b0＝+0xa4 直拷（站 0x6f0e133c）。
    let b0 = a4;
    // +0x1b4＝trunc(asc/(asc+|desc|)×a4＋0.5)（movsx word×2＋ANDPD 绝对值
    // ＋addss＋divss——正域恒 +0.5，FUN_6f0d0430 符号链）。
    let asc = inp.ascender as f32;
    let desc_abs = (inp.descender as i32).unsigned_abs() as f32;
    let ratio = asc / (desc_abs + asc);
    let b4 = (ratio * a4 as f32 + 0.5) as i32;
    // +0x1c4＝x_ppem÷unitsPerEm（movzx word×2→cvtsi→divss；站 0x6f0e136d）。
    let sc = f32::from(inp.x_ppem) / f32::from(inp.units_per_em);
    MetricChain { a4, a8, b0, b4, sc }
}

/// 字形条目生成站（`FUN_6f0d9360` 存储站 0x6f0d9424/0x6f0d9453 转录）：
/// 返回 `(+0x28 取整宽, +0x30, +0x34 advance f32)`——`+0x30`＝`+0x28` 同值、
/// `+0x1b8` bit0（mask 0x1，站 0x6f0d942a）→ +2（FONT-EV4 站钉勘正：旧
/// 「位 1」mask 0x2 读法作废；位图组 `+0x3c/+0x40/+0x44` 出参面不入核
/// ——`FUN_6f0e2b10` 出参图谱 FONT-EV4 已闭）。静态字节面证据、无独立
/// 执行台向量。
pub fn glyph_entry_store_e0334b(rounded_w: i32, advance: f32, flags: u32) -> (i32, i32, f32) {
    let w30 = if flags & 0x1 != 0 {
        rounded_w + 2
    } else {
        rounded_w
    };
    (rounded_w, w30, advance)
}

/// 真字体三元组适配器（C12；[`GlyphTable`] 的真字体面）。
///
/// 契约对位（[`super::fit_e0334`] 消费序）：
/// - `entry` → GLYPHBITMAPDATA 条目 `(取整宽 +0x28, advance +0x34)`（像素；
///   f32 半语义＝advance.x，FONT-EV4 勘正旧「原宽」标签）；
///   `None`＝无条目或位图数据指针 0（不计宽、不计数、不成为前字——e0334
///   F9 `ZAZ` 支同判）；
/// - `kern` → 驱动级 get_kerning **原始值（字体单位；mode 2）**——**只取负**
///   门与 ×sc（`[CGxFont+0x1c4]`）都在 [`super::fit_e0334::pair_step`] 内
///   施加（trait 契约＝返原值），本适配器不重复换算。
///
/// 供给现状（登记，不猜值）：取整宽可由产品栅格通道同源供给
/// （`crate::font::raster::GlyphEntry::width`＝FT slot bitmap.width＝`+0x28`
/// 源）；advance 与 kern 原始值须显式输入（advance 换算式 FONT-EV4 已闭＝
/// `(float)(int)[slot+0x40]×1/64`，产品栅格通道不产出 slot advance 面；
/// 驱动级 kern 分派 `FUN_6f7c1ac0` 通道同理不产出）。
pub struct RealGlyphTable<'a> {
    /// GLYPHBITMAPDATA 条目供给（像素域；`None`＝无条目）。
    pub entries: &'a dyn Fn(u32) -> Option<(u32, f32)>,
    /// kern 原始值供给（字体单位；门闭/无对 → 0.0）。
    pub kern_units: &'a dyn Fn(u32, u32) -> f32,
}

impl GlyphTable for RealGlyphTable<'_> {
    fn entry(&self, ch: u32) -> Option<(u32, f32)> {
        (self.entries)(ch)
    }
    fn kern(&self, prev: u32, cur: u32) -> f32 {
        (self.kern_units)(prev, cur)
    }
}
