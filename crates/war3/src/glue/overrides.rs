//! 57 槽族逐屏覆写面 + 槽角色消费侧语义（E-0064，
//! `evidence/summaries/e0064-screen-vtables.txt` 同位对表 +
//! `e0064-screen-overrides.txt` 槽角色节）。
//!
//! 同位对表 = 20 屏 57 槽族逐槽多数票得族基线、偏差即逐屏覆写；59/95 槽族
//! （QuickReplay 对/MinimapImage/TeamColorMenu）**覆写面未投桥**，如实不列
//! （沿 E-0064 未决④）。族基线与 CGlueMgr 57 槽偏差 7 处见 E-0064——管理器自
//! 有覆写（vt11 渲染覆写等）是 CGlueMgr 的，屏幕族不携带（E-0064 勘精 E-0059）。
//!
//! 槽角色定名（E-0064 事实③，消费侧实锤）：
//! - 槽1 逐类标量析构（薄壳/带清理/注销型三形态）；
//! - 槽3 **事件分发器**（`switch(*(param+8))` 事件号 0..0xd → 逐屏处理器表；
//!   无覆写时基线 0x6f09b470 转发 this+0x20 对象其表+0xc）；
//! - 槽11 渲染前覆写；槽27 屏幕拆除尾；槽30 **入场 thunk**；槽55 **FDF 装载槽**。

/// 槽3 事件分发器基线（无覆写时转发 `this+0x20` 对象其表 +0xc，E-0064）。
pub const SLOT3_BASELINE_VA: u32 = 0x6f09_b470;

/// 一条覆写记录（E-0064 同位对表全量；57 槽族 21 屏 × 逐槽）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Override {
    /// 屏幕枚举（57 槽族成员）。
    pub index: u8,
    /// 槽号。
    pub slot: u8,
    /// 覆写函数 VA。
    pub va: u32,
}

