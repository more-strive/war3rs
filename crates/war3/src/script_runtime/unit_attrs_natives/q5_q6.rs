//! E-0318 Q5（41 名）＋ Q6（28 名）谓词、型别、睡眠、组、事件泵与恢复 JASS 分发。

use crate::math::softfloat::soft_add;
use crate::script_runtime::stream_vm::{NativeBridge, NativeUnsupported, Slot};
use crate::script_runtime::tick_exec::{
    FilterVerdict, GroupEnumStation, GroupFinish, TickExecCore, TriggerJournalOp,
};
use crate::world_runtime::cache_hashtable::{StoredKind, StoredValue};
use crate::world_runtime::unit_attrs::{
    appearance, pool_events, predicates, unit_attrs_va, UnitBoundaryEvent, CTX_FILTER_SLOT,
};

use super::{
    bool_arg, bool_slot, handle_slot, int_arg, int_slot, null_slot, player_slot, real_arg,
    real_slot, text_arg, unit_exists, unsupported, EVENT_FIELD_UNMAPPED, FOG_DOMAIN_PENDING,
    OWNER_BATCH_PENDING, TRANSPORT_PENDING, UNIT_ID_TYPE_PENDING,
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
                    // V2：掩码恒取 whichPlayer 域根 type0 槽，测属主位。
                    let mask = core.alliance_mask(slot, 0);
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
                    let mask = core.alliance_mask(slot, 0);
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
        "IsUnitDetected" => {
            let u = int_arg(args, 0);
            let v = match (core.units.get(&u), player_slot(int_arg(args, 1))) {
                (Some(_), Some(slot)) => {
                    core.unit_attrs.push_trace(
                        "detect_core",
                        unit_attrs_va::DETECT_CORE,
                        u,
                        &[slot as u32, (-1i32) as u32],
                    );
                    let bits = core.unit_attrs.record(u).map_or(0, |r| r.detected_players);
                    predicates::is_unit_detected(bits, slot)
                }
                _ => false,
            };
            Some(Ok(bool_slot(v)))
        }
        "IsUnitMasked" => {
            let u = int_arg(args, 0);
            let v = match (core.unit_position(u), player_slot(int_arg(args, 1))) {
                (Some([x, y]), Some(slot)) => {
                    core.unit_attrs.push_trace(
                        "fog_cell",
                        unit_attrs_va::FOG_CELL,
                        u,
                        &[x.to_bits(), y.to_bits()],
                    );
                    let pmask = 1u32 << (slot as u32 & 15);
                    core.unit_attrs
                        .push_trace("fog_core", unit_attrs_va::FOG_CORE, u, &[pmask]);
                    let dom = core.terrain_widget.terrain.domain();
                    let (cx, cy) = dom.clamp_xy(x, y);
                    predicates::is_unit_masked(&core.camera_fog.fog_map, cx, cy, slot)
                }
                _ => false,
            };
            Some(Ok(bool_slot(v)))
        }
        "IsUnitInvisible" => {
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
            let Some([x, y]) = core.unit_position(u) else {
                return Some(Ok(bool_slot(false)));
            };
            // E-0318 Q5: the unit position wrapper calls the IsPointInRegion core.
            let domain = core.terrain_widget.terrain.domain();
            let hit = core.player_trig_geom.geom.is_point_in_region(
                region,
                x,
                y,
                domain.min_x,
                domain.min_y,
            );
            Some(Ok(bool_slot(hit)))
        }
        "IsUnitIdType" => {
            // 参数域外保留具名拒（audit 口径），两实参在域内走真分派（V2 / E13）。
            if args.len() < 2 {
                return Some(Err(unsupported(name, UNIT_ID_TYPE_PENDING)));
            }
            let v =
                predicates::is_unit_id_type(&core.unit_attrs, int_arg(args, 0), int_arg(args, 1));
            Some(Ok(bool_slot(v)))
        }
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
        // 过滤式经 is-a `bExp` 门（E-0211 增补Z C7／Z6）：null／不可达／非 bExp 族
        // ＝置空全收；无叶复合式臂内精确求值（假＝空组重建）；含叶＝逐候选压槽 7
        // 同步调 JASS 过滤函数——VM 在场走续体通道（E-0211 增补Z U1 闭合）、不在场
        // ＝结构化拒，零副作用。
        "GroupEnumUnitsInRect" => {
            let g = int_arg(args, 0);
            let r_h = int_arg(args, 1);
            let filter = int_arg(args, 2);
            if !core.groups_contains(g) {
                return Some(Ok(null_slot()));
            }
            let Some(rect) = core.rects().get(&r_h).copied() else {
                return Some(Ok(null_slot()));
            };
            let collect = |core: &mut TickExecCore| -> Vec<i32> {
                core.units
                    .iter()
                    .filter(|(_, r)| !r.removed)
                    .filter(|(h, r)| {
                        let [ux, uy] = core.unit_position(**h).unwrap_or([r.x, r.y]);
                        ux >= rect.min_x && ux <= rect.max_x && uy >= rect.min_y && uy <= rect.max_y
                    })
                    .map(|(h, _)| *h)
                    .collect()
            };
            let members = match core.filter_in_arm(filter) {
                FilterVerdict::Blocked(e) => return Some(Err(unsupported(name, e.what))),
                FilterVerdict::PerCandidate => {
                    let candidates = collect(core);
                    return Some(core.enum_start_in_arm(
                        Box::new(GroupEnumStation::new(
                            "GroupEnumUnitsInRect",
                            crate::jass::native("GroupEnumUnitsInRect").map_or(0, |e| e.fn_va),
                            g,
                            GroupFinish::Members {
                                boundary: "in_rect",
                            },
                        )),
                        filter,
                        candidates,
                    ));
                }
                FilterVerdict::Once(pass) => {
                    let members = collect(core);
                    if pass {
                        members
                    } else {
                        Vec::new()
                    }
                }
            };
            core.unit_attrs
                .events
                .push(UnitBoundaryEvent::GroupEnumBoundary {
                    group: g,
                    kind: "in_rect",
                    count_limit: None,
                });
            core.group_replace_members(g, members);
            Some(Ok(null_slot()))
        }
        "GroupEnumUnitsInRectCounted" => {
            let g = int_arg(args, 0);
            let r_h = int_arg(args, 1);
            let filter = int_arg(args, 2);
            let count_limit = int_arg(args, 3);
            if !core.groups_contains(g) {
                return Some(Ok(null_slot()));
            }
            let Some(rect) = core.rects().get(&r_h).copied() else {
                return Some(Ok(null_slot()));
            };
            let candidates: Vec<i32> = core
                .units
                .iter()
                .filter(|(_, r)| !r.removed)
                .filter(|(h, r)| {
                    let [ux, uy] = core.unit_position(**h).unwrap_or([r.x, r.y]);
                    ux >= rect.min_x && ux <= rect.max_x && uy >= rect.min_y && uy <= rect.max_y
                })
                .map(|(h, _)| *h)
                .collect();
            Some(apply_counted_enum(
                core,
                name,
                g,
                filter,
                count_limit,
                candidates,
                "in_rect_counted",
                None,
            ))
        }
        "GroupEnumUnitsOfType" | "GroupEnumUnitsOfTypeCounted" => {
            let g = int_arg(args, 0);
            let type_name = match text_arg(core, name, args, 1) {
                Ok(s) => s,
                Err(e) => return Some(Err(e)),
            };
            let filter = int_arg(args, 2);
            let counted = name == "GroupEnumUnitsOfTypeCounted";
            if !core.groups_contains(g) {
                return Some(Ok(null_slot()));
            }
            let tid = core.typed_unit_id(&type_name).unwrap_or(0);
            let candidates: Vec<i32> = if tid == 0 {
                Vec::new()
            } else {
                core.units
                    .iter()
                    .filter(|(_, r)| !r.removed && r.unit_id == tid)
                    .map(|(h, _)| *h)
                    .collect()
            };
            if counted {
                let count_limit = int_arg(args, 3);
                return Some(apply_counted_enum(
                    core,
                    name,
                    g,
                    filter,
                    count_limit,
                    candidates,
                    "of_type_counted",
                    None,
                ));
            }
            // 过滤式口径同 InRect（置空全收；无叶复合式精确求值——假＝空组；含叶＝
            // VM 在场逐候选续体、不在场结构化拒，零副作用）。
            let members = match core.filter_in_arm(filter) {
                FilterVerdict::Blocked(e) => return Some(Err(unsupported(name, e.what))),
                FilterVerdict::PerCandidate => {
                    return Some(core.enum_start_in_arm(
                        Box::new(GroupEnumStation::new(
                            "GroupEnumUnitsOfType",
                            crate::jass::native("GroupEnumUnitsOfType").map_or(0, |e| e.fn_va),
                            g,
                            GroupFinish::Members {
                                boundary: "of_type",
                            },
                        )),
                        filter,
                        candidates,
                    ));
                }
                FilterVerdict::Once(pass) => {
                    if pass {
                        candidates
                    } else {
                        Vec::new()
                    }
                }
            };
            core.unit_attrs
                .events
                .push(UnitBoundaryEvent::GroupEnumBoundary {
                    group: g,
                    kind: "of_type",
                    count_limit: None,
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
    let r2 = radius * radius;
    let candidates: Vec<i32> = core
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
    let res = apply_counted_enum(
        core,
        name,
        g,
        filter,
        count_limit,
        candidates,
        "in_range_counted",
        Some(radius),
    );
    if res.is_ok() {
        let count = core.groups().get(&g).map_or(0, |grp| grp.members.len()) as i32;
        core.journal_push_crate(TriggerJournalOp::GroupEnumCollected {
            group: g,
            radius,
            count,
        });
    }
    res
}

/// `*Counted` 枚举终端 `0x6f2162f0`（V3 / ⑦④）：逐候选
/// 「先判上限（`cap != 0 && count >= cap` 无符号早退；上限 0 与 -1 均不限）
/// → 压 ctx 槽 7 → filter `vt+0x78` → 组 contains 去重（命中不入计数）
/// → inc → 弹槽（flag=1 释放）」。
///
/// filter 判位＝压槽 7 之后（E-0211 增补Z C7／Z6：null／不可达／非 `bExp` 族＝置空
/// 全过；无叶复合式臂内精确求值）；**含叶**＝须同步调 JASS 过滤函数——VM 在场走
/// 逐候选续体（自首件〔槽 7 已压〕接手——E-0211 增补Z U1 闭合）、不在场＝结构化拒，
/// 拒前先弹槽〔零残留〕。候选为空时 filter 不被求值（引擎同形——逐候选才调）。
/// `collected_radius`＝收尾后补 journal `GroupEnumCollected`（半径两站）。
#[allow(clippy::too_many_arguments)]
fn apply_counted_enum(
    core: &mut TickExecCore,
    name: &str,
    g: i32,
    filter: i32,
    count_limit: i32,
    candidates: Vec<i32>,
    kind: &'static str,
    collected_radius: Option<f32>,
) -> Result<Slot, NativeUnsupported> {
    let unlimited = count_limit <= 0;
    let mut count = 0i32;
    let base: Vec<i32> = core
        .groups()
        .get(&g)
        .map(|grp| grp.members.clone())
        .unwrap_or_default();
    let mut members = base.clone();
    let mut rest = candidates.into_iter();
    while let Some(h) = rest.next() {
        if !unlimited && count >= count_limit {
            break;
        }
        core.unit_attrs.ctx_push(CTX_FILTER_SLOT, h);
        let pass = match core.filter_verdict_in_arm(filter) {
            Some(Err(e)) => {
                if core.vm_attended() {
                    // 含叶、VM 在场：自本件（槽 7 已压）起逐候选续体——去重基线＝
                    // 调用时既有成员（首件即遇叶，`members` 尚未增）。
                    let mut station = GroupEnumStation::new(
                        name,
                        crate::jass::native(name).map_or(0, |e| e.fn_va),
                        g,
                        GroupFinish::Members { boundary: kind },
                    )
                    .counted(count_limit, base);
                    if let Some(radius) = collected_radius {
                        station = station.collected(radius);
                    }
                    return core.enum_start_entered_in_arm(
                        Box::new(station),
                        filter,
                        rest.collect(),
                        h,
                    );
                }
                core.unit_attrs.ctx_pop(CTX_FILTER_SLOT, true);
                return Err(unsupported(name, e.what));
            }
            Some(Ok(v)) => v,
            None => true,
        };
        if pass && !members.contains(&h) {
            members.push(h);
            count += 1;
        }
        core.unit_attrs.ctx_pop(CTX_FILTER_SLOT, true);
    }
    core.unit_attrs
        .events
        .push(UnitBoundaryEvent::GroupEnumBoundary {
            group: g,
            kind,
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
            &mut core.unit_attrs,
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
            let x = real_arg(args, 4);
            let y = real_arg(args, 5);
            let facing_rad = pool_events::record_restore_unit_request(
                &mut core.unit_attrs,
                gc_h,
                mission,
                key,
                stored_unit,
                slot,
                x,
                y,
                real_arg(args, 6),
            );
            // V5 / ⑨：名称解析失败（0x6f214680 返 0）→ 不重建、返 0。名称取自存编单位的
            // 型别（缓存存编＝单位句柄，还原其 `unit_id`；已不在册则退句柄值本身）。
            let stored_type = core
                .units
                .get(&stored_unit)
                .map(|r| r.unit_id)
                .unwrap_or(stored_unit);
            if core.typed_unit_name_of_id(stored_type).is_none() {
                return Some(Ok(handle_slot(0)));
            }
            pool_events::record_restore_unit_rebuild(
                &mut core.unit_attrs,
                stored_unit,
                slot,
                x,
                y,
                facing_rad,
            );
            // E-0336 增补（UANIM-EV6）面② C-EV6-2＋消费注记五沿留⑤接线（R209，2026-12-09）：
            // `RestoreUnit` 经 `0x6f227d20@0x6f227d92` 直调共享建单位体 `FUN_6f65a140`
            // （无 `FUN_6f630f20` 包装、无尾站 `vt[0x8c](4,0,0)`），**严禁**
            // 调 `core.mark_creation_station(h)` 复用 `create_station`；登记进直调无尾站
            // 并行队列（`UnitAttrState::direct_birth_stand_pending`，载荷自 SLK 类型表
            // 填充），呈现宿主 `take_requests` 消费后只跑 `request_birth_stand(&media, true)`
            // （保持深 2、首帧 birth(0)＝E3-2 真字节）。
            let h = core.create_unit_world_crate(Some(slot), stored_type, x, y, facing_rad);
            core.mark_direct_birth_station(h);
            Some(Ok(handle_slot(h)))
        }
        "PlaceRandomUnit" => {
            let pool_h = int_arg(args, 0);
            let Some(slot) = player_slot(int_arg(args, 1)) else {
                return Some(Ok(handle_slot(0)));
            };
            let entries = match core.unit_attrs.unit_pool(pool_h) {
                Some(p) if !p.entries.is_empty() => p.entries.clone(),
                _ => return Some(Ok(handle_slot(0))),
            };
            let x = real_arg(args, 2);
            let y = real_arg(args, 3);
            let facing_rad = pool_events::record_place_random_unit_request(
                &mut core.unit_attrs,
                pool_h,
                slot,
                x,
                y,
                real_arg(args, 4),
            );
            let mut total = 0.0_f32;
            for (_, weight) in &entries {
                total = soft_add(total, *weight);
            }
            // V6 / ⑨：阈值 ∈ [0, 总权)。会话 `GetRandomReal(0, total)` 的值域即
            // `[0, total)`（E-0253 增补二·6：`*a + span × u`，槽 `[0x6fbb81d0]`
            // 运行期＝−1.0f）——抽得的原值即阈值，不再折回。
            let threshold = if total > 0.0 {
                let draw = NativeBridge::try_call(
                    core,
                    "GetRandomReal",
                    &[real_slot(0.0), real_slot(total)],
                );
                match draw {
                    Ok(slot_real) => f32::from_bits(slot_real.value as u32),
                    Err(_) => 0.0,
                }
            } else {
                0.0
            };
            core.unit_attrs.push_trace(
                "pool_threshold",
                unit_attrs_va::POOL_THRESHOLD,
                pool_h,
                &[total.to_bits(), threshold.to_bits()],
            );
            let unit_id =
                pool_events::place_random_select(&mut core.unit_attrs, pool_h, &entries, threshold);
            // E-0336 增补（UANIM-EV6）面② F2-4/C-EV6-2：`PlaceRandomUnit` 池抽取体
            // `FUN_6f222910@0x6f2229ef` E8 直调 `FUN_6f630f20`（带尾站 `(4,0,0)`）⇒ 接入创建站登记。
            let h = core.create_unit_world_crate(Some(slot), unit_id, x, y, facing_rad);
            core.mark_creation_station(h);
            Some(Ok(handle_slot(h)))
        }
        "CreateUnitByName" => {
            // E-0336 增补（UANIM-EV6）面① F1-1..F1-3/C-EV6-1（`0x6f1defd0`，勘正 EV5 摘要 L594/607）：
            // 先经 `FUN_6f1c2870` 串→id（miss 返 -1 ⇒ 直返 0、零动画请求），成功覆 `[ebp+0xc]` 尾跳
            // `0x6f1deef0`（`CreateUnit` → `FUN_6f630f20`）⇒ 接入同一 `mark_creation_station(h)`。
            let uname = match text_arg(core, name, args, 1) {
                Ok(s) => s,
                Err(e) => return Some(Err(e)),
            };
            let Some(uid) = core.typed_unit_id(&uname) else {
                return Some(Ok(handle_slot(0)));
            };
            let owner = player_slot(int_arg(args, 0));
            let h = core.create_unit_world_crate(
                owner,
                uid,
                real_arg(args, 2),
                real_arg(args, 3),
                real_arg(args, 4),
            );
            core.mark_creation_station(h);
            Some(Ok(handle_slot(h)))
        }
        "CreateUnitAtLocByName" => {
            // E-0336 增补（UANIM-EV6）面① F1-1..F1-3/C-EV6-1（`0x6f1defa0`，勘正 EV5 摘要 L594/607）：
            // 串→id 门（`FUN_6f1c2870`）**先于** `loc` 门（`FUN_6f1d0010`）与 `player` 门（`FUN_6f1d03d0`）；
            // 失败返 0、零动画请求；成功覆 `[ebp+0xc]` 尾跳 `0x6f1def50`（`CreateUnitAtLoc`）→ `FUN_6f630f20`
            // ⇒ 接入同一 `mark_creation_station(h)`。
            let uname = match text_arg(core, name, args, 1) {
                Ok(s) => s,
                Err(e) => return Some(Err(e)),
            };
            let Some(uid) = core.typed_unit_id(&uname) else {
                return Some(Ok(handle_slot(0)));
            };
            let loc_h = int_arg(args, 2);
            let Some(loc) = core.locations.get(&loc_h).copied() else {
                return Some(Ok(handle_slot(0)));
            };
            let owner = player_slot(int_arg(args, 0));
            let h = core.create_unit_world_crate(owner, uid, loc.x, loc.y, real_arg(args, 3));
            core.mark_creation_station(h);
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
