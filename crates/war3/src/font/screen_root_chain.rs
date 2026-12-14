//! 屏根继承链字号、`EditTextHeight` 压倒门、两记核心勘误与无名代码建帧普查纯核
//! （E-0334 增补 MENU-EV9 §A/§C / 契约 MF-1 与 MF-3，2026-12-08 MENU-FONT-W 纯消费写码窗）。
//!
//! # 证据契约
//!
//! - **权威来源**：`docs/evidence/e0334.md`「增补（MENU-EV9）」§A/§C、
//!   `evidence/summaries/menu-ev9-static-corpus.txt`（§1/§3，36/36 PASS）、
//!   `evidence/summaries/menu-ev9-emu.txt`（E1/E2/E3，28/28 PASS）；零新 REA job。
//! - **MF-1 屏根继承链与 `EditTextHeight` 压倒门**：
//!   - `StandardFrameTemplate`（11 本地屏根）与 `BattleNetFrameTemplate`（2 BN 屏根）均声明
//!     `DecorateFileNames` ＋ `FrameFont "MasterFont", 0.015, ""`；`INHERITS` 拷贝表
//!     `0x6fb66028[1] = FUN_6f06ea10` 拷贝 `+0x50`（FrameFont 位 4）/`+0x54`（DecorateFileNames）/
//!     `+0x8c`（高）/`+0x94`（flags）/`+0x74`（名）；
//!   - `FUN_6f0959a0` 四门组合在 `[0x6fbb9ca8] = FUN_6f2b7040`（勘误一）静态安装后，对
//!     `DecorateFileNames ∧ FrameFont` 解析 `"MasterFont"` → `"Fonts\dfst-m3u.ttf"` 并调
//!     `SetFont` 写屏根 `+0x30`（实名 face 句柄）、留 `+0x34 = 0`；
//!   - 编辑框（屏 3 `GamePortEditBox` / 屏 8 `PlayerNameEditBox`，无 `EditTextFrame`、无
//!     `EditTextHeight`）与无名代码建帧（如 `CMainMenu+0x24c` 版本串）在父链 `FUN_6f0999d0` /
//!     `FUN_6f0999b0` 止于屏根**分支 2**：高＝`FUN_6f17fb40(柄)`＝`(px / Y) * 0.6f`
//!     （Y=600 → `px=15`, `0x3c75c290` ≈ `0.015f`；Y=768 → `px=19`, `0x3c733334` ≈ `0.014843751f`）；
//!   - `apply[10] FUN_6f0937d0`：`EditTextHeight`（bit `0x20` → `FUN_6f0b0500@0x6f093965` 写
//!     `+0x24c` 与 6 内建帧 `+0x34`）**先于** `def+0x1f0 EditTextFrame`（`@0x6f093a39`）；
//!     `+0x34 > 0` 在父链**分支 1** 压倒父链高但柄仍独立走父链；
//!   - 缺省档 `0.012f`（`0x3c449ba6`）仅在无 `StandardFrameTemplate` 且无代码 `SetFont` 的
//!     裸根链（如 `CTitle` `"Warcraft III"`）生效。
//! - **MF-3 两记核心勘误与 43 站 / 28 宿主普查**：
//!   - **勘误一（对 E-0275③）**：`DAT_6fbb9ca8` 全镜像恰 36 引用，唯一写站 `0x6f090bc0`
//!     (`mov [0x6fbb9ca8], ecx; ret`) ← 唯一调用站 `CGlueMgr` ctor `0x6f2a7951` 传入
//!     `FUN_6f2b7040`（len `0x3b`，sha256 `37c7625a…741932c`；三支：命中→skin 查表 / 未命中→空 /
//!     空键→不调 skin 且空）——回调非零为常态，非运行期钩。
//!   - **勘误二（对 E-0096②）**：`FUN_6f175f20` 全镜像恰 4 站＝`FUN_6f175e20` 初装 `FRIZQT`
//!     槽 0/1 后，被 `FUN_6f0280e0` 读 `UI\MiscUI.txt [Misc] FontTexture` 经 `FUN_6f153e10`
//!     (`Fonts\%s`) 覆写槽 0/1 为 `Fonts\dfst-m3u.ttf @ 0.012f`（释放旧 FRIZQT 柄）。
//!   - **43 站 / 28 宿主穷尽普查**（`FUN_6f0a9560`）：类I 显式 Skin 20 宿主 31 站 /
//!     类II 控件内建父链 5 宿主 9 站 / 类III 裸建帧父链 2 宿主 2 站（`CMainMenu+0x24c` 版本串
//!     ＋`CTitle` `"Warcraft III"`） / 工厂壳 1 宿主 1 站；合计类II+类III＝**11 站**无自有字体，
//!     中文语料下两路（屏根分支 2 / 裸根槽 0 分支 4）全落 `Fonts\dfst-m3u.ttf`。

use super::chain::{
    default_slot_height, handle_px_height_to_ui, resolve_font_height, FontHandle,
    FontHeightSelection, FrameHeightFacet,
};
use super::face_load::VersionedNameRegistry;
use super::misc_ui::MiscUiConfig;
use super::{FRIZQT_TTF, SLOT_EFFECTIVE_SCALE, WAR3SKINS_DFST_PATH};

// ─────────────────────────────────────────────────────────────────────────────
// 一、MF-1 解析器 / INHERITS / apply[10] / 屏根模板静态钉（MENU-EV9 §A）
// ─────────────────────────────────────────────────────────────────────────────

/// `EditTextHeight` 解析写体 `FUN_6f0854e0`（tok=`0x15e` 经 `FUN_6f0851e0`：`def+0x190|=0x20`, `def+0x1d4=h`）。
pub const FN_PARSE_EDIT_TEXT_HEIGHT: u32 = 0x6f08_54e0;
pub const TOK_EDIT_TEXT_HEIGHT: u32 = 0x15e;
pub const EDIT_TEXT_HEIGHT_DEF_FLAG_BIT: u32 = 0x20;
pub const EDIT_TEXT_HEIGHT_DEF_OFF: u32 = 0x1d4;

/// `FontHeight` 解析写体 `FUN_6f082000`（tok=`0x16d` 经 `FUN_6f081c90`：`def+0x190|=1`, `def+0x194=h`）。
pub const FN_PARSE_FONT_HEIGHT: u32 = 0x6f08_2000;
pub const TOK_FONT_HEIGHT: u32 = 0x16d;

