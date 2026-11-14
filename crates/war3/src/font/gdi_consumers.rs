//! GDI/IMM 消费位普查（E-0128：GDI32[25]/IMM32[9] 导入/GDI_CONSUMERS 27 带/OsGui 绑定/IMM vtable+call bodies/charset_for_acp/gdi_consumers_of）。

// ============================================================================
// E-0128 字形栅格化消费链（追加段，2026-11-11 零桥写码刀）
//
// 定案（docs/evidence/e0128.md 事实③，七条互锁）：字形栅格化走**自有引擎**
// （GxuFontUtil 族），GDI 文本栈不进 3D UI——GDI32 25 + IMM32 9 全部引用位落
// 三组非引擎面（W32 窗带 21 位 / OsGui 带 50 位 / IMM thunk 块 9 位）；字形带
// [`GLYPH_BAND_LO`..`GLYPH_BAND_HI`] 内 GDI/IMM 引用位=0；GetGlyphOutline*/
// ExtTextOut*/AddFontResource*/EnumFontFamilies* 零静态导入。下述常量与
// evidence/summaries/e0128-font-glyph.txt（44/44 PASS，双跑同哈希）逐条对合。
// ============================================================================

/// GDI32 名称导入数（E-0128 事实①；活档 `import_directory()` 互证）。
pub const GDI32_IMPORT_COUNT: usize = 25;
/// IMM32 名称导入数（E-0128 事实②）。
pub const IMM32_IMPORT_COUNT: usize = 9;

/// GDI32 导入名单 × IAT 槽绝对 VA（=image_base+iat_rva；导入表序）。
pub const GDI32_IMPORTS: [(&str, u32); GDI32_IMPORT_COUNT] = [
    ("DeleteObject", 0x6f94_e064),
    ("GetStockObject", 0x6f94_e068),
    ("SelectObject", 0x6f94_e06c),
    ("SetBkColor", 0x6f94_e070),
    ("CreateFontA", 0x6f94_e074),
    ("SetTextColor", 0x6f94_e078),
    ("SetTextAlign", 0x6f94_e07c),
    ("TextOutW", 0x6f94_e080),
    ("ChoosePixelFormat", 0x6f94_e084),
    ("DescribePixelFormat", 0x6f94_e088),
    ("GetDeviceGammaRamp", 0x6f94_e08c),
    ("MoveToEx", 0x6f94_e090),
    ("SetBkMode", 0x6f94_e094),
    ("LineTo", 0x6f94_e098),
    ("GetTextExtentPoint32A", 0x6f94_e09c),
    ("GetBkColor", 0x6f94_e0a0),
    ("FillRgn", 0x6f94_e0a4),
    ("CreateSolidBrush", 0x6f94_e0a8),
    ("CreateRectRgnIndirect", 0x6f94_e0ac),
    ("CreatePen", 0x6f94_e0b0),
    ("CreateDIBitmap", 0x6f94_e0b4),
    ("CombineRgn", 0x6f94_e0b8),
    ("SetPixelFormat", 0x6f94_e0bc),
    ("GetDeviceCaps", 0x6f94_e0c0),
    ("SetDeviceGammaRamp", 0x6f94_e0c4),
];

/// IMM32 导入名单 × IAT 槽绝对 VA（导入表序）。
pub const IMM32_IMPORTS: [(&str, u32); IMM32_IMPORT_COUNT] = [
    ("ImmGetCompositionStringA", 0x6f94_e0cc),
    ("ImmGetCandidateListA", 0x6f94_e0d0),
    ("ImmGetConversionStatus", 0x6f94_e0d4),
    ("ImmGetOpenStatus", 0x6f94_e0d8),
    ("ImmGetContext", 0x6f94_e0dc),
    ("ImmNotifyIME", 0x6f94_e0e0),
    ("ImmAssociateContext", 0x6f94_e0e4),
    ("ImmAssociateContextEx", 0x6f94_e0e8),
    ("ImmReleaseContext", 0x6f94_e0ec),
];

