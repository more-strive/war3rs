//! `UI\MiscUI.txt`（文件槽 `0xd`）配置解析与聊天字体解析器 `FUN_6f2a1f40` 纯核
//! （E-0334 增补 MENU-EV9 §B / 契约 MF-2，2026-12-08 MENU-FONT-W 纯消费写码窗）。
//!
//! # 证据契约
//!
//! - **权威来源**：`docs/evidence/e0334.md`「增补（MENU-EV9）」§B、
//!   `evidence/summaries/menu-ev9-static-corpus.txt`（§2，36/36 PASS）、
//!   `evidence/summaries/menu-ev9-emu.txt`（E4/E5，28/28 PASS）；零新 REA job。
//! - **槽 `0xd` 装载链**：`FUN_6f02a560`（`mov ecx, 0xd; call FUN_6f04efb0`）按表
//!   `0x6fb592f8[0..4]` 装载 `{Units\MiscData.txt, UI\MiscData.txt, UI\MiscUI.txt,
//!   UI\SoundInfo\MiscData.txt, Units\MiscGame.txt}`；有效源按 E-0130 覆盖序
//!   `War3Patch.mpq > War3xLocal.mpq > War3x.mpq > war3.mpq` 首命中胜出（基准语料
//!   `War3Patch.mpq` 6348B sha256 `d9ed958d99793d9cf54b85bc234dff6bbde7ed2bc4686e2d61642ebc24696f3b`；
//!   `War3xLocal.mpq` 6345B；`war3.mpq` 5843B；`War3x.mpq` 无此文件）。
//! - **配置文法**（`docs/CONVENTIONS.md` §2.4 `from_miscdata` / `EffectChain` 单源）：
//!   复用 [`crate::profile::parse`] 读 `[Misc]`、`[ChatFonts]`、`[FontHeights]`；
//!   `[FontHeights]` 语料行尾带 `// ...` 注释（引擎 `FUN_6f02a2f0` 按 C 浮点前缀读停于
//!   空白/注释），故浮点解析剥除 `//` 尾注并裁剪空白；缺档/缺节/缺键恒返回缺省态不报错。
//! - **`FUN_6f2a1f40` 纯核**（全镜像恰 7 站：`CGlueMgr` 预热 / BNChat / BNTeam /
//!   屏 11 `GameChatroom` / HUD `WorldFrameChatMessage` / HUD `CChatEditBar` /
//!   HUD `ChatHistory`）：读偏好 `0x4e` → `FUN_6f2a1ee0` 拼 `"ChatFont<N>"` →
//!   `FUN_6f02a420` 查槽 `0xd` `[ChatFonts]` → miss 回退 `FUN_6f324ad0("MasterFont", 0)`。
//! - **HUD 域独立边界（不触碰 `game_hud/`）**：
//!   - 菜单域屏 11 `GameChatroom ChatEditBox`（`SLASHCHATBOX`，`FUN_6f2bcd60`）：
//!     `FUN_6f2a1f40` ＋ `FontHeights\ChatroomChatEditBox = 0.015` → `FUN_6f0b0350` 写 8 帧
//!     `+0x30`（`+0x34 = 0`）＋ `MaxChars = 0xfe (254)`。
//!   - 对局 HUD 域 `CChatEditBar`（vt `0x6f98fcbc`，`FUN_6f37f380`）／`CChatEditBox`
//!     （vt `0x6f98fb7c`，`FUN_6f37f790`）：`[+0x1e4]` 前缀标签走 `FUN_6f324ad0("ChatFont")`
//!     @ `FontHeights\ChatEditBar = 0.013`（色 `0xffccac12`、`JustV=1`）；`[+0x1e0]`
//!     `CChatEditBox` 走 `FUN_6f2a1f40` @ `FontHeights\ChatEditBar = 0.013` → `FUN_6f0b0350`
//!     写 8 帧 `+0x30` ＋ `MaxChars = 0x7f (127)`；另 `WorldFrameChatMessage`（`CGameUI+0x3ec`）
//!     走 `FUN_6f2a1f40 @ 0.013`、`ChatHistory`（`CLogDialog`）走 `FUN_6f2a1f40 @ 0.011`。
//!     以上 HUD 控件接线归 `game_hud/` 归属窗，本模块只登记纯核与锚点。
//!
//! # 未决边界（不猜测）
//!
//! - `[ChatFonts]` 5 档中 `ChatFont1/3/4`（`dffn_b31.ttf` / `tt5500m_.ttf` / `DFHeiMd.ttf`）
//!   的 `FUN_6f17f870` 真实装载与 FreeType glyph 探针沿留（MENU-EV9 §D 未决①）。
//! - `[FontHeights]` 除 15 个核心钉值键外的其余约 20 键消费方未逐键取证（MENU-EV9 §D 未决②），
//!   解析器保留全节键值供后续窗消费。

