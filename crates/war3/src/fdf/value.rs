//! FDF 值文法层第一刀——四模板块 case 表 × 枚举映射 × 锚点槽表 × SetPoint/颜色文法
//! （E-0085 值语义第二刀的第一产品化切片，`fdf::value`）。
//!
//! 证据链：
//! - **E-0085**（221/221 断言）：值读取五族（`fcf0` 语句值读取原语 / `f8b0` ReadFloat
//!   0x101 直采·0x100 整转浮 / `f9c0` ReadString 0x102 / `f860` ExpectToken /
//!   `f950` ReadRaw 无型）；四语句块文法（b2c0 Texture / b770 Font-Text /
//!   c990 Sprite / c640 Layer 同构骨架：读名→INHERITS 0x18a→'{'→循环至'}'、值间
//!   0x2c 逗号、缺省 case「unknown keyword in context」警告）；颜色文法
//!   `R,G,B[,A]`（3×ReadFloat + 探测非','才消费第 4 值、A 缺省 1.0、逐字节
//!   `(((r<<8|g)<<8|b)<<8|a)` 包 dword）；锚点=线性扫 `DAT_6fb660ac[0..9)`
//!   （`FUN_6f0729c0`，未中 -1→「expected anchor point」）；SetPoint 节点
//!   {x@+0,y@+4,anchorFrom@+8,anchorTo@+c}+名句柄（`FUN_6f073540`+`FUN_6f051310`），
//!   双锚 −1 整条丢弃；AlphaMode `DISABLE`=0/`ALPHAKEY`=1/`BLEND`=2/`DAT_6f958078`
//!   名=3；JustH token 0x178/0x179/0x17a→1/2/4、JustV 0x175/0x176/0x177→8/0x10/0x20；
//!   Layer INT 0..4 | BACKGROUND=0/ARTWORK=2/ARTWORK_OVERLAY=3/HIGHLIGHT=4。
//! - **E-0085 raw（b770 case 0x1b8 逐行）**：SetPoint 五值文法钉死——
//!   `锚token→29c0 槽扫, "帧名"(≤0x40), 锚token, x=f8b0, y=f8b0`，值间 5 个逗号
//!   期望，双锚有效才建节点。摘要「数值,锚,帧名,数值,锚,x,y」七项系 Ghidra 把
//!   (fcf0 读 token + 29c0 槽扫) 展开成两行的读数伪影；AST 侧 E-0023 语料注记
//!   「SetPoint 五值形态」独立互证。
//! - **本窗预探针**（冻结档直读，已编入测试断言）：`DAT_6f958078` = **内联串
//!   "ADD"**（AlphaMode 第 4 名）；锚点表 9 格 = `[0x1bf,0x1bd,0x1be,0x1c0,0x1bc,
//!   0x1c1,0x1ba,0x1b9,0x1bb]` = TOPRIGHT/TOP/TOPLEFT/LEFT/CENTER/RIGHT/
//!   BOTTOMLEFT/BOTTOM/BOTTOMRIGHT 九宫格槽序（E-0086 锚 token 名表互译）。
//!   同址复判：E-0050H「施加分发表终哨 0x1bf」实为锚点表首格（E-0085 ANCHOR
//!   消费方定案，字节事实不变、表角色解释精化）。
//! - **E-0091/E-0086/E-0079**：值文本→token 分型与关键字名回环走 [`Dfa`] + 字典。
//!
//! **未证处不实现**（E-0085 未决，本模块如实留开）：
//! - float→byte 钳位 helper（`FUN_6f7712e0`，残项②）——[`pack_argb`] 只按字节
//!   入参转录包式，不提供浮点转字节；
//! - RD_RAW 终局 `FUN_6f07f910`（残项①）——[`Grammar::Raw`] 只做值存在性形状；
//! - INHERITS 模板名作用域迭代器逐层方向（f050/dc50/eed0）——apply 对齐留后刀；
//! - 块内 scope 引用（0x1dc/0x1dd）的对象语义（查表/新对象分工）——只登记
//!   语句 token 闭集。

use crate::fdf::dfa::Dfa;
use crate::fdf::Value;
use crate::pe::PeImage;

