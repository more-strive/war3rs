//! 槽55 扩屏八页绑定表（E-0243 消费刀：ev-p0-pagebind 摘要 §②/§③ 原样
//! 转录——5 Skirmish/6 CustomCampaignMenu/7 CampaignMenu/8 LMJoin/
//! 9 LMCreate/11 GameChatroom/13 ViewReplayScreen/14 LoadSavedGameScreen）。
//!
//! 行四形态（E-0243 事实②）：
//! - **helper 行**=屏薄包装（查名→音频挂接 `FUN_6f7c0920(this+音频宿主)`→
//!   注册 `FUN_6f0bf020(id,this,1)`→返帧→调用方写字段）——落
//!   [`BindRow::Fixed`]（event=Some）。
//! - **bare 行-字段**（裸查名→this+off）——落 [`BindRow::Fixed`]
//!   （event=None）。
//! - **bare 行-temp**（锚点装配 `FUN_6f0bd750(帧+0xb4,1)`→宿主字段帧/
//!   寄存器暂存跨调用/音频挂接实参）——**帧不入字段**，落
//!   [`EXT_EXTRAS`] 审计登记（锚点行带宿主字段偏移）。
//! - **子屏工厂行**（`FUN_6f0909c0(0,0,0)`→字段）——非查名绑定，落
//!   [`ExtScreenExtra::subscreen_fields`]。
//!
//! 直接注册对（`FUN_6f29aa70/6f29a980`）/附加注册族（LMJoin/Chatroom
//! `FUN_6f0b05f0/0130/0170`）/音频挂接宿主偏移=extras 字段（E-0243 事实⑤
//! 初始化序+事实③ 注册分域）。

use super::tables::{BindRow, BindTable};

/// 直接注册体 VA（E-0243 事实③：两注册原语——id 域逐屏在表）。
pub const FN_REGISTER_A: u32 = 0x6f29_aa70;
pub const FN_REGISTER_B: u32 = 0x6f29_a980;
/// 附加注册族 VA（LMJoin/Chatroom）。
pub const FN_EXTRA_REG_FE: u32 = 0x6f0b_05f0;
pub const FN_EXTRA_REG_5: u32 = 0x6f0b_0130;
pub const FN_EXTRA_REG_4: u32 = 0x6f0b_0170;
/// 子屏工厂 VA（`FUN_6f0909c0(0,0,0)`）。
pub const FN_SUBSCREEN_FACTORY: u32 = 0x6f09_09c0;
/// 锚点装配 VA（`FUN_6f0bd750(帧+0xb4,1)`）。
pub const FN_ANCHOR_ASSEMBLY: u32 = 0x6f0b_d750;

/// 屏5 Skirmish（CSkirmish；槽55=0x6f2bfcd0；音频宿主 this+0x2d4）。
pub const SKIRMISH_TABLE: BindTable = BindTable {
    index: 5,
    class: "CSkirmish",
    slot55_va: 0x6f2b_fcd0,
    rows: &[
        f("PlayGameButton", Some(0xb), 0x300, "GLUETEXTBUTTON"),
        f("CancelButton", Some(0xc), 0x304, "GLUETEXTBUTTON"),
        f("MapInfoPanel", None, 0x2e8, "FRAME"),
        f("MapInfoButton", Some(0xa), 0x2f0, "GLUETEXTBUTTON"),
        f("AdvancedOptionsPanel", None, 0x2f4, "FRAME"),
        f("AdvancedOptionsButton", Some(0x9), 0x2fc, "GLUETEXTBUTTON"),
    ],
};

/// 屏6 CustomCampaignMenu（CCustomCampaignMenu；槽55=0x6f2bca60；音频宿主
/// this+0x1a8；游戏信息面板族 12 帧）。
pub const CUSTOM_CAMPAIGN_TABLE: BindTable = BindTable {
    index: 6,
    class: "CCustomCampaignMenu",
    slot55_va: 0x6f2b_ca60,
    rows: &[
        f("GameSettingsPanel", None, 0x330, "FRAME"),
        f("DifficultyPanel", None, 0x334, "FRAME"),
        f("DifficultySelect", None, 0x338, "POPUPMENU"),
        f("CampaignInfoPane", None, 0x33c, "FRAME"),
        f("AuthIcon", None, 0x340, "BACKDROP"),
        f("CampaignNameValue", None, 0x344, "TEXT"),
        f("MinimapImage", None, 0x348, "SPRITE"),
        f("AuthorLabel", None, 0x34c, "TEXT"),
        f("AuthorValue", None, 0x350, "TEXT"),
        f("DifficultyLabel", None, 0x354, "TEXT"),
        f("DifficultyValue", None, 0x358, "TEXT"),
        f("NumMissionsLabel", None, 0x35c, "TEXT"),
        f("NumMissionsValue", None, 0x360, "TEXT"),
        f("MapDescLabel", None, 0x364, "TEXT"),
        f("MapDescValue", None, 0x368, "TEXT"),
        f("OKButton", Some(0), 0x36c, "GLUETEXTBUTTON"),
        f("CancelButton", Some(1), 0x370, "GLUETEXTBUTTON"),
    ],
};

