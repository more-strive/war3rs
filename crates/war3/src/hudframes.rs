//! 对局 HUD 帧族静态契约（E-0209 P2 写码刀5）。
//!
//! 证据锚：docs/evidence/e0209.md 五事实（注册表 39 项复算/RTTI 全链/
//! 槽3 四组共享+12 分发器/slot55 133 锚×FDF 互证/39 名↔FDF 档映射）。
//! slot55 锚名全表与 FrameDef 86 档生效源细节归消费窗（摘要 §逐类/§①）。

/// 名→工厂注册表（E-0165 §⑤；0x6fb69720..0x6fb698f4，stride 0xc {名,工厂,0}）。
pub const REGISTRY_BASE: u32 = 0x6fb6_9720;
pub const REGISTRY_LEN: usize = 39;
pub const REGISTRY_STRIDE: usize = 0xc;

/// 槽3 共享面四组（事实③）。
pub const SLOT3_DIALOG_FAMILY: u32 = 0x6f0a_c020; // CDialog 族共享（事件分发器）
pub const SLOT3_GENERIC: u32 = 0x6f09_b470; // 屏族通用（向 this+0x20 基线转发）
pub const SLOT3_SIMPLE_FAMILY: u32 = 0x6f0b_d920; // simple 族 19 类——非事件分发器：
                                                  // 布局矩形事件施加面（this[0x15]=1; 写 this+0x44..+0x50=E-0140 CLayoutFrame
                                                  // 矩形域; this[0x19] 门→FUN_6f0bc8d0 失效触发邻位）。
pub const SLOT3_ITEM73: u32 = 0x6f29_6600; // Quest 列表项族（可见位谓词∧evt==3→槽19）

/// 39 类总表（事实②；`s55=0` 表示无 slot55——simple 族 19 类）。
/// 字段：名、分配包装、对象大小、ctor、主 vtable、主表槽数、槽3、slot55。
#[derive(Debug, Clone, Copy)]
pub struct HudFrame {
    pub name: &'static str,
    pub wrap: u32,
    pub size: u32,
    pub ctor: u32,
    pub vt: u32,
    pub slots: u32,
    pub slot3: u32,
    pub slot55: u32,
}

/// 槽3 分组判定（四组共享 + 本类分发器=其余）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Slot3Kind {
    DialogFamily,
    Generic,
    SimpleFamily,
    Item73,
    /// 本类分发器（事实③ 8 体 + 引用既有档 4 体）。
    Own,
}

pub fn slot3_kind(f: &HudFrame) -> Slot3Kind {
    match f.slot3 {
        SLOT3_DIALOG_FAMILY => Slot3Kind::DialogFamily,
        SLOT3_GENERIC => Slot3Kind::Generic,
        SLOT3_SIMPLE_FAMILY => Slot3Kind::SimpleFamily,
        SLOT3_ITEM73 => Slot3Kind::Item73,
        _ => Slot3Kind::Own,
    }
}