use super::face_load::VersionedNameRegistry;
use super::WAR3SKINS_DFST_PATH;
use crate::objdb::EffectChain;
use crate::profile::{self, Section};

// ─────────────────────────────────────────────────────────────────────────────
// 一、槽 0xd 装载表与语料身份锚（MENU-EV9 §B.1）
// ─────────────────────────────────────────────────────────────────────────────

/// 文件槽 `0xd` 编号（`FUN_6f02a560@0x6f02a562: mov ecx, 0xd; call FUN_6f04efb0`）。
pub const MISC_SLOT_0D_ID: u32 = 0x0d;

/// 槽 `0xd` 装载函数 `FUN_6f02a560`。
pub const MISC_SLOT_0D_LOADER_FN: u32 = 0x6f02_a560;

/// 槽 `0xd` `Units\MiscGame.txt` 续装函数 `FUN_6f02a5a0`。
pub const MISC_SLOT_0D_GAME_LOADER_FN: u32 = 0x6f02_a5a0;

/// 槽 `0xd` 装载表 VA（`0x6fb592f8[0..5]`）。
pub const MISC_SLOT_0D_TABLE_VA: u32 = 0x6fb5_92f8;

/// 槽 `0xd` 装载表 5 个档内路径（`0x6fb592f8[0..5]` 静态钉）。
pub const MISC_SLOT_0D_FILES: [&str; 5] = [
    "Units\\MiscData.txt",
    "UI\\MiscData.txt",
    "UI\\MiscUI.txt",
    "UI\\SoundInfo\\MiscData.txt",
    "Units\\MiscGame.txt",
];

/// `UI\MiscUI.txt` 归档内路径。
pub const MISCUI_PATH: &str = "UI\\MiscUI.txt";

/// `UI\MiscUI.txt` 生效源（`War3Patch.mpq`）字节长钉值。
pub const MISCUI_PATCH_LEN: usize = 6348;

/// `UI\MiscUI.txt` 生效源（`War3Patch.mpq`）SHA-256 钉值。
pub const MISCUI_PATCH_SHA256: &str =
    "d9ed958d99793d9cf54b85bc234dff6bbde7ed2bc4686e2d61642ebc24696f3b";

/// `UI\MiscUI.txt` 下层两档字节长钉值（`War3xLocal.mpq` / `war3.mpq`；`War3x.mpq` 缺此档）。
pub const MISCUI_XLOCAL_LEN: usize = 6345;
pub const MISCUI_WAR3_LEN: usize = 5843;

/// `[Misc]` 节与 `FontTexture` 键。
pub const SECTION_MISC: &str = "Misc";
pub const KEY_FONT_TEXTURE: &str = "FontTexture";
pub const CORPUS_FONT_TEXTURE: &str = "dfst-m3u.ttf";

/// `[ChatFonts]` 节与关键键名。
pub const SECTION_CHAT_FONTS: &str = "ChatFonts";
pub const KEY_CHAT_FONT_ENABLED: &str = "ChatFontEnabled";
pub const KEY_CHAT_FONT_COUNT: &str = "ChatFontCount";
pub const CORPUS_CHAT_FONT_COUNT: u32 = 5;

/// `[ChatFonts]` 语料 5 档钉值（`ChatFont0..4`）。
pub const CORPUS_CHAT_FONTS_5: [&str; 5] = [
    "Fonts\\dfst-m3u.ttf",
    "Fonts\\dffn_b31.ttf",
    "Fonts\\frizqt__.ttf",
    "Fonts\\tt5500m_.ttf",
    "Fonts\\DFHeiMd.ttf",
];

/// `[ChatFonts]` 五档 chat face 身份（E-0334 增补 MENU-EV10 契约①／MENU-EV11
/// 契约①：`FUN_6f2a1f40` 偏好 `0x4e` 解析路径的档位→文件映射与语言面向；
/// 路径映射本域承载，图集键面标记由 render 图集域挂载）。
///
/// 五档即出字 provider 的五个 face 单元：`Frizqt`＝主 face、`Dfst`＝CJK 接管
/// face（同 dfst cache）、`DffnB31`/`Tt5500m`/`DfHeiMd`＝三档扩展 face。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ChatFontFace {
    /// 档 0＝`Fonts\dfst-m3u.ttf`（简中面；CJK 接管 face 同体）。
    Dfst,
    /// 档 1＝`Fonts\dffn_b31.ttf`（繁中面 13068 汉字；简 0x7B80=notdef）。
    DffnB31,
    /// 档 2＝`Fonts\frizqt__.ttf`（纯拉丁面；主 face 同体）。
    Frizqt,
    /// 档 3＝`Fonts\tt5500m_.ttf`（繁中面 6682 汉字无简体）。
    Tt5500m,
    /// 档 4＝`Fonts\DFHeiMd.ttf`（韩文面 11172；汉字 0）。
    DfHeiMd,
}