/// 锚点槽表 VA（`DAT_6fb660ac`，E-0085 ANCHOR 族扫描表；[0]=0x1bf 与 E-0050H
/// 记「施加分发表终哨」同址——该格实为锚点表首格）。
pub const ANCHOR_TABLE_VA: u32 = 0x6fb6_60ac;
/// AlphaMode 第 4 名内联串 VA（`DAT_6f958078`，E-0085；实测 "ADD"）。
pub const ALPHA_MODE_ADD_VA: u32 = 0x6f95_8078;

/// 锚点槽表项数（E-0085 `[0..9)`）。
pub const ANCHOR_SLOTS: usize = 9;

/// 值文本（三种字面共通）。
fn value_text(v: &Value) -> &str {
    match v {
        Value::Str(s) | Value::Num(s) | Value::Ident(s) => s,
    }
}

/// 从冻结 Game.dll 装载值文法层的机读锚（锚点槽表 + AlphaMode 第 4 名）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ValueFaces {
    /// 锚点槽表：槽位 → anchor 关键字 token（九宫格序 TL/T/TR/L/C/R/BL/B/BR——
    /// 名-token 绑定按 E-0079 对 E-0086 的勘误：TOPLEFT=0x1bf、TOPRIGHT=0x1be，
    /// 本窗 DFA 实测复现该勘误）。
    pub anchors: [u32; ANCHOR_SLOTS],
    /// AlphaMode 第 4 名（内联串，实测 "ADD"）。
    pub alpha_mode_add: String,
}

/// 装载错误。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FacesError {
    /// VA 不在文件后备区。
    VaUnavailable(u32),
}

impl ValueFaces {
    /// 从冻结 PE 装载（表内容按 E-0085 raw 消费方语义读取）。
    pub fn from_pe(pe: &PeImage) -> Result<ValueFaces, FacesError> {
        let mut anchors = [0u32; ANCHOR_SLOTS];
        for (i, slot) in anchors.iter_mut().enumerate() {
            let rva = pe.va_to_rva(ANCHOR_TABLE_VA + (i as u32) * 4);
            *slot = pe
                .read_u32(rva.ok_or(FacesError::VaUnavailable(ANCHOR_TABLE_VA))?)
                .ok_or(FacesError::VaUnavailable(ANCHOR_TABLE_VA))?;
        }
        let add_rva = pe
            .va_to_rva(ALPHA_MODE_ADD_VA)
            .ok_or(FacesError::VaUnavailable(ALPHA_MODE_ADD_VA))?;
        let add = pe
            .cstr(add_rva, 16)
            .ok_or(FacesError::VaUnavailable(ALPHA_MODE_ADD_VA))?;
        Ok(ValueFaces {
            anchors,
            alpha_mode_add: add.to_string(),
        })
    }

    /// 锚点 token → 槽位（`FUN_6f0729c0` 线性扫转录：0..9 首个命中；未中 `None`
    /// 对应原文 -1 →「expected anchor point」错误面）。
    pub fn anchor_slot(&self, token: u32) -> Option<usize> {
        self.anchors.iter().position(|&t| t == token)
    }

    /// AlphaMode 名 → 值（`DISABLE`=0/`ALPHAKEY`=1/`BLEND`=2/第 4 名=3）。
    pub fn alpha_mode(&self, name: &str) -> Option<u32> {
        match name {
            "DISABLE" => Some(0),
            "ALPHAKEY" => Some(1),
            "BLEND" => Some(2),
            n if n == self.alpha_mode_add => Some(3),
            _ => None,
        }
    }
}

/// Layer 名常量 → 值（E-0085 c640：BACKGROUND=0/ARTWORK=2/ARTWORK_OVERLAY=3/
/// HIGHLIGHT=4；INT 形走 [`layer_int`]）。
pub fn layer_named(name: &str) -> Option<i32> {
    match name {
        "BACKGROUND" => Some(0),
        "ARTWORK" => Some(2),
        "ARTWORK_OVERLAY" => Some(3),
        "HIGHLIGHT" => Some(4),
        _ => None,
    }
}

/// Layer INT 形合法域（0..4；超域原文警告「layer must be in the range of 0 to 4」）。
pub fn layer_int(v: i32) -> Option<i32> {
    (0..=4).contains(&v).then_some(v)
}