pub const FRAMES: [HudFrame; 39] = [
    // ---- CFrame 屏/板族（57+9；次表挂点 +0xb4）----
    HudFrame {
        name: "AllianceSlot",
        wrap: 0x6f34_8c20,
        size: 0x1a8,
        ctor: 0x6f37_e7a0,
        vt: 0x6f98_ed3c,
        slots: 57,
        slot3: 0x6f39_f9b0,
        slot55: 0x6f39_3aa0,
    },
    HudFrame {
        name: "ChatDialog",
        wrap: 0x6f34_8720,
        size: 0x1c4,
        ctor: 0x6f37_f280,
        vt: 0x6f98_f864,
        slots: 57,
        slot3: 0x6f39_fba0,
        slot55: 0x6f39_3ce0,
    },
    HudFrame {
        name: "LogDialog",
        wrap: 0x6f34_88a0,
        size: 0x188,
        ctor: 0x6f38_20d0,
        vt: 0x6f98_fa34,
        slots: 59,
        slot3: 0x6f3a_02b0,
        slot55: 0x6f39_6c20,
    }, // CFrame 基构 0x6f0a0b80
    HudFrame {
        name: "EscMenuMainPanel",
        wrap: 0x6f34_7e90,
        size: 0x240,
        ctor: 0x6f38_0310,
        vt: 0x6f99_01c8,
        slots: 57,
        slot3: 0x6f39_fd80,
        slot55: 0x6f39_40e0,
    },
    HudFrame {
        name: "EscMenuOptionsPanel",
        wrap: 0x6f34_8420,
        size: 0x238,
        ctor: 0x6f38_04f0,
        vt: 0x6f99_02d8,
        slots: 57,
        slot3: 0x6f39_feb0,
        slot55: 0x6f39_4700,
    },
    HudFrame {
        name: "EscMenuSaveGamePanel",
        wrap: 0x6f34_89a0,
        size: 0x73c,
        ctor: 0x6f38_0720,
        vt: 0x6f99_0500,
        slots: 57,
        slot3: 0x6f39_ffe0,
        slot55: 0x6f39_5480,
    },
    HudFrame {
        name: "QuestDialog",
        wrap: 0x6f34_8110,
        size: 0x1b0,
        ctor: 0x6f38_38e0,
        vt: 0x6f99_36ac,
        slots: 57,
        slot3: 0x6f3a_05a0,
        slot55: 0x6f39_6c90,
    }, // CFrame 基构
    HudFrame {
        name: "TimerDialog",
        wrap: 0x6f34_8190,
        size: 0x1a0,
        ctor: 0x6f38_46b0,
        vt: 0x6f99_47d4,
        slots: 57,
        slot3: 0x6f3a_0a90,
        slot55: 0x6f39_8230,
    },
    HudFrame {
        name: "CinematicPanel",
        wrap: 0x6f34_8290,
        size: 0x1dc,
        ctor: 0x6f37_fb80,
        vt: 0x6f98_fea0,
        slots: 57,
        slot3: 0x6f39_fca0,
        slot55: 0x6f39_3f70,
    },
    HudFrame {
        name: "ScriptDialog",
        wrap: 0x6f34_8a20,
        size: 0x194,
        ctor: 0x6f38_3db0,
        vt: 0x6f99_4034,
        slots: 59,
        slot3: 0x6f3a_0880,
        slot55: 0x6f39_7fc0,
    },
    HudFrame {
        name: "Multiboard",
        wrap: 0x6f34_8e30,
        size: 0x1bc,
        ctor: 0x6f3b_f210,
        vt: 0x6f99_532c,
        slots: 57,
        slot3: 0x6f3c_1270,
        slot55: 0x6f3c_08a0,
    }, // 6f3b 独立编译单元带
    HudFrame {
        name: "SuspendPlayerSlot",
        wrap: 0x6f34_8f30,
        size: 0x174,
        ctor: 0x6f38_43e0,
        vt: 0x6f99_4204,
        slots: 57,
        slot3: SLOT3_GENERIC,
        slot55: 0x6f39_81d0,
    }, // PDB=CSuspendDialog.h
    HudFrame {
        name: "Leaderboard",
        wrap: 0x6f34_7d90,
        size: 0x198,
        ctor: 0x6f38_1e50,
        vt: 0x6f99_293c,
        slots: 57,
        slot3: SLOT3_GENERIC,
        slot55: 0x6f39_6aa0,
    },
    HudFrame {
        name: "GameResultDialog",
        wrap: 0x6f34_8520,
        size: 0x17c,
        ctor: 0x6f38_0910,
        vt: 0x6f99_0c08,
        slots: 59,
        slot3: 0x6f3a_01b0,
        slot55: 0x6f39_5940,
    }, // case0=restart 自处理=E-0177
    // ---- CDialog 对话框族（59+9；基构 0x6f0abdc0）----
    HudFrame {
        name: "AllianceDialog",
        wrap: 0x6f34_8cb0,
        size: 0x1a8,
        ctor: 0x6f37_e6e0,
        vt: 0x6f98_ee4c,
        slots: 59,
        slot3: SLOT3_DIALOG_FAMILY,
        slot55: 0x6f39_38e0,
    },
    HudFrame {
        name: "GameSaveSplashDialog",
        wrap: 0x6f34_8310,
        size: 0x170,
        ctor: 0x6f38_0940,
        vt: 0x6f99_03e8,
        slots: 59,
        slot3: SLOT3_DIALOG_FAMILY,
        slot55: 0x6f39_5a50,
    },
    HudFrame {
        name: "SuspendDialog",
        wrap: 0x6f34_8fc0,
        size: 0x1a8,
        ctor: 0x6f38_4360,
        vt: 0x6f99_4314,
        slots: 59,
        slot3: SLOT3_DIALOG_FAMILY,
        slot55: 0x6f39_8010,
    },
    HudFrame {
        name: "UnresponsiveDialog",
        wrap: 0x6f34_7f90,
        size: 0x174,
        ctor: 0x6f38_52a0,
        vt: 0x6f99_4a90,
        slots: 59,
        slot3: SLOT3_DIALOG_FAMILY,
        slot55: 0x6f39_82a0,
    },
    // ---- Item73 族（73 槽；Quest 列表项）----
    HudFrame {
        name: "QuestListItem",
        wrap: 0x6f34_8620,
        size: 0x218,
        ctor: 0x6f38_3a80,
        vt: 0x6f99_30ac,
        slots: 73,
        slot3: SLOT3_ITEM73,
        slot55: 0x6f39_7520,
    }, // 基构 6f288a20 TD=CQuestListBoxItem
    HudFrame {
        name: "QuestItemListItem",
        wrap: 0x6f34_8920,
        size: 0x200,
        ctor: 0x6f38_3980,
        vt: 0x6f99_33b0,
        slots: 73,
        slot3: SLOT3_ITEM73,
        slot55: 0x6f39_74f0,
    }, // 单表无次表
    // ---- simple 族（27~32 单表；槽3=0x6f0bd920 共享；无 slot55）----
    HudFrame {
        name: "ConsoleUI",
        wrap: 0x6f34_7d10,
        size: 0x134,
        ctor: 0x6f38_3f10,
        vt: 0x6f99_2d68,
        slots: 27,
        slot3: SLOT3_SIMPLE_FAMILY,
        slot55: 0,
    }, // TD=CSimpleConsole；第二调用方 0x6f34a920∈CGameUI ctor
    HudFrame {
        name: "UpperButtonBarFrame",
        wrap: 0x6f34_8090,
        size: 0x170,
        ctor: 0x6f38_52f0,
        vt: 0x6f98_ef64,
        slots: 27,
        slot3: SLOT3_SIMPLE_FAMILY,
        slot55: 0,
    }, // 次表挂点 +0x124；ctor 内嵌 CEventTimer
    HudFrame {
        name: "ResourceBarFrame",
        wrap: 0x6f34_8db0,
        size: 0x164,
        ctor: 0x6f38_3c30,
        vt: 0x6f99_3e54,
        slots: 28,
        slot3: SLOT3_SIMPLE_FAMILY,
        slot55: 0,
    },
    HudFrame {
        name: "SimpleInfoPanelUnitDetail",
        wrap: 0x6f34_8aa0,
        size: 0x170,
        ctor: 0x6f38_1b70,
        vt: 0x6f99_15f8,
        slots: 31,
        slot3: SLOT3_SIMPLE_FAMILY,
        slot55: 0,
    }, // 基构 6f3813b0
    HudFrame {
        name: "SimpleInfoPanelBuildingDetail",
        wrap: 0x6f34_7e10,
        size: 0x148,
        ctor: 0x6f38_1410,
        vt: 0x6f99_116c,
        slots: 31,
        slot3: SLOT3_SIMPLE_FAMILY,
        slot55: 0,
    },
    HudFrame {
        name: "SimpleInfoPanelCargoDetail",
        wrap: 0x6f34_8b20,
        size: 0x134,
        ctor: 0x6f38_1470,
        vt: 0x6f99_1678,
        slots: 31,
        slot3: SLOT3_SIMPLE_FAMILY,
        slot55: 0,
    },
    HudFrame {
        name: "SimpleInfoPanelIconDamage",
        wrap: 0x6f34_8210,
        size: 0x13c,
        ctor: 0x6f38_1a70,
        vt: 0x6f99_12cc,
        slots: 28,
        slot3: SLOT3_SIMPLE_FAMILY,
        slot55: 0,
    },
    HudFrame {
        name: "SimpleInfoPanelIconArmor",
        wrap: 0x6f34_83a0,
        size: 0x13c,
        ctor: 0x6f38_1a10,
        vt: 0x6f99_1340,
        slots: 28,
        slot3: SLOT3_SIMPLE_FAMILY,
        slot55: 0,
    },
    HudFrame {
        name: "SimpleInfoPanelIconRank",
        wrap: 0x6f34_84a0,
        size: 0x138,
        ctor: 0x6f38_1b30,
        vt: 0x6f99_13b4,
        slots: 28,
        slot3: SLOT3_SIMPLE_FAMILY,
        slot55: 0,
    }, // 基构 6f3819d0
    HudFrame {
        name: "SimpleInfoPanelIconFood",
        wrap: 0x6f34_85a0,
        size: 0x138,
        ctor: 0x6f38_1ad0,
        vt: 0x6f99_1428,
        slots: 28,
        slot3: SLOT3_SIMPLE_FAMILY,
        slot55: 0,
    },
    HudFrame {
        name: "SimpleInfoPanelIconGold",
        wrap: 0x6f34_86a0,
        size: 0x138,
        ctor: 0x6f38_1af0,
        vt: 0x6f99_149c,
        slots: 28,
        slot3: SLOT3_SIMPLE_FAMILY,
        slot55: 0,
    },
    HudFrame {
        name: "SimpleInfoPanelIconHero",
        wrap: 0x6f34_87a0,
        size: 0x138,
        ctor: 0x6f38_1b10,
        vt: 0x6f99_1510,
        slots: 28,
        slot3: SLOT3_SIMPLE_FAMILY,
        slot55: 0,
    }, // 基构 0x6f0b8c00
    HudFrame {
        name: "SimpleInfoPanelIconAlly",
        wrap: 0x6f34_8820,
        size: 0x148,
        ctor: 0x6f38_19f0,
        vt: 0x6f99_1584,
        slots: 28,
        slot3: SLOT3_SIMPLE_FAMILY,
        slot55: 0,
    },
    HudFrame {
        name: "SimpleInfoPanelItemDetail",
        wrap: 0x6f34_8ba0,
        size: 0x130,
        ctor: 0x6f38_1b50,
        vt: 0x6f99_16f8,
        slots: 31,
        slot3: SLOT3_SIMPLE_FAMILY,
        slot55: 0,
    },
    HudFrame {
        name: "SimpleInfoPanelDestructableDetail",
        wrap: 0x6f34_8d30,
        size: 0x12c,
        ctor: 0x6f38_14d0,
        vt: 0x6f99_1778,
        slots: 31,
        slot3: SLOT3_SIMPLE_FAMILY,
        slot55: 0,
    },
    HudFrame {
        name: "SimpleHeroLevelBar",
        wrap: 0x6f34_7c90,
        size: 0x160,
        ctor: 0x6f38_0d60,
        vt: 0x6f99_1010,
        slots: 32,
        slot3: SLOT3_SIMPLE_FAMILY,
        slot55: 0,
    },
    HudFrame {
        name: "SimpleProgressIndicator",
        wrap: 0x6f34_8010,
        size: 0x140,
        ctor: 0x6f31_81c0,
        vt: 0x6f98_b0e4,
        slots: 29,
        slot3: SLOT3_SIMPLE_FAMILY,
        slot55: 0,
    }, // 6f31 独立带
    HudFrame {
        name: "SimpleBuildTimeIndicator",
        wrap: 0x6f34_7f10,
        size: 0x140,
        ctor: 0x6f37_ec70,
        vt: 0x6f98_f438,
        slots: 29,
        slot3: SLOT3_SIMPLE_FAMILY,
        slot55: 0,
    },
    HudFrame {
        name: "SimpleReplayPanel",
        wrap: 0x6f34_8eb0,
        size: 0x1ac,
        ctor: 0x6f38_3b90,
        vt: 0x6f99_3b34,
        slots: 27,
        slot3: SLOT3_SIMPLE_FAMILY,
        slot55: 0,
    }, // 次表挂点 +0x124
];

