//! 单位状态与属性 native 族 140 名 JASS 分发桥（E-0318 U1–U8；2026-12-02 U2-W 纯消费写码窗）。
//!
//! 归档表＝`evidence/summaries/e0318-unit-static.txt`（Q2 21＋Q3 14＋Q4 36＋Q5 41＋Q6 28 = 140；
//! 其中 `UnitResetCooldown` 已由 `spell_natives.rs` 在链路前部接管以保留 E-0310 契约，本桥派发其余
//! 139 臂，合 140/140）。
//!
//! - 统一句柄门（U1）：单位/组/池/地点/玩家/缓存门失败一律静默（void 返 null、值入口返 0/0.0/false）；
//! - 未展开深核与未决项①..⑩：保留边界事件记录或返回具名 `NativeUnsupported`，不捏造公式。

mod q4;
mod q5_q6;

use crate::jass::slot_kind;
use crate::script_runtime::stream_vm::{NativeUnsupported, Slot};
use crate::script_runtime::tick_exec::{TickExecCore, PLAYER_HANDLE_BASE};
use crate::world_runtime::unit_attrs::{movement, state};

const STR_UNREACHABLE: &str = "JASS 串实参为运行期串堆 id（会话域不达桥——文本不可取）";
const STR_RESULT: &str = "native 返回串不在字面量串表（运行期串堆不达桥，无法 intern）";
pub(super) const FILTER_UNSUPPORTED: &str =
    "boolexpr vt+0x78 求值体未取（E-0211 P② 沿留——非空 filter 枚举界外）";
pub(super) const EVENT_FIELD_UNMAPPED: &str =
    "19 名事件取值具体事件对象字段偏移未展开（E-0318 未决⑦）";
pub(super) const FOG_DOMAIN_PENDING: &str =
    "战争迷雾/可见性内核未消费（E-0323 待消费，E-0318 Q5 门外不猜）";
pub(super) const RESTORE_BODY_PENDING: &str =
    "RestoreUnit 重建体 0x6f227cb0 未展开（E-0318 U8/未决⑨）";
pub(super) const PLACE_RANDOM_PENDING: &str =
    "PlaceRandomUnit 随机抽取核 0x6f222910 未展开（E-0318 未决⑨）";
pub(super) const OWNER_BATCH_PENDING: &str =
    "SetPlayerUnitsOwner 批量属主写原语 0x6f23e670 未展开（同 SetUnitOwner 策）";
pub(super) const RALLY_POINT_PENDING: &str =
    "GetUnitRallyPoint 集结能力核 0x6f3f9f00 未展开（E-0318 未决⑩）";
pub(super) const RALLY_UNIT_PENDING: &str =
    "GetUnitRallyUnit SEH 集结目标核 0x6f3fa1f0 未展开（E-0318 未决①）";
pub(super) const UNIT_NAME_PENDING: &str =
    "GetUnitName objdb 显示名表未集成（未显式注入 unit_name_override）";
pub(super) const UNIT_ID_TYPE_PENDING: &str = "IsUnitIdType 深体 n=168 未展开（E-0318 Q5）";
pub(super) const TRANSPORT_PENDING: &str =
    "IsUnitInTransport 装载核 0x6f4708c0 未展开（E-0318 Q5）";
pub(super) const REGION_PENDING: &str = "IsUnitInRegion 区域命中核 0x6f0427f0 未展开（E-0318 Q5）";

#[inline]
pub(super) fn int_arg(args: &[Slot], idx: usize) -> i32 {
    args.get(idx).map_or(0, |s| s.value)
}

#[inline]
pub(super) fn bool_arg(args: &[Slot], idx: usize) -> bool {
    args.get(idx).is_some_and(|s| s.value != 0)
}

#[inline]
pub(super) fn real_arg(args: &[Slot], idx: usize) -> f32 {
    args.get(idx)
        .map(|s| f32::from_bits(s.value as u32))
        .unwrap_or(0.0)
}

#[inline]
pub(super) fn null_slot() -> Slot {
    Slot { kind: 0, value: 0 }
}

#[inline]
pub(super) fn int_slot(v: i32) -> Slot {
    Slot {
        kind: slot_kind::INTEGER,
        value: v,
    }
}

#[inline]
pub(super) fn bool_slot(v: bool) -> Slot {
    Slot {
        kind: slot_kind::BOOLEAN,
        value: i32::from(v),
    }
}

#[inline]
pub(super) fn real_slot(v: f32) -> Slot {
    Slot {
        kind: slot_kind::REAL,
        value: v.to_bits() as i32,
    }
}

#[inline]
pub(super) fn handle_slot(h: i32) -> Slot {
    Slot {
        kind: slot_kind::HANDLE,
        value: h,
    }
}