impl ChatFontFace {
    /// `FUN_6f2a1f40` 产物路径→face 档位（MENU-EV10 契约①五档映射；basename
    /// 大小写不敏感）。未知名（非基线语料）落 `Dfst`＝越界/miss 回退「解析原始
    /// 名 MasterFont→skins `[Default]`→dfst」（E-0275②）的同终点语义。
    pub fn from_resolved_font_path(font_path: &str) -> Self {
        let base = font_path
            .rsplit(['\\', '/'])
            .next()
            .unwrap_or(font_path)
            .to_ascii_lowercase();
        match base.as_str() {
            "dfst-m3u.ttf" => Self::Dfst,
            "dffn_b31.ttf" => Self::DffnB31,
            "frizqt__.ttf" => Self::Frizqt,
            "tt5500m_.ttf" => Self::Tt5500m,
            "dfheimd.ttf" => Self::DfHeiMd,
            _ => Self::Dfst,
        }
    }
}

/// `[FontHeights]` 节名。
pub const SECTION_FONT_HEIGHTS: &str = "FontHeights";

/// `[FontHeights]` 15 个核心字号键语料钉值（`menu-ev9-static-corpus.txt` S2.miscui_fontheights）。
pub const CORPUS_FONT_HEIGHTS_15: [(&str, f32); 15] = [
    ("ChatEditBar", 0.013),
    ("ChatHistory", 0.011),
    ("WorldFrameMessage", 0.015),
    ("WorldFrameTopMessage", 0.024),
    ("WorldFrameUnitMessage", 0.015),
    ("WorldFrameChatMessage", 0.013),
    ("ChatroomChatEditBox", 0.015),
    ("ChatroomTextArea", 0.011),
    ("BattleNetChatEditBox", 0.015),
    ("BattleNetTeamChatEditBox", 0.015),
    ("LeaderBoard", 0.007),
    ("GlueToolTip", 0.011),
    ("ListBoxItem", 0.013),
    ("MapListBoxItem", 0.013),
    ("ScoreScreenNormal", 0.011),
];

// ─────────────────────────────────────────────────────────────────────────────
// 二、`FUN_6f2a1f40` 与聊天输入框双域边界锚（MENU-EV9 §B.2–4）
// ─────────────────────────────────────────────────────────────────────────────

/// 偏好 `0x4e`（`chatsupport`，`prefs/table.rs` 缺省 `"0"`）。
pub const CHAT_FONT_PREF_ID: u32 = 0x4e;

/// 聊天字体解析函数 `FUN_6f2a1f40(buf, cap)`（偏好 `0x4e`→`ChatFont<N>`→回退 `MasterFont`）。
pub const CHAT_FONT_RESOLVE_FN: u32 = 0x6f2a_1f40;

/// 键名格式化辅助 `FUN_6f2a1ee0`（`sprintf("%s%u", "ChatFont", idx)`）。
pub const CHAT_FONT_KEY_FMT_FN: u32 = 0x6f2a_1ee0;

/// `FUN_6f2a1f40` 全镜像恰 7 站调用点（`S2.callers_chatres_7`）：
/// CGlueMgr 预热 / BNChat / BNTeam / 屏 11 GameChatroom /
/// HUD WorldFrameChatMessage / HUD CChatEditBar / HUD ChatHistory。
pub const CHAT_FONT_RESOLVE_CALLERS_7: [u32; 7] = [
    0x6f2a_79e2,
    0x6f2b_7f68,
    0x6f2b_c1c9,
    0x6f2b_ce36,
    0x6f34_b23f,
    0x6f37_f5b2,
    0x6f39_3e5d,
];

/// `CEditBox` 8 内建帧统一 `SetFont`（`FUN_6f0b0350`，写 `+0x30`、不动 `+0x34`）。
pub const EDITBOX_SET_FONT_8_FN: u32 = 0x6f0b_0350;

/// `FUN_6f0b0350` 全 `.text` 恰 4 站调用点（`S1.callers_b0350`）：
/// BNChat / BNTeam / 屏 11 GameChatroom / HUD CChatEditBar。
pub const EDITBOX_SET_FONT_8_CALLERS_4: [u32; 4] =
    [0x6f2b_7fa2, 0x6f2b_c203, 0x6f2b_ce70, 0x6f37_f661];

