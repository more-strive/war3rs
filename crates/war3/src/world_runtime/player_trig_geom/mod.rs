//! E-0327 玩家（22/24）＋ 触发器/条件/事件（32）＋ 组/点/矩形/区域（25，含 2 名复用 E-0324 D5）
//! ＋ 计时器/时间（8）世界运行态契约与聚合根（2026-12-03 P2-W 纯消费写码窗）。
//!
//! 严格按 `docs/evidence/e0327.md`（P1–P5、对 E-0245 两处勘正、未决 U1–U4）与双摘要
//! `evidence/summaries/e0327-player-trig-geom-timer-{static,emu}.txt` 落码：
//! - [`player`]（**P1**）：障碍系数早退/钳位、出生点读写与强指、无符号税率与 `0x100` 锁门、
//!   种族偏好屏蔽 `0x40`、空安全盟友/敌对、25 臂 `GetPlayerScore`、12 槽独立计数
//!   `ForceEnumPlayersCounted`（勘 E-0245 #1）、迷雾掩蔽门（复用 E-0323）；
//! - [`trigger_event`]（**P2**）：`CTriggerWar3` 开关/计数/复位/WaitOnSleeps/条件动作卸载、
//!   `CDefeatCondition`（`'+dfc'`）、13 枚 `GetEvent*`/`GetTrigger*` 精确门控（含
//!   `GetEventDamage{,Source}` 无门控、`GetEventDetectingPlayer` 恒返 0 bug、聊天内部转发 `0x80260`）；
//! - [`coroutine`]（**P3**）：`TriggerSleepAction`、`TriggerSyncStart`、`TriggerSyncReady`
//!   （TLS 槽 5 帧 `+0x34/+0x38/+0x3c/+0x40` 与 `CNetCommand 0xa0063` 同步屏障，对齐 E-0324 D4）；
//! - [`geom_region`]（**P4**）：`FirstOfGroup`/`GroupClear`、`MoveLocation`/`DefineStartLocationLoc`/
//!   `GetLocationZ`、`GetRectCenter{X,Y}`、`SetRect*` 钳位折叠 vs `MoveRectTo*` 不钳位、
//!   `Region`（`'+rag'`，`/32 + floor` 与矩形 `max+1` 闭区间）、`SetBlightRect`（128 格对齐＋`0x20` 位）；
//! - [`timer_unit`]（**P5**）：`ResumeTimer`/`TimerGetRemaining`/`TimerGetTimeout`、
//!   `UnitApplyTimedLife`（7+1 族 4CC、`SUMMONED(4)`、人口退还防重退、`0xd01c4` 与到期致死）
//!   及 `UnitPauseTimedLife`、`SetUnitBlendTime`、`SetUnitTimeScale`、`SetUnitFacingTimed`。

pub mod blight_core;
pub mod coroutine;
pub mod geom_region;
pub mod player;
pub mod timer_unit;
pub mod trigger_event;

