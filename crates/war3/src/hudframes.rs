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