/// E-0064 同位对表全量（21 屏；覆写槽集中在 1/3/11/27/30/55，Skirmish/Loading 另有
/// 14/20 装载态门对与 11 节流/预载覆写）。
pub const OVERRIDES: [Override; 103] = [
    // 0 Title
    Override {
        index: 0,
        slot: 27,
        va: 0x6f2d_7290,
    },
    // 1 Loading
    Override {
        index: 1,
        slot: 1,
        va: 0x6f2a_e0c0,
    },
    Override {
        index: 1,
        slot: 3,
        va: 0x6f2d_1f00,
    },
    Override {
        index: 1,
        slot: 11,
        va: 0x6f2d_82e0,
    },
    Override {
        index: 1,
        slot: 14,
        va: 0x6f2d_7b40,
    },
    Override {
        index: 1,
        slot: 20,
        va: 0x6f2d_6bf0,
    },
    Override {
        index: 1,
        slot: 21,
        va: 0x6f2d_77b0,
    },
    Override {
        index: 1,
        slot: 27,
        va: 0x6f2d_7170,
    },
    Override {
        index: 1,
        slot: 55,
        va: 0x6f2b_d430,
    },
    // 2 MainMenu
    Override {
        index: 2,
        slot: 1,
        va: 0x6f2a_e300,
    },
    Override {
        index: 2,
        slot: 3,
        va: 0x6f2d_2410,
    },
    Override {
        index: 2,
        slot: 21,
        va: 0x6f2d_78a0,
    },
    Override {
        index: 2,
        slot: 27,
        va: 0x6f2d_7230,
    },
    Override {
        index: 2,
        slot: 30,
        va: 0x6f2d_7c70,
    },
    Override {
        index: 2,
        slot: 55,
        va: 0x6f2b_e270,
    },
    // 3 Options
    Override {
        index: 3,
        slot: 1,
        va: 0x6f28_af10,
    },
    Override {
        index: 3,
        slot: 3,
        va: 0x6f29_6850,
    },
    Override {
        index: 3,
        slot: 11,
        va: 0x6f29_8040,
    },
    Override {
        index: 3,
        slot: 21,
        va: 0x6f29_7900,
    },
    Override {
        index: 3,
        slot: 27,
        va: 0x6f29_7540,
    },
    Override {
        index: 3,
        slot: 30,
        va: 0x6f29_7b70,
    },
    Override {
        index: 3,
        slot: 55,
        va: 0x6f29_02c0,
    },
    // 4 SinglePlayer
    Override {
        index: 4,
        slot: 1,
        va: 0x6f2a_e510,
    },
    Override {
        index: 4,
        slot: 3,
        va: 0x6f2d_2a80,
    },
    Override {
        index: 4,
        slot: 21,
        va: 0x6f2d_79c0,
    },
    Override {
        index: 4,
        slot: 30,
        va: 0x6f2d_7c90,
    },
    Override {
        index: 4,
        slot: 55,
        va: 0x6f2b_f6c0,
    },
    // 5 Skirmish
    Override {
        index: 5,
        slot: 1,
        va: 0x6f2a_e540,
    },
    Override {
        index: 5,
        slot: 3,
        va: 0x6f2d_2ec0,
    },
    Override {
        index: 5,
        slot: 11,
        va: 0x6f2d_8500,
    },
    Override {
        index: 5,
        slot: 21,
        va: 0x6f2d_7a00,
    },
    Override {
        index: 5,
        slot: 30,
        va: 0x6f2d_7ca0,
    },
    Override {
        index: 5,
        slot: 55,
        va: 0x6f2b_fcd0,
    },
    // 6 CustomCampaign
    Override {
        index: 6,
        slot: 1,
        va: 0x6f2a_de10,
    },
    Override {
        index: 6,
        slot: 3,
        va: 0x6f2d_19e0,
    },
    Override {
        index: 6,
        slot: 21,
        va: 0x6f2d_7700,
    },
    Override {
        index: 6,
        slot: 27,
        va: 0x6f2d_7140,
    },
    Override {
        index: 6,
        slot: 30,
        va: 0x6f2d_7c10,
    },
    Override {
        index: 6,
        slot: 55,
        va: 0x6f2b_ca60,
    },
    // 7 Campaign
    Override {
        index: 7,
        slot: 1,
        va: 0x6f2a_dd80,
    },
    Override {
        index: 7,
        slot: 3,
        va: 0x6f2d_1770,
    },
    Override {
        index: 7,
        slot: 21,
        va: 0x6f2d_7660,
    },
    Override {
        index: 7,
        slot: 27,
        va: 0x6f2d_7130,
    },
    Override {
        index: 7,
        slot: 30,
        va: 0x6f2d_7c00,
    },
    Override {
        index: 7,
        slot: 55,
        va: 0x6f2b_c760,
    },
    // 8 LMJoin
    Override {
        index: 8,
        slot: 1,
        va: 0x6f2a_e240,
    },
    Override {
        index: 8,
        slot: 3,
        va: 0x6f2d_2140,
    },
    Override {
        index: 8,
        slot: 21,
        va: 0x6f2d_7820,
    },
    Override {
        index: 8,
        slot: 27,
        va: 0x6f2d_71d0,
    },
    Override {
        index: 8,
        slot: 30,
        va: 0x6f2d_7c50,
    },
    Override {
        index: 8,
        slot: 55,
        va: 0x6f2b_dd90,
    },
    // 9 LMCreate
    Override {
        index: 9,
        slot: 1,
        va: 0x6f2a_e1a0,
    },
    Override {
        index: 9,
        slot: 3,
        va: 0x6f2d_1f40,
    },
    Override {
        index: 9,
        slot: 21,
        va: 0x6f2d_77e0,
    },
    Override {
        index: 9,
        slot: 30,
        va: 0x6f2d_7c40,
    },
    Override {
        index: 9,
        slot: 55,
        va: 0x6f2b_da90,
    },
    // 10 LMLoad
    Override {
        index: 10,
        slot: 1,
        va: 0x6f2a_e2d0,
    },
    Override {
        index: 10,
        slot: 3,
        va: 0x6f2d_22f0,
    },
    Override {
        index: 10,
        slot: 21,
        va: 0x6f2d_7860,
    },
    Override {
        index: 10,
        slot: 30,
        va: 0x6f2d_7c60,
    },
    Override {
        index: 10,
        slot: 55,
        va: 0x6f2b_e0e0,
    },
    // 11 GameChatroom
    Override {
        index: 11,
        slot: 1,
        va: 0x6f2a_df10,
    },
    Override {
        index: 11,
        slot: 3,
        va: 0x6f2d_1b70,
    },
    Override {
        index: 11,
        slot: 21,
        va: 0x6f2d_7740,
    },
    Override {
        index: 11,
        slot: 27,
        va: 0x6f2d_7160,
    },
    Override {
        index: 11,
        slot: 30,
        va: 0x6f2d_7c20,
    },
    Override {
        index: 11,
        slot: 55,
        va: 0x6f2b_cd60,
    },
    // 12 ScoreScreen
    Override {
        index: 12,
        slot: 1,
        va: 0x6f2a_e4e0,
    },
    Override {
        index: 12,
        slot: 3,
        va: 0x6f2d_2950,
    },
    Override {
        index: 12,
        slot: 21,
        va: 0x6f2d_7970,
    },
    Override {
        index: 12,
        slot: 55,
        va: 0x6f2b_ed30,
    },
    // 13 ViewReplay
    Override {
        index: 13,
        slot: 1,
        va: 0x6f2a_e5a0,
    },
    Override {
        index: 13,
        slot: 3,
        va: 0x6f2d_30e0,
    },
    Override {
        index: 13,
        slot: 21,
        va: 0x6f2d_7a40,
    },
    Override {
        index: 13,
        slot: 30,
        va: 0x6f2d_7cb0,
    },
    Override {
        index: 13,
        slot: 55,
        va: 0x6f2b_ffd0,
    },
    // 14 LoadSaved
    Override {
        index: 14,
        slot: 1,
        va: 0x6f2a_e030,
    },
    Override {
        index: 14,
        slot: 3,
        va: 0x6f2d_1d80,
    },
    Override {
        index: 14,
        slot: 21,
        va: 0x6f2d_7770,
    },
    Override {
        index: 14,
        slot: 30,
        va: 0x6f2d_7c30,
    },
    Override {
        index: 14,
        slot: 55,
        va: 0x6f2b_d290,
    },
    // 15 BattleNetMain
    Override {
        index: 15,
        slot: 1,
        va: 0x6f2a_db10,
    },
    Override {
        index: 15,
        slot: 3,
        va: 0x6f2d_0db0,
    },
    Override {
        index: 15,
        slot: 21,
        va: 0x6f2d_7580,
    },
    Override {
        index: 15,
        slot: 27,
        va: 0x6f2d_6fc0,
    },
    Override {
        index: 15,
        slot: 30,
        va: 0x6f2d_7be0,
    },
    Override {
        index: 15,
        slot: 55,
        va: 0x6f2b_9d60,
    },
    // 16 BattleNetChatroom
    Override {
        index: 16,
        slot: 1,
        va: 0x6f2a_d750,
    },
    Override {
        index: 16,
        slot: 3,
        va: 0x6f2d_0270,
    },
    Override {
        index: 16,
        slot: 27,
        va: 0x6f2d_6e00,
    },
    Override {
        index: 16,
        slot: 30,
        va: 0x6f2d_7b60,
    },
    Override {
        index: 16,
        slot: 55,
        va: 0x6f2b_85a0,
    },
    // 19 TeamSetup
    Override {
        index: 19,
        slot: 1,
        va: 0x6f28_b030,
    },
    Override {
        index: 19,
        slot: 3,
        va: 0x6f29_6bb0,
    },
    Override {
        index: 19,
        slot: 27,
        va: 0x6f29_75a0,
    },
    Override {
        index: 19,
        slot: 55,
        va: 0x6f29_10c0,
    },
    // 20 PlayerSlot
    Override {
        index: 20,
        slot: 1,
        va: 0x6f28_af40,
    },
    Override {
        index: 20,
        slot: 3,
        va: 0x6f29_6ae0,
    },
    Override {
        index: 20,
        slot: 27,
        va: 0x6f29_7560,
    },
    Override {
        index: 20,
        slot: 55,
        va: 0x6f29_0c90,
    },
    // 22 LoadingPlayerSlot
    Override {
        index: 22,
        slot: 1,
        va: 0x6f2a_e170,
    },
    Override {
        index: 22,
        slot: 3,
        va: 0x6f09_b470,
    },
    Override {
        index: 22,
        slot: 55,
        va: 0x6f2b_da00,
    },
];

