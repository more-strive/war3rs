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

// ============================================================================
// 刀E 增补段：槽3 运行期模型——simple 族 19 类布局矩形事件施加（共享面
// 0x6f0bd920）+ 12 本类分发器 case 语义路由。
//
// 证据锚：E-0209 事实③（simple 族共享 0x6f0bd920=**非事件分发器——布局矩形
// 事件施加面**：`this[0x15]=1; vt[0](param); this[0x11..0x14]=param[0..3];
// if(this[0x19]) FUN_6f0bc8d0(1)`——dword 下标 ×4 即 +0x54/+0x44..+0x50/+0x64，
// 恰 E-0140 ② CLayoutFrame 矩形域互证；**0x6f0bd920 同时=CLayoutFrame
// vtable 0x6f95cb54 槽3（矩形提交 setter）**——活档机械互证见配套测试）
// + 刀12 slot3_dispatch case 表 + 刀17 ArmHandler 语义行 + E-0140 ②槽0/
// ③插环（经 `fdf::layout` 既有纯函数面消费：invalidation_mask/framende_hits/
// rect_report/FRAMENODE_INITIAL_CARE）。
//
// 工程承载：布局矩形域（+0x44..+0x64）按 FrameId 侧挂本段运行时——
// FrameBody=CFrame 基族面无此域（simple 族 19 类非 CFrame/CDialog 直系，
// 基构三型 0x6f0b8c00/0x6f3813b0/0x6f3819d0）；帧身份/存活核验走 FrameArena
// 既有原语（alive/frame_new），FRAMENODE 子代为同 arena 句柄。
//
// 未证不实现（显式占位/沿留，见段尾「未决沿留」）：FUN_6f0bc8d0 体内部、
// +0x64 构造初值、失效环摘除/拉取重算面、事件码业务名未证域（Unimplemented
// 占位）、FUN_6f356e50 ext_this 属主（刀17 沿留）、本类分发器被调体内层
// 效果执行面（owner 字段域不在 FrameBody——形状行承载不建对象模型）。
// ============================================================================

use crate::fdf::cframe::{FrameArena, FrameId};
use crate::fdf::layout::{invalidation_mask, rect_report, LayoutRect};

/// 槽3 simple 族共享体长（0x6f0bd920：55B，`ret 4` 收界+CC 填充；测试锚）。
pub const SLOT3_SIMPLE_APPLY_LEN: usize = 0x37;

/// 槽3 体序④ 尾调体 VA（+0x64 门≠0 时 `FUN_6f0bc8d0(1)`，thiscall ret 4）。
/// 体内部定性沿留（E-0209 未决⑧/E-0140 未决③：失效/求解触发）——本模型
/// 只登记调用事实，不实现内部行为。
pub const SLOT3_EXTRA_NOTIFY_VA: u32 = 0x6f0b_c8d0;

/// 一帧的 simple 族布局矩形域状态（对象 +0x44..+0x64；E-0140 ②槽体反推
/// 布局：+0x44/+0x48/+0x4c/+0x50 当前矩形四分量、+0x54 布局有效标志、
/// +0x64 额外通知门）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SimpleLayoutState {
    /// +0x44..+0x50 当前矩形四分量（c0/c1/c2/c3 存储序；构造零承载）。
    pub rect: [f32; 4],
    /// +0x54 布局有效标志（0=待重算；构造零清，槽3 提交置 1）。
    pub valid: bool,
    /// +0x64 额外通知门（构造初值未证——由调用方按证据供给）。
    pub notify_gate: bool,
    /// 失效环在环位（FRAMENODE 命中→`FUN_6f0bd630(0)` 插环=拉取式待重算
    /// 标记；摘除方=拉取式求值面，未证细节不实现——本模型只置不清）。
    pub pending_recompute: bool,
}

/// 布局矩形事件施加观察事件（断言面；体序①..④ 对位 0x6f0bd920 指令序）。
#[derive(Debug, Clone, PartialEq)]
pub enum SimpleLayoutEvent {
    /// 体序①：`mov [edi+0x54],1`——提交有效位置 1。
    CommitValidated { frame: u32 },
    /// 体序② `call [eax]`＝vt[0]（槽0 `FUN_6f0bd310` 失效分发）：旧矩形
    /// （此刻未覆写）与 param ε 比较位掩码 + FRAMENODE 关心位命中子集
    /// （命中→插环=待重算标记）。
    InvalidationDispatch {
        frame: u32,
        mask: u32,
        hits: Vec<u32>,
    },
    /// 体序③：`movdqu [edi+0x44],xmm0`——四分量 16B 单写 +0x44..+0x50。
    RectStored { frame: u32, rect: [f32; 4] },
    /// 体序④：+0x64≠0 门→`FUN_6f0bc8d0(1)`（体内部定性沿留，登记调用事实）。
    ExtraNotify { frame: u32 },
}