/// 屏 11 `GameChatroom` 槽 55 字体装配体 `FUN_6f2bcd60`（菜单域）。
pub const SCREEN11_CHATROOM_FONT_INIT_FN: u32 = 0x6f2b_cd60;
/// 屏 11 `ChatEditBox` 字号键（`[FontHeights] ChatroomChatEditBox = 0.015`）。
pub const SCREEN11_CHAT_EDITBOX_HEIGHT_KEY: &str = "ChatroomChatEditBox";
/// 屏 11 `ChatEditBox` 字号钉值（`0.015f`；`MaxChars = 0xfe = 254`）。
pub const SCREEN11_CHAT_EDITBOX_HEIGHT_UI: f32 = 0.015;
pub const SCREEN11_CHAT_EDITBOX_MAX_CHARS: usize = 0xfe;
/// 屏 11 `ChatTextArea` 字号键（`[FontHeights] ChatroomTextArea`；E-0325 增补三事实①⑧：
/// 读站 `0x6f2bcec2`——与编辑框**分键**，face 同一次 `FUN_6f2a1f40` 解析）。
pub const SCREEN11_TEXTAREA_HEIGHT_KEY: &str = "ChatroomTextArea";
/// 屏 11 `ChatTextArea` 字号钉值（生效源 `0.011`）。
pub const SCREEN11_TEXTAREA_HEIGHT_UI: f32 = 0.011;
/// 屏 11 `ChatTextArea` 文本区字体施加体（`FUN_6f09ce60` SetFont：只写 `+0x30`；
/// 编辑框走 `FUN_6f0b0350`——两式分立，E-0325 增补三事实②／契约 C2）。
pub const SCREEN11_TEXTAREA_SET_FONT_FN: u32 = 0x6f09_ce60;
/// 屏 11 槽 55 文本区字体站窗（`mov ecx,[0x6fb68fb8]`…`call 0x6f09ce60`）。
pub const SCREEN11_TEXTAREA_FONT_STATION: (u32, u32) = (0x6f2b_ceb5, 0x6f2b_ceea);

/// HUD 域 `CChatEditBar` ctor（`FUN_6f37f380`，vt `0x6f98fcbc`）——独立映射，**不改 `game_hud/`**。
pub const HUD_CHAT_EDIT_BAR_CTOR_FN: u32 = 0x6f37_f380;
pub const HUD_CHAT_EDIT_BAR_VT: u32 = 0x6f98_fcbc;
/// HUD 域 `CChatEditBox` ctor（`FUN_6f37f790`，vt `0x6f98fb7c`）。
pub const HUD_CHAT_EDIT_BOX_CTOR_FN: u32 = 0x6f37_f790;
pub const HUD_CHAT_EDIT_BOX_VT: u32 = 0x6f98_fb7c;
/// HUD 域 `CChatEditBar` 与 `CChatEditBox` 共用字号键（`[FontHeights] ChatEditBar = 0.013`）。
pub const HUD_CHAT_EDIT_BAR_HEIGHT_KEY: &str = "ChatEditBar";
pub const HUD_CHAT_EDIT_BAR_HEIGHT_UI: f32 = 0.013;
/// HUD 域 `CChatEditBox` 最大字节数（`0x7f = 127`，区别于屏 11 `0xfe = 254`）。
pub const HUD_CHAT_EDIT_BOX_MAX_CHARS: usize = 0x7f;
/// HUD 域 `CChatEditBar[+0x1e4]` 前缀标签主色（`0xffccac12`；`JustV = 1`；字体走 `ChatFont`）。
pub const HUD_CHAT_EDIT_BAR_LABEL_COLOR_ARGB: u32 = 0xffcc_ac12;
/// HUD 域 `CGameUI[+0x3ec] WorldFrameChatMessage` 字号键（`0.013`）与 `ChatHistory` 字号键（`0.011`）。
pub const HUD_WORLD_CHAT_MSG_HEIGHT_KEY: &str = "WorldFrameChatMessage";
pub const HUD_CHAT_HISTORY_HEIGHT_KEY: &str = "ChatHistory";