/// GDI thunk 死块首址：25×`FF 25 <IAT 槽>`，6B 步进——raw g 对 25 thunk 全
/// xrefs **零引用**（链接器遗留尾跳块）；GDI 实际消费不经 thunk：71 代码位
/// =63 `FF 15` 直呼+8 `8B /r` 寄存器装载（OsGui 带；活档字节复核勘误
/// e0128.md「全部 FF15 直呼」的口径，结论不动）。
pub const GDI_THUNK_BLOCK_VA: u32 = 0x6f77_303a;
/// IMM thunk 块首址：9×`FF 25 <IAT 槽>`，6B 步进——IMM32 槽的**唯一引用形态**，
/// 真实消费=对这些 thunk 的 `E8` 调用（30 位，见 [`IMM_CALL_BODIES`]）。
pub const IMM_THUNK_BLOCK_VA: u32 = 0x6f77_2adc;
/// thunk 块步进（两块同构 6B：`FF 25` + abs32 槽）。
pub const THUNK_STRIDE: u32 = 6;

/// GDI 消费带（E-0128 三带归属：71 个 `FF 15` 位全落两带，字形带零命中）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GdiBand {
    /// W32 窗带 [`W32_BAND`]：gamma 五体/像素格式三体/BlizPlay 字幕链（21 位）。
    W32Window,
    /// OsGui 带 [`OSGUI_BAND`]：COs* Win32 控件族绘制（50 位）。
    OsGui,
}

/// 一个 GDI 消费体：函数 VA × 所属带 × 消费的导入名（E-0128 §7 归含体表，
/// 27 体；与 [`GDI_SLOT_CONSUMERS`] 逆表双录互锁）。
pub struct GdiConsumer {
    pub fn_va: u32,
    pub band: GdiBand,
    pub imports: &'static [&'static str],
}

/// GDI 归含体正表（fn → 消费导入；E-0128 事实①全量 71 位归 27 体，缺 0）。
pub const GDI_CONSUMERS: [GdiConsumer; 27] = [
    GdiConsumer {
        fn_va: 0x6f0e_74e0,
        band: GdiBand::W32Window,
        imports: &["GetDeviceGammaRamp"],
    },
    GdiConsumer {
        fn_va: 0x6f0e_7750,
        band: GdiBand::W32Window,
        imports: &["SetDeviceGammaRamp"],
    },
    GdiConsumer {
        fn_va: 0x6f0e_7910,
        band: GdiBand::W32Window,
        imports: &["SetDeviceGammaRamp"],
    },
    GdiConsumer {
        fn_va: 0x6f0e_8c70,
        band: GdiBand::W32Window,
        imports: &[
            "SelectObject",
            "SetBkColor",
            "SetTextAlign",
            "SetTextColor",
            "TextOutW",
        ],
    },
    GdiConsumer {
        fn_va: 0x6f0e_8ee0,
        band: GdiBand::W32Window,
        imports: &["CreateFontA", "GetStockObject"],
    },
    GdiConsumer {
        fn_va: 0x6f0e_9720,
        band: GdiBand::W32Window,
        imports: &["SetDeviceGammaRamp"],
    },
    GdiConsumer {
        fn_va: 0x6f0e_9db0,
        band: GdiBand::W32Window,
        imports: &["GetDeviceGammaRamp", "SetDeviceGammaRamp"],
    },
    GdiConsumer {
        fn_va: 0x6f0e_a020,
        band: GdiBand::W32Window,
        imports: &["DeleteObject", "GetStockObject"],
    },
    GdiConsumer {
        fn_va: 0x6f0e_be20,
        band: GdiBand::W32Window,
        imports: &["GetDeviceCaps"],
    },
    GdiConsumer {
        fn_va: 0x6f0e_beb0,
        band: GdiBand::W32Window,
        imports: &["ChoosePixelFormat", "DescribePixelFormat", "SetPixelFormat"],
    },
    GdiConsumer {
        fn_va: 0x6f14_85b0,
        band: GdiBand::OsGui,
        imports: &["FillRgn", "GetStockObject"],
    },
    GdiConsumer {
        fn_va: 0x6f14_8ae0,
        band: GdiBand::OsGui,
        imports: &["DeleteObject"],
    },
    GdiConsumer {
        fn_va: 0x6f14_a500,
        band: GdiBand::OsGui,
        imports: &["GetTextExtentPoint32A", "SelectObject"],
    },
    GdiConsumer {
        fn_va: 0x6f14_bdc0,
        band: GdiBand::OsGui,
        imports: &["DeleteObject"],
    },
    GdiConsumer {
        fn_va: 0x6f14_c000,
        band: GdiBand::OsGui,
        imports: &[
            "CreateSolidBrush",
            "DeleteObject",
            "GetBkColor",
            "SetTextColor",
        ],
    },
    GdiConsumer {
        fn_va: 0x6f14_c0f0,
        band: GdiBand::OsGui,
        imports: &[
            "CombineRgn",
            "CreateRectRgnIndirect",
            "CreateSolidBrush",
            "DeleteObject",
            "FillRgn",
            "GetBkColor",
            "SetBkMode",
        ],
    },
    GdiConsumer {
        fn_va: 0x6f14_c1d0,
        band: GdiBand::OsGui,
        imports: &[
            "CreatePen",
            "CreateSolidBrush",
            "DeleteObject",
            "GetBkColor",
            "GetTextExtentPoint32A",
            "LineTo",
            "MoveToEx",
            "SelectObject",
            "SetTextColor",
        ],
    },
    GdiConsumer {
        fn_va: 0x6f14_d030,
        band: GdiBand::OsGui,
        imports: &["SetBkColor", "SetTextColor"],
    },
    GdiConsumer {
        fn_va: 0x6f14_d0b0,
        band: GdiBand::OsGui,
        imports: &["SetBkColor", "SetTextColor"],
    },
    GdiConsumer {
        fn_va: 0x6f14_f3b0,
        band: GdiBand::OsGui,
        imports: &["DeleteObject"],
    },
    GdiConsumer {
        fn_va: 0x6f14_fa60,
        band: GdiBand::OsGui,
        imports: &["GetStockObject"],
    },
    GdiConsumer {
        fn_va: 0x6f14_fb80,
        band: GdiBand::OsGui,
        imports: &["DeleteObject"],
    },
    GdiConsumer {
        fn_va: 0x6f14_fbd0,
        band: GdiBand::OsGui,
        imports: &["DeleteObject"],
    },
    GdiConsumer {
        fn_va: 0x6f14_fd80,
        band: GdiBand::OsGui,
        imports: &["DeleteObject"],
    },
    GdiConsumer {
        fn_va: 0x6f14_fe50,
        band: GdiBand::OsGui,
        imports: &["DeleteObject"],
    },
    GdiConsumer {
        fn_va: 0x6f15_0e30,
        band: GdiBand::OsGui,
        imports: &["CreateDIBitmap"],
    },
    GdiConsumer {
        fn_va: 0x6f15_23c0,
        band: GdiBand::OsGui,
        imports: &["CreateDIBitmap"],
    },
];

