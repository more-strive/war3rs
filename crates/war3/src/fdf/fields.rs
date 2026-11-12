//! fdf::fields —— FDF 值语义**写侧**产品化：值→帧对象字段应用面
//! （E-0085 事实④ + E-0100 事实②）。
//!
//! 值语义三刀的分层：
//! - [`super::value`]（E-0097）：值文法层——值文本→类型化值（颜色四元组
//!   [`ColorValue`]/SetPoint 节点/锚点槽位/枚举映射）；
//! - 本模块（E-0085 事实④ / E-0100 事实②）：写侧——类型化值→帧对象（IFD）字段的
//!   契约常量与纯模型：三套位掩码 setter 面 + 其余小对象旗标面
//!   （[`MASK_FACES`]/[`MASK_SETTERS`]）、RCString 句柄族三态
//!   （[`RcPool`]/[`str_setter_apply`]）、float→byte 钳位（[`float_to_byte_crt`]，
//!   FUN_6f7712e0 CRT 转换体语义）与颜色四元组→ARGB dword 消费
//!   （[`color_argb_dword`]）；
//! - [`super::apply`]（E-0088）：INHERITS 施加（模板态→宿主态的整行拷贝消费方，
//!   E-0053 施加函数体 33 槽 + E-0027 施加链）。
//!
//! 证据链：
//! - **E-0085 事实④**（152 体 setter 逐体分类表 §四）：Backdrop 面 `+0x50`
//!   旗标 {1,2,4,8} + 值域 `+0x84..+0x9c`；FontString/TextFrame 面 `+0x190`
//!   位掩码 {1,2,4,8,0x10,0x20,0x40,0x80,0x100} + 值域 `+0x194..+0x1f8`
//!   （FontHeight 单值/三组颜色四元组/JustOffset/ShadowOffset/串 intern/FontFlags
//!   ——TextFrameHandlers.cpp tag）；EditBox 面（EditBoxHandlers.cpp tag）同掩码
//!   复用；其余小对象面 +0x104/+0x110/+0x114/+0x11c/+0x1ac/+0x1b0/+0x1b8/+0x21c
//!   各旗标掩码（152 行表 mask 标记列逐体转录，含 MENU/POPUPMENU/LISTBUTTON 自有
//!   旗标字）。串 setter 三态=守卫直赋（STRSET×21）/先清后赋（STRSET_CLEAR×15）/
//!   赋值+位旗标（STRSET_FLAG×5），全部经 FUN_6f051310 引用计数句柄赋值本体
//!   （释旧[对象 +8 经 vtable[+8]]→查/建计数节点[节点 +0x4 递增]→挂新句柄）。
//! - **E-0100 事实②**：FUN_6f7712e0 = CRT 风格 float→int64 转换体（0x433 魔数、
//!   向零取整；NaN/溢出路径走 FUN_6f77147d）——ARGB 包式字节 = C 强转截断语义。
//! - **E-0085 事实②**：颜色文法 `R,G,B[,A]`、A 缺省 1.0、逐字节
//!   `(((r<<8|g)<<8|b)<<8|a)` 包 dword——文法层 [`super::value::parse_color`]
//!   产出 [`ColorValue`]（A 缺省在文法层补 1.0），本模块消费为单槽 ARGB dword。
//!
//! 面→型归属：[`MaskFace::type_name`] 按 E-0085 §五「处理器→被调联表」的属性
//! bit 列（bit↔类型注册槽位同一性，E-0052 事实③/E-0066；`ATTR_ENTRIES` 静态表）。
//!
//! 未证不实现（doc 注记）：
//! - DAT_6fbb9aa8 短表运行时填充方（E-0100 留开）；
//! - 运行时行为（对象构造、vtable 释旧真实调用、计数节点分配——以纯数据模型表达）；
//! - MASK_SET4 四值槽的值编码（4 dword 为处理器四实参直存，实参语义未逐体取证，
//!   本模块按 `u32` 直存不做解释）；
//! - STRSET 族空串守卫命中后的空值落点（是否清句柄）未逐体取证——模型以
//!   「空串不落新值」表达，先清后赋态的先清步独立保留；
//! - MENU 面 `|=3` 组合位（0x6f08c0f0）的逐属性归属（MenuItemHeight/
//!   MenuFontHeight/MenuBorder 三名共体 0x6f08bcf0，三名→三 setter 的对应序
//!   未在 E-0085 表内单列）。

use super::value::{pack_argb, ColorValue};
use std::collections::BTreeMap;

/// RCString 句柄赋值本体 VA（FUN_6f051310，E-0085 §四 RCASSIGN 行）。
pub const RC_ASSIGN_VA: u32 = 0x6f05_1310;
/// CRT float→int64 转换体 VA（FUN_6f7712e0，E-0100 事实②）。
pub const FLOAT_TO_I64_VA: u32 = 0x6f77_12e0;
/// CRT 精度回退路径 VA（FUN_6f77147d——NaN/溢出路径，E-0100 事实②）。
pub const FLOAT_FALLBACK_VA: u32 = 0x6f77_147d;
/// CRT 魔数包表 VA（`movd xmm5,[0x6fa5ab10]` 载入 `{0x433,0x43f}` 双 dword——
/// 0x433=2^51 魔数即 E-0100「0x433 魔数」在档字节）。
pub const CRT_MAGIC_PACK_VA: u32 = 0x6fa5_ab10;

