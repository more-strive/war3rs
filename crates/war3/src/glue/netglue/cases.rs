//! 第十三面（GS/TGS slot3 case 槽语义表）与 E-0200 全谱 RTTI 名表。

// ---------------------------------------------------------------------------
// 第十三面：两屏 slot3 case→分发体逐语义落名（E-0109 事实⑥×e0109-keybodies
// 逐槽体消费，2026-11-12 消费窗线三③）+ E-0200 全谱 RTTI 名表。
//
// case 号域按 E-0109 事实⑥ 原样承载（GS case0..4 有显式 case→VA 记录；case5..9
// 记录为施加域带、逐 case↔体分配未录=E-0109 未决④沿留，按 vtable 槽序 VA 键
// 承载；TGS case0..3 槽序公式 +0x18+4k 全录）。E-0109 事实⑥ 记录歧义
// （case4=0x6f284140=+0x2c 槽 vs +4k 公式应落 +0x28 槽 0x6f284300）按原样
// 记录，不做改判。
// ---------------------------------------------------------------------------

/// 一路 case 槽的落名行（case 号=None 表「无 case 号记录」（VA 级承载））。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CaseSlot {
    /// 分发 case 号（E-0109 事实⑥ 显式记录处；None=未录）。
    pub case_id: Option<u32>,
    /// vtable 槽内 VA（分发尾跳目标）。
    pub slot_va: u32,
    /// 语义名（逐槽体消费转录；e0109-keybodies.txt 体集在库）。
    pub name: &'static str,
}

const fn slot(c: Option<u32>, va: u32, name: &'static str) -> CaseSlot {
    CaseSlot {
        case_id: c,
        slot_va: va,
        name,
    }
}

/// GS slot3（FUN_6f2843d0）case 槽表（vtable 槽 6..15 = +0x18..+0x3c）。
///
/// 语义转录自 `evidence/summaries/e0109-keybodies.txt`（raw
/// out-20261111065749-e109c-netcore-s6wt.json 在库）逐槽体：
/// case0..4=E-0109 事实⑥ 显式记录；+0x28 槽（0x6f284300）=DistFile 进度批量
/// 施加体（无 case 号记录=事实⑥ off-by-one 张力的本体）；末四槽=施加包装族。
pub const GS_CASE_SLOTS: [CaseSlot; 10] = [
    slot(Some(0), 0x6f28_4d80, "读槽表→fire ChangeGameSetup(flag=1)"),
    slot(Some(1), 0x6f28_51d0, "槽 byte 匹配（9B stride 反查）→fire(flag=0)"),
    slot(
        Some(2),
        0x6f28_53a0,
        "会话门 FUN_6f30e890→FUN_6f285d70 RemovePlayer 施加（实参=event+0x18）",
    ),
    slot(Some(3), 0x6f28_4350, "DistFileComplete fire"),
    slot(
        None,
        0x6f28_4300,
        "DistFile 进度批量施加（+0x1c 计数/+0x20 数组逆序遍历→FUN_6f281d40 槽查→FUN_6f286ec0 进度写；无 case 号记录=事实⑥ off-by-one 张力本体）",
    ),
    slot(
        Some(4),
        0x6f28_4140,
        "DistFile 完成处理+DistFileAuth 条件 fire（E-0109 记录 case4 落本 +0x2c 槽——+4k 公式应落 +0x28 槽，记录歧义原样保留）",
    ),
    slot(
        None,
        0x6f28_5530,
        "team 施加包装（FUN_6f30de80→FUN_6f281d40 槽查→FUN_6f286670；实参=event+0x18）",
    ),
    slot(
        None,
        0x6f28_5430,
        "color 施加包装（→FUN_6f286030(槽,color,1) 反查表联动）",
    ),
    slot(None, 0x6f28_54b0, "race mask 施加包装（→FUN_6f286260）"),
    slot(None, 0x6f28_5470, "handicap 施加包装（→FUN_6f286190 [50,100] 门）"),
];

/// TGS slot3（FUN_6f284470）case 槽表（4 路 case0..3 → +0x18..+0x24；
/// 分发体 e0109-keybodies 全文在库：case k → vt+0x18+4k 尾跳、default 返 0）。
pub const TGS_CASE_SLOTS: [CaseSlot; 4] = [
    slot(
        Some(0),
        0x6f28_4ea0,
        "槽数==[0x15] 门→转换→fire ChangeGameSetup@TGS(flag=1)（E-0109 事实⑥）",
    ),
    slot(
        Some(1),
        0x6f28_52f0,
        "会话门 FUN_6f30e890→FUN_6f2802e0→FUN_6f280210(实参=event+0x14) 双门，失败支 FUN_6f83fcd0",
    ),
    slot(
        Some(2),
        0x6f28_53d0,
        "会话门→FUN_6f285e20 RemovePlayer@TGS 施加（实参=event+0x18）",
    ),
    slot(
        Some(3),
        0x6f28_54f0,
        "racePref@TGS 施加包装（FUN_6f30de80→FUN_6f281d80→FUN_6f2863a0）",
    ),
];