/// simple 族布局运行期模型（19 类共享面 0x6f0bd920 的工程承载）。
///
/// 输入=布局矩形事件（四分量）+FrameArena 句柄；输出=帧布局矩形域写
/// （侧挂状态表+观察事件）。FRAMENODE 链（+0x40）为注册序侧表承载
/// （注册侧=装配体/槽写方 `FUN_6f0bd520` 调用形状）。
#[derive(Debug, Default)]
pub struct SimpleLayoutRuntime {
    states: Vec<Option<SimpleLayoutState>>,
    /// +0x40 FRAMENODE 链内容（注册序：(子帧, node+0x10 关心位)）。
    framenodes: Vec<Vec<(FrameId, u32)>>,
    pub log: Vec<SimpleLayoutEvent>,
}

impl SimpleLayoutRuntime {
    pub fn new() -> Self {
        Self::default()
    }

    fn ensure_len(&mut self, frame: FrameId) {
        let need = frame.0 as usize + 1;
        if self.states.len() < need {
            self.states.resize(need, None);
            self.framenodes.resize(need, Vec::new());
        }
    }

    fn state_of(&self, frame: FrameId) -> &SimpleLayoutState {
        self.states[frame.0 as usize]
            .as_ref()
            .expect("帧未登记 simple 族布局域（register 先行）")
    }

    fn state_of_mut(&mut self, frame: FrameId) -> &mut SimpleLayoutState {
        self.states[frame.0 as usize]
            .as_mut()
            .expect("帧未登记 simple 族布局域（register 先行）")
    }

    /// 布局域登记（ctor 侧形状：矩形零承载/+0x54 零清；`notify_gate` 初值
    /// 未证由调用方供给）。`class` 须为 simple 族 19 类名（槽3=
    /// [`SLOT3_SIMPLE_FAMILY`] 硬校验——非 simple 类拒绝），帧须在 arena
    /// 存活（FrameArena::alive 既有原语）。
    pub fn register(&mut self, arena: &FrameArena, frame: FrameId, class: &str, notify_gate: bool) {
        let row = FRAMES
            .iter()
            .find(|f| f.name == class)
            .unwrap_or_else(|| panic!("{class}: 不在 39 类注册表"));
        assert_eq!(
            row.slot3, SLOT3_SIMPLE_FAMILY,
            "{class}: 槽3 非 simple 族共享面（0x6f0bd920），不登记布局域"
        );
        assert!(arena.alive(frame), "{class}: 帧句柄在 arena 中不存活");
        self.ensure_len(frame);
        self.states[frame.0 as usize] = Some(SimpleLayoutState {
            rect: [0.0; 4],
            valid: false,
            notify_gate,
            pending_recompute: false,
        });
    }

    /// FRAMENODE 注册（`FUN_6f0bd520` 注册侧形状：子帧按关心位挂入父帧
    /// +0x40 链）。`care`=node+0x10 关心位（装配初始=[`FRAMENODE_INITIAL_CARE`]）。
    pub fn register_framenode(
        &mut self,
        arena: &FrameArena,
        parent: FrameId,
        child: FrameId,
        care: u32,
    ) {
        assert!(arena.alive(parent), "父帧句柄不存活");
        assert!(arena.alive(child), "子帧句柄不存活");
        self.ensure_len(parent);
        self.framenodes[parent.0 as usize].push((child, care));
    }

    /// FRAMENODE 注册（装配体 `FUN_6f0bd750` 形状：初始关心位 0xf）。
    pub fn register_framenode_default(
        &mut self,
        arena: &FrameArena,
        parent: FrameId,
        child: FrameId,
    ) {
        self.register_framenode(
            arena,
            parent,
            child,
            crate::fdf::layout::FRAMENODE_INITIAL_CARE,
        );
    }

    /// 布局域状态（未登记返 None）。
    pub fn state(&self, frame: FrameId) -> Option<&SimpleLayoutState> {
        self.states.get(frame.0 as usize).and_then(|s| s.as_ref())
    }

