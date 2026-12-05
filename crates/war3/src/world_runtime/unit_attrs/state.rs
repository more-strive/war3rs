//! E-0318 Q3（14 名 + T24 邻接）：生命状态面（U4）与伤害入口（U5）。

use std::collections::BTreeMap;

use crate::world_runtime::damage::{
    damage_va, unit_damage_point as damage_entry_point, unit_damage_target as damage_entry_target,
    DamageHost, DeferredAreaRequest, ImmediateAreaRequest, ReceiveDamageCall, ReceiveDamageOutcome,
    UnitRef, WidgetDamageData, WidgetRef,
};

use super::{
    provider_publish, unit_attrs_va, unit_field_bits, unit_flags_5c, UnitAttrState,
    UnitBoundaryEvent,
};

/// `GetUnitState`（`0x6f1e6600`，U4 / T08）：
/// 有符号 `< 4` 预检 → 单位门（调用方保证）→ 无符号 `(state_id as u32) < 4` → `0x6f669b40`；
/// `>= 4` 与负数一律短路返回 `0.0f` 且不调转换器。
pub fn get_unit_state(
    state: &mut UnitAttrState,
    unit: i32,
    state_id: i32,
    unit_states: &BTreeMap<i32, f32>,
) -> f32 {
    if state_id >= 4 || (state_id as u32) >= 4 {
        return 0.0;
    }
    let val = unit_states.get(&state_id).copied().unwrap_or(0.0);
    state.push_trace(
        "unit_state_convert",
        unit_attrs_va::UNIT_STATE_CONVERT,
        unit,
        &[state_id as u32, val.to_bits()],
    );
    val
}

/// `KillUnit`（`0x6f1efcd0`，U4 / T15）：无 tag 门，直派 `vt+0x124(0.0f)`；
/// 追加 E-0264 增补⑥ 死亡退订衔接（两侧发布体站只退订、句柄清零，不清属性值）。
pub fn kill_unit(state: &mut UnitAttrState, unit: i32) {
    state.push_trace("vt_124", 0x124, unit, &[0.0_f32.to_bits()]);
    state.push_event(UnitBoundaryEvent::SetLife { unit, life: 0.0 });
    provider_publish::death_unsubscribe(state, unit);
}

/// `SetUnitInvulnerable`（`0x6f1f7690`，U4 / T15）：tag 门 → `vt+0xa8(flag)`。
pub fn set_unit_invulnerable(state: &mut UnitAttrState, unit: i32, flag: bool) {
    if !state.check_tag_gate(unit) {
        return;
    }
    state.push_trace("vt_a8", 0xa8, unit, &[u32::from(flag)]);
    state.record_or_default_mut(unit).invulnerable = flag;
    state.push_event(UnitBoundaryEvent::SetInvulnerable { unit, flag });
}

/// `PauseUnit`（`0x6f1f1b20`，U4）：
/// tag 门 → `0x6f67a040` / `0x6f67a090` → 尾跳 `0x6f3599f0`，同步 `flags_5c` bit21。
pub fn pause_unit(state: &mut UnitAttrState, unit: i32, flag: bool, flags_5c: &mut u32) {
    if !state.check_tag_gate(unit) {
        return;
    }
    let branch_va = if flag {
        unit_attrs_va::PAUSE_TRUE
    } else {
        unit_attrs_va::PAUSE_FALSE
    };
    state.push_trace("pause_branch", branch_va, unit, &[u32::from(flag)]);
    state.push_trace("pause_tail", unit_attrs_va::PAUSE_TAIL, unit, &[]);
    if flag {
        *flags_5c |= unit_flags_5c::PAUSED;
    } else {
        *flags_5c &= !unit_flags_5c::PAUSED;
    }
    state.push_event(UnitBoundaryEvent::PauseUnit { unit, flag });
}

/// `IsUnitPaused`（`0x6f1e8bc0`，U4 / T12）：tag 门 → `[+0x5c] >> 21 & 1`。
pub fn is_unit_paused(state: &mut UnitAttrState, unit: i32, flags_5c: u32) -> bool {
    if !state.check_tag_gate(unit) {
        return false;
    }
    (flags_5c & unit_flags_5c::PAUSED) != 0
}

/// `SetUnitExploded`（`0x6f1f7480`，U4 / T11）：tag 门 → `[+0x5c] |= 0x2000` / `&= ~0x2000`。
pub fn set_unit_exploded(state: &mut UnitAttrState, unit: i32, flag: bool, flags_5c: &mut u32) {
    if !state.check_tag_gate(unit) {
        return;
    }
    if flag {
        *flags_5c |= unit_flags_5c::EXPLODED;
    } else {
        *flags_5c &= !unit_flags_5c::EXPLODED;
    }
}