/// 按分发 case 号查 GS 槽行（无 case 号记录的槽返回 None）。
pub fn gs_case_slot(case_id: u32) -> Option<&'static CaseSlot> {
    GS_CASE_SLOTS.iter().find(|s| s.case_id == Some(case_id))
}

/// 按分发 case 号查 TGS 槽行。
pub fn tgs_case_slot(case_id: u32) -> Option<&'static CaseSlot> {
    TGS_CASE_SLOTS.iter().find(|s| s.case_id == Some(case_id))
}

// ---------------------------------------------------------------------------
// E-0200 全谱 RTTI 名表（零桥确定性清单；摘要 e0199-tu-struct.txt 三段原样）。
// CNetMessageGlue* 六类已入 [`TOP_CLASSES`]（E-0109 面），此处补 Game 侧三类
// 与 CNetCommand/CNetEvent 两域全谱名；RTTI 名=类名（TD 名串去前缀）。
// ---------------------------------------------------------------------------

/// CNetMessage 族 9 类（E-0200 事实①；Game 侧三类构造 0x6f302020/0x6f302060
/// ——E-0109 事实⑫第二消息族，对局内消费归 matrix §3 线）。
pub const NET_MESSAGE_RTTI_NAMES: [&str; 9] = [
    "CNetMessageBase",
    "CNetMessageGameBase",
    "CNetMessageGameChat",
    "CNetMessageGlueBase",
    "CNetMessageGlueChat",
    "CNetMessageGluePlayerSelectColor",
    "CNetMessageGluePlayerSelectHandicap",
    "CNetMessageGluePlayerSelectRacePref",
    "CNetMessageGluePlayerSelectTeam",
];

/// Game 侧消息类构造对（E-0109 事实⑫：0xb0000|subtype 模板第二族）。
pub const NET_MESSAGE_GAME_CTORS: [(u32, &str); 2] = [
    (0x6f30_2020, "CNetMessageGameBase"),
    (0x6f30_2060, "CNetMessageGameChat"),
];

/// CNetCommand 族 77 类全谱（E-0200 事实②；对局内命令全集实名——命令泵
/// FUN_6f3086a0 消费域，E-0178/E-0197 面）。序=摘要原序（字典序）。
pub const NET_COMMAND_RTTI_NAMES: [&str; 77] = [
    "CNetCommandAllyPing",
    "CNetCommandArrowKey",
    "CNetCommandBase",
    "CNetCommandCheatBase",
    "CNetCommandCheatCooldown",
    "CNetCommandCheatCritter",
    "CNetCommandCheatDefeat",
    "CNetCommandCheatFastBuild",
    "CNetCommandCheatFastDeath",
    "CNetCommandCheatFood",
    "CNetCommandCheatGod",
    "CNetCommandCheatGold",
    "CNetCommandCheatLumber",
    "CNetCommandCheatMana",
    "CNetCommandCheatNoDefeat",
    "CNetCommandCheatNoVictory",
    "CNetCommandCheatQuantityBase",
    "CNetCommandCheatResearch",
    "CNetCommandCheatResources",
    "CNetCommandCheatSetTOD",
    "CNetCommandCheatShowMap",
    "CNetCommandCheatTechTree",
    "CNetCommandCheatUpgrade",
    "CNetCommandCheatVictory",
    "CNetCommandDialogButtonClick",
    "CNetCommandDialogClick",
    "CNetCommandGameSpeed",
    "CNetCommandGameSpeedDecrement",
    "CNetCommandGameSpeedIncrement",
    "CNetCommandPause",
    "CNetCommandPlayerChatMatch",
    "CNetCommandPlayerEndCinematic",
    "CNetCommandReplayBase",
    "CNetCommandReplayDataCompressed",
    "CNetCommandReplayDataDone",
    "CNetCommandReplayDataUncompressed",
    "CNetCommandReplayViewSpeedDecrement",
    "CNetCommandReplayViewSpeedIncrement",
    "CNetCommandResumeTriggerExec",
    "CNetCommandReviveCancel",
    "CNetCommandSave",
    "CNetCommandSaveDone",
    "CNetCommandSelectableSelectionModify",
    "CNetCommandShowSkill",
    "CNetCommandShowSubmenu",
    "CNetCommandSyncCacheBase",
    "CNetCommandSyncClearBoolean",
    "CNetCommandSyncClearInteger",
    "CNetCommandSyncClearReal",
    "CNetCommandSyncClearString",
    "CNetCommandSyncClearUnit",
    "CNetCommandSyncStoreBoolean",
    "CNetCommandSyncStoreInteger",
    "CNetCommandSyncStoreReal",
    "CNetCommandSyncStoreString",
    "CNetCommandSyncStoreUnit",
    "CNetCommandTeamBase",
    "CNetCommandTeamChangeAlliance",
    "CNetCommandTeamTradeResources",
    "CNetCommandTrackableHit",
    "CNetCommandTrackableTrack",
    "CNetCommandTrainCancel",
    "CNetCommandTriggerSyncReady",
    "CNetCommandUnitBase",
    "CNetCommandUnitDefineControlGroup",
    "CNetCommandUnitOrderBasic",
    "CNetCommandUnitOrderTargetImage2",
    "CNetCommandUnitOrderTargetImage",
    "CNetCommandUnitOrderTargetImageFogged2",
    "CNetCommandUnitOrderTargetImageFogged",
    "CNetCommandUnitOrderTargetPoint",
    "CNetCommandUnitRefreshSubGroup",
    "CNetCommandUnitSelectControlGroup",
    "CNetCommandUnitSelectSubGroup",
    "CNetCommandUnitSelectionEvent",
    "CNetCommandUnitSelectionModify",
    "CNetCommandUnpause",
];