    /// 父帧 FRAMENODE 链内容（注册序）。
    pub fn framenodes(&self, parent: FrameId) -> &[(FrameId, u32)] {
        self.framenodes
            .get(parent.0 as usize)
            .map(|v| v.as_slice())
            .unwrap_or(&[])
    }

    /// 槽4 矩形 getter 面（`FUN_6f0bce10`：+0x54==0 无效不上报——消费
    /// `fdf::layout::rect_report` 既有纯函数）。
    pub fn rect(&self, frame: FrameId) -> Option<[f32; 4]> {
        let st = self.state(frame)?;
        rect_report(st.valid, &LayoutRect { c: st.rect }).map(|r| r.c)
    }

    /// **0x6f0bd920 体序模型**（thiscall ret 4，55B；输入=四分量矩形事件）：
    ///
    /// ① `this[0x15]=1`——+0x54 提交有效位置 1；
    /// ② `vt[0](param)`——槽0 `FUN_6f0bd310` 失效分发：旧矩形（此刻未覆写）
    /// 与 param 逐分量 ε 比较（ε=`fdf::layout::RECT_EPS`）→位掩码→遍历 +0x40
    /// FRAMENODE 关心位命中→`FUN_6f0bd630(0)` 插环（param=0 无条件插=待重算
    /// 标记；E-0140 ③）；
    /// ③ `this[0x11..0x14]=param[0..3]`——四分量 16B 存 +0x44..+0x50；
    /// ④ `if(this[0x19]) FUN_6f0bc8d0(1)`——+0x64 门≠0 时额外通知（体内部
    /// 定性沿留，登记调用事实）。
    ///
    /// 返回 +0x54（体尾 `mov eax,[edi+0x54]`；提交后恒 1）。
    pub fn apply_layout_rect(&mut self, frame: FrameId, rect: [f32; 4]) -> u32 {
        let old = self.state_of(frame).rect;
        let gate = self.state_of(frame).notify_gate;
        // 体序①：+0x54=1。
        self.state_of_mut(frame).valid = true;
        self.log
            .push(SimpleLayoutEvent::CommitValidated { frame: frame.0 });
        // 体序②：槽0 失效分发（旧 vs param 的 ε 位掩码+FRAMENODE 命中）。
        let mask = invalidation_mask(&LayoutRect { c: old }, &LayoutRect { c: rect });
        let nodes: Vec<(FrameId, u32)> = self.framenodes(frame).to_vec();
        let cares: Vec<u32> = nodes.iter().map(|&(_, c)| c).collect();
        let hits: Vec<u32> = crate::fdf::layout::framende_hits(&cares, mask)
            .map(|i| nodes[i].0 .0)
            .collect();
        for child in &hits {
            if let Some(st) = self
                .states
                .get_mut(*child as usize)
                .and_then(|s| s.as_mut())
            {
                st.pending_recompute = true; // FUN_6f0bd630(0) 插环（无条件）
            }
        }
        self.log.push(SimpleLayoutEvent::InvalidationDispatch {
            frame: frame.0,
            mask,
            hits: hits.clone(),
        });
        // 体序③：四分量存 +0x44..+0x50。
        self.state_of_mut(frame).rect = rect;
        self.log.push(SimpleLayoutEvent::RectStored {
            frame: frame.0,
            rect,
        });
        // 体序④：+0x64 门 → FUN_6f0bc8d0(1)。
        if gate {
            self.log
                .push(SimpleLayoutEvent::ExtraNotify { frame: frame.0 });
        }
        1
    }
}

/// 事件码证域分类（E-0209 未决③：0x40060064 已定案=帧族键类别键；其余
/// 枚举域业务名未证——登记不实现）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EvtDomain {
    /// 帧族键类别键 0x40060064（E-0167/E-0102 同键定案；HUD 对话框亦接键
    /// 通道）。
    KeyChannel,
    /// 小值 case（0..3）：case 形状已录（刀12 case 表+刀17 语义行），业务名
    /// 未证——形状行承载不猜名。
    SmallCase,
    /// Quest 0x1a00xx 域：0x1a00c9/0x1a00ca 臂+evt8 臂（其体唯一可观察效果
    /// =发射 CEvent 0x1a00cb，刀17 行[10]）。
    QuestEvt,
    /// Timer tick 0x1a012d。
    TimerTick,
    /// Multiboard 0x1a0387..0x1a0389。
    MultiboardEvt,
    /// ScriptDialog 0xf0103..0xf010e 12 值域（刀12 勘正闭包区间）。
    ScriptDialogRange,
}