/// 39 名 ↔ FDF 生效档映射（事实⑤；39/39 全命中）。
/// 返回（档名, 生效源档）。专用同名档 15 + 共档/单档多帧 + SimpleInfoPanel
/// 一名载 15 帧（12 InfoPanel\* + 3 SIMPLESTATUSBAR 嵌套）。
pub fn fdf_archive(name: &str) -> Option<(&'static str, &'static str)> {
    // 生效源=摘要 §① 权威（覆盖序首中）：多数=War3Patch；AllianceDialog/
    // MultiBoard/ReplayPanel/SimpleInfoPanel=War3xLocal。
    Some(match name {
        "AllianceSlot" => ("AllianceSlot.fdf", "War3Patch"),
        "AllianceDialog" => ("AllianceDialog.fdf", "War3xLocal"),
        "ChatDialog" => ("ChatDialog.fdf", "War3Patch"),
        "LogDialog" => ("LogDialog.fdf", "War3Patch"),
        "EscMenuMainPanel" => ("EscMenuMainPanel.fdf", "War3Patch"),
        "EscMenuOptionsPanel" => ("EscMenuOptionsPanel.fdf", "War3Patch"),
        "EscMenuSaveGamePanel" => ("EscMenuSaveGamePanel.fdf", "War3Patch"),
        "GameSaveSplashDialog" => ("GameSaveSplashDialog.fdf", "War3Patch"),
        "GameResultDialog" => ("GameResultDialog.fdf", "War3Patch"),
        "SuspendDialog" | "SuspendPlayerSlot" => ("SuspendDialog.fdf", "War3Patch"),
        "UnresponsiveDialog" => ("UnresponsiveDialog.fdf", "War3Patch"),
        "QuestDialog" | "QuestListItem" | "QuestItemListItem" => ("QuestDialog.fdf", "War3Patch"),
        "Leaderboard" => ("LeaderBoard.fdf", "War3Patch"), // 档名大写 B
        "TimerDialog" => ("TimerDialog.fdf", "War3Patch"),
        "CinematicPanel" => ("CinematicPanel.fdf", "War3Patch"),
        "ScriptDialog" => ("ScriptDialog.fdf", "War3Patch"),
        "ConsoleUI" => ("ConsoleUI.fdf", "War3Patch"), // SIMPLEFRAME
        "UpperButtonBarFrame" => ("UpperButtonBar.fdf", "War3Patch"),
        "ResourceBarFrame" => ("ResourceBar.fdf", "War3Patch"),
        "Multiboard" => ("MultiBoard.fdf", "War3xLocal"), // 大写 B
        "SimpleReplayPanel" => ("ReplayPanel.fdf", "War3xLocal"),
        // SimpleInfoPanel.fdf 一名载 15 帧（12 InfoPanel* 顶层 + HeroLevelBar/
        // ProgressIndicator/BuildTimeIndicator 嵌套 SIMPLESTATUSBAR 深度 1）。
        "SimpleInfoPanelUnitDetail"
        | "SimpleInfoPanelBuildingDetail"
        | "SimpleInfoPanelCargoDetail"
        | "SimpleInfoPanelIconDamage"
        | "SimpleInfoPanelIconArmor"
        | "SimpleInfoPanelIconRank"
        | "SimpleInfoPanelIconFood"
        | "SimpleInfoPanelIconGold"
        | "SimpleInfoPanelIconHero"
        | "SimpleInfoPanelIconAlly"
        | "SimpleInfoPanelItemDetail"
        | "SimpleInfoPanelDestructableDetail"
        | "SimpleHeroLevelBar"
        | "SimpleProgressIndicator"
        | "SimpleBuildTimeIndicator" => ("SimpleInfoPanel.fdf", "War3xLocal"),
        _ => return None,
    })
}

/// 注册表项在文件上的形态（测试锚用）：{名 VA, 工厂 VA, 0}。
pub fn registry_entry_va(i: usize) -> u32 {
    REGISTRY_BASE + (i * REGISTRY_STRIDE) as u32
}