/// JustH 枚举（token→值，E-0085 b770 case 0x170）。
pub fn just_h(token: u32) -> Option<u32> {
    match token {
        0x178 => Some(1),
        0x179 => Some(2),
        0x17A => Some(4),
        _ => None,
    }
}

/// JustV 枚举（token→值，E-0085 b770 case 0x171）。
pub fn just_v(token: u32) -> Option<u32> {
    match token {
        0x175 => Some(8),
        0x176 => Some(0x10),
        0x177 => Some(0x20),
        _ => None,
    }
}

/// 值分型（`fcf0`/`f8b0`/`f9c0` 的 token 面）：0x100 整 / 0x101 浮 / 0x102 串 /
/// 其他关键字 token。Num/Ident 文本经 [`Dfa`] 分型；Str 值即 0x102。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ValKind {
    /// token 0x100（strtol 整数路径）。
    Int,
    /// token 0x101（浮点直采）。
    Float,
    /// token 0x102（串）。
    Str,
    /// 关键字 token（锚点/枚举名等）。
    Token(u32),
}

/// 值文本 → 分型。返回 `None`：DFA 不可达文本（语料外形状）。
pub fn classify(dfa: &Dfa, v: &Value) -> Option<ValKind> {
    match v {
        Value::Str(_) => Some(ValKind::Str),
        Value::Num(text) => {
            let m = dfa.walk(text.as_bytes())?;
            match crate::fdf::dfa::token_of_class(m.matched_class(), text.as_bytes()[0]) {
                Some(0x100) => Some(ValKind::Int),
                Some(0x101) => Some(ValKind::Float),
                _ => None,
            }
        }
        Value::Ident(text) => {
            let m = dfa.walk(text.as_bytes())?;
            match crate::fdf::dfa::token_of_class(m.matched_class(), text.as_bytes()[0]) {
                Some(0x100) | Some(0x101) | Some(0x102) => None,
                Some(tok) => Some(ValKind::Token(tok)),
                None => None,
            }
        }
    }
}

/// 数值字面 → f64（AST 级文本解释；原版 strtol/Ordinal_574 换算体未转录，
/// 此处按十进制/浮点字面取值）。语料浮点带 C 形 `f` 后缀（如 `0.002f`，AST
/// 侧 E-0023 词法并入单一 Num token、原版 DFA 类 8 全串消费——本窗 DFA 实测），
/// 按原版 strtof 语义后缀不入值：先整串解析，失败且尾字符为 `f`/`F` 时剥离重试。
/// 后缀剥离是本窗 AST 级口径，非 Ordinal_574 转录——该体仍为 E-0085 未决②。
pub fn value_float(v: &Value) -> Option<f64> {
    let Value::Num(text) = v else { return None };
    if let Ok(f) = text.parse::<f64>() {
        return Some(f);
    }
    match text.as_bytes().last() {
        Some(b'f') | Some(b'F') => text[..text.len() - 1].parse::<f64>().ok(),
        _ => None,
    }
}

/// ARGB 包式（E-0085 颜色文法字节布局转录：`(((r<<8|g)<<8|b)<<8|a)`）。
/// **字节入参**——float→byte 钳位 helper（FUN_6f7712e0）体未证，不提供浮点转换。
pub fn pack_argb(r: u8, g: u8, b: u8, a: u8) -> u32 {
    ((((r as u32) << 8) | g as u32) << 8 | b as u32) << 8 | a as u32
}

/// 颜色值（`R,G,B[,A]`，A 缺省 1.0；float→byte 未证，保留浮点域）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ColorValue {
    pub r: f64,
    pub g: f64,
    pub b: f64,
    pub a: f64,
}