/// 屏 9 地图列表行显示名字号键（`CListBoxItemWar3` 显示名 `+0x1ec` 字体键串
/// `0x6f9788cc`；`FUN_6f02a2f0` 读站 `0x6f29457f ∈ FUN_6f294260`——E-0317 增补
/// 补事实④字节钉＋`menu-ev10-static-corpus.txt` §4 站清单互证）。
pub const MAP_LIST_ROW_ITEM_HEIGHT_KEY: &str = "MapListBoxItem";
/// 屏 9 地图列表行显示名字号钉值（生效源 `0.013`——MENU-EV9 §B.1 核心键＋
/// `menu-ev10-static-corpus.txt` §3 `S3.patch_core_vals` 复钉）。
pub const MAP_LIST_ROW_ITEM_HEIGHT_UI: f32 = 0.013;
/// 屏 9 地图列表行玩家数角标字号键（`+0x200` 字体键串 `0x6f9788b4`；读站
/// `0x6f2944a4 ∈ FUN_6f294260`——同上互证；生效值不单独钉死，运行时按生效语料读）。
pub const MAP_LIST_ROW_MAX_PLAYERS_HEIGHT_KEY: &str = "MapListBoxMaxPlayers";

/// 聊天输入框双域划界描述（菜单屏 11 vs 对局 HUD `CChatEditBar`/`CChatEditBox`）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ChatEditBoxDomainSpec {
    pub domain: &'static str,
    pub host_fn: u32,
    pub font_height_key: &'static str,
    pub corpus_height_ui: f32,
    pub max_chars: usize,
    pub uses_fun_6f2a1f40: bool,
}

/// 菜单屏 11 `GameChatroom ChatEditBox` 契约规格（本窗已换接）。
pub const SCREEN11_CHAT_EDITBOX_SPEC: ChatEditBoxDomainSpec = ChatEditBoxDomainSpec {
    domain: "menuflow::screen11::GameChatroom::ChatEditBox",
    host_fn: SCREEN11_CHATROOM_FONT_INIT_FN,
    font_height_key: SCREEN11_CHAT_EDITBOX_HEIGHT_KEY,
    corpus_height_ui: SCREEN11_CHAT_EDITBOX_HEIGHT_UI,
    max_chars: SCREEN11_CHAT_EDITBOX_MAX_CHARS,
    uses_fun_6f2a1f40: true,
};

/// HUD 域 `CChatEditBar` / `CChatEditBox` 契约规格（独立登记，归 `game_hud/` 归属窗，本窗不改）。
pub const HUD_CHAT_EDITBOX_SPEC: ChatEditBoxDomainSpec = ChatEditBoxDomainSpec {
    domain: "game_hud::CChatEditBar::CChatEditBox",
    host_fn: HUD_CHAT_EDIT_BAR_CTOR_FN,
    font_height_key: HUD_CHAT_EDIT_BAR_HEIGHT_KEY,
    corpus_height_ui: HUD_CHAT_EDIT_BAR_HEIGHT_UI,
    max_chars: HUD_CHAT_EDIT_BOX_MAX_CHARS,
    uses_fun_6f2a1f40: true,
};

// ─────────────────────────────────────────────────────────────────────────────
// 三、`UI\MiscUI.txt` 配置纯核（CONVENTIONS §2.4 `from_miscdata` / `EffectChain`）
// ─────────────────────────────────────────────────────────────────────────────

/// 剥离行尾 `//` 注释并裁剪空白（`UI\MiscUI.txt` `[FontHeights]` 语料行尾含 `// ...` 注释；
/// 引擎 `FUN_6f02a2f0` 按 C 浮点前缀读数停于空白/非数字符）。
fn strip_inline_comment(raw: &str) -> &str {
    match raw.find("//") {
        Some(pos) => raw[..pos].trim(),
        None => raw.trim(),
    }
}

fn parse_numbered_u32(key: &str, prefix: &str) -> Option<u32> {
    let rest = key.strip_prefix(prefix)?;
    if rest.is_empty() || !rest.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    rest.parse::<u32>().ok()
}

fn parse_section_float(raw: &str) -> Option<f32> {
    let cleaned = strip_inline_comment(raw);
    if cleaned.is_empty() {
        return None;
    }
    cleaned.parse::<f32>().ok()
}

fn parse_chat_fonts_section(sec: &Section) -> (bool, u32, Vec<(u32, String)>, Vec<(u32, String)>) {
    let enabled = sec
        .value(KEY_CHAT_FONT_ENABLED, 0)
        .map(|v| profile::atoi(strip_inline_comment(v)) != 0)
        .unwrap_or(false);
    let count = sec
        .value(KEY_CHAT_FONT_COUNT, 0)
        .map(|v| profile::atoi(strip_inline_comment(v)).max(0) as u32)
        .unwrap_or(0);
    let mut fonts = Vec::new();
    let mut display_names = Vec::new();
    for e in sec.entries() {
        let key = e.key.trim();
        if let Some(idx) = parse_numbered_u32(key, "ChatFontDisplayName") {
            if let Some(v) = e.values.first() {
                display_names.push((idx, strip_inline_comment(v).to_owned()));
            }
        } else if let Some(idx) = parse_numbered_u32(key, "ChatFont") {
            if let Some(v) = e.values.first() {
                fonts.push((idx, strip_inline_comment(v).to_owned()));
            }
        }
    }
    fonts.sort_by_key(|(idx, _)| *idx);
    display_names.sort_by_key(|(idx, _)| *idx);
    (enabled, count, fonts, display_names)
}

