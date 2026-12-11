//! MENU-FOCUS8-W（R196，2026-12-11）契约验收套件：E-0325 增补十二（MENU-EV18
//! R194 纯取证窗，落库 `351d8467`）事实㊻–㊿ 消费——ControlStyle 名表→def 旗标
//! 字→域B 装配位全链（事实㊿）＋slot52/53 消费谱（事实㊻）＋Storm!#401 alloc
//! 四参签名（事实㊼）＋95cb0 四函数连并勘正（事实㊽）＋BN 四类 slot55 边表与
//! 两 vtable RTTI（事实㊾）。
//!
//! - 头注释契约：E-ID＝E-0325 增补十二；写码窗代号 MENU-FOCUS8-W；权威面＝
//!   `docs/evidence/e0325.md` 增补十二事实㊻–㊿＋勘正候选汇总＋沿留带；验收
//!   向量＝`evidence/summaries/e0325n-focusxref-ev.txt`（**66 PASS / 0 FAIL /
//!   0 SKIP**，11,478 B，sha256 `153756feec4bfec6afde1675b95786cbcaa930c9e532f448
//!   ac01ffc22ed0786b`）；模型来源＝`evidence/parsers/probe_e0325n_focusxref_ev.py`
//!   （零桥 capstone＋byte-scan＋全域普查；Storm.dll 只读静态）。声明「钉值
//!   机械引用／纯核逐句转录」「消费窗零 REA job」。
//! - 钉值纪律：名表/位级向量＝摘要 §F 行机械摘取＋手算位形；语料钉值＝生效链
//!   （E-0130 `War3Patch>War3xLocal>War3x>war3` 首命中）原始 FDF 机械解析——
//!   `ControlStyle` 声明 24 条逐条转录＋Tab 环成员帧的 INHERITS 逐帧转录＝
//!   **期望值绝不取自本实现输出**；活档面＝基准 Game.dll 只读直读（身份钉
//!   sha256）复验摘要钉站。
//! - 零 War3.exe 启动/attach、零运行期探针、零视觉判读、零 REA job；语料/活档
//!   缺席＝skip-with-reason。

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use war3::fdf::registry::factory_targets as ftg;
use war3::fdf::{Block, Document, Entry, Stmt, Value};
use war3::game_hud::frame_chain;
use war3::glue::bnet::classes;
use war3::glue::controls::{self, Creation, CONTROL_FAMILY};
use war3::glue::ctrlrt::domain_b;
use war3::glue::ctrlrt::style::{
    control_style_row, parse_control_style, serialize_control_style, transfer_style_bits,
    ControlStyleRow, ATTR_DISPATCH_HOST_VA, BIT10_WRAPPER_VA, CONTROL_STYLE_TABLE,
    CONTROL_STYLE_TABLE_VA, OFF_STYLE_COUNT, OFF_STYLE_NAME_ARRAY, PARSE_CLONES, PARSE_DELIMITERS,
    PARSE_DELIMITERS_VA, PARSE_HANDLER_VA, PARSE_TOKEN_CAP, SERIALIZER_VA, SERIALIZE_JOINER,
    SERIALIZE_JOINER_VA, TRANSFER_DISPATCH_SLOT, TRANSFER_DISPATCH_TABLE_VA, TRANSFER_HANDLER_VA,
};
use war3::glue::ctrlrt::{targets as ctrlrt_targets, DomainState};
use war3::glue::evtchain::targets as evt_targets;
use war3::glue::hostface;
use war3::loader::installroot::sha256_file;
use war3::menuflow::tabnav::{
    assemble_domain_b_from_style, button_state_from_style, button_state_index,
    DOMAIN_A_ACTIVE_FOCUS_BIT, DOMAIN_A_FOCUS_ELIGIBLE_BIT, DOMAIN_A_HILIGHT_BIT,
    DOMAIN_A_PRESSED_BIT, DOMAIN_B_ASSEMBLY_BIT, DOMAIN_B_LOW_BIT, TAB_RING_EDGES,
};
use war3::mpq::{crypt::CryptTable, Archive};
use war3::pe::PeImage;
use war3::render::frameui::visgate_e0325::{hide_self, set_bit1_explicit, show_self};
use war3::rtti;
use war3::world_runtime::cache_hashtable::container as gc_container;

const ROOT: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../..");
const SUMMARY_REL: &str = "evidence/summaries/e0325n-focusxref-ev.txt";
const SUMMARY_LEN: usize = 11_478;
const SUMMARY_SHA256: &str = "153756feec4bfec6afde1675b95786cbcaa930c9e532f448ac01ffc22ed0786b";
const CORPUS: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../testdata/WarcraftIIIFrozenThrone"
);
const GAME_DLL_SHA256: &str = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a";

// ─────────────────────────
// 摘要钉值（§A–§F 行机械摘录）
// ─────────────────────────

/// §A slot52/53 消费谱站址（A1/A2/A5/A8/A13/A14）。
const SLOT52_HIDE_BODY: u32 = 0x6f09_a320;
const SLOT53_SHOW_BODY: u32 = 0x6f09_d450;
const SLOT52_DIRECT_CALL_SITE: u32 = 0x6f28_88aa;
const SLOT52_TAIL_JUMP_SITE: u32 = 0x6f0a_345f;
const SLOT53_TAIL_JUMP_SITE: u32 = 0x6f0a_3bd2;
const SLOT52_OVERRIDE_BODY: u32 = 0x6f0a_3430;
const SLOT53_OVERRIDE_BODY: u32 = 0x6f0a_3ba0;
const REWRITER_SITES: [u32; 3] = [0x6f09_9684, 0x6f09_a352, 0x6f09_d487];
const TOOLTIP_CREATE_FN: u32 = 0x6f28_8840;
const TOOLTIP_START_CALL_SITE: u32 = 0x6f29_f4cc;

/// §E 两 vtable 与基表。
const VT_CBUTTONFRAME: u32 = 0x6f95_b318;
const VT_CCONTROL: u32 = 0x6f95_cbf4;
const VT_CGLUEBUTTONWAR3: u32 = 0x6f97_5d40;
const VT_CPORTRAITBUTTON: u32 = 0x6f99_22fc;
/// CButtonFrame 槽66 纹理状态索引选择器（三表同值；增补十一事实㊷）。
const SLOT66_TEXTURE_SELECTOR: u32 = 0x6f0a_add0;
const SHARED_FOCUS_NOTIFY_SLOTS: [usize; 6] = [43, 44, 60, 61, 65, 67];

/// §C 四函数连并界（C1–C4）：起点/体长/尾间隙。
const SPLIT_FNS: [u32; 4] = [0x6f09_5cb0, 0x6f09_5df0, 0x6f09_6160, 0x6f09_61b0];
const SPLIT_SIZES: [u32; 4] = [317, 877, 79, 54];
const SPLIT_GAPS: [u32; 3] = [3, 3, 1];
const MERGED_EXTENT_END: u32 = 0x6f09_61e6;

/// §D BN 四类 slot55 边表（成对形逐站解码；`双链＝两独立环`）。
const BN_EDGE_TABLES: [(&str, u32, u32, &[(u32, u32)]); 4] = [
    (
        "CBattleNetChatPanel",
        0x6f97_e340,
        0x6f2b_7560,
        &[(0x2e4, 0x2ec), (0x2ec, 0x348), (0x348, 0x34c)],
    ),
    (
        "CBattleNetClanInviteDialog",
        0x6f97_dc60,
        0x6f2b_8690,
        &[(0x1e4, 0x1f8), (0x1f8, 0x214)],
    ),
    (
        "CBattleNetCustomJoinPanel",
        0x6f98_023c,
        0x6f2b_92c0,
        &[
            (0x240, 0x208),
            (0x208, 0x204),
            (0x1e0, 0x1e4),
            (0x1e4, 0x1f0),
        ],
    ),
    (
        "CBattleNetStandardPanel",
        0x6f98_1ad8,
        0x6f2b_b770,
        &[(0x250, 0x240), (0x240, 0x24c)],
    ),
];

// ─────────────────────────
// 语料钉值（生效链原始 FDF 机械解析）
// ─────────────────────────

/// MPQ 生效链（E-0130／E-0044 键值降序＝查找优先序，首命中胜出）。
const MPQ_CHAIN: [&str; 4] = ["War3Patch.mpq", "War3xLocal.mpq", "War3x.mpq", "war3.mpq"];
const GLUE_DIR: &str = "UI\\FrameDef\\Glue\\";
/// 生效 FDF 件数（四档 listfile `.fdf` 并集，全部可读可解析）。
const EFFECTIVE_FDF_COUNT: usize = 86;

/// menuflow 12 屏生效源（屏号, 文件名, 生效档）。
const EFFECTIVE_SCREENS: [(u8, &str, &str); 12] = [
    (2, "MainMenu.fdf", "War3xLocal.mpq"),
    (3, "OptionsMenu.fdf", "War3Patch.mpq"),
    (4, "SinglePlayerMenu.fdf", "War3xLocal.mpq"),
    (5, "Skirmish.fdf", "War3Patch.mpq"),
    (6, "CustomCampaignMenu.fdf", "War3xLocal.mpq"),
    (8, "LocalMultiplayerJoin.fdf", "War3Patch.mpq"),
    (9, "LocalMultiplayerCreate.fdf", "War3Patch.mpq"),
    (10, "LocalMultiplayerLoad.fdf", "War3Patch.mpq"),
    (11, "GameChatroom.fdf", "War3xLocal.mpq"),
    (12, "ScoreScreen.fdf", "War3xLocal.mpq"),
    (13, "LoadSavedGameScreen.fdf", "War3Patch.mpq"),
    (14, "ViewReplayScreen.fdf", "War3Patch.mpq"),
];