/// 槽3 运行期路由结果（`route_slot3` 输出面）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Slot3Route {
    /// simple 族 19 类共享面（0x6f0bd920）：布局矩形事件施加轨——输入=四
    /// 分量矩形（非事件码域），走 [`SimpleLayoutRuntime::apply_layout_rect`]。
    SimpleFamilyLayout,
    /// 组共享面（对话框族/屏族通用/Item73 三组；分发器=共享体非本类表）。
    GroupShared(Slot3Kind),
    /// ScriptDialog 区间外 else 尾调族共享 0x6f0ac020（分发器链形状，E-0209
    /// 事实③ ScriptDialog 行）。
    FamilySharedTail(Slot3Kind),
    /// 引用既有档 case 面（Esc 三 Panel=E-0167 事实⑤ / GameResult=E-0177），
    /// 不在本刀表内重复实现。
    ArchiveReferenced(&'static str),
    /// 证域内本类 case：路由到刀17 语义行（`shape`=形状档；效果面=形状域
    /// 记录——值域/写域/事件读域/绑定帧虚调位经 [`arm_handler`] 查行；行内
    /// 被调体效果执行面未证不实现）。
    Arm { handler: u32, shape: ArmShape },
    /// 事件码业务名未证域——登记不实现（显式占位；handler 语义行在
    /// [`ARM_HANDLERS`] 可查=登记完整，不猜语义）。
    Unimplemented { handler: u32, domain: EvtDomain },
    /// 无匹配臂（分发器 default）；已证返值入 `default_return`（ChatDialog
    /// default 返 1 / CinematicPanel else 返 1），未证返值不猜（None）。
    NoArm { default_return: Option<u32> },
    /// 未知帧类名（不在 39 表）。
    Unknown,
}

/// 槽3 运行期路由（按帧类名+事件码）：simple 族→布局矩形施加轨；组共享/
/// 引用既有档→他面；本类分发器→按刀12 case 表逐臂路由（证域形状/
/// 未证域占位）。
pub fn route_slot3(name: &str, evt: u32) -> Slot3Route {
    let Some(f) = FRAMES.iter().find(|f| f.name == name) else {
        return Slot3Route::Unknown;
    };
    match slot3_kind(f) {
        Slot3Kind::SimpleFamily => Slot3Route::SimpleFamilyLayout,
        Slot3Kind::Own => route_own(name, evt),
        k => Slot3Route::GroupShared(k),
    }
}

/// 本类分发器逐臂路由（Own 12 类：引用既有档 4 + 刀12 表 8）。
fn route_own(name: &str, evt: u32) -> Slot3Route {
    match name {
        // 引用既有档 4 体（case 面在档，不重投不重复实现）。
        "EscMenuMainPanel" | "EscMenuOptionsPanel" | "EscMenuSaveGamePanel" => {
            return Slot3Route::ArchiveReferenced("E-0167");
        }
        "GameResultDialog" => return Slot3Route::ArchiveReferenced("E-0177"),
        // ScriptDialog：区间臂 evt−0xf0103<0xc（闭包 [0xf0103,0xf010e]，刀12
        // 消费期字节勘正）→12 值域未证；else 尾调族共享 0x6f0ac020。
        "ScriptDialog" => {
            return if (0xf0103..=0xf010e).contains(&evt) {
                Slot3Route::Unimplemented {
                    handler: 0x6f39_efe0,
                    domain: EvtDomain::ScriptDialogRange,
                }
            } else {
                Slot3Route::FamilySharedTail(Slot3Kind::DialogFamily)
            };
        }
        _ => {}
    }
    let Some(arms) = slot3_dispatch(name) else {
        // 不可达：Own 12 类=4 既有档+8 刀12 表全覆盖（测试钉定）。
        return Slot3Route::Unknown;
    };
    for arm in arms {
        if arm.evt != evt {
            continue;
        }
        let domain = match (name, evt) {
            ("QuestDialog", 0x1a00_ca | 0x1a00_c9 | 8) => EvtDomain::QuestEvt,
            ("QuestDialog", 0x4006_0064) => EvtDomain::KeyChannel,
            ("TimerDialog", 0x1a01_2d) => EvtDomain::TimerTick,
            ("Multiboard", 0x1a03_87 | 0x1a03_88 | 0x1a03_89) => EvtDomain::MultiboardEvt,
            _ => EvtDomain::SmallCase,
        };
        return match domain {
            EvtDomain::KeyChannel | EvtDomain::SmallCase => {
                let row = arm_handler(arm.handler)
                    .unwrap_or_else(|| panic!("刀12 臂 handler {:#x} 无刀17 语义行", arm.handler));
                Slot3Route::Arm {
                    handler: arm.handler,
                    shape: row.shape,
                }
            }
            domain => Slot3Route::Unimplemented {
                handler: arm.handler,
                domain,
            },
        };
    }
    // default 臂返值（已证）：ChatDialog default 返 1 / CinematicPanel else
    // 返 1；其余（AllianceSlot/LogDialog/Multiboard/TimerDialog）default 返值
    // 未证不猜。
    let default_return = match name {
        "ChatDialog" | "CinematicPanel" => Some(1),
        _ => None,
    };
    Slot3Route::NoArm { default_return }
}