/// `UI\MiscUI.txt`（槽 `0xd`）配置解析产物（缺档/缺节/缺键＝缺省态，不报错不猜测）。
#[derive(Debug, Clone, Default, PartialEq)]
pub struct MiscUiConfig {
    /// `[Misc] FontTexture`（如 `"dfst-m3u.ttf"`；由 `FUN_6f0280e0` 拼 `"Fonts\\%s"` 覆写槽 0/1）。
    pub font_texture: Option<String>,
    /// `[ChatFonts] ChatFontEnabled`（非 0 为 `true`）。
    pub chat_font_enabled: bool,
    /// `[ChatFonts] ChatFontCount`（语料为 `5`）。
    pub chat_font_count: u32,
    /// `[ChatFonts] ChatFont<N>`（按 `N` 升序）。
    pub chat_fonts: Vec<(u32, String)>,
    /// `[ChatFonts] ChatFontDisplayName<N>`（按 `N` 升序）。
    pub chat_font_display_names: Vec<(u32, String)>,
    /// `[FontHeights]` 全部合法浮点键值（按文件出现序）。
    pub font_heights: Vec<(String, f32)>,
}

impl MiscUiConfig {
    /// 解析 `UI\MiscUI.txt` 原始字节（复用 `profile::parse`；缺节/缺键＝缺省态）。
    pub fn from_miscdata(bytes: &[u8]) -> Self {
        let doc = profile::parse(bytes);
        let font_texture = doc
            .section(SECTION_MISC)
            .and_then(|sec| sec.value(KEY_FONT_TEXTURE, 0))
            .map(strip_inline_comment)
            .filter(|s| !s.is_empty())
            .map(str::to_owned);
        let (chat_font_enabled, chat_font_count, chat_fonts, chat_font_display_names) = doc
            .section(SECTION_CHAT_FONTS)
            .map(parse_chat_fonts_section)
            .unwrap_or((false, 0, Vec::new(), Vec::new()));
        let mut font_heights = Vec::new();
        if let Some(sec) = doc.section(SECTION_FONT_HEIGHTS) {
            for e in sec.entries() {
                let key = e.key.trim();
                if key.is_empty() {
                    continue;
                }
                if let Some(val) = e.values.first().and_then(|v| parse_section_float(v)) {
                    font_heights.push((key.to_owned(), val));
                }
            }
        }
        Self {
            font_texture,
            chat_font_enabled,
            chat_font_count,
            chat_fonts,
            chat_font_display_names,
            font_heights,
        }
    }

    /// 生效链读取（`objdb::EffectChain` 首命中＝E-0130 覆盖序；四档全缺→`(None, Default)`）。
    pub fn from_effective_chain(chain: &mut EffectChain) -> (Option<usize>, Self) {
        match chain.read_effective(MISCUI_PATH.as_bytes()) {
            Some(hit) => (Some(hit.winner), Self::from_miscdata(&hit.bytes)),
            None => (None, Self::default()),
        }
    }

    /// `FUN_6f153e10` 拼装后的全局槽覆写路径（`"Fonts\\{FontTexture}"`；缺键 `None`）。
    pub fn font_texture_path(&self) -> Option<String> {
        self.font_texture
            .as_deref()
            .map(|name| format!("Fonts\\{name}"))
    }

    /// 按索引查 `[ChatFonts] ChatFont<idx>`（精确键查，不截断不取模）。
    pub fn chat_font(&self, index: u32) -> Option<&str> {
        self.chat_fonts
            .iter()
            .find(|(i, _)| *i == index)
            .map(|(_, v)| v.as_str())
    }

    /// 按键查 `[FontHeights]` 字号（ASCII 大小写不敏感，与 `profile::Section::values` 一致）。
    pub fn font_height(&self, key: &str) -> Option<f32> {
        self.font_heights
            .iter()
            .find(|(k, _)| k.eq_ignore_ascii_case(key))
            .map(|(_, v)| *v)
    }

    /// 屏 11 `GameChatroom ChatEditBox` 字号（`FontHeights\ChatroomChatEditBox`；缺键回退钉值 `0.015`）。
    pub fn chatroom_editbox_height(&self) -> f32 {
        self.font_height(SCREEN11_CHAT_EDITBOX_HEIGHT_KEY)
            .filter(|h| *h > 0.0)
            .unwrap_or(SCREEN11_CHAT_EDITBOX_HEIGHT_UI)
    }