/// `FrameFont` 解析写体 `FUN_6f075cb0`（tok=`0x17d` 经 `FUN_6f074590`：`def+0x50|=4`, `+0x74/+0x8c/+0x94`）。
pub const FN_PARSE_FRAME_FONT: u32 = 0x6f07_5cb0;
pub const TOK_FRAME_FONT: u32 = 0x17d;

/// `INHERITS` 拷贝表 VA（`0x6fb66028`：`[1]=FUN_6f06ea10` FRAME、`[10]=FUN_6f084bf0` EDITBOX）。
pub const INHERITS_COPY_TABLE_VA: u32 = 0x6fb6_6028;
pub const FN_INHERITS_COPY_FRAME: u32 = 0x6f06_ea10;
pub const FN_INHERITS_COPY_EDITBOX: u32 = 0x6f08_4bf0;

/// `apply[10] FUN_6f0937d0` 序锚：`bit 0x20 → FUN_6f0b0500` 先于 `def+0x1f0 EditTextFrame → FUN_6f095a50`。
pub const FN_APPLY_EDITBOX: u32 = 0x6f09_37d0;
pub const APPLY10_EDIT_TEXT_HEIGHT_SITE: u32 = 0x6f09_3965;
pub const APPLY10_EDIT_TEXT_FRAME_SITE: u32 = 0x6f09_3a39;

/// `CEditBox::SetTextHeight`（`FUN_6f0b0500`；全 `.text` 恰 1 调用站 `0x6f093965`）。
pub const FN_EDITBOX_SET_TEXT_HEIGHT: u32 = 0x6f0b_0500;
pub const EDITBOX_SET_TEXT_HEIGHT_CALLERS_1: [u32; 1] = [0x6f09_3965];

/// `SetFontHeight`（`FUN_6f09cea0`；全 `.text` 恰 11 站，全在控件/apply 带，零屏幕槽 55）。
pub const FN_SET_FONT_HEIGHT: u32 = 0x6f09_cea0;
pub const SET_FONT_HEIGHT_CALLERS_11: [u32; 11] = [
    0x6f09_3296,
    0x6f0a_a9d7,
    0x6f0b_051b,
    0x6f0b_0535,
    0x6f0b_054f,
    0x6f0b_0569,
    0x6f0b_0583,
    0x6f0b_05a6,
    0x6f0b_3062,
    0x6f0b_3777,
    0x6f0b_5065,
];

/// `CEditBox` 8 帧 `SetFontHandle`（`FUN_6f0b02e0`；零调用零表引用＝死体/孤儿）。
///
/// RENDER-EV-99 事实④⑤ 体形精化：1 basic block / 112B **八站直线体**——对
/// `+0x254..+0x270` 八内建文字帧（与 [`FN_EDITBOX_SET_TEXT_HEIGHT`] 写带同域）
/// 逐帧 `push esi; mov ecx,[帧]; call FUN_6f09ce30`（站 `0x6f0b02f1..0x6f0b0345`，
/// 步进 12B），`ret 4`；`FUN_6f09ce30`＝`[+0x30]` 句柄引用获取写（`FUN_6f04f200`）
/// ＋`vt+0x7c` 派发（e0236 域 SetFontHandle 槽语义；EV99 ④ 记名 SetZ——名面差异
/// 登记归字体线域窗，与本文件命名不冲突）。
pub const FN_EDITBOX_SET_FONT_HANDLE_DEAD: u32 = 0x6f0b_02e0;

/// `StandardFrameTemplate`／`BattleNetFrameTemplate` 共用声明字体名与字号。
pub const STANDARD_FRAME_TEMPLATE_FONT_NAME: &str = "MasterFont";
pub const STANDARD_FRAME_TEMPLATE_HEIGHT_UI: f32 = 0.015;
pub const STANDARD_FRAME_TEMPLATE_HEIGHT_BITS: u32 = 0x3c75_c28f;

/// Y=600 下 15px 句柄经 `FUN_6f17fb40` 回算的 UI 字号位型（`f32(f32(15/600)*0.6f) = 0x3c75c290`）。
pub const STDROOT_HEIGHT_600_BITS: u32 = 0x3c75_c290;
/// Y=768 下 19px 句柄经 `FUN_6f17fb40` 回算的 UI 字号位型（`f32(f32(19/768)*0.6f) = 0x3c733334`）。
pub const STDROOT_HEIGHT_768_BITS: u32 = 0x3c73_3334;
/// 缺省档槽 0 字号位型（`0.012f = 0x3c449ba6`，仅裸根链生效）。
pub const BARE_ROOT_DEFAULT_HEIGHT_BITS: u32 = 0x3c44_9ba6;

/// 继承 `StandardFrameTemplate` 的本地屏根帧恰 11 个（`S1.std_roots_11`，按 FDF 文件名升序）。
pub const STANDARD_FRAME_TEMPLATE_LOCAL_ROOTS_11: [(&str, &str); 11] = [
    ("CampaignMenu.fdf", "CampaignMenu"),
    ("CustomCampaignMenu.fdf", "CustomCampaignMenu"),
    ("LoadSavedGameScreen.fdf", "LoadSavedGameScreen"),
    ("LocalMultiplayerCreate.fdf", "LocalMultiplayerCreate"),
    ("LocalMultiplayerJoin.fdf", "LocalMultiplayerJoin"),
    ("LocalMultiplayerLoad.fdf", "LocalMultiplayerLoad"),
    ("MainMenu.fdf", "MainMenuFrame"),
    ("OptionsMenu.fdf", "OptionsMenu"),
    ("SinglePlayerMenu.fdf", "SinglePlayerMenu"),
    ("Skirmish.fdf", "Skirmish"),
    ("ViewReplayScreen.fdf", "ViewReplayScreen"),
];

/// 继承 `BattleNetFrameTemplate` 的屏根帧恰 2 个（`S1.std_roots_11`）。
pub const BATTLENET_FRAME_TEMPLATE_ROOTS_2: [(&str, &str); 2] = [
    ("BattleNetChatroom.fdf", "BattleNetChatroom"),
    ("BattleNetMain.fdf", "BattleNetMainFrame"),
];

/// 本地屏枚举中继承 `StandardFrameTemplate` 的 11 屏集合（与 E-0008 屏枚举对位）。
pub const STANDARD_FRAME_TEMPLATE_LOCAL_SCREEN_IDS: [u8; 11] = [2, 3, 4, 5, 6, 7, 8, 9, 10, 13, 14];