/// 生效语料 `ControlStyle` 声明全表（24 条；`(生效档, FDF 路径, 宿主帧型,
/// 宿主帧名, 原文值)`）——声明全部落在按钮族模板帧与两枚直接声明帧，值域恰
/// 三种子（旗标 `0x51`／`0x41`／`0x1`）。
const CONTROL_STYLE_DECLARATIONS: [(&str, &str, &str, &str, &str); 24] = [
    (
        "War3Patch.mpq",
        "UI\\FrameDef\\Glue\\BattleNetChatPanel.fdf",
        "GLUEBUTTON",
        "IconicButtonTemplate",
        "AUTOTRACK|HIGHLIGHTONFOCUS|HIGHLIGHTONMOUSEOVER",
    ),
    (
        "War3xLocal.mpq",
        "UI\\FrameDef\\Glue\\BattleNetClanPane.fdf",
        "GLUEBUTTON",
        "InviteRefreshButton",
        "AUTOTRACK|HIGHLIGHTONMOUSEOVER",
    ),
    (
        "War3xLocal.mpq",
        "UI\\FrameDef\\Glue\\BattleNetCustomJoinPanel.fdf",
        "GLUEBUTTON",
        "GameRefreshButton",
        "AUTOTRACK|HIGHLIGHTONMOUSEOVER",
    ),
    (
        "War3Patch.mpq",
        "UI\\FrameDef\\Glue\\BattleNetMain.fdf",
        "GLUEBUTTON",
        "IconButtonTemplate",
        "AUTOTRACK|HIGHLIGHTONFOCUS|HIGHLIGHTONMOUSEOVER",
    ),
    (
        "War3Patch.mpq",
        "UI\\FrameDef\\Glue\\BattleNetProfilePanel.fdf",
        "TEXTBUTTON",
        "LadderButtonTemplate",
        "AUTOTRACK|HIGHLIGHTONFOCUS|HIGHLIGHTONMOUSEOVER",
    ),
    (
        "War3Patch.mpq",
        "UI\\FrameDef\\Glue\\BattleNetProfilePanel.fdf",
        "GLUEBUTTON",
        "ClanButtonTemplate",
        "AUTOTRACK|HIGHLIGHTONFOCUS|HIGHLIGHTONMOUSEOVER",
    ),
    (
        "War3Patch.mpq",
        "UI\\FrameDef\\Glue\\BattleNetTeamPanel.fdf",
        "GLUEBUTTON",
        "InviteRefreshButton",
        "AUTOTRACK|HIGHLIGHTONMOUSEOVER",
    ),
    (
        "War3Patch.mpq",
        "UI\\FrameDef\\Glue\\BattleNetTemplates.fdf",
        "TEXTBUTTON",
        "BattleNetButtonTemplate",
        "AUTOTRACK|HIGHLIGHTONMOUSEOVER",
    ),
    (
        "War3Patch.mpq",
        "UI\\FrameDef\\Glue\\BattleNetTemplates.fdf",
        "TEXTBUTTON",
        "BattleNetBorderedButtonTemplate",
        "AUTOTRACK|HIGHLIGHTONMOUSEOVER",
    ),
    (
        "War3xLocal.mpq",
        "UI\\FrameDef\\Glue\\ScoreScreen.fdf",
        "BUTTON",
        "ScoreScreenTabButtonTemplate",
        "AUTOTRACK|HIGHLIGHTONMOUSEOVER",
    ),
    (
        "War3xLocal.mpq",
        "UI\\FrameDef\\Glue\\ScoreScreen.fdf",
        "GLUECHECKBOX",
        "ScoreScreen5ColumnButtonTemplate",
        "AUTOTRACK|HIGHLIGHTONMOUSEOVER",
    ),
    (
        "War3xLocal.mpq",
        "UI\\FrameDef\\Glue\\ScoreScreen.fdf",
        "GLUECHECKBOX",
        "ScoreScreen4ColumnButtonTemplate",
        "AUTOTRACK|HIGHLIGHTONMOUSEOVER",
    ),
    (
        "War3xLocal.mpq",
        "UI\\FrameDef\\Glue\\ScoreScreen.fdf",
        "GLUETEXTBUTTON",
        "ScoreScreenBottomButtonTemplate",
        "AUTOTRACK|HIGHLIGHTONMOUSEOVER",
    ),
    (
        "War3xLocal.mpq",
        "UI\\FrameDef\\Glue\\ScoreScreen.fdf",
        "GLUECHECKBOX",
        "ScoreScreenBottomCheckButtonTemplate",
        "AUTOTRACK|HIGHLIGHTONMOUSEOVER",
    ),
    (
        "War3xLocal.mpq",
        "UI\\FrameDef\\Glue\\StandardTemplates.fdf",
        "TEXTBUTTON",
        "StandardButtonTemplate",
        "AUTOTRACK|HIGHLIGHTONMOUSEOVER",
    ),
    (
        "War3xLocal.mpq",
        "UI\\FrameDef\\Glue\\StandardTemplates.fdf",
        "TEXTBUTTON",
        "StandardBorderedButtonTemplate",
        "AUTOTRACK|HIGHLIGHTONMOUSEOVER",
    ),
    (
        "War3xLocal.mpq",
        "UI\\FrameDef\\Glue\\StandardTemplates.fdf",
        "TEXTBUTTON",
        "StandardSmallButtonTemplate",
        "AUTOTRACK|HIGHLIGHTONMOUSEOVER",
    ),
    (
        "War3xLocal.mpq",
        "UI\\FrameDef\\Glue\\StandardTemplates.fdf",
        "TEXTBUTTON",
        "CampaignButtonTemplate",
        "AUTOTRACK|HIGHLIGHTONMOUSEOVER",
    ),
    (
        "War3xLocal.mpq",
        "UI\\FrameDef\\Glue\\StandardTemplates.fdf",
        "TEXTBUTTON",
        "CampaignArrowButtonTemplate",
        "AUTOTRACK|HIGHLIGHTONFOCUS|HIGHLIGHTONMOUSEOVER",
    ),
    (
        "War3xLocal.mpq",
        "UI\\FrameDef\\Glue\\StandardTemplates.fdf",
        "TEXTBUTTON",
        "CampaignCameraButtonTemplate",
        "AUTOTRACK|HIGHLIGHTONFOCUS|HIGHLIGHTONMOUSEOVER",
    ),
    (
        "War3xLocal.mpq",
        "UI\\FrameDef\\Glue\\StandardTemplates.fdf",
        "GLUEBUTTON",
        "StandardIconicButtonTemplate",
        "AUTOTRACK|HIGHLIGHTONFOCUS|HIGHLIGHTONMOUSEOVER",
    ),
    (
        "War3Patch.mpq",
        "UI\\FrameDef\\UI\\EscMenuTemplates.fdf",
        "GLUETEXTBUTTON",
        "EscMenuButtonTemplate",
        "AUTOTRACK|HIGHLIGHTONMOUSEOVER",
    ),
    (
        "War3Patch.mpq",
        "UI\\FrameDef\\UI\\QuestDialog.fdf",
        "GLUEBUTTON",
        "QuestButtonTemplate",
        "AUTOTRACK",
    ),
    (
        "War3Patch.mpq",
        "UI\\FrameDef\\UI\\QuestDialog.fdf",
        "GLUEBUTTON",
        "QuestListItemButton",
        "AUTOTRACK",
    ),
];

/// 语料三种子值→旗标字（名表位 OR 手算；`HIGHLIGHTONFOCUS`=0x10、
/// `HIGHLIGHTONMOUSEOVER`=0x40、`AUTOTRACK`=0x1）。
const CORPUS_SEED_FLAGS: [(&str, u32); 3] = [
    ("AUTOTRACK", 0x1),
    ("AUTOTRACK|HIGHLIGHTONMOUSEOVER", 0x41),
    ("AUTOTRACK|HIGHLIGHTONFOCUS|HIGHLIGHTONMOUSEOVER", 0x51),
];

/// Tab 环成员帧的模板→`ControlStyle`（环成员帧直接 INHERITS 的模板；空串＝
/// 继承链上无声明＝旗标 0）。期望值取自 [`CONTROL_STYLE_DECLARATIONS`] 原始
/// 声明行（测试内再对生效语料复读）。
const RING_TEMPLATE_STYLE: [(&str, &str); 7] = [
    ("StandardButtonTemplate", "AUTOTRACK|HIGHLIGHTONMOUSEOVER"),
    (
        "StandardSmallButtonTemplate",
        "AUTOTRACK|HIGHLIGHTONMOUSEOVER",
    ),
    (
        "StandardIconicButtonTemplate",
        "AUTOTRACK|HIGHLIGHTONFOCUS|HIGHLIGHTONMOUSEOVER",
    ),
    ("EscMenuButtonTemplate", "AUTOTRACK|HIGHLIGHTONMOUSEOVER"),
    (
        "ScoreScreenBottomButtonTemplate",
        "AUTOTRACK|HIGHLIGHTONMOUSEOVER",
    ),
    ("StandardEditBoxTemplate", ""),
    ("StandardDecoratedEditBoxTemplate", ""),
];

