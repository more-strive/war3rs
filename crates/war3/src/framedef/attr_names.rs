//! 属性名映射第五面（E-0079：ATTR_TOKEN_NAMES[154]+attr_token_name）+属性值读法族第六面（E-0103：AttrReadFamily+ATTR_HANDLER_READ_FAMILIES）。
use super::attr_dispatch::ATTR_ENTRIES;

// ---------------------------------------------------------------------------
// 第五面：属性 token → 关键字名映射（E-0079，消费 E-0069 名单 + E-0086 字典）。
// ---------------------------------------------------------------------------

/// .rdata token→显示名字典表基址（E-0079 活档直读定案：78 条 × 24B，每条
/// **三个** `{名指针@+j*8, 列值@+j*8+4}` 对（j=0..2），共 234 槽，列值域
/// 0x101..0x1ea 严格连续 +1；**列值 = 词法 token + 1**（154 属性名 + 抽查锚
/// 全体均匀 +1 互证）——勘误 E-0011「{名1,token,名2}/名2=token+1/每条+3」与
/// E-0086「存值 T=名2 的 token、名1=T−1」的 2 槽错读：彼等口径恰好把 +1 位移
/// 抵消回词法域，token 结论不受影响、布局描述失效。条目 0 为三标签行
/// 'Literal Long/Float/String'（列值 0x101..0x103 = 词法字面量类显示名）。
pub const ATTR_DICT_VA: u32 = 0x6f95_8634;
/// 字典条目步进（字节）。
pub const ATTR_DICT_STRIDE: u32 = 24;
/// 字典条目数（每条 3 槽，见 [`ATTR_DICT_SLOTS`]）。
pub const ATTR_DICT_COUNT: u32 = 78;
/// 字典总槽位（名↔列值对），= 列值域宽度 0x101..0x1ea。
pub const ATTR_DICT_SLOTS: u32 = 234;