// ---------------------------------------------------------------------------
// 一、位掩码 setter 契约常量（E-0085 事实④三套面 + 152 行表 mask 标记列全量）。
// ---------------------------------------------------------------------------

/// 一个位掩码 setter 面：同型帧对象上共用一个旗标 dword 的一组 setter。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MaskFace {
    /// 面名（E-0085 事实④命名 + 小对象面按型命名）。
    pub name: &'static str,
    /// 归属帧型（IFD 对象型；面→型按 E-0085 §五处理器→被调联表 bit 列）。
    pub type_name: &'static str,
    /// 旗标 dword 偏移（setter 的 `|=` 目标）。
    pub flag_off: u32,
    /// 该面出现的置位位全集（自 152 行表转录；MENU 含组合位 3）。
    pub mask_bits: &'static [u32],
}

/// 位掩码 setter 面全集（17 面；E-0085 事实④三套主面 + 其余小对象旗标面）。
///
/// 三套主面（事实④原文）：Backdrop（FRAME `+0x50`）、FontString/TextFrame
/// （TEXT `+0x190`，TextFrameHandlers.cpp tag）、EditBox（EDITBOX `+0x190`，
/// EditBoxHandlers.cpp tag，同掩码复用）。其余为 152 行表 mask 标记列归并出的
/// 小对象旗标面（MENU/POPUPMENU/LISTBUTTON 的 `+0x190`/`+0x194` 自有旗标字
/// 一并转录）。
pub const MASK_FACES: &[MaskFace] = &[
    // —— 三套主面 ——
    MaskFace {
        name: "Backdrop",
        type_name: "FRAME",
        flag_off: 0x50,
        mask_bits: &[1, 2, 4, 8],
    },
    MaskFace {
        name: "TextFrame",
        type_name: "TEXT",
        flag_off: 0x190,
        mask_bits: &[1, 2, 4, 8, 0x10, 0x20, 0x40, 0x80, 0x100],
    },
    MaskFace {
        name: "EditBox",
        type_name: "EDITBOX",
        flag_off: 0x190,
        mask_bits: &[1, 2, 4, 8, 0x10, 0x20, 0x40, 0x80],
    },
    // —— 其余小对象旗标面（152 行表 mask 标记列） ——
    MaskFace {
        name: "Message",
        type_name: "MESSAGE",
        flag_off: 0x104,
        mask_bits: &[1, 2],
    },
    MaskFace {
        name: "Highlight",
        type_name: "HIGHLIGHT",
        flag_off: 0x104,
        mask_bits: &[1, 2, 4, 8],
    },
    MaskFace {
        name: "BackdropSize",
        type_name: "BACKDROP",
        flag_off: 0x110,
        mask_bits: &[1, 2],
    },
    MaskFace {
        name: "BackdropFiles",
        type_name: "BACKDROP",
        flag_off: 0x114,
        mask_bits: &[1, 2, 4, 8],
    },
    MaskFace {
        name: "ScrollBar",
        type_name: "SCROLL",
        flag_off: 0x114,
        mask_bits: &[1, 2],
    },
    MaskFace {
        name: "StatusBar",
        type_name: "STATUSBAR",
        flag_off: 0x11c,
        mask_bits: &[1, 4],
    },
    MaskFace {
        name: "Slider",
        type_name: "SLIDER",
        flag_off: 0x1ac,
        mask_bits: &[1, 2, 4, 8],
    },
    MaskFace {
        name: "TextArea",
        type_name: "TEXTAREA",
        flag_off: 0x1b0,
        mask_bits: &[1, 2, 4, 8],
    },
    MaskFace {
        name: "ListBox",
        type_name: "LISTBOX",
        flag_off: 0x1b8,
        mask_bits: &[2, 8],
    },
    MaskFace {
        name: "ChatDisplay",
        type_name: "CHATDISPLAY",
        flag_off: 0x1b8,
        mask_bits: &[1, 2],
    },
    MaskFace {
        name: "Menu",
        type_name: "MENU",
        flag_off: 0x190,
        mask_bits: &[1, 2, 3, 4],
    },
    MaskFace {
        name: "PopupMenu",
        type_name: "POPUPMENU",
        flag_off: 0x190,
        mask_bits: &[1],
    },
    MaskFace {
        name: "ListBoxItem",
        type_name: "LISTBOXITEM",
        flag_off: 0x21c,
        mask_bits: &[1, 2],
    },
    MaskFace {
        name: "ListButton",
        type_name: "LISTBUTTON",
        flag_off: 0x194,
        mask_bits: &[1],
    },
];

/// setter 家族（E-0085 §四家族列；此处只载与位掩码面相关的五种）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SetterKind {
    /// MASK_SET1（×34）：旗标 `|=` + 单值直存。
    MaskSet1,
    /// MASK_SET2（×6）：旗标 `|=` + 双值直存。
    MaskSet2,
    /// MASK_SET4（×11）：旗标 `|=` + 四值直存（值编码未证，按 dword 直存）。
    MaskSet4,
    /// STRSET_FLAG（×5）：RCString 句柄赋值 + 旗标 `|=`（值偏移未全列——
    /// 0x6f075cb0 三参面外，其余四体证据只记旗标位）。
    StrSetFlag,
    /// INTERN（面相关 ×2）：串 intern 落句柄槽（0x6f0820e0 无位；
    /// 0x6f085430 `param!=0` 时条件置位 0x10）。
    Intern,
}