/// QuestDialog 键通道体内层路由（`FUN_6f3a1e50`：evt+0x10 键码二分，刀17
/// 行[12] KeyCodeBranch）。键码 0x200/0x201 为体字节常量（0x201 imm8 编码），
/// 业务名未证——两支均落未证域不实现；其余键码返 0（已证）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum QuestKeyRoute {
    /// 键码 0x200 路：`6f33b500`+`6f34f3a0`+`FUN_6f356e50`——链尾 ext_this
    /// （属主未证，刀17 沿留），不实现。
    ExtThisTail,
    /// 键码 0x201 路：`6f33b500`+`FUN_6f3a51c0`（复用 evt8 体——发射 CEvent
    /// 0x1a00cb 未证域），不实现。
    ReusesEvt8Body,
    /// 其余键码：返 0（无处理，已证）。
    NoHandler,
}

/// 键通道内层路由（输入=evt+0x10 键码）。
pub fn quest_key_branch(key_code: u32) -> QuestKeyRoute {
    match key_code {
        0x200 => QuestKeyRoute::ExtThisTail,
        0x201 => QuestKeyRoute::ReusesEvt8Body,
        _ => QuestKeyRoute::NoHandler,
    }
}

// ─────────────────────────
// 刀E 未决沿留（登记，不实现）
// ─────────────────────────

/// 刀E 未决沿留清单（消费期登记；补录走「查库→投 job→登记」循环）。
pub mod unresolved_e {
    /// ① FUN_6f0bc8d0 体内部（槽3 体序④ 尾调；E-0209 未决⑧/E-0140 未决③
    /// 定性沿留——只登记调用事实）。
    pub const EXTRA_NOTIFY_BODY: u32 = 0x6f0b_c8d0;
    /// ② +0x64 通知门构造初值未证（E-0140 +0x58/+0x5c 初值同类未决面）。
    pub const NOTIFY_GATE_INIT_UNRESOLVED: u32 = 0x64;
    /// ③ 失效环摘除/拉取式重算面（E-0143 拉取式定案；环内节点生命周期
    /// 未证——pending_recompute 只置不清）。
    pub const PULL_REEVAL_FACE_UNRESOLVED: u32 = 0x6f0b_d630;
    /// ④ 事件码业务名未证域（E-0209 未决③枚举）——Unimplemented 占位，
    /// 不猜语义。
    pub const EVT_NAME_DOMAIN_UNRESOLVED: [u32; 3] = [0x1a01_2d, 0x1a03_87, 0xf0103];
    /// ⑤ FUN_6f356e50 ext_this 属主未证（刀17 沿留）——键通道 0x200 支不实现。
    pub const EXT_THIS_HANDLER: u32 = 0x6f35_6e50;
    /// ⑥ 本类分发器被调体内层效果执行面：owner 字段域（+0x174 等）不在
    /// FrameBody，形状行承载（刀17 reads/writes/vt_pairs）不建 owner 对象
    /// 模型。
    pub const ARM_EFFECT_EXEC_UNRESOLVED: u32 = 0x6f39_ed80;
    /// ⑦ **待仲裁：game_hud 挂点**——本段提供 simple 族运行期原语
    /// （SimpleLayoutRuntime/route_slot3），game_hud.rs（render 门）本刀不改；
    /// 首帧面（HudRuntime::first_frame）是否/如何消费布局施加轨（如首帧
    /// 宿主矩形注入）归编排窗仲裁。
    pub const GAME_HUD_HOOK_PENDING: &str = "待仲裁：game_hud 挂点";
}