/// slot55 按名绑定锚表（事实④/摘要 §④；20 类 133 枚，序=档序原文——
/// 含 EscMenuOptionsPanel 的 `DifficultyValue` 同名重复〔FDF 两处声明，
/// 装配取舍未证=未决⑥关联，按表原文计〕；simple 族 19 类无 slot55 返空）。
pub fn slot55_anchors(name: &str) -> &'static [&'static str] {
    match name {
        "AllianceSlot" => &[
            "ColorBackdrop",
            "PlayerNameLabel",
            "AllyCheckBox",
            "VisionCheckBox",
            "UnitsCheckBox",
            "GoldBackdrop",
            "LumberBackdrop",
            "GoldText",
            "LumberText",
        ],
        "AllianceDialog" => &[
            "AllianceAcceptButton",
            "AllianceCancelButton",
            "AlliedVictoryCheckBox",
        ],
        "ChatDialog" => &[
            "ChatPlayerRadioButton",
            "ChatAlliesRadioButton",
            "ChatObserversRadioButton",
            "ChatEveryoneRadioButton",
            "ChatPlayerMenu",
            "ChatHistoryDisplay",
            "ChatAcceptButton",
        ],
        "LogDialog" => &["LogArea", "LogOkButton"],
        "EscMenuMainPanel" => &[
            "MainPanel",
            "EndGamePanel",
            "ConfirmQuitPanel",
            "HelpPanel",
            "TipsPanel",
            "EndGameTitleText",
            "TipsTextArea",
            "HelpTextArea",
        ],
        "EscMenuOptionsPanel" => &[
            "OptionsPanel",
            "GameplayPanel",
            "VideoPanel",
            "SoundPanel",
            "NetworkPanel",
            "BottomButtonPanel",
            "GameSpeedSlider",
            "GameSpeedValue",
            "MouseScrollSlider",
            "MouseScrollDisable",
            "KeyScrollSlider",
            "TooltipsCheckBox",
            "HealthBarsCheckBox",
            "SubgroupCheckBox",
            "FormationToggleCheckBox",
            "CustomKeysValue",
            "DifficultyValue",
            "DifficultyLabel",
            "DifficultyValue",
            "GammaSlider",
            "EscOptionsParticlesMenu",
            "EscOptionsLightsMenu",
            "EscOptionsShadowsMenu",
            "EscOptionsOcclusionMenu",
            "ResolutionValue",
            "ModelDetailValue",
            "AnimQualityValue",
            "TextureQualityValue",
            "SpellFilterValue",
            "SoundCheckBox",
            "SoundVolumeSlider",
            "MusicCheckBox",
            "MusicVolumeSlider",
            "AmbientCheckBox",
            "MovementCheckBox",
            "UnitCheckBox",
            "SubtitlesCheckBox",
            "EnviroCheckBox",
            "PositionalCheckBox",
            "ProviderValue",
            "ProviderLabel",
            "LowLatencyRadio",
            "HighLatencyRadio",
            "ExtraHighLatencyRadio",
        ],
        "EscMenuSaveGamePanel" => &[
            "EscMenuSaveLoadContainer",
            "EscMenuOverwriteContainer",
            "EscMenuDeleteContainer",
            "SaveOnly",
            "LoadOnly",
            "SaveAndLoad",
            "OverwriteOnly",
            "DeleteOnly",
            "SaveGameFileEditBox",
            "OverwriteMessageText",
            "DeleteMessageText",
            "FileListFrame",
        ],
        "GameSaveSplashDialog" => &["GameSaveSplashText"],
        "GameResultDialog" => &[
            "GameResultText",
            "GameResultContinueButton",
            "GameResultRestartButton",
            "GameResultQuitButton",
        ],
        "SuspendPlayerSlot" => &[
            "SuspendPlayerSlotColorBackdrop",
            "SuspendPlayerSlotPlayerNameLabel",
        ],
        "SuspendDialog" => &[
            "SuspendTitleText",
            "SuspendTimerText",
            "SuspendDropPlayersButton",
        ],
        "UnresponsiveDialog" => &["UnresponsiveTitleText", "UnresponsiveDisconnectButton"],
        "QuestDialog" => &[
            "QuestTitleValue",
            "QuestSubtitleValue",
            "QuestMainTitle",
            "QuestMainContainer",
            "QuestOptionalTitle",
            "QuestOptionalContainer",
            "QuestDetailsTitle",
            "QuestDisplayBackdrop",
            "QuestItemListContainer",
            "QuestDisplay",
            "QuestAcceptButton",
        ],
        "QuestListItem" => &[
            "QuestListItemBorder",
            "QuestListItemIconContainer",
            "QuestListItemButton",
            "QuestListItemSelectedHighlight",
            "QuestListItemFailedHighlight",
            "QuestListItemCompletedHighlight",
            "QuestListItemTitle",
            "QuestListItemComplete",
        ],
        "QuestItemListItem" => &["QuestItemListItemTitle"],
        "TimerDialog" => &[
            "TimerDialogBackdrop",
            "TimerDialogTitle",
            "TimerDialogValue",
        ],
        "Leaderboard" => &[
            "LeaderboardBackdrop",
            "LeaderboardTitle",
            "LeaderboardListContainer",
        ],
        "Multiboard" => &[
            "MultiboardBackdrop",
            "MultiboardTitleBackdrop",
            "MultiboardTitle",
            "MultiboardListContainer",
            "MultiboardMinimizeButton",
        ],
        "CinematicPanel" => &[
            "CinematicScenePanel",
            "CinematicPortrait",
            "CinematicSpeakerText",
            "CinematicDialogueText",
        ],
        "ScriptDialog" => &["ScriptDialogText"],
        _ => &[],
    }
}

/// 槽3 本类分发器单臂（事实③；evt=事件键 @param+8，handler=被调体）。
#[derive(Debug, Clone, Copy)]
pub struct Slot3Arm {
    pub evt: u32,
    pub handler: u32,
    pub note: &'static str,
}