/// 一条位掩码 setter 契约（E-0085 §四 152 行表 mask 标记列逐体转录）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MaskSetter {
    /// setter 函数 VA。
    pub va: u32,
    /// 家族。
    pub kind: SetterKind,
    /// 所属面（[`MASK_FACES`] 的 name）。
    pub face: &'static str,
    /// 置位（0=无位——INTERN 0x6f0820e0；条件位见 [`Self::bit_conditional`]）。
    pub bit: u32,
    /// 条件置位（0x6f085430：`param!=0` 才置位）。
    pub bit_conditional: bool,
    /// 值槽偏移（升序；四元组=四连槽；旗标-only 体为空）。
    pub value_offs: &'static [u32],
    /// 语源（消费该 setter 的属性名 + 处理器，E-0085 §五联表）。
    pub attr: &'static str,
}

/// 位掩码 setter 全集（58 体 = MASK_SET1×34 + MASK_SET2×6 + MASK_SET4×11 +
/// STRSET_FLAG×5 + INTERN×2；按 VA 升序）。
///
/// 三套主面值域锚：Backdrop `+0x84/+0x88/+0x8c&+0x94/+0x9c`；TextFrame
/// `+0x194`(FontHeight)`+0x198..1a4/+0x1a8..1b4/+0x1b8..1c4/+0x1c8..1d4`
/// (三组颜色四元组+一组)`+0x1d8/1dc`(JustOffset)`+0x1e0/1e4`(ShadowOffset)
/// `+0x1e8`(串 intern)`+0x1f4`+0x1f8`(FontFlags)；EditBox `+0x194..+0x1d8`。
pub const MASK_SETTERS: &[MaskSetter] = &[
    // ── Backdrop 面（FRAME +0x50；Alpha/Width/Height/FrameFont） ──
    MaskSetter {
        va: 0x6f07_5b30,
        kind: SetterKind::MaskSet1,
        face: "Backdrop",
        bit: 8,
        bit_conditional: false,
        value_offs: &[0x9c],
        attr: "Alpha（t1 0x6f0740b0）",
    },
    MaskSetter {
        va: 0x6f07_5cb0,
        kind: SetterKind::StrSetFlag,
        face: "Backdrop",
        bit: 4,
        bit_conditional: false,
        value_offs: &[0x8c, 0x94],
        attr: "FrameFont（t1 0x6f074590；三参存储 +0x8c/+0x94）",
    },
    MaskSetter {
        va: 0x6f07_5d00,
        kind: SetterKind::MaskSet1,
        face: "Backdrop",
        bit: 2,
        bit_conditional: false,
        value_offs: &[0x88],
        attr: "Width/Height（t1 0x6f074010）",
    },
    MaskSetter {
        va: 0x6f07_5f00,
        kind: SetterKind::MaskSet1,
        face: "Backdrop",
        bit: 1,
        bit_conditional: false,
        value_offs: &[0x84],
        attr: "Width/Height（t1 0x6f074010）",
    },
    // ── Message 面（MESSAGE +0x104） ──
    MaskSetter {
        va: 0x6f08_1470,
        kind: SetterKind::MaskSet1,
        face: "Message",
        bit: 1,
        bit_conditional: false,
        value_offs: &[0x108],
        attr: "MessageFrameGap（t5 0x6f081380）",
    },
    MaskSetter {
        va: 0x6f08_1490,
        kind: SetterKind::MaskSet1,
        face: "Message",
        bit: 2,
        bit_conditional: false,
        value_offs: &[0x10c],
        attr: "MessageFrameStyle（t5 0x6f0813e0）",
    },
    // ── TextFrame 面（TEXT +0x190；t6 六处理器） ──
    MaskSetter {
        va: 0x6f08_1fb0,
        kind: SetterKind::MaskSet4,
        face: "TextFrame",
        bit: 2,
        bit_conditional: false,
        value_offs: &[0x198, 0x19c, 0x1a0, 0x1a4],
        attr: "FontColor 族（t6 0x6f081a60）",
    },
    MaskSetter {
        va: 0x6f08_1fd0,
        kind: SetterKind::MaskSet4,
        face: "TextFrame",
        bit: 0x100,
        bit_conditional: false,
        value_offs: &[0x1b8, 0x1bc, 0x1c0, 0x1c4],
        attr: "FontDisabledColor（t6 0x6f081a60）",
    },
    MaskSetter {
        va: 0x6f08_2000,
        kind: SetterKind::MaskSet1,
        face: "TextFrame",
        bit: 1,
        bit_conditional: false,
        value_offs: &[0x194],
        attr: "FontHeight/FontCharSpacing（t6 0x6f081c90）",
    },
    MaskSetter {
        va: 0x6f08_2020,
        kind: SetterKind::MaskSet4,
        face: "TextFrame",
        bit: 4,
        bit_conditional: false,
        value_offs: &[0x1a8, 0x1ac, 0x1b0, 0x1b4],
        attr: "FontHighlightColor（t6 0x6f081a60）",
    },
    MaskSetter {
        va: 0x6f08_2040,
        kind: SetterKind::MaskSet1,
        face: "TextFrame",
        bit: 0x20,
        bit_conditional: false,
        value_offs: &[0x1f4],
        attr: "FontJustificationH（t6 0x6f081d30；枚举索引→旗标 1/2/4）",
    },
    MaskSetter {
        va: 0x6f08_2060,
        kind: SetterKind::MaskSet2,
        face: "TextFrame",
        bit: 8,
        bit_conditional: false,
        value_offs: &[0x1e0, 0x1e4],
        attr: "FontShadowOffset（t6 0x6f081e90）",
    },
    MaskSetter {
        va: 0x6f08_2090,
        kind: SetterKind::MaskSet4,
        face: "TextFrame",
        bit: 0x10,
        bit_conditional: false,
        value_offs: &[0x1c8, 0x1cc, 0x1d0, 0x1d4],
        attr: "FontShadowColor（t6 0x6f081a60）",
    },
    MaskSetter {
        va: 0x6f08_20b0,
        kind: SetterKind::MaskSet2,
        face: "TextFrame",
        bit: 0x80,
        bit_conditional: false,
        value_offs: &[0x1d8, 0x1dc],
        attr: "FontJustificationOffset（t6 0x6f081e90）",
    },
    MaskSetter {
        va: 0x6f08_20e0,
        kind: SetterKind::Intern,
        face: "TextFrame",
        bit: 0,
        bit_conditional: false,
        value_offs: &[0x1e8],
        attr: "Text（t6 0x6f081f50；TextFrameHandlers.cpp:0x25a）",
    },
    MaskSetter {
        va: 0x6f08_2140,
        kind: SetterKind::MaskSet1,
        face: "TextFrame",
        bit: 0x40,
        bit_conditional: false,
        value_offs: &[0x1f8],
        attr: "FontJustificationV（t6 0x6f081de0；旗标 8/0x10/0x20）",
    },
    // ── BackdropSize / BackdropFiles 面（BACKDROP +0x110/+0x114；t7） ──
    MaskSetter {
        va: 0x6f08_3a10,
        kind: SetterKind::MaskSet1,
        face: "BackdropSize",
        bit: 2,
        bit_conditional: false,
        value_offs: &[0x120],
        attr: "BackdropBackgroundSize（t7 0x6f0835f0）",
    },
    MaskSetter {
        va: 0x6f08_3a40,
        kind: SetterKind::StrSetFlag,
        face: "BackdropFiles",
        bit: 8,
        bit_conditional: false,
        value_offs: &[],
        attr: "Backdrop 文件串族（t7 0x6f0837d0；清→赋值+位→再清变体）",
    },
    MaskSetter {
        va: 0x6f08_3ad0,
        kind: SetterKind::MaskSet1,
        face: "BackdropSize",
        bit: 1,
        bit_conditional: false,
        value_offs: &[0x11c],
        attr: "BackdropCornerSize（t7 0x6f0836a0）",
    },
    MaskSetter {
        va: 0x6f08_3b30,
        kind: SetterKind::StrSetFlag,
        face: "BackdropFiles",
        bit: 1,
        bit_conditional: false,
        value_offs: &[],
        attr: "Backdrop 文件串族（t7 0x6f0837d0）",
    },
    MaskSetter {
        va: 0x6f08_3b90,
        kind: SetterKind::StrSetFlag,
        face: "BackdropFiles",
        bit: 2,
        bit_conditional: false,
        value_offs: &[],
        attr: "Backdrop 文件串族（t7 0x6f0837d0）",
    },
    MaskSetter {
        va: 0x6f08_3bf0,
        kind: SetterKind::StrSetFlag,
        face: "BackdropFiles",
        bit: 4,
        bit_conditional: false,
        value_offs: &[],
        attr: "Backdrop 文件串族（t7 0x6f0837d0）",
    },
    // ── EditBox 面（EDITBOX +0x190；t10） ──
    MaskSetter {
        va: 0x6f08_53b0,
        kind: SetterKind::MaskSet1,
        face: "EditBox",
        bit: 1,
        bit_conditional: false,
        value_offs: &[0x198],
        attr: "EditBorderSize（t10 0x6f0851e0）",
    },
    MaskSetter {
        va: 0x6f08_53d0,
        kind: SetterKind::MaskSet4,
        face: "EditBox",
        bit: 8,
        bit_conditional: false,
        value_offs: &[0x1b4, 0x1b8, 0x1bc, 0x1c0],
        attr: "EditCursorColor（t10 0x6f084fb0）",
    },
    MaskSetter {
        va: 0x6f08_53f0,
        kind: SetterKind::MaskSet4,
        face: "EditBox",
        bit: 0x80,
        bit_conditional: false,
        value_offs: &[0x1c4, 0x1c8, 0x1cc, 0x1d0],
        attr: "EditHighlightColor（t10 0x6f084fb0）",
    },
    MaskSetter {
        va: 0x6f08_5410,
        kind: SetterKind::MaskSet1,
        face: "EditBox",
        bit: 0x40,
        bit_conditional: false,
        value_offs: &[0x1d8],
        attr: "EditMaxChars（t10 0x6f085270）",
    },
    MaskSetter {
        va: 0x6f08_5430,
        kind: SetterKind::Intern,
        face: "EditBox",
        bit: 0x10,
        bit_conditional: true,
        value_offs: &[0x194],
        attr: "EditText（t10 0x6f0852b0；EditBoxHandlers.cpp:0x15c/0x15d）",
    },
    MaskSetter {
        va: 0x6f08_5490,
        kind: SetterKind::MaskSet4,
        face: "EditBox",
        bit: 4,
        bit_conditional: false,
        value_offs: &[0x1a4, 0x1a8, 0x1ac, 0x1b0],
        attr: "EditTextColor（t10 0x6f084fb0）",
    },
    MaskSetter {
        va: 0x6f08_54e0,
        kind: SetterKind::MaskSet1,
        face: "EditBox",
        bit: 0x20,
        bit_conditional: false,
        value_offs: &[0x1d4],
        attr: "EditTextHeight（t10 0x6f0851e0）",
    },
    MaskSetter {
        va: 0x6f08_5500,
        kind: SetterKind::MaskSet2,
        face: "EditBox",
        bit: 2,
        bit_conditional: false,
        value_offs: &[0x19c, 0x1a0],
        attr: "EditTextOffset（t10 0x6f085330）",
    },
    // ── Slider 面（SLIDER +0x1ac；t11） ──
    MaskSetter {
        va: 0x6f08_5d00,
        kind: SetterKind::MaskSet1,
        face: "Slider",
        bit: 8,
        bit_conditional: false,
        value_offs: &[0x1bc],
        attr: "SliderInitialValue（t11 0x6f085930）",
    },
    MaskSetter {
        va: 0x6f08_5d50,
        kind: SetterKind::MaskSet1,
        face: "Slider",
        bit: 2,
        bit_conditional: false,
        value_offs: &[0x1b4],
        attr: "SliderMaxValue（t11 0x6f085930）",
    },
    MaskSetter {
        va: 0x6f08_5d70,
        kind: SetterKind::MaskSet1,
        face: "Slider",
        bit: 1,
        bit_conditional: false,
        value_offs: &[0x1b0],
        attr: "SliderMinValue（t11 0x6f085930）",
    },
    MaskSetter {
        va: 0x6f08_5d90,
        kind: SetterKind::MaskSet1,
        face: "Slider",
        bit: 4,
        bit_conditional: false,
        value_offs: &[0x1b8],
        attr: "SliderStepSize（t11 0x6f085930）",
    },
    // ── ScrollBar 面（SCROLL +0x114；t12） ──
    MaskSetter {
        va: 0x6f08_60b0,
        kind: SetterKind::MaskSet2,
        face: "ScrollBar",
        bit: 2,
        bit_conditional: false,
        value_offs: &[0x10c, 0x110],
        attr: "MaxScroll/MinScroll（t12 0x6f085e80）",
    },
    MaskSetter {
        va: 0x6f08_60e0,
        kind: SetterKind::MaskSet2,
        face: "ScrollBar",
        bit: 1,
        bit_conditional: false,
        value_offs: &[0x104, 0x108],
        attr: "MaxScroll/MinScroll（t12 0x6f085e80）",
    },
    // ── ListBoxItem 面（LISTBOXITEM +0x21c；t15） ──
    MaskSetter {
        va: 0x6f08_8170,
        kind: SetterKind::MaskSet4,
        face: "ListBoxItem",
        bit: 2,
        bit_conditional: false,
        value_offs: &[0x20c, 0x210, 0x214, 0x218],
        attr: "SelectedColor（t15 0x6f0880f0；COLRD 消费）",
    },
    MaskSetter {
        va: 0x6f08_8190,
        kind: SetterKind::MaskSet4,
        face: "ListBoxItem",
        bit: 1,
        bit_conditional: false,
        value_offs: &[0x1fc, 0x200, 0x204, 0x208],
        attr: "FocusColor（t15 0x6f0880f0；COLRD 消费）",
    },
    // ── ListBox 面（LISTBOX +0x1b8；t16） ──
    MaskSetter {
        va: 0x6f08_9c50,
        kind: SetterKind::MaskSet1,
        face: "ListBox",
        bit: 2,
        bit_conditional: false,
        value_offs: &[0x1c0],
        attr: "ListBoxBorder（t16 0x6f089810）",
    },
    MaskSetter {
        va: 0x6f08_9d70,
        kind: SetterKind::MaskSet1,
        face: "ListBox",
        bit: 8,
        bit_conditional: false,
        value_offs: &[0x1c4],
        attr: "ListBoxItemHeight（t16 0x6f0899a0）",
    },
    // ── StatusBar 面（STATUSBAR +0x11c；t17） ──
    MaskSetter {
        va: 0x6f08_a4b0,
        kind: SetterKind::MaskSet1,
        face: "StatusBar",
        bit: 4,
        bit_conditional: false,
        value_offs: &[0x128],
        attr: "TextMode（t17 0x6f08a290；名查枚举 NONE/TOOLTIPONLY/PERMANENT）",
    },
    MaskSetter {
        va: 0x6f08_a4d0,
        kind: SetterKind::MaskSet2,
        face: "StatusBar",
        bit: 1,
        bit_conditional: false,
        value_offs: &[0x120, 0x124],
        attr: "Values（t17 0x6f08a300）",
    },
    // ── Highlight 面（HIGHLIGHT +0x104；t18） ──
    MaskSetter {
        va: 0x6f08_adb0,
        kind: SetterKind::MaskSet1,
        face: "Highlight",
        bit: 8,
        bit_conditional: false,
        value_offs: &[0x124],
        attr: "HighlightBorderSize（t18 0x6f08ab40）",
    },
    MaskSetter {
        va: 0x6f08_add0,
        kind: SetterKind::MaskSet4,
        face: "Highlight",
        bit: 1,
        bit_conditional: false,
        value_offs: &[0x108, 0x10c, 0x110, 0x114],
        attr: "HighlightColor（t18 0x6f08ab90）",
    },
    MaskSetter {
        va: 0x6f08_ae00,
        kind: SetterKind::MaskSet1,
        face: "Highlight",
        bit: 2,
        bit_conditional: false,
        value_offs: &[0x11c],
        attr: "HighlightOutlineOffset（t18 0x6f08ac50）",
    },
    MaskSetter {
        va: 0x6f08_ae20,
        kind: SetterKind::MaskSet1,
        face: "Highlight",
        bit: 4,
        bit_conditional: false,
        value_offs: &[0x120],
        attr: "HighlightZPos（t18 0x6f08ad10）",
    },
    // ── Menu 面（MENU +0x190；t21） ──
    MaskSetter {
        va: 0x6f08_c0d0,
        kind: SetterKind::MaskSet1,
        face: "Menu",
        bit: 4,
        bit_conditional: false,
        value_offs: &[0x1bc],
        attr: "MenuItemHeight/MenuFontHeight/MenuBorder（t21 0x6f08bcf0）",
    },
    MaskSetter {
        va: 0x6f08_c0f0,
        kind: SetterKind::MaskSet1,
        face: "Menu",
        bit: 3,
        bit_conditional: false,
        value_offs: &[0x1b8],
        attr: "MenuItemHeight/MenuFontHeight/MenuBorder（t21 0x6f08bcf0；组合位）",
    },
    MaskSetter {
        va: 0x6f08_c110,
        kind: SetterKind::MaskSet1,
        face: "Menu",
        bit: 1,
        bit_conditional: false,
        value_offs: &[0x1a4],
        attr: "MenuItemHeight/MenuFontHeight/MenuBorder（t21 0x6f08bcf0）",
    },
    MaskSetter {
        va: 0x6f08_c130,
        kind: SetterKind::MaskSet4,
        face: "Menu",
        bit: 2,
        bit_conditional: false,
        value_offs: &[0x1a8, 0x1ac, 0x1b0, 0x1b4],
        attr: "MenuTextHighlightColor（t21 0x6f08be70）",
    },
    // ── PopupMenu 面（POPUPMENU +0x190；t22） ──
    MaskSetter {
        va: 0x6f08_c790,
        kind: SetterKind::MaskSet1,
        face: "PopupMenu",
        bit: 1,
        bit_conditional: false,
        value_offs: &[0x1c4],
        attr: "PopupButtonInset（t22 0x6f08c690）",
    },
    // ── ChatDisplay 面（CHATDISPLAY +0x1b8；t23） ──
    MaskSetter {
        va: 0x6f08_cda0,
        kind: SetterKind::MaskSet1,
        face: "ChatDisplay",
        bit: 2,
        bit_conditional: false,
        value_offs: &[0x1b4],
        attr: "ChatDisplayBorderSize（t23 0x6f08cca0）",
    },
    MaskSetter {
        va: 0x6f08_cdf0,
        kind: SetterKind::MaskSet1,
        face: "ChatDisplay",
        bit: 1,
        bit_conditional: false,
        value_offs: &[0x1b0],
        attr: "ChatDisplayLineHeight（t23 0x6f08cca0）",
    },
    // ── TextArea 面（TEXTAREA +0x1b0；t24） ──
    MaskSetter {
        va: 0x6f08_d230,
        kind: SetterKind::MaskSet1,
        face: "TextArea",
        bit: 1,
        bit_conditional: false,
        value_offs: &[0x1a8],
        attr: "TextAreaLineHeight（t24 0x6f08d0c0）",
    },
    MaskSetter {
        va: 0x6f08_d250,
        kind: SetterKind::MaskSet1,
        face: "TextArea",
        bit: 4,
        bit_conditional: false,
        value_offs: &[0x1a4],
        attr: "TextAreaLineGap（t24 0x6f08d0c0）",
    },
    MaskSetter {
        va: 0x6f08_d270,
        kind: SetterKind::MaskSet1,
        face: "TextArea",
        bit: 2,
        bit_conditional: false,
        value_offs: &[0x1a0],
        attr: "TextAreaInset（t24 0x6f08d0c0）",
    },
    MaskSetter {
        va: 0x6f08_d290,
        kind: SetterKind::MaskSet1,
        face: "TextArea",
        bit: 8,
        bit_conditional: false,
        value_offs: &[0x1ac],
        attr: "TextAreaMaxLines（t24 0x6f08d1d0）",
    },
    // ── ListButton 面（LISTBUTTON +0x194；t25） ──
    MaskSetter {
        va: 0x6f08_d580,
        kind: SetterKind::MaskSet1,
        face: "ListButton",
        bit: 1,
        bit_conditional: false,
        value_offs: &[0x190],
        attr: "ListButtonBorderSize（t25 0x6f08d510）",
    },
];

