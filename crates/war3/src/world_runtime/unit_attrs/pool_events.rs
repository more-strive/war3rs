//! E-0318 Q6（28 名）：19 名事件取值、`GetFilterUnit`、命名创建、恢复、随机放置与救援（U8）。

use crate::world_runtime::softfloat::{soft_add, soft_mul};

use super::{unit_attrs_va, UnitAttrState, UnitBoundaryEvent, CTX_FILTER_SLOT, DEG2RAD};

/// E-0318 ⑥ 全部 19 名经统一事件泵 `0x6f1e5d90` 的事件取值 native（字典序）。
pub const EVENT_PUMP_GETTERS: [&str; 19] = [
    "GetBuyingUnit",
    "GetChangingUnit",
    "GetChangingUnitPrevOwner",
    "GetDecayingUnit",
    "GetDetectedUnit",
    "GetEnteringUnit",
    "GetLearningUnit",
    "GetLeavingUnit",
    "GetLevelingUnit",
    "GetLoadedUnit",
    "GetManipulatingUnit",
    "GetResearchingUnit",
    "GetRevivableUnit",
    "GetRevivingUnit",
    "GetSellingUnit",
    "GetSummonedUnit",
    "GetSummoningUnit",
    "GetTrainedUnitType",
    "GetTransportUnit",
];

/// 事件泵查询结果。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EventPumpRead {
    /// 事件泵未激活（`0x6f1e5d90 == NULL`），原版返回 0 / null 句柄。
    InactiveZero,
    /// 事件泵激活且命中外部显式注入的事件槽。
    Injected(i32),
    /// 事件泵激活但无显式槽（未决⑦：具体事件对象字段偏移未取证，返回具名拒）。
    ActiveUnmapped,
}

/// 统一查询 19 名事件取值 native（`0x6f1e5d90` 事件泵）。
pub fn read_event_pump_slot(state: &mut UnitAttrState, native_name: &str) -> EventPumpRead {
    state.push_trace(
        "event_pump",
        unit_attrs_va::EVENT_PUMP,
        0,
        &[u32::from(state.event_pump.active)],
    );
    if !state.event_pump.active {
        return EventPumpRead::InactiveZero;
    }
    if let Some(&val) = state.event_pump.slots.get(native_name) {
        EventPumpRead::Injected(val)
    } else {
        EventPumpRead::ActiveUnmapped
    }
}

/// `GetFilterUnit`（`0x6f1e24d0`，V3）：不经事件泵 `0x6f1e5d90`，
/// 经 `0x6f1c3200`→`0x6f26b670` 直取 ctx 槽 7 顶。
pub fn get_filter_unit(state: &mut UnitAttrState) -> i32 {
    state.ctx_top(CTX_FILTER_SLOT)
}

/// `RestoreUnit`（`0x6f1f3210`，U8）：
/// 缓存门 + 玩家门通过后计算 `soft_mul(facing_deg, DEG2RAD)`、`z = 0.0f`，记录重建请求。
#[allow(clippy::too_many_arguments)]
pub fn record_restore_unit_request(
    state: &mut UnitAttrState,
    cache: i32,
    mission_key: String,
    key: String,
    stored_unit: i32,
    player_slot: i32,
    x: f32,
    y: f32,
    facing_deg: f32,
) -> f32 {
    let facing_rad = soft_mul(facing_deg, DEG2RAD);
    state.push_trace(
        "soft_mul",
        unit_attrs_va::SOFT_MUL,
        cache,
        &[
            facing_deg.to_bits(),
            DEG2RAD.to_bits(),
            unit_attrs_va::CONST_DEG2RAD,
        ],
    );
    state.push_trace(
        "restore_unit_core",
        unit_attrs_va::RESTORE_UNIT_CORE,
        cache,
        &[stored_unit as u32, player_slot as u32, facing_rad.to_bits()],
    );
    state.push_event(UnitBoundaryEvent::RestoreUnitRequest {
        cache,
        mission_key,
        key,
        stored_unit,
        player_slot,
        x,
        y,
        z: 0.0,
        facing_rad,
    });
    facing_rad
}