pub use blight_core::{
    align_blight_radius, blight_brush_6f473a70, blight_loc_write_6f472160, blight_slot_mask,
    BlightBrushCall, BlightLocWriteRecord, BlightTileCoreCall,
};
pub use coroutine::{CoroutineFrameState, JassCoroutineFrame, SyncBarrierRecord, CMD_SYNC_READY};
pub use geom_region::{
    align_blight_coord, align_blight_rect, clamp_and_fold_rect, move_rect_to, rect_center_x,
    rect_center_y, region_rect_cell_bounds, world_to_region_cell, BlightWriteRecord,
    GeomRegionStore, RegionRecord, FOURCC_REGION, PATHING_BIT_BLIGHT, REGION_HANDLE_BASE,
};
pub use player::{
    clamp_handicap, clamp_tax_rate_unsigned, div10_magic, force_enum_players_counted,
    is_race_pref_set, HandicapCallbackRecord, PlayerExtRecord, PlayerExtStore, PlayerScoreRecord,
    StartLocFlags, HANDICAP_EPS, HANDICAP_MAX, HANDICAP_MIN, MAP_LOCK_RESOURCE_TRADING,
    RACE_PREF_USER_SELECTABLE,
};
pub use timer_unit::{
    compute_facing_timed, resolve_timed_life_buff_id, BlendTimeLogEntry, FacingTimedAction,
    FacingTurnCommit, TimedLifeEvent, TimedLifeState, TimerArmRecord, TimerExtRecord,
    TimerUnitExtStore, UnitTimeFaceRecord, BLEND_EPS, BLEND_MAX, DEG2RAD, EPS_2E7,
    EVENT_TIMED_LIFE_EXPIRE, EVENT_TIMER_EXPIRE, FACING_GATE_IMM, FACING_TICK_STEP, FOURCC_BTLF,
    SPECIAL_TIMED_LIFE_4CCS, UNIT_TYPE_SUMMONED_BIT,
};
pub use trigger_event::{
    DefeatConditionRecord, EventContextExt, TriggerEventStore, TriggerExtRecord,
    DEFEAT_COND_HANDLE_BASE, EVT_BASE, EVT_GAME_STATE_LIMIT, EVT_GAME_VICTORY, EVT_PLAYER_CHAT_EXT,
    EVT_PLAYER_CHAT_INTERNAL, EVT_PLAYER_STATE_LIMIT, EVT_REGION_ENTER, EVT_REGION_LEAVE,
    EVT_TOURNAMENT_FINISH_NOW, EVT_UNIT_DETECTED, EVT_UNIT_STATE_LIMIT, EVT_UNIT_TARGET_IN_RANGE_0,
    EVT_UNIT_TARGET_IN_RANGE_1, FOURCC_DEFEAT_COND,
};

/// 静态探针摘要文件 SHA-256（`evidence/summaries/e0327-player-trig-geom-timer-static.txt`）。
pub const E0327_STATIC_SUMMARY_SHA256: &str =
    "3d8d62a57b1b8d9eeccc56b69c672bdd3b0b5292f11fb4e8fe6d3bf8f0bc4ab0";
/// 真字节执行探针摘要文件 SHA-256（`evidence/summaries/e0327-player-trig-geom-timer-emu.txt`）。
pub const E0327_EMU_SUMMARY_SHA256: &str =
    "5b7ccdea10ec7e9403d1d3841c7e4607b488a808266ffa6d136eb52d415b4512";

/// Q1 合并 89/87 名入口 VA SHA-1 锚（`e0327-player-trig-geom-timer-static.txt`）。
pub const ALL_89_VA_SHA1: &str = "7aff2e1f0b189f845ba44b7373e2b846af2b76db";
pub const ALL_87_VA_SHA1: &str = "7564f28d924ef1c865cc66e205c7a34c63a1a82a";
pub const PLAYER_GAP_24_VA_SHA1: &str = "4800a49c335fb505d4b7e66749af8b99334de059";
pub const PLAYER_GAP_22_VA_SHA1: &str = "3441abe627f416e371adafccd9f644e0521077b6";
pub const TRIG_GAP_32_VA_SHA1: &str = "7c14ee79f079613e82f09606eda1d9dcb67f86c7";
pub const GEOM_GAP_25_VA_SHA1: &str = "3b7d7bd7589d52c678585a2ff2ee230e26be5222";
pub const TIMER_GAP_8_VA_SHA1: &str = "6603c61676ba267c0f15c4eac6ec9087d6eae05d";

/// E-0327 四族归属标签。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum E0327Family {
    Player,
    TriggerEvent,
    GeomRegion,
    TimerUnit,
}

/// E-0327 89 名权威元数据条目。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct E0327NativeSpec {
    pub name: &'static str,
    pub fn_va: u32,
    pub family: E0327Family,
    pub in_common_j: bool,
    /// `true` 表示已由 `doodad_audio_natives.rs`（E-0324 D5）入桥，本桥交叉引用不重复遮蔽。
    pub delegated_to_e0324: bool,
}