/// Tab 环成员帧（[`TAB_RING_EDGES`] 宿主∪目标）在生效语料中的 Frame 声明
/// （屏号, 帧名, 帧型, INHERITS 模板）——54 帧逐帧转录。
const RING_FRAME_DECLS: [(u8, &str, &str, &str); 54] = [
    (
        2,
        "BattleNetButton",
        "GLUETEXTBUTTON",
        "StandardButtonTemplate",
    ),
    (
        2,
        "CreditsButton",
        "GLUETEXTBUTTON",
        "StandardButtonTemplate",
    ),
    (2, "ExitButton", "GLUETEXTBUTTON", "StandardButtonTemplate"),
    (
        2,
        "LocalAreaNetworkButton",
        "GLUETEXTBUTTON",
        "StandardButtonTemplate",
    ),
    (
        2,
        "OptionsButton",
        "GLUETEXTBUTTON",
        "StandardButtonTemplate",
    ),
    (
        2,
        "SinglePlayerButton",
        "GLUETEXTBUTTON",
        "StandardButtonTemplate",
    ),
    (
        3,
        "CancelButton",
        "GLUETEXTBUTTON",
        "StandardButtonTemplate",
    ),
    (
        3,
        "ConfirmCancelButton",
        "GLUETEXTBUTTON",
        "StandardButtonTemplate",
    ),
    (
        3,
        "ConfirmOKButton",
        "GLUETEXTBUTTON",
        "StandardButtonTemplate",
    ),
    (
        3,
        "GameplayButton",
        "GLUETEXTBUTTON",
        "StandardButtonTemplate",
    ),
    (3, "OKButton", "GLUETEXTBUTTON", "StandardButtonTemplate"),
    (3, "SoundButton", "GLUETEXTBUTTON", "StandardButtonTemplate"),
    (3, "VideoButton", "GLUETEXTBUTTON", "StandardButtonTemplate"),
    (
        4,
        "AddProfileButton",
        "GLUETEXTBUTTON",
        "StandardSmallButtonTemplate",
    ),
    (
        4,
        "CampaignButton",
        "GLUETEXTBUTTON",
        "StandardButtonTemplate",
    ),
    (
        4,
        "CancelButton",
        "GLUETEXTBUTTON",
        "StandardButtonTemplate",
    ),
    (
        4,
        "CustomCampaignButton",
        "GLUETEXTBUTTON",
        "StandardButtonTemplate",
    ),
    (
        4,
        "DeleteProfileButton",
        "GLUETEXTBUTTON",
        "StandardSmallButtonTemplate",
    ),
    (
        4,
        "LoadSavedButton",
        "GLUETEXTBUTTON",
        "StandardButtonTemplate",
    ),
    (4, "NewProfileEditBox", "EDITBOX", "StandardEditBoxTemplate"),
    (
        4,
        "ProfileButton",
        "GLUEBUTTON",
        "StandardIconicButtonTemplate",
    ),
    (
        4,
        "SelectProfileButton",
        "GLUETEXTBUTTON",
        "StandardSmallButtonTemplate",
    ),
    (
        4,
        "SkirmishButton",
        "GLUETEXTBUTTON",
        "StandardButtonTemplate",
    ),
    (
        4,
        "ViewReplayButton",
        "GLUETEXTBUTTON",
        "StandardButtonTemplate",
    ),
    (
        5,
        "AdvancedOptionsButton",
        "GLUETEXTBUTTON",
        "StandardButtonTemplate",
    ),
    (
        5,
        "CancelButton",
        "GLUETEXTBUTTON",
        "StandardButtonTemplate",
    ),
    (
        5,
        "MapInfoButton",
        "GLUETEXTBUTTON",
        "StandardButtonTemplate",
    ),
    (
        5,
        "PlayGameButton",
        "GLUETEXTBUTTON",
        "StandardButtonTemplate",
    ),
    (
        6,
        "CancelButton",
        "GLUETEXTBUTTON",
        "StandardButtonTemplate",
    ),
    (6, "OKButton", "GLUETEXTBUTTON", "StandardButtonTemplate"),
    (
        8,
        "CancelButton",
        "GLUETEXTBUTTON",
        "StandardButtonTemplate",
    ),
    (
        8,
        "CreateButton",
        "GLUETEXTBUTTON",
        "StandardButtonTemplate",
    ),
    (8, "JoinButton", "GLUETEXTBUTTON", "StandardButtonTemplate"),
    (8, "LoadButton", "GLUETEXTBUTTON", "StandardButtonTemplate"),
    (8, "PlayerNameEditBox", "EDITBOX", "StandardEditBoxTemplate"),
    (
        9,
        "AdvancedOptionsButton",
        "GLUETEXTBUTTON",
        "StandardButtonTemplate",
    ),
    (
        9,
        "CancelButton",
        "GLUETEXTBUTTON",
        "StandardButtonTemplate",
    ),
    (
        9,
        "MapInfoButton",
        "GLUETEXTBUTTON",
        "StandardButtonTemplate",
    ),
    (9, "PlayButton", "GLUETEXTBUTTON", "StandardButtonTemplate"),
    (
        10,
        "CancelButton",
        "GLUETEXTBUTTON",
        "StandardButtonTemplate",
    ),
    (10, "OKButton", "GLUETEXTBUTTON", "StandardButtonTemplate"),
    (
        11,
        "CancelButton",
        "GLUETEXTBUTTON",
        "StandardButtonTemplate",
    ),
    (11, "ChatEditBox", "SLASHCHATBOX", "StandardEditBoxTemplate"),
    (
        11,
        "StartGameButton",
        "GLUETEXTBUTTON",
        "StandardButtonTemplate",
    ),
    (
        12,
        "SaveReplayCancelButton",
        "GLUETEXTBUTTON",
        "EscMenuButtonTemplate",
    ),
    (
        12,
        "SaveReplayDeleteButton",
        "GLUETEXTBUTTON",
        "EscMenuButtonTemplate",
    ),
    (
        12,
        "SaveReplayFileEditBox",
        "EDITBOX",
        "StandardDecoratedEditBoxTemplate",
    ),
    (
        12,
        "SaveReplaySaveButton",
        "GLUETEXTBUTTON",
        "EscMenuButtonTemplate",
    ),
    (
        12,
        "ScoreScreenOkButton",
        "GLUETEXTBUTTON",
        "ScoreScreenBottomButtonTemplate",
    ),
    (
        12,
        "ScoreScreenSaveReplayButton",
        "GLUETEXTBUTTON",
        "ScoreScreenBottomButtonTemplate",
    ),
    (
        13,
        "CancelButton",
        "GLUETEXTBUTTON",
        "StandardButtonTemplate",
    ),
    (13, "OKButton", "GLUETEXTBUTTON", "StandardButtonTemplate"),
    (
        14,
        "CancelButton",
        "GLUETEXTBUTTON",
        "StandardButtonTemplate",
    ),
    (14, "OKButton", "GLUETEXTBUTTON", "StandardButtonTemplate"),
];

/// 环成员名在生效语料中**无 Frame 声明**者（屏 2 `MultiPlayerButton`／屏 5·9
/// `CreateGameButton`＝5 条声明边的目标缺席；原版解析站双查名门下不挂边——
/// 登记移交面，非本套件行为断言对象）。
const RING_UNDECLARED: [(u8, &str); 3] = [
    (2, "MultiPlayerButton"),
    (5, "CreateGameButton"),
    (9, "CreateGameButton"),
];

// ─────────────────────────
// 助手
// ─────────────────────────

fn skip_env(reason: &str) {
    println!("SKIP_ENV {reason}");
}

/// 基准 Game.dll 只读直读（缺席＝`None`；身份钉＝摘要 G1 全钉）。
fn game_dll() -> Option<Vec<u8>> {
    let p = Path::new(CORPUS).join("Game.dll");
    if !p.is_file() {
        return None;
    }
    let bin = std::fs::read(&p).expect("读 testdata 基准 Game.dll");
    assert_eq!(
        sha256_file(&p).expect("Game.dll 可读"),
        GAME_DLL_SHA256,
        "Game.dll 身份（基准门 G1）"
    );
    Some(bin)
}

fn va_u32(pe: &PeImage, va: u32) -> u32 {
    pe.read_u32(pe.va_to_rva(va).expect("VA 在映射内"))
        .expect("u32")
}

fn va_bytes<'a>(pe: &PeImage<'a>, va: u32, len: usize) -> &'a [u8] {
    pe.read(pe.va_to_rva(va).expect("VA 在映射内"), len)
        .expect("字节窗")
}

/// vtable 表尾 RTTI 定位器的类名。
fn vt_class<'a>(v: &rtti::VTable<'a>) -> Option<&'a str> {
    v.locator
        .as_ref()
        .and_then(|l| l.type_descriptor.class_name)
}

/// 两 vtable 前 `n` 槽的差分槽号（升序）。
fn vt_diff(pe: &PeImage, a: u32, b: u32, n: usize) -> Vec<usize> {
    (0..n)
        .filter(|&s| va_u32(pe, a + s as u32 * 4) != va_u32(pe, b + s as u32 * 4))
        .collect()
}

/// `E8/E9 rel32` 站的被调目标 VA（`站址+5+rel32`）。
fn call_target(pe: &PeImage, site: u32) -> u32 {
    site.wrapping_add(5).wrapping_add(va_u32(pe, site + 1))
}

/// 四档 MPQ 生效链读取器（开档一次）。
struct Corpus {
    crypt: CryptTable,
    archives: Vec<(&'static str, Archive)>,
}

impl Corpus {
    fn open() -> Option<Self> {
        let mut archives = Vec::new();
        for a in MPQ_CHAIN {
            let p = Path::new(CORPUS).join(a);
            if !p.is_file() {
                return None;
            }
            archives.push((a, Archive::open(&p).expect("MPQ open")));
        }
        Some(Corpus {
            crypt: CryptTable::new(),
            archives,
        })
    }

    /// 链序首命中档下标（存在位为准）。
    fn winner(&self, path: &str) -> Option<usize> {
        self.archives.iter().position(|(_, arch)| {
            arch.find(&self.crypt, path.as_bytes())
                .map(|(_, bi)| arch.block_table[bi as usize].exists())
                .unwrap_or(false)
        })
    }

    fn read(&mut self, idx: usize, path: &str) -> Vec<u8> {
        self.archives[idx]
            .1
            .read_file(&self.crypt, path.as_bytes())
            .unwrap_or_else(|e| panic!("read {path} from {}: {e:?}", MPQ_CHAIN[idx]))
    }

    /// 生效档 `(档下标, 文本)`。
    fn effective(&mut self, path: &str) -> Option<(usize, String)> {
        let idx = self.winner(path)?;
        Some((
            idx,
            String::from_utf8(self.read(idx, path)).expect("FDF UTF-8"),
        ))
    }