/// 按面名取 setter 子集（注册序）。
pub fn mask_setters_of(face: &str) -> impl Iterator<Item = &'static MaskSetter> + '_ {
    MASK_SETTERS.iter().filter(move |s| s.face == face)
}

/// 按 VA 查 setter。
pub fn mask_setter(va: u32) -> Option<&'static MaskSetter> {
    MASK_SETTERS.iter().find(|s| s.va == va)
}

/// 按面名查面。
pub fn mask_face(name: &str) -> Option<&'static MaskFace> {
    MASK_FACES.iter().find(|f| f.name == name)
}

// ---------------------------------------------------------------------------
// 二、RCString 句柄族三态模型（E-0085 事实④：FUN_6f051310 本体 + 三态）。
// ---------------------------------------------------------------------------

/// RCString 引用计数池（FUN_6f051310「查/建计数节点」面的纯数据模型：
/// intern id → 引用计数；0=空句柄不入池）。
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct RcPool {
    counts: BTreeMap<u32, u32>,
}

/// 一个 RCString 句柄槽（对象字段侧；0=空句柄）。
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct HandleCell {
    /// 当前挂接的 intern id（0=空）。
    pub cur: u32,
}

impl RcPool {
    /// 引用计数句柄赋值本体（FUN_6f051310）：释旧（旧句柄非空→计数递减，
    /// 归零撤节点——对应原文 vtable[+8] 释旧调用）→ 查/建计数节点（`+0x4`
    /// 递增）→ 挂新句柄。`new=0` 即「清句柄」步（STRSET_CLEAR 的先清实参）。
    pub fn rc_assign(&mut self, cell: &mut HandleCell, new: u32) {
        if cell.cur != 0 {
            if let Some(c) = self.counts.get_mut(&cell.cur) {
                *c -= 1;
                if *c == 0 {
                    self.counts.remove(&cell.cur);
                }
            }
        }
        if new != 0 {
            *self.counts.entry(new).or_insert(0) += 1;
        }
        cell.cur = new;
    }