    /// 屏 11 `GameChatroom ChatTextArea` 字号（`FontHeights\ChatroomTextArea`；E-0325 增补三
    /// 契约 C1）。读原语 `FUN_6f02a2f0` 缺键落 `0.0`（MENU-EV10 §B.4）——缺键返回 `None`，
    /// 值原样透出（非正值由 `glue::textarea::TextAreaState::set_font` 落显式未解态），
    /// 不编缺省。
    pub fn chatroom_textarea_height(&self) -> Option<f32> {
        self.font_height(SCREEN11_TEXTAREA_HEIGHT_KEY)
    }

    /// HUD `CChatEditBar` / `CChatEditBox` 字号（`FontHeights\ChatEditBar`；缺键回退钉值 `0.013`）。
    pub fn hud_chat_edit_bar_height(&self) -> f32 {
        self.font_height(HUD_CHAT_EDIT_BAR_HEIGHT_KEY)
            .filter(|h| *h > 0.0)
            .unwrap_or(HUD_CHAT_EDIT_BAR_HEIGHT_UI)
    }

    /// 屏 9 地图列表行显示名字号（`FontHeights\MapListBoxItem`）。
    ///
    /// 原版读原语 `FUN_6f02a2f0` 缺键且重载失败落 `[ebp-4] = 0` 缺省（MENU-EV10 §B.4
    /// 位型钉）→ `FUN_6f09ce60` 高 0 → 出字走父链；生效语料键恒在（`0.013` 复钉），
    /// 本承载无父链分支故缺键/非正返回 `None` 由发射站如实退行高派生旧承载，不编缺省。
    pub fn map_list_row_item_height(&self) -> Option<f32> {
        self.font_height(MAP_LIST_ROW_ITEM_HEIGHT_KEY)
            .filter(|h| *h > 0.0)
    }