/// CNetEvent 族 51 类全谱（E-0200 事实②；bnet 状态机事件域——E-0109 未决
/// 「bnet 状态机 case 0xb」事件域全谱；case→事件分发体语义=P2/P3 沿留）。
/// 序=摘要原序（字典序）。
pub const NET_EVENT_RTTI_NAMES: [&str; 51] = [
    "CNetEventAnonGameFind",
    "CNetEventAnonGameJoin",
    "CNetEventAsyncIdleTick",
    "CNetEventBase",
    "CNetEventConnect",
    "CNetEventDisconnect",
    "CNetEventDistFileComplete",
    "CNetEventDistFileProgress",
    "CNetEventDistFileStart",
    "CNetEventGameAd",
    "CNetEventGameClose",
    "CNetEventGameCreate",
    "CNetEventGameFind",
    "CNetEventGameJoin",
    "CNetEventGameLeave",
    "CNetEventGameListAdd",
    "CNetEventGameListDelete",
    "CNetEventGameListError",
    "CNetEventGameListStart",
    "CNetEventGameListStop",
    "CNetEventGameListUpdate",
    "CNetEventGameReady",
    "CNetEventGameResume",
    "CNetEventGameSetup",
    "CNetEventGameStart",
    "CNetEventGameSuspend",
    "CNetEventGameTick",
    "CNetEventIdleTick",
    "CNetEventOfficialPlayers",
    "CNetEventPlayerJoin",
    "CNetEventPlayerLeave",
    "CNetEventPlayerReady",
    "CNetEventPlayerResume",
    "CNetEventPlayerUpdate",
    "CNetEventRouterHandoffDone",
    "CNetEventRouterHandoffSearching",
    "CNetEventRouterHandoffSyncing",
    "CNetEventRouterResponsive",
    "CNetEventRouterUnresponsive",
    "CNetEventSaveComplete",
    "CNetEventSetTurnsLatency",
    "CNetEventTeamGameAd",
    "CNetEventTeamGameListAdd",
    "CNetEventTeamGameListDelete",
    "CNetEventTeamGameListStart",
    "CNetEventTeamGameListStop",
    "CNetEventTeamGameListUpdate",
    "CNetEventTeamInfo",
    "CNetEventTrigger",
    "CNetEventTrustedDesync",
    "CNetEventTrustedResult",
];

/// 按前缀统计 CNetCommand 族分组（机械口径=表名 `CNetCommand<族>` 前缀计数，
/// 含 *Base 基类行；与 E-0200 事实② 快照分族口径〔通常不含 Base〕差即 Base 行，
/// 本函数不做增删，逐族数以本表机械计数为准）。
pub fn net_command_family_counts() -> [(&'static str, usize); 7] {
    [
        ("Cheat", 21),
        ("Sync", 11),
        ("Unit", 13),
        ("Replay", 6),
        ("Team", 3),
        ("Dialog", 2),
        ("GameSpeed", 3),
    ]
}