// ─────────────────────────
// CGameUI ctor 域契约（E-0193 增补事实B/E/F/G，2026-11-14 轮5/轮6）
// ─────────────────────────

/// CGameUI ctor（FUN_6f349fa0，6120B）逐成员契约行：this 槽（dword 索引）×
/// Ordinal_401 分配尺寸 × ctor VA × 定名。来源：Ghidra RTTI vtable 直名
/// （e0193a/e0193d batch_decompile 体首）或既有 E-ID 定名。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CGameUiMember {
    /// this 槽索引（this+slot*4）；`None`=不驻槽（ctor 临时体）。
    pub slot: Option<u16>,
    /// Ordinal_401 分配尺寸（字节；CGameUI.cpp 行号见 e0193d 摘要）。
    pub size: u32,
    /// ctor VA（FUN_ 直址；就地 vtable 成员=基构 FUN_6f055c90）。
    pub ctor: u32,
    /// RTTI/证据定名。
    pub name: &'static str,
    /// 定名来源标签（rtti=E-0193 增补直名；E-xxxx=既有档）。
    pub source: &'static str,
}

/// CGameUI ctor 域成员全表（27 行；e0193d 摘要事实E 全表转录——四
/// CSimpleMessageFrame 各驻一槽、三 Mode 基构同体）。
pub const CGAMEUI_MEMBERS: &[CGameUiMember] = &[
    CGameUiMember {
        slot: Some(0xdd),
        size: 0x170,
        ctor: 0x6f31_8330,
        name: "CSimpleFadeTimer",
        source: "rtti",
    },
    CGameUiMember {
        slot: None,
        size: 0x8fc,
        ctor: 0x6f0b_6a00,
        name: "CSimpleTop",
        source: "rtti",
    },
    CGameUiMember {
        slot: Some(0xf6),
        size: 0x1c0,
        ctor: 0x6f0b_b2a0,
        name: "CSimpleButton",
        source: "rtti",
    },
    CGameUiMember {
        slot: Some(0xf2),
        size: 0x1c0,
        ctor: 0x6f37_fc80,
        name: "CCommandBar",
        source: "rtti",
    },
    CGameUiMember {
        slot: Some(0xf1),
        size: 0x154,
        ctor: 0x6f38_0f40,
        name: "CInfoBar",
        source: "rtti",
    },
    CGameUiMember {
        slot: Some(0xf7),
        size: 0x184,
        ctor: 0x6f38_0980,
        name: "CHeroBar",
        source: "rtti",
    },
    CGameUiMember {
        slot: Some(0xf8),
        size: 0x154,
        ctor: 0x6f38_3400,
        name: "CPeonBar",
        source: "rtti",
    },
    CGameUiMember {
        slot: Some(0x93),
        size: 0x100,
        ctor: 0x6f37_1aa0,
        name: "CSelectionManager",
        source: "rtti",
    },
    CGameUiMember {
        slot: Some(0x94),
        size: 0x8c,
        ctor: 0x6f37_1660,
        name: "CDragScrollManager",
        source: "rtti",
    },
    CGameUiMember {
        slot: Some(0xf9),
        size: 0x194,
        ctor: 0x6f0c_1ac0,
        name: "CSimpleMessageFrame",
        source: "rtti",
    },
    CGameUiMember {
        slot: Some(0xfc),
        size: 0x194,
        ctor: 0x6f0c_1ac0,
        name: "CSimpleMessageFrame",
        source: "rtti",
    },
    CGameUiMember {
        slot: Some(0xfa),
        size: 0x194,
        ctor: 0x6f0c_1ac0,
        name: "CSimpleMessageFrame",
        source: "rtti",
    },
    CGameUiMember {
        slot: Some(0xfb),
        size: 0x194,
        ctor: 0x6f0c_1ac0,
        name: "CSimpleMessageFrame",
        source: "rtti",
    },
    CGameUiMember {
        slot: Some(0x85),
        size: 0x34,
        ctor: 0x6f37_1a30,
        name: "CSelectMode",
        source: "rtti",
    },
    CGameUiMember {
        slot: Some(0x84),
        size: 0x38,
        ctor: 0x6f34_b7d0,
        name: "CTargetMode",
        source: "rtti",
    },
    CGameUiMember {
        slot: Some(0x88),
        size: 0x14,
        ctor: 0x6f3c_29b0,
        name: "CBuildMode",
        source: "rtti",
    },
    CGameUiMember {
        slot: Some(0x90),
        size: 0x10,
        ctor: 0x6f38_3b40,
        name: "CQuestMode",
        source: "rtti",
    },
    CGameUiMember {
        slot: Some(0x91),
        size: 0x10,
        ctor: 0x6f38_3e80,
        name: "CScriptDialogMode",
        source: "rtti",
    },
    CGameUiMember {
        slot: Some(0xef),
        size: 0x668,
        ctor: 0x6f35_efb0,
        name: "CWorldFrameWar3",
        source: "rtti",
    },
    CGameUiMember {
        slot: Some(0xf0),
        size: 0x818,
        ctor: 0x6f38_2140,
        name: "CMinimap",
        source: "rtti",
    },
    CGameUiMember {
        slot: Some(0xfd),
        size: 0x264,
        ctor: 0x6f38_35c0,
        name: "CPortraitButton",
        source: "rtti",
    },
    CGameUiMember {
        slot: Some(0xfe),
        size: 0x1c0,
        ctor: 0x6f38_44e0,
        name: "CTimeOfDayIndicator",
        source: "rtti",
    },
    CGameUiMember {
        slot: Some(0xff),
        size: 0x1ec,
        ctor: 0x6f37_f380,
        name: "CChatEditBar",
        source: "E-0215",
    },
    CGameUiMember {
        slot: Some(0x108),
        size: 0x134,
        ctor: 0x6f38_3f10,
        name: "ConsoleUI",
        source: "E-0209①",
    },
    CGameUiMember {
        slot: Some(0x86),
        size: 0xc,
        ctor: 0x6f05_5c90,
        name: "CDragSelectMode",
        source: "rtti-vtable",
    },
    CGameUiMember {
        slot: Some(0x87),
        size: 0xc,
        ctor: 0x6f05_5c90,
        name: "CDragScrollMode",
        source: "rtti-vtable",
    },
    CGameUiMember {
        slot: Some(0x89),
        size: 0xc,
        ctor: 0x6f05_5c90,
        name: "CSignalMode",
        source: "rtti-vtable",
    },
];