#[inline]
pub(super) fn string_null_slot() -> Slot {
    Slot {
        kind: slot_kind::STRING,
        value: 0,
    }
}

pub(super) fn unsupported(name: &str, what: &'static str) -> NativeUnsupported {
    let anchor = crate::jass::native(name).map_or(0, |e| e.fn_va);
    NativeUnsupported {
        name: name.to_string(),
        what,
        anchor,
    }
}

pub(super) fn text_arg(
    core: &TickExecCore,
    name: &str,
    args: &[Slot],
    idx: usize,
) -> Result<String, NativeUnsupported> {
    match args.get(idx) {
        None => Ok(String::new()),
        Some(s) if s.kind == slot_kind::STRING => core
            .literal_text(s.value)
            .map(str::to_string)
            .ok_or_else(|| unsupported(name, STR_UNREACHABLE)),
        Some(_) => Ok(String::new()),
    }
}

pub(super) fn string_result(
    core: &TickExecCore,
    name: &str,
    text: &str,
) -> Result<Slot, NativeUnsupported> {
    core.literal_string_id(text)
        .map(|id| Slot {
            kind: slot_kind::STRING,
            value: id as i32,
        })
        .ok_or_else(|| unsupported(name, STR_RESULT))
}

pub(super) fn player_slot(handle: i32) -> Option<i32> {
    let slot = handle.checked_sub(PLAYER_HANDLE_BASE)?;
    (0..0x1000).contains(&slot).then_some(slot)
}

pub(super) fn unit_exists(core: &TickExecCore, unit: i32) -> bool {
    unit != 0 && core.units.contains_key(&unit)
}

/// 单位状态与属性 139 臂总分派入口（`UnitResetCooldown` 由链路前部 `spell_natives.rs` 接管）。
pub fn try_call_unit_attrs(
    core: &mut TickExecCore,
    name: &str,
    args: &[Slot],
) -> Option<Result<Slot, NativeUnsupported>> {
    if let Some(res) = dispatch_q2_q3(core, name, args) {
        return Some(res);
    }
    if let Some(res) = q4::dispatch_q4(core, name, args) {
        return Some(res);
    }
    if let Some(res) = q5_q6::dispatch_q5(core, name, args) {
        return Some(res);
    }
    q5_q6::dispatch_q6(core, name, args)
}