/// 值文法解析错误（错误面命名对应 E-0085 错误族）。
#[derive(Debug, Clone, PartialEq)]
pub enum ValueError {
    /// 类型不符（faa0 面「Expected type, but found token」的 AST 形）。
    TypeMismatch { index: usize },
    /// 锚点名不在槽表（29c0 -1 面「expected anchor point」）。
    AnchorExpected { index: usize, text: String },
    /// 值数不符文法段数（AST 层计数）。
    Arity { expected: &'static str, got: usize },
}

/// 颜色文法（`R,G,B[,A]`）：3×ReadFloat + 可选第 4 值；A 缺省 1.0。
pub fn parse_color(dfa: &Dfa, vals: &[Value]) -> Result<ColorValue, ValueError> {
    if !(3..=4).contains(&vals.len()) {
        return Err(ValueError::Arity {
            expected: "R,G,B[,A]",
            got: vals.len(),
        });
    }
    let mut f = [0f64; 4];
    for (i, item) in f.iter_mut().enumerate().take(3) {
        match classify(dfa, &vals[i]) {
            Some(ValKind::Int) | Some(ValKind::Float) => {
                *item = value_float(&vals[i]).ok_or(ValueError::TypeMismatch { index: i })?;
            }
            _ => return Err(ValueError::TypeMismatch { index: i }),
        }
    }
    f[3] = match vals.len() {
        4 => match classify(dfa, &vals[3]) {
            Some(ValKind::Int) | Some(ValKind::Float) => {
                value_float(&vals[3]).ok_or(ValueError::TypeMismatch { index: 3 })?
            }
            _ => return Err(ValueError::TypeMismatch { index: 3 }),
        },
        _ => 1.0,
    };
    Ok(ColorValue {
        r: f[0],
        g: f[1],
        b: f[2],
        a: f[3],
    })
}

/// SetPoint 节点（E-0085 b770 case 0x1b8 五值文法）。
#[derive(Debug, Clone, PartialEq)]
pub struct SetPointNode {
    /// x（f8b0 第 1 读）。
    pub x: f64,
    /// y（f8b0 第 2 读）。
    pub y: f64,
    /// 锚 from 槽位（锚点表 0..9）。
    pub anchor_from: usize,
    /// 锚 to 槽位。
    pub anchor_to: usize,
    /// 帧名（≤0x40，原文 Ordinal_501 拷 64B）。
    pub name: String,
}

/// SetPoint 五值文法：`锚, "帧名", 锚, x, y`（值间逗号期望由 AST 值列表承载；
/// 原文按序 5 次 f860(0x2c)）。锚 token 不在槽表 → [`ValueError::AnchorExpected`]；
/// 双锚有效返回节点（原文双锚 −1 丢弃、单锚报错不建节点——AST 层以 Err 表达）。
pub fn parse_setpoint(
    dfa: &Dfa,
    faces: &ValueFaces,
    vals: &[Value],
) -> Result<SetPointNode, ValueError> {
    if vals.len() != 5 {
        return Err(ValueError::Arity {
            expected: "anchor,name,anchor,x,y",
            got: vals.len(),
        });
    }
    let anchor_of = |i: usize| -> Result<usize, ValueError> {
        match classify(dfa, &vals[i]) {
            Some(ValKind::Token(tok)) => faces.anchor_slot(tok).ok_or({
                ValueError::AnchorExpected {
                    index: i,
                    text: value_text(&vals[i]).to_string(),
                }
            }),
            _ => Err(ValueError::AnchorExpected {
                index: i,
                text: value_text(&vals[i]).to_string(),
            }),
        }
    };
    let anchor_from = anchor_of(0)?;
    match classify(dfa, &vals[1]) {
        Some(ValKind::Str) => {}
        _ => return Err(ValueError::TypeMismatch { index: 1 }),
    }
    let anchor_to = anchor_of(2)?;
    let x = match classify(dfa, &vals[3]) {
        Some(ValKind::Int) | Some(ValKind::Float) => {
            value_float(&vals[3]).ok_or(ValueError::TypeMismatch { index: 3 })?
        }
        _ => return Err(ValueError::TypeMismatch { index: 3 }),
    };
    let y = match classify(dfa, &vals[4]) {
        Some(ValKind::Int) | Some(ValKind::Float) => {
            value_float(&vals[4]).ok_or(ValueError::TypeMismatch { index: 4 })?
        }
        _ => return Err(ValueError::TypeMismatch { index: 4 }),
    };
    Ok(SetPointNode {
        x,
        y,
        anchor_from,
        anchor_to,
        name: value_text(&vals[1]).to_string(),
    })
}

/// 块内属性文法（E-0085 四块体逐 case；`Flag`=无值旗标，`Raw`=无型约束读取）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Grammar {
    /// 单浮点（0x100/0x101）。
    Float,
    /// 单串（0x102）。
    Str,
    /// `R,G,B[,A]`。
    Color,
    /// 两浮点。
    Floats2,
    /// 四浮点。
    Floats4,
    /// SetPoint 五值。
    SetPoint,
    /// AlphaMode 枚举名。
    AlphaMode,
    /// JustH 枚举 token。
    JustH,
    /// JustV 枚举 token。
    JustV,
    /// 无值旗标（+offset 置位）。
    Flag,
    /// 串+height 浮点（Font 条目）。
    Font,
    /// 锚 token+两浮点（c990 0x11e，语料名 Anchor；raw 逐行：fcf0+8c00 锚扫
    /// →槽位 +0x7c、f8b0→+0x74/+0x78——E-0085 摘要「相机+2f/+0x2f」标签
    /// 与 raw 不符，本刀按 raw 转录并登记消费勘误）。
    AnchorSpec,
    /// 角旗串（82e90 校验体语义未证，形状=单串）。
    CornerFlags,
    /// 无型约束读取（RD_RAW；终局体未证，只验值存在）。
    Raw,
    /// Layer 值（INT 0..4 | 名常量）。
    LayerValue,
    /// 块内 scope 引用串（对象语义未证，形状=单串）。
    ScopeRef,
}