/// 屏枚举是否为 11 个 `StandardFrameTemplate` 本地屏根之一。
pub fn screen_inherits_standard_frame_template(screen_id: u8) -> bool {
    STANDARD_FRAME_TEMPLATE_LOCAL_SCREEN_IDS.contains(&screen_id)
}

/// 屏根 FDF 名是否为 `StandardFrameTemplate`（11）或 `BattleNetFrameTemplate`（2）继承根。
pub fn root_name_inherits_frame_font_template(root_name: &str) -> bool {
    STANDARD_FRAME_TEMPLATE_LOCAL_ROOTS_11
        .iter()
        .chain(BATTLENET_FRAME_TEMPLATE_ROOTS_2.iter())
        .any(|&(_, name)| name == root_name)
}

// ─────────────────────────────────────────────────────────────────────────────
// 二、MF-3 两记核心勘误静态钉与纯核（MENU-EV9 §C.1–2 / E1 & E3）
// ─────────────────────────────────────────────────────────────────────────────

/// 勘误一（对 E-0275③）：`DAT_6fbb9ca8` 全镜像引用总数（36 处）。
pub const ERRATUM1_HOOK_ADDR: u32 = 0x6fbb_9ca8;
pub const ERRATUM1_HOOK_REF_COUNT: usize = 36;
/// `DAT_6fbb9ca8` 唯一写站 `0x6f090bc0`（`89 0d a8 9c bb 6f c3`：`mov [0x6fbb9ca8], ecx; ret`）。
pub const ERRATUM1_HOOK_WRITER_FN: u32 = 0x6f09_0bc0;
pub const ERRATUM1_HOOK_WRITER_BYTES: [u8; 7] = [0x89, 0x0d, 0xa8, 0x9c, 0xbb, 0x6f, 0xc3];
/// `0x6f090bc0` 唯一调用站：`CGlueMgr` ctor `0x6f2a7951`（前驱 `0x6f2a78f9: mov ecx, 0x6f2b7040`）。
pub const ERRATUM1_HOOK_CALLER_SITE: u32 = 0x6f2a_7951;
pub const ERRATUM1_HOOK_LOAD_ECX_SITE: u32 = 0x6f2a_78f9;
/// 静态安装的 skin 解析回调 `FUN_6f2b7040`（len `0x3b`，`0x6f2b7058 call FUN_6f324ad0`）。
pub const ERRATUM1_SKIN_CALLBACK_FN: u32 = 0x6f2b_7040;
pub const ERRATUM1_SKIN_CALLBACK_LEN: usize = 0x3b;
pub const ERRATUM1_SKIN_CALLBACK_SHA256: &str =
    "37c7625abae1293179db52676c5e4ae6f98b6ac3df6c839417edd003a741932c";
/// 勘误一定谳：`DAT_6fbb9ca8` 静态安装方存在（在 `CGlueMgr` ctor 安装 `FUN_6f2b7040`）。
pub const ERRATUM1_HOOK_STATICALLY_INSTALLED: bool = true;

/// 勘误二（对 E-0096②）：`FUN_6f175f20` 全镜像恰 4 站调用点
/// （`FUN_6f0280e0` `Misc\FontTexture` 0/1 两站＋`FUN_6f175e20` `FRIZQT` 0/1 两站）。
pub const ERRATUM2_SLOT_LOAD_FN: u32 = 0x6f17_5f20;
pub const ERRATUM2_SLOT_LOAD_CALLERS_4: [u32; 4] =
    [0x6f02_8361, 0x6f02_8371, 0x6f17_5ecd, 0x6f17_5edd];
/// `FUN_6f0280e0`（`war3skins` 装载后读 `[Misc] FontTexture` 覆写全局缺省槽 0/1）。
pub const ERRATUM2_FONT_TEXTURE_OVERWRITE_FN: u32 = 0x6f02_80e0;
/// `FUN_6f153e10`（`sprintf("Fonts\\%s", name)` 路径拼装体）。
pub const ERRATUM2_FONT_FMT_FN: u32 = 0x6f15_3e10;

/// `FUN_6f2b7040` 三支纯核（MENU-EV9 E1：`cb_hit` / `cb_miss` / `cb_empty`）：
/// - 空键 → 不调 skin，返回空串（`*buf = 0`）；
/// - 命中 → 调 `FUN_6f324ad0(key, 0)` 返回实名（如 `"Fonts\\dfst-m3u.ttf"`）；
/// - 未命中 → 调 skin 后未命中返回空串（`*buf = 0`）。
pub fn callback_6f2b7040(key: &str, skin: &VersionedNameRegistry) -> (String, bool) {
    if key.is_empty() {
        return (String::new(), false);
    }
    let val = skin.resolve(key).real_name().unwrap_or("").to_owned();
    (val, true)
}

/// `FRAME` 定义字体块（`FUN_6f075cb0` 写、`FUN_6f06ea10` INHERITS 拷贝、`FUN_6f0959a0` 施加）。
#[derive(Debug, Clone, PartialEq)]
pub struct FrameFontDef {
    /// `+0x50` bit2（`0x4`）：`FrameFont` 在场位。
    pub has_frame_font: bool,
    /// `+0x54`：`DecorateFileNames` 标志。
    pub decorate_file_names: bool,
    /// `+0x74`：字体名（如 `"MasterFont"`）。
    pub font_name: String,
    /// `+0x8c`：请求字号（UI 域 y 单位，如 `0.015`）。
    pub height_ui: f32,
    /// `+0x94`：字体旗标。
    pub flags: u32,
}

impl FrameFontDef {
    /// `StandardFrameTemplate`／`BattleNetFrameTemplate` 语料声明：
    /// `DecorateFileNames` ＋ `FrameFont "MasterFont", 0.015, ""`。
    pub fn standard_frame_template() -> Self {
        Self {
            has_frame_font: true,
            decorate_file_names: true,
            font_name: STANDARD_FRAME_TEMPLATE_FONT_NAME.to_owned(),
            height_ui: STANDARD_FRAME_TEMPLATE_HEIGHT_UI,
            flags: 0,
        }
    }
}

/// `FUN_6f06ea10`（INHERITS 表 `[1]` FRAME 拷贝体）：显式拷贝 `+0x50/+0x54/+0x8c/+0x94/+0x74`。
pub fn inherits_copy_frame_font(template: &FrameFontDef) -> FrameFontDef {
    template.clone()
}

