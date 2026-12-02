//! E-0318 Q5（41 名）＋ Q6（28 名）谓词、型别、睡眠、组、事件泵与恢复 JASS 分发。

use crate::script_runtime::stream_vm::{NativeUnsupported, Slot};
use crate::script_runtime::tick_exec::{TickExecCore, TriggerJournalOp};
use crate::world_runtime::cache_hashtable::{StoredKind, StoredValue};
use crate::world_runtime::unit_attrs::{appearance, pool_events, predicates, UnitBoundaryEvent};

use super::{
    bool_arg, bool_slot, handle_slot, int_arg, int_slot, null_slot, player_slot, real_arg,
    text_arg, unit_exists, unsupported, EVENT_FIELD_UNMAPPED, FILTER_UNSUPPORTED,
    FOG_DOMAIN_PENDING, OWNER_BATCH_PENDING, PLACE_RANDOM_PENDING, REGION_PENDING,
    RESTORE_BODY_PENDING, TRANSPORT_PENDING, UNIT_ID_TYPE_PENDING,
};

pub(super) fn dispatch_q5(
    core: &mut TickExecCore,
    name: &str,
    args: &[Slot],
) -> Option<Result<Slot, NativeUnsupported>> {
    match name {
        "IsUnit" => {
            let u1 = int_arg(args, 0);
            let u2 = int_arg(args, 1);
            Some(Ok(bool_slot(
                unit_exists(core, u1) && unit_exists(core, u2) && u1 == u2,
            )))
        }
        "IsUnitHidden" => {
            let u = int_arg(args, 0);
            let v = unit_exists(core, u) && predicates::is_unit_hidden(&core.unit_attrs, u);
            Some(Ok(bool_slot(v)))
        }
        "IsUnitLoaded" => {
            let u = int_arg(args, 0);
            let v = core
                .units
                .get(&u)
                .is_some_and(|r| predicates::is_unit_loaded(r.flags_5c));
            Some(Ok(bool_slot(v)))
        }
        "IsUnitIllusion" => {
            let u = int_arg(args, 0);
            let v = core
                .units
                .get(&u)
                .is_some_and(|r| predicates::is_unit_illusion(r.flags_5c));
            Some(Ok(bool_slot(v)))
        }
        "IsUnitOwnedByPlayer" => {
            let u = int_arg(args, 0);
            let v = match (core.units.get(&u), player_slot(int_arg(args, 1))) {
                (Some(rec), Some(slot)) => predicates::is_unit_owned_by_player(rec.owner, slot),
                _ => false,
            };
            Some(Ok(bool_slot(v)))
        }
        "IsUnitAlly" => {
            let u = int_arg(args, 0);
            let v = match (core.units.get(&u), player_slot(int_arg(args, 1))) {
                (Some(rec), Some(slot)) => {
                    let mask = core.alliance_mask(rec.owner, core.unit_attrs.default_ally_type);
                    predicates::is_unit_ally(rec.owner, slot, mask)
                }
                _ => false,
            };
            Some(Ok(bool_slot(v)))
        }
        "IsUnitEnemy" => {
            let u = int_arg(args, 0);
            let v = match (core.units.get(&u), player_slot(int_arg(args, 1))) {
                (Some(rec), Some(slot)) => {
                    let mask = core.alliance_mask(rec.owner, core.unit_attrs.default_ally_type);
                    !predicates::is_unit_ally(rec.owner, slot, mask)
                }
                _ => false,
            };
            Some(Ok(bool_slot(v)))
        }
        "IsUnitInForce" => {
            let u = int_arg(args, 0);
            let f = int_arg(args, 1);
            let v = match (core.units.get(&u), core.forces().get(&f)) {
                (Some(rec), Some(force)) => {
                    (0..32).contains(&rec.owner)
                        && (force.mask & (1_u32 << (rec.owner as u32))) != 0
                }
                _ => false,
            };
            Some(Ok(bool_slot(v)))
        }
        "IsUnitInGroup" => {
            let u = int_arg(args, 0);
            let g = int_arg(args, 1);
            let v = unit_exists(core, u)
                && core
                    .groups()
                    .get(&g)
                    .is_some_and(|grp| grp.members.contains(&u));
            Some(Ok(bool_slot(v)))
        }
        "IsUnitRace" => {
            let u = int_arg(args, 0);
            let race = int_arg(args, 1);
            let v = core
                .units
                .get(&u)
                .is_some_and(|r| appearance::get_unit_race(&core.unit_attrs, r.unit_id) == race);
            Some(Ok(bool_slot(v)))
        }
        "IsUnitInRange" => {
            let u1 = int_arg(args, 0);
            let u2 = int_arg(args, 1);
            let dist = real_arg(args, 2);
            let v = match (core.unit_position(u1), core.unit_position(u2)) {
                (Some(p1), Some(p2)) => predicates::is_unit_in_range_xy(p1, p2[0], p2[1], dist),
                _ => false,
            };
            Some(Ok(bool_slot(v)))
        }
        "IsUnitInRangeXY" => {
            let u = int_arg(args, 0);
            let v = core.unit_position(u).is_some_and(|p| {
                predicates::is_unit_in_range_xy(
                    p,
                    real_arg(args, 1),
                    real_arg(args, 2),
                    real_arg(args, 3),
                )
            });
            Some(Ok(bool_slot(v)))
        }
        "IsUnitInRangeLoc" => {
            let u = int_arg(args, 0);
            let loc_h = int_arg(args, 1);
            let dist = real_arg(args, 2);
            let v = match (core.unit_position(u), core.locations.get(&loc_h).copied()) {
                (Some(p), Some(loc)) => predicates::is_unit_in_range_xy(p, loc.x, loc.y, dist),
                _ => false,
            };
            Some(Ok(bool_slot(v)))
        }
        "IsUnitDetected" | "IsUnitInvisible" | "IsUnitMasked" => {
            let u = int_arg(args, 0);
            if !unit_exists(core, u) || player_slot(int_arg(args, 1)).is_none() {
                return Some(Ok(bool_slot(false)));
            }
            Some(Err(unsupported(name, FOG_DOMAIN_PENDING)))
        }
        "IsUnitInTransport" => {
            let u1 = int_arg(args, 0);
            let u2 = int_arg(args, 1);
            if !unit_exists(core, u1) || !unit_exists(core, u2) {
                return Some(Ok(bool_slot(false)));
            }
            Some(Err(unsupported(name, TRANSPORT_PENDING)))
        }
        "IsUnitInRegion" => {
            let region = int_arg(args, 0);
            let u = int_arg(args, 1);
            if region == 0 || !unit_exists(core, u) {
                return Some(Ok(bool_slot(false)));
            }
            Some(Err(unsupported(name, REGION_PENDING)))
        }
        "IsUnitIdType" => Some(Err(unsupported(name, UNIT_ID_TYPE_PENDING))),
        "UnitAddType" => {
            let u = int_arg(args, 0);
            let ok = match core.units.get_mut(&u) {
                Some(rec) => predicates::unit_add_type(&mut rec.class_bits_248, int_arg(args, 1)),
                None => false,
            };
            Some(Ok(bool_slot(ok)))
        }
        "UnitRemoveType" => {
            let u = int_arg(args, 0);
            let ok = match core.units.get_mut(&u) {
                Some(rec) => {
                    predicates::unit_remove_type(&mut rec.class_bits_248, int_arg(args, 1))
                }
                None => false,
            };
            Some(Ok(bool_slot(ok)))
        }
        "UnitCountBuffsEx" => {
            let u = int_arg(args, 0);
            let v = if unit_exists(core, u) {
                core.unit_attrs
                    .record(u)
                    .and_then(|r| r.buff_count_override)
                    .unwrap_or(0)
            } else {
                0
            };
            Some(Ok(int_slot(v)))
        }
        "UnitHasBuffsEx" => {
            let u = int_arg(args, 0);
            let v = unit_exists(core, u)
                && core
                    .unit_attrs
                    .record(u)
                    .and_then(|r| r.buff_count_override)
                    .unwrap_or(0)
                    > 0;
            Some(Ok(bool_slot(v)))
        }
        "UnitRemoveBuffs" => {
            let u = int_arg(args, 0);
            if unit_exists(core, u) {
                predicates::unit_remove_buffs(
                    &mut core.unit_attrs,
                    u,
                    bool_arg(args, 1),
                    bool_arg(args, 2),
                );
            }
            Some(Ok(null_slot()))
        }
        "UnitRemoveBuffsEx" => {
            let u = int_arg(args, 0);
            if unit_exists(core, u) {
                predicates::unit_remove_buffs_ex(
                    &mut core.unit_attrs,
                    u,
                    int_arg(args, 1),
                    int_arg(args, 2),
                    int_arg(args, 3),
                    int_arg(args, 4),
                    int_arg(args, 5),
                    int_arg(args, 6),
                    int_arg(args, 7),
                );
            }
            Some(Ok(null_slot()))
        }
        "UnitAddSleep" => {
            let u = int_arg(args, 0);
            if unit_exists(core, u) {
                predicates::unit_add_sleep(&mut core.unit_attrs, u, bool_arg(args, 1), false);
            }
            Some(Ok(null_slot()))
        }
        "UnitAddSleepPerm" => {
            let u = int_arg(args, 0);
            if unit_exists(core, u) {
                predicates::unit_add_sleep(&mut core.unit_attrs, u, bool_arg(args, 1), true);
            }
            Some(Ok(null_slot()))
        }
        "UnitCanSleep" => {
            let u = int_arg(args, 0);
            let v =
                unit_exists(core, u) && predicates::unit_can_sleep(&mut core.unit_attrs, u, false);
            Some(Ok(bool_slot(v)))
        }
        "UnitCanSleepPerm" => {
            let u = int_arg(args, 0);
            let v =
                unit_exists(core, u) && predicates::unit_can_sleep(&mut core.unit_attrs, u, true);
            Some(Ok(bool_slot(v)))
        }
        "UnitIsSleeping" => {
            let u = int_arg(args, 0);
            let v = unit_exists(core, u) && predicates::unit_is_sleeping(&mut core.unit_attrs, u);
            Some(Ok(bool_slot(v)))
        }
        "UnitWakeUp" => {
            let u = int_arg(args, 0);
            if unit_exists(core, u) {
                predicates::unit_wake_up(&mut core.unit_attrs, u);
            }
            Some(Ok(null_slot()))
        }
        "UnitIgnoreAlarm" => {
            let u = int_arg(args, 0);
            let v = unit_exists(core, u)
                && predicates::unit_ignore_alarm(&mut core.unit_attrs, u, bool_arg(args, 1));
            Some(Ok(bool_slot(v)))
        }
        "UnitIgnoreAlarmToggled" => {
            let u = int_arg(args, 0);
            let v = unit_exists(core, u)
                && predicates::unit_ignore_alarm_toggled(&mut core.unit_attrs, u);
            Some(Ok(bool_slot(v)))
        }
        "GroupAddUnit" => {
            let g = int_arg(args, 0);
            let u = int_arg(args, 1);
            if unit_exists(core, u) && core.groups_contains(g) {
                predicates::trace_group_add_unit(&mut core.unit_attrs, g, u);
                core.group_add_member(g, u);
            }
            Some(Ok(null_slot()))
        }
        "GroupRemoveUnit" => {
            let g = int_arg(args, 0);
            let u = int_arg(args, 1);
            if unit_exists(core, u) && core.groups_contains(g) {
                predicates::trace_group_remove_unit(&mut core.unit_attrs, g, u);
                core.group_remove_member(g, u);
            }
            Some(Ok(null_slot()))
        }
        "GroupEnumUnitsInRangeCounted" => {
            let g = int_arg(args, 0);
            let x = real_arg(args, 1);
            let y = real_arg(args, 2);
            let radius = real_arg(args, 3);
            let filter = int_arg(args, 4);
            let count_limit = int_arg(args, 5);
            Some(enum_units_in_range_counted(
                core,
                name,
                g,
                x,
                y,
                radius,
                filter,
                count_limit,
            ))
        }
        "GroupEnumUnitsInRangeOfLocCounted" => {
            let g = int_arg(args, 0);
            let loc_h = int_arg(args, 1);
            let radius = real_arg(args, 2);
            let filter = int_arg(args, 3);
            let count_limit = int_arg(args, 4);
            let Some(loc) = core.locations.get(&loc_h).copied() else {
                return Some(Ok(null_slot()));
            };
            Some(enum_units_in_range_counted(
                core,
                name,
                g,
                loc.x,
                loc.y,
                radius,
                filter,
                count_limit,
            ))
        }
        "GroupEnumUnitsInRect" | "GroupEnumUnitsInRectCounted" => {
            let g = int_arg(args, 0);
            let r_h = int_arg(args, 1);
            let filter = int_arg(args, 2);
            let count_limit = (name == "GroupEnumUnitsInRectCounted").then(|| int_arg(args, 3));
            if !core.groups_contains(g) {
                return Some(Ok(null_slot()));
            }
            let Some(rect) = core.rects().get(&r_h).copied() else {
                return Some(Ok(null_slot()));
            };
            if filter != 0 {
                return Some(Err(unsupported(name, FILTER_UNSUPPORTED)));
            }
            let members: Vec<i32> = core
                .units
                .iter()
                .filter(|(_, r)| !r.removed)
                .filter(|(h, r)| {
                    let [ux, uy] = core.unit_position(**h).unwrap_or([r.x, r.y]);
                    ux >= rect.min_x && ux <= rect.max_x && uy >= rect.min_y && uy <= rect.max_y
                })
                .map(|(h, _)| *h)
                .collect();
            core.unit_attrs
                .events
                .push(UnitBoundaryEvent::GroupEnumBoundary {
                    group: g,
                    kind: if count_limit.is_some() {
                        "in_rect_counted"
                    } else {
                        "in_rect"
                    },
                    count_limit,
                });
            core.group_replace_members(g, members);
            Some(Ok(null_slot()))
        }
        "GroupEnumUnitsOfType" | "GroupEnumUnitsOfTypeCounted" => {
            let g = int_arg(args, 0);
            let type_name = match text_arg(core, name, args, 1) {
                Ok(s) => s,
                Err(e) => return Some(Err(e)),
            };
            let filter = int_arg(args, 2);
            let count_limit = (name == "GroupEnumUnitsOfTypeCounted").then(|| int_arg(args, 3));
            if !core.groups_contains(g) {
                return Some(Ok(null_slot()));
            }
            if filter != 0 {
                return Some(Err(unsupported(name, FILTER_UNSUPPORTED)));
            }
            let tid = core.typed_unit_id(&type_name).unwrap_or(0);
            let members: Vec<i32> = if tid == 0 {
                Vec::new()
            } else {
                core.units
                    .iter()
                    .filter(|(_, r)| !r.removed && r.unit_id == tid)
                    .map(|(h, _)| *h)
                    .collect()
            };
            core.unit_attrs
                .events
                .push(UnitBoundaryEvent::GroupEnumBoundary {
                    group: g,
                    kind: if count_limit.is_some() {
                        "of_type_counted"
                    } else {
                        "of_type"
                    },
                    count_limit,
                });
            core.group_replace_members(g, members);
            Some(Ok(null_slot()))
        }
        _ => None,
    }
}