    /// 查 intern id 的当前引用计数（无节点=0）。
    pub fn count(&self, id: u32) -> u32 {
        self.counts.get(&id).copied().unwrap_or(0)
    }

    /// 池内节点数（非零引用的 intern id 数）。
    pub fn node_count(&self) -> usize {
        self.counts.len()
    }
}

/// 串 setter 三态（E-0085 事实④：串 setter 三态=守卫直赋/先清后赋/赋值+位旗标）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StrSetterMode {
    /// STRSET×21：空串守卫→FUN_6f051310 句柄赋值（守卫空串不落新值）。
    GuardedAssign,
    /// STRSET_CLEAR×15：先 `rc_assign(0)` 清句柄→空串守卫→句柄赋值。
    ClearAssign,
    /// STRSET_FLAG×5：句柄赋值 + 旗标字 `|=`（需传旗标字引用与位）。
    AssignFlag,
}

/// 三态应用。`text=Some(id)`=非空串 intern id、`None`=空串（守卫路径）；
/// `flag=Some((&mut 旗标字, 位))` 仅 [`StrSetterMode::AssignFlag`] 态消费。
/// 返回是否落了新值（守卫命中空串=false）。
pub fn str_setter_apply(
    pool: &mut RcPool,
    cell: &mut HandleCell,
    mode: StrSetterMode,
    text: Option<u32>,
    flag: Option<(&mut u32, u32)>,
) -> bool {
    if mode == StrSetterMode::ClearAssign {
        // 先清：无条件落空句柄（先清后赋态的清步独立于守卫）。
        pool.rc_assign(cell, 0);
    }
    let Some(id) = text else {
        // 空串守卫：不落新值（守卫后空值落点未逐体取证——doc 注记）。
        return false;
    };
    pool.rc_assign(cell, id);
    if mode == StrSetterMode::AssignFlag {
        if let Some((word, bit)) = flag {
            *word |= bit;
        }
    }
    true
}