/// `FUN_6f0959a0`（FRAME 字体 apply 四门组合，MENU-EV9 E1）产出的 `SetFont` 调用参。
#[derive(Debug, Clone, PartialEq)]
pub struct ApplySetFontCall {
    pub font_name: String,
    pub height_ui: f32,
    pub flags: u32,
    pub used_skin_callback: bool,
}

/// `FUN_6f0959a0` 四门组合真字节模型（E1：`apply_dec1_ff1` / `apply_dec0_ff1` /
/// `apply_dec1_ff0` / `apply_cb0`）：
/// - `has_frame_font == false`（`+0x50` bit2 清）→ 不调 `SetFont`（`None`）；
/// - `decorate_file_names && hook_installed` → 经 `FUN_6f2b7040` 解析实名后 `SetFont`；
/// - 否则跳过回调，原样传 `def.font_name`。
pub fn apply_frame_font_6f0959a0(
    def: &FrameFontDef,
    hook_installed: bool,
    skin: &VersionedNameRegistry,
) -> Option<ApplySetFontCall> {
    if !def.has_frame_font {
        return None;
    }
    if def.decorate_file_names && hook_installed {
        let (resolved, _) = callback_6f2b7040(&def.font_name, skin);
        Some(ApplySetFontCall {
            font_name: resolved,
            height_ui: def.height_ui,
            flags: def.flags,
            used_skin_callback: true,
        })
    } else {
        Some(ApplySetFontCall {
            font_name: def.font_name.clone(),
            height_ui: def.height_ui,
            flags: def.flags,
            used_skin_callback: false,
        })
    }
}

/// `FUN_6f153e10`（`sprintf("Fonts\\%s", filename)`，MENU-EV9 E3）。
pub fn format_fonts_path_6f153e10(filename: &str) -> String {
    format!("Fonts\\{filename}")
}

/// 全局缺省槽 `DAT_6fbe3b74[0..2]` 覆写状态机（勘误二 / MENU-EV9 E3）：
/// 1. `FUN_6f175e20` 初装槽 0/1 为 `Fonts\FRIZQT__.TTF @ 0.012f`；
/// 2. `FUN_6f0280e0` 读 `UI\MiscUI.txt [Misc] FontTexture`（如 `dfst-m3u.ttf`）→
///    `FUN_6f153e10` 拼 `"Fonts\\dfst-m3u.ttf"` → `FUN_6f175f20(0/1)` 释放旧柄并覆写双槽。
#[derive(Debug, Clone, PartialEq)]
pub struct DefaultFontSlotsState {
    pub slots: [(u32, String, f32); 2],
    pub released_handles: Vec<u32>,
    next_handle: u32,
}

impl DefaultFontSlotsState {
    /// 阶段 1：`FUN_6f175e20` 初装 `FRIZQT__.TTF @ 0.012f`（槽 0/1）。
    pub fn init_frizqt() -> Self {
        let path = format_fonts_path_6f153e10(FRIZQT_TTF);
        Self {
            slots: [
                (0xaa00_0001, path.clone(), SLOT_EFFECTIVE_SCALE),
                (0xaa00_0002, path, SLOT_EFFECTIVE_SCALE),
            ],
            released_handles: Vec::new(),
            next_handle: 0xbb00_0001,
        }
    }

    /// 阶段 2：`FUN_6f0280e0` 读 `[Misc] FontTexture` 后调 `FUN_6f175f20(0/1)` 覆写双槽。
    /// `font_texture` 为 `None`/空串时不覆写（保留初装 `FRIZQT`）。
    pub fn overwrite_from_font_texture(&mut self, font_texture: Option<&str>) -> bool {
        let Some(name) = font_texture.filter(|s| !s.is_empty()) else {
            return false;
        };
        let path = format_fonts_path_6f153e10(name);
        for slot in &mut self.slots {
            if slot.0 != 0 {
                self.released_handles.push(slot.0);
            }
            let h = self.next_handle;
            self.next_handle += 1;
            *slot = (h, path.clone(), SLOT_EFFECTIVE_SCALE);
        }
        true
    }

