//! 位掩码 setter 契约（段一：MaskFace/MASK_FACES+SetterKind/MaskSetter/MASK_SETTERS 152 体逐体转录+三查询；表主导单域）。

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
/// (三组颜色四元组+一组)`+0x1d8/1dc`(ShadowOffset)`+0x1e0/1e4`(JustOffset；两对属性名归属 E-0339 勘正)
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
        attr: "FontJustificationOffset（t6 0x6f081e90 的 token 0x172 支；E-0339 勘正）",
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
        attr: "FontShadowOffset（t6 0x6f081e90 的 token 0x174 支；E-0339 勘正）",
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