#[allow(clippy::too_many_arguments)]
fn enum_units_in_range_counted(
    core: &mut TickExecCore,
    name: &str,
    g: i32,
    x: f32,
    y: f32,
    radius: f32,
    filter: i32,
    count_limit: i32,
) -> Result<Slot, NativeUnsupported> {
    if !core.groups_contains(g) {
        return Ok(null_slot());
    }
    if filter != 0 {
        return Err(unsupported(name, FILTER_UNSUPPORTED));
    }
    let r2 = radius * radius;
    let members: Vec<i32> = core
        .units
        .iter()
        .filter(|(_, r)| !r.removed)
        .filter(|(h, r)| {
            let [ux, uy] = core.unit_position(**h).unwrap_or([r.x, r.y]);
            let dx = ux - x;
            let dy = uy - y;
            dx * dx + dy * dy <= r2
        })
        .map(|(h, _)| *h)
        .collect();
    let count = members.len() as i32;
    core.journal_push_crate(TriggerJournalOp::GroupEnumCollected {
        group: g,
        radius,
        count,
    });
    core.unit_attrs
        .events
        .push(UnitBoundaryEvent::GroupEnumBoundary {
            group: g,
            kind: "in_range_counted",
            count_limit: Some(count_limit),
        });
    core.group_replace_members(g, members);
    Ok(null_slot())
}