    /// `FUN_6f175f00(slot)`：返回指定槽的当前 `(handle, path, height_ui)`。
    pub fn slot(&self, index: usize) -> Option<(u32, &str, f32)> {
        self.slots.get(index).map(|(h, p, s)| (*h, p.as_str(), *s))
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// 三、分支 2 量化回算高与 `apply[10]` / 编辑框字号链纯核（MENU-EV9 E2）
// ─────────────────────────────────────────────────────────────────────────────

/// 句柄创建期像素高量化＋`FUN_6f17fb40` 回算 UI 字号（MENU-EV9 E2）：
/// - 创建期像素高：`px = trunc((req_height_ui / 0.6) * viewport_y + 0.5)`，钳 `[2, 32]`（`FUN_6f0e1200`）；
/// - `FUN_6f17fb40(柄)` 回算：`f32(f32(px) / f32(viewport_y)) * 0.6f`（[`handle_px_height_to_ui`]）。
///
/// 钉值对拍（`req_height_ui = 0.015`）：
/// - `viewport_y = 600.0` → `(15, 0x3c75c290)`（`0.015000001f`）
/// - `viewport_y = 768.0` → `(19, 0x3c733334)`（`0.014843751f ≠ 0.015f`）
pub fn screen_root_quantized_height_ui(req_height_ui: f32, viewport_y: f32) -> (u32, f32) {
    if !(viewport_y > 0.0 && viewport_y.is_finite()) {
        return (15, req_height_ui);
    }
    let req_px = (req_height_ui / 0.6) * viewport_y;
    let floored = req_px.max(2.0);
    let px = ((floored + 0.5) as u32).clamp(2, 32);
    let ui_h = handle_px_height_to_ui(px, viewport_y);
    (px, ui_h)
}

/// 编辑框主文字帧 `+0x254` 的字号父链求解（MENU-EV9 E2 四场景全覆盖）：
/// - `own_edit_text_height > 0.0` → **分支 1**（`EditTextHeight` 写 `+0x254+0x34` 压倒父链高，
///   字体柄仍独立走父链）；
/// - 否则若祖先链存在屏根 `FrameFont`（如 `StandardFrameTemplate` `0.015`）→ **分支 2**
///   （`+0x34 = 0`、`+0x30 != 0` → `FUN_6f17fb40` 句柄量化回算高）；
/// - 否则（无模板裸根，如 `CTitle`）→ **分支 4**（全局槽 0 = `0.012f`，`0x3c449ba6`）。
pub fn resolve_editbox_font_height(
    own_edit_text_height: f32,
    ancestor_frame_font_height_ui: Option<f32>,
    viewport_y: f32,
) -> (FontHeightSelection, f32) {
    let own = FrameHeightFacet {
        size: own_edit_text_height,
        handle_pxh: None,
    };
    let anc_storage = ancestor_frame_font_height_ui
        .filter(|h| *h > 0.0)
        .map(|h_ui| {
            let (px, _) = screen_root_quantized_height_ui(h_ui, viewport_y);
            FrameHeightFacet {
                size: 0.0, // FUN_6f09ce60 SetFont 不写 +0x34（E2.root_setfont_600）
                handle_pxh: Some((FontHandle::new(1), px)),
            }
        });
    let ancestors: &[FrameHeightFacet] = match anc_storage.as_ref() {
        Some(f) => std::slice::from_ref(f),
        None => &[],
    };
    let sel = resolve_font_height(own, ancestors, viewport_y);
    let height = match sel {
        FontHeightSelection::OwnFrame(h)
        | FontHeightSelection::FromHandle { height: h, .. }
        | FontHeightSelection::DefaultSlot { height: h } => h,
    };
    (sel, height)
}

/// `apply[10]`（`FUN_6f0937d0`）步序模拟：`EditTextHeight`（bit `0x20` → `FUN_6f0b0500`）
/// **先于** `EditTextFrame`（`def+0x1f0` → `FUN_6f095a50` → TEXT apply）；
/// `EditTextFrame` 仅通过 `SetFont` 写 `+0x30`（不触 `+0x34`），除非 TEXT 定义显式带 `FontHeight`。
/// 返回终态 `(+0x254 字号 +0x34, +0x254 句柄请求高 Option<f32>, 最终父链字号)`。
pub fn apply10_editbox_font_resolve(
    edit_text_height: Option<f32>,
    edit_text_frame_font_height: Option<f32>,
    edit_text_frame_explicit_font_height: Option<f32>,
    screen_root_font_height: Option<f32>,
    viewport_y: f32,
) -> (f32, Option<f32>, FontHeightSelection) {
    // 步 1（@0x6f093965）：bit 0x20 EditTextHeight → FUN_6f0b0500 写 +0x254+0x34。
    let mut s34 = edit_text_height.filter(|h| *h > 0.0).unwrap_or(0.0);
    // 步 2（@0x6f093a39）：def+0x1f0 EditTextFrame → TEXT apply：
    //   FrameFont 写 +0x30（不动 +0x34）；仅当 TEXT def 含显式 FontHeight 才写 +0x34。
    let mut own_handle_req = None;
    if let Some(h) = edit_text_frame_font_height.filter(|h| *h > 0.0) {
        own_handle_req = Some(h);
    }
    if let Some(fh) = edit_text_frame_explicit_font_height.filter(|h| *h > 0.0) {
        s34 = fh;
    }
    let own = FrameHeightFacet {
        size: s34,
        handle_pxh: own_handle_req.map(|h| {
            let (px, _) = screen_root_quantized_height_ui(h, viewport_y);
            (FontHandle::new(2), px)
        }),
    };
    let anc_storage = screen_root_font_height.filter(|h| *h > 0.0).map(|h| {
        let (px, _) = screen_root_quantized_height_ui(h, viewport_y);
        FrameHeightFacet {
            size: 0.0,
            handle_pxh: Some((FontHandle::new(1), px)),
        }
    });
    let ancestors: &[FrameHeightFacet] = match anc_storage.as_ref() {
        Some(f) => std::slice::from_ref(f),
        None => &[],
    };
    let sel = resolve_font_height(own, ancestors, viewport_y);
    (s34, own_handle_req, sel)
}

// ─────────────────────────────────────────────────────────────────────────────
// 四、全 `.text` `FUN_6f0a9560` 43 站 / 28 宿主普查与无名代码建帧路由（MENU-EV9 §C.3–4）
// ─────────────────────────────────────────────────────────────────────────────

/// 代码建 `CTextFrame` 包装函数 `FUN_6f0a9560` 与底层 ctor `FUN_6f0a9000`。
pub const CTEXTFRAME_CREATE_FN: u32 = 0x6f0a_9560;
pub const CTEXTFRAME_CTOR_FN: u32 = 0x6f0a_9000;
/// `FUN_6f0a9000` 全 `.text` 恰 3 站（`FUN_6f0a9560` / `CListBoxItem` / `CTimerTextFrame`）。
pub const CTEXTFRAME_CTOR_CALLERS_3: [u32; 3] = [0x6f0a_95b9, 0x6f0a_c8a2, 0x6f28_9170];

/// 统计钉（`S3.a9560_a9000_totals` / `S3.hosts_28_exact`）：
/// 28 宿主 43 站 = 类I(20/31) + 类II(5/9) + 类III(2/2) + 工厂壳(1/1)。
pub const CTEXTFRAME_CREATE_SITE_COUNT: usize = 43;
pub const CTEXTFRAME_CREATE_HOST_COUNT: usize = 28;
pub const CTEXTFRAME_CLASS1_HOSTS: usize = 20;
pub const CTEXTFRAME_CLASS1_SITES: usize = 31;
pub const CTEXTFRAME_CLASS2_HOSTS: usize = 5;
pub const CTEXTFRAME_CLASS2_SITES: usize = 9;
pub const CTEXTFRAME_CLASS3_HOSTS: usize = 2;
pub const CTEXTFRAME_CLASS3_SITES: usize = 2;
pub const CTEXTFRAME_FACTORY_HOSTS: usize = 1;
pub const CTEXTFRAME_FACTORY_SITES: usize = 1;
/// 无自有字体属性的代码建帧总数（类II 9 站 ＋ 类III 2 站 ＝ 11 站）。
pub const CTEXTFRAME_UNNAMED_PARENT_CHAIN_SITES: usize = 11;

/// `CMainMenu+0x24c` 版本串宿主与站锚（`%d.%d.%d.%d`, FIXEDSIZE `0x8`, JustH=RIGHT `2`）。
pub const CMAINMENU_VERSION_HOST_FN: u32 = 0x6f2b_e270;
pub const CMAINMENU_VERSION_CREATE_SITE: u32 = 0x6f2b_e4e0;
/// `CTitle` `"Warcraft III"` 宿主与站锚（裸根，零 `SetFont` → 槽 0 `[Misc] FontTexture` @ `0.012f`）。
pub const CTITLE_TEXT_HOST_FN: u32 = 0x6f2a_8ca0;
pub const CTITLE_TEXT_CREATE_SITE: u32 = 0x6f2a_8d2f;
pub const CTITLE_TEXT_STR: &str = "Warcraft III";

/// `"FRIZQT__.TTF"` 全镜像仅 2 处引用时的唯一硬编码特例 `FUN_6f0ca1d0`
/// （仅由控制台消息队列 3 站调用，非主菜单线；`S3.frizqt_sole_exception`）。
pub const FRIZQT_SOLE_EXCEPTION_FN: u32 = 0x6f0c_a1d0;
pub const FRIZQT_SOLE_EXCEPTION_CALLERS_3: [u32; 3] = [0x6f18_cbce, 0x6f18_ccf5, 0x6f18_cd24];

/// `FUN_6f0a9560` 宿主四类划分（`S3.hosts_28_exact`）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CodeTextFrameClass {
    /// 类I：显式 Skin / ChatFont（20 宿主 31 站 → `[Default]` 或 `[ChatFonts]`）。
    Class1ExplicitSkin,
    /// 类II：控件内建走父链（5 宿主 9 站：IME/CEditBox/CTextButtonFrame/ListCol/CTextArea）。
    Class2WidgetInnerParentChain,
    /// 类III：裸建帧走父链（2 宿主 2 站：`CMainMenu+0x24c` 版本串、`CTitle` `"Warcraft III"`）。
    Class3BareHostParentChain,
    /// 工厂壳（1 宿主 1 站：`0x6f08edd0` jmp `0x6f0a9560`）。
    FactoryShell,
}

/// 单个 `FUN_6f0a9560` 宿主普查条目。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CodeTextFrameHostEntry {
    pub host_va: u32,
    pub class: CodeTextFrameClass,
    pub sites: &'static [u32],
}