/// `RestoreUnit` 重建段（V5，`0x6f227cb0` 五实参体）：
/// 名称解析 `0x6f214680(name, 0)`（失败即返 0，不重建）→
/// `0x6f227cf0(ecx=对象, a2..a6)` 五实参（存编单位、玩家槽、x、y、朝向弧度）。
pub fn record_restore_unit_rebuild(
    state: &mut UnitAttrState,
    stored_unit: i32,
    player_slot: i32,
    x: f32,
    y: f32,
    facing_rad: f32,
) {
    state.push_trace(
        "name_resolve",
        unit_attrs_va::UNIT_NAME_RESOLVE,
        stored_unit,
        &[0],
    );
    state.push_trace(
        "restore_rebuild",
        unit_attrs_va::RESTORE_REBUILD,
        stored_unit,
        &[
            stored_unit as u32,
            player_slot as u32,
            x.to_bits(),
            y.to_bits(),
            facing_rad.to_bits(),
        ],
    );
}

/// `PlaceRandomUnit`（`0x6f1f1d00`，U8 / V6）：
/// 池门 + 玩家门通过后计算 `soft_mul(facing_deg, DEG2RAD)`，记录随机放置请求
/// 与池核 `0x6f222910` 四栈实参（玩家、x、y、朝向弧度）。
pub fn record_place_random_unit_request(
    state: &mut UnitAttrState,
    pool: i32,
    player_slot: i32,
    x: f32,
    y: f32,
    facing_deg: f32,
) -> f32 {
    let facing_rad = soft_mul(facing_deg, DEG2RAD);
    state.push_trace(
        "soft_mul",
        unit_attrs_va::SOFT_MUL,
        pool,
        &[
            facing_deg.to_bits(),
            DEG2RAD.to_bits(),
            unit_attrs_va::CONST_DEG2RAD,
        ],
    );
    state.push_trace(
        "place_random_core",
        unit_attrs_va::PLACE_RANDOM_CORE,
        pool,
        &[
            player_slot as u32,
            x.to_bits(),
            y.to_bits(),
            facing_rad.to_bits(),
        ],
    );
    state.push_event(UnitBoundaryEvent::PlaceRandomUnitRequest {
        pool,
        player_slot,
        x,
        y,
        facing_rad,
    });
    facing_rad
}

/// `PlaceRandomUnit` 池抽取体 `0x6f222910`（V6）：
/// 首趟软浮点全量累加总权（逐项步迹）→ 次趟累加、首个「累计严格大于阈值」项
/// 当选（`comiss; ja`，到选中项早退）→ 条目 id `-1` 回退首项。
pub fn place_random_select(
    state: &mut UnitAttrState,
    pool: i32,
    entries: &[(i32, f32)],
    threshold: f32,
) -> i32 {
    if entries.is_empty() {
        return 0;
    }
    let mut total = 0.0_f32;
    for (idx, (id, weight)) in entries.iter().enumerate() {
        total = soft_add(total, *weight);
        state.push_trace(
            "pool_weight_total",
            unit_attrs_va::PLACE_RANDOM_CORE,
            pool,
            &[idx as u32, *id as u32, weight.to_bits(), total.to_bits()],
        );
    }
    let mut cum = 0.0_f32;
    let mut chosen = entries[0].0;
    for (idx, (id, weight)) in entries.iter().enumerate() {
        cum = soft_add(cum, *weight);
        state.push_trace(
            "pool_weight_scan",
            unit_attrs_va::PLACE_RANDOM_CORE,
            pool,
            &[idx as u32, *id as u32, weight.to_bits(), cum.to_bits()],
        );
        if cum > threshold {
            chosen = *id;
            break;
        }
    }
    if chosen == -1 {
        entries[0].0
    } else {
        chosen
    }
}

/// `SetUnitRescuable`（`0x6f1f79f0`，U8）。
pub fn set_unit_rescuable(state: &mut UnitAttrState, unit: i32, player_slot: i32, flag: bool) {
    state
        .record_or_default_mut(unit)
        .rescuable_by
        .insert(player_slot, flag);
    state.push_event(UnitBoundaryEvent::Rescuable {
        unit,
        player_slot,
        flag,
    });
}

/// `SetUnitRescueRange`（`0x6f1f7a20`，U8）。
pub fn set_unit_rescue_range(state: &mut UnitAttrState, unit: i32, range: f32) {
    state.record_or_default_mut(unit).rescue_range = Some(range);
    state.push_event(UnitBoundaryEvent::RescueRange { unit, range });
}

/// `SetPlayerUnitsOwner`（`0x6f1f6480`，U8）：记录批量改属主请求（与 `SetUnitOwner` 同策略具名拒）。
pub fn record_set_player_units_owner(state: &mut UnitAttrState, player_slot: i32, new_owner: i32) {
    state.push_event(UnitBoundaryEvent::PlayerUnitsOwnerRequest {
        player_slot,
        new_owner,
    });
}
