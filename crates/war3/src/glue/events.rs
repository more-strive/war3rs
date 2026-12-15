//! 屏事件号全表（E-0102：24 屏槽55 注册对 + 22 屏槽3 case 集 + 类别键族
//! + 注册助手册 + TeamSetup 委托十对）。
//!
//! 证据：E-0102（事实①每屏注册对全表/事实③类别键族/事实⑤fire 链口径/
//! 事实⑥case 全集/事实⑦TeamSetup 机制；摘要
//! `evidence/summaries/e0102-screen-events.txt`，探针断言 119/119 双跑同哈希）、
//! E-0101（注册原语三步/类别键起源）、E-0090（[`super::builders`] 跨表锚）、
//! E-0125（TeamSetup DAT_6fbe4fe0 三向接线互证）。
//!
//! 只做**静态表**：屏枚举（=描述符表物理序，E-0008）→ 注册对/case 集，
//! 以及「注册事件 ⊆ 槽3 case 集」断言面（E-0102 探针核心断言的产品复现）。
//! 未取证面不实现：注册/fire/分发的**运行时行为**（E-0102 适用范围明记
//! 「不含运行时行为」）。Title 槽3 体已由 E-0126 事实⑩收口（126B 无
//! switch，单事件 1→SetScreen）——原 E-0102 未决②的
//! [`Slot3Cases::NotInvestigated`] 占位超取代为 [`Slot3Cases::NoSwitch`]。

/// 控件标准类别键（FUN_6f0bf020 首参；E-0101 起源/E-0102 事实③）。
pub const KEY_CONTROL_STANDARD: u32 = 0x4009_0064;
/// 列族类别键（FUN_6f0ac5f0 首参；ScoreScreen 列族/OptionsMenu 6/8/0xb）。
pub const KEY_COLUMN_FAMILY: u32 = 0x400c_0064;
/// 队伍颜色列表类别键（FUN_6f0bf290 首参；TeamColorMenu）。
pub const KEY_TEAM_COLOR: u32 = 0x4009_006b;

/// 沿引键族（非槽55 注册通道，登记为常量锚）：FUN_6f0b29d0 体内第二查表键
/// （E-0102 事实③）、Title 构造期魔法常对（E-0015 沿引）。
pub const KEY_SECOND_LOOKUP: u32 = 0x400a_00c8;
pub const KEY_TITLE_PAIR_A: u32 = 0x4006_0064;
pub const KEY_TITLE_PAIR_B: u32 = 0x4005_00c8;

/// 注册通道 = 类别键 + 原语（E-0102 D2 节；三原语均含注销分支负路径）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EventChannel {
    /// 控件标准（键 0x40090064，原语 FUN_6f0bf020）。
    ControlStandard,
    /// 列族（键 0x400c0064，原语 FUN_6f0ac5f0）。
    ColumnFamily,
    /// 队伍颜色列表（键 0x4009006b，原语 FUN_6f0bf290）。
    TeamColorList,
}

impl EventChannel {
    pub fn key(self) -> u32 {
        match self {
            EventChannel::ControlStandard => KEY_CONTROL_STANDARD,
            EventChannel::ColumnFamily => KEY_COLUMN_FAMILY,
            EventChannel::TeamColorList => KEY_TEAM_COLOR,
        }
    }

    pub fn primitive_va(self) -> u32 {
        match self {
            EventChannel::ControlStandard => 0x6f0b_f020,
            EventChannel::ColumnFamily => 0x6f0a_c5f0,
            EventChannel::TeamColorList => 0x6f0b_f290,
        }
    }
}

/// 注册形态（E-0102 B/B2 节）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RegForm {
    /// 助手族：控件名经 FDF 查找（FUN_6f09ef40）后注册，名→事件号。
    Named,
    /// 体内直接原语调用（无控件名查找；事件号立即数）。
    Direct,
    /// 循环注册（ScoreScreen 专用）：事件号 = `base..base+bound`（不含 bound）。
    Loop { base: u32, bound: u32 },
}