/// 槽级逆表（导入名 → 引用体 VA 列表；E-0128 §7 槽级，摘要字母序）——与
/// [`GDI_CONSUMERS`] **独立双录**，测试互逆校验（任一侧转录错位即红）。
pub const GDI_SLOT_CONSUMERS: [(&str, &[u32]); GDI32_IMPORT_COUNT] = [
    ("ChoosePixelFormat", &[0x6f0e_beb0]),
    ("CombineRgn", &[0x6f14_c0f0]),
    ("CreateDIBitmap", &[0x6f15_0e30, 0x6f15_23c0]),
    ("CreateFontA", &[0x6f0e_8ee0]),
    ("CreatePen", &[0x6f14_c1d0]),
    ("CreateRectRgnIndirect", &[0x6f14_c0f0]),
    ("CreateSolidBrush", &[0x6f14_c000, 0x6f14_c0f0, 0x6f14_c1d0]),
    (
        "DeleteObject",
        &[
            0x6f0e_a020,
            0x6f14_8ae0,
            0x6f14_bdc0,
            0x6f14_c000,
            0x6f14_c0f0,
            0x6f14_c1d0,
            0x6f14_f3b0,
            0x6f14_fb80,
            0x6f14_fbd0,
            0x6f14_fd80,
            0x6f14_fe50,
        ],
    ),
    ("DescribePixelFormat", &[0x6f0e_beb0]),
    ("FillRgn", &[0x6f14_85b0, 0x6f14_c0f0]),
    ("GetBkColor", &[0x6f14_c000, 0x6f14_c0f0, 0x6f14_c1d0]),
    ("GetDeviceCaps", &[0x6f0e_be20]),
    ("GetDeviceGammaRamp", &[0x6f0e_74e0, 0x6f0e_9db0]),
    (
        "GetStockObject",
        &[0x6f0e_8ee0, 0x6f0e_a020, 0x6f14_85b0, 0x6f14_fa60],
    ),
    ("GetTextExtentPoint32A", &[0x6f14_a500, 0x6f14_c1d0]),
    ("LineTo", &[0x6f14_c1d0]),
    ("MoveToEx", &[0x6f14_c1d0]),
    ("SelectObject", &[0x6f0e_8c70, 0x6f14_a500, 0x6f14_c1d0]),
    ("SetBkColor", &[0x6f0e_8c70, 0x6f14_d030, 0x6f14_d0b0]),
    ("SetBkMode", &[0x6f14_c0f0]),
    (
        "SetDeviceGammaRamp",
        &[0x6f0e_7750, 0x6f0e_7910, 0x6f0e_9720, 0x6f0e_9db0],
    ),
    ("SetPixelFormat", &[0x6f0e_beb0]),
    ("SetTextAlign", &[0x6f0e_8c70]),
    (
        "SetTextColor",
        &[
            0x6f0e_8c70,
            0x6f14_c000,
            0x6f14_c1d0,
            0x6f14_d030,
            0x6f14_d0b0,
        ],
    ),
    ("TextOutW", &[0x6f0e_8c70]),
];