fn dispatch_q2_q3(
    core: &mut TickExecCore,
    name: &str,
    args: &[Slot],
) -> Option<Result<Slot, NativeUnsupported>> {
    let slot = match name {
        // ===== Q2（21 名）：位置、朝向、翼高、寻路、移动参数 =====
        "SetUnitPosition" => {
            let u = int_arg(args, 0);
            if unit_exists(core, u) {
                let pos = movement::set_unit_position(
                    &mut core.unit_attrs,
                    u,
                    real_arg(args, 1),
                    real_arg(args, 2),
                );
                core.write_back_unit_position(u, pos);
            }
            null_slot()
        }
        "SetUnitPositionLoc" => {
            let u = int_arg(args, 0);
            let loc_h = int_arg(args, 1);
            if let Some(loc) = core.locations.get(&loc_h).copied() {
                if unit_exists(core, u) {
                    let pos = movement::set_unit_position_loc(
                        &mut core.unit_attrs,
                        u,
                        loc_h,
                        [loc.x, loc.y],
                    );
                    core.write_back_unit_position(u, pos);
                }
            }
            null_slot()
        }
        "SetUnitX" => {
            let u = int_arg(args, 0);
            if let Some(cur) = core.unit_position(u) {
                let pos = movement::set_unit_x(&mut core.unit_attrs, u, cur, real_arg(args, 1));
                core.write_back_unit_position(u, pos);
            }
            null_slot()
        }
        "SetUnitY" => {
            let u = int_arg(args, 0);
            if let Some(cur) = core.unit_position(u) {
                let pos = movement::set_unit_y(&mut core.unit_attrs, u, cur, real_arg(args, 1));
                core.write_back_unit_position(u, pos);
            }
            null_slot()
        }
        "GetUnitFacing" => {
            let u = int_arg(args, 0);
            let deg = match core.units.get(&u) {
                Some(rec) => movement::get_unit_facing(&mut core.unit_attrs, u, rec.face),
                None => 0.0,
            };
            real_slot(deg)
        }
        "SetUnitFacing" => {
            let u = int_arg(args, 0);
            if unit_exists(core, u) {
                let deg = real_arg(args, 1);
                movement::set_unit_facing(&mut core.unit_attrs, u, deg);
                if let Some(rec) = core.units.get_mut(&u) {
                    rec.face = deg;
                }
            }
            null_slot()
        }
        "GetUnitFlyHeight" => {
            let u = int_arg(args, 0);
            let v = if unit_exists(core, u) {
                movement::get_unit_fly_height(&core.unit_attrs, u)
            } else {
                0.0
            };
            real_slot(v)
        }
        "SetUnitFlyHeight" => {
            let u = int_arg(args, 0);
            if unit_exists(core, u) {
                movement::set_unit_fly_height(
                    &mut core.unit_attrs,
                    u,
                    real_arg(args, 1),
                    real_arg(args, 2),
                );
            }
            null_slot()
        }
        "SetUnitPathing" => {
            let u = int_arg(args, 0);
            if unit_exists(core, u) {
                movement::set_unit_pathing(&mut core.unit_attrs, u, bool_arg(args, 1));
            }
            null_slot()
        }
        "GetUnitMoveSpeed" => {
            let u = int_arg(args, 0);
            let v = match core.units.get(&u) {
                Some(rec) => {
                    let (uid, is_hero) = (rec.unit_id, rec.hero.is_some());
                    movement::get_unit_move_speed(&mut core.unit_attrs, u, uid, is_hero)
                }
                None => 0.0,
            };
            real_slot(v)
        }
        "SetUnitMoveSpeed" => {
            let u = int_arg(args, 0);
            if unit_exists(core, u) {
                movement::set_unit_move_speed(&mut core.unit_attrs, u, real_arg(args, 1));
            }
            null_slot()
        }
        "GetUnitPropWindow" => {
            let u = int_arg(args, 0);
            let v = match core.units.get(&u) {
                Some(rec) => movement::get_unit_prop_window(&core.unit_attrs, u, rec.unit_id),
                None => 0.0,
            };
            real_slot(v)
        }
        "SetUnitPropWindow" => {
            let u = int_arg(args, 0);
            if unit_exists(core, u) {
                movement::set_unit_prop_window(&mut core.unit_attrs, u, real_arg(args, 1));
            }
            null_slot()
        }
        "GetUnitTurnSpeed" => {
            let u = int_arg(args, 0);
            let v = match core.units.get(&u) {
                Some(rec) => movement::get_unit_turn_speed(&core.unit_attrs, u, rec.unit_id),
                None => 0.0,
            };
            real_slot(v)
        }
        "SetUnitTurnSpeed" => {
            let u = int_arg(args, 0);
            if unit_exists(core, u) {
                movement::set_unit_turn_speed(&mut core.unit_attrs, u, real_arg(args, 1));
            }
            null_slot()
        }
        "GetUnitAcquireRange" => {
            let u = int_arg(args, 0);
            let v = match core.units.get(&u) {
                Some(rec) => {
                    let (uid, cur) = (rec.unit_id, rec.acquire_range);
                    movement::get_unit_acquire_range(&mut core.unit_attrs, u, uid, cur)
                }
                None => 0.0,
            };
            real_slot(v)
        }
        "GetUnitDefaultAcquireRange" => {
            let u = int_arg(args, 0);
            let v = core.units.get(&u).map_or(0.0, |r| {
                movement::get_unit_default_acquire_range(&core.unit_attrs, r.unit_id)
            });
            real_slot(v)
        }
        "GetUnitDefaultFlyHeight" => {
            let u = int_arg(args, 0);
            let v = core.units.get(&u).map_or(0.0, |r| {
                movement::get_unit_default_fly_height(&core.unit_attrs, r.unit_id)
            });
            real_slot(v)
        }
        "GetUnitDefaultMoveSpeed" => {
            let u = int_arg(args, 0);
            let v = match core.units.get(&u) {
                Some(rec) => {
                    let (uid, is_hero) = (rec.unit_id, rec.hero.is_some());
                    movement::get_unit_default_move_speed(&mut core.unit_attrs, u, uid, is_hero)
                }
                None => 0.0,
            };
            real_slot(v)
        }
        "GetUnitDefaultPropWindow" => {
            let u = int_arg(args, 0);
            let v = core.units.get(&u).map_or(0.0, |r| {
                movement::get_unit_default_prop_window(&core.unit_attrs, r.unit_id)
            });
            real_slot(v)
        }
        "GetUnitDefaultTurnSpeed" => {
            let u = int_arg(args, 0);
            let v = core.units.get(&u).map_or(0.0, |r| {
                movement::get_unit_default_turn_speed(&core.unit_attrs, r.unit_id)
            });
            real_slot(v)
        }
        // ===== Q3（13 臂；UnitResetCooldown 由 spell_natives.rs 优先接管）=====
        "GetUnitState" => {
            let u = int_arg(args, 0);
            let state_id = int_arg(args, 1);
            let v = if state_id < 4 {
                match core.units.get(&u) {
                    Some(rec) => {
                        let states = rec.states.clone();
                        state::get_unit_state(&mut core.unit_attrs, u, state_id, &states)
                    }
                    None => 0.0,
                }
            } else {
                0.0
            };
            real_slot(v)
        }
        "KillUnit" => {
            let u = int_arg(args, 0);
            if unit_exists(core, u) {
                state::kill_unit(&mut core.unit_attrs, u);
                if let Some(rec) = core.units.get_mut(&u) {
                    rec.states.insert(0, 0.0);
                }
                if let Some(w) = core.terrain_widget.widgets.get_mut(&u) {
                    let evs = w.set_life(0.0);
                    w.last_events = evs;
                }
            }
            null_slot()
        }
        "SetUnitInvulnerable" => {
            let u = int_arg(args, 0);
            if unit_exists(core, u) {
                state::set_unit_invulnerable(&mut core.unit_attrs, u, bool_arg(args, 1));
            }
            null_slot()
        }
        "PauseUnit" => {
            let u = int_arg(args, 0);
            if let Some(mut flags_5c) = core.units.get(&u).map(|r| r.flags_5c) {
                state::pause_unit(&mut core.unit_attrs, u, bool_arg(args, 1), &mut flags_5c);
                if let Some(rec) = core.units.get_mut(&u) {
                    rec.flags_5c = flags_5c;
                }
            }
            null_slot()
        }
        "IsUnitPaused" => {
            let u = int_arg(args, 0);
            let v = match core.units.get(&u) {
                Some(rec) => state::is_unit_paused(&mut core.unit_attrs, u, rec.flags_5c),
                None => false,
            };
            bool_slot(v)
        }
        "SetUnitExploded" => {
            let u = int_arg(args, 0);
            if let Some(mut flags_5c) = core.units.get(&u).map(|r| r.flags_5c) {
                state::set_unit_exploded(&mut core.unit_attrs, u, bool_arg(args, 1), &mut flags_5c);
                if let Some(rec) = core.units.get_mut(&u) {
                    rec.flags_5c = flags_5c;
                }
            }
            null_slot()
        }
        "SetUnitCreepGuard" => {
            let u = int_arg(args, 0);
            if unit_exists(core, u) {
                state::set_unit_creep_guard(&mut core.unit_attrs, u, bool_arg(args, 1));
            }
            null_slot()
        }
        "UnitSetConstructionProgress" => {
            let u = int_arg(args, 0);
            if unit_exists(core, u) {
                state::unit_set_construction_progress(&mut core.unit_attrs, u, int_arg(args, 1));
            }
            null_slot()
        }
        "UnitSetUsesAltIcon" => {
            let u = int_arg(args, 0);
            if unit_exists(core, u) {
                state::unit_set_uses_alt_icon(&mut core.unit_attrs, u, bool_arg(args, 1));
            }
            null_slot()
        }
        "UnitSuspendDecay" => {
            let u = int_arg(args, 0);
            if let Some(flags_5c) = core.units.get(&u).map(|r| r.flags_5c) {
                state::unit_suspend_decay(&mut core.unit_attrs, u, bool_arg(args, 1), flags_5c);
            }
            null_slot()
        }
        "SetUnitUseFood" => {
            let u = int_arg(args, 0);
            if let Some((owner, uid)) = core.units.get(&u).map(|r| (r.owner, r.unit_id)) {
                if let Some(delta) =
                    state::set_unit_use_food(&mut core.unit_attrs, u, bool_arg(args, 1), owner, uid)
                {
                    core.adjust_player_food_used(owner, delta);
                }
            }
            null_slot()
        }
        "UnitDamagePoint" => {
            let u = int_arg(args, 0);
            let ok = if unit_exists(core, u) {
                state::unit_damage_point(
                    &mut core.unit_attrs,
                    u,
                    real_arg(args, 1),
                    real_arg(args, 2),
                    real_arg(args, 3),
                    real_arg(args, 4),
                    real_arg(args, 5),
                    bool_arg(args, 6),
                    bool_arg(args, 7),
                    int_arg(args, 8),
                    int_arg(args, 9),
                    int_arg(args, 10),
                )
            } else {
                false
            };
            bool_slot(ok)
        }
        "UnitDamageTarget" => {
            let u = int_arg(args, 0);
            let target = int_arg(args, 1);
            let ok = if unit_exists(core, u) {
                let valid_widget = target != 0
                    && (core.units.contains_key(&target)
                        || core.terrain_widget.widgets.contains_key(&target));
                state::unit_damage_target(
                    &mut core.unit_attrs,
                    u,
                    target,
                    valid_widget,
                    real_arg(args, 2),
                    bool_arg(args, 3),
                    bool_arg(args, 4),
                    int_arg(args, 5),
                    int_arg(args, 6),
                    int_arg(args, 7),
                )
            } else {
                false
            };
            bool_slot(ok)
        }
        _ => return None,
    };
    Some(Ok(slot))
}