/// 一条槽55 注册对。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EventRegistration {
    /// 控件名（FDF 查找名；Direct/Loop 无查找名为空串）。
    pub name: &'static str,
    /// 事件号（Named/Direct = 立即数；Loop = 基值，展开见 [`expand_events`]）。
    pub event: u32,
    pub channel: EventChannel,
    pub form: RegForm,
}

/// 名→事件号注册对视图（2026-11-18 菜单流程交付窗：鼠标候选准入单一源）。
///
/// 槽55 字段域表（E-0166 三屏+E-0243 八屏）优先；**无表屏回落 E-0102 注册对**
/// （OptionsMenu 等：E-0166 未决「槽55 字段偏移未对表」——但 E-0102 注册对
/// 就是同一注册机制 FUN_6f2922d0(名,号) 的名→事件号载荷，非新证据）。
/// 只收 Named 形态（Direct/Loop 无控件名查找=无候选域承载）。
pub fn named_pairs_for(index: u8) -> Vec<(&'static str, u32)> {
    if let Some(t) = crate::fdf::slot55::bind_table_for(index) {
        return t
            .rows
            .iter()
            .filter_map(|r| match r {
                crate::fdf::slot55::BindRow::Fixed {
                    name,
                    event: Some(e),
                    ..
                } => Some((*name, *e)),
                _ => None,
            })
            .collect();
    }
    SCREEN_EVENTS
        .iter()
        .find(|s| s.index == index)
        .map(|s| {
            s.registrations
                .iter()
                .filter(|r| matches!(r.form, RegForm::Named))
                .map(|r| (r.name, r.event))
                .collect()
        })
        .unwrap_or_default()
}

/// 展开（Loop 形态展开为逐事件；Named/Direct 原样）。
pub fn expand_events(regs: &[EventRegistration]) -> Vec<u32> {
    let mut out = Vec::new();
    for r in regs {
        match r.form {
            RegForm::Named | RegForm::Direct => out.push(r.event),
            RegForm::Loop { base, bound } => {
                assert_eq!(r.event, base, "Loop 注册对基值自洽");
                for i in 0..bound {
                    out.push(base + i);
                }
            }
        }
    }
    out
}

/// 一屏的事件面静态描述（E-0102 A/B 节）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ScreenEvents {
    /// 屏枚举（=描述符表物理序号，E-0008）。
    pub index: u8,
    /// FrameDef 名（与 [`super::builders::BUILDERS`] 跨表一致锚）。
    pub frame_def: &'static str,
    /// RTTI 类名（E-0064 主表定名）。
    pub class: &'static str,
    /// 槽3（事件分发器）体 VA。
    pub slot3_va: u32,
    /// 槽55（FDF 装载器）体 VA。
    pub slot55_va: u32,
    pub registrations: &'static [EventRegistration],
}

/// 槽3 case 集形态（E-0102 C 节）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Slot3Cases {
    /// switch 分发器 case 全集（升序，E-0102 C 节）。
    Known(&'static [u32]),
    /// 体未投（E-0102 C 节活档形态枚举保留；Title 行已被 E-0126 事实⑩
    /// 超取代为 [`Slot3Cases::NoSwitch`]）。
    NotInvestigated,
    /// 体在档但无 switch case（对话框/子屏/装载器族）。
    NoSwitch,
}

const fn named(name: &'static str, event: u32) -> EventRegistration {
    EventRegistration {
        name,
        event,
        channel: EventChannel::ControlStandard,
        form: RegForm::Named,
    }
}

const fn direct(event: u32, channel: EventChannel) -> EventRegistration {
    EventRegistration {
        name: "",
        event,
        channel,
        form: RegForm::Direct,
    }
}

const fn r#loop(base: u32, bound: u32, channel: EventChannel) -> EventRegistration {
    EventRegistration {
        name: "",
        event: base,
        channel,
        form: RegForm::Loop { base, bound },
    }
}