/// 覆写面未投桥的 59/95 槽族四屏（E-0064 未决④，如实留开）。
pub const NON_57_FAMILY: [u8; 4] = [17, 18, 21, 23];

/// 槽30 入场 thunk 第四参 id 表（E-0064 事实③：主流形状
/// `FUN_6f2e9660(2,0,this,id); FUN_6f2e9660(2,1,0,0)`；id=入场提示/帮助资源索引面，
/// id→资源映射沿 E-0064 未决②留开）。
pub const ENTRY_IDS: [(u8, u32); 9] = [
    (3, 0x15), // OptionsMenu
    (6, 8),    // CustomCampaignMenu
    (14, 8),   // LoadSavedGameScreen
    (9, 9),    // LocalMultiplayerCreate
    (8, 0xc),  // LocalMultiplayerJoin
    (10, 6),   // LocalMultiplayerLoad
    (5, 2),    // Skirmish
    (11, 0xf), // GameChatroom
    (13, 9),   // ViewReplayScreen
];

/// 槽30 特化屏（非主流 id 形态，E-0064）：MainMenu=FUN_6f2c4c30→this+0x5d0 后
/// FUN_6f2e3a50；SinglePlayer=战役进度判定 FUN_6f214220+FUN_6f20d830 分流；
/// BattleNetMain/MainFrame=TOS/音乐面。
pub const ENTRY_SPECIALIZED: [u8; 3] = [2, 4, 15];

