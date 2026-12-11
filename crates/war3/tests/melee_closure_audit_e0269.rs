//! E-0269 轨道收口审计：melee 116 名闭包 × 现行 native 桥支持面台账。
//!
//! 名册=E-0253 §9 71 名底册 ∪ E-0269 §8 46 名 EXTRA（真闭包去重 116，
//! corpus 探针 §② 机械口径）；分类=空参 try_call 桥级探针（禁静默纪律的
//! **正向面**：缺囗 native 结构化拒=如实红名单，非吞没）。三类：
//! - **Armed**＝桥有具名臂（空参可能仍拒——null 门/域门属臂内语义，
//!   记 Ok 面）；
//! - **TableUnsupported**＝表内在档、实现体未转录（catch-all——缺口
//!   台账主体，逐名取证解锁）；
//! - **NotInTable**＝NATIVE_TABLE 无名（编译期即阻塞——116 名不应出现，
//!   出现即注册面缺陷）。
//!
//! 断言=NotInTable 必须为零（116 名全部来自 common.j 声明——表应全收）；
//! 其余打印台账（cargo test -- --nocapture 可读）。本测为审计面，不锁
//! 具体支持数（随消费刀推进单调上升，锁数=频繁假红）。

#![allow(dead_code)]

use war3::script_runtime::stream_vm::NativeBridge;
use war3::script_runtime::tick_exec::TickExecCore;

#[test]
fn melee_closure_support_ledger() {
    let names: &[&str] = &[
        "SetFloatGameState",
        "SetPlayerTechMaxAllowed",
        "Player",
        "GetPlayerTechMaxAllowed",
        "CreateTrigger",
        "TriggerRegisterPlayerUnitEvent",
        "TriggerAddAction",
        "VersionGet",
        "GetPlayerSlotState",
        "SetPlayerState",
        "GetStartLocationX",
        "GetPlayerStartLocation",
        "GetStartLocationY",
        "CreateGroup",
        "GroupEnumUnitsInRange",
        "ForGroup",
        "DestroyGroup",
        "Preloader",
        "GetStartLocationLoc",
        "GetPlayerRace",
        "IsMapFlagSet",
        "GroupEnumUnitsInRangeOfLoc",
        "CreateUnitAtLoc",
        "GetLocationX",
        "GetLocationY",
        "Atan2",
        "Location",
        "Cos",
        "Sin",
        "GetUnitLoc",
        "CreateUnit",
        "UnitAddAbility",
        "UnitMakeAbilityPermanent",
        "GetRandomInt",
        "GetPlayerId",
        "GetOwningPlayer",
        "UnitAddItemById",
        "GetLocalPlayer",
        "SetCameraPosition",
        "SetCameraQuickPosition",
        "GetUnitTypeId",
        "GetUnitX",
        "GetUnitY",
        "GetResourceAmount",
        "RemoveUnit",
        "CreateBlightedGoldmine",
        "SetResourceAmount",
        "SetBlightLoc",
        "GetRectMinX",
        "GetRectMaxX",
        "GetRectMinY",
        "GetRectMaxY",
        "Rect",
        "IssueTargetOrder",
        "GetRandomReal",
        "GetPlayerController",
        "GetAIDifficulty",
        "StartMeleeAI",
        "RecycleGuardPosition",
        "GetPlayerAlliance",
        "SetPlayerAlliance",
        "CreateTimerDialog",
        "TriggerRegisterGameEvent",
        "CreateTimer",
        "TimerDialogSetTitle",
        "GetLocalizedString",
        "TriggerRegisterPlayerEvent",
        "TriggerRegisterPlayerAllianceChange",
        "TriggerRegisterPlayerStateEvent",
        "IsPlayerObserver",
        "TimerStart",
        "GetTrainedUnit",
        "GetSoldUnit",
        "GetEnumUnit",
        "IsUnitType",
        "SquareRoot",
        "RemoveLocation",
        "GetTournamentFinishSoonTimeRemaining",
        "PauseTimer",
        "TimerDialogDisplay",
        "CreateForce",
        "ForceClear",
        "CripplePlayer",
        "ForceAddPlayer",
        "DestroyForce",
        "TimerDialogSetRealTimeRemaining",
        "GetTournamentFinishNowRule",
        "GetTournamentScore",
        "ForForce",
        "GetEnumPlayer",
        "CachePlayerHeroData",
        "IsNoVictoryCheat",
        "IsNoDefeatCheat",
        "RemovePlayer",
        "DialogCreate",
        "DisplayTimedTextFromPlayer",
        "DialogSetMessage",
        "DialogAddButton",
        "GetLocalizedHotkey",
        "TriggerRegisterDialogButtonEvent",
        "DialogAddQuitButton",
        "DialogDisplay",
        "StartSound",
        "GetIntegerGameState",
        "GroupEnumUnitsOfPlayer",
        "SetUnitOwner",
        "GetPlayerStructureCount",
        "GetPlayerState",
        "GetPlayerTypedUnitCount",
        "GetExpiredTimer",
        "DisplayTimedTextToPlayer",
        "GetPlayerName",
        "GetCancelledStructure",
        "GetDyingUnit",
        "GetConstructingStructure",
        "GetTriggerPlayer",
    ];
    let mut core = TickExecCore::new();
    let mut armed = Vec::new();
    let mut table_unsupported = Vec::new();
    let mut not_in_table = Vec::new();
    for name in names {
        match core.try_call(name, &[]) {
            Ok(_) => armed.push(*name),
            Err(e) => {
                if e.what.contains("不在注册表") {
                    not_in_table.push(*name);
                } else if e.what.contains("实现体未取证") || e.what.contains("仅 AI 块注册")
                {
                    table_unsupported.push(*name);
                } else {
                    // 具名臂的 null 门/域门拒=臂级在档。
                    armed.push(*name);
                }
            }
        }
    }
    println!("== melee 116 名闭包 × 桥支持面台账 ==");
    println!(
        "Armed={} TableUnsupported={} NotInTable={}",
        armed.len(),
        table_unsupported.len(),
        not_in_table.len()
    );
    println!("-- Armed（桥有具名臂，含 null 门拒面）--");
    for n in &armed {
        println!("  + {n}");
    }
    println!("-- TableUnsupported（表内在档未转录=取证缺口台账）--");
    for n in &table_unsupported {
        println!("  - {n}");
    }
    assert!(
        not_in_table.is_empty(),
        "116 名闭包出现 NATIVE_TABLE 缺名（注册面缺陷）：{not_in_table:?}"
    );
}