/// 屏7 CampaignMenu（CCampaignMenu；槽55=0x6f2bc760；音频宿主 this+0x168）。
pub const CAMPAIGN_TABLE: BindTable = BindTable {
    index: 7,
    class: "CCampaignMenu",
    slot55_va: 0x6f2b_c760,
    rows: &[
        f("BackButton", Some(0), 0x3f8, "GLUETEXTBUTTON"),
        f("CampaignSelectFrame", None, 0x3e0, "FRAME"),
        f("DifficultySelect", None, 0x3f0, "POPUPMENU"),
        f("MissionSelectFrame", None, 0x3e4, "FRAME"),
        f("MissionName", None, 0x3e8, "TEXT"),
        f("MissionNameHeader", None, 0x3ec, "TEXT"),
        f("WarCraftIIILogo", None, 0x3fc, "SPRITE"),
    ],
};

/// 屏8 LocalMultiplayerJoin（CLocalMultiplayerJoin；槽55=0x6f2bdd90；音频
/// 宿主 this+0x170）。
pub const LM_JOIN_TABLE: BindTable = BindTable {
    index: 8,
    class: "CLocalMultiplayerJoin",
    slot55_va: 0x6f2b_dd90,
    rows: &[
        f("PlayerNameEditBox", None, 0x1c4, "EDITBOX"),
        f("GameListPanel", None, 0x1cc, "FRAME"),
        f("GameCreatorLabel", None, 0x1d4, "TEXT"),
        f("GameCreatorValue", None, 0x1d8, "TEXT"),
        f("GameSpeedValue", None, 0x1dc, "TEXT"),
        f("GameSummaryPanel", None, 0x1e4, "FRAME"),
        f("JoinButton", Some(2), 0x1e8, "GLUETEXTBUTTON"),
        f("CancelButton", Some(3), 0x1ec, "GLUETEXTBUTTON"),
        f("CreateButton", Some(0), 0x1f0, "GLUETEXTBUTTON"),
        f("LoadButton", Some(1), 0x1f4, "GLUETEXTBUTTON"),
    ],
};

/// 屏9 LocalMultiplayerCreate（CLocalMultiplayerCreate；槽55=0x6f2bda90；
/// 音频宿主 this+0x168）。**LMCreate「Play(推定)」勘正=实名 PlayButton**
/// （0x6f984fb0 汇编直证——E-0243 待编排回填）。
pub const LM_CREATE_TABLE: BindTable = BindTable {
    index: 9,
    class: "CLocalMultiplayerCreate",
    slot55_va: 0x6f2b_da90,
    rows: &[
        f("GameSpeedValue", None, 0x1d8, "TEXT"),
        f("GameSpeedSlider", None, 0x1dc, "SLIDER"),
        f("GameSettingsPanel", None, 0x1e4, "FRAME"),
        f("MapInfoPanel", None, 0x1e8, "FRAME"),
        f("MapInfoButton", Some(3), 0x1f0, "GLUETEXTBUTTON"),
        f("AdvancedOptionsPanel", None, 0x1f4, "FRAME"),
        f("AdvancedOptionsButton", Some(2), 0x1fc, "GLUETEXTBUTTON"),
        f("PlayButton", Some(0), 0x200, "GLUETEXTBUTTON"),
        f("CancelButton", Some(1), 0x204, "GLUETEXTBUTTON"),
    ],
};

/// 屏11 GameChatroom（CGameChatroom；槽55=0x6f2bcd60；音频宿主 this+0x16c）。
pub const CHATROOM_TABLE: BindTable = BindTable {
    index: 11,
    class: "CGameChatroom",
    slot55_va: 0x6f2b_cd60,
    rows: &[
        f("ChatTextArea", None, 0x1fc, "TEXTAREA"),
        f("ChatEditBox", None, 0x200, "SLASHCHATBOX"),
        f("GameNameLabel", None, 0x204, "TEXT"),
        f("GameNameValue", None, 0x208, "TEXT"),
        f("StartGameBackdrop", None, 0x210, "BACKDROP"),
        f("StartGameButton", Some(0), 0x214, "GLUETEXTBUTTON"),
        f("CancelButton", Some(1), 0x218, "GLUETEXTBUTTON"),
    ],
};

