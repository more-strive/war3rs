//! 24 屏 vtable 主表 RTTI 定名 + 内嵌/多基次表（E-0064，探针
//! `evidence/summaries/e0064-screen-vtables.txt`）。
//!
//! 主表由 ctor 体内 `C7 /0` 位移感知直扫取候选 → 各自表尾 RTTI 类名链（E-0031 同构）
//! → 主表=类名与 E-0020 类归属匹配者。族分布：**57 槽 ×20（CFrame 直系）+ 59 槽 ×3
//! （QuickReplay 对话框对 + MinimapImage）+ 95 槽 ×1（TeamColorMenu=CListBoxWar3 系）**。
//!
//! 次表两形态：`@disp 0x0` = 内嵌成员对象（单继承首子对象）；`@disp 0xb4` = 多基次表
//! （九槽族，RTTI 多无 COL）。RTTI 为 `None` 的行 = 探针表尾无类名链（如实保留，不猜）。

/// 一屏的主 vtable 定名（E-0064 事实①全表）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ScreenVtable {
    /// 屏幕枚举。
    pub index: u8,
    /// RTTI 定名类名（表尾 COL 链剥出的 `.?AVCXxx@@` 解码名）。
    pub class: &'static str,
    /// 主 vtable VA。
    pub vtable_va: u32,
    /// 槽位数（57/59/95 三族）。
    pub slot_count: u32,
    /// RTTI 原始修饰名（`.?AV…@@`）。
    pub rtti: &'static str,
}

/// E-0064 主表：24 屏（枚举序）。
pub const SCREEN_VTABLES: [ScreenVtable; 24] = [
    ScreenVtable {
        index: 0,
        class: "CTitle",
        vtable_va: 0x6f98_3414,
        slot_count: 57,
        rtti: ".?AVCTitle@@",
    },
    ScreenVtable {
        index: 1,
        class: "CLoading",
        vtable_va: 0x6f98_36d0,
        slot_count: 57,
        rtti: ".?AVCLoading@@",
    },
    ScreenVtable {
        index: 2,
        class: "CMainMenu",
        vtable_va: 0x6f98_3c90,
        slot_count: 57,
        rtti: ".?AVCMainMenu@@",
    },
    ScreenVtable {
        index: 3,
        class: "COptionsMenu",
        vtable_va: 0x6f97_92ac,
        slot_count: 57,
        rtti: ".?AVCOptionsMenu@@",
    },
    ScreenVtable {
        index: 4,
        class: "CSinglePlayerMenu",
        vtable_va: 0x6f98_3df4,
        slot_count: 57,
        rtti: ".?AVCSinglePlayerMenu@@",
    },
    ScreenVtable {
        index: 5,
        class: "CSkirmish",
        vtable_va: 0x6f98_43a4,
        slot_count: 57,
        rtti: ".?AVCSkirmish@@",
    },
    ScreenVtable {
        index: 6,
        class: "CCustomCampaignMenu",
        vtable_va: 0x6f98_40d4,
        slot_count: 57,
        rtti: ".?AVCCustomCampaignMenu@@",
    },
    ScreenVtable {
        index: 7,
        class: "CCampaignMenu",
        vtable_va: 0x6f98_2ca0,
        slot_count: 57,
        rtti: ".?AVCCampaignMenu@@",
    },
    ScreenVtable {
        index: 8,
        class: "CLocalMultiplayerJoin",
        vtable_va: 0x6f98_450c,
        slot_count: 57,
        rtti: ".?AVCLocalMultiplayerJoin@@",
    },
    ScreenVtable {
        index: 9,
        class: "CLocalMultiplayerCreate",
        vtable_va: 0x6f98_4674,
        slot_count: 57,
        rtti: ".?AVCLocalMultiplayerCreate@@",
    },
    ScreenVtable {
        index: 10,
        class: "CLocalMultiplayerLoad",
        vtable_va: 0x6f98_47e0,
        slot_count: 57,
        rtti: ".?AVCLocalMultiplayerLoad@@",
    },
    ScreenVtable {
        index: 11,
        class: "CGameChatroom",
        vtable_va: 0x6f98_2f7c,
        slot_count: 57,
        rtti: ".?AVCGameChatroom@@",
    },
    ScreenVtable {
        index: 12,
        class: "CScoreScreen",
        vtable_va: 0x6f98_4aac,
        slot_count: 57,
        rtti: ".?AVCScoreScreen@@",
    },
    ScreenVtable {
        index: 13,
        class: "CViewReplayScreen",
        vtable_va: 0x6f98_3f58,
        slot_count: 57,
        rtti: ".?AVCViewReplayScreen@@",
    },
    ScreenVtable {
        index: 14,
        class: "CLoadSavedGameScreen",
        vtable_va: 0x6f98_423c,
        slot_count: 57,
        rtti: ".?AVCLoadSavedGameScreen@@",
    },
    ScreenVtable {
        index: 15,
        class: "CBattleNetMain",
        vtable_va: 0x6f98_09e4,
        slot_count: 57,
        rtti: ".?AVCBattleNetMain@@",
    },
    ScreenVtable {
        index: 16,
        class: "CBattleNetChatroom",
        vtable_va: 0x6f97_d1a0,
        slot_count: 57,
        rtti: ".?AVCBattleNetChatroom@@",
    },
    ScreenVtable {
        index: 17,
        class: "CQuickReplayDialog",
        vtable_va: 0x6f98_3a60,
        slot_count: 59,
        rtti: ".?AVCQuickReplayDialog@@",
    },
    ScreenVtable {
        index: 18,
        class: "CQuickReplayConfirmDialog",
        vtable_va: 0x6f98_3b78,
        slot_count: 59,
        rtti: ".?AVCQuickReplayConfirmDialog@@",
    },
    ScreenVtable {
        index: 19,
        class: "CTeamSetup",
        vtable_va: 0x6f97_9e74,
        slot_count: 57,
        rtti: ".?AVCTeamSetup@@",
    },
    ScreenVtable {
        index: 20,
        class: "CPlayerSlot",
        vtable_va: 0x6f97_9b94,
        slot_count: 57,
        rtti: ".?AVCPlayerSlot@@",
    },
    ScreenVtable {
        index: 21,
        class: "CTeamColorMenu",
        vtable_va: 0x6f97_989c,
        slot_count: 95,
        rtti: ".?AVCTeamColorMenu@@",
    },
    ScreenVtable {
        index: 22,
        class: "CLoadingPlayerSlot",
        vtable_va: 0x6f98_3570,
        slot_count: 57,
        rtti: ".?AVCLoadingPlayerSlot@@",
    },
    ScreenVtable {
        index: 23,
        class: "CMinimapImage",
        vtable_va: 0x6f98_32a8,
        slot_count: 59,
        rtti: ".?AVCMinimapImage@@",
    },
];

