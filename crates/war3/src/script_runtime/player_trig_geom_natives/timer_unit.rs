//! E-0327 计时器/时间族（8 名）分派体。

use super::*;

pub(super) fn dispatch_timer_unit(
    core: &mut TickExecCore,
    name: &str,
    args: &[Slot],
) -> Option<Result<Slot, NativeUnsupported>> {
    let slot = match name {
        "TimerGetTimeout" => {
            let h = int_arg(args, 0);
            let v = if core.timers.contains_key(&h) {
                core.player_trig_geom
                    .timers_units
                    .timer_ext
                    .get(&h)
                    .map_or(0.0, |r| r.timeout)
            } else {
                0.0
            };
            real_slot(v)
        }
        "TimerGetRemaining" => {
            let h = int_arg(args, 0);
            let now = core.family_now_crate();
            let v = if core.timers.contains_key(&h) {
                core.player_trig_geom
                    .timers_units
                    .timer_ext
                    .get(&h)
                    .map_or(0.0, |r| r.remaining(now))
            } else {
                0.0
            };
            real_slot(v)
        }
        "ResumeTimer" => {
            let h = int_arg(args, 0);
            let now = core.family_now_crate();
            if core.timers.contains_key(&h) {
                if let Some(arm) = core.player_trig_geom.timers_units.resume_timer(h, now) {
                    if let Some(t) = core.timers.get_mut(&h) {
                        t.paused = false;
                        t.started = true;
                    }
                    core.rearm_timer_node_crate(h, arm.duration, arm.periodic);
                }
            }
            null_slot()
        }
        "SetUnitBlendTime" => {
            let u = int_arg(args, 0);
            if core.units.contains_key(&u) {
                core.player_trig_geom
                    .timers_units
                    .set_unit_blend_time(u, real_arg(args, 1));
            }
            null_slot()
        }
        "SetUnitTimeScale" => {
            let u = int_arg(args, 0);
            if let Some(flags_5c) = core.units.get(&u).map(|r| r.flags_5c) {
                let is_paused = (flags_5c & unit_flags_5c::PAUSED) != 0;
                core.player_trig_geom.timers_units.set_unit_time_scale(
                    u,
                    real_arg(args, 1),
                    is_paused,
                );
            }
            null_slot()
        }
        "SetUnitFacingTimed" => {
            let u = int_arg(args, 0);
            let deg = real_arg(args, 1);
            let dur = real_arg(args, 2);
            if let Some(face) = core.units.get(&u).map(|r| r.face) {
                let cur_rad = core
                    .unit_attrs
                    .record(u)
                    .map(|r| r.facing_rad)
                    .unwrap_or_else(|| soft_mul(face, DEG2RAD));
                match compute_facing_timed(cur_rad, deg, dur) {
                    FacingTimedAction::Immediate { target_deg } => {
                        movement::set_unit_facing(&mut core.unit_attrs, u, target_deg);
                        if let Some(urec) = core.units.get_mut(&u) {
                            urec.face = target_deg;
                        }
                    }
                    FacingTimedAction::EarlyOut => {}
                    FacingTimedAction::Timed { target_rad, rate } => {
                        let commit = FacingTurnCommit {
                            unit: u,
                            target_rad,
                            rate,
                        };
                        core.player_trig_geom
                            .timers_units
                            .unit_time_face
                            .entry(u)
                            .or_default()
                            .pending_facing = Some(commit);
                        core.player_trig_geom
                            .timers_units
                            .facing_timed_log
                            .push(commit);
                    }
                }
            }
            null_slot()
        }
        "UnitApplyTimedLife" => {
            let u = int_arg(args, 0);
            let buff_id = int_arg(args, 1) as u32;
            let dur = real_arg(args, 2);
            let now = core.family_now_crate();
            if let Some((owner, unit_id)) = core.units.get_mut(&u).map(|r| {
                r.class_bits_248 |= UNIT_TYPE_SUMMONED_BIT;
                (r.owner, r.unit_id)
            }) {
                core.player_trig_geom
                    .timers_units
                    .apply_timed_life(u, buff_id, dur, now);
                let attr = core.unit_attrs.record_or_default_mut(u);
                if (attr.flags_64 & unit_field_bits::FLAGS_64_FOOD_ACTIVE) != 0 {
                    attr.flags_64 &= !unit_field_bits::FLAGS_64_FOOD_MASK;
                    let food = core
                        .unit_attrs
                        .type_data_of(unit_id)
                        .map_or(0, |d| d.food_used);
                    if food != 0 {
                        core.adjust_player_food_used(owner, -food);
                        core.player_trig_geom.timers_units.timed_life_log.push(
                            TimedLifeEvent::FoodRefunded {
                                unit: u,
                                owner,
                                delta: -food,
                            },
                        );
                    }
                }
            }
            null_slot()
        }
        "UnitPauseTimedLife" => {
            let u = int_arg(args, 0);
            let now = core.family_now_crate();
            if core.units.contains_key(&u) {
                core.player_trig_geom
                    .timers_units
                    .pause_timed_life(u, bool_arg(args, 1), now);
            }
            null_slot()
        }
        _ => return None,
    };
    Some(Ok(slot))
}