/// `FUN_6f0e8ee0`（全档唯一 CreateFontA 引用体）的 GetACP→charset 映射
/// （E-0128 事实① 汇编级表）。**936（GB2312 码页）→0x88 CHINESEBIG5 是原版
/// quirk：GB2312_CHARSET(0x86) 全档不用**；表外码页走失败回退
/// `GetStockObject(0x11)`=DEFAULT_GUI_FONT。
pub const CHARSET_BY_ACP: [(u32, u32); 9] = [
    (949, 0x81),  // HANGUL_CHARSET
    (874, 0xde),  // THAI_CHARSET
    (932, 0x80),  // SHIFTJIS_CHARSET
    (936, 0x88),  // CHINESEBIG5_CHARSET —— quirk（非 0x86 GB2312）
    (1250, 0xee), // EASTEUROPE_CHARSET
    (950, 0x88),  // CHINESEBIG5_CHARSET
    (1251, 0xcc), // RUSSIAN_CHARSET
    (1252, 0x00), // ANSI_CHARSET
    (1254, 0xa2), // TURKISH_CHARSET
];

/// 码表外码页的回退 stock 对象（DEFAULT_GUI_FONT）。
pub const FALLBACK_STOCK_OBJECT: u32 = 0x11;

/// CreateFontA 实参面：高度 30、charset=码页映射、输出精度 2=OUT_TT_PRECIS、
/// 其余参数 0、**face=NULL（无字体名，按码页要任意 TrueType）**。
pub const CREATE_FONT_HEIGHT: i32 = 0x1e;
pub const CREATE_FONT_OUT_PRECISION: u32 = 2;

/// BlizPlay 启动窗字幕链三体（E-0128 事实①）：
/// `FUN_6f0e9db0`（BlizPlay 窗）→ [`CAPTIONS_PAINT_FN`]（唯一调
/// [`CREATE_FONT_FN`]）。
pub const CAPTIONS_PAINT_FN: u32 = 0x6f0e_8c70;
/// 全档唯一 CreateFontA 引用体（caller 0x6f0ea0e7 ∈ FUN_6f0ea020 553B）。
pub const CREATE_FONT_FN: u32 = 0x6f0e_8ee0;
/// "DrawCaptions\n" 串的文件偏移（.rdata；`OutputDebugStringA` 调用在
/// [`CAPTIONS_PAINT_FN`] 体内）。
pub const DRAW_CAPTIONS_FILE_OFF: usize = 9_825_704;
/// DrawCaptions 体的 `SetTextAlign(6)`（TA_CENTER；黑底白字居中逐行）。
pub const CAPTIONS_TEXT_ALIGN: u32 = 6;

/// OsGui 带五类 COs* 控件 vtable 绑定（零桥 RTTI 定名；槽地址=基址+槽号×4；
/// E-0128 §9）。
pub struct OsGuiBinding {
    pub class: &'static str,
    pub vtable_base: u32,
    pub slot: u32,
    pub fn_va: u32,
}

