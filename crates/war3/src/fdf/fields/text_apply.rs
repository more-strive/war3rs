//! fdf::fields::text_apply —— TEXT 帧字体/文本属性的**定义侧→运行侧字段写入**表
//! （E-0224② APPLY 序 + E-0236② 收口面）。
//!
//! 双对象模型（E-0224② 定谳）：FDF 属性处理器（E-0083 表 type 6，断言串
//! `Handlers\TextFrameHandlers.cpp`）写**定义侧记录**；走查器
//! `FUN_6f095a50` 派发 **APPLY `FUN_6f092fd0`** 把定义侧字段经**运行侧 setter**
//! 写进 CTextFrame 运行对象（`0x240B`，池 `FUN_6f0a9560`，构造 `FUN_6f0a9000`）。
//! 本表把两侧偏移与门条件放在一行里，作为「字段写入」的唯一静态源：
//!
//! | 列 | 语义 | 证据 |
//! |---|---|---|
//! | `token` | FDF 属性词法 token（词法域） | E-0079 [`crate::framedef::attr_names::ATTR_TOKEN_NAMES`] |
//! | `def_off` | 定义侧值槽（升序） | E-0085 事实④ / E-0224② 写站体 |
//! | `setter_va` | 定义侧 setter 体 | E-0085 §四 152 行表 / E-0224② |
//! | `mask_bit` | 定义侧 `+0x190` 掩码位（0=非掩码 setter） | E-0085 事实④ |
//! | `gate` | APPLY 触发门（掩码位或定义侧非零） | E-0224② APPLY 序 |
//! | `rt_off` | 运行侧 CTextFrame 落点 | E-0224② setter 全集 |
//! | `status` | 写入链闭合度（未闭合=Pending，不冒充） | 见各行 |
//!
//! **APPLY 序**（E-0224② 逐段 + **E-0275④ 勘误一补 `&2` 主色支**；属性名归属
//! **E-0339 勘正**）：基座 `FUN_6f092c50` → 影色支（`&0x90`＝影色 0x10｜
//! `FontShadowOffset` 0x80 共支）→ 字距（`+0x1f0≠0`）→ Text（`+0x1e8`）→
//! FontFlags（`+0x1ec`）→ **原点位移（`&8`＝`FontJustificationOffset`）**→ JustH
//! （`&0x20`）→ JustV（`&0x40`）→
//! **FontColor（`&2`，E-0224② 漏读、E-0275④ 补）**→ 高亮色（`&4`）→
//! 禁用色（`&0x100`）→ 字号（`&1`，`FUN_6f09cea0` 变值才写 `+0x34` 并
//! `vt+0x80` 通知）。四色支 ARGB 打包＝四 float×255 `&0xff` 后
//! `R<<24|G<<16|B<<8|A`（体计数 16 处同式，E-0275④）；三态挑选/灰化/帧 alpha
//! 字节消费面见 [`crate::font::statecolor`]。
//!
//! 不在本表：`FrameFont`（0x17d）是 **FRAME 型** 属性（def+0x8c 高 / def+0x94 旗
//! 串 / def+0x50 位 4），走 SetFont 链而非 APPLY（E-0224②/E-0236②——写方唯一入口
//! `FUN_6f09ce60`，见 [`crate::font::chain::set_font_plan`]）。

/// 定义侧掩码 dword 偏移（TEXT/EDITBOX `+0x190`，E-0085 事实④）。
pub const TEXT_DEF_MASK_OFF: u32 = 0x190;

/// APPLY 体（`FUN_6f092fd0`，E-0224②）。
pub const TEXT_APPLY_FN: u32 = 0x6f09_2fd0;

/// APPLY 基座（`FUN_6f092c50`）。
pub const TEXT_APPLY_BASE_FN: u32 = 0x6f09_2c50;

/// 运行侧字号字段（CTextFrame `+0x34`；变值才写 + `vt+0x80` 通知）。
pub const TEXT_RT_FONT_SIZE_OFF: u32 = 0x34;

/// 字段写入链闭合度（未闭合**必须**标 Pending/Unsupported，不冒充已还原）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FieldStatus {
    /// 定义侧写站 + APPLY 门 + 运行侧落点三段均在案且互证。
    Closed,
    /// 部分在案（附未闭合面说明）。
    Pending(&'static str),
    /// 静态面不可达/不实现（附原因）。
    Unsupported(&'static str),
}

impl FieldStatus {
    /// 是否已闭合。
    pub fn is_closed(self) -> bool {
        matches!(self, FieldStatus::Closed)
    }
}

/// APPLY 触发门（E-0224② 逐段门条件）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ApplyGate {
    /// 定义侧掩码位命中（`def+0x190 & bit`）。
    Mask(u32),
    /// 定义侧字段非零（无掩码位的三属性：Text/FontFlags/FontCharSpacing）。
    DefNonZero(u32),
}