// ---------------------------------------------------------------------------
// 三、float→byte 钳位（E-0100 事实②：FUN_6f7712e0 CRT 转换体语义）。
// ---------------------------------------------------------------------------

/// CRT 风格 float→int64 转换（FUN_6f7712e0：0x433 魔数移位、**向零取整**）。
///
/// `None` = NaN/溢出路径（原文走 FUN_6f77147d，其返回值未取证——本函数不猜测，
/// 以 `None` 表「走回退路径」）。有限域内先 `trunc`（cvttss2sd 语义）再判
/// ±2^63 可表示域。
pub fn float_to_i64_crt(v: f32) -> Option<i64> {
    if v.is_nan() || v.is_infinite() {
        return None;
    }
    let t = v.trunc();
    // ±2^63 可表示域（f32 恰能表示 2^63；上界 2^63 本身超 i64 正域）。
    if t >= 9_223_372_036_854_775_808.0f32 || t < -9_223_372_036_854_775_808.0f32 {
        return None;
    }
    Some(t as i64)
}

/// float→byte 钳位（ARGB 包式字节 = **C 强转截断语义**，E-0100 事实②）：
/// int64 低 8 位（负值回绕、超 255 回绕——非 saturate）。
pub fn float_to_byte_crt(v: f32) -> Option<u8> {
    float_to_i64_crt(v).map(|i| (i & 0xFF) as u8)
}