    /// 四档 listfile `.fdf` 并集（小写键）。
    fn fdf_paths(&mut self) -> BTreeSet<String> {
        let mut out = BTreeSet::new();
        for (_, arch) in &mut self.archives {
            if let Ok(lf) = arch.read_file(&self.crypt, b"(listfile)") {
                for ln in String::from_utf8_lossy(&lf).split("\r\n") {
                    let s = ln.trim();
                    if s.to_ascii_lowercase().ends_with(".fdf") {
                        out.insert(s.to_ascii_lowercase());
                    }
                }
            }
        }
        out
    }
}

/// 一条 Frame 声明（型/名/INHERITS 模板/直含 `ControlStyle`）。
#[derive(Debug, Clone, PartialEq, Eq)]
struct FrameInfo {
    kind: String,
    name: String,
    inherits: Option<String>,
    control_style: Option<String>,
}

fn value_text(values: &[Value]) -> String {
    values
        .iter()
        .map(|v| match v {
            Value::Str(s) => s.clone(),
            other => format!("{other:?}"),
        })
        .collect::<Vec<_>>()
        .join(",")
}

fn frame_info(kind: &str, name: &str, inherits: Option<&str>, body: &Block) -> FrameInfo {
    FrameInfo {
        kind: kind.to_string(),
        name: name.to_string(),
        inherits: inherits.map(str::to_string),
        control_style: body.entries.iter().find_map(|e| match e {
            Entry::Property { name, values } if name == "ControlStyle" => Some(value_text(values)),
            _ => None,
        }),
    }
}

fn walk_frames(block: &Block, out: &mut Vec<FrameInfo>) {
    for e in &block.entries {
        match e {
            Entry::Frame(f) => {
                out.push(frame_info(
                    &f.kind,
                    &f.name,
                    f.inherits.as_ref().map(|i| i.template.as_str()),
                    &f.body,
                ));
                walk_frames(&f.body, out);
            }
            Entry::Layer { body, .. } => walk_frames(body, out),
            Entry::Element(el) => walk_frames(&el.body, out),
            Entry::Property { .. } => {}
        }
    }
}

/// 文档内全部 Frame 声明（定义序＝出现序）。
fn document_frames(doc: &Document) -> Vec<FrameInfo> {
    let mut out = Vec::new();
    for s in &doc.stmts {
        if let Stmt::Frame(f) = s {
            out.push(frame_info(
                &f.kind,
                &f.name,
                f.inherits.as_ref().map(|i| i.template.as_str()),
                &f.body,
            ));
            walk_frames(&f.body, &mut out);
        }
    }
    out
}

/// 生效语料全量 Frame 声明索引（名→声明序末位＝同名取后声明）。
fn effective_frame_index(corpus: &mut Corpus) -> BTreeMap<String, FrameInfo> {
    let mut idx: BTreeMap<String, FrameInfo> = BTreeMap::new();
    for path in corpus.fdf_paths() {
        let Some((_, text)) = corpus.effective(&path) else {
            continue;
        };
        let doc: Document =
            war3::fdf::parse(&text).unwrap_or_else(|e| panic!("parse {path}: {e:?}"));
        for f in document_frames(&doc) {
            idx.insert(f.name.clone(), f);
        }
    }
    idx
}

/// 沿 INHERITS 链解析 `ControlStyle`（子覆盖父；链尽/成环＝`None`）。
fn resolve_style(idx: &BTreeMap<String, FrameInfo>, name: &str) -> Option<String> {
    let mut cur = idx.get(name)?;
    for _ in 0..16 {
        if let Some(v) = &cur.control_style {
            return Some(v.clone());
        }
        cur = idx.get(cur.inherits.as_deref()?)?;
    }
    None
}

// ─────────────────────────
// T0：证据身份钉（摘要 sha256＋计数＋事实锚）
// ─────────────────────────

#[test]
fn t0_evidence_identity_pins() {
    let path = Path::new(ROOT).join(SUMMARY_REL);
    let raw = std::fs::read(&path).expect("e0325n 摘要应存在");
    assert_eq!(raw.len(), SUMMARY_LEN, "摘要 11,478 B");
    assert_eq!(
        sha256_file(&path).expect("摘要可读"),
        SUMMARY_SHA256,
        "摘要 sha256（--write/--check 双跑同哈希在档）"
    );
    let sb = String::from_utf8(raw).expect("摘要 UTF-8");
    assert_eq!(sb.matches("[PASS]").count(), 66, "66 PASS");
    assert_eq!(sb.matches("[FAIL]").count(), 0, "零 FAIL");
    assert!(
        sb.contains("-- SUMMARY PASS=66 FAIL=0 SKIP=0"),
        "摘要总计行"
    );
    let e0325 = std::fs::read_to_string(Path::new(ROOT).join("docs/evidence/e0325.md")).unwrap();
    for anchor in [
        "## 增补十二：slot52/53 消费全谱＋Storm!#401 alloc 签名＋95cb0 四函数连并勘正＋BN 四类边表＋两 vtable RTTI＋AUTODOWN bit9 全链闭环",
        "### 事实㊻ slot52/53/d3a0/6f099610 直接 caller 全谱逐宿主定性（沿留1 清账）",
        "### 事实㊼ Storm!#401 alloc 签名语义（沿留2 清账）",
        "### 事实㊽ FUN_6f095cb0 真体逐句＋「1334B」合并界勘正（沿留3 清账）",
        "### 事实㊾ BN 四类 slot55 字段边表＋两 vtable RTTI 类身份（沿留4/5 清账）",
        "### 事实㊿ 域B bit9↔+0x18c 位级映射闭环（沿留6 清账；EV17 事实㊷ 续）",
    ] {
        assert!(e0325.contains(anchor), "e0325.md 增补十二锚：{anchor}");
    }
    // §A–§F 钉行逐条在档（本套件各测的向量出处）。
    for line in [
        "A1 slot52 直接 E8 恰 1 站 | ['0x6f2888aa']",
        "A2 slot52 E9 尾跳恰 1 站（∈6f0a3430 覆写体） | ['0x6f0a345f']",
        "A5 slot53 E9 尾跳恰 1 站（∈6f0a3ba0 覆写体） | ['0x6f0a3bd2']",
        "A7 FUN_6f09d3a0＝零消费站（E8/E9/dword/非对齐 imm 全零）＝死体登记面",
        "A8 FUN_6f099610 直接 E8 恰 3（自递归+slot52 体内+slot53 体内） | ['0x6f099684', '0x6f09a352', '0x6f09d487']",
        "A14 FUN_6f288840 唯一 caller＝0x6f29f4cc∈FUN_6f29f460",
        "B9 第四参解码域恰 {0:753, 8:120}＝旗标（非尺寸非行号） | {0: 753, 8: 120}",
        "B10 第三参负哨兵 123 站＝{-2:107, -1:16}",
        " | {-2: 107, -1: 16}",
        "B11 第三参非负域 9..8692＝源行号域",
        "C3 EV17 ㊹ extent=0x6f0961e6 复现＝318+877+80+54 四函数连并界（勘正候选成立） | 0x6f0961e6 (1334 B)",
        "C8 EV17 inventory 40 站按真体重切＝6(FN1)+28(FN2)+3(FN3)+1(FN4) 直调＋2 间接",
        "E vt 6f975d40 对 0x6f95b318 覆写槽集＝7 槽",
        "E vt 6f9922fc 对 0x6f95b318 覆写槽集＝10 槽",
        "E 两表焦点/通知槽 {43,44,60,61,65,67} 与 CButtonFrame 全同值",
        "F1 名表 0x6f959b28＝11 项×0xC {名串,旗标位,类位号} 全钉",
        "F5 6f0804b0 E8 caller 恰 3＝两克隆＋0x6f080c55∈0x6f080c30（attr 派发宿主）",
        "F7 序列化器消费链＝6f080dfe∈6f080dd0←6f08025b∈6f080250（唯一链）",
        "F8 装配步 FUN_6f093e40 全体钉",
        "F9 唯一引用＝PTR_LAB 0x6f95a4a0+0x38 槽14",
        "F10 FUN_6f095170＝bit10 包装（arg?0x400:0x400→be300/bf320 尾跳）＝零引用未接线体（登记面）",
    ] {
        assert!(sb.contains(line), "摘要钉行：{line}");
    }
}

// ─────────────────────────
// T1：⑥ 名表 11 行（摘要 F1＋活档字节双源）＋锚常量
// ─────────────────────────

#[test]
fn t1_style_table_pinned_and_live_readback() {
    // F1：11 行 {名, 旗标位, 类位号}（摘要钉值行手录；类位号 2＝CONTROL 基类域
    // 六名——探针头注「类位1」为注释面笔误，F1 钉值行/详情档 @2 为准）。
    let pinned: [(&str, u32, u32); 11] = [
        ("AUTODOWN", 0x200, 3),
        ("AUTOTRACK", 0x1, 2),
        ("CLICKONMOUSEDOWN", 0x2, 2),
        ("RELEASENOTIFY", 0x4, 2),
        ("DRAG", 0x8, 2),
        ("HIGHLIGHTONFOCUS", 0x10, 2),
        ("HIGHLIGHTONMOUSEOVER", 0x40, 2),
        ("HIGHLIGHT", 0x100, 15),
        ("SHIFTDESELECT", 0x200, 15),
        ("EXCLUSIVE", 0x200, 14),
        ("ATLEASTONE", 0x400, 14),
    ];
    let got: Vec<(&str, u32, u32)> = CONTROL_STYLE_TABLE
        .iter()
        .map(|r| (r.name, r.flag, r.class_pos))
        .collect();
    assert_eq!(got, pinned, "名表 11 行（表序＝F1 字节钉序）");
    for (name, flag, class_pos) in pinned {
        let row: &ControlStyleRow = control_style_row(name).expect("名表查行命中");
        assert_eq!((row.name, row.flag, row.class_pos), (name, flag, class_pos));
    }
    // 锚常量（F2–F10）＋跨证据同锚。
    assert_eq!(CONTROL_STYLE_TABLE_VA, 0x6f95_9b28);
    assert_eq!(
        CONTROL_STYLE_TABLE_VA,
        war3::game_hud::backdrop::ATTR_STYLE_NAME_TABLE_VA,
        "E-0255 增补E 名表 VA 同锚"
    );
    assert_eq!(PARSE_HANDLER_VA, 0x6f08_04b0);
    assert_eq!(PARSE_CLONES, [0x6f08_0400, 0x6f08_0550]);
    assert_eq!(ATTR_DISPATCH_HOST_VA, 0x6f08_0c30);
    assert_eq!((PARSE_DELIMITERS, PARSE_DELIMITERS_VA), (" |", 0x6f95_6d8c));
    assert_eq!(
        PARSE_DELIMITERS_VA,
        war3::font::FONTFLAGS_DELIM_VA,
        "E-0111 事实③ FontFlags 读名器共用分隔串"
    );
    assert_eq!(PARSE_TOKEN_CAP, 0x80);
    assert_eq!(
        (SERIALIZER_VA, SERIALIZE_JOINER, SERIALIZE_JOINER_VA),
        (0x6f08_0600, "|", 0x6f95_6d90)
    );
    assert_eq!(TRANSFER_HANDLER_VA, 0x6f09_3e40);
    assert_eq!(
        (TRANSFER_DISPATCH_TABLE_VA, TRANSFER_DISPATCH_SLOT),
        (0x6f95_a4a0, 14)
    );
    assert_eq!(BIT10_WRAPPER_VA, 0x6f09_5170);
    assert_eq!((OFF_STYLE_NAME_ARRAY, OFF_STYLE_COUNT), (0x194, 0x19c));
    assert_eq!(
        ctrlrt_targets::OFF_FDF_FLAG_WORD,
        0x18c,
        "def 旗标字偏移（E-0169 ④ 既档）"
    );

    // 活档直读（Game.dll 身份钉＝摘要 G1）。
    let Some(bin) = game_dll() else {
        skip_env("Game.dll 缺席");
        return;
    };
    let pe = PeImage::parse(&bin).expect("PE 解析");
    for (i, (name, flag, class_pos)) in pinned.iter().enumerate() {
        let va = CONTROL_STYLE_TABLE_VA + i as u32 * 0xc;
        let name_va = va_u32(&pe, va);
        assert_eq!(va_u32(&pe, va + 4), *flag, "表项 {i} 旗标位");
        assert_eq!(
            va_u32(&pe, va + 8),
            *class_pos,
            "表项 {i} 类位号（字节真值）"
        );
        let nrva = pe.va_to_rva(name_va).expect("名串 VA 在映射内");
        assert_eq!(pe.cstr(nrva, 32), Some(*name), "表项 {i} 名串");
        let noff = pe.rva_to_offset(nrva).expect("名串 offset") as usize;
        assert_eq!(bin[noff + name.len()], 0, "表项 {i} 名串 NUL 终止");
    }
    // F2：分隔集 " |"@0x6f956d8c／连接符 "|"@0x6f956d90（" | "@0x6f956d94 邻位）。
    let cstr_at = |va: u32, max: usize| pe.cstr(pe.va_to_rva(va).expect("串 VA"), max);
    assert_eq!(cstr_at(PARSE_DELIMITERS_VA, 8), Some(" |"));
    assert_eq!(cstr_at(SERIALIZE_JOINER_VA, 8), Some("|"));
    assert_eq!(cstr_at(0x6f95_6d94, 8), Some(" | "));
}

// ─────────────────────────
// T2：⑥ 解析向纯核向量（FUN_6f0804b0）
// ─────────────────────────

#[test]
fn t2_parse_control_style_vectors() {
    assert_eq!(parse_control_style(""), 0, "空声明＝零旗标");
    assert_eq!(parse_control_style("   "), 0, "全分隔＝空 token 忽略");
    assert_eq!(parse_control_style("AUTOTRACK"), 0x1);
    assert_eq!(parse_control_style("AUTODOWN"), 0x200);
    // 语料三种子（名表位 OR 手算）。
    for (text, flags) in CORPUS_SEED_FLAGS {
        assert_eq!(parse_control_style(text), flags, "语料种子 {text:?}");
    }
    // 分隔集「空格＋竖线」＋首尾分隔。
    assert_eq!(parse_control_style(" | AUTODOWN | HIGHLIGHT | "), 0x300);
    assert_eq!(parse_control_style("AUTODOWN HIGHLIGHT"), 0x300);
    // 同位异名 OR 合一（SHIFTDESELECT/EXCLUSIVE 与 AUTODOWN 同为 0x200）。
    assert_eq!(
        parse_control_style("AUTODOWN|SHIFTDESELECT|EXCLUSIVE"),
        0x200
    );
    // 未知名贡献 0；OR 幂等。
    assert_eq!(parse_control_style("AUTOTRACK|BOGUS|DRAG"), 0x9);
    assert_eq!(parse_control_style("BOGUS|AUTODOW"), 0);
    assert_eq!(parse_control_style("DRAG|DRAG|DRAG"), 0x8);
    // 十一名全连写＝0x75f（手算 OR）。
    let all = CONTROL_STYLE_TABLE
        .iter()
        .map(|r| r.name)
        .collect::<Vec<_>>()
        .join("|");
    assert_eq!(parse_control_style(&all), 0x75f, "十一名 OR");
    // 查行未知名＝None（Storm!#508 逐名比对无命中）。
    assert_eq!(control_style_row("HILITE"), None);
}

// ─────────────────────────
// T3：⑥ 序列化向纯核向量（FUN_6f080600 双门/表序/连接符）
// ─────────────────────────

#[test]
fn t3_serialize_control_style_vectors() {
    // 语料三种子在类位 2 域原样回写（表序＝声明序）。
    for (text, flags) in CORPUS_SEED_FLAGS {
        assert_eq!(
            serialize_control_style(flags, 1 << 2),
            text,
            "种子 {text:?}"
        );
    }
    assert_eq!(serialize_control_style(0, 0xffff_ffff), "", "零旗标＝空串");
    // 类位号＝移位量（非位掩码）：同位异名按 kind 分流。
    assert_eq!(serialize_control_style(0x200, 1 << 3), "AUTODOWN");
    assert_eq!(serialize_control_style(0x200, 1 << 15), "SHIFTDESELECT");
    assert_eq!(serialize_control_style(0x200, 1 << 14), "EXCLUSIVE");
    assert_eq!(serialize_control_style(0x200, 0), "", "kind 零门");
    assert_eq!(serialize_control_style(0x200, 1), "", "kind 掩码位≠类位号");
    assert_eq!(serialize_control_style(0x100, 1 << 15), "HIGHLIGHT");
    assert_eq!(
        serialize_control_style(0x100, 0x7fff),
        "",
        "类位 15 须 kind bit15"
    );
    assert_eq!(serialize_control_style(0x400, 1 << 14), "ATLEASTONE");
    assert_eq!(
        serialize_control_style(0x400, 1 << 2),
        "",
        "旗标置而 kind 门不开"
    );
    assert_eq!(
        serialize_control_style(0x600, 1 << 14),
        "EXCLUSIVE|ATLEASTONE"
    );
    assert_eq!(
        serialize_control_style(0x600, (1 << 3) | (1 << 14)),
        "AUTODOWN|EXCLUSIVE|ATLEASTONE"
    );
    // 表序：AUTODOWN（行 0）→AUTOTRACK（行 1）→EXCLUSIVE（行 9）→ATLEASTONE
    // （行 10）；0x601＝0x200|0x400|0x1，kind 带类位 3/2/14 ⇒ 四名命中。
    assert_eq!(
        serialize_control_style(0x601, (1 << 3) | (1 << 2) | (1 << 14)),
        "AUTODOWN|AUTOTRACK|EXCLUSIVE|ATLEASTONE"
    );
    assert_eq!(
        serialize_control_style(0x75f, (1 << 2) | (1 << 3) | (1 << 14) | (1 << 15)),
        "AUTODOWN|AUTOTRACK|CLICKONMOUSEDOWN|RELEASENOTIFY|DRAG|HIGHLIGHTONFOCUS|HIGHLIGHTONMOUSEOVER|HIGHLIGHT|SHIFTDESELECT|EXCLUSIVE|ATLEASTONE"
    );
    // 往返：解析(序列化(flags, kind)) ⊆ flags（双门只删不增）。
    for flags in [0x75fu32, 0x641, 0x200, 0x400, 0x51, 0x1] {
        for kind in [1u32 << 2, 1 << 3, 1 << 14, 1 << 15, 0, 0xffff] {
            let back = parse_control_style(&serialize_control_style(flags, kind));
            assert_eq!(
                back & !flags,
                0,
                "flags={flags:#x} kind={kind:#x} 往返不增位"
            );
        }
    }
}

// ─────────────────────────
// T4：⑥ 装配步纯核向量（FUN_6f093e40 置/清＋派发表槽）
// ─────────────────────────

#[test]
fn t4_transfer_style_bits_vectors() {
    let mut st = DomainState::default();
    assert_eq!(transfer_style_bits(0x200, &mut st), (true, false));
    assert_eq!(st.b_cur, 0x200);
    assert_eq!(
        transfer_style_bits(0, &mut st),
        (true, false),
        "无 AUTODOWN 声明＝清位（权威写，非只置）"
    );
    assert_eq!(st.b_cur, 0);
    assert_eq!(
        transfer_style_bits(0, &mut st),
        (false, false),
        "已清＝零变化"
    );
    assert_eq!(transfer_style_bits(0x400, &mut st), (false, true));
    assert_eq!(st.b_cur, 0x400);
    // bit10 已置 ⇒ 第二步零变化（`new == cur`）。
    assert_eq!(transfer_style_bits(0x600, &mut st), (true, false));
    assert_eq!(st.b_cur, 0x600);
    // 其余域B 位原样保留。
    let mut st2 = DomainState {
        b_cur: 0x111,
        ..DomainState::default()
    };
    assert_eq!(transfer_style_bits(0x200, &mut st2), (true, false));
    assert_eq!(st2.b_cur, 0x311);
    // 语料三种子不动 bit9/bit10（零变化）。
    for (_, flags) in CORPUS_SEED_FLAGS {
        let mut s = DomainState::default();
        assert_eq!(transfer_style_bits(flags, &mut s), (false, false));
        assert_eq!(s.b_cur, 0);
    }
    // 清位并入粘滞域：粘滞位不可被本步摘除。
    let mut sticky = DomainState {
        b_cur: 0x200,
        b_sticky: 0x200,
        ..DomainState::default()
    };
    assert_eq!(transfer_style_bits(0, &mut sticky), (false, false));
    assert_eq!(sticky.b_cur, 0x200, "粘滞域并入式");
    // 位常量单源：名表 0x200/0x400＝域B 装配链位。
    assert_eq!(domain_b::ASSEMBLY_BIT9, 0x200);
    assert_eq!(domain_b::ASSEMBLY_BIT10, 0x400);
    assert_eq!(
        control_style_row("AUTODOWN").unwrap().flag,
        domain_b::ASSEMBLY_BIT9
    );
    assert_eq!(
        control_style_row("ATLEASTONE").unwrap().flag,
        domain_b::ASSEMBLY_BIT10
    );

    // 活档：派发表槽 14＝装配步（F9）；bit10 包装体入口字节（F10）。
    let Some(bin) = game_dll() else {
        skip_env("Game.dll 缺席");
        return;
    };
    let pe = PeImage::parse(&bin).expect("PE 解析");
    assert_eq!(
        va_u32(
            &pe,
            TRANSFER_DISPATCH_TABLE_VA + TRANSFER_DISPATCH_SLOT as u32 * 4
        ),
        TRANSFER_HANDLER_VA,
        "PTR_LAB 0x6f95a4a0 槽14＝FUN_6f093e40（唯一引用）"
    );
    assert_eq!(
        TRANSFER_DISPATCH_TABLE_VA,
        ftg::ASSEMBLY_DISPATCH_TABLE,
        "E-0225 装配分发表同锚"
    );
    assert_eq!(
        va_bytes(&pe, TRANSFER_HANDLER_VA, 6),
        &[0x55, 0x8B, 0xEC, 0x53, 0x56, 0x57][..],
        "装配步序言 push ebp; mov ebp,esp; push ebx/esi/edi"
    );
    assert_eq!(
        va_bytes(&pe, BIT10_WRAPPER_VA, 12),
        &[0x55, 0x8B, 0xEC, 0x83, 0x7D, 0x08, 0x00, 0x74, 0x0D, 0xC7, 0x45, 0x08][..],
        "bit10 包装序言＋cmp [ebp+8],0＋jz＋mov [ebp+8],0x400（F10 钉）"
    );
}

// ─────────────────────────
// T5：⑥ 全链闭环（声明串→域B→槽66 索引）
// ─────────────────────────

#[test]
fn t5_closure_from_style_to_button_state() {
    // 中段：声明串→域B（装配步置或清；其余位保留）。
    assert_eq!(assemble_domain_b_from_style("AUTODOWN|AUTOTRACK", 0), 0x200);
    assert_eq!(
        assemble_domain_b_from_style("AUTOTRACK", 0x200),
        0,
        "无 AUTODOWN 即清 bit9"
    );
    assert_eq!(assemble_domain_b_from_style("", 0x600), 0);
    assert_eq!(assemble_domain_b_from_style("ATLEASTONE", 0x1), 0x401);
    // 全链：语料三种子 ⇒ 域B bit9 恒清 ⇒ 与无装配位输入等价；按下外态恒 Down。
    for (text, _) in CORPUS_SEED_FLAGS {
        for a in [
            0u32,
            DOMAIN_A_PRESSED_BIT,
            DOMAIN_A_HILIGHT_BIT,
            DOMAIN_A_PRESSED_BIT | DOMAIN_A_HILIGHT_BIT,
        ] {
            assert_eq!(
                button_state_from_style(a, 0, text),
                button_state_index(a, 0),
                "域A={a:#x} 种子 {text:?}"
            );
        }
        assert_eq!(
            button_state_from_style(DOMAIN_A_PRESSED_BIT, 0, text).0,
            0x67
        );
        assert_eq!(button_state_from_style(0, 0, text).0, 0x66);
    }
    // 声明含 AUTODOWN ⇒ 按下回落 Up（0x66）。
    assert_eq!(
        button_state_from_style(DOMAIN_A_PRESSED_BIT, 0, "AUTODOWN|AUTOTRACK").0,
        0x66
    );
    assert_eq!(
        button_state_from_style(DOMAIN_A_PRESSED_BIT, 0, "AUTODOWN").0,
        0x66
    );
    // 内态不受装配步位段影响（域B 位0 不在装配步位段）。
    let hi = DOMAIN_A_FOCUS_ELIGIBLE_BIT | DOMAIN_A_ACTIVE_FOCUS_BIT | DOMAIN_A_HILIGHT_BIT;
    assert_eq!(
        button_state_from_style(hi, DOMAIN_B_LOW_BIT, "AUTODOWN"),
        (0x66, Some(0x64))
    );
    assert_eq!(
        button_state_from_style(0, 0, ""),
        (0x66, Some(0x65)),
        "域A bit0 清＝Disabled 内态"
    );
    // 位常量单源：tabnav 域B bit9＝ctrlrt 装配链位＝AUTODOWN 旗标位。
    assert_eq!(DOMAIN_B_ASSEMBLY_BIT, 0x200);
    assert_eq!(DOMAIN_B_ASSEMBLY_BIT, domain_b::ASSEMBLY_BIT9);
    assert_eq!(DOMAIN_A_PRESSED_BIT, 1 << 2);
}

// ─────────────────────────
// T6：⑥ 语料普查（生效链 ControlStyle 声明全表＋值域＋屏生效源）
// ─────────────────────────

#[test]
fn t6_corpus_control_style_census() {
    let Some(mut corpus) = Corpus::open() else {
        skip_env("语料 MPQ 缺席");
        return;
    };
    let paths = corpus.fdf_paths();
    assert_eq!(
        paths.len(),
        EFFECTIVE_FDF_COUNT,
        "生效 FDF 件数（四档 listfile .fdf 并集）"
    );
    type Decl = (String, String, String, String, String);
    let mut got: BTreeMap<Decl, usize> = BTreeMap::new();
    for path in &paths {
        let Some((ai, text)) = corpus.effective(path) else {
            panic!("listfile 件不可读：{path}");
        };
        let doc: Document =
            war3::fdf::parse(&text).unwrap_or_else(|e| panic!("parse {path}: {e:?}"));
        for f in document_frames(&doc) {
            if let Some(v) = &f.control_style {
                *got.entry((
                    MPQ_CHAIN[ai].to_string(),
                    path.clone(),
                    f.kind.clone(),
                    f.name.clone(),
                    v.clone(),
                ))
                .or_default() += 1;
            }
        }
    }
    let mut want: BTreeMap<Decl, usize> = BTreeMap::new();
    for (a, p, k, n, v) in CONTROL_STYLE_DECLARATIONS {
        *want
            .entry((
                a.to_string(),
                p.to_ascii_lowercase(),
                k.to_string(),
                n.to_string(),
                v.to_string(),
            ))
            .or_default() += 1;
    }
    assert_eq!(got.len(), 24, "生效 ControlStyle 声明条数");
    assert_eq!(got, want, "生效 ControlStyle 声明 24 条逐条对合");
    // 值域恰三种子；零 AUTODOWN/ATLEASTONE（装配步对语料恒清位）。
    let mut hist: BTreeMap<String, usize> = BTreeMap::new();
    for (k, c) in &got {
        *hist.entry(k.4.clone()).or_default() += c;
    }
    let expect_hist: BTreeMap<String, usize> = [
        ("AUTOTRACK", 2usize),
        ("AUTOTRACK|HIGHLIGHTONFOCUS|HIGHLIGHTONMOUSEOVER", 7),
        ("AUTOTRACK|HIGHLIGHTONMOUSEOVER", 15),
    ]
    .into_iter()
    .map(|(k, c)| (k.to_string(), c))
    .collect();
    assert_eq!(hist, expect_hist, "生效值直方图");
    for (v, _) in &hist {
        let flags = parse_control_style(v);
        assert!(
            CORPUS_SEED_FLAGS.contains(&(v.as_str(), flags)),
            "语料值 {v:?} ∈ 三种子"
        );
        assert_eq!(flags & 0x600, 0, "语料值 {v:?} 不含 AUTODOWN/ATLEASTONE 位");
    }
    // 12 屏生效源（与 `menu_tabring_e0325` 屏文件表同值）。
    for (sid, file, arch) in EFFECTIVE_SCREENS {
        let path = format!("{GLUE_DIR}{file}");
        let (ai, _) = corpus
            .effective(&path)
            .unwrap_or_else(|| panic!("屏 {sid} {file} 生效源缺席"));
        assert_eq!(MPQ_CHAIN[ai], arch, "屏 {sid} {file} 生效档");
    }
}

// ─────────────────────────
// T7：⑥ Tab 环成员帧 ControlStyle 闭包（语料机械解析）
// ─────────────────────────

#[test]
fn t7_ring_member_control_style_closure() {
    let Some(mut corpus) = Corpus::open() else {
        skip_env("语料 MPQ 缺席");
        return;
    };
    let idx = effective_frame_index(&mut corpus);
    // 模板→声明：非空模板在生效语料有直含声明；空串模板沿链无声明。
    for (tpl, value) in RING_TEMPLATE_STYLE {
        assert!(idx.contains_key(tpl), "模板帧 {tpl} 在生效语料有声明");
        let resolved = resolve_style(&idx, tpl);
        assert_eq!(
            resolved.as_deref(),
            if value.is_empty() { None } else { Some(value) },
            "模板 {tpl} 的 ControlStyle"
        );
    }
    // 屏文档缓存（定义序帧表）。
    let mut docs: BTreeMap<u8, Vec<FrameInfo>> = BTreeMap::new();
    for (sid, file, _) in EFFECTIVE_SCREENS {
        let path = format!("{GLUE_DIR}{file}");
        let (_, text) = corpus.effective(&path).expect("屏文件生效源");
        let doc: Document =
            war3::fdf::parse(&text).unwrap_or_else(|e| panic!("parse {path}: {e:?}"));
        docs.insert(sid, document_frames(&doc));
    }
    let mut members: BTreeSet<(u8, String)> = BTreeSet::new();
    for (s, h, t) in TAB_RING_EDGES {
        members.insert((*s, h.to_string()));
        members.insert((*s, t.to_string()));
    }
    assert_eq!(members.len(), 57, "环成员帧（宿主∪目标）");
    let mut declared = 0usize;
    let mut undeclared: BTreeSet<(u8, String)> = BTreeSet::new();
    for (sid, name) in &members {
        let frames = &docs[sid];
        let Some(f) = frames.iter().rev().find(|f| f.name == *name) else {
            undeclared.insert((*sid, name.clone()));
            continue;
        };
        declared += 1;
        let pin = RING_FRAME_DECLS
            .iter()
            .find(|(s, n, _, _)| *s == *sid && *n == name.as_str())
            .unwrap_or_else(|| panic!("环帧 {sid}/{name} 未入钉表"));
        assert_eq!(
            (f.kind.as_str(), f.inherits.as_deref()),
            (pin.2, Some(pin.3)),
            "环帧 {sid}/{name} 帧型/INHERITS 模板"
        );
        assert!(
            f.control_style.is_none(),
            "环帧 {sid}/{name} 无直含声明（值经模板链）"
        );
        let tpl = RING_TEMPLATE_STYLE
            .iter()
            .find(|(t, _)| Some(*t) == f.inherits.as_deref())
            .unwrap_or_else(|| panic!("环帧 {sid}/{name} 模板未入钉表"));
        assert_eq!(
            resolve_style(&idx, f.inherits.as_deref().unwrap()).as_deref(),
            if tpl.1.is_empty() { None } else { Some(tpl.1) },
            "环帧 {sid}/{name} 继承链 ControlStyle"
        );
        // 闭包：模板声明→旗标→域B bit9/bit10 清→按下 Down。
        let flags = parse_control_style(tpl.1);
        assert_eq!(
            flags & 0x600,
            0,
            "环帧 {sid}/{name} 不含 AUTODOWN/ATLEASTONE"
        );
        assert_eq!(assemble_domain_b_from_style(tpl.1, 0), 0);
        assert_eq!(
            button_state_from_style(DOMAIN_A_PRESSED_BIT, 0, tpl.1).0,
            0x67,
            "环帧 {sid}/{name} 按下外态"
        );
    }
    assert_eq!(declared, 54, "环成员帧在生效语料有声明者");
    assert_eq!(RING_FRAME_DECLS.len(), 54);
    let want_undeclared: BTreeSet<(u8, String)> = RING_UNDECLARED
        .iter()
        .map(|(s, n)| (*s, n.to_string()))
        .collect();
    assert_eq!(
        undeclared, want_undeclared,
        "环成员名无 Frame 声明者（登记移交面）"
    );
}

// ─────────────────────────
// T8：① slot52/53 消费谱（产品锚对合＋极性正名＋活档站址）
// ─────────────────────────

#[test]
fn t8_slot52_53_consumer_spectrum() {
    // tooltip 创建体＝契约行 ctor_va（E-0108 事实①）；其唯一 caller＝TOOLTIP_START
    // （A14）；TOOLTIP_START 站 0x6f29f4cc＝契约 creation 调用点（E-0108 事实⑤）。
    let tt = CONTROL_FAMILY
        .iter()
        .find(|c| c.class == "CGlueToolTipWar3")
        .expect("CGlueToolTipWar3 契约行");
    assert_eq!(tt.ctor_va, TOOLTIP_CREATE_FN);
    assert_eq!(
        tt.creation,
        Creation::Callers(&[controls::behavior::TOOLTIP_START])
    );
    assert_eq!(controls::behavior::TOOLTIP_START, 0x6f29_f460);
    assert_eq!(
        ctrlrt_targets::TOOLTIP_START,
        controls::behavior::TOOLTIP_START
    );
    assert_eq!(
        war3::font::face_load::GLUETOOLTIP_WAR3_CTOR_FN,
        TOOLTIP_CREATE_FN,
        "E-0275②／e0294 勘正锚同址"
    );
    // 极性正名：槽52（vt+0xD0）＝隐藏／槽53（vt+0xD4）＝显示；值不变仅名。
    assert_eq!(evt_targets::SLOT52_HIDE_VT, 0xd0);
    assert_eq!(evt_targets::SLOT53_SHOW_VT, 0xd4);
    assert_eq!(
        hostface::targets::SLOT52_HIDE_VT,
        evt_targets::SLOT52_HIDE_VT
    );
    assert_eq!(
        hostface::targets::SLOT53_SHOW_VT,
        evt_targets::SLOT53_SHOW_VT
    );
    assert_eq!(
        hostface::BubbleRoute::Slot34.target_vt(),
        evt_targets::SLOT53_SHOW_VT,
        "槽34 上冒→父槽53（显示）"
    );
    assert_eq!(
        hostface::BubbleRoute::Slot35.target_vt(),
        evt_targets::SLOT52_HIDE_VT,
        "槽35 上冒→父槽52（隐藏）"
    );
    // 位级模型极性（R189 visgate 纯核）：slot52 `or 1`／slot53 `and ~1`；
    // FUN_6f09d3a0（零消费站死体）＝纯核登记不接线。
    assert_eq!(hide_self(0), Some(1));
    assert_eq!(show_self(1), Some(0));
    assert_eq!(set_bit1_explicit(1), 2);
    // A12：两枚文本族覆写体界（E9 尾跳站落于体内）。
    assert!((SLOT52_OVERRIDE_BODY..0x6f0a_3464).contains(&SLOT52_TAIL_JUMP_SITE));
    assert!((SLOT53_OVERRIDE_BODY..0x6f0a_3bd7).contains(&SLOT53_TAIL_JUMP_SITE));

    let Some(bin) = game_dll() else {
        skip_env("Game.dll 缺席");
        return;
    };
    let pe = PeImage::parse(&bin).expect("PE 解析");
    // A1/A14：两枚 E8 直调站。
    assert_eq!(va_bytes(&pe, SLOT52_DIRECT_CALL_SITE, 1), &[0xE8][..]);
    assert_eq!(call_target(&pe, SLOT52_DIRECT_CALL_SITE), SLOT52_HIDE_BODY);
    assert_eq!(va_bytes(&pe, TOOLTIP_START_CALL_SITE, 1), &[0xE8][..]);
    assert_eq!(call_target(&pe, TOOLTIP_START_CALL_SITE), TOOLTIP_CREATE_FN);
    // A2/A5：两枚 E9 尾跳站（文本族覆写体尾跳基类）。
    assert_eq!(va_bytes(&pe, SLOT52_TAIL_JUMP_SITE, 1), &[0xE9][..]);
    assert_eq!(call_target(&pe, SLOT52_TAIL_JUMP_SITE), SLOT52_HIDE_BODY);
    assert_eq!(va_bytes(&pe, SLOT53_TAIL_JUMP_SITE, 1), &[0xE9][..]);
    assert_eq!(call_target(&pe, SLOT53_TAIL_JUMP_SITE), SLOT53_SHOW_BODY);
    // A8：子链重写器三站（自递归＋slot52/53 体内各一）。
    for site in REWRITER_SITES {
        assert_eq!(va_bytes(&pe, site, 1), &[0xE8][..]);
        assert_eq!(call_target(&pe, site), 0x6f09_9610);
    }
    // 极性字节锚：slot52 `test al,1; jne; or eax,1`／slot53 `test al,1; je;
    // and eax,~1`（已到位即短路）。
    assert_eq!(
        va_bytes(&pe, SLOT52_HIDE_BODY + 9, 7),
        &[0xA8, 0x01, 0x75, 0x3A, 0x83, 0xC8, 0x01][..]
    );
    assert_eq!(
        va_bytes(&pe, SLOT53_SHOW_BODY + 9, 7),
        &[0xA8, 0x01, 0x74, 0x37, 0x83, 0xE0, 0xFE][..]
    );
}

// ─────────────────────────
// T9：② Storm!#401 alloc=(size, tag, line, flags) 产品读法对合
// ─────────────────────────

#[test]
fn t9_alloc_signature_const_joins() {
    assert_eq!(frame_chain::STORM_ALLOC_401_VA, 0x6f12_0628);
    assert_eq!(
        gc_container::STORM_401_ALLOC_VA,
        frame_chain::STORM_ALLOC_401_VA
    );
    assert_eq!(frame_chain::RESOURCE_BAR_ALLOC_SIZE, 0x164, "首参＝尺寸");
    assert_eq!(
        frame_chain::RESOURCE_BAR_FILE,
        "ui/CResourceBar.h",
        "第二参＝身份 tag"
    );
    assert_eq!(frame_chain::RESOURCE_BAR_ALLOC_LINE, 0x53, "第三参＝源行号");
    assert_eq!(
        gc_container::POOL_RETURN_IDX,
        -2,
        "第三参负哨兵 -2（B10：-2×107）"
    );
    assert_eq!(
        gc_container::NEW_NODE_ALLOC_ZERO_FLAG,
        8,
        "第四参旗标域 {{0, 8}}（B9）"
    );
    let p = gc_container::campaign_new_node_alloc_params(0x10, 0);
    assert_eq!((p.line_arg, p.effective_flags), (-2, 8));
    // EV17 事实㊺ 读法作废＝同文件不同行（B11 非负域 9..8692）。
    let lines = [0xaeu32, 0x272, 0x3b3];
    assert_eq!(lines, [174, 626, 947]);
    assert!(lines.iter().all(|l| (9..=8692).contains(l)));
}

// ─────────────────────────
// T10：③ FUN_6f095cb0 四函数连并界勘正
// ─────────────────────────

#[test]
fn t10_95cb0_four_function_split() {
    // 产品标签「同带走查器」＝条件子帧实例化步进体 317B（站集不变归属重划）。
    assert_eq!(ftg::SAME_BAND_WALKER, SPLIT_FNS[0]);
    assert_eq!(ftg::WRAP_READER, 0x6f09_0750);
    assert_eq!(
        ftg::WRAP_READER_CALLERS,
        [0x6f09_09c0, 0x6f09_4510, 0x6f09_57b0, 0x6f09_5cb0]
    );
    // C1–C4 界算术：317＋间隙 3＋877＋间隙 3＋79＋间隙 1＋54＝1334。
    let mut va = SPLIT_FNS[0];
    for (i, size) in SPLIT_SIZES.iter().enumerate() {
        assert_eq!(SPLIT_FNS[i], va, "函数 {i} 起点");
        va += size;
        if i < 3 {
            va += SPLIT_GAPS[i];
        }
    }
    assert_eq!(va, MERGED_EXTENT_END, "连并界排他端");
    let total: u32 = SPLIT_SIZES.iter().sum::<u32>() + SPLIT_GAPS.iter().sum::<u32>();
    assert_eq!(total, 1334, "四函数连并界");
    assert_eq!(MERGED_EXTENT_END - SPLIT_FNS[0], 1334);
    assert_eq!(SPLIT_GAPS.iter().sum::<u32>(), 7, "间隙 7B（三段 int3）");
    assert_eq!(
        6 + 28 + 3 + 1 + 2,
        40,
        "inventory 40 站重切＝6+28+3+1 直调＋2 间接"
    );

    let Some(bin) = game_dll() else {
        skip_env("Game.dll 缺席");
        return;
    };
    let pe = PeImage::parse(&bin).expect("PE 解析");
    // 尾 ret 形：ret 4／ret 8／ret 4／ret。
    assert_eq!(va_bytes(&pe, 0x6f09_5dea, 3), &[0xC2, 0x04, 0x00][..]);
    assert_eq!(va_bytes(&pe, 0x6f09_615a, 3), &[0xC2, 0x08, 0x00][..]);
    assert_eq!(va_bytes(&pe, 0x6f09_61ac, 3), &[0xC2, 0x04, 0x00][..]);
    assert_eq!(va_bytes(&pe, 0x6f09_61e5, 1), &[0xC3][..]);
    // 三段 int3 间隙（＜4-CC 阈＝合并根因）＋下一函数序言。
    assert_eq!(va_bytes(&pe, 0x6f09_5ded, 4), &[0xCC, 0xCC, 0xCC, 0x55][..]);
    assert_eq!(va_bytes(&pe, 0x6f09_615d, 4), &[0xCC, 0xCC, 0xCC, 0x55][..]);
    // 第三函数＝叶子体（无 EBP 帧）：入口 `movss xmm0,[ecx+0x68]`（C7
    // 「+0x60/+0x64/+0x68/+0x6c 四浮点」首读站）。
    assert_eq!(
        va_bytes(&pe, 0x6f09_61af, 6),
        &[0xCC, 0xF3, 0x0F, 0x10, 0x41, 0x68][..]
    );
}

// ─────────────────────────
// T11：④ BN 四类 slot55 边表（登记面；产品类表锚对合＋活档）
// ─────────────────────────

#[test]
fn t11_bn_slot55_edge_tables() {
    let sb = std::fs::read_to_string(Path::new(ROOT).join(SUMMARY_REL)).expect("摘要");
    for (name, vt, body, edges) in BN_EDGE_TABLES {
        let head = format!(
            "{name}（vt {vt:x}／slot55 体 {body:x}）＝{} 边 ",
            edges.len()
        );
        let line = sb
            .lines()
            .find(|l| l.contains(&head))
            .unwrap_or_else(|| panic!("摘要 §D 行缺席：{head}"));
        for (prev, off) in edges {
            assert!(
                line.contains(&format!("+ {off:#x}]")),
                "{name} 后帧域 +{off:#x}"
            );
            assert!(
                line.contains(&format!("ecx={prev:#x}")),
                "{name} 前帧域 {prev:#x}"
            );
        }
    }
    // 产品类表锚：两行 vtable 与槽55 体同值。
    let chat = classes::find_class("CBattleNetChatPanel").expect("类表行");
    assert_eq!(chat.vtable, 0x6f97_e340);
    assert_eq!(chat.slot_count, 61);
    assert_eq!(chat.slots[55], 0x6f2b_7560);
    let clan = classes::find_class("CBattleNetClanInviteDialog").expect("类表行");
    assert_eq!(clan.vtable, 0x6f97_dc60);
    assert_eq!(clan.slots[55], 0x6f2b_8690);
    // 内嵌次表行（主表 0x6f98023c 之前 0xC 字节处的 2 槽成员表）。
    let emb = war3::glue::vtables::EMBEDDED_VTABLES
        .iter()
        .find(|e| e.rtti == Some("CBattleNetCustomJoinPanel"))
        .expect("内嵌表行");
    assert_eq!(emb.vtable_va, 0x6f98_0230);
    assert_eq!(BN_EDGE_TABLES[2].1 - emb.vtable_va, 0xc);

    let Some(bin) = game_dll() else {
        skip_env("Game.dll 缺席");
        return;
    };
    let pe = PeImage::parse(&bin).expect("PE 解析");
    for (name, vt, body, _) in BN_EDGE_TABLES {
        let v = rtti::read_vtable(&pe, vt).expect("vtable");
        assert_eq!(
            v.locator
                .as_ref()
                .and_then(|l| l.type_descriptor.class_name),
            Some(name),
            "主表 {vt:#x} RTTI"
        );
        assert_eq!(v.slot(55), Some(body), "{name} 槽55 体");
    }
}

// ─────────────────────────
// T12：⑤ 按钮族派生类 vtable（E 节复现＋表长内真差分裁决）
// ─────────────────────────

#[test]
fn t12_button_family_vtables() {
    let btn = CONTROL_FAMILY
        .iter()
        .find(|c| c.class == "CGlueButtonWar3")
        .expect("CGlueButtonWar3 契约行");
    assert_eq!(btn.main_vt, VT_CGLUEBUTTONWAR3);
    assert_eq!(btn.main_slots, 68);
    assert_eq!(btn.sub_vt, Some(0x6f97_5e54));
    assert_eq!(controls::BASE_CLASSES[0].vtable_va, VT_CBUTTONFRAME);
    assert_eq!(controls::baseline::CCONTROL_VT, VT_CCONTROL);
    assert_eq!(controls::baseline::CCONTROL_SLOTS, 68);

    let Some(bin) = game_dll() else {
        skip_env("Game.dll 缺席");
        return;
    };
    let pe = PeImage::parse(&bin).expect("PE 解析");
    let cc = rtti::read_vtable(&pe, VT_CCONTROL).expect("CControl 主表");
    let cbf = rtti::read_vtable(&pe, VT_CBUTTONFRAME).expect("CButtonFrame 主表");
    let gbw = rtti::read_vtable(&pe, VT_CGLUEBUTTONWAR3).expect("CGlueButtonWar3 主表");
    let pb = rtti::read_vtable(&pe, VT_CPORTRAITBUTTON).expect("CPortraitButton 主表");
    assert_eq!(vt_class(&cc), Some("CControl"));
    assert_eq!(vt_class(&cbf), Some("CButtonFrame"));
    assert_eq!(vt_class(&gbw), Some("CGlueButtonWar3"));
    assert_eq!(vt_class(&pb), Some("CPortraitButton"));
    assert_eq!((cc.len(), cbf.len(), gbw.len(), pb.len()), (68, 68, 68, 73));
    // 摘要 §E 两行原样复现（探针扫描域 0..72）。
    assert_eq!(
        vt_diff(&pe, VT_CGLUEBUTTONWAR3, VT_CBUTTONFRAME, 72),
        [1, 10, 34, 35, 59, 68, 71]
    );
    assert_eq!(
        vt_diff(&pe, VT_CPORTRAITBUTTON, VT_CBUTTONFRAME, 72),
        [1, 3, 11, 12, 27, 46, 68, 69, 70, 71]
    );
    // 表长内真差分：CGlueButtonWar3 对父类主表恰 5 槽；对 CControl 基表＝
    // E-0108 事实③ Button 覆写集（含基类级槽 3/62/63/66）。
    assert_eq!(
        vt_diff(&pe, VT_CGLUEBUTTONWAR3, VT_CBUTTONFRAME, 68),
        [1, 10, 34, 35, 59]
    );
    assert_eq!(
        vt_diff(&pe, VT_CGLUEBUTTONWAR3, VT_CCONTROL, 68),
        [1, 3, 10, 34, 35, 59, 62, 63, 66]
    );
    assert_eq!(
        btn.overrides,
        &[1, 3, 10, 34, 35, 59, 62, 63, 66][..],
        "契约行覆写集＝对 CControl 基表差分"
    );
    // 扫描域越界的两站：index 68＝次表 COL（偏移 0xb4）／index 71＝次表槽 2。
    let col = va_u32(&pe, VT_CGLUEBUTTONWAR3 + 68 * 4);
    let loc = rtti::read_locator(&pe, col).expect("次表 COL");
    assert_eq!(
        (loc.offset, loc.type_descriptor.class_name),
        (0xb4, Some("CGlueButtonWar3"))
    );
    assert_eq!(gbw.terminator, col);
    assert_eq!(
        va_u32(&pe, VT_CGLUEBUTTONWAR3 + 71 * 4),
        va_u32(&pe, 0x6f97_5e54 + 2 * 4)
    );
    // CPortraitButton：主表 73 槽；父表 68 槽域内覆写 6 槽；68..72＝扩展槽
    // （父表该区＝其次表 COL＋次表槽）。
    assert_eq!(
        vt_diff(&pe, VT_CPORTRAITBUTTON, VT_CBUTTONFRAME, 68),
        [1, 3, 11, 12, 27, 46]
    );
    assert_eq!(pb.locator.as_ref().map(|l| l.offset), Some(0xb4));
    assert_eq!(
        pb.slot(72),
        Some(0x6f3b_e500),
        "扫描域外扩展槽（探针 0..72 未及）"
    );
    // slot66 纹理状态索引选择器三表同值；焦点/通知槽三表与 CButtonFrame 同值。
    for vt in [VT_CBUTTONFRAME, VT_CGLUEBUTTONWAR3, VT_CPORTRAITBUTTON] {
        assert_eq!(va_u32(&pe, vt + 66 * 4), SLOT66_TEXTURE_SELECTOR);
        for s in SHARED_FOCUS_NOTIFY_SLOTS {
            assert_eq!(
                va_u32(&pe, vt + s as u32 * 4),
                va_u32(&pe, VT_CBUTTONFRAME + s as u32 * 4),
                "槽 {s} 同值（vt {vt:#x}）"
            );
        }
    }
    assert_eq!(va_u32(&pe, VT_CCONTROL + 66 * 4), evt_targets::SLOT66_BASE);
}