/// OsGui vtable 绑定 6 位（COsKeyChooser 双槽；其余各 1 槽）。
pub const OSGUI_VTABLE_BINDINGS: [OsGuiBinding; 6] = [
    OsGuiBinding {
        class: "COsImageButton",
        vtable_base: 0x6f96_23ac,
        slot: 1,
        fn_va: 0x6f14_bdc0,
    },
    OsGuiBinding {
        class: "COsStaticText",
        vtable_base: 0x6f96_2414,
        slot: 6,
        fn_va: 0x6f14_d0b0,
    },
    OsGuiBinding {
        class: "COsTextButton",
        vtable_base: 0x6f96_2798,
        slot: 5,
        fn_va: 0x6f14_c1d0,
    },
    OsGuiBinding {
        class: "COsStaticBox",
        vtable_base: 0x6f96_27fc,
        slot: 5,
        fn_va: 0x6f14_c0f0,
    },
    OsGuiBinding {
        class: "COsKeyChooser",
        vtable_base: 0x6f96_2b1c,
        slot: 5,
        fn_va: 0x6f14_c000,
    },
    OsGuiBinding {
        class: "COsKeyChooser",
        vtable_base: 0x6f96_2b1c,
        slot: 6,
        fn_va: 0x6f14_d030,
    },
];

/// 1bpp 掩码制造体（CreateDIBitmap 两体之一）：`Ordinal_401(0x30,"W32\OsGui.cpp",
/// 0xf29)` 断言带 BITMAPINFOHEADER(1bpp,负高)+4bpp 源逐像素折叠。
pub const OSGUI_MASK_BITMAP_FN: u32 = 0x6f15_23c0;

// --- IMM32 消费面（E-0128 事实②：EditBox 族 IME 支持，与 E-0108 互证） ---

/// 槽 24 体（763B）：GetContext/GetCompositionStringA×2/ReleaseContext——
/// WM 0x10f IME 组字取串（E-0108 槽位收口）。
pub const IME_COMPOSITION_FN: u32 = 0x6f0a_f490;
/// 候选面体（576B）：GetContext/GetCandidateListA×4/NotifyIME×2/ReleaseContext。
pub const IME_CANDIDATE_FN: u32 = 0x6f0a_fe20;
/// 组字读取体（757B）：GetContext/GetCompositionStringA×4/ReleaseContext×4。
pub const IME_COMPOSITION_READER_FN: u32 = 0x6f0b_0770;
/// 槽 68 体（249B）：GetContext/GetOpenStatus/GetConversionStatus/ReleaseContext×2
/// ——IME 指示（GetACP 码页选状态串）。
pub const IME_INDICATOR_FN: u32 = 0x6f0b_1120;
/// AssociateContextEx 三小体（0x6f153xxx=第二消息泵带，E-0106 同带）。
pub const IMM_ASSOC_EX_FN: u32 = 0x6f15_3260;
/// AssociateContext 双体（28B/43B/21B 三小体之二）。
pub const IMM_ASSOC_FN: u32 = 0x6f15_3280;
/// AssociateContext 三小体之三（21B）。
pub const IMM_ASSOC_SMALL_FN: u32 = 0x6f15_34e0;

/// EditBox 族五类 × 槽 24/68 的 vtable 槽位（槽地址直录；零桥 RTTI 定名；
/// E-0128 §8——IMM32 全部消费面=EditBox 族输入控件 IME 支持）。
pub struct ImmVtableSlot {
    pub class: &'static str,
    pub slot: u32,
    pub slot_va: u32,
    pub fn_va: u32,
}