/// 24 屏注册对全表（枚举序；E-0102 B/B2 节逐屏逐对转录，序=摘要原序）。
pub const SCREEN_EVENTS: [ScreenEvents; 24] = [
    // [0] Title：纯代码屏，槽55 空壳（E-0059/E-0102 事实⑦）。
    ScreenEvents {
        index: 0,
        frame_def: "Title",
        class: "CTitle",
        slot3_va: 0x6f2d_30c0,
        slot55_va: 0x6f0a_1960,
        registrations: &[],
    },
    // [1] Loading：槽55 预载链不注册按钮（E-0064 槽55 6KB 面）。
    ScreenEvents {
        index: 1,
        frame_def: "Loading",
        class: "CLoading",
        slot3_va: 0x6f2d_1f00,
        slot55_va: 0x6f2b_d430,
        registrations: &[],
    },
    // [2] MainMenuFrame：8 名对 + direct 事件 2（E-0102 B 节原序）。
    ScreenEvents {
        index: 2,
        frame_def: "MainMenuFrame",
        class: "CMainMenu",
        slot3_va: 0x6f2d_2410,
        slot55_va: 0x6f2b_e270,
        registrations: &[
            named("SinglePlayerButton", 0),
            named("BattleNetButton", 1),
            named("LocalAreaNetworkButton", 3),
            named("OptionsButton", 4),
            named("CreditsButton", 5),
            named("ExitButton", 12),
            named("RealmSelectOKButton", 18),
            named("RealmSelectCancelButton", 19),
            direct(2, EventChannel::ControlStandard),
        ],
    },
    // [3] OptionsMenu：5 名对 + direct 列族 6/8/0xb。
    ScreenEvents {
        index: 3,
        frame_def: "OptionsMenu",
        class: "COptionsMenu",
        slot3_va: 0x6f29_6850,
        slot55_va: 0x6f29_02c0,
        registrations: &[
            named("GameplayButton", 0),
            named("VideoButton", 1),
            named("SoundButton", 2),
            named("OKButton", 3),
            named("CancelButton", 4),
            direct(6, EventChannel::ColumnFamily),
            direct(8, EventChannel::ColumnFamily),
            direct(0xb, EventChannel::ColumnFamily),
        ],
    },
    // [4] SinglePlayerMenu：9 名对 + direct 事件 5。
    ScreenEvents {
        index: 4,
        frame_def: "SinglePlayerMenu",
        class: "CSinglePlayerMenu",
        slot3_va: 0x6f2d_2a80,
        slot55_va: 0x6f2b_f6c0,
        registrations: &[
            named("CancelButton", 6),
            named("CampaignButton", 0),
            named("LoadSavedButton", 1),
            named("ViewReplayButton", 2),
            named("SkirmishButton", 3),
            named("CustomCampaignButton", 4),
            named("AddProfileButton", 7),
            named("DeleteProfileButton", 8),
            named("SelectProfileButton", 9),
            direct(5, EventChannel::ControlStandard),
        ],
    },
    // [5] Skirmish。
    ScreenEvents {
        index: 5,
        frame_def: "Skirmish",
        class: "CSkirmish",
        slot3_va: 0x6f2d_2ec0,
        slot55_va: 0x6f2b_fcd0,
        registrations: &[
            named("PlayGameButton", 11),
            named("CancelButton", 12),
            named("MapInfoButton", 10),
            named("AdvancedOptionsButton", 9),
        ],
    },
    // [6] CustomCampaignMenu。
    ScreenEvents {
        index: 6,
        frame_def: "CustomCampaignMenu",
        class: "CCustomCampaignMenu",
        slot3_va: 0x6f2d_19e0,
        slot55_va: 0x6f2b_ca60,
        registrations: &[named("OKButton", 0), named("CancelButton", 1)],
    },
    // [7] CampaignMenu。
    ScreenEvents {
        index: 7,
        frame_def: "CampaignMenu",
        class: "CCampaignMenu",
        slot3_va: 0x6f2d_1770,
        slot55_va: 0x6f2b_c760,
        registrations: &[named("BackButton", 0)],
    },
    // [8] LocalMultiplayerJoin。
    ScreenEvents {
        index: 8,
        frame_def: "LocalMultiplayerJoin",
        class: "CLocalMultiplayerJoin",
        slot3_va: 0x6f2d_2140,
        slot55_va: 0x6f2b_dd90,
        registrations: &[
            named("CreateButton", 0),
            named("LoadButton", 1),
            named("JoinButton", 2),
            named("CancelButton", 3),
        ],
    },
    // [9] LocalMultiplayerCreate。
    ScreenEvents {
        index: 9,
        frame_def: "LocalMultiplayerCreate",
        class: "CLocalMultiplayerCreate",
        slot3_va: 0x6f2d_1f40,
        slot55_va: 0x6f2b_da90,
        registrations: &[
            named("MapInfoButton", 3),
            named("AdvancedOptionsButton", 2),
            named("PlayButton", 0),
            named("CancelButton", 1),
        ],
    },
    // [10] LocalMultiplayerLoad。
    ScreenEvents {
        index: 10,
        frame_def: "LocalMultiplayerLoad",
        class: "CLocalMultiplayerLoad",
        slot3_va: 0x6f2d_22f0,
        slot55_va: 0x6f2b_e0e0,
        registrations: &[named("OKButton", 0), named("CancelButton", 1)],
    },
    // [11] GameChatroom。
    ScreenEvents {
        index: 11,
        frame_def: "GameChatroom",
        class: "CGameChatroom",
        slot3_va: 0x6f2d_1b70,
        slot55_va: 0x6f2b_cd60,
        registrations: &[named("StartGameButton", 0), named("CancelButton", 1)],
    },
    // [12] ScoreScreenFrame：循环族（tab 4 + 列双循环 5/5）+ 单发（E-0102 B2；
    // 列双循环第二循环界逐句核对未定案=E-0102 未决⑤，按摘要值 5/5 转录）。
    ScreenEvents {
        index: 12,
        frame_def: "ScoreScreenFrame",
        class: "CScoreScreen",
        slot3_va: 0x6f2d_2950,
        slot55_va: 0x6f2b_ed30,
        registrations: &[
            // tab 循环 iVar6 < 4 → 事件 0..3（0x40090064）。
            r#loop(0, 4, EventChannel::ControlStandard),
            // 4Column 列循环 iVar6 < 5 → 事件 5..9（0x400c0064）。
            r#loop(5, 5, EventChannel::ColumnFamily),
            // 5Column 列循环 iVar6 < 5 → 事件 5..9（0x400c0064）。
            r#loop(5, 5, EventChannel::ColumnFamily),
            direct(10, EventChannel::ColumnFamily),
            direct(0xb, EventChannel::ControlStandard),
            direct(0xd, EventChannel::ControlStandard),
            direct(0xe, EventChannel::ControlStandard),
        ],
    },
    // [13] ViewReplayScreen。
    ScreenEvents {
        index: 13,
        frame_def: "ViewReplayScreen",
        class: "CViewReplayScreen",
        slot3_va: 0x6f2d_30e0,
        slot55_va: 0x6f2b_ffd0,
        registrations: &[named("OKButton", 0), named("CancelButton", 1)],
    },
    // [14] LoadSavedGameScreen。
    ScreenEvents {
        index: 14,
        frame_def: "LoadSavedGameScreen",
        class: "CLoadSavedGameScreen",
        slot3_va: 0x6f2d_1d80,
        slot55_va: 0x6f2b_d290,
        registrations: &[named("OKButton", 0), named("CancelButton", 1)],
    },
    // [15] BattleNetMainFrame：9 名对 + direct 事件 2。
    ScreenEvents {
        index: 15,
        frame_def: "BattleNetMainFrame",
        class: "CBattleNetMain",
        slot3_va: 0x6f2d_0db0,
        slot55_va: 0x6f2b_9d60,
        registrations: &[
            named("TOSButton", 0),
            named("NewAccountButton", 1),
            named("ChangePasswordButton", 3),
            named("ChangeEmailButton", 4),
            named("LogonButton", 5),
            named("AgreeButton", 8),
            named("DisagreeButton", 9),
            named("OKButton", 16),
            named("CancelButton", 17),
            direct(2, EventChannel::ControlStandard),
        ],
    },
    // [16] BattleNetChatroom：槽55 仅标志位，11 case 走非 FDF 通道（E-0102
    // 事实⑦/未决④）。
    ScreenEvents {
        index: 16,
        frame_def: "BattleNetChatroom",
        class: "CBattleNetChatroom",
        slot3_va: 0x6f2d_0270,
        slot55_va: 0x6f2b_85a0,
        registrations: &[],
    },
    // [17] QuickReplayDialog：无注册（事件由内嵌 CSaveReplayPanel/CScoreScreen
    // 承载，E-0064 事实②对合）。
    ScreenEvents {
        index: 17,
        frame_def: "QuickReplayDialog",
        class: "CQuickReplayDialog",
        slot3_va: 0x6f0a_c020,
        slot55_va: 0x6f2b_ea50,
        registrations: &[],
    },
    ScreenEvents {
        index: 18,
        frame_def: "QuickReplayConfirmDialog",
        class: "CQuickReplayConfirmDialog",
        slot3_va: 0x6f0a_c020,
        slot55_va: 0x6f2b_e960,
        registrations: &[],
    },
    // [19] TeamSetup：槽55 委托 FUN_6f29a860 → 全局对象 DAT_6fbe4fe0
    // vt+8 十对（见 [`TEAM_SETUP_PAIRS`]；E-0102 事实⑦/E-0125 三向接线；
    // 接收对象=CNetGlueGameSetup 单例＝E-0287 增补 M 事实 M5 定谳）。
    ScreenEvents {
        index: 19,
        frame_def: "TeamSetup",
        class: "CTeamSetup",
        slot3_va: 0x6f29_6bb0,
        slot55_va: 0x6f29_10c0,
        registrations: &[],
    },
    // [20] PlayerSlot：direct 4/5。
    ScreenEvents {
        index: 20,
        frame_def: "PlayerSlot",
        class: "CPlayerSlot",
        slot3_va: 0x6f29_6ae0,
        slot55_va: 0x6f29_0c90,
        registrations: &[
            direct(4, EventChannel::ControlStandard),
            direct(5, EventChannel::ControlStandard),
        ],
    },
    // [21] TeamColorMenu：direct 事件 5（0x4009006b 通道）。
    ScreenEvents {
        index: 21,
        frame_def: "TeamColorMenu",
        class: "CTeamColorMenu",
        slot3_va: 0x6f29_6b80,
        slot55_va: 0x6f29_0fb0,
        registrations: &[direct(5, EventChannel::TeamColorList)],
    },
    // [22] LoadingPlayerSlot。
    ScreenEvents {
        index: 22,
        frame_def: "LoadingPlayerSlot",
        class: "CLoadingPlayerSlot",
        slot3_va: 0x6f09_b470,
        slot55_va: 0x6f2b_da00,
        registrations: &[],
    },
    // [23] MinimapImage。
    ScreenEvents {
        index: 23,
        frame_def: "MinimapImage",
        class: "CMinimapImage",
        slot3_va: 0x6f09_b470,
        slot55_va: 0x6f29_0200,
        registrations: &[],
    },
];