/// 全 `.text` `FUN_6f0a9560` 28 宿主 43 站穷尽清单（按宿主 VA 升序，与 `menu-ev9-static-corpus.txt` 逐项一致）。
pub const CTEXTFRAME_CREATE_HOSTS_28: [CodeTextFrameHostEntry; 28] = [
    CodeTextFrameHostEntry {
        host_va: 0x6f08_edd0,
        class: CodeTextFrameClass::FactoryShell,
        sites: &[0x6f08_edd4],
    },
    CodeTextFrameHostEntry {
        host_va: 0x6f0a_a8f0,
        class: CodeTextFrameClass::Class2WidgetInnerParentChain,
        sites: &[0x6f0a_a943],
    },
    CodeTextFrameHostEntry {
        host_va: 0x6f0a_e290,
        class: CodeTextFrameClass::Class2WidgetInnerParentChain,
        sites: &[
            0x6f0a_e3ff,
            0x6f0a_e43a,
            0x6f0a_e588,
            0x6f0a_e5e0,
            0x6f0a_e6a7,
        ],
    },
    CodeTextFrameHostEntry {
        host_va: 0x6f0b_2010,
        class: CodeTextFrameClass::Class2WidgetInnerParentChain,
        sites: &[0x6f0b_209e],
    },
    CodeTextFrameHostEntry {
        host_va: 0x6f0b_4df0,
        class: CodeTextFrameClass::Class2WidgetInnerParentChain,
        sites: &[0x6f0b_4f24],
    },
    CodeTextFrameHostEntry {
        host_va: 0x6f0b_5c90,
        class: CodeTextFrameClass::Class2WidgetInnerParentChain,
        sites: &[0x6f0b_5eb5],
    },
    CodeTextFrameHostEntry {
        host_va: 0x6f28_8840,
        class: CodeTextFrameClass::Class1ExplicitSkin,
        sites: &[0x6f28_8964],
    },
    CodeTextFrameHostEntry {
        host_va: 0x6f29_2420,
        class: CodeTextFrameClass::Class1ExplicitSkin,
        sites: &[0x6f29_2828],
    },
    CodeTextFrameHostEntry {
        host_va: 0x6f29_2970,
        class: CodeTextFrameClass::Class1ExplicitSkin,
        sites: &[0x6f29_2d69],
    },
    CodeTextFrameHostEntry {
        host_va: 0x6f29_2ed0,
        class: CodeTextFrameClass::Class1ExplicitSkin,
        sites: &[0x6f29_2ef2, 0x6f29_2fce, 0x6f29_30c7],
    },
    CodeTextFrameHostEntry {
        host_va: 0x6f29_3200,
        class: CodeTextFrameClass::Class1ExplicitSkin,
        sites: &[0x6f29_353a, 0x6f29_35f8, 0x6f29_36e7],
    },
    CodeTextFrameHostEntry {
        host_va: 0x6f29_3890,
        class: CodeTextFrameClass::Class1ExplicitSkin,
        sites: &[0x6f29_3a4c, 0x6f29_3b31],
    },
    CodeTextFrameHostEntry {
        host_va: 0x6f29_3c70,
        class: CodeTextFrameClass::Class1ExplicitSkin,
        sites: &[0x6f29_3f44],
    },
    CodeTextFrameHostEntry {
        host_va: 0x6f29_4050,
        class: CodeTextFrameClass::Class1ExplicitSkin,
        sites: &[0x6f29_418d],
    },
    CodeTextFrameHostEntry {
        host_va: 0x6f29_4260,
        class: CodeTextFrameClass::Class1ExplicitSkin,
        sites: &[0x6f29_4454, 0x6f29_452f],
    },
    CodeTextFrameHostEntry {
        host_va: 0x6f29_4610,
        class: CodeTextFrameClass::Class1ExplicitSkin,
        sites: &[0x6f29_4ace, 0x6f29_4ba9],
    },
    CodeTextFrameHostEntry {
        host_va: 0x6f29_4c90,
        class: CodeTextFrameClass::Class1ExplicitSkin,
        sites: &[0x6f29_4cc7],
    },
    CodeTextFrameHostEntry {
        host_va: 0x6f29_98f0,
        class: CodeTextFrameClass::Class1ExplicitSkin,
        sites: &[0x6f29_9b40],
    },
    CodeTextFrameHostEntry {
        host_va: 0x6f2a_8ca0,
        class: CodeTextFrameClass::Class3BareHostParentChain,
        sites: &[0x6f2a_8d2f],
    },
    CodeTextFrameHostEntry {
        host_va: 0x6f2b_e270,
        class: CodeTextFrameClass::Class3BareHostParentChain,
        sites: &[0x6f2b_e4e0],
    },
    CodeTextFrameHostEntry {
        host_va: 0x6f2c_4350,
        class: CodeTextFrameClass::Class1ExplicitSkin,
        sites: &[0x6f2c_4410],
    },
    CodeTextFrameHostEntry {
        host_va: 0x6f2d_dcc0,
        class: CodeTextFrameClass::Class1ExplicitSkin,
        sites: &[0x6f2d_defe],
    },
    CodeTextFrameHostEntry {
        host_va: 0x6f2e_67f0,
        class: CodeTextFrameClass::Class1ExplicitSkin,
        sites: &[0x6f2e_6995, 0x6f2e_6bf9, 0x6f2e_6e45],
    },
    CodeTextFrameHostEntry {
        host_va: 0x6f2e_7b60,
        class: CodeTextFrameClass::Class1ExplicitSkin,
        sites: &[0x6f2e_7cbe, 0x6f2e_7d26],
    },
    CodeTextFrameHostEntry {
        host_va: 0x6f2e_9d40,
        class: CodeTextFrameClass::Class1ExplicitSkin,
        sites: &[0x6f2e_9d6e],
    },
    CodeTextFrameHostEntry {
        host_va: 0x6f37_f380,
        class: CodeTextFrameClass::Class1ExplicitSkin,
        sites: &[0x6f37_f47a],
    },
    CodeTextFrameHostEntry {
        host_va: 0x6f39_ca70,
        class: CodeTextFrameClass::Class1ExplicitSkin,
        sites: &[0x6f39_cc5f, 0x6f39_cd74],
    },
    CodeTextFrameHostEntry {
        host_va: 0x6f3b_f490,
        class: CodeTextFrameClass::Class1ExplicitSkin,
        sites: &[0x6f3b_f5fd],
    },
];