pub(super) fn dispatch_q6(
    core: &mut TickExecCore,
    name: &str,
    args: &[Slot],
) -> Option<Result<Slot, NativeUnsupported>> {
    match name {
        // 19 名事件取值 native（全部经统一事件泵 0x6f1e5d90，未决⑦）。
        "GetBuyingUnit"
        | "GetChangingUnit"
        | "GetChangingUnitPrevOwner"
        | "GetDecayingUnit"
        | "GetDetectedUnit"
        | "GetEnteringUnit"
        | "GetLearningUnit"
        | "GetLeavingUnit"
        | "GetLevelingUnit"
        | "GetLoadedUnit"
        | "GetManipulatingUnit"
        | "GetResearchingUnit"
        | "GetRevivableUnit"
        | "GetRevivingUnit"
        | "GetSellingUnit"
        | "GetSummonedUnit"
        | "GetSummoningUnit"
        | "GetTrainedUnitType"
        | "GetTransportUnit" => {
            let is_int = name == "GetTrainedUnitType";
            let res = match pool_events::read_event_pump_slot(&mut core.unit_attrs, name) {
                pool_events::EventPumpRead::InactiveZero => {
                    Ok(if is_int { int_slot(0) } else { handle_slot(0) })
                }
                pool_events::EventPumpRead::Injected(v) => {
                    Ok(if is_int { int_slot(v) } else { handle_slot(v) })
                }
                pool_events::EventPumpRead::ActiveUnmapped => {
                    Err(unsupported(name, EVENT_FIELD_UNMAPPED))
                }
            };
            Some(res)
        }
        "GetFilterUnit" => Some(Ok(handle_slot(pool_events::get_filter_unit(
            &core.unit_attrs,
        )))),
        "GetPlayerUnitCount" => {
            let v = match player_slot(int_arg(args, 0)) {
                Some(slot) => core
                    .units
                    .values()
                    .filter(|r| !r.removed && r.owner == slot)
                    .count() as i32,
                None => 0,
            };
            Some(Ok(int_slot(v)))
        }
        "SetPlayerUnitsOwner" => {
            let Some(slot) = player_slot(int_arg(args, 0)) else {
                return Some(Ok(null_slot()));
            };
            pool_events::record_set_player_units_owner(
                &mut core.unit_attrs,
                slot,
                int_arg(args, 1),
            );
            Some(Err(unsupported(name, OWNER_BATCH_PENDING)))
        }
        "RestoreUnit" => {
            let gc_h = int_arg(args, 0);
            let mission = match text_arg(core, name, args, 1) {
                Ok(s) => s,
                Err(e) => return Some(Err(e)),
            };
            let key = match text_arg(core, name, args, 2) {
                Ok(s) => s,
                Err(e) => return Some(Err(e)),
            };
            let Some(slot) = player_slot(int_arg(args, 3)) else {
                return Some(Ok(handle_slot(0)));
            };
            let stored = core
                .cache_hashtable
                .gamecache(gc_h)
                .and_then(|gc| gc.get(StoredKind::Unit, &mission, &key))
                .and_then(|v| match v {
                    StoredValue::Unit(u) => Some(u),
                    _ => None,
                });
            let Some(stored_unit) = stored else {
                return Some(Ok(handle_slot(0)));
            };
            pool_events::record_restore_unit_request(
                &mut core.unit_attrs,
                gc_h,
                mission,
                key,
                stored_unit,
                slot,
                real_arg(args, 4),
                real_arg(args, 5),
                real_arg(args, 6),
            );
            Some(Err(unsupported(name, RESTORE_BODY_PENDING)))
        }
        "PlaceRandomUnit" => {
            let pool_h = int_arg(args, 0);
            let Some(slot) = player_slot(int_arg(args, 1)) else {
                return Some(Ok(handle_slot(0)));
            };
            let non_empty = core
                .unit_attrs
                .unit_pool(pool_h)
                .is_some_and(|p| !p.entries.is_empty());
            if !non_empty {
                return Some(Ok(handle_slot(0)));
            }
            pool_events::record_place_random_unit_request(
                &mut core.unit_attrs,
                pool_h,
                slot,
                real_arg(args, 2),
                real_arg(args, 3),
                real_arg(args, 4),
            );
            Some(Err(unsupported(name, PLACE_RANDOM_PENDING)))
        }
        "CreateUnitByName" => {
            let owner = player_slot(int_arg(args, 0));
            let uname = match text_arg(core, name, args, 1) {
                Ok(s) => s,
                Err(e) => return Some(Err(e)),
            };
            let Some(uid) = core.typed_unit_id(&uname) else {
                return Some(Ok(handle_slot(0)));
            };
            let h = core.create_unit_world_crate(
                owner,
                uid,
                real_arg(args, 2),
                real_arg(args, 3),
                real_arg(args, 4),
            );
            Some(Ok(handle_slot(h)))
        }
        "CreateUnitAtLocByName" => {
            let owner = player_slot(int_arg(args, 0));
            let uname = match text_arg(core, name, args, 1) {
                Ok(s) => s,
                Err(e) => return Some(Err(e)),
            };
            let loc_h = int_arg(args, 2);
            let Some(loc) = core.locations.get(&loc_h).copied() else {
                return Some(Ok(handle_slot(0)));
            };
            let Some(uid) = core.typed_unit_id(&uname) else {
                return Some(Ok(handle_slot(0)));
            };
            let h = core.create_unit_world_crate(owner, uid, loc.x, loc.y, real_arg(args, 3));
            Some(Ok(handle_slot(h)))
        }
        "SetUnitRescuable" => {
            let u = int_arg(args, 0);
            if let Some(slot) = player_slot(int_arg(args, 1)) {
                if unit_exists(core, u) {
                    pool_events::set_unit_rescuable(
                        &mut core.unit_attrs,
                        u,
                        slot,
                        bool_arg(args, 2),
                    );
                }
            }
            Some(Ok(null_slot()))
        }
        "SetUnitRescueRange" => {
            let u = int_arg(args, 0);
            if unit_exists(core, u) {
                pool_events::set_unit_rescue_range(&mut core.unit_attrs, u, real_arg(args, 1));
            }
            Some(Ok(null_slot()))
        }
        _ => None,
    }
}