/// `SetUnitCreepGuard`（`0x6f1f7450`，U4 / T11）：`[+0x60] |= 4` / `&= ~4`。
pub fn set_unit_creep_guard(state: &mut UnitAttrState, unit: i32, flag: bool) {
    let rec = state.record_or_default_mut(unit);
    if flag {
        rec.flags_60 |= unit_field_bits::FLAGS_60_CREEP_GUARD;
    } else {
        rec.flags_60 &= !unit_field_bits::FLAGS_60_CREEP_GUARD;
    }
}

/// `UnitSetConstructionProgress`（`0x6f1fb290`，U4 / T10）：
/// **无符号** `min(progress as u32, 100)`（`-1 → 100`、`150 → 100`、`50 → 50`、`0 → 0`）→ `0x6f471810`。
pub fn unit_set_construction_progress(state: &mut UnitAttrState, unit: i32, progress: i32) -> u32 {
    let clamped = (progress as u32).min(100);
    state.push_trace(
        "construction_progress",
        unit_attrs_va::CONSTRUCTION_PROGRESS,
        unit,
        &[clamped],
    );
    state.record_or_default_mut(unit).construction_progress = clamped;
    state.push_event(UnitBoundaryEvent::ConstructionProgress { unit, clamped });
    clamped
}

/// `UnitSetUsesAltIcon`（`0x6f1fb310`，U4 / T11）：`[+0x280] |= 0x200` / `&= ~0x200`。
pub fn unit_set_uses_alt_icon(state: &mut UnitAttrState, unit: i32, flag: bool) {
    let rec = state.record_or_default_mut(unit);
    if flag {
        rec.flags_280 |= unit_field_bits::FLAGS_280_ALT_ICON;
    } else {
        rec.flags_280 &= !unit_field_bits::FLAGS_280_ALT_ICON;
    }
}

/// `UnitSuspendDecay`（`0x6f1fb3d0`，U4）：
/// 前置 `([+0x5c] & 0xc00) != 0 && ([+0x5c] & 0x100) != 0`；
/// `suspend == false` 时派 `0xd015a` / `0xd0159` → 尾跳 `0x6f6607d0`。
pub fn unit_suspend_decay(
    state: &mut UnitAttrState,
    unit: i32,
    suspend: bool,
    flags_5c: u32,
) -> bool {
    let decay_active = (flags_5c & unit_flags_5c::DECAY_MASK_C00) != 0
        && (flags_5c & unit_flags_5c::DECAY_GUARD_100) != 0;
    if !decay_active {
        return false;
    }
    let msg = if !suspend { Some(0x000d_015a) } else { None };
    state.push_trace(
        "suspend_decay_tail",
        unit_attrs_va::SUSPEND_DECAY_TAIL,
        unit,
        &[u32::from(suspend), msg.unwrap_or(0)],
    );
    state.record_or_default_mut(unit).decay_suspended = suspend;
    state.push_event(UnitBoundaryEvent::SuspendDecay {
        unit,
        suspend,
        dispatched_msg: msg,
    });
    true
}

/// `SetUnitUseFood`（`0x6f1f7b40`，U4 / E-0256）：
/// 幂等门 `([+0x64] & 0x200) != 0`；翻转时切 `0x300` 位，经 `0x6f668890`/`0x6f662960`/`0x6f23dac0`
/// 返回需要施加给属主玩家的 `RESOURCE_FOOD_USED` 差值（未翻转返回 `None`）。
pub fn set_unit_use_food(
    state: &mut UnitAttrState,
    unit: i32,
    use_food: bool,
    owner_slot: i32,
    unit_id: i32,
) -> Option<i32> {
    let food_used = state.type_data_of(unit_id).map_or(0, |t| t.food_used);
    let active =
        (state.record_or_default_mut(unit).flags_64 & unit_field_bits::FLAGS_64_FOOD_ACTIVE) != 0;
    if use_food == active {
        return None;
    }
    let rec = state.record_or_default_mut(unit);
    if use_food {
        rec.flags_64 |= unit_field_bits::FLAGS_64_FOOD_MASK;
    } else {
        rec.flags_64 &= !unit_field_bits::FLAGS_64_FOOD_MASK;
    }
    let delta = if use_food { food_used } else { -food_used };
    state.push_trace(
        "food_owner_state",
        unit_attrs_va::FOOD_OWNER_STATE,
        unit,
        &[owner_slot as u32],
    );
    state.push_trace(
        "food_used",
        unit_attrs_va::FOOD_USED_TAIL,
        unit,
        &[food_used as u32],
    );
    state.push_trace(
        "food_commit",
        unit_attrs_va::FOOD_DELTA_COMMIT,
        owner_slot,
        &[delta as u32],
    );
    state.push_event(UnitBoundaryEvent::FoodDelta {
        unit,
        owner_slot,
        delta,
    });
    Some(delta)
}