/// IMM 消费体 vtable 十位（5 类 × 槽 24/68）。
pub const IMM_VTABLE_SLOTS: [ImmVtableSlot; 10] = [
    ImmVtableSlot {
        class: "CEditBox",
        slot: 24,
        slot_va: 0x6f95_bd1c,
        fn_va: IME_COMPOSITION_FN,
    },
    ImmVtableSlot {
        class: "CGlueEditBoxWar3",
        slot: 24,
        slot_va: 0x6f97_6154,
        fn_va: IME_COMPOSITION_FN,
    },
    ImmVtableSlot {
        class: "CSlashChatBox",
        slot: 24,
        slot_va: 0x6f97_72d8,
        fn_va: IME_COMPOSITION_FN,
    },
    ImmVtableSlot {
        class: "CBattleNetChatEditBox",
        slot: 24,
        slot_va: 0x6f97_e254,
        fn_va: IME_COMPOSITION_FN,
    },
    ImmVtableSlot {
        class: "CChatEditBox",
        slot: 24,
        slot_va: 0x6f98_fbdc,
        fn_va: IME_COMPOSITION_FN,
    },
    ImmVtableSlot {
        class: "CEditBox",
        slot: 68,
        slot_va: 0x6f95_bdcc,
        fn_va: IME_INDICATOR_FN,
    },
    ImmVtableSlot {
        class: "CGlueEditBoxWar3",
        slot: 68,
        slot_va: 0x6f97_6204,
        fn_va: IME_INDICATOR_FN,
    },
    ImmVtableSlot {
        class: "CSlashChatBox",
        slot: 68,
        slot_va: 0x6f97_7388,
        fn_va: IME_INDICATOR_FN,
    },
    ImmVtableSlot {
        class: "CBattleNetChatEditBox",
        slot: 68,
        slot_va: 0x6f97_e304,
        fn_va: IME_INDICATOR_FN,
    },
    ImmVtableSlot {
        class: "CChatEditBox",
        slot: 68,
        slot_va: 0x6f98_fc8c,
        fn_va: IME_INDICATOR_FN,
    },
];

/// 一个 IMM 消费体：体 VA/大小 × 期望导入多重集 × 30 个 `E8→thunk` 调用位
/// 逐址（E-0128 §8；测试按目标 thunk 归名统计多重集比对）。
pub struct ImmCallBody {
    pub fn_va: u32,
    pub size: u32,
    pub imports: &'static [&'static str],
    pub sites: &'static [u32],
}

/// IMM 七消费体（30 位全量归含体，缺 0）。
pub const IMM_CALL_BODIES: [ImmCallBody; 7] = [
    ImmCallBody {
        fn_va: IME_COMPOSITION_FN,
        size: 763,
        imports: &[
            "ImmGetContext",
            "ImmGetCompositionStringA",
            "ImmGetCompositionStringA",
            "ImmReleaseContext",
        ],
        sites: &[0x6f0a_f582, 0x6f0a_f5cc, 0x6f0a_f660, 0x6f0a_f6d5],
    },
    ImmCallBody {
        fn_va: IME_CANDIDATE_FN,
        size: 576,
        imports: &[
            "ImmGetContext",
            "ImmGetCandidateListA",
            "ImmGetCandidateListA",
            "ImmGetCandidateListA",
            "ImmGetCandidateListA",
            "ImmNotifyIME",
            "ImmNotifyIME",
            "ImmReleaseContext",
        ],
        sites: &[
            0x6f0a_fe48,
            0x6f0a_fe82,
            0x6f0a_feb3,
            0x6f0a_fec4,
            0x6f0a_fee6,
            0x6f0a_fef1,
            0x6f0a_ff34,
            0x6f0b_0044,
        ],
    },
    ImmCallBody {
        fn_va: IME_COMPOSITION_READER_FN,
        size: 757,
        imports: &[
            "ImmGetContext",
            "ImmGetCompositionStringA",
            "ImmGetCompositionStringA",
            "ImmGetCompositionStringA",
            "ImmGetCompositionStringA",
            "ImmReleaseContext",
            "ImmReleaseContext",
            "ImmReleaseContext",
            "ImmReleaseContext",
        ],
        sites: &[
            0x6f0b_0780,
            0x6f0b_0799,
            0x6f0b_07ad,
            0x6f0b_07fe,
            0x6f0b_082a,
            0x6f0b_08b3,
            0x6f0b_08dc,
            0x6f0b_0a08,
            0x6f0b_0a45,
        ],
    },
    ImmCallBody {
        fn_va: IME_INDICATOR_FN,
        size: 249,
        imports: &[
            "ImmGetContext",
            "ImmGetOpenStatus",
            "ImmGetConversionStatus",
            "ImmReleaseContext",
            "ImmReleaseContext",
        ],
        sites: &[
            0x6f0b_1153,
            0x6f0b_1163,
            0x6f0b_117e,
            0x6f0b_11e1,
            0x6f0b_120d,
        ],
    },
    ImmCallBody {
        fn_va: IMM_ASSOC_EX_FN,
        size: 28,
        imports: &["ImmAssociateContextEx"],
        sites: &[0x6f15_326c],
    },
    ImmCallBody {
        fn_va: IMM_ASSOC_FN,
        size: 43,
        imports: &["ImmAssociateContext", "ImmAssociateContext"],
        sites: &[0x6f15_329c, 0x6f15_32a5],
    },
    ImmCallBody {
        fn_va: IMM_ASSOC_SMALL_FN,
        size: 21,
        imports: &["ImmAssociateContext"],
        sites: &[0x6f15_34ea],
    },
];