/// 屏13 ViewReplayScreen（CViewReplayScreen；槽55=0x6f2bffd0；音频宿主
/// this+0x168）。
pub const VIEW_REPLAY_TABLE: BindTable = BindTable {
    index: 13,
    class: "CViewReplayScreen",
    slot55_va: 0x6f2b_ffd0,
    rows: &[
        f("GameSettingsPanel", None, 0x2f0, "FRAME"),
        f("NumPlayersValue", None, 0x2f8, "TEXT"),
        f("OKButton", Some(0), 0x2fc, "GLUETEXTBUTTON"),
        f("CancelButton", Some(1), 0x300, "GLUETEXTBUTTON"),
    ],
};

/// 屏14 LoadSavedGameScreen（CLoadSavedGameScreen；槽55=0x6f2bd290；音频
/// 宿主 this+0x168；内嵌 CLoading 尾步 FUN_6f2e6fd0(1)）。
pub const LOAD_SAVED_TABLE: BindTable = BindTable {
    index: 14,
    class: "CLoadSavedGameScreen",
    slot55_va: 0x6f2b_d290,
    rows: &[
        f("GameSettingsPanel", None, 0x2f0, "FRAME"),
        f("OKButton", Some(0), 0x310, "GLUETEXTBUTTON"),
        f("CancelButton", Some(1), 0x314, "GLUETEXTBUTTON"),
    ],
};

/// Fixed 行构造内联助手（本模块行全部 enable_gate=false/column_channel=false
/// ——E-0243 八屏无三参变体门与列族通道行）。
const fn f(name: &'static str, event: Option<u32>, field: u32, kind: &'static str) -> BindRow {
    BindRow::Fixed {
        name,
        event,
        field: Some(field),
        kind,
        enable_gate: false,
        column_channel: false,
    }
}

// ─────────────────────────
// temp/子屏/注册对/音频宿主（帧不入字段的行——审计登记面）
// ─────────────────────────

/// 一屏的非字段绑定行与装配参数（E-0243 §② 尾注+事实③⑤）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ExtScreenExtra {
    pub index: u8,
    /// temp 锚点装配行（bare 查名→`FUN_6f0bd750(帧+0xb4,1)` 锚装到宿主
    /// 字段帧；`(帧名, 宿主字段偏移)`）。
    pub anchor_rows: &'static [(&'static str, u32, &'static str)],
    /// 寄存器暂存行（跨调用消费，无字段）。
    pub register_temps: &'static [(&'static str, &'static str)],
    /// 音频挂接实参行（无字段——Campaign DifficultySelectLabel 形）。
    pub audio_arg_rows: &'static [&'static str],
    /// 跨调用引用计数形晚写字段（`(帧名, 字段偏移)`——Campaign
    /// SlidingDoors/CampaignBackdrop；E-0243 事实② 要点）。
    pub late_refcount_fields: &'static [(&'static str, u32)],
    /// 子屏工厂行（`FUN_6f0909c0(0,0,0)`→字段——字段由工厂产品占用，非
    /// 查名绑定）。
    pub subscreen_fields: &'static [u32],
    /// 直接注册对（`(id, 注册体 VA)`）。
    pub direct_registers: &'static [(u32, u32)],
    /// 附加注册族（`(实参, 注册体 VA)`——LMJoin/Chatroom）。
    pub extra_registers: &'static [(u32, u32)],
    /// 音频挂接宿主偏移（helper 族 `FUN_6f7c0920(this+off)`）。
    pub audio_host: u32,
}