// ---------------------------------------------------------------------------
// 四、颜色值消费面（E-0085 事实②文法层↔写侧接缝）。
// ---------------------------------------------------------------------------

/// 颜色四元组 → 单槽 ARGB dword（`(((r<<8|g)<<8|b)<<8|a)`，A 缺省 1.0 在文法层
/// [`super::value::parse_color`] 补齐）。分量经 [`float_to_byte_crt`] 钳位
/// （f64→f32 收窄＝原版 float 寄存器宽度）；任一分量走 NaN/溢出回退路径则
/// 整体 `None`。
pub fn color_argb_dword(c: &ColorValue) -> Option<u32> {
    let r = float_to_byte_crt(c.r as f32)?;
    let g = float_to_byte_crt(c.g as f32)?;
    let b = float_to_byte_crt(c.b as f32)?;
    let a = float_to_byte_crt(c.a as f32)?;
    Some(pack_argb(r, g, b, a))
}

// ---------------------------------------------------------------------------
// 五、值→字段应用面（契约常量×三态×钳位的汇合）。
// ---------------------------------------------------------------------------

/// 应用面错误。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FieldError {
    /// 值数与 setter 元数不符。
    Arity {
        setter_va: u32,
        expected: usize,
        got: usize,
    },
    /// 旗标-only 体（STRSET_FLAG 无值偏移行）收到值。
    NoValueSlots { setter_va: u32 },
    /// 值分量走 NaN/溢出回退路径（不落字段）。
    FloatFallback { setter_va: u32, index: usize },
}