/// 槽21 取消/返回的切屏目标 N 表（E-0064 事实③：`FUN_6f33b500()` 点击音后
/// `FUN_6f2e4xx0(N)` 切屏族；N 即目标屏枚举）。只列单值屏；MainMenu 双值见
/// [`CANCEL_MAINMENU_DUAL`]；Loading 特例 0x201 且门 `this+0x168==1`、ScoreScreen
/// 兼 0x200/0x201、CampaignMenu 摘要未单列 N——均不列，沿 E-0064 未决留开。
pub const CANCEL_TARGETS: [(u8, u32); 7] = [
    (4, 2),  // SinglePlayerMenu
    (9, 8),  // LMCreate
    (8, 2),  // LMJoin
    (10, 8), // LMLoad
    (13, 4), // ViewReplay
    (14, 4), // LoadSaved
    (6, 4),  // CustomCampaign
];

/// MainMenu 槽21 的双目标（E-0064：N=3/4，realm 态另走 relaunch FUN_6f2ce350 分流）。
pub const CANCEL_MAINMENU_DUAL: [u32; 2] = [3, 4];

/// 槽55 FDF 装载槽逐屏锚（E-0064 事实④：公共头 FUN_6f09c700 + 按钮名查找族
/// `FUN_6f2922d0(name,idx)`/`FUN_6f2c3590(name,id)` 把 FrameDef 子帧句柄写进
/// this+0x1xx..0x3xx 逐屏字段）。按钮名按摘要原文；`None` = 无槽55 覆写或未投桥。
pub struct FdfLoad {
    /// 屏幕枚举。
    pub index: u8,
    /// 槽55 覆写函数 VA（= [`OVERRIDES`] 槽 55 行的同一函数，交叉锚）。
    pub va: u32,
    /// 按钮名/批名（FrameDef 子帧名，逐屏字段↔FDF AST 全量对表沿 E-0064 未决③留开）。
    pub buttons: &'static [&'static str],
}