/// IMM 消费体的代码 caller 位（E-0128 §13；(被调, caller) 对；vtable 挂接对
/// 另见 [`IMM_VTABLE_SLOTS`]）。0x6f0afxxx caller 带=EditBox 带内。
pub const IMM_CALLERS: [(u32, u32); 9] = [
    (IME_CANDIDATE_FN, 0x6f0a_f714),
    (IME_COMPOSITION_READER_FN, 0x6f0a_f6e8),
    (CREATE_FONT_FN, 0x6f0e_a0e7),
    (IMM_ASSOC_EX_FN, 0x6f05_9a80),
    (IMM_ASSOC_FN, 0x6f0a_edb1),
    (IMM_ASSOC_FN, 0x6f0a_f405),
    (IMM_ASSOC_FN, 0x6f0a_f485),
    (IMM_ASSOC_FN, 0x6f0a_fb50),
    (IMM_ASSOC_FN, 0x6f0a_fba5),
];

// --- 栅格化路径定案面（E-0128 事实③④：自有引擎 GxuFontUtil） ---

/// GxuFont/CGxFont 字形带下界（带内 GDI/IMM 引用位=0）。
pub const GLYPH_BAND_LO: u32 = 0x6f0c_0000;
/// 字形带上界（不含）。
pub const GLYPH_BAND_HI: u32 = 0x6f0e_4000;
/// W32 窗带（gamma 五体 0x6f0e74e0..0x6f0e79xx/像素格式/BlizPlay 字幕链）。
pub const W32_BAND: (u32, u32) = (0x6f0e_7000, 0x6f0e_c000);
/// OsGui 带（COs* 控件族；上界让位第二消息泵带 0x6f153xxx）。
pub const OSGUI_BAND: (u32, u32) = (0x6f14_8000, 0x6f15_3000);
/// W32 窗带 GDI 引用位数（E-0128 五带分布 21）。
pub const W32_BAND_REF_COUNT: usize = 21;
/// OsGui 带 GDI 引用位数（五带分布 50）。
pub const OSGUI_BAND_REF_COUNT: usize = 50;

/// 字形轮廓/字库安装族——全描述符零静态导入的 12 名单（测试活档复核；
/// GDI 字形轮廓提取与字库安装管道不在导入面）。
pub const ABSENT_GLYPH_PIPELINE_IMPORTS: [&str; 12] = [
    "GetGlyphOutlineA",
    "GetGlyphOutlineW",
    "ExtTextOutA",
    "ExtTextOutW",
    "AddFontResourceA",
    "AddFontResourceW",
    "AddFontResourceExA",
    "AddFontResourceExW",
    "EnumFontFamiliesA",
    "EnumFontFamiliesW",
    "EnumFontFamiliesExA",
    "EnumFontFamiliesExW",
];

/// atlas 对象挂点（IGxuFontGlyph.cpp：atlas 指针在 this+0x54）。
pub const ATLAS_PTR_OFF: u32 = 0x54;
/// atlas 字段：宽。
pub const ATLAS_WIDTH_OFF: u32 = 0x4c;
/// atlas 字段：高。
pub const ATLAS_HEIGHT_OFF: u32 = 0x50;
/// atlas 字段：深。
pub const ATLAS_DEPTH_OFF: u32 = 0x54;
/// atlas 字段：位图数据。
pub const ATLAS_DATA_OFF: u32 = 0x58;
/// 字形 metrics ×0.015625=1/64（TrueType 26.6 定点→float）。
pub const GLYPH_METRICS_SCALE: f32 = 1.0 / 64.0;

/// GLYPHBITMAPDATA TSHashTable RTTI 三址（引擎自有字形位图哈希表）。
pub const GLYPHBITMAPDATA_RTTI: [u32; 3] = [0x6fb7_df90, 0x6fb7_e078, 0x6fb7_e174];