/// E-0327 全部 89 名入口权威表（玩家 24 ＋ 触发器/条件/事件 32 ＋ 组/点/矩形/区域 25 ＋ 计时器/时间 8）。
pub const E0327_NATIVES: &[E0327NativeSpec] = &[
    // --- 玩家 (24；其中 2 名 TABLE_ONLY) ---
    E0327NativeSpec {
        name: "ForceEnumPlayersCounted",
        fn_va: 0x6f1e_0dc0,
        family: E0327Family::Player,
        in_common_j: true,
        delegated_to_e0324: false,
    },
    E0327NativeSpec {
        name: "ForcePlayerStartLocation",
        fn_va: 0x6f1e_0df0,
        family: E0327Family::Player,
        in_common_j: true,
        delegated_to_e0324: false,
    },
    E0327NativeSpec {
        name: "GetFilterPlayer",
        fn_va: 0x6f1e_24b0,
        family: E0327Family::Player,
        in_common_j: true,
        delegated_to_e0324: false,
    },
    E0327NativeSpec {
        name: "GetPlayerColor",
        fn_va: 0x6f1e_3ca0,
        family: E0327Family::Player,
        in_common_j: true,
        delegated_to_e0324: false,
    },
    E0327NativeSpec {
        name: "GetPlayerHandicap",
        fn_va: 0x6f1e_3ce0,
        family: E0327Family::Player,
        in_common_j: true,
        delegated_to_e0324: false,
    },
    E0327NativeSpec {
        name: "GetPlayerHandicapXP",
        fn_va: 0x6f1e_3d00,
        family: E0327Family::Player,
        in_common_j: true,
        delegated_to_e0324: false,
    },
    E0327NativeSpec {
        name: "GetPlayerScore",
        fn_va: 0x6f1e_3d90,
        family: E0327Family::Player,
        in_common_j: true,
        delegated_to_e0324: false,
    },
    E0327NativeSpec {
        name: "GetPlayerStartLocationX",
        fn_va: 0x6f1e_4020,
        family: E0327Family::Player,
        in_common_j: false,
        delegated_to_e0324: false,
    },
    E0327NativeSpec {
        name: "GetPlayerStartLocationY",
        fn_va: 0x6f1e_4050,
        family: E0327Family::Player,
        in_common_j: false,
        delegated_to_e0324: false,
    },
    E0327NativeSpec {
        name: "GetPlayerTaxRate",
        fn_va: 0x6f1e_4110,
        family: E0327Family::Player,
        in_common_j: true,
        delegated_to_e0324: false,
    },
    E0327NativeSpec {
        name: "GetPlayerTeam",
        fn_va: 0x6f1e_4160,
        family: E0327Family::Player,
        in_common_j: true,
        delegated_to_e0324: false,
    },
    E0327NativeSpec {
        name: "GetPlayers",
        fn_va: 0x6f1e_4350,
        family: E0327Family::Player,
        in_common_j: true,
        delegated_to_e0324: false,
    },
    E0327NativeSpec {
        name: "GetTournamentFinishNowPlayer",
        fn_va: 0x6f1e_5a80,
        family: E0327Family::Player,
        in_common_j: true,
        delegated_to_e0324: false,
    },
    E0327NativeSpec {
        name: "GetWinningPlayer",
        fn_va: 0x6f1e_67e0,
        family: E0327Family::Player,
        in_common_j: true,
        delegated_to_e0324: false,
    },
    E0327NativeSpec {
        name: "IsLocationMaskedToPlayer",
        fn_va: 0x6f1e_7da0,
        family: E0327Family::Player,
        in_common_j: true,
        delegated_to_e0324: false,
    },
    E0327NativeSpec {
        name: "IsMaskedToPlayer",
        fn_va: 0x6f1e_7ef0,
        family: E0327Family::Player,
        in_common_j: true,
        delegated_to_e0324: false,
    },
    E0327NativeSpec {
        name: "IsPlayerAlly",
        fn_va: 0x6f1e_8040,
        family: E0327Family::Player,
        in_common_j: true,
        delegated_to_e0324: false,
    },
    E0327NativeSpec {
        name: "IsPlayerEnemy",
        fn_va: 0x6f1e_8090,
        family: E0327Family::Player,
        in_common_j: true,
        delegated_to_e0324: false,
    },
    E0327NativeSpec {
        name: "IsPlayerRacePrefSet",
        fn_va: 0x6f1e_8190,
        family: E0327Family::Player,
        in_common_j: true,
        delegated_to_e0324: false,
    },
    E0327NativeSpec {
        name: "SetPlayerHandicap",
        fn_va: 0x6f1f_6120,
        family: E0327Family::Player,
        in_common_j: true,
        delegated_to_e0324: false,
    },
    E0327NativeSpec {
        name: "SetPlayerHandicapXP",
        fn_va: 0x6f1f_61e0,
        family: E0327Family::Player,
        in_common_j: true,
        delegated_to_e0324: false,
    },
    E0327NativeSpec {
        name: "SetPlayerName",
        fn_va: 0x6f1f_6240,
        family: E0327Family::Player,
        in_common_j: true,
        delegated_to_e0324: false,
    },
    E0327NativeSpec {
        name: "SetPlayerOnScoreScreen",
        fn_va: 0x6f1f_6280,
        family: E0327Family::Player,
        in_common_j: true,
        delegated_to_e0324: false,
    },
    E0327NativeSpec {
        name: "SetPlayerTaxRate",
        fn_va: 0x6f1f_6380,
        family: E0327Family::Player,
        in_common_j: true,
        delegated_to_e0324: false,
    },
    // --- 触发器/条件/事件 (32) ---
    E0327NativeSpec {
        name: "CreateDefeatCondition",
        fn_va: 0x6f1d_dc00,
        family: E0327Family::TriggerEvent,
        in_common_j: true,
        delegated_to_e0324: false,
    },
    E0327NativeSpec {
        name: "DefeatConditionSetDescription",
        fn_va: 0x6f1d_f2d0,
        family: E0327Family::TriggerEvent,
        in_common_j: true,
        delegated_to_e0324: false,
    },
    E0327NativeSpec {
        name: "DestroyBoolExpr",
        fn_va: 0x6f1d_f510,
        family: E0327Family::TriggerEvent,
        in_common_j: true,
        delegated_to_e0324: false,
    },
    E0327NativeSpec {
        name: "DestroyCondition",
        fn_va: 0x6f1d_f530,
        family: E0327Family::TriggerEvent,
        in_common_j: true,
        delegated_to_e0324: false,
    },
    E0327NativeSpec {
        name: "DestroyDefeatCondition",
        fn_va: 0x6f1d_f560,
        family: E0327Family::TriggerEvent,
        in_common_j: true,
        delegated_to_e0324: false,
    },
    E0327NativeSpec {
        name: "DisableTrigger",
        fn_va: 0x6f1d_fc50,
        family: E0327Family::TriggerEvent,
        in_common_j: true,
        delegated_to_e0324: false,
    },
    E0327NativeSpec {
        name: "EnableTrigger",
        fn_va: 0x6f1e_0010,
        family: E0327Family::TriggerEvent,
        in_common_j: true,
        delegated_to_e0324: false,
    },
    E0327NativeSpec {
        name: "GetEventDamage",
        fn_va: 0x6f1e_21d0,
        family: E0327Family::TriggerEvent,
        in_common_j: true,
        delegated_to_e0324: false,
    },
    E0327NativeSpec {
        name: "GetEventDamageSource",
        fn_va: 0x6f1e_21f0,
        family: E0327Family::TriggerEvent,
        in_common_j: true,
        delegated_to_e0324: false,
    },
    E0327NativeSpec {
        name: "GetEventDetectingPlayer",
        fn_va: 0x6f1e_2260,
        family: E0327Family::TriggerEvent,
        in_common_j: true,
        delegated_to_e0324: false,
    },
    E0327NativeSpec {
        name: "GetEventGameState",
        fn_va: 0x6f1e_22b0,
        family: E0327Family::TriggerEvent,
        in_common_j: true,
        delegated_to_e0324: false,
    },
    E0327NativeSpec {
        name: "GetEventPlayerChatString",
        fn_va: 0x6f1e_22e0,
        family: E0327Family::TriggerEvent,
        in_common_j: true,
        delegated_to_e0324: false,
    },
    E0327NativeSpec {
        name: "GetEventPlayerChatStringMatched",
        fn_va: 0x6f1e_2320,
        family: E0327Family::TriggerEvent,
        in_common_j: true,
        delegated_to_e0324: false,
    },
    E0327NativeSpec {
        name: "GetEventPlayerState",
        fn_va: 0x6f1e_2350,
        family: E0327Family::TriggerEvent,
        in_common_j: true,
        delegated_to_e0324: false,
    },
    E0327NativeSpec {
        name: "GetEventTargetUnit",
        fn_va: 0x6f1e_2380,
        family: E0327Family::TriggerEvent,
        in_common_j: true,
        delegated_to_e0324: false,
    },
    E0327NativeSpec {
        name: "GetEventUnitState",
        fn_va: 0x6f1e_23d0,
        family: E0327Family::TriggerEvent,
        in_common_j: true,
        delegated_to_e0324: false,
    },
    E0327NativeSpec {
        name: "GetTriggerEvalCount",
        fn_va: 0x6f1e_5d50,
        family: E0327Family::TriggerEvent,
        in_common_j: true,
        delegated_to_e0324: false,
    },
    E0327NativeSpec {
        name: "GetTriggerEventId",
        fn_va: 0x6f1e_5d90,
        family: E0327Family::TriggerEvent,
        in_common_j: true,
        delegated_to_e0324: false,
    },
    E0327NativeSpec {
        name: "GetTriggerExecCount",
        fn_va: 0x6f1e_5dd0,
        family: E0327Family::TriggerEvent,
        in_common_j: true,
        delegated_to_e0324: false,
    },
    E0327NativeSpec {
        name: "GetTriggerWidget",
        fn_va: 0x6f1e_5e30,
        family: E0327Family::TriggerEvent,
        in_common_j: true,
        delegated_to_e0324: false,
    },
    E0327NativeSpec {
        name: "GetTriggeringRegion",
        fn_va: 0x6f1e_5e50,
        family: E0327Family::TriggerEvent,
        in_common_j: true,
        delegated_to_e0324: false,
    },
    E0327NativeSpec {
        name: "GetTriggeringTrigger",
        fn_va: 0x6f1e_5ed0,
        family: E0327Family::TriggerEvent,
        in_common_j: true,
        delegated_to_e0324: false,
    },
    E0327NativeSpec {
        name: "IsTriggerEnabled",
        fn_va: 0x6f1e_84b0,
        family: E0327Family::TriggerEvent,
        in_common_j: true,
        delegated_to_e0324: false,
    },
    E0327NativeSpec {
        name: "IsTriggerWaitOnSleeps",
        fn_va: 0x6f1e_84d0,
        family: E0327Family::TriggerEvent,
        in_common_j: true,
        delegated_to_e0324: false,
    },
    E0327NativeSpec {
        name: "ResetTrigger",
        fn_va: 0x6f1f_3140,
        family: E0327Family::TriggerEvent,
        in_common_j: true,
        delegated_to_e0324: false,
    },
    E0327NativeSpec {
        name: "TriggerClearConditions",
        fn_va: 0x6f1f_90c0,
        family: E0327Family::TriggerEvent,
        in_common_j: true,
        delegated_to_e0324: false,
    },
    E0327NativeSpec {
        name: "TriggerRemoveAction",
        fn_va: 0x6f1f_a420,
        family: E0327Family::TriggerEvent,
        in_common_j: true,
        delegated_to_e0324: false,
    },
    E0327NativeSpec {
        name: "TriggerRemoveCondition",
        fn_va: 0x6f1f_a450,
        family: E0327Family::TriggerEvent,
        in_common_j: true,
        delegated_to_e0324: false,
    },
    E0327NativeSpec {
        name: "TriggerSleepAction",
        fn_va: 0x6f1f_a480,
        family: E0327Family::TriggerEvent,
        in_common_j: true,
        delegated_to_e0324: false,
    },
    E0327NativeSpec {
        name: "TriggerSyncReady",
        fn_va: 0x6f1f_a490,
        family: E0327Family::TriggerEvent,
        in_common_j: true,
        delegated_to_e0324: false,
    },
    E0327NativeSpec {
        name: "TriggerSyncStart",
        fn_va: 0x6f1f_a4c0,
        family: E0327Family::TriggerEvent,
        in_common_j: true,
        delegated_to_e0324: false,
    },
    E0327NativeSpec {
        name: "TriggerWaitOnSleeps",
        fn_va: 0x6f1f_a4f0,
        family: E0327Family::TriggerEvent,
        in_common_j: true,
        delegated_to_e0324: false,
    },
    // --- 组/点/矩形/区域 (25；含 2 名复用 E-0324 D5) ---
    E0327NativeSpec {
        name: "CreateRegion",
        fn_va: 0x6f1d_e660,
        family: E0327Family::GeomRegion,
        in_common_j: true,
        delegated_to_e0324: false,
    },
    E0327NativeSpec {
        name: "DefineStartLocationLoc",
        fn_va: 0x6f1d_f320,
        family: E0327Family::GeomRegion,
        in_common_j: true,
        delegated_to_e0324: false,
    },
    E0327NativeSpec {
        name: "FirstOfGroup",
        fn_va: 0x6f1e_0850,
        family: E0327Family::GeomRegion,
        in_common_j: true,
        delegated_to_e0324: false,
    },
    E0327NativeSpec {
        name: "GetLocationZ",
        fn_va: 0x6f1e_3280,
        family: E0327Family::GeomRegion,
        in_common_j: true,
        delegated_to_e0324: false,
    },
    E0327NativeSpec {
        name: "GetRectCenterX",
        fn_va: 0x6f1e_44d0,
        family: E0327Family::GeomRegion,
        in_common_j: true,
        delegated_to_e0324: false,
    },
    E0327NativeSpec {
        name: "GetRectCenterY",
        fn_va: 0x6f1e_4530,
        family: E0327Family::GeomRegion,
        in_common_j: true,
        delegated_to_e0324: false,
    },
    E0327NativeSpec {
        name: "GroupClear",
        fn_va: 0x6f1e_6940,
        family: E0327Family::GeomRegion,
        in_common_j: true,
        delegated_to_e0324: false,
    },
    E0327NativeSpec {
        name: "IsLocationInRegion",
        fn_va: 0x6f1e_7d60,
        family: E0327Family::GeomRegion,
        in_common_j: true,
        delegated_to_e0324: false,
    },
    E0327NativeSpec {
        name: "IsPointInRegion",
        fn_va: 0x6f1e_8270,
        family: E0327Family::GeomRegion,
        in_common_j: true,
        delegated_to_e0324: false,
    },
    E0327NativeSpec {
        name: "MoveLocation",
        fn_va: 0x6f1f_0ec0,
        family: E0327Family::GeomRegion,
        in_common_j: true,
        delegated_to_e0324: false,
    },
    E0327NativeSpec {
        name: "MoveRectTo",
        fn_va: 0x6f1f_0ef0,
        family: E0327Family::GeomRegion,
        in_common_j: true,
        delegated_to_e0324: false,
    },
    E0327NativeSpec {
        name: "MoveRectToLoc",
        fn_va: 0x6f1f_0f20,
        family: E0327Family::GeomRegion,
        in_common_j: true,
        delegated_to_e0324: false,
    },
    E0327NativeSpec {
        name: "RectFromLoc",
        fn_va: 0x6f1f_2820,
        family: E0327Family::GeomRegion,
        in_common_j: true,
        delegated_to_e0324: false,
    },
    E0327NativeSpec {
        name: "RegionAddCell",
        fn_va: 0x6f1f_29a0,
        family: E0327Family::GeomRegion,
        in_common_j: true,
        delegated_to_e0324: false,
    },
    E0327NativeSpec {
        name: "RegionAddCellAtLoc",
        fn_va: 0x6f1f_29c0,
        family: E0327Family::GeomRegion,
        in_common_j: true,
        delegated_to_e0324: false,
    },
    E0327NativeSpec {
        name: "RegionAddRect",
        fn_va: 0x6f1f_2a00,
        family: E0327Family::GeomRegion,
        in_common_j: true,
        delegated_to_e0324: false,
    },
    E0327NativeSpec {
        name: "RegionClearCell",
        fn_va: 0x6f1f_2a50,
        family: E0327Family::GeomRegion,
        in_common_j: true,
        delegated_to_e0324: false,
    },
    E0327NativeSpec {
        name: "RegionClearCellAtLoc",
        fn_va: 0x6f1f_2a70,
        family: E0327Family::GeomRegion,
        in_common_j: true,
        delegated_to_e0324: false,
    },
    E0327NativeSpec {
        name: "RegionClearRect",
        fn_va: 0x6f1f_2ab0,
        family: E0327Family::GeomRegion,
        in_common_j: true,
        delegated_to_e0324: false,
    },
    E0327NativeSpec {
        name: "RemoveRegion",
        fn_va: 0x6f1f_2df0,
        family: E0327Family::GeomRegion,
        in_common_j: true,
        delegated_to_e0324: false,
    },
    E0327NativeSpec {
        name: "SetBlightRect",
        fn_va: 0x6f1f_4030,
        family: E0327Family::GeomRegion,
        in_common_j: true,
        delegated_to_e0324: false,
    },
    E0327NativeSpec {
        name: "SetRect",
        fn_va: 0x6f1e_f750,
        family: E0327Family::GeomRegion,
        in_common_j: true,
        delegated_to_e0324: false,
    },
    E0327NativeSpec {
        name: "SetRectFromLoc",
        fn_va: 0x6f1f_64e0,
        family: E0327Family::GeomRegion,
        in_common_j: true,
        delegated_to_e0324: false,
    },
    E0327NativeSpec {
        name: "VolumeGroupReset",
        fn_va: 0x6f1f_b6f0,
        family: E0327Family::GeomRegion,
        in_common_j: true,
        delegated_to_e0324: true,
    },
    E0327NativeSpec {
        name: "VolumeGroupSetVolume",
        fn_va: 0x6f1f_b700,
        family: E0327Family::GeomRegion,
        in_common_j: true,
        delegated_to_e0324: true,
    },
    // --- 计时器/时间 (8) ---
    E0327NativeSpec {
        name: "ResumeTimer",
        fn_va: 0x6f1f_32e0,
        family: E0327Family::TimerUnit,
        in_common_j: true,
        delegated_to_e0324: false,
    },
    E0327NativeSpec {
        name: "SetUnitBlendTime",
        fn_va: 0x6f1f_73e0,
        family: E0327Family::TimerUnit,
        in_common_j: true,
        delegated_to_e0324: false,
    },
    E0327NativeSpec {
        name: "SetUnitFacingTimed",
        fn_va: 0x6f1f_7520,
        family: E0327Family::TimerUnit,
        in_common_j: true,
        delegated_to_e0324: false,
    },
    E0327NativeSpec {
        name: "SetUnitTimeScale",
        fn_va: 0x6f1f_7ab0,
        family: E0327Family::TimerUnit,
        in_common_j: true,
        delegated_to_e0324: false,
    },
    E0327NativeSpec {
        name: "TimerGetRemaining",
        fn_va: 0x6f1f_8f80,
        family: E0327Family::TimerUnit,
        in_common_j: true,
        delegated_to_e0324: false,
    },
    E0327NativeSpec {
        name: "TimerGetTimeout",
        fn_va: 0x6f1f_8fb0,
        family: E0327Family::TimerUnit,
        in_common_j: true,
        delegated_to_e0324: false,
    },
    E0327NativeSpec {
        name: "UnitApplyTimedLife",
        fn_va: 0x6f1f_a950,
        family: E0327Family::TimerUnit,
        in_common_j: true,
        delegated_to_e0324: false,
    },
    E0327NativeSpec {
        name: "UnitPauseTimedLife",
        fn_va: 0x6f1f_b050,
        family: E0327Family::TimerUnit,
        in_common_j: true,
        delegated_to_e0324: false,
    },
];

/// E-0327 四族运行态聚合根（挂于 `TickExecCore.player_trig_geom`）。
#[derive(Debug, Clone, Default)]
pub struct PlayerTrigGeomState {
    pub players: PlayerExtStore,
    pub triggers: TriggerEventStore,
    pub coroutine: CoroutineFrameState,
    pub geom: GeomRegionStore,
    pub timers_units: TimerUnitExtStore,
}

impl PlayerTrigGeomState {
    pub fn new() -> Self {
        Self {
            players: PlayerExtStore::new(),
            triggers: TriggerEventStore::new(),
            coroutine: CoroutineFrameState::default(),
            geom: GeomRegionStore::new(),
            timers_units: TimerUnitExtStore::default(),
        }
    }
}