/// E-0064 事实④逐屏表（无覆写/未投桥的屏不列：Title 无覆写、TeamColorMenu 未投桥、
/// Loading 6KB 大体按钮名单未细读沿未决⑤）。
pub const FDF_LOADS: [FdfLoad; 15] = [
    FdfLoad {
        index: 2,
        va: 0x6f2b_e270,
        buttons: &[
            "SinglePlayerButton",
            "BattleNetButton",
            "OptionsButton",
            "CreditsButton",
            "ExitButton",
            "LocalAreaNetworkButton",
            "MainMenuLogo",
            "RealmSelectOK",
            "RealmSelectCancelButton",
        ],
    },
    FdfLoad {
        index: 3,
        va: 0x6f29_02c0,
        buttons: &["Gameplay", "Video", "Sound", "OK", "CancelButton"],
    },
    FdfLoad {
        index: 4,
        va: 0x6f2b_f6c0,
        buttons: &[
            "Campaign",
            "Skirmish",
            "LoadSaved",
            "ViewReplay",
            "CustomCampaign",
            "SelectProfile",
            "AddProfile",
            "DeleteProfile",
            "CancelButton",
        ],
    },
    FdfLoad {
        index: 5,
        va: 0x6f2b_fcd0,
        buttons: &["PlayGame", "Cancel", "MapInfo", "AdvancedOptionsButton"],
    },
    FdfLoad {
        index: 6,
        va: 0x6f2b_ca60,
        buttons: &["OK", "CancelButton"],
    },
    FdfLoad {
        index: 7,
        va: 0x6f2b_c760,
        buttons: &["BackButton", "MainMenuLogo"],
    },
    FdfLoad {
        index: 8,
        va: 0x6f2b_dd90,
        buttons: &["Create", "Join", "Load", "CancelButton"],
    },
    FdfLoad {
        index: 9,
        va: 0x6f2b_da90,
        // E-0243 待编排回填收口：四名=槽55 helper 查名实名（"Play(推定)"
        // 勘正=PlayButton@0x6f984fb0 汇编直证；MapInfo/AdvancedOptions 同
        // helper 查名面实名 MapInfoButton/AdvancedOptionsButton）。
        buttons: &[
            "PlayButton",
            "MapInfoButton",
            "AdvancedOptionsButton",
            "CancelButton",
        ],
    },
    FdfLoad {
        index: 10,
        va: 0x6f2b_e0e0,
        buttons: &["OK", "CancelButton"],
    },
    FdfLoad {
        index: 11,
        va: 0x6f2b_cd60,
        buttons: &["Cancel", "StartGameButton"],
    },
    FdfLoad {
        index: 12,
        va: 0x6f2b_ed30,
        buttons: &[
            "ScoreScreenTabButton%d",
            "ScoreScreen4ColumnButton%d",
            "ScoreScreen5ColumnButton%d",
        ],
    },
    FdfLoad {
        index: 13,
        va: 0x6f2b_ffd0,
        buttons: &["OK", "CancelButton"],
    },
    FdfLoad {
        index: 14,
        va: 0x6f2b_d290,
        buttons: &["OK", "CancelButton"],
    },
    FdfLoad {
        index: 15,
        va: 0x6f2b_9d60,
        buttons: &[
            "TOS",
            "NewAccount",
            "ChangePassword",
            "ChangeEmail",
            "Logon",
            "Agree",
            "Disagree",
            "OK",
            "CancelButton",
        ],
    },
    FdfLoad {
        index: 16,
        va: 0x6f2b_85a0,
        buttons: &[],
    },
];

/// Title 纯代码屏无 FDF 装载（无槽55 覆写）。LMCreate Play 推定已按
/// E-0243 勘正为实名 PlayButton（上表行内注记；推定常量退役）。

/// 按屏枚举取该屏全部覆写（枚举序）。
pub fn overrides_for(index: u8) -> impl Iterator<Item = &'static Override> {
    OVERRIDES.iter().filter(move |o| o.index == index)
}

/// 按屏枚举与槽号取覆写地址。
pub fn override_va(index: u8, slot: u8) -> Option<u32> {
    OVERRIDES
        .iter()
        .find(|o| o.index == index && o.slot == slot)
        .map(|o| o.va)
}