/// 本类分发器 case 表（8 体；组共享四值见 [`Slot3Kind`]）。
/// 返回 None=该类槽3 为组共享（非本类分发器）。
pub fn slot3_dispatch(name: &str) -> Option<&'static [Slot3Arm]> {
    use Slot3Arm as A;
    Some(match name {
        // case{0,3}→同体；case1/2 门 this+0x174+绑定帧比较（GoldText/LumberText
        // 槽55 帧 +0x1a0/+0x1a4）→FUN_6f3a5820(state,param+0x10==1/param+0x2c>0)。
        "AllianceSlot" => &[
            A {
                evt: 0,
                handler: 0x6f39_ed80,
                note: "case0/3 同体",
            },
            A {
                evt: 3,
                handler: 0x6f39_ed80,
                note: "case0/3 同体",
            },
            A {
                evt: 1,
                handler: 0x6f3a_5820,
                note: "门 this+0x174+帧比较",
            },
            A {
                evt: 2,
                handler: 0x6f3a_5820,
                note: "门 this+0x174+帧比较",
            },
        ],
        "ChatDialog" => &[
            A {
                evt: 0,
                handler: 0x6f39_f3a0,
                note: "",
            },
            A {
                evt: 1,
                handler: 0x6f3a_5780,
                note: "",
            },
            A {
                evt: 2,
                handler: 0x6f3a_5160,
                note: "",
            },
            A {
                evt: 3,
                handler: 0x6f3a_54d0,
                note: "default 返 1",
            },
        ],
        "CinematicPanel" => &[
            A {
                evt: 0,
                handler: 0x6f3a_5b10,
                note: "",
            },
            A {
                evt: 1,
                handler: 0x6f39_f8b0,
                note: "else 返 1",
            },
        ],
        "LogDialog" => &[A {
            evt: 0,
            handler: 0x6f3a_5190,
            note: "单门",
        }],
        // 键类别键 0x40060064（E-0167/E-0102 同键——HUD 对话框亦接键通道）。
        "QuestDialog" => &[
            A {
                evt: 0x1a00_ca,
                handler: 0x6f3a_4a40,
                note: "",
            },
            A {
                evt: 8,
                handler: 0x6f3a_51c0,
                note: "",
            },
            A {
                evt: 0x1a00_c9,
                handler: 0x6f3a_5230,
                note: "",
            },
            A {
                evt: 0x4006_0064,
                handler: 0x6f3a_1e50,
                note: "帧族键类别键",
            },
        ],
        // 区间 evt−0xf0103<0xc（0xf0102..0xf010f）→idx 派发+vt+0xd0 隐藏
        // （E-0177 极性）；else 尾调族共享 0x6f0ac020。
        "ScriptDialog" => &[A {
            // 区间下界=cmp imm（`3d 03 01 0f 00`+add −0xf0103+cmp 0xc）：
            // evt∈[0xf0103,0xf010e]（档文开区间 (0xf0102,0xf010f) 的闭包）。
            evt: 0xf0103,
            handler: 0x6f39_efe0,
            note: "区间 [0xf0103,0xf010e]→FUN_6f39efe0(idx)+隐藏；else→族共享",
        }],
        // this+0x198 门→this+0x19c(float)-=param+0x10(float)→FUN_6f3ac090。
        "TimerDialog" => &[A {
            evt: 0x1a01_2d,
            handler: 0x6f3a_c090,
            note: "倒计时 tick：+0x19c-=param+0x10",
        }],
        "Multiboard" => &[
            A {
                evt: 0x1a03_87,
                handler: 0x6f3c_10b0,
                note: "sub eax,imm 基值",
            },
            A {
                evt: 0x1a03_88,
                handler: 0x6f3c_0fb0,
                note: "dec 派生",
            },
            A {
                evt: 0x1a03_89,
                handler: 0x6f3c_1420,
                note: "dec 派生",
            },
        ],
        _ => return None,
    })
}

// ============================================================================
// 刀17 增补段：槽3 本类分发器被调内层体语义表（未决② 补录循环收口）。
//
// 数据源=evidence/summaries/e0209d17-arm-bodies.txt（raw
// out-20261113021707-e0209d17-a-armbodies-rwkd.json：batch_decompile 19/19 +
// procedure_info 19/19，subject.digest=e04d1716…）。逐体纯静态形状级定性：
// 只录 读域/写域/事件结构读域/绑定帧虚调(槽位,vt位移)/直调集/特征常量/体长/E8 首调，
// 不可定位的业务名一律记形状不记名（事件码业务名仍沿留=未决③）。
// 行序=摘要逐体序 [0]..[18]。
// ============================================================================

/// 被调体主形状。每档定性绑同行的机械字段（reads/writes/vt/consts/len），
/// 变体名只描述形状、不含业务语义。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ArmShape {
    /// 绑定帧显隐链：slot55 绑定帧 vt+0x10c 布尔槽 / vt+0xd0(隐)/+0xd4(显)（E-0177 极性）
    /// 虚调 ±门标/索引写。
    FrameVisibilityChain,
    /// 数值增量钳制：现值±增量、上界钳制（cap/10）、setter 直调。
    DeltaClampSetters,
    /// 事件载荷转发：evt 结构域拆参（byte/ptr/dword）→直调，无 this 访问。
    EventPayloadForward,
    /// 全局单槽写+vt+0xc 虚调（&vftable 静态实参），前置帧非空门。
    GlobalSlotVtCall,
    /// 绑定帧数组线性比对→索引写+谓词显隐链。
    FrameArrayScanIndex,
    /// 表驱动索引拷贝：远端索引域取模定址→本域单槽写。
    IndexedCopy,
    /// 纯蹦床：无条件尾调单直调。
    Trampoline,
    /// 绑定帧三参直调（帧指针+双零参）。
    BoundFrameCall,
    /// 全局查询→外对象域写+双绑定帧同位移虚调（镜像对成员，差异=单实参 0/1）。
    QuerySideEffectVtPair,
    /// 栈上 CEvent 构造（特征事件码常量入栈）→this vt 直虚调（SEH 帧）。
    StackCEventVtCall,
    /// 键值二分：evt+0x10 键码==常量比对→各自尾调链；其余返 0。
    KeyCodeBranch,
    /// fourcc 指纹门（+0xc==0x2b61676c ∧ +0x20==0）→单参直调。
    FourccGateCall,
    /// 三路门→同一尾调（值源三分：本域 float/远端求值/零）。
    GatedTailShared,
    /// 全局态重建：全局门→位掩码迭代计数→float 列宽重建→行×列刷新+格式化+计数着色。
    GlobalStateRebuild,
}

/// 槽3 分发器被调内层体逐体语义（19 体全表）。
/// 字段全部为机械转录：`len`=REA procedure_info body.total_bytes；
/// `first_call_off/first_call`=体域内首条目标∈伪码 FUN 被调集 的 E8（0=体无直调）；
/// `reads/writes`=this(in_ECX) 域偏移；`ev_reads`=事件结构(param_1)域偏移；
/// `vt_pairs`=(绑定帧槽位 this+off, vt 位移)；`vt_self`=this 主表直虚调位移（0=无）；
/// `calls`=伪码 FUN 被调集；`consts`=体字节内 4 字节 LE 可验证的特征 imm32
/// （ imm8 编码常量不入此列，如谓词位 0x20/第二键码 0x201——见 note）；
/// `ext_this`=读/写域超出属主对象大小 ⇒ this 非属主对象（本表唯一=true 见行 [18] 序）。
#[derive(Debug, Clone, Copy)]
pub struct ArmHandler {
    pub handler: u32,
    pub owner: &'static str,
    pub evts: &'static [u32],
    pub len: u32,
    pub first_call_off: u32,
    pub first_call: u32,
    pub reads: &'static [u32],
    pub writes: &'static [u32],
    pub ev_reads: &'static [u32],
    pub vt_pairs: &'static [(u32, u32)],
    pub vt_self: u32,
    pub calls: &'static [u32],
    pub consts: &'static [u32],
    pub ext_this: bool,
    pub shape: ArmShape,
    pub note: &'static str,
}