/// 八屏 extras 登记表（E-0243 §② 逐屏尾注+事实⑤ 初始化序）。
pub const EXT_EXTRAS: [ExtScreenExtra; 8] = [
    ExtScreenExtra {
        index: 5,
        anchor_rows: &[
            ("TeamSetupContainer", 0x2e4, "FRAME"),
            ("MapListContainer", 0x2e0, "FRAME"),
            ("MapInfoPaneContainer", 0x2ec, "FRAME"),
            ("AdvancedOptionsPaneContainer", 0x2f8, "FRAME"),
        ],
        register_temps: &[],
        audio_arg_rows: &[],
        late_refcount_fields: &[],
        subscreen_fields: &[0x2e0, 0x2e4, 0x2ec, 0x2f8],
        direct_registers: &[(0x8, FN_REGISTER_A), (0xb, FN_REGISTER_B)],
        extra_registers: &[],
        audio_host: 0x2d4,
    },
    ExtScreenExtra {
        index: 6,
        anchor_rows: &[],
        register_temps: &[("FileListFrame", "FRAME")],
        audio_arg_rows: &[],
        late_refcount_fields: &[],
        subscreen_fields: &[0x32c],
        direct_registers: &[(0x2, FN_REGISTER_A), (0x0, FN_REGISTER_B)],
        extra_registers: &[],
        audio_host: 0x1a8,
    },
    ExtScreenExtra {
        index: 7,
        anchor_rows: &[],
        register_temps: &[("SlidingDoors", "SPRITE"), ("CampaignBackdrop", "SPRITE")],
        audio_arg_rows: &["DifficultySelectLabel"],
        late_refcount_fields: &[("SlidingDoors", 0x3d4), ("CampaignBackdrop", 0x400)],
        subscreen_fields: &[0x3dc],
        direct_registers: &[(0x2, FN_REGISTER_A)],
        extra_registers: &[],
        audio_host: 0x168,
    },
    ExtScreenExtra {
        index: 8,
        anchor_rows: &[
            ("GameListContainer", 0x1c8, "FRAME"),
            ("MapInfoPaneContainer", 0x1d0, "FRAME"),
            ("AdvancedOptionsContainer", 0x1e0, "FRAME"),
        ],
        register_temps: &[],
        audio_arg_rows: &[],
        late_refcount_fields: &[],
        subscreen_fields: &[0x1c8, 0x1d0, 0x1e0],
        direct_registers: &[(0x4, FN_REGISTER_A), (0x2, FN_REGISTER_B)],
        extra_registers: &[(0xf, FN_EXTRA_REG_FE)],
        audio_host: 0x170,
    },
    ExtScreenExtra {
        index: 9,
        anchor_rows: &[
            ("MapListContainer", 0x1e0, "FRAME"),
            ("MapInfoPaneContainer", 0x1ec, "FRAME"),
            ("AdvancedOptionsPaneContainer", 0x1f8, "FRAME"),
        ],
        register_temps: &[],
        audio_arg_rows: &[],
        late_refcount_fields: &[],
        subscreen_fields: &[0x1e0, 0x1ec, 0x1f8],
        direct_registers: &[(0x5, FN_REGISTER_A), (0x0, FN_REGISTER_B)],
        extra_registers: &[],
        audio_host: 0x168,
    },
    ExtScreenExtra {
        index: 11,
        anchor_rows: &[
            ("TeamSetupContainer", 0x1f8, "FRAME"),
            ("MapInfoPaneContainer", 0x20c, "FRAME"),
            ("AdvancedOptionsContainer", 0x21c, "FRAME"),
        ],
        register_temps: &[],
        audio_arg_rows: &[],
        late_refcount_fields: &[],
        subscreen_fields: &[0x1f8, 0x20c, 0x21c],
        direct_registers: &[],
        extra_registers: &[
            (0xfe, FN_EXTRA_REG_FE),
            (5, FN_EXTRA_REG_5),
            (4, FN_EXTRA_REG_4),
        ],
        audio_host: 0x16c,
    },
    ExtScreenExtra {
        index: 13,
        anchor_rows: &[("MapInfoPaneContainer", 0x2f4, "FRAME")],
        register_temps: &[("FileListFrame", "FRAME")],
        audio_arg_rows: &[],
        late_refcount_fields: &[],
        subscreen_fields: &[0x2ec, 0x2f4],
        direct_registers: &[(0x2, FN_REGISTER_A), (0x0, FN_REGISTER_B)],
        extra_registers: &[],
        audio_host: 0x168,
    },
    ExtScreenExtra {
        index: 14,
        anchor_rows: &[("MapInfoPaneContainer", 0x2f4, "FRAME")],
        register_temps: &[("FileListFrame", "FRAME")],
        audio_arg_rows: &[],
        late_refcount_fields: &[],
        subscreen_fields: &[0x2ec, 0x2f4],
        direct_registers: &[(0x2, FN_REGISTER_A), (0x0, FN_REGISTER_B)],
        extra_registers: &[],
        audio_host: 0x168,
    },
];

/// 按屏枚举取 extras。
pub fn ext_extra_for(index: u8) -> Option<&'static ExtScreenExtra> {
    EXT_EXTRAS.iter().find(|e| e.index == index)
}