/// 24 屏槽3 case 形态（E-0102 C 节逐屏；**17 屏 `Known` + 7 屏 `NoSwitch`**）。
///
/// 原先此处记「22 屏槽3 case 集」——与表实况不符。闭合算术：24 − 7（NoSwitch
/// = 0 Title / 1 Loading / 17 / 18 / 21 / 22 / 23）= 17 屏有 case 号集。
/// `Known` 只记**号集**，语义表在 [`super::cases`]：屏 10 有 8 个 case 号却无
/// `CaseEntry` 语义表，两件事不可混谈（扩屏判据看语义表，不看号集）。
/// Title 行按 E-0126 事实⑩超取代：126B 基线体无 switch，单事件 1→SetScreen。
pub const SCREEN_SLOT3_CASES: [Slot3Cases; 24] = [
    Slot3Cases::NoSwitch, // [0] Title（E-0126 收口 E-0102 未决②；单事件 1→SetScreen）
    Slot3Cases::NoSwitch, // [1] Loading
    Slot3Cases::Known(&[
        0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24,
        25, 26, 27, 28, 29, 30, 31, 32, 33,
    ]), // [2] MainMenuFrame（34 case）
    Slot3Cases::Known(&[
        0, 1, 2, 3, 4, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24,
    ]), // [3] OptionsMenu（24）
    Slot3Cases::Known(&[
        0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 16, 17, 18, 20, 21, 22, 23, 24, 25, 26,
        27, 28,
    ]), // [4] SinglePlayerMenu（27）
    Slot3Cases::Known(&[0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14]), // [5] Skirmish（15）
    Slot3Cases::Known(&[0, 1, 2, 3, 4, 5, 6, 7, 8, 9]), // [6] CustomCampaignMenu（10）
    Slot3Cases::Known(&[0, 1, 2, 8, 14, 15, 16, 17, 19, 20, 21]), // [7] CampaignMenu（11）
    Slot3Cases::Known(&[0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13]), // [8] LocalMultiplayerJoin（14）
    Slot3Cases::Known(&[0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14]), // [9] LocalMultiplayerCreate（15）
    Slot3Cases::Known(&[0, 1, 2, 3, 4, 5, 6, 7]), // [10] LocalMultiplayerLoad（8）
    Slot3Cases::Known(&[
        0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18,
    ]), // [11] GameChatroom（19）
    Slot3Cases::Known(&[0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14]), // [12] ScoreScreenFrame（15）
    Slot3Cases::Known(&[0, 1, 2, 4, 5, 6, 7, 8, 9, 10]), // [13] ViewReplayScreen（10）
    Slot3Cases::Known(&[0, 1, 2, 3, 4, 5, 6, 7, 8, 9]),  // [14] LoadSavedGameScreen（10）
    Slot3Cases::Known(&[
        0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24,
        25,
    ]), // [15] BattleNetMainFrame（26）
    Slot3Cases::Known(&[0, 1, 2, 3, 4, 6, 7, 8, 9, 10, 11]), // [16] BattleNetChatroom（11，非 FDF 通道=E-0102 未决④）
    Slot3Cases::NoSwitch,                                    // [17] QuickReplayDialog
    Slot3Cases::NoSwitch,                                    // [18] QuickReplayConfirmDialog
    Slot3Cases::Known(&[0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 11]),  // [19] TeamSetup（11）
    Slot3Cases::Known(&[0, 1, 2, 3, 4, 5]),                  // [20] PlayerSlot（6）
    Slot3Cases::NoSwitch,                                    // [21] TeamColorMenu
    Slot3Cases::NoSwitch,                                    // [22] LoadingPlayerSlot
    Slot3Cases::NoSwitch,                                    // [23] MinimapImage
];