/// `UnitResetCooldown`（`0x6f1fb270`，T19 尾跳 `0x6f471690` 步迹函数；
/// 生产桥仍由 `spell_natives.rs` 优先接管以保持 E-0310 契约不变）。
pub fn unit_reset_cooldown_trace(state: &mut UnitAttrState, unit: i32) {
    state.push_trace(
        "reset_cooldown_tail",
        unit_attrs_va::RESET_COOLDOWN_TAIL,
        unit,
        &[],
    );
}

/// `UnitApplyTimedLife`（`0x6f1fa950`，K-1 归 Timer 桶不计入 140，保留 T24 邻接契约函数）：
/// 调 `0x6f46e1f0(duration, buff_id)`；若 `[+0x64] & 0x200 != 0`，经 `vt+0xec` → `0x6f1c3330` →
/// `0x6f662960` 取负 → `0x6f23dac0(-food)` 并清 `0x300`；无 `0x200` 位短路。
pub fn apply_timed_life_adjacent(
    state: &mut UnitAttrState,
    unit: i32,
    owner_slot: i32,
    unit_id: i32,
    buff_id: i32,
    duration: f32,
) -> Option<i32> {
    state.push_trace(
        "timed_life_apply",
        unit_attrs_va::TIMED_LIFE_APPLY,
        unit,
        &[duration.to_bits(), buff_id as u32],
    );
    let has_food =
        (state.record_or_default_mut(unit).flags_64 & unit_field_bits::FLAGS_64_FOOD_ACTIVE) != 0;
    let food_delta = if has_food {
        let food = state.type_data_of(unit_id).map_or(0, |t| t.food_used);
        let neg = -food;
        state.push_trace("vt_ec", 0xec, unit, &[owner_slot as u32]);
        state.push_trace(
            "player_from_slot",
            unit_attrs_va::PLAYER_FROM_SLOT,
            owner_slot,
            &[],
        );
        state.push_trace(
            "food_used",
            unit_attrs_va::FOOD_USED_TAIL,
            unit,
            &[food as u32],
        );
        state.push_trace(
            "food_commit",
            unit_attrs_va::FOOD_DELTA_COMMIT,
            owner_slot,
            &[neg as u32],
        );
        state.record_or_default_mut(unit).flags_64 &= !unit_field_bits::FLAGS_64_FOOD_MASK;
        Some(neg)
    } else {
        None
    };
    state.push_event(UnitBoundaryEvent::TimedLifeAdjacent {
        unit,
        buff_id,
        duration,
        food_delta,
    });
    food_delta
}

/// 伤害入口记录宿主（U5，复用 E-0240 `world_runtime::damage` 入口契约；域内公式留未决⑥不猜）。
pub struct RecordingDamageHost<'a> {
    state: &'a mut UnitAttrState,
    /// 单位门 `0x6f1d1550` 语义：句柄非 0 且等于 `valid_unit` 才解析成功。
    valid_unit: i32,
    /// widget 门 `0x6f1d17d0` 语义：`Some((句柄, 数据))` 才解析成功。
    valid_widget: Option<(i32, WidgetDamageData)>,
}