/// 无名代码建帧（类II 9 站 ＋ 类III 2 站 ＝ 11 站）的父链落点分流结果（MENU-EV9 §C.4）。
#[derive(Debug, Clone, PartialEq)]
pub enum UnnamedCodeFrameRoute {
    /// 屏根继承 `StandardFrameTemplate`（如 `MainMenuFrame` → `CMainMenu+0x24c` 版本串）：
    /// 父链止于屏根**分支 2**（`MasterFont → dfst`，`+0x30` 句柄量化回算高 ≈ `0.015f`）。
    StandardRootBranch2 {
        font_path: String,
        px_height: u32,
        height_ui: f32,
    },
    /// 无模板裸根（如 `CTitle` `"Warcraft III"`）：
    /// 父链尽落**槽 0 分支 4**（`[Misc] FontTexture` 覆写后的 `dfst @ 0.012f`；无配置退 `FRIZQT`）。
    BareRootSlot0Branch4 { font_path: String, height_ui: f32 },
}

impl UnnamedCodeFrameRoute {
    /// 生效字体路径。
    pub fn font_path(&self) -> &str {
        match self {
            Self::StandardRootBranch2 { font_path, .. }
            | Self::BareRootSlot0Branch4 { font_path, .. } => font_path,
        }
    }

    /// 生效 UI 字号（`0.6` y 域）。
    pub fn height_ui(&self) -> f32 {
        match self {
            Self::StandardRootBranch2 { height_ui, .. }
            | Self::BareRootSlot0Branch4 { height_ui, .. } => *height_ui,
        }
    }
}