/// Texture 模板块 case 表（b2c0；token→文法）。
pub const BLOCK_TEX_CASES: &[(u32, Grammar)] = &[
    (0x121, Grammar::Str),         // 背景串
    (0x122, Grammar::Flag),        // tile → +0x2c=1
    (0x123, Grammar::Floats4),     // insets → +0x38..+0x44
    (0x125, Grammar::CornerFlags), // 角旗串 → 82e90 校验 → +0x28
    (0x126, Grammar::Float),       // size → +0x30
    (0x127, Grammar::Float),       // size → +0x34
    (0x12E, Grammar::Str),         // 边串（+0x28 未设 → 0xff 特例）
];

/// Font/Text 模板块 case 表（b770）。
pub const BLOCK_FONT_CASES: &[(u32, Grammar)] = &[
    (0x16B, Grammar::Font),     // Font 串+height（缺名「font name needed!」）
    (0x16C, Grammar::Color),    // FontColor → +0x4c
    (0x170, Grammar::JustH),    // JustH → +0x5c
    (0x171, Grammar::JustV),    // JustV → +0x60
    (0x172, Grammar::Floats2),  // JustOffset → def+0x1e0/+0x1e4（token 0x172 支，E-0339 勘正）
    (0x173, Grammar::Color),    // ShadowColor → +0x50
    (0x174, Grammar::Floats2),  // ShadowOffset → def+0x1d8/+0x1dc（token 0x174 支，E-0339 勘正）
    (0x180, Grammar::Float),    // Height → +0x70
    (0x1B8, Grammar::SetPoint), // SetPoint 五值
    (0x1D8, Grammar::Str),      // Text（缺名「no text specified!」）
    (0x1D9, Grammar::Raw),      // TextLength（RD_RAW）
    (0x1E0, Grammar::Float),    // Width → +0x6c
];

/// Sprite/StatusBar 模板块 case 表（c990）。
pub const BLOCK_SPRITE_CASES: &[(u32, Grammar)] = &[
    (0x11D, Grammar::AlphaMode),  // AlphaMode → +0x38
    (0x11E, Grammar::AnchorSpec), // 语料名 Anchor；锚, x, y → +0x7c/+0x74/+0x78
    (0x144, Grammar::Color),      // 颜色 → +0x34
    (0x163, Grammar::Str),        // 文件串
    (0x180, Grammar::Float),      // Height → +0x40
    (0x1B8, Grammar::SetPoint),   // SetPoint 五值
    (0x1DA, Grammar::Floats4),    // 4f → +0x48/+0x50/+0x44/+0x4c
    (0x1E0, Grammar::Float),      // Width → +0x3c
];

/// Layer 块内语句 token 闭集（c640：0x119 Texture/0x11a String 复用属性处理器、
/// 0x1dc/0x1dd scope 引用）。
pub const BLOCK_LAYER_STATEMENTS: &[u32] = &[0x119, 0x11A, 0x1DC, 0x1DD];

/// 查块 case 表。
pub fn block_case(table: &[(u32, Grammar)], token: u32) -> Option<Grammar> {
    table.iter().find(|(t, _)| *t == token).map(|(_, g)| *g)
}