/// 154 个去重属性 token 的关键字名，按 token 升序（二分查询前提，测试另有
/// 严格升序断言）。
///
/// 名单源 E-0069：DFA trie 全接受串枚举 ∩ .rdata 字典 = 154/154 回环；
/// [`ATTR_ENTRIES`] 170 条共 154 个去重 token，全员有名（无名=零）。机械提取自
/// evidence/summaries/e0069-named-attr-map.txt 第三节（非手录），与冻结
/// Game.dll 字典表逐条活档互证见 tests/framedef_e0079.rs。
pub const ATTR_TOKEN_NAMES: &[(u32, &str)] = &[
    (0x117, "Frame"),
    (0x119, "Texture"),
    (0x11a, "String"),
    (0x11c, "Alpha"),
    (0x11f, "UseActiveContext"),
    (0x120, "Backdrop"),
    (0x121, "BackdropBackground"),
    (0x122, "BackdropTileBackground"),
    (0x123, "BackdropBackgroundInsets"),
    (0x124, "BackdropCornerFile"),
    (0x125, "BackdropCornerFlags"),
    (0x126, "BackdropCornerSize"),
    (0x127, "BackdropBackgroundSize"),
    (0x128, "BackdropLeftFile"),
    (0x129, "BackdropTopFile"),
    (0x12a, "BackdropRightFile"),
    (0x12b, "BackdropBottomFile"),
    (0x12c, "BackdropHalfSides"),
    (0x12d, "BackdropBlendAll"),
    (0x12e, "BackdropEdgeFile"),
    (0x12f, "BackdropMirrored"),
    (0x130, "BackgroundArt"),
    (0x131, "SpriteCamera"),
    (0x132, "SpriteScale"),
    (0x133, "ButtonText"),
    (0x134, "ButtonPushedTextOffset"),
    (0x135, "Camera"),
    (0x13c, "ChatDisplayScrollBar"),
    (0x13d, "ChatDisplayEditBox"),
    (0x13e, "ChatDisplayLineHeight"),
    (0x13f, "ChatDisplayBorderSize"),
    (0x140, "ListButtonBorderSize"),
    (0x141, "Checked"),
    (0x142, "CheckBoxCheckHighlight"),
    (0x143, "CheckBoxDisabledCheckHighlight"),
    (0x145, "ControlArt"),
    (0x146, "ControlStyle"),
    (0x147, "ControlBackdrop"),
    (0x148, "ControlPushedBackdrop"),
    (0x149, "ControlDisabledBackdrop"),
    (0x14a, "ControlDisabledPushedBackdrop"),
    (0x14b, "ControlFocusHighlight"),
    (0x14c, "ControlMouseOverHighlight"),
    (0x14d, "ControlShortcutKey"),
    (0x151, "CursorSprite"),
    (0x152, "DecorateFileNames"),
    (0x153, "DialogBackdrop"),
    (0x154, "DialogOkButton"),
    (0x155, "DialogCancelButton"),
    (0x156, "Dimensions"),
    (0x157, "DoNotRegisterName"),
    (0x158, "EditBorderSize"),
    (0x159, "EditCursorColor"),
    (0x15a, "EditText"),
    (0x15b, "EditTextColor"),
    (0x15c, "EditTextOffset"),
    (0x15d, "EditTextFrame"),
    (0x15e, "EditTextHeight"),
    (0x15f, "EditMaxChars"),
    (0x160, "EditSetFocus"),
    (0x161, "EditHighlightInitial"),
    (0x162, "EditHighlightColor"),
    (0x169, "FogList"),
    (0x16b, "Font"),
    (0x16c, "FontColor"),
    (0x16d, "FontHeight"),
    (0x16e, "FontHighlightColor"),
    (0x16f, "FontDisabledColor"),
    (0x170, "FontJustificationH"),
    (0x171, "FontJustificationV"),
    (0x172, "FontJustificationOffset"),
    (0x173, "FontShadowColor"),
    (0x174, "FontShadowOffset"),
    (0x17b, "FontFlags"),
    (0x17c, "FontCharSpacing"),
    (0x17d, "FrameFont"),
    (0x17e, "FrameStyle"),
    (0x17f, "GridInsets"),
    (0x180, "Height"),
    (0x181, "HighlightColor"),
    (0x182, "HighlightType"),
    (0x183, "HighlightAlphaFile"),
    (0x184, "HighlightAlphaMode"),
    (0x185, "HighlightOutlineOffset"),
    (0x186, "HighlightZPos"),
    (0x187, "HighlightBorderSize"),
    (0x188, "HitRectInsets"),
    (0x189, "ID"),
    (0x18c, "Layer"),
    (0x18d, "LayerStyle"),
    (0x191, "LightList"),
    (0x197, "ListBoxItem"),
    (0x19a, "ListBoxBorder"),
    (0x19b, "ListBoxStyle"),
    (0x19c, "ListBoxItemHeight"),
    (0x19d, "ListBoxScrollBar"),
    (0x19e, "SelectedColor"),
    (0x19f, "FocusColor"),
    (0x1a0, "MenuItemHeight"),
    (0x1a1, "MenuTextHighlightColor"),
    (0x1a2, "MenuFontHeight"),
    (0x1a3, "MenuBorder"),
    (0x1a4, "MenuItem"),
    (0x1a5, "MessageFrameInsets"),
    (0x1a6, "MessageFrameStyle"),
    (0x1a7, "MessageFrameGap"),
    (0x1ac, "PopupTitleFrame"),
    (0x1ad, "PopupArrowFrame"),
    (0x1ae, "PopupMenuFrame"),
    (0x1af, "PopupButtonInset"),
    (0x1b0, "ScrollBarIncButtonArt"),
    (0x1b1, "ScrollBarIncButtonFrame"),
    (0x1b2, "ScrollBarDecButtonArt"),
    (0x1b3, "ScrollBarDecButtonFrame"),
    (0x1b4, "RadioItem"),
    (0x1b5, "MaxScroll"),
    (0x1b6, "MinScroll"),
    (0x1b7, "SetAllPoints"),
    (0x1b8, "SetPoint"),
    (0x1c3, "SliderThumbButtonArt"),
    (0x1c4, "SliderMinValue"),
    (0x1c5, "SliderMaxValue"),
    (0x1c6, "SliderStepSize"),
    (0x1c7, "SliderInitialValue"),
    (0x1c8, "SliderLayoutHorizontal"),
    (0x1c9, "SliderLayoutVertical"),
    (0x1ca, "SliderIsContinuous"),
    (0x1cb, "SliderThumbButtonFrame"),
    (0x1cc, "TextAreaScrollBar"),
    (0x1cd, "TextAreaLineHeight"),
    (0x1ce, "TextAreaLineGap"),
    (0x1cf, "TextAreaInset"),
    (0x1d0, "TextAreaMaxLines"),
    (0x1d1, "Values"),
    (0x1d2, "StatusBarSprite"),
    (0x1d3, "TextMode"),
    (0x1d4, "TabFocusPush"),
    (0x1d5, "TabFocusDefault"),
    (0x1d6, "TabFocusNext"),
    (0x1d7, "TabFocusCurrent"),
    (0x1d8, "Text"),
    (0x1d9, "TextLength"),
    (0x1db, "ToolTip"),
    (0x1de, "UseBackdrop"),
    (0x1df, "UseHighlight"),
    (0x1e0, "Width"),
    (0x1e2, "DisabledTexture"),
    (0x1e3, "NormalTexture"),
    (0x1e4, "PushedTexture"),
    (0x1e5, "CheckedTexture"),
    (0x1e6, "BarTexture"),
    (0x1e7, "DisabledText"),
    (0x1e8, "NormalText"),
    (0x1e9, "HighlightText"),
];

/// 查属性 token 的关键字名（154 去重 token 全员有名）。语句级关键字
/// （INHERITS/WITHCHILDREN 等）不在属性注册表，本表不载——它们的字典裁决
/// 锚见 tests/framedef_e0079.rs。
pub fn attr_token_name(token: u32) -> Option<&'static str> {
    ATTR_TOKEN_NAMES
        .binary_search_by_key(&token, |&(t, _)| t)
        .ok()
        .map(|i| ATTR_TOKEN_NAMES[i].1)
}

// ---------------------------------------------------------------------------
// 第六面：属性值读法族（E-0103，消费 E-0083 + E-0085 + E-0100 + E-0097）。
// ---------------------------------------------------------------------------