/// `truetype` 死串 VA（.text abs32 引用=0——不构成内嵌 FreeType 的证据；
/// 来源未决⑤：版本资源/调试残留两候选）。
pub const TRUETYPE_STR_VA: u32 = 0x6fa6_2ee4;

/// CGxFont 创建入口（`Ordinal_401(0x2c8,"_AUCGxFont_")`；E-0096 未决②收口体）。
pub const CGXFONT_CREATE_FN: u32 = 0x6f0c_ebd0;
/// CGxFont 键装载体（键 `sprintf` 格式表 DAT_6f95193c → +0xac；像素高钳
/// ≤0x20 → +0xa4；face 装载链起点）。
pub const CGXFONT_KEY_LOAD_FN: u32 = 0x6f0d_a530;
/// face 装载编排体——E-0150 汇编级收口（267B/18 块：查缓存→Storm 开档整读→
/// FT_Select_Charmap(UNICODE)→池分配→ctor→名字注册→池登记；编排详注见末段）。
pub const FACE_LOAD_FN: u32 = 0x6f0e_1bd0;
/// face 装载内层体——E-0150 定性=**face 度量初始化**（像素高钳/em→像素缩放；
/// 语义常量见末段 [`FACE_METRIC_INIT_FN`]，同 VA 双名：本名保留供 E-0128
/// band_bodies 域断言引用）。
pub const FACE_LOAD_INNER_FN: u32 = 0x6f0e_1200;
/// 字形装载体（IGxuFont.h；被调=atlas 物化体）。
pub const GLYPH_LOAD_FN: u32 = 0x6f0d_9360;
/// atlas 物化体（IGxuFontGlyph.cpp:0x6c/0x95；atlas this+0x54 + metrics ×1/64）。
pub const ATLAS_MATERIALIZE_FN: u32 = 0x6f0e_2b10;
/// 字形 run 顶点收尾体（遍历页面表逐 run 逐顶点加原点 {this+0x34,+0x38}；
/// 旗标 +0x70&0x80 时 z 偏 -1.0=斜体切变尾处理）。
pub const GLYPH_RUN_VERTEX_FN: u32 = 0x6f0d_6650;
/// 字宽计量体（缓存查 FUN_6f0ddeb0/建项 FUN_6f0dc2e0；缩放 +0x1c4）。
pub const GLYPH_WIDTH_FN: u32 = 0x6f0d_76d0;
/// [`GLYPH_WIDTH_FN`] 体内的 locale 旗标读者址（E-0096 七读者集第八位）。
pub const GLYPH_WIDTH_LOCALE_READER_VA: u32 = 0x6f0d_77ae;
/// kerning 对查询体（key=char1<<16|char2，双哈希 {this+0x38,+0x40}）。
pub const GLYPH_KERNING_FN: u32 = 0x6f0d_7870;
/// 字形缓存槽获取/逐出体（8 页槽 {this+0x1c8, stride 0x20}；满则逐出；
/// `Ordinal_401(0x5c,"GxuFontUtil.cpp",0x683)` 节点分配）。
pub const GLYPH_CACHE_SLOT_FN: u32 = 0x6f0d_d110;
/// 字形缓存页槽数。
pub const GLYPH_CACHE_PAGES: u32 = 8;
/// 字形缓存页槽步进。
pub const GLYPH_CACHE_PAGE_STRIDE: u32 = 0x20;
/// CGxString 池获取体（`Ordinal_401(0x8c,"_AUCGxString_")`）。
pub const CGXSTRING_POOL_FN: u32 = 0x6f0d_94f0;
/// CGxString 全局池（空/非空双分支）。
pub const CGXSTRING_POOL_ADDR: u32 = 0x6fbb_6594;

/// GetACP→charset 查表；表外返回 `None`（调用方走 [`FALLBACK_STOCK_OBJECT`] 回退）。
pub fn charset_for_acp(acp: u32) -> Option<u32> {
    CHARSET_BY_ACP
        .iter()
        .find(|(a, _)| *a == acp)
        .map(|(_, c)| *c)
}

/// 按 GDI 导入名取消费体 VA 列表（逆表直查；无消费者=死导入——
/// E-0128 定案 GDI32 25 无死导入，恒非空）。
pub fn gdi_consumers_of(name: &str) -> Option<&'static [u32]> {
    GDI_SLOT_CONSUMERS
        .iter()
        .find(|(n, _)| *n == name)
        .map(|(_, fns)| *fns)
}