/// 次表位移语义（E-0064）。
pub const DISP_EMBEDDED: u32 = 0x0;
pub const DISP_MULTIBASE: u32 = 0xb4;

/// ctor 直扫副产品的一条内嵌/次表（E-0064 结构表全量逐行）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EmbeddedVtable {
    /// 所属屏枚举（引用该表的 ctor 之屏）。
    pub owner: u8,
    /// 表 VA。
    pub vtable_va: u32,
    /// 构造体内写表位移（`0x0`=内嵌成员、`0xb4`=多基次表）。
    pub disp: u32,
    /// 槽位数。
    pub slot_count: u32,
    /// 表尾 RTTI 类名；`None` = 无类名链（探针输出 `?`，如实保留）。
    pub rtti: Option<&'static str>,
}

/// E-0064 次表全量（结构表逐行转录；同一 vtable 可被多屏 ctor 引用——如 CLoading
/// 同时被 1/14 引用——各引用行独立保留）。
pub const EMBEDDED_VTABLES: [EmbeddedVtable; 44] = [
    EmbeddedVtable {
        owner: 0,
        vtable_va: 0x6f98_34fc,
        disp: DISP_MULTIBASE,
        slot_count: 9,
        rtti: None,
    },
    EmbeddedVtable {
        owner: 1,
        vtable_va: 0x6f98_37b8,
        disp: DISP_MULTIBASE,
        slot_count: 9,
        rtti: Some("CBattleNetConnectDialog"),
    },
    EmbeddedVtable {
        owner: 2,
        vtable_va: 0x6f98_3d78,
        disp: DISP_MULTIBASE,
        slot_count: 9,
        rtti: None,
    },
    EmbeddedVtable {
        owner: 3,
        vtable_va: 0x6f97_9394,
        disp: DISP_MULTIBASE,
        slot_count: 9,
        rtti: None,
    },
    EmbeddedVtable {
        owner: 4,
        vtable_va: 0x6f98_3edc,
        disp: DISP_MULTIBASE,
        slot_count: 9,
        rtti: None,
    },
    EmbeddedVtable {
        owner: 5,
        vtable_va: 0x6f98_448c,
        disp: DISP_MULTIBASE,
        slot_count: 9,
        rtti: None,
    },
    EmbeddedVtable {
        owner: 6,
        vtable_va: 0x6f98_0230,
        disp: DISP_EMBEDDED,
        slot_count: 2,
        rtti: Some("CBattleNetCustomJoinPanel"),
    },
    EmbeddedVtable {
        owner: 6,
        vtable_va: 0x6f98_41bc,
        disp: DISP_MULTIBASE,
        slot_count: 9,
        rtti: None,
    },
    EmbeddedVtable {
        owner: 7,
        vtable_va: 0x6f98_2d88,
        disp: DISP_MULTIBASE,
        slot_count: 9,
        rtti: None,
    },
    EmbeddedVtable {
        owner: 8,
        vtable_va: 0x6f98_45f4,
        disp: DISP_MULTIBASE,
        slot_count: 9,
        rtti: None,
    },
    EmbeddedVtable {
        owner: 8,
        vtable_va: 0x6f98_47e0,
        disp: DISP_EMBEDDED,
        slot_count: 57,
        rtti: Some("CLocalMultiplayerLoad"),
    },
    EmbeddedVtable {
        owner: 8,
        vtable_va: 0x6f98_48c8,
        disp: DISP_MULTIBASE,
        slot_count: 9,
        rtti: None,
    },
    EmbeddedVtable {
        owner: 9,
        vtable_va: 0x6f98_475c,
        disp: DISP_MULTIBASE,
        slot_count: 9,
        rtti: None,
    },
    EmbeddedVtable {
        owner: 10,
        vtable_va: 0x6f98_48c8,
        disp: DISP_MULTIBASE,
        slot_count: 9,
        rtti: None,
    },
    EmbeddedVtable {
        owner: 11,
        vtable_va: 0x6f98_3064,
        disp: DISP_MULTIBASE,
        slot_count: 9,
        rtti: None,
    },
    EmbeddedVtable {
        owner: 11,
        vtable_va: 0x6f98_4500,
        disp: DISP_EMBEDDED,
        slot_count: 2,
        rtti: Some("CLocalMultiplayerJoin"),
    },
    EmbeddedVtable {
        owner: 12,
        vtable_va: 0x6f98_4b94,
        disp: DISP_MULTIBASE,
        slot_count: 9,
        rtti: Some("CModelCinematic"),
    },
    EmbeddedVtable {
        owner: 13,
        vtable_va: 0x6f98_4040,
        disp: DISP_MULTIBASE,
        slot_count: 9,
        rtti: None,
    },
    EmbeddedVtable {
        owner: 14,
        vtable_va: 0x6f98_36d0,
        disp: DISP_EMBEDDED,
        slot_count: 57,
        rtti: Some("CLoading"),
    },
    EmbeddedVtable {
        owner: 14,
        vtable_va: 0x6f98_37b8,
        disp: DISP_MULTIBASE,
        slot_count: 9,
        rtti: Some("CBattleNetConnectDialog"),
    },
    EmbeddedVtable {
        owner: 14,
        vtable_va: 0x6f98_4324,
        disp: DISP_MULTIBASE,
        slot_count: 9,
        rtti: None,
    },
    EmbeddedVtable {
        owner: 15,
        vtable_va: 0x6f98_0acc,
        disp: DISP_MULTIBASE,
        slot_count: 9,
        rtti: None,
    },
    EmbeddedVtable {
        owner: 16,
        vtable_va: 0x6f97_d288,
        disp: DISP_MULTIBASE,
        slot_count: 9,
        rtti: None,
    },
    EmbeddedVtable {
        owner: 17,
        vtable_va: 0x6f98_3b50,
        disp: DISP_MULTIBASE,
        slot_count: 9,
        rtti: Some("CQuickReplayConfirmDialog"),
    },
    EmbeddedVtable {
        owner: 17,
        vtable_va: 0x6f98_494c,
        disp: DISP_EMBEDDED,
        slot_count: 57,
        rtti: Some("CSaveReplayPanel"),
    },
    EmbeddedVtable {
        owner: 17,
        vtable_va: 0x6f98_4a34,
        disp: DISP_MULTIBASE,
        slot_count: 9,
        rtti: None,
    },
    EmbeddedVtable {
        owner: 17,
        vtable_va: 0x6f98_4aac,
        disp: DISP_EMBEDDED,
        slot_count: 57,
        rtti: Some("CScoreScreen"),
    },
    EmbeddedVtable {
        owner: 18,
        vtable_va: 0x6f98_3a60,
        disp: DISP_EMBEDDED,
        slot_count: 59,
        rtti: Some("CQuickReplayDialog"),
    },
    EmbeddedVtable {
        owner: 18,
        vtable_va: 0x6f98_3b50,
        disp: DISP_MULTIBASE,
        slot_count: 9,
        rtti: Some("CQuickReplayConfirmDialog"),
    },
    EmbeddedVtable {
        owner: 18,
        vtable_va: 0x6f98_3c68,
        disp: DISP_MULTIBASE,
        slot_count: 9,
        rtti: Some("CMainMenu"),
    },
    EmbeddedVtable {
        owner: 18,
        vtable_va: 0x6f98_494c,
        disp: DISP_EMBEDDED,
        slot_count: 57,
        rtti: Some("CSaveReplayPanel"),
    },
    EmbeddedVtable {
        owner: 19,
        vtable_va: 0x6f97_9f5c,
        disp: DISP_MULTIBASE,
        slot_count: 9,
        rtti: None,
    },
    EmbeddedVtable {
        owner: 19,
        vtable_va: 0x6f97_9fbc,
        disp: DISP_EMBEDDED,
        slot_count: 68,
        rtti: Some("CTimerTextFrame"),
    },
    EmbeddedVtable {
        owner: 19,
        vtable_va: 0x6f97_a0d0,
        disp: DISP_MULTIBASE,
        slot_count: 9,
        rtti: None,
    },
    EmbeddedVtable {
        owner: 20,
        vtable_va: 0x6f97_7278,
        disp: DISP_EMBEDDED,
        slot_count: 69,
        rtti: Some("CSlashChatBox"),
    },
    EmbeddedVtable {
        owner: 20,
        vtable_va: 0x6f97_7390,
        disp: DISP_MULTIBASE,
        slot_count: 9,
        rtti: Some("CGlueToolTipWar3"),
    },
    EmbeddedVtable {
        owner: 20,
        vtable_va: 0x6f97_9c7c,
        disp: DISP_MULTIBASE,
        slot_count: 9,
        rtti: None,
    },
    EmbeddedVtable {
        owner: 21,
        vtable_va: 0x6f97_9a1c,
        disp: DISP_MULTIBASE,
        slot_count: 9,
        rtti: Some("CTeamColorItem"),
    },
    EmbeddedVtable {
        owner: 21,
        vtable_va: 0x6f97_9e74,
        disp: DISP_EMBEDDED,
        slot_count: 57,
        rtti: Some("CTeamSetup"),
    },
    EmbeddedVtable {
        owner: 21,
        vtable_va: 0x6f97_9f5c,
        disp: DISP_MULTIBASE,
        slot_count: 9,
        rtti: None,
    },
    EmbeddedVtable {
        owner: 22,
        vtable_va: 0x6f98_3658,
        disp: DISP_MULTIBASE,
        slot_count: 9,
        rtti: None,
    },
    EmbeddedVtable {
        owner: 22,
        vtable_va: 0x6f98_4674,
        disp: DISP_EMBEDDED,
        slot_count: 57,
        rtti: Some("CLocalMultiplayerCreate"),
    },
    EmbeddedVtable {
        owner: 22,
        vtable_va: 0x6f98_475c,
        disp: DISP_MULTIBASE,
        slot_count: 9,
        rtti: None,
    },
    EmbeddedVtable {
        owner: 23,
        vtable_va: 0x6f98_3398,
        disp: DISP_MULTIBASE,
        slot_count: 9,
        rtti: None,
    },
];

/// 按枚举取主表。
pub fn screen_vtable(index: usize) -> Option<&'static ScreenVtable> {
    SCREEN_VTABLES.get(index)
}

/// 按枚举列次表（构造序）。
pub fn embedded_for(owner: u8) -> impl Iterator<Item = &'static EmbeddedVtable> {
    EMBEDDED_VTABLES.iter().filter(move |e| e.owner == owner)
}

/// 槽位数族名（E-0064：57=CFrame 直系、59=QuickReplay 对+Minimap、95=CListBoxWar3 系）。
pub fn family_name(slot_count: u32) -> Option<&'static str> {
    match slot_count {
        57 => Some("CFrame 直系"),
        59 => Some("QuickReplay 对话框对 + MinimapImage"),
        95 => Some("CListBoxWar3 系"),
        _ => None,
    }
}