/// 属性值读法族——「每属性名 → 值读法」映射的族维度（E-0103）。
///
/// 分类判据全部机械可溯（tests/framedef_e0103.rs 以 E-0085 §五处理器→被调联表
/// 的被调集逐条复算对合）：
/// - 读取原语集（E-0085 事实①值读取五族）：`EXPECT`(f860/f890)、`RD_FLOAT`(f8b0：
///   0x101 浮点直采/0x100 整转浮)、`RD_STRING`(f9c0：0x102)、`RD_RAW`(f950→f910，
///   E-0100 事实①：仅整型字面量 0x100)、`NEXT`(fcf0 语句值读取原语，探测用)；
/// - 文法锚被调：`COLRD`(0x6f087fa0 颜色四值读取)、`ANCHOR`(0x6f0729c0 锚点槽扫)、
///   `ENUMTBL`（token 键 0x6f0812d0/0x6f081900/0x6f0819d0/0x6f088c60，名键
///   0x6f08a1e0/0x6f08a6e0/0x6f08a7a0——152 行表「名查表 Ordinal_508」）、
///   `ITEM_TEX`/`ITEM_TEX_AM`(0x6f07e000/0x6f07e240 纹理条目)、四块体
///   `BLOCK_{TEX,FONT,SPRITE,LAYER}`(b2c0/b770/c990/c640)、`INHERIT_APPLY`
///   (0x6f07c2b0)、`MENUHASH`(0x6f08ba30)、`SCOPE_CHK`(0x6f086e30/0x6f088990)；
/// - 存储元数（E-0085 setter 家族 SET2/MASK_SET2=2 值、SET4/MASK_SET4=4 值；
///   E-0083 §二形状列「存 [...] ×N」）定 Floats2/Floats4。
///
/// 两行以内联语句 case 文法为锚（E-0085 §三 b770 case 同名定案，处理器自身无
/// 表调被调）：0x6f08e400（t32 FontShadowColor 0x173，同名 case=颜色文法）→
/// Color；0x6f08e360（t32 FontJustificationH 0x170，同名 case=JustH token 枚举）
/// → EnumByToken。其余 104 行纯被调集机械派生。
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum AttrReadFamily {
    /// 无值旗标：被调仅 `EXPECT`（E-0083 事实③旗标类恒置 1；属性出现即置位）。
    Flag,
    /// 无型约束原始读取：`RD_RAW` 独占（f950→f910；E-0100 事实①仅整型字面量
    /// 0x100，语料面必须整数——语料断言见 tests/framedef_e0103.rs）。
    Raw,
    /// 单浮点：`RD_FLOAT` 独占且单值存储（0x101 浮点/0x100 整转浮，E-0085 f8b0）。
    Float,
    /// 两浮点：`RD_FLOAT` + 二值存储（SET2/MASK_SET2 或 E-0083 存×2）。
    Floats2,
    /// 四浮点：`RD_FLOAT` + 四值存储（SET4/MASK_SET4 或 E-0083 存×4；insets 形）。
    Floats4,
    /// 颜色文法 `R,G,B[,A]`（E-0085 事实②：3×ReadFloat+探测非','才消费第 4 值、
    /// A 缺省 1.0、逐字节 ARGB 包）。判据：`COLRD` 调用（E-0100 ⑦唯一调用点）
    /// 或 `RD_FLOAT`+`NEXT`+四值存储组合，或同名 b770 case 颜色锚（0x6f08e400）。
    Color,
    /// SetPoint 文法（E-0085 事实②；E-0097 raw 裁决五值 `锚, "帧名", 锚, x, y`、
    /// 锚经 ANCHOR 槽扫）。判据：`ANCHOR`(0x6f0729c0) 调用。
    SetPoint,
    /// 单串：`RD_STRING` 独占（0x102 字面量）。
    Str,
    /// 串+height 浮点（Font 文法；E-0085 §三 b770 case 0x16b「串+height」、
    /// 『Error, font name needed!』）。判据：`RD_FLOAT`+`RD_STRING` 组合且无
    /// ANCHOR/RD_RAW（成员：0x16b Font(t32)——文法定案锚；0x17d FrameFont(t1)——
    /// 同读取原语集，其 STRSET_FLAG 三参存储的其余参数语义未决，见详情档）。
    Font,
    /// 名查枚举：`RD_STRING` + 名比对表（E-0100 事实⑤：TextMode
    /// NONE/TOOLTIPONLY/PERMANENT、HighlightAlphaMode 六名、HighlightType 三名；
    /// 152 行表「名查表 Ordinal_508」）。
    EnumByName,
    /// token 查枚举：`NEXT` 直读 token + {token→值} 表（E-0100 事实⑤：
    /// MessageFrameStyle 0→0x1a8/1→0x1a9/2→0x1aa、JustH 0x178/0x179/0x17a→0/1/2、
    /// JustV 0x175/0x176/0x177→0/1/2）或 NEXT-only 内联比对（0x6f08e360，
    /// 同名 b770 case 0x170 锚；内联分支值未 dump，未决）。
    EnumByToken,
    /// 纹理条目文法 `[0x1ab 名] 串[,串]`（E-0085 §三：条目名 intern、串 scope
    /// 查命中复用/未中新对象）。判据：`ITEM_TEX`(e000)/`ITEM_TEX_AM`(e240) 调用
    /// （AM 变体含 DISABLE/BLEND/ALPHAKEY/ADD alpha 试探）。
    TexEntry,
    /// 块语句文法：处理器含四块体之一（E-0085 §三：b2c0 Backdrop/b770 Font+Text/
    /// c990 Sprite/c640 Layer）。成员：Backdrop(t1/t27)→b2c0、String(t1/t27)→b770、
    /// Layer(t27)→c640、Texture(t1/t27)→c990（E-0097 语料仲裁 corpus
    /// Texture→c990、String→b770 与被调集一致；b2c0 输入种属语料未现）。
    Block,
    /// INHERITS 模板施加（E-0085 §三 INHERIT_APPLY 0x6f07c2b0；Frame t1/t27）。
    Inherit,
    /// ListBoxItem 复合文法（E-0100 事实⑤：串+ADDEND(0x198)→-2/ADDBEGINNING
    /// (0x199)→-1/缺省 0 + SCOPE_CHK scope 引用）。专属 0x6f089870。
    ListItem,
    /// MenuItem 复合文法（E-0085 §四 MENUHASH：8B 节点 {Ordinal_507 intern 串, 值}
    /// + RD_RAW/RD_STRING）。专属 0x6f08bd80。
    MenuItem,
    /// 复合文法（多读取原语组合且逐体分段文法未在 E-0085/E-0100 定案——
    /// Camera 0x6f073c20/FogList 0x6f074280/LightList 0x6f0746b0 三体，未决项）。
    Compound,
}