/// ctor 期帧直建路径分型（E-0193 增补事实B/F）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CtorFrameBuildKind {
    /// CFrame 容器工厂（FUN_6f0a1760(0)，E-0225 FrameDef 型表 FRAME[1]）；
    /// CALL 站点（e0193 增补节三免费挖得）。
    ContainerFactory(u32),
    /// 按名建帧（FUN_6f0909c0，E-0167 CEscMenu 先例）；(名串 VA, CALL 站点)。
    ByName(u32, u32),
    /// 按名注册表门控惰建代理（FUN_6f090a60：FUN_6f06aef0 名查节点+0x48
    /// bit27 门→FUN_6f0907f0 宿主+0x12c 缓存工厂）；(名串 VA, CALL 站点)。
    /// **门态未逐名验证**——ctor 期条件直建非无条件。
    GatedLazyProxy(u32, u32),
    /// 成员 ctor 直建（ConsoleUI，E-0209① 唯一直证同站）。
    MemberCtor,
}

/// ctor 期帧直建行（this 槽×名×路径）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CtorFrameBuild {
    pub slot: u16,
    pub name: &'static str,
    pub kind: CtorFrameBuildKind,
}

/// ctor 期帧直建表（7 行，**ctor 体序**；e0193a 事实B+e0193d 事实F 转录——
/// 体序=伪码行序：+0x109 容器→SimpleConsole(+0x10a)→ConsoleUI(+0x108)→
/// +0x107 容器→ResourceBarFrame(+0xf3)→UpperButtonBarFrame(+0xf4)→
/// CinematicPanel(+0x100)；容器站点 0x6f34a797/0x6f34a943——全链体序单调
/// a797<a87d<a920<a943<ac5f<ac97<b3aa）。
pub const CGAMEUI_CTOR_FRAMES: &[CtorFrameBuild] = &[
    CtorFrameBuild {
        slot: 0x109,
        name: "CFrame@+0x109",
        kind: CtorFrameBuildKind::ContainerFactory(0x6f34_a797),
    },
    CtorFrameBuild {
        slot: 0x10a,
        name: "SimpleConsole",
        kind: CtorFrameBuildKind::GatedLazyProxy(0x6f98_c594, 0x6f34_a87d),
    },
    CtorFrameBuild {
        slot: 0x108,
        name: "ConsoleUI",
        kind: CtorFrameBuildKind::MemberCtor,
    },
    CtorFrameBuild {
        slot: 0x107,
        name: "CFrame@+0x107",
        kind: CtorFrameBuildKind::ContainerFactory(0x6f34_a943),
    },
    CtorFrameBuild {
        slot: 0xf3,
        name: "ResourceBarFrame",
        kind: CtorFrameBuildKind::GatedLazyProxy(0x6f98_b658, 0x6f34_ac5f),
    },
    CtorFrameBuild {
        slot: 0xf4,
        name: "UpperButtonBarFrame",
        kind: CtorFrameBuildKind::GatedLazyProxy(0x6f98_b644, 0x6f34_ac97),
    },
    CtorFrameBuild {
        slot: 0x100,
        name: "CinematicPanel",
        kind: CtorFrameBuildKind::ByName(0x6f98_b618, 0x6f34_b3aa),
    },
];