/// 11 站无名代码建帧父链分流纯核（MENU-EV9 §C.4）：
/// - `has_standard_frame_root == true`（`MainMenuFrame` 等 11 本地屏根）→ 分支 2
///   `MasterFont→Fonts\dfst-m3u.ttf` @ `screen_root_quantized_height_ui(0.015, viewport_y)`；
/// - `has_standard_frame_root == false`（`CTitle` 等裸根）→ 槽 0 分支 4
///   `misc_ui.font_texture_path()`（基准语料 `Fonts\dfst-m3u.ttf`；缺档退 `Fonts\FRIZQT__.TTF`）
///   @ `0.012f`（`0x3c449ba6`）。
pub fn route_unnamed_code_frame(
    has_standard_frame_root: bool,
    misc_ui: Option<&MiscUiConfig>,
    viewport_y: f32,
) -> UnnamedCodeFrameRoute {
    if has_standard_frame_root {
        let (px_height, height_ui) =
            screen_root_quantized_height_ui(STANDARD_FRAME_TEMPLATE_HEIGHT_UI, viewport_y);
        UnnamedCodeFrameRoute::StandardRootBranch2 {
            font_path: WAR3SKINS_DFST_PATH.to_owned(),
            px_height,
            height_ui,
        }
    } else {
        let font_path = misc_ui
            .and_then(MiscUiConfig::font_texture_path)
            .unwrap_or_else(|| format_fonts_path_6f153e10(FRIZQT_TTF));
        UnnamedCodeFrameRoute::BareRootSlot0Branch4 {
            font_path,
            height_ui: default_slot_height(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn skin_master_dfst() -> VersionedNameRegistry {
        let mut r = VersionedNameRegistry::new();
        r.insert_main("MasterFont", WAR3SKINS_DFST_PATH);
        r
    }

    #[test]
    fn erratum1_callback_and_apply_four_gates_match_e1() {
        let skin = skin_master_dfst();
        // E1.cb_hit / cb_miss / cb_empty
        assert_eq!(
            callback_6f2b7040("MasterFont", &skin),
            ("Fonts\\dfst-m3u.ttf".to_owned(), true)
        );
        assert_eq!(
            callback_6f2b7040("MissingKey", &skin),
            (String::new(), true)
        );
        assert_eq!(callback_6f2b7040("", &skin), (String::new(), false));

        // E1 四门组合
        let tpl = FrameFontDef::standard_frame_template();
        let copied = inherits_copy_frame_font(&tpl);
        assert_eq!(copied, tpl);

        let a = apply_frame_font_6f0959a0(&copied, true, &skin).expect("dec1_ff1");
        assert_eq!(a.font_name, "Fonts\\dfst-m3u.ttf");
        assert_eq!(a.height_ui.to_bits(), STANDARD_FRAME_TEMPLATE_HEIGHT_BITS);
        assert!(a.used_skin_callback);

        let mut dec0 = copied.clone();
        dec0.decorate_file_names = false;
        let b = apply_frame_font_6f0959a0(&dec0, true, &skin).expect("dec0_ff1");
        assert_eq!(b.font_name, "MasterFont");
        assert!(!b.used_skin_callback);

        let mut ff0 = copied.clone();
        ff0.has_frame_font = false;
        assert!(apply_frame_font_6f0959a0(&ff0, true, &skin).is_none());

        let d = apply_frame_font_6f0959a0(&copied, false, &skin).expect("cb0");
        assert_eq!(d.font_name, "MasterFont");
        assert!(!d.used_skin_callback);
    }

    #[test]
    fn screen_root_branch2_and_edit_text_height_override_match_e2() {
        // Y=600 → 15px, 0x3c75c290
        let (px600, h600) = screen_root_quantized_height_ui(0.015, 600.0);
        assert_eq!(px600, 15);
        assert_eq!(h600.to_bits(), STDROOT_HEIGHT_600_BITS);

        // Y=768 → 19px, 0x3c733334 (≠ 0.015f)
        let (px768, h768) = screen_root_quantized_height_ui(0.015, 768.0);
        assert_eq!(px768, 19);
        assert_eq!(h768.to_bits(), STDROOT_HEIGHT_768_BITS);
        assert_ne!(h768.to_bits(), STANDARD_FRAME_TEMPLATE_HEIGHT_BITS);

        // EditTextHeight = 0.018 → 分支 1 压倒父链
        let (sel_eth, h_eth) = resolve_editbox_font_height(0.018, Some(0.015), 768.0);
        assert_eq!(sel_eth, FontHeightSelection::OwnFrame(0.018));
        assert_eq!(h_eth.to_bits(), 0x3c93_74bc);

        // apply[10] 序：bit 0x20 EditTextHeight 先于 EditTextFrame；EditTextFrame 不清 +0x34
        let (s34, own_req, sel_a10) =
            apply10_editbox_font_resolve(Some(0.018), Some(0.015), None, Some(0.015), 600.0);
        assert_eq!(s34.to_bits(), 0x3c93_74bc);
        assert_eq!(own_req, Some(0.015));
        assert_eq!(sel_a10, FontHeightSelection::OwnFrame(0.018));

        // 裸根（无模板）→ 分支 4 0.012f (0x3c449ba6)
        let (sel_bare, h_bare) = resolve_editbox_font_height(0.0, None, 600.0);
        assert_eq!(
            sel_bare,
            FontHeightSelection::DefaultSlot {
                height: SLOT_EFFECTIVE_SCALE
            }
        );
        assert_eq!(h_bare.to_bits(), BARE_ROOT_DEFAULT_HEIGHT_BITS);
    }

    #[test]
    fn erratum2_slot0_overwrite_matches_e3() {
        let mut slots = DefaultFontSlotsState::init_frizqt();
        assert_eq!(
            slots.slot(0),
            Some((0xaa00_0001, "Fonts\\FRIZQT__.TTF", 0.012))
        );
        assert_eq!(
            slots.slot(1),
            Some((0xaa00_0002, "Fonts\\FRIZQT__.TTF", 0.012))
        );
        assert!(slots.released_handles.is_empty());

        assert!(slots.overwrite_from_font_texture(Some("dfst-m3u.ttf")));
        assert_eq!(slots.released_handles, vec![0xaa00_0001, 0xaa00_0002]);
        assert_eq!(
            slots.slot(0),
            Some((0xbb00_0001, "Fonts\\dfst-m3u.ttf", 0.012))
        );
        assert_eq!(
            slots.slot(1),
            Some((0xbb00_0002, "Fonts\\dfst-m3u.ttf", 0.012))
        );
    }

    #[test]
    fn census_43_sites_28_hosts_and_unnamed_routes_close() {
        assert_eq!(
            CTEXTFRAME_CREATE_HOSTS_28.len(),
            CTEXTFRAME_CREATE_HOST_COUNT
        );
        let total_sites: usize = CTEXTFRAME_CREATE_HOSTS_28
            .iter()
            .map(|h| h.sites.len())
            .sum();
        assert_eq!(total_sites, CTEXTFRAME_CREATE_SITE_COUNT);
        let count_class = |cls| -> (usize, usize) {
            let hosts: Vec<_> = CTEXTFRAME_CREATE_HOSTS_28
                .iter()
                .filter(|h| h.class == cls)
                .collect();
            (hosts.len(), hosts.iter().map(|h| h.sites.len()).sum())
        };
        assert_eq!(
            count_class(CodeTextFrameClass::Class1ExplicitSkin),
            (CTEXTFRAME_CLASS1_HOSTS, CTEXTFRAME_CLASS1_SITES)
        );
        assert_eq!(
            count_class(CodeTextFrameClass::Class2WidgetInnerParentChain),
            (CTEXTFRAME_CLASS2_HOSTS, CTEXTFRAME_CLASS2_SITES)
        );
        assert_eq!(
            count_class(CodeTextFrameClass::Class3BareHostParentChain),
            (CTEXTFRAME_CLASS3_HOSTS, CTEXTFRAME_CLASS3_SITES)
        );
        assert_eq!(
            count_class(CodeTextFrameClass::FactoryShell),
            (CTEXTFRAME_FACTORY_HOSTS, CTEXTFRAME_FACTORY_SITES)
        );
        assert_eq!(
            CTEXTFRAME_CLASS2_SITES + CTEXTFRAME_CLASS3_SITES,
            CTEXTFRAME_UNNAMED_PARENT_CHAIN_SITES
        );

        let cfg = MiscUiConfig::from_miscdata(b"[Misc]\nFontTexture=dfst-m3u.ttf\n");
        let ver = route_unnamed_code_frame(true, Some(&cfg), 600.0);
        assert_eq!(ver.font_path(), "Fonts\\dfst-m3u.ttf");
        assert_eq!(ver.height_ui().to_bits(), STDROOT_HEIGHT_600_BITS);

        let title = route_unnamed_code_frame(false, Some(&cfg), 600.0);
        assert_eq!(title.font_path(), "Fonts\\dfst-m3u.ttf");
        assert_eq!(title.height_ui().to_bits(), BARE_ROOT_DEFAULT_HEIGHT_BITS);
    }
}