/// 106 个唯一属性处理器 → 值读法族（按 fnA 升序，二分查询前提）。
///
/// 数据源：E-0085 §五处理器→被调联表（106 行全量）逐行判读 + E-0083 §二形状列
/// （存 ×N）+ E-0100 事实⑤（枚举七表键型）+ E-0085 §三（颜色/锚点/SetPoint/
/// 纹理条目/四块体文法）。每行注释载被调集判据；逐行机械复算对合见
/// tests/framedef_e0103.rs（E-0085 被调集位编解码 → 派生规则 → 与本表对合）。
///
/// 族直方图（处理器级 106）：Flag 8/Raw 9/Float 18/Floats2 7/Floats4 4/Color 6/
/// Str 28/Font 2/EnumByName 3/EnumByToken 4/TexEntry 5/SetPoint 2/Block 4/
/// Inherit 1/ListItem 1/MenuItem 1/Compound 3。按 [`ATTR_ENTRIES`] 170 条 join 的
/// 条目级直方图：Flag 20/Raw 9/Float 30/Floats2 9/Floats4 4/Color 12/Str 52/
/// Font 2/EnumByName 3/EnumByToken 4/TexEntry 9/SetPoint 2/Block 7/Inherit 2/
/// ListItem 1/MenuItem 1/Compound 3。
pub const ATTR_HANDLER_READ_FAMILIES: &[(u32, AttrReadFamily)] = &[
    // Backdrop t1/t27：[SET1, BLOCK_TEX b2c0]——Backdrop 块文法（E-0085 §三）。
    (0x6f07_3b30, AttrReadFamily::Block),
    // DoNotRegisterName/UseActiveContext：[EXPECT]——旗标（E-0083 事实③）。
    (0x6f07_3b60, AttrReadFamily::Flag),
    // ID：[EXPECT, RD_RAW]——无型原始读取（E-0100 ①仅整型字面量）。
    (0x6f07_3bc0, AttrReadFamily::Raw),
    // Camera：[EVENTREG, EXPECT, RD_FLOAT, NEXT, ERR_DUP]——复合分段文法未定案（未决）。
    (0x6f07_3c20, AttrReadFamily::Compound),
    // SetAllPoints/TabFocusDefault/TabFocusCurrent/DecorateFileNames/TabFocusPush：
    // [EXPECT]——token-switch 五条目旗标恒置 1（E-0083 事实③）。
    (0x6f07_3ee0, AttrReadFamily::Flag),
    // Width/Height t1：[MASK_SET1×2, EXPECT, RD_FLOAT]——单浮点。
    (0x6f07_4010, AttrReadFamily::Float),
    // Alpha t1：[MASK_SET1, EXPECT, RD_RAW]。
    (0x6f07_40b0, AttrReadFamily::Raw),
    // FrameStyle/CursorSprite/ToolTip/LayerStyle/TabFocusNext：[NAMEVAL×2, STRSET×3,
    // EXPECT, RD_STRING]——读取面仅串。
    (0x6f07_4130, AttrReadFamily::Str),
    // FogList：[TMPL_GET, INTERN, HASHLOOK, EXPECT×2, RD_FLOAT, RD_RAW, RD_STRING,
    // NEXT]——三读取原语复合，分段文法未定案（未决）。
    (0x6f07_4280, AttrReadFamily::Compound),
    // String t1/t27：[ARRPUSH, BLOCK_FONT b770]——String 块文法（E-0097 语料仲裁
    // corpus String→b770）。
    (0x6f07_4540, AttrReadFamily::Block),
    // Frame t1/t27：[INHERIT_APPLY 0x6f07c2b0]——INHERITS 施加（E-0085 §三）。
    (0x6f07_4570, AttrReadFamily::Inherit),
    // FrameFont t1：[NAMEVAL, STRSET_FLAG, EXPECT, RD_FLOAT, RD_STRING]——串+浮点
    // （Font 文法族；三参存储其余参数未决）。
    (0x6f07_4590, AttrReadFamily::Font),
    // LightList：[ARRLIGHT, EXPECT, RD_FLOAT, RD_RAW, NEXT]——复合（未决）。
    (0x6f07_46b0, AttrReadFamily::Compound),
    // SetPoint t1：[NODE_NEW, ANCHOR 0x6f0729c0, EXPECT, RD_FLOAT, RD_STRING, NEXT]
    // ——SetPoint 文法（E-0097 五值裁决）。
    (0x6f07_4ad0, AttrReadFamily::SetPoint),
    // SetAllPoints/DecorateFileNames t27：[EXPECT]——旗标。
    (0x6f07_4c20, AttrReadFamily::Flag),
    // Width/Height t27：[SET1×2, EXPECT, RD_FLOAT]。
    (0x6f07_4c80, AttrReadFamily::Float),
    // HitRectInsets t27：[SET4, EXPECT, RD_FLOAT]——四浮点。
    (0x6f07_4d00, AttrReadFamily::Floats4),
    // Alpha t27：[SET1, EXPECT, RD_RAW]。
    (0x6f07_4d90, AttrReadFamily::Raw),
    // Layer t27：[BLOCK_LAYER c640]——Layer 值文法 INT0..4|名 + 块语句（E-0085 §三）。
    (0x6f07_4e10, AttrReadFamily::Block),
    // SetPoint t27：[NODE_NEW, ANCHOR, EXPECT, RD_FLOAT, RD_STRING, NEXT]。
    (0x6f07_4e30, AttrReadFamily::SetPoint),
    // Texture t1/t27：[ARRPUSH, BLOCK_SPRITE c990]——Sprite 块文法（E-0097 语料
    // 仲裁 corpus Texture→c990）。
    (0x6f07_4f80, AttrReadFamily::Block),
    // UseBackdrop t27：[SET1, INHERIT_RESOLVE, EXPECT, RD_STRING]——读取面仅串
    // （INHERIT_RESOLVE 为模板名解析消费面，非读取原语）。
    (0x6f07_4fb0, AttrReadFamily::Str),
    // UseHighlight t27：[TEXHASH, ITEM_TEX_AM e240]——纹理条目文法（带 alpha 变体）。
    (0x6f07_5030, AttrReadFamily::TexEntry),
    // ControlArt t2：[EXPECT, RD_STRING, STRSET_CLEAR]。
    (0x6f08_0a80, AttrReadFamily::Str),
    // ControlBackdrop 族四条目：[EXPECT, RD_STRING, STRSET_CLEAR×4]。
    (0x6f08_0ac0, AttrReadFamily::Str),
    // ControlFocusHighlight/ControlMouseOverHighlight：[EXPECT, RD_STRING, STRSET_CLEAR×2]。
    (0x6f08_0b50, AttrReadFamily::Str),
    // ControlShortcutKey：[EXPECT, RD_STRING]。
    (0x6f08_0bb0, AttrReadFamily::Str),
    // ControlStyle：[EXPECT, RD_STRING, NAMEVAL(AUTODOWN 校验面)]。
    (0x6f08_0c30, AttrReadFamily::Str),
    // BackgroundArt t4：[EXPECT, RD_STRING, STRSET]。
    (0x6f08_0f90, AttrReadFamily::Str),
    // SpriteCamera t4：[EXPECT, RD_RAW]。
    (0x6f08_0fe0, AttrReadFamily::Raw),
    // SpriteScale t4：[EXPECT, RD_FLOAT]。
    (0x6f08_1040, AttrReadFamily::Float),
    // MessageFrameGap t5：[EXPECT, RD_FLOAT, MASK_SET1]。
    (0x6f08_1380, AttrReadFamily::Float),
    // MessageFrameStyle t5：[EXPECT, ERRLIC, NEXT, ENUMTBL 0x6f0812d0 token 键,
    // MASK_SET1]——token 查枚举（E-0100 ⑤：0→0x1a8/1→0x1a9/2→0x1aa）。
    (0x6f08_13e0, AttrReadFamily::EnumByToken),
    // FontColor/FontHighlightColor/FontDisabledColor/FontShadowColor t6：
    // [EXPECT, RD_FLOAT, NEXT, MASK_SET4×4]——颜色文法（探测第 4 值）。
    (0x6f08_1a60, AttrReadFamily::Color),
    // FontFlags t6：[EXPECT, RD_STRING, NAMEVAL(FIXEDSIZE 校验面)]。
    (0x6f08_1c30, AttrReadFamily::Str),
    // FontCharSpacing/FontHeight t6：[EXPECT, RD_FLOAT, MASK_SET1]。
    (0x6f08_1c90, AttrReadFamily::Float),
    // FontJustificationH t6：[EXPECT, ERRLIC, NEXT, ENUMTBL 0x6f081900 token 键,
    // MASK_SET1]——token 查枚举（E-0100 ⑤：0x178/0x179/0x17a→0/1/2）。
    (0x6f08_1d30, AttrReadFamily::EnumByToken),
    // FontJustificationV t6：[EXPECT, ERRLIC, NEXT, ENUMTBL 0x6f0819d0, MASK_SET1]
    // ——token 查枚举（0x175/0x176/0x177→0/1/2）。
    (0x6f08_1de0, AttrReadFamily::EnumByToken),
    // FontJustificationOffset/FontShadowOffset t6：[EXPECT, RD_FLOAT, MASK_SET2×2]
    // ——两浮点。
    (0x6f08_1e90, AttrReadFamily::Floats2),
    // Text t6：[EXPECT, RD_STRING, INTERN]。
    (0x6f08_1f50, AttrReadFamily::Str),
    // BackdropBackgroundInsets t7：[EXPECT, RD_FLOAT, SET4]——四浮点。
    (0x6f08_3540, AttrReadFamily::Floats4),
    // BackdropBackgroundSize t7：[EXPECT, RD_FLOAT, MASK_SET1]。
    (0x6f08_35f0, AttrReadFamily::Float),
    // BackdropCornerFlags t7：[EXPECT, RD_STRING, NAMEVAL(角旗 8 名校验面)]。
    (0x6f08_3650, AttrReadFamily::Str),
    // BackdropCornerSize t7：[EXPECT, RD_FLOAT, MASK_SET1]。
    (0x6f08_36a0, AttrReadFamily::Float),
    // BackdropTileBackground/HalfSides/BlendAll/Mirrored t7：[EXPECT]——旗标。
    (0x6f08_3700, AttrReadFamily::Flag),
    // BackdropBackground/CornerFile/LeftFile/TopFile/RightFile/BottomFile/EdgeFile
    // t7：[EXPECT, RD_STRING, STRSET_CLEAR, STRSET_FLAG, STRSET_CLEAR×2, STRSET_FLAG×3]。
    (0x6f08_37d0, AttrReadFamily::Str),
    // ButtonText t8：[RCASSIGN, EXPECT, RD_STRING]。
    (0x6f08_41a0, AttrReadFamily::Str),
    // ButtonPushedTextOffset t8：[EXPECT, RD_FLOAT, SET2]——两浮点。
    (0x6f08_41f0, AttrReadFamily::Floats2),
    // Checked t9：[EXPECT]——旗标（thin 形状，E-0083 §二）。
    (0x6f08_47b0, AttrReadFamily::Flag),
    // CheckBoxCheckHighlight/DisabledCheckHighlight：[EXPECT, RD_STRING, STRSET_CLEAR×2]。
    (0x6f08_47f0, AttrReadFamily::Str),
    // EditSetFocus/EditHighlightInitial：[EXPECT]——旗标。
    (0x6f08_4f50, AttrReadFamily::Flag),
    // EditTextColor/EditCursorColor/EditHighlightColor t10：[EXPECT, RD_FLOAT, NEXT,
    // MASK_SET4×3]——颜色文法（E-0085 事实④「三组颜色四元组」值域互证）。
    (0x6f08_4fb0, AttrReadFamily::Color),
    // EditBorderSize/EditTextHeight t10：[EXPECT, RD_FLOAT, MASK_SET1×2]。
    (0x6f08_51e0, AttrReadFamily::Float),
    // EditMaxChars t10：[EXPECT, RD_RAW, MASK_SET1]。
    (0x6f08_5270, AttrReadFamily::Raw),
    // EditText t10：[EXPECT, RD_STRING, INTERN]。
    (0x6f08_52b0, AttrReadFamily::Str),
    // EditTextFrame t10：[EXPECT, RD_STRING, STRSET]。
    (0x6f08_52f0, AttrReadFamily::Str),
    // EditTextOffset t10：[EXPECT, RD_FLOAT, MASK_SET2]——两浮点。
    (0x6f08_5330, AttrReadFamily::Floats2),
    // SliderLayoutHorizontal/Vertical/IsContinuous t11：[EXPECT]——旗标。
    (0x6f08_5890, AttrReadFamily::Flag),
    // SliderMinValue/MaxValue/StepSize/InitialValue t11：[EXPECT, RD_FLOAT, MASK_SET1×4]。
    (0x6f08_5930, AttrReadFamily::Float),
    // SliderThumbButtonFrame/ThumbButtonArt t11：[EXPECT, RD_STRING, STRSET×2]。
    (0x6f08_5a30, AttrReadFamily::Str),
    // MaxScroll/MinScroll t12：[EXPECT, RD_FLOAT, MASK_SET2×2]——两浮点。
    (0x6f08_5e80, AttrReadFamily::Floats2),
    // ScrollBarInc/DecButtonArt/Frame 四条目 t13：[EXPECT, RD_STRING, STRSET×4]。
    (0x6f08_64c0, AttrReadFamily::Str),
    // RadioItem t14：[EXPECT, RD_STRING, ERRLIC, SCOPE_CHK]——读取面仅串。
    (0x6f08_7a20, AttrReadFamily::Str),
    // SelectedColor/FocusColor t15：[COLRD 0x6f087fa0, MASK_SET4×2]——颜色文法
    // 显式调用（E-0100 ⑦唯一调用点 0x6f088125；门控位恒 0 防御位）。
    (0x6f08_80f0, AttrReadFamily::Color),
    // ListBoxBorder t16：[EXPECT, RD_FLOAT, MASK_SET1]。
    (0x6f08_9810, AttrReadFamily::Float),
    // ListBoxItem t16：[EXPECT, RD_STRING, ERRLIC, NEXT, SCOPE_CHK, ENUMTBL 0x6f088c60]
    // ——复文法：串+ADDEND/ADDBEGINNING token+scope（E-0100 ⑤：0x198→-2/0x199→-1）。
    (0x6f08_9870, AttrReadFamily::ListItem),
    // ListBoxItemHeight t16：[EXPECT, RD_FLOAT, MASK_SET1]。
    (0x6f08_99a0, AttrReadFamily::Float),
    // ListBoxScrollBar t16：[EXPECT, RD_STRING, STRSET]。
    (0x6f08_9a00, AttrReadFamily::Str),
    // ListBoxStyle t16：[EXPECT, RD_STRING, NAMEVAL(MULTISELECT 校验面)]。
    (0x6f08_9a40, AttrReadFamily::Str),
    // StatusBarSprite t17：[EXPECT, RD_STRING, STRSET]。
    (0x6f08_a250, AttrReadFamily::Str),
    // TextMode t17：[EXPECT, RD_STRING, ENUMTBL 0x6f08a1e0 名键, MASK_SET1]——名查
    // 枚举（E-0100 ⑤：NONE/TOOLTIPONLY/PERMANENT→0/1/2）。
    (0x6f08_a290, AttrReadFamily::EnumByName),
    // Values t17：[EXPECT, RD_FLOAT, MASK_SET2]——两浮点。
    (0x6f08_a300, AttrReadFamily::Floats2),
    // HighlightAlphaFile t18：[EXPECT, RD_STRING, STRSET]。
    (0x6f08_aa40, AttrReadFamily::Str),
    // HighlightAlphaMode t18：[EXPECT, RD_STRING, ENUMTBL 0x6f08a6e0 名键, SET1]
    // ——名查枚举（E-0100 ⑤六名全表 DISABLE..MODULATE2X→0..5）。
    (0x6f08_aae0, AttrReadFamily::EnumByName),
    // HighlightBorderSize t18：[EXPECT, RD_RAW, MASK_SET1]。
    (0x6f08_ab40, AttrReadFamily::Raw),
    // HighlightColor t18：[EXPECT, RD_FLOAT, NEXT, MASK_SET4]——颜色文法。
    (0x6f08_ab90, AttrReadFamily::Color),
    // HighlightOutlineOffset t18：[EXPECT, RD_FLOAT, MASK_SET1]。
    (0x6f08_ac50, AttrReadFamily::Float),
    // HighlightType t18：[EXPECT, RD_STRING, ENUMTBL 0x6f08a7a0 名键, SET1]——名查
    // 枚举（OUTLINE/SHADE/FILETEXTURE→1/2/3）。
    (0x6f08_acb0, AttrReadFamily::EnumByName),
    // HighlightZPos t18：[EXPECT, RD_FLOAT, MASK_SET1]。
    (0x6f08_ad10, AttrReadFamily::Float),
    // BackgroundArt t19：[EXPECT, RD_STRING, STRSET]。
    (0x6f08_b0c0, AttrReadFamily::Str),
    // DialogBackdrop/DialogOkButton/DialogCancelButton t20：[EXPECT, RD_STRING,
    // STRSET_CLEAR×3]。
    (0x6f08_b690, AttrReadFamily::Str),
    // MenuItemHeight/MenuFontHeight/MenuBorder t21：[EXPECT, RD_FLOAT, MASK_SET1×3]。
    (0x6f08_bcf0, AttrReadFamily::Float),
    // MenuItem t21：[EXPECT, RD_RAW, RD_STRING, MENUHASH 0x6f08ba30]——复文法
    // （8B 节点 {intern 串, 值}，E-0085 §四 MENUHASH）。
    (0x6f08_bd80, AttrReadFamily::MenuItem),
    // MenuTextHighlightColor t21：[EXPECT, RD_FLOAT, NEXT, MASK_SET4]——颜色文法。
    (0x6f08_be70, AttrReadFamily::Color),
    // PopupButtonInset t22：[EXPECT, RD_FLOAT, MASK_SET1]。
    (0x6f08_c690, AttrReadFamily::Float),
    // PopupTitleFrame/PopupArrowFrame/PopupMenuFrame t22：[EXPECT, RD_STRING, STRSET×3]。
    (0x6f08_c6f0, AttrReadFamily::Str),
    // ChatDisplayLineHeight/BorderSize t23：[EXPECT, RD_FLOAT, MASK_SET1×2]。
    (0x6f08_cca0, AttrReadFamily::Float),
    // ChatDisplayScrollBar/ChatDisplayEditBox t23：[EXPECT, RD_STRING, STRSET×2]。
    (0x6f08_cd30, AttrReadFamily::Str),
    // TextAreaLineHeight/LineGap/Inset t24：[EXPECT, RD_FLOAT, MASK_SET1×3]。
    (0x6f08_d0c0, AttrReadFamily::Float),
    // TextAreaScrollBar t24：[EXPECT, RD_STRING, STRSET]。
    (0x6f08_d170, AttrReadFamily::Str),
    // TextAreaMaxLines t24：[EXPECT, RD_RAW, MASK_SET1]。
    (0x6f08_d1d0, AttrReadFamily::Raw),
    // ListButtonBorderSize t25：[EXPECT, RD_FLOAT, MASK_SET1]。
    (0x6f08_d510, AttrReadFamily::Float),
    // Dimensions t28：[EXPECT, RD_RAW]——无型原始读取（E-0083 存 [0x130,0x134]×2）。
    (0x6f08_d6d0, AttrReadFamily::Raw),
    // GridInsets t28：[EXPECT, RD_FLOAT]——四浮点（E-0083 存 [0x138,0x13c,0x140,0x144]×4）。
    (0x6f08_d720, AttrReadFamily::Floats4),
    // DisabledText/NormalText/HighlightText t29：[ITEM_TEX e000, ERRLIC]——纹理条目
    // 文法（E-0085 §三：[0x1ab 名] 串[,串]）。
    (0x6f08_dab0, AttrReadFamily::TexEntry),
    // DisabledTexture/NormalTexture/PushedTexture t29：[ITEM_TEX_AM e240]——纹理
    // 条目文法（带 alpha 变体）。
    (0x6f08_db40, AttrReadFamily::TexEntry),
    // ButtonPushedTextOffset t29：[EXPECT, RD_FLOAT]——两浮点（E-0083 存
    // [0x148,0x14c]×2）。
    (0x6f08_dbb0, AttrReadFamily::Floats2),
    // Checked t30：[EXPECT]——旗标。
    (0x6f08_dea0, AttrReadFamily::Flag),
    // CheckedTexture t30：[ITEM_TEX_AM]——纹理条目文法。
    (0x6f08_dee0, AttrReadFamily::TexEntry),
    // BarTexture t31：[ITEM_TEX_AM]——纹理条目文法。
    (0x6f08_e050, AttrReadFamily::TexEntry),
    // Font t32：[RCASSIGN, EXPECT, RD_FLOAT, RD_STRING, ERRLIC]——串+height
    // （E-0085 §三 b770 case 0x16b 文法定案锚 + E-0079 ④ 0x16b=Font）。
    (0x6f08_e260, AttrReadFamily::Font),
    // MessageFrameInsets t32：[EXPECT, RD_FLOAT]——四浮点（E-0083 存
    // [0x130,0x134,0x138,0x13c]×4）。
    (0x6f08_e2f0, AttrReadFamily::Floats4),
    // FontJustificationH t32：[EXPECT, ERRLIC, NEXT]——NEXT-only 内联 token 枚举
    // （同名 b770 case 0x170 JustH 锚；E-0083 存 [0x160]×4=分支写同槽；内联分支值未 dump，未决）。
    (0x6f08_e360, AttrReadFamily::EnumByToken),
    // FontShadowColor t32：[EXPECT, RD_FLOAT, NEXT]——颜色文法（同名 b770 case
    // 0x173 颜色锚；E-0083 存 [0x154]×1=ARGB 包式单槽，E-0085 事实②包式互证）。
    (0x6f08_e400, AttrReadFamily::Color),
    // FontShadowOffset t32：[EXPECT, RD_FLOAT]——两浮点（E-0083 存 [0x158,0x15c]×2）。
    (0x6f08_e510, AttrReadFamily::Floats2),
    // TextLength t32：[EXPECT, RD_RAW]——无型原始读取（E-0085 事实①b770 case
    // 0x1d9 消费实证；E-0100 ①仅整型字面量）。
    (0x6f08_e580, AttrReadFamily::Raw),
];

/// 查处理器的值读法族（106 唯一处理器全量在表）。
pub fn attr_read_family(handler_va: u32) -> Option<AttrReadFamily> {
    ATTR_HANDLER_READ_FAMILIES
        .binary_search_by_key(&handler_va, |&(va, _)| va)
        .ok()
        .map(|i| ATTR_HANDLER_READ_FAMILIES[i].1)
}

/// 按属性名查读法族（154 得名属性全员可解）。
///
/// 同名属性可在多型注册（如 Width 于 t1/t27 各一条，处理器互异）；同名各注册的
/// 读法族在证据面一致（E-0083 表三同名行 join 本表逐名无冲突——tests/
/// framedef_e0103.rs 断言）。冲突（证据面不允许）返回 None。
pub fn attr_name_read_family(name: &str) -> Option<AttrReadFamily> {
    let token = ATTR_TOKEN_NAMES.iter().find(|(_, n)| *n == name)?.0;
    let mut family = None;
    for entry in ATTR_ENTRIES.iter().filter(|e| e.token == token) {
        let f = attr_read_family(entry.handler_va)?;
        match family {
            None => family = Some(f),
            Some(prev) if prev == f => {}
            _ => return None,
        }
    }
    family
}