/// 注册助手册 13 成员 VA（E-0102 D 节；全部收敛到 FUN_6f0bf020(事件,屏,1)）。
pub const REG_HELPER_VAS: [u32; 13] = [
    0x6f29_22d0,
    0x6f2c_3590,
    0x6f2c_3680,
    0x6f2c_36c0,
    0x6f2c_3700,
    0x6f2c_3740,
    0x6f2c_3780,
    0x6f2c_37c0,
    0x6f2c_3800,
    0x6f2c_3840,
    0x6f2c_38c0,
    0x6f2c_3900,
    0x6f2c_3940,
];

/// 助手册变体锚（E-0102 D 节注记）。
pub const REG_HELPER_ORIGIN: u32 = 0x6f29_22d0; // E-0101 起源体（三步原语全量）
pub const REG_HELPER_NO_SET_ADD: u32 = 0x6f2c_3590; // 查+注册，无集加挂
pub const REG_HELPER_THREE_PARAM: u32 = 0x6f2c_3840; // 三参（名,事件,使能态）

/// TeamSetup 委托目标全局对象（FUN_6f29a860 → getter FUN_6f2821e0；
/// E-0102 事实⑦/E-0125 三向接线；接收对象=CNetGlueGameSetup 单例〔vtable
/// 0x6f975558〕——E-0287 增补 M 事实 M5 定谳）。
pub const TEAM_SETUP_GLOBAL_VA: u32 = 0x6fbe_4fe0;