impl DamageHost for RecordingDamageHost<'_> {
    fn resolve_unit(&mut self, handle: u32) -> Option<UnitRef> {
        if handle != 0 && handle as i32 == self.valid_unit {
            Some(UnitRef::new(handle))
        } else {
            None
        }
    }

    fn resolve_widget(&mut self, handle: u32) -> Option<WidgetRef> {
        self.valid_widget
            .filter(|(h, _)| *h as u32 == handle)
            .map(|(h, _)| WidgetRef::new(h as u32))
    }

    fn receive_damage(
        &mut self,
        target: WidgetRef,
        call: ReceiveDamageCall,
    ) -> ReceiveDamageOutcome {
        let p = &call.packet;
        self.state.push_trace(
            "vt_120",
            0x120,
            target.get() as i32,
            &[
                p.source.get(),
                p.weapon_type,
                p.flags,
                p.amount.to_bits(),
                p.dt_bitmask,
                p.attack_type,
                call.attack_flag as u32,
                call.extra.to_bits(),
                call.out_init_bits,
            ],
        );
        self.state.push_event(UnitBoundaryEvent::DamageTarget {
            unit: p.source.get() as i32,
            target_widget: target.get() as i32,
            amount: p.amount,
            attack: (p.flags & damage_va::FLAG_ATTACK) != 0,
            ranged: (p.flags & damage_va::FLAG_RANGED) != 0,
            attack_type: p.attack_type as i32,
            damage_type: p.dt_bitmask.trailing_zeros() as i32,
            weapon_type: p.weapon_type as i32,
        });
        // E-0240：CWidget 基类平凡槽 = amount 取反转治疗（入口零消费）。
        ReceiveDamageOutcome {
            out_after: -p.amount,
            applied: p.amount,
        }
    }

    fn damage_area_immediate(&mut self, req: ImmediateAreaRequest) {
        self.state.push_trace(
            "damage_area_immediate",
            0x6f6b_19e0,
            req.source.get() as i32,
            &[
                req.radius.to_bits(),
                req.amount.to_bits(),
                damage_va::AREA_DOMAIN_CONST,
                req.flags,
                req.attack_type,
                req.dt_bitmask,
            ],
        );
        self.state.push_event(UnitBoundaryEvent::DamagePoint {
            unit: req.source.get() as i32,
            deferred: false,
            delay: 0.0,
            radius: req.radius,
            x: req.x,
            y: req.y,
            amount: req.amount,
            attack: (req.flags & damage_va::FLAG_ATTACK) != 0,
            ranged: (req.flags & damage_va::FLAG_RANGED) != 0,
            attack_type: req.attack_type as i32,
            damage_type: req.dt_bitmask.trailing_zeros() as i32,
            weapon_type: 0,
        });
    }

    fn damage_area_deferred(&mut self, req: DeferredAreaRequest) {
        self.state.push_trace(
            "damage_area_deferred",
            0x6f1d_f4d0,
            req.source.get() as i32,
            &[
                req.delay.to_bits(),
                req.x.to_bits(),
                req.y.to_bits(),
                req.radius.to_bits(),
                req.amount.to_bits(),
                req.flags,
            ],
        );
        self.state.push_event(UnitBoundaryEvent::DamagePoint {
            unit: req.source.get() as i32,
            deferred: true,
            delay: req.delay,
            radius: req.radius,
            x: req.x,
            y: req.y,
            amount: req.amount,
            attack: (req.flags & damage_va::FLAG_ATTACK) != 0,
            ranged: (req.flags & damage_va::FLAG_RANGED) != 0,
            attack_type: req.attack_type as i32,
            damage_type: req.dt_bitmask.trailing_zeros() as i32,
            weapon_type: 0,
        });
    }
}

/// `UnitDamagePoint`（`0x6f1faa80`，U5）：复用 E-0240 参数界与延迟分流。
#[allow(clippy::too_many_arguments)]
pub fn unit_damage_point(
    state: &mut UnitAttrState,
    unit: i32,
    delay: f32,
    radius: f32,
    x: f32,
    y: f32,
    amount: f32,
    attack: bool,
    ranged: bool,
    attack_type: i32,
    damage_type: i32,
    weapon_type: i32,
) -> bool {
    let mut host = RecordingDamageHost {
        state,
        valid_unit: unit,
        valid_widget: None,
    };
    damage_entry_point(
        &mut host,
        unit as u32,
        delay,
        radius,
        x,
        y,
        amount,
        attack,
        ranged,
        attack_type as u32,
        damage_type as u32,
        weapon_type as u32,
    )
}

/// `UnitDamageTarget`（`0x6f1fab70`，U5）：复用 E-0240 widget 门与伤害包。
#[allow(clippy::too_many_arguments)]
pub fn unit_damage_target(
    state: &mut UnitAttrState,
    unit: i32,
    target_widget: i32,
    valid_widget: bool,
    amount: f32,
    attack: bool,
    ranged: bool,
    attack_type: i32,
    damage_type: i32,
    weapon_type: i32,
) -> bool {
    let mut host = RecordingDamageHost {
        state,
        valid_unit: unit,
        valid_widget: valid_widget.then(|| {
            (
                target_widget,
                WidgetDamageData::new(
                    UnitRef::new(unit as u32),
                    weapon_type as u32,
                    0,
                    amount,
                    0,
                    attack_type as u32,
                ),
            )
        }),
    };
    damage_entry_target(
        &mut host,
        unit as u32,
        target_widget as u32,
        amount,
        attack,
        ranged,
        attack_type as u32,
        damage_type as u32,
        weapon_type as u32,
    )
}