/// 一条 TEXT 字体属性字段（两侧偏移+门+状态）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TextFontField {
    /// 属性名（FDF 关键字）。
    pub attr: &'static str,
    /// 词法 token（E-0079 名单域）。
    pub token: u32,
    /// 定义侧值槽（升序；四元组=四连槽）。
    pub def_off: &'static [u32],
    /// 定义侧 setter 体 VA。
    pub setter_va: u32,
    /// 定义侧掩码位（0=非掩码 setter）。
    pub mask_bit: u32,
    /// APPLY 门。
    pub gate: ApplyGate,
    /// 运行侧落点（CTextFrame 偏移）。
    pub rt_off: &'static [u32],
    /// 闭合度。
    pub status: FieldStatus,
    /// 注记（值文法/缺省/沿留引用）。
    pub note: &'static str,
}

/// TEXT 帧字体属性字段全表（E-0224② 写站体 + APPLY 序；12 条）。
pub const TEXT_FONT_FIELDS: &[TextFontField] = &[
    TextFontField {
        attr: "FontHeight",
        token: 0x16d,
        def_off: &[0x194],
        setter_va: 0x6f08_2000,
        mask_bit: 1,
        gate: ApplyGate::Mask(1),
        rt_off: &[TEXT_RT_FONT_SIZE_OFF],
        status: FieldStatus::Closed,
        note: "单值 float；APPLY 尾段变值才写 + vt+0x80 通知；相对值→像素=装载期工程换算",
    },
    TextFontField {
        attr: "FontColor",
        token: 0x16c,
        def_off: &[0x198, 0x19c, 0x1a0, 0x1a4],
        setter_va: 0x6f08_1fb0,
        mask_bit: 2,
        gate: ApplyGate::Mask(2),
        rt_off: &[0x1f4],
        status: FieldStatus::Closed,
        note: "APPLY `&2` 支（E-0224② 漏读、E-0275④ 补）：四 float×255 打包 ARGB→FUN_6f0aa210 变值才写+脏 0x23c（无域B 位）；ctor 缺省 -1=白",
    },
    TextFontField {
        attr: "FontHighlightColor",
        token: 0x16e,
        def_off: &[0x1a8, 0x1ac, 0x1b0, 0x1b4],
        setter_va: 0x6f08_2020,
        mask_bit: 4,
        gate: ApplyGate::Mask(4),
        rt_off: &[0x1f8],
        status: FieldStatus::Closed,
        note: "APPLY `&4`→FUN_6f0aa280 写+域B bit1+脏；三态挑选运行态门（E-0275⑤，消费面 font::statecolor）",
    },
    TextFontField {
        attr: "FontDisabledColor",
        token: 0x16f,
        def_off: &[0x1b8, 0x1bc, 0x1c0, 0x1c4],
        setter_va: 0x6f08_1fd0,
        mask_bit: 0x100,
        gate: ApplyGate::Mask(0x100),
        rt_off: &[0x1fc],
        status: FieldStatus::Closed,
        note: "APPLY `&0x100`→FUN_6f0aa240 写+域B(1)+旗标块 0x80+脏；非激活态禁用色门（E-0275⑤）",
    },
    TextFontField {
        attr: "FontShadowColor",
        token: 0x173,
        def_off: &[0x1c8, 0x1cc, 0x1d0, 0x1d4],
        setter_va: 0x6f08_2090,
        mask_bit: 0x10,
        gate: ApplyGate::Mask(0x90),
        rt_off: &[0x200],
        status: FieldStatus::Closed,
        note: "APPLY 门 0x90=影色 0x10|FontShadowOffset 0x80 共支（支内写影色+阴影拷贝位移对）；影 alpha=min(影A,基色A)（E-0275⑥；属性名归属 E-0339 勘正）",
    },
    TextFontField {
        attr: "FontShadowOffset",
        token: 0x174,
        def_off: &[0x1d8, 0x1dc],
        setter_va: 0x6f08_20b0,
        mask_bit: 0x80,
        gate: ApplyGate::Mask(0x90),
        rt_off: &[0x210, 0x214],
        status: FieldStatus::Closed,
        note: "与影色共 APPLY 支（&0x90→FUN_6f0a9390(帧,影色,&def+0x1d8)）；**阴影拷贝位移对**（槽66 尾 FUN_6f17f660(块,EDX=&rt+0x210,影色)→逐顶点 (int) 截断——E-0339 事实①②③；旧「整段文本原点位移／名效倒挂」注记作废）",
    },
    TextFontField {
        attr: "FontJustificationOffset",
        token: 0x172,
        def_off: &[0x1e0, 0x1e4],
        setter_va: 0x6f08_2060,
        mask_bit: 8,
        gate: ApplyGate::Mask(8),
        rt_off: &[0x208, 0x20c],
        status: FieldStatus::Closed,
        note: "APPLY &8→FUN_6f0a9fe0(帧,def+0x1e0,def+0x1e4) 写 rt+0x208/+0x20c＋脏 0x22c/0x230；两 float＝**整段文本原点位移对**（槽66 origin＝帧原点＋对×帧尺度，x←+0x208、y←+0x20c——E-0339 事实①②③；旧「阴影拷贝位移／名效倒挂」注记作废）",
    },
    TextFontField {
        attr: "FontCharSpacing",
        token: 0x17c,
        def_off: &[0x1f0],
        setter_va: 0x6f08_1c90,
        mask_bit: 0,
        gate: ApplyGate::DefNonZero(0x1f0),
        rt_off: &[0x218],
        status: FieldStatus::Closed,
        note: "handler 内直写（无掩码位 setter 体）；槽66 作 FUN_6f17f6e0 第 7 参→ctx+0x88",
    },
    TextFontField {
        attr: "FontFlags",
        token: 0x17b,
        def_off: &[0x1ec],
        setter_va: 0x6f08_1c30,
        mask_bit: 0,
        gate: ApplyGate::DefNonZero(0x1ec),
        rt_off: &[0x1f0],
        status: FieldStatus::Closed,
        note: "八名表（E-0111③）→dword；运行侧旗标块 {flags,mask}（FUN_6f0a93e0）",
    },
    TextFontField {
        attr: "FontJustificationH",
        token: 0x170,
        def_off: &[0x1f4],
        setter_va: 0x6f08_2040,
        mask_bit: 0x20,
        gate: ApplyGate::Mask(0x20),
        rt_off: &[0x220],
        status: FieldStatus::Closed,
        note: "三名表 0/1/2=左/中/右→旗标 1/2/4（合成 FUN_6f0a9620）",
    },
    TextFontField {
        attr: "FontJustificationV",
        token: 0x171,
        def_off: &[0x1f8],
        setter_va: 0x6f08_2140,
        mask_bit: 0x40,
        gate: ApplyGate::Mask(0x40),
        rt_off: &[0x21c],
        status: FieldStatus::Closed,
        note: "三名表 0/1/2=顶/中/底→旗标 8/0x10/0x20；壳解码见 font::textblock::block_align",
    },
    TextFontField {
        attr: "Text",
        token: 0x1d8,
        def_off: &[0x1e8],
        setter_va: 0x6f08_20e0,
        mask_bit: 0,
        gate: ApplyGate::DefNonZero(0x1e8),
        rt_off: &[0x1e4, 0x1e8, 0x1ec],
        status: FieldStatus::Closed,
        note: "intern 串；运行侧 SetText 写 长/intern/显示指针 + 脏位组（FUN_6f0aa130）",
    },
];