/// 两段注册站点（E-0193 增补事实A/G）：39 名表 20+19 两段装填 + 两哈希表
/// 宿主 .data 相邻单例对。
pub const REGISTRAR_A: (u32, u32, u32, u32) = (0x6f34_a2f5, 0x6fb6_9720, 0x6fbb_9d24, 0x6f09_0bd0);
pub const REGISTRAR_B: (u32, u32, u32, u32) = (0x6f34_a314, 0x6fb6_9810, 0x6fbb_9d4c, 0x6f09_0c90);
// (MOV ECX 站点, 表基 VA, 表宿主单例 VA, 装填器 VA)

/// 会话驱动的结果屏动态发射集（E-0177 G1/G2 + E-0193 增补节三/四，2026-11-14
/// 动态 HUD 班）。
///
/// 完整链（对局内路径，E-0177 触发链定案）：
/// `FUN_6f1c2a90`（对局结束 UI 入口，**one-shot**：this+0x324 未结束直返）
/// → `FUN_6f34f3a0` 取 CGameUI → 对局内支 → **`FUN_6f34f2c0` 惰性 getter**
/// （CGameUI+0x22c 空 → `FUN_6f380880` CGameOverMenu ctor——**GameResultDialog
/// 帧唯一按名创建点**（`FUN_6f0909c0`，父=CGameUI；39 名注册表外的 GOM 链，
/// E-0193 增补节三事实H 重定性）→ 注册确认/取消投递码 0/1 → 存槽）
/// → `FUN_6f3b3040(结果码,0,1,1)` → `FUN_6f3b3060` 文案/按钮变体（结果码
/// 0..3 路由旗帧对 +0x170/+0x174 显隐）→ **`FUN_6f356ac0(GOM,1)` 模态菜单
/// 切换 → slot9 onActivate `FUN_6f38bd20` → `FUN_6f391970(1)` →
/// GameResultDialog 帧 `vt+0xd4` 显示**；失活 slot10 `FUN_6f390a60` →
/// `FUN_6f391970(0)` → `vt+0xd0` 隐藏（极性=「0xd4=显/0xd0=隐」定谳，
/// 单一源 [`crate::glue::gameover::frame_vt`]；模型承载=arena `flags_c` 位0
/// 〔cframe `OFF_VISIBLE_GATE` 0xb0 & 3 域，槽9 守卫同源〕）。
///
/// 模型差异注记（不冒充原版）：原版帧体 Ending 期才惰建即显示；本表帧在
/// 结构绑定层恒在场（39 名域），动态面以显示位承载——非 Ending 相位隐藏位
/// 在身，Ending 相位显示位在身。
///
/// **沿留（快照无结果码）**：`FUN_6f3b3060` 的按钮级变体（0=Continue 可用/
/// 1=Restart 可用/2=两者/3=仅 Quit；旗帧 +0x170/+0x174 显隐+Quit 恒显）需要
/// 结果码输入——`HudSnapshot` 无该字段（E-0177 未决③：`FUN_6f1c3360` 返回
/// 域逐值未证），不猜：本表只承载对话框级显隐。
pub const ENDING_EMISSION: &[&str] = &["GameResultDialog"];