/// TeamSetup vt+8 (事件,序号) 十对（E-0102 B3 节；语义已闭合＝E-0102 未决③
/// 收口注记＋E-0287 增补 M 事实 M5，2026-12-16 TEAMSETUP-BIND-W 消费落注）：
/// **键=NetGlue 事件码**（E-0109 事实⑦ 码表：0=ChangeGameSetup/1=AddPlayer/
/// 2=RemovePlayer/8=StatusControl/9=Team/0xa=MoveSlot/0xb=Color/
/// 0xc=RacePref@GS/0xd=Handicap/4=DistFileProgress）、**载荷=本屏槽3 case
/// 号**、**观察者=CTeamSetup**（委托体 FUN_6f29a860 十站 `call [GS vt+8]`＝
/// GS vtable 0x6f975558 slot2=0x6f056af0＝观察者注册原语与 CControl slot2
/// 同体，注册在 GS+8 惰建观察者注册表）；GS fire（槽4→槽5→FUN_6f056340
/// 桶走查）命中键→`event+8←载荷`→CTeamSetup 槽3 派发，事件 +0x10/+0x14=
/// NetGlue 事件参数原样透传（M2/M5）。
pub const TEAM_SETUP_PAIRS: [(u32, u32); 10] = [
    (0, 0),
    (1, 1),
    (2, 2),
    (8, 3),
    (9, 4),
    (10, 5),
    (0xb, 6),
    (0xc, 7),
    (0xd, 8),
    (4, 9),
];