/// APPLY 执行序（E-0224② 逐段门序 + **E-0275④ 勘误一补 `&2` 主色支**；共支
/// 两行按「影色支」首现排；**E-0339 勘正**：`&0x90` 支的位移对属性＝
/// `FontShadowOffset`（token 0x174）、`&8` 支＝`FontJustificationOffset`（token
/// 0x172）——旧序表两名对调系 E-0275 ⑥「名效倒挂」错案）。
///
/// **12 项全表覆盖**：`FontColor` 位在 JustV 之后、高亮色之前（体序掩码段
/// `…&0x40 → &2 → &4 → &0x100 → &1`，e0275a 伪码单调递增互证）——E-0224②
/// 「rt+0x1f4 的 APPLY 写方未见专条」销案。
pub const TEXT_APPLY_ORDER: [&str; 12] = [
    "FontShadowColor",
    "FontShadowOffset",
    "FontCharSpacing",
    "Text",
    "FontFlags",
    "FontJustificationOffset",
    "FontJustificationH",
    "FontJustificationV",
    "FontColor",
    "FontHighlightColor",
    "FontDisabledColor",
    "FontHeight",
];

/// 定义侧写入态（APPLY 门判定输入；无掩码位三属性用布尔承载非零性）。
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct TextDefWrite {
    /// 定义侧 `+0x190` 掩码 dword。
    pub mask: u32,
    /// `+0x1e8`（Text intern 指针）非零。
    pub text_set: bool,
    /// `+0x1ec`（FontFlags dword）非零。
    pub flags_set: bool,
    /// `+0x1f0`（FontCharSpacing float）非零。
    pub char_spacing_set: bool,
}

impl ApplyGate {
    /// 门是否触发。
    pub fn triggered(self, def: TextDefWrite) -> bool {
        match self {
            ApplyGate::Mask(bit) => def.mask & bit != 0,
            ApplyGate::DefNonZero(off) => match off {
                0x1e8 => def.text_set,
                0x1ec => def.flags_set,
                0x1f0 => def.char_spacing_set,
                _ => false,
            },
        }
    }
}

/// 按 APPLY 序筛出本次定义侧写入会应用的字段（**序即原版应用序**）。
pub fn text_apply_sequence(def: TextDefWrite) -> Vec<&'static TextFontField> {
    let mut out = Vec::new();
    for attr in TEXT_APPLY_ORDER {
        let Some(row) = TEXT_FONT_FIELDS.iter().find(|r| r.attr == attr) else {
            continue;
        };
        if row.gate.triggered(def) {
            out.push(row);
        }
    }
    out
}

/// 按名查表行。
pub fn text_font_field(attr: &str) -> Option<&'static TextFontField> {
    TEXT_FONT_FIELDS.iter().find(|r| r.attr == attr)
}