/// 19 体语义表（序=摘要 e0209d17-arm-bodies.txt 逐体序 [0]..[18]）。
pub const ARM_HANDLERS: [ArmHandler; 19] = [
    // [0] AllianceSlot case{0,3} 体：谓词位门→UnitsCheckBox/GoldText/LumberText
    // vt+0x10c 布尔链+门标 +0x174 置位/清零，双分支镜像；全局 +0x28 短域→FUN_6f1c3330。
    ArmHandler {
        handler: 0x6f39_ed80,
        owner: "AllianceSlot",
        evts: &[0, 3],
        len: 432,
        first_call_off: 0x19,
        first_call: 0x6f1c_3330,
        reads: &[0x174],
        writes: &[0x174],
        ev_reads: &[],
        vt_pairs: &[(0x194, 0x10c), (0x1a0, 0x10c), (0x1a4, 0x10c)],
        vt_self: 0,
        calls: &[
            0x6f0a_62a0,
            0x6f0a_c320,
            0x6f0b_e360,
            0x6f0b_f2f0,
            0x6f1c_3330,
            0x6f32_4ad0,
            0x6f38_f820,
        ],
        consts: &[0x100, 0x200],
        ext_this: false,
        shape: ArmShape::FrameVisibilityChain,
        note: "谓词位 0x20(imm8) 门→三绑定帧 vt+0x10c 布尔链+门标+0x174 写 1/0 双分支镜像；位测 0x100/0x200",
    },
    // [1] AllianceSlot case{1,2} 体：Gold/Lumber 现值(+0x17c/+0x180)±增量（门 FUN_6f0576f0
    // 选 +0x168/+0x16c 源）→上界 cap/10 钳制→FUN_6f38d250/d400 setter；全局累加
    // DAT_6fbe6574/6578。
    ArmHandler {
        handler: 0x6f3a_5820,
        owner: "AllianceSlot",
        evts: &[1, 2],
        len: 284,
        first_call_off: 0xc,
        first_call: 0x6f05_76f0,
        reads: &[0x168, 0x16c, 0x17c, 0x180],
        writes: &[],
        ev_reads: &[],
        vt_pairs: &[],
        vt_self: 0,
        calls: &[0x6f03_9860, 0x6f05_76f0, 0x6f1c_3330, 0x6f38_d250, 0x6f38_d400],
        consts: &[],
        ext_this: false,
        shape: ArmShape::DeltaClampSetters,
        note: "增量±源(+0x168/+0x16c)→现值(+0x17c/+0x180)钳制上界 cap/10→setter(6f38d250/d400)；全局累加器 DAT_6fbe6574/6578",
    },
    // [2] ChatDialog case0 体（35B）：evt+0x15 byte/+0x18 缓冲指针/+0x98 dword→FUN_6f38d030。
    ArmHandler {
        handler: 0x6f39_f3a0,
        owner: "ChatDialog",
        evts: &[0],
        len: 35,
        first_call_off: 0x15,
        first_call: 0x6f38_d030,
        reads: &[],
        writes: &[],
        ev_reads: &[0x15, 0x18, 0x98],
        vt_pairs: &[],
        vt_self: 0,
        calls: &[0x6f38_d030],
        consts: &[],
        ext_this: false,
        shape: ArmShape::EventPayloadForward,
        note: "evt 结构三域拆参转调；evt 结构 ≥0x9c",
    },
    // [3] ChatDialog case1 体：4 个单选帧数组 +0x1a8..+0x1b4 线性比对 evt+0xc→命中写索引
    // +0x1a0+谓词显隐；尾 ChatPlayerMenu(+0x1b8) vt+0x10c(谓词)。
    ArmHandler {
        handler: 0x6f3a_5780,
        owner: "ChatDialog",
        evts: &[1],
        len: 150,
        first_call_off: 0x31,
        first_call: 0x6f0b_e360,
        reads: &[0x1a0],
        writes: &[0x1a0],
        ev_reads: &[0xc],
        vt_pairs: &[(0x1b8, 0x10c)],
        vt_self: 0,
        calls: &[0x6f0b_e2d0, 0x6f0b_e360, 0x6f0b_f2f0],
        consts: &[],
        ext_this: false,
        shape: ArmShape::FrameArrayScanIndex,
        note: "4 单选帧(+0x1a8..+0x1b4=slot55 ChatPlayer/Allies/Observers/Everyone)↔evt+0xc 线性比对→索引写+0x1a0；谓词位 0x20(imm8)",
    },
    // [4] ChatDialog case2 体（42B）：+0x198 帧非空门→全局 DAT_6fb69b4c←+0x19c；帧 vt+0xc(&vftable_6fb69b44)。
    ArmHandler {
        handler: 0x6f3a_5160,
        owner: "ChatDialog",
        evts: &[2],
        len: 42,
        first_call_off: 0,
        first_call: 0,
        reads: &[0x198, 0x19c],
        writes: &[],
        ev_reads: &[],
        vt_pairs: &[(0x198, 0xc)],
        vt_self: 0,
        calls: &[],
        consts: &[0x6fb6_9b44],
        ext_this: false,
        shape: ArmShape::GlobalSlotVtCall,
        note: "全局单槽 DAT_6fb69b4c←this+0x19c+帧 vt+0xc(&vftable_6fb69b44 静态实参)；与 LogDialog 体 [8] 同构",
    },
    // [5] ChatDialog case3 体（31B）：菜单对象 +0x1f0 索引域→本域 +0x168 基址 ×4 定址读→写 +0x1a4。
    ArmHandler {
        handler: 0x6f3a_54d0,
        owner: "ChatDialog",
        evts: &[3],
        len: 31,
        first_call_off: 0,
        first_call: 0,
        reads: &[0x1a4, 0x1b8],
        writes: &[0x1a4],
        ev_reads: &[],
        vt_pairs: &[],
        vt_self: 0,
        calls: &[],
        consts: &[0x1f0, 0x168],
        ext_this: false,
        shape: ArmShape::IndexedCopy,
        note: "*(+0x1b8 菜单)+0x1f0 取索引→this+0x168 基址 stride4 定址→写 +0x1a4",
    },
    // [6] CinematicPanel evt0 体（11B）：纯蹦床→FUN_6f392740。
    ArmHandler {
        handler: 0x6f3a_5b10,
        owner: "CinematicPanel",
        evts: &[0],
        len: 11,
        first_call_off: 0,
        first_call: 0x6f39_2740,
        reads: &[],
        writes: &[],
        ev_reads: &[],
        vt_pairs: &[],
        vt_self: 0,
        calls: &[0x6f39_2740],
        consts: &[],
        ext_this: false,
        shape: ArmShape::Trampoline,
        note: "无条件尾调（首指令即 E8）",
    },
    // [7] CinematicPanel evt1 体（27B）：+0x1b4 帧+双零参→FUN_6f3afbb0。
    ArmHandler {
        handler: 0x6f39_f8b0,
        owner: "CinematicPanel",
        evts: &[1],
        len: 27,
        first_call_off: 0x10,
        first_call: 0x6f3a_fbb0,
        reads: &[0x1b4],
        writes: &[],
        ev_reads: &[],
        vt_pairs: &[],
        vt_self: 0,
        calls: &[0x6f3a_fbb0],
        consts: &[],
        ext_this: false,
        shape: ArmShape::BoundFrameCall,
        note: "FUN_6f3afbb0(this+0x1b4, 0, 0)",
    },
    // [8] LogDialog evt0 体（42B）：+0x168(LogArea slot55) 非空门→全局 DAT_6fb69ba4←+0x16c；
    // 帧 vt+0xc(&vftable_6fb69b9c)。与体 [4] 同构。
    ArmHandler {
        handler: 0x6f3a_5190,
        owner: "LogDialog",
        evts: &[0],
        len: 42,
        first_call_off: 0,
        first_call: 0,
        reads: &[0x168, 0x16c],
        writes: &[],
        ev_reads: &[],
        vt_pairs: &[(0x168, 0xc)],
        vt_self: 0,
        calls: &[],
        consts: &[0x6fb6_9b9c],
        ext_this: false,
        shape: ArmShape::GlobalSlotVtCall,
        note: "全局单槽 DAT_6fb69ba4←this+0x16c+LogArea(+0x168) vt+0xc(&vftable_6fb69b9c)",
    },
    // [9] QuestDialog evt 0x1a00ca 体：全局查 FUN_6f399450→非零写返对象+0x4c=1；
    // FUN_6f3a8050(0)；+0x17c/+0x18c 双帧 vt+0x12c。镜像对成员（差异=实参 0）。
    ArmHandler {
        handler: 0x6f3a_4a40,
        owner: "QuestDialog",
        evts: &[0x1a00_ca],
        len: 91,
        first_call_off: 0x9,
        first_call: 0x6f3b_ef50,
        reads: &[],
        writes: &[],
        ev_reads: &[],
        vt_pairs: &[(0x17c, 0x12c), (0x18c, 0x12c)],
        vt_self: 0,
        calls: &[0x6f39_9450, 0x6f3a_8050, 0x6f3b_ef50],
        consts: &[0x12c],
        ext_this: false,
        shape: ArmShape::QuerySideEffectVtPair,
        note: "FUN_6f3bef50×2+FUN_6f399450→外对象+0x4c=1；FUN_6f3a8050(0)；双帧 vt+0x12c；偏移 +0x17c/+0x18c 不在 slot55 命名集",
    },
    // [10] QuestDialog evt8 体（101B）：栈上构造 CEvent{vftable, 0x1a00cb,0,0}（SEH 帧）→
    // this 主表 vt+0x10 虚调（&栈上事件）。0x1a00cb=新录 CEvent 构造常量（业务名未证）。
    ArmHandler {
        handler: 0x6f3a_51c0,
        owner: "QuestDialog",
        evts: &[8],
        len: 101,
        first_call_off: 0,
        first_call: 0,
        reads: &[],
        writes: &[],
        ev_reads: &[],
        vt_pairs: &[],
        vt_self: 0x10,
        calls: &[],
        consts: &[0x1a00_cb],
        ext_this: false,
        shape: ArmShape::StackCEventVtCall,
        note: "栈上 CEvent（CEvent::vftable+事件码 0x1a00cb）→vt+0x10 虚调；SEH 帧（LAB_6f8e0888）",
    },
    // [11] QuestDialog evt 0x1a00c9 体：体 [9] 镜像（唯一差异 FUN_6f3a8050(1)）。
    ArmHandler {
        handler: 0x6f3a_5230,
        owner: "QuestDialog",
        evts: &[0x1a00_c9],
        len: 91,
        first_call_off: 0x9,
        first_call: 0x6f3b_ef50,
        reads: &[],
        writes: &[],
        ev_reads: &[],
        vt_pairs: &[(0x17c, 0x12c), (0x18c, 0x12c)],
        vt_self: 0,
        calls: &[0x6f39_9450, 0x6f3a_8050, 0x6f3b_ef50],
        consts: &[0x12c],
        ext_this: false,
        shape: ArmShape::QuerySideEffectVtPair,
        note: "[9] 镜像：唯一差异=FUN_6f3a8050(1)",
    },
    // [12] QuestDialog evt 0x40060064 键通道体（83B）：evt+0x10 键码==0x200→
    // 6f33b500+6f34f3a0+6f356e50；==0x201→6f33b500+6f3a51c0（体 [10]）；否则返 0。
    ArmHandler {
        handler: 0x6f3a_1e50,
        owner: "QuestDialog",
        evts: &[0x4006_0064],
        len: 83,
        first_call_off: 0x1d,
        first_call: 0x6f33_b500,
        reads: &[],
        writes: &[],
        ev_reads: &[0x10],
        vt_pairs: &[],
        vt_self: 0,
        calls: &[0x6f33_b500, 0x6f34_f3a0, 0x6f35_6e50, 0x6f3a_51c0],
        consts: &[0x200],
        ext_this: false,
        shape: ArmShape::KeyCodeBranch,
        note: "键码 0x200/0x201 二分（0x201 为 imm8 编码不入 consts）；0x201 路复用 evt8 体 FUN_6f3a51c0",
    },
    // [13] ScriptDialog 区间臂 idx 体（66B）：+0x16c 非空门→FUN_6f037350→fourcc
    // 0x2b61676c(+0xc) ∧ +0x20==0 门→FUN_6f222600(idx)。
    ArmHandler {
        handler: 0x6f39_efe0,
        owner: "ScriptDialog",
        evts: &[0xf0103],
        len: 66,
        first_call_off: 0x14,
        first_call: 0x6f03_7350,
        reads: &[0x16c],
        writes: &[],
        ev_reads: &[],
        vt_pairs: &[],
        vt_self: 0,
        calls: &[0x6f03_7350, 0x6f22_2600],
        consts: &[0x2b61_676c],
        ext_this: false,
        shape: ArmShape::FourccGateCall,
        note: "fourcc 0x2b61676c@+0xc ∧ +0x20==0 指纹门→FUN_6f222600(idx)",
    },
    // [14] ScriptDialog 区间臂尾段体（98B，ext_this）：光标 +0x1bc −1 钳制/上界双检
    // (+0x1b8/+0x1bc)/stride(+0x1c4) 对齐取整→FUN_6f354b10+回写 +0x1bc。读/写域超
    // ScriptDialog 对象大小 0x194 ⇒ this 非属主对象（ScriptDialog 分发器与 QuestDialog
    // 键体 [12] 共用的链尾 FUN_6f34f3a0→FUN_6f356e50，实 ECX 属主未证=未决项沿留）。
    ArmHandler {
        handler: 0x6f35_6e50,
        owner: "ScriptDialog",
        evts: &[0xf0103],
        len: 98,
        first_call_off: 0x6,
        first_call: 0x6f34_f760,
        reads: &[0x1b8, 0x1bc, 0x1c4],
        writes: &[0x1bc],
        ev_reads: &[],
        vt_pairs: &[],
        vt_self: 0,
        calls: &[0x6f34_d960, 0x6f34_f760, 0x6f35_4b10, 0x6f35_6ac0],
        consts: &[],
        ext_this: true,
        shape: ArmShape::DeltaClampSetters,
        note: "光标 −1 钳制+上界(+0x1b8/+0x1bc)双检+stride(+0x1c4) 向上取整→FUN_6f354b10+回写；ext_this（域超 0x194）",
    },
    // [15] TimerDialog evt 0x1a012d tick 体（147B）：三分值源（+0x198 帧→+0x19c float；
    // +0x194 门→fourcc 门→FUN_6f215560 求值；零）→同尾调 FUN_6f3b2ef0(值)。
    ArmHandler {
        handler: 0x6f3a_c090,
        owner: "TimerDialog",
        evts: &[0x1a01_2d],
        len: 147,
        first_call_off: 0x21,
        first_call: 0x6f3b_2ef0,
        reads: &[0x194, 0x198, 0x19c],
        writes: &[],
        ev_reads: &[],
        vt_pairs: &[],
        vt_self: 0,
        calls: &[0x6f03_7350, 0x6f21_5560, 0x6f3b_2ef0],
        consts: &[0x2b61_676c],
        ext_this: false,
        shape: ArmShape::GatedTailShared,
        note: "三分值源→同尾调 FUN_6f3b2ef0(值)；+0x19c 由分发器先写（float −=）",
    },
    // [16] Multiboard evt 0x1a0387 体：重发 0x1a0388(FUN_6f0bf020(this,1))；Backdrop(+0x198)/
    // ListContainer(+0x1a8) vt+0xd0(隐, E-0177 极性)；态标 +0x1b8=1；fourcc 门→宿主(+0x168 对象)+0x2c=1；
    // 尾 FUN_6f025a70(0x3c, +0x1b8==0)。
    ArmHandler {
        handler: 0x6f3c_10b0,
        owner: "Multiboard",
        evts: &[0x1a03_87],
        len: 209,
        first_call_off: 0x12,
        first_call: 0x6f0b_f020,
        reads: &[0x168, 0x1b8],
        writes: &[0x1b8],
        ev_reads: &[],
        vt_pairs: &[(0x198, 0xd0), (0x1a8, 0xd0)],
        vt_self: 0,
        calls: &[
            0x6f02_3e00,
            0x6f02_5a70,
            0x6f03_7350,
            0x6f0a_62a0,
            0x6f0b_e5a0,
            0x6f0b_f020,
            0x6f32_4ad0,
            0x6f3c_0140,
        ],
        consts: &[0x1a03_88, 0xd0, 0x2b61_676c],
        ext_this: false,
        shape: ArmShape::FrameVisibilityChain,
        note: "vt+0xd0 隐链(+0x198/+0x1a8)+态标+0x1b8=1+同侧事件重发 0x1a0388+宿主+0x2c=1(fourcc 门)",
    },
    // [17] Multiboard evt 0x1a0388 体：体 [16] 镜像（vt+0xd4 显极性/+0x1b8=0/宿主+0x2c=0/重发 0x1a0387）。
    ArmHandler {
        handler: 0x6f3c_0fb0,
        owner: "Multiboard",
        evts: &[0x1a03_88],
        len: 209,
        first_call_off: 0x12,
        first_call: 0x6f0b_f020,
        reads: &[0x168, 0x1b8],
        writes: &[0x1b8],
        ev_reads: &[],
        vt_pairs: &[(0x198, 0xd4), (0x1a8, 0xd4)],
        vt_self: 0,
        calls: &[
            0x6f02_3e00,
            0x6f02_5a70,
            0x6f03_7350,
            0x6f0a_62a0,
            0x6f0b_e5a0,
            0x6f0b_f020,
            0x6f32_4ad0,
            0x6f3c_0140,
        ],
        consts: &[0x1a03_87, 0xd4, 0x2b61_676c],
        ext_this: false,
        shape: ArmShape::FrameVisibilityChain,
        note: "[16] 镜像：vt+0xd4 显链+态标+0x1b8=0+重发 0x1a0387+宿主+0x2c=0",
    },
    // [18] Multiboard evt 0x1a0389 体（829B/31 块）：全局门(DAT_6fbe4238+0x3e0)→12 槽位
    // 位掩码迭代计数→列宽 float 重建(0x3dcccccd=0.1/0x3d54fdf4/0x3d4ccccd=0.05)→行×4 列
    // 刷新（"%u/%u" 格式化+计数 1/2/他→着色 0xffffff00/0xffff0000/0xff00ff00 写列+0x14）；
    // 尾 FUN_6f3c0140 与 [16]/[17] 同。
    ArmHandler {
        handler: 0x6f3c_1420,
        owner: "Multiboard",
        evts: &[0x1a03_89],
        len: 829,
        first_call_off: 0x3b,
        first_call: 0x6f1c_3330,
        reads: &[],
        writes: &[],
        ev_reads: &[],
        vt_pairs: &[],
        vt_self: 0,
        calls: &[
            0x6f02_ac00,
            0x6f03_9860,
            0x6f05_0b10,
            0x6f05_1310,
            0x6f1b_bec0,
            0x6f1b_dda0,
            0x6f1c_3330,
            0x6f1c_6870,
            0x6f24_7ce0,
            0x6f24_7d20,
            0x6f24_a890,
            0x6f24_d440,
            0x6f32_4ad0,
            0x6f32_66b0,
            0x6f3c_0140,
            0x6f3c_0ab0,
            0x6f3c_1190,
            0x6f3c_1970,
            0x6f3c_1b10,
            0x6f3c_1f70,
            0x6f3c_2330,
            0x6f77_1125,
        ],
        consts: &[
            0x3e0,
            0xff00_ff00,
            0xffff_0000,
            0xffff_ff00,
            0x3dcc_cccd,
            0x3d4c_cccd,
            0x3d54_fdf4,
        ],
        ext_this: false,
        shape: ArmShape::GlobalStateRebuild,
        note: "全局态门→12 槽位位掩码迭代→float 列宽重建→行×4 列刷新+Ordinal_578 格式化 \"%u/%u\"+计数着色写列+0x14；无 this 访问",
    },
];

/// 按属主帧类名取被调体语义行（序=表序）。
pub fn arm_handlers_for(owner: &'static str) -> impl Iterator<Item = &'static ArmHandler> {
    ARM_HANDLERS.iter().filter(move |h| h.owner == owner)
}

/// 按体 VA 取语义行。
pub fn arm_handler(handler: u32) -> Option<&'static ArmHandler> {
    ARM_HANDLERS.iter().find(|h| h.handler == handler)
}