/// 帧对象字段写面模型：旗标字/值槽 dword + RCString 句柄槽的偏移寻址存储。
///
/// 纯数据视图（不建模对象构造/vtable——运行时行为未证，doc 注记）；
/// 偏移语义全部来自 [`MASK_FACES`]/[`MASK_SETTERS`] 契约常量。
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct FieldStore {
    dwords: BTreeMap<u32, u32>,
    handles: BTreeMap<u32, HandleCell>,
    pool: RcPool,
}

impl FieldStore {
    /// 新建空存储。
    pub fn new() -> Self {
        Self::default()
    }

    /// 读 dword 槽（缺省 0）。
    pub fn dword(&self, off: u32) -> u32 {
        self.dwords.get(&off).copied().unwrap_or(0)
    }

    /// 读句柄槽（缺省空句柄）。
    pub fn handle(&self, off: u32) -> HandleCell {
        self.handles
            .get(&off)
            .copied()
            .unwrap_or(HandleCell { cur: 0 })
    }

    /// 引用计数池只读访问。
    pub fn pool(&self) -> &RcPool {
        &self.pool
    }

    fn set_bit(&mut self, flag_off: u32, bit: u32) {
        *self.dwords.entry(flag_off).or_insert(0) |= bit;
    }

    /// MASK_SET{1,2,4} 应用：旗标字置位 + 值槽依序直存（值=dword 实参，
    /// 编码未证不解释）。
    pub fn apply_mask_values(
        &mut self,
        setter: &MaskSetter,
        values: &[u32],
    ) -> Result<(), FieldError> {
        match setter.kind {
            SetterKind::MaskSet1 | SetterKind::MaskSet2 | SetterKind::MaskSet4 => {}
            SetterKind::StrSetFlag | SetterKind::Intern => {
                return Err(FieldError::NoValueSlots {
                    setter_va: setter.va,
                });
            }
        }
        if values.len() != setter.value_offs.len() {
            return Err(FieldError::Arity {
                setter_va: setter.va,
                expected: setter.value_offs.len(),
                got: values.len(),
            });
        }
        let flag_off = mask_face(setter.face)
            .expect("setter.face 必在 MASK_FACES")
            .flag_off;
        self.set_bit(flag_off, setter.bit);
        for (off, v) in setter.value_offs.iter().zip(values) {
            self.dwords.insert(*off, *v);
        }
        Ok(())
    }

    /// STRSET_FLAG 应用：三态 AssignFlag（句柄落在调用方自备槽——证据只记
    /// 旗标位，值偏移未全列；句柄三态本体见 [`str_setter_apply`]）+ 旗标置位。
    /// 返回是否落了新值。
    pub fn apply_strset_flag(
        &mut self,
        setter: &MaskSetter,
        handle_off: u32,
        text: Option<u32>,
    ) -> bool {
        let flag_off = mask_face(setter.face)
            .expect("setter.face 必在 MASK_FACES")
            .flag_off;
        let mut word = self.dwords.get(&flag_off).copied().unwrap_or(0);
        let cell = self
            .handles
            .entry(handle_off)
            .or_insert(HandleCell { cur: 0 });
        let assigned = str_setter_apply(
            &mut self.pool,
            cell,
            StrSetterMode::AssignFlag,
            text,
            Some((&mut word, setter.bit)),
        );
        self.dwords.insert(flag_off, word);
        assigned
    }

    /// INTERN 应用：串 intern 落句柄槽（0x6f0820e0 无位；0x6f085430 条件位
    /// ——`param!=0` 才置位）。
    pub fn apply_intern(&mut self, setter: &MaskSetter, param: u32, interned: u32) {
        let flag_off = mask_face(setter.face)
            .expect("setter.face 必在 MASK_FACES")
            .flag_off;
        if setter.kind != SetterKind::Intern {
            return; // 非 INTERN 体不适用
        }
        let cell = self
            .handles
            .entry(setter.value_offs[0])
            .or_insert(HandleCell { cur: 0 });
        self.pool.rc_assign(cell, interned);
        if setter.bit != 0 && (!setter.bit_conditional || param != 0) {
            self.set_bit(flag_off, setter.bit);
        }
    }

    /// 颜色 ARGB dword 落单槽（块文法面——b770 +0x4c 形：值经
    /// [`color_argb_dword`] 钳位包式后整体落 dword）。
    pub fn apply_color_dword(&mut self, off: u32, argb: u32) {
        self.dwords.insert(off, argb);
    }

    /// 浮点值→单值槽直存（经 [`float_to_i64_crt`] 语义转换；NaN/溢出回退路径
    /// → [`FieldError::FloatFallback`]，不落字段）。
    pub fn apply_float_to_dword(
        &mut self,
        setter: &MaskSetter,
        value: f32,
    ) -> Result<(), FieldError> {
        let Some(i) = float_to_i64_crt(value) else {
            return Err(FieldError::FloatFallback {
                setter_va: setter.va,
                index: 0,
            });
        };
        self.apply_mask_values(setter, &[i as u32])
    }
}