/// 按屏枚举取注册面。
pub fn screen_events(index: usize) -> Option<&'static ScreenEvents> {
    SCREEN_EVENTS.get(index)
}

/// 按屏枚举取槽3 case 集。
pub fn slot3_cases(index: usize) -> Option<Slot3Cases> {
    SCREEN_SLOT3_CASES.get(index).copied()
}

/// 「注册事件 ⊆ 槽3 case 集」检查结果（E-0102 探针核心断言的产品面）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SubsetCheck {
    /// 全部注册事件都在 case 集内。
    Subset,
    /// 违例（携带屏枚举与越界事件号；E-0102 探针断言零违例）。
    Violation { index: usize, event: u32 },
    /// 无 case 表可比（NotInvestigated/NoSwitch）。
    NoCaseTable,
}

/// E-0102 核心断言：每屏全部注册事件号 ⊆ 该屏槽3 case 集。
pub fn registered_subset_of_cases(index: usize) -> SubsetCheck {
    let Some(events) = screen_events(index) else {
        return SubsetCheck::NoCaseTable;
    };
    let Some(cases) = slot3_cases(index) else {
        return SubsetCheck::NoCaseTable;
    };
    let Slot3Cases::Known(cases) = cases else {
        return SubsetCheck::NoCaseTable;
    };
    for event in expand_events(events.registrations) {
        if !cases.contains(&event) {
            return SubsetCheck::Violation { index, event };
        }
    }
    SubsetCheck::Subset
}