    /// 屏 9 地图列表行玩家数角标字号（`FontHeights\MapListBoxMaxPlayers`；语义同
    /// [`Self::map_list_row_item_height`]——缺键/非正 `None` 退旧承载）。
    pub fn map_list_row_max_players_height(&self) -> Option<f32> {
        self.font_height(MAP_LIST_ROW_MAX_PLAYERS_HEIGHT_KEY)
            .filter(|h| *h > 0.0)
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// 四、`FUN_6f2a1f40` 聊天字体解析纯核（MENU-EV9 E4 四支对拍）
// ─────────────────────────────────────────────────────────────────────────────

/// `FUN_6f2a1f40` 单次解析输出。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChatFontResolve {
    /// 拼装查询键（`FUN_6f2a1ee0`: `"ChatFont<pref_4e>"`）。
    pub key: String,
    /// 解析落点字体路径（命中取 `[ChatFonts]` 值；miss 取 `MasterFont` 皮肤解析值）。
    pub path: String,
    /// 是否走了 `FUN_6f324ad0("MasterFont", 0)` 回退支。
    pub used_master_fallback: bool,
}

/// `FUN_6f2a1f40` 纯核：偏好 `0x4e` → `FUN_6f2a1ee0` 拼 `"ChatFont<N>"` →
/// 槽 `0xd` `[ChatFonts]` 查找 → miss 回退 `MasterFont`（`FUN_6f324ad0("MasterFont", 0)`）。
///
/// 对拍 `evidence/summaries/menu-ev9-emu.txt` E4 四支：
/// - `pref_4e = 0` → `"Fonts\\dfst-m3u.ttf"` (`used_master_fallback = false`)
/// - `pref_4e = 2` → `"Fonts\\frizqt__.ttf"` (`used_master_fallback = false`)
/// - `pref_4e = 3` → `"Fonts\\tt5500m_.ttf"` (`used_master_fallback = false`)
/// - `pref_4e = 9` → `"Fonts\\dfst-m3u.ttf"` (`used_master_fallback = true`)
pub fn resolve_chat_font_6f2a1f40(
    pref_4e: u32,
    misc_ui: &MiscUiConfig,
    master_font_path: &str,
) -> ChatFontResolve {
    let key = format!("ChatFont{pref_4e}");
    if let Some(hit) = misc_ui.chat_font(pref_4e) {
        return ChatFontResolve {
            key,
            path: hit.to_owned(),
            used_master_fallback: false,
        };
    }
    ChatFontResolve {
        key,
        path: master_font_path.to_owned(),
        used_master_fallback: true,
    }
}

/// [`resolve_chat_font_6f2a1f40`] 的注册表衔接形：miss 支从 [`VersionedNameRegistry`]
/// 按 `FUN_6f324ad0("MasterFont", 0)` 取得回退路径（注册表空则为空串，同真字节行为）。
pub fn resolve_chat_font_from_registry(
    pref_4e: u32,
    misc_ui: &MiscUiConfig,
    registry: &VersionedNameRegistry,
) -> ChatFontResolve {
    let resolved = registry.resolve("MasterFont");
    let fallback = resolved.real_name().unwrap_or("");
    resolve_chat_font_6f2a1f40(pref_4e, misc_ui, fallback)
}

/// 基准语料缺省 `MasterFont` 路径便捷入口（`Fonts\dfst-m3u.ttf`）。
pub fn resolve_chat_font_default_skin(pref_4e: u32, misc_ui: &MiscUiConfig) -> ChatFontResolve {
    resolve_chat_font_6f2a1f40(pref_4e, misc_ui, WAR3SKINS_DFST_PATH)
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE_MISCUI: &[u8] = br#"
[Misc]
FontTexture=dfst-m3u.ttf

[ChatFonts]
ChatFontEnabled=1
ChatFontCount=5
ChatFontDisplayName0="Simplified"
ChatFont0="Fonts\dfst-m3u.ttf"
ChatFont1="Fonts\dffn_b31.ttf"
ChatFont2="Fonts\frizqt__.ttf"
ChatFont3="Fonts\tt5500m_.ttf"
ChatFont4="Fonts\DFHeiMd.ttf"

[FontHeights]
ChatEditBar=0.013               // chat edit bar text
ChatHistory=0.011               // chat history area
ChatroomChatEditBox=0.015       // pre-game chatroom
WorldFrameChatMessage=0.013     // in-game chat text
"#;

    #[test]
    fn parse_miscui_strips_inline_comments_and_quotes() {
        let cfg = MiscUiConfig::from_miscdata(SAMPLE_MISCUI);
        assert_eq!(cfg.font_texture.as_deref(), Some("dfst-m3u.ttf"));
        assert_eq!(
            cfg.font_texture_path().as_deref(),
            Some("Fonts\\dfst-m3u.ttf")
        );
        assert!(cfg.chat_font_enabled);
        assert_eq!(cfg.chat_font_count, 5);
        assert_eq!(cfg.chat_fonts.len(), 5);
        assert_eq!(cfg.chat_font(0), Some("Fonts\\dfst-m3u.ttf"));
        assert_eq!(cfg.chat_font(2), Some("Fonts\\frizqt__.ttf"));
        assert_eq!(cfg.chat_font(3), Some("Fonts\\tt5500m_.ttf"));
        assert_eq!(cfg.chat_font(9), None);
        assert_eq!(cfg.font_height("ChatEditBar"), Some(0.013));
        assert_eq!(cfg.font_height("ChatroomChatEditBox"), Some(0.015));
        assert_eq!(cfg.font_height("ChatHistory"), Some(0.011));
        assert_eq!(cfg.font_height("WorldFrameChatMessage"), Some(0.013));
        assert_eq!(cfg.chatroom_editbox_height(), 0.015);
        assert_eq!(cfg.hud_chat_edit_bar_height(), 0.013);
    }

    #[test]
    fn resolve_chat_font_matches_e4_four_branches() {
        let cfg = MiscUiConfig::from_miscdata(SAMPLE_MISCUI);
        let r0 = resolve_chat_font_default_skin(0, &cfg);
        assert_eq!(r0.path, "Fonts\\dfst-m3u.ttf");
        assert!(!r0.used_master_fallback);

        let r2 = resolve_chat_font_default_skin(2, &cfg);
        assert_eq!(r2.path, "Fonts\\frizqt__.ttf");
        assert!(!r2.used_master_fallback);

        let r3 = resolve_chat_font_default_skin(3, &cfg);
        assert_eq!(r3.path, "Fonts\\tt5500m_.ttf");
        assert!(!r3.used_master_fallback);

        let r9 = resolve_chat_font_default_skin(9, &cfg);
        assert_eq!(r9.path, "Fonts\\dfst-m3u.ttf");
        assert!(r9.used_master_fallback);
    }

    #[test]
    fn missing_miscui_returns_default_without_error() {
        let cfg = MiscUiConfig::from_miscdata(b"");
        assert_eq!(cfg.font_texture, None);
        assert_eq!(cfg.chat_font_count, 0);
        assert_eq!(cfg.chatroom_editbox_height(), 0.015);
        assert_eq!(cfg.hud_chat_edit_bar_height(), 0.013);
    }
}
