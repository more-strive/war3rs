//! E-0327 触发器/条件/事件族（32 名）分派体。

use super::*;

pub(super) fn dispatch_trigger_coroutine(
    core: &mut TickExecCore,
    name: &str,
    args: &[Slot],
) -> Option<Result<Slot, NativeUnsupported>> {
    let slot = match name {
        "EnableTrigger" => {
            let t = int_arg(args, 0);
            if let Some(TrigObj::Trigger { gate_kind_064, .. }) = core.host.trigger_mut(t) {
                let ext = core
                    .player_trig_geom
                    .triggers
                    .trigger_ext
                    .entry(t)
                    .or_default();
                let restored = if ext.saved_gate_kind != 0 {
                    ext.saved_gate_kind
                } else if *gate_kind_064 != 0 {
                    *gate_kind_064
                } else {
                    2
                };
                *gate_kind_064 = restored;
                ext.enabled = Some(true);
            }
            null_slot()
        }
        "DisableTrigger" => {
            let t = int_arg(args, 0);
            if let Some(TrigObj::Trigger { gate_kind_064, .. }) = core.host.trigger_mut(t) {
                let ext = core
                    .player_trig_geom
                    .triggers
                    .trigger_ext
                    .entry(t)
                    .or_default();
                if *gate_kind_064 != 0 {
                    ext.saved_gate_kind = *gate_kind_064;
                }
                *gate_kind_064 = 0;
                ext.enabled = Some(false);
            }
            null_slot()
        }
        "IsTriggerEnabled" => {
            let t = int_arg(args, 0);
            let enabled = match core.host.object(t) {
                Some(TrigObj::Trigger { gate_kind_064, .. }) => core
                    .player_trig_geom
                    .triggers
                    .trigger_ext
                    .get(&t)
                    .and_then(|e| e.enabled)
                    .unwrap_or(*gate_kind_064 != 0),
                _ => false,
            };
            bool_slot(enabled)
        }
        "GetTriggerEvalCount" => {
            let t = int_arg(args, 0);
            let v = match core.host.object(t) {
                Some(TrigObj::Trigger { eval_count_058, .. }) => *eval_count_058 as i32,
                _ => 0,
            };
            int_slot(v)
        }
        "GetTriggerExecCount" => {
            let t = int_arg(args, 0);
            let v = match core.host.object(t) {
                Some(TrigObj::Trigger { exec_count_05c, .. }) => *exec_count_05c as i32,
                _ => 0,
            };
            int_slot(v)
        }
        "ResetTrigger" => {
            let t = int_arg(args, 0);
            if let Some(TrigObj::Trigger {
                eval_count_058,
                exec_count_05c,
                ..
            }) = core.host.trigger_mut(t)
            {
                *eval_count_058 = 0;
                *exec_count_05c = 0;
            }
            null_slot()
        }
        "TriggerWaitOnSleeps" => {
            let t = int_arg(args, 0);
            if matches!(core.host.object(t), Some(TrigObj::Trigger { .. })) {
                core.player_trig_geom
                    .triggers
                    .trigger_ext
                    .entry(t)
                    .or_default()
                    .wait_on_sleeps = bool_arg(args, 1);
            }
            null_slot()
        }
        "IsTriggerWaitOnSleeps" => {
            let t = int_arg(args, 0);
            let v = if matches!(core.host.object(t), Some(TrigObj::Trigger { .. })) {
                core.player_trig_geom
                    .triggers
                    .trigger_ext
                    .get(&t)
                    .is_some_and(|e| e.wait_on_sleeps)
            } else {
                false
            };
            bool_slot(v)
        }
        "DestroyBoolExpr" => {
            let be = int_arg(args, 0);
            if be != 0 {
                core.player_trig_geom
                    .triggers
                    .destroyed_boolexprs
                    .insert(be);
            }
            null_slot()
        }
        "DestroyCondition" => {
            let cf = int_arg(args, 0);
            if cf != 0 {
                core.player_trig_geom
                    .triggers
                    .destroyed_conditions
                    .insert(cf);
            }
            null_slot()
        }
        "TriggerClearConditions" => {
            let t = int_arg(args, 0);
            if let Some(TrigObj::Trigger { conditions, .. }) = core.host.trigger_mut(t) {
                for expr in conditions.drain(..) {
                    core.player_trig_geom
                        .triggers
                        .destroyed_boolexprs
                        .insert(expr);
                }
                core.player_trig_geom
                    .triggers
                    .condition_wrappers
                    .retain(|_, (owner, _)| *owner != t);
            }
            null_slot()
        }
        "TriggerRemoveCondition" => {
            let t = int_arg(args, 0);
            let tc = int_arg(args, 1);
            let target_expr = match core
                .player_trig_geom
                .triggers
                .condition_wrappers
                .get(&tc)
                .copied()
            {
                Some((owner, expr)) if owner == t => {
                    core.player_trig_geom
                        .triggers
                        .condition_wrappers
                        .remove(&tc);
                    Some(expr)
                }
                _ => (tc != 0).then_some(tc),
            };
            if let (Some(expr), Some(TrigObj::Trigger { conditions, .. })) =
                (target_expr, core.host.trigger_mut(t))
            {
                if let Some(pos) = conditions.iter().position(|&c| c == expr) {
                    conditions.remove(pos);
                    core.player_trig_geom
                        .triggers
                        .destroyed_boolexprs
                        .insert(expr);
                }
            }
            null_slot()
        }
        "TriggerRemoveAction" => {
            let t = int_arg(args, 0);
            let ta = int_arg(args, 1);
            if let Some((owner, entry)) = core
                .player_trig_geom
                .triggers
                .action_wrappers
                .get(&ta)
                .copied()
            {
                if owner == t {
                    core.player_trig_geom.triggers.action_wrappers.remove(&ta);
                    if let Some(TrigObj::Trigger { actions, .. }) = core.host.trigger_mut(t) {
                        if let Some(pos) = actions.iter().position(|&a| a == entry) {
                            actions.remove(pos);
                        }
                    }
                }
            }
            null_slot()
        }
        "CreateDefeatCondition" => {
            let h = core.player_trig_geom.triggers.create_defeat_condition();
            handle_slot(h)
        }
        "DefeatConditionSetDescription" => {
            let h = int_arg(args, 0);
            let (desc, desc_id) = match text_arg(core, name, args, 1) {
                Ok(v) => v,
                Err(e) => return Some(Err(e)),
            };
            core.player_trig_geom
                .triggers
                .set_defeat_condition_description(h, desc, desc_id);
            null_slot()
        }
        "DestroyDefeatCondition" => {
            core.player_trig_geom
                .triggers
                .destroy_defeat_condition(int_arg(args, 0));
            null_slot()
        }
        "GetTriggerEventId" => {
            let id = core
                .player_trig_geom
                .triggers
                .event_ctx
                .effective_slot6(core.ctx_event_key)
                .unwrap_or(0) as i32;
            handle_slot(id)
        }
        "GetTriggerWidget" => handle_slot(
            core.player_trig_geom
                .triggers
                .event_ctx
                .slot1_trigger_widget,
        ),
        "GetTriggeringTrigger" => handle_slot(
            core.player_trig_geom
                .triggers
                .event_ctx
                .slot2_triggering_trigger,
        ),
        "GetEventDamage" => real_slot(core.player_trig_geom.triggers.event_ctx.get_event_damage()),
        "GetEventDamageSource" => handle_slot(
            core.player_trig_geom
                .triggers
                .event_ctx
                .get_event_damage_source(),
        ),
        "GetEventDetectingPlayer" => handle_slot(
            core.player_trig_geom
                .triggers
                .event_ctx
                .get_event_detecting_player(core.ctx_event_key),
        ),
        "GetEventGameState" => handle_slot(
            core.player_trig_geom
                .triggers
                .event_ctx
                .get_event_game_state(core.ctx_event_key),
        ),
        "GetEventPlayerState" => handle_slot(
            core.player_trig_geom
                .triggers
                .event_ctx
                .get_event_player_state(core.ctx_event_key),
        ),
        "GetEventUnitState" => handle_slot(
            core.player_trig_geom
                .triggers
                .event_ctx
                .get_event_unit_state(core.ctx_event_key),
        ),
        "GetEventTargetUnit" => handle_slot(
            core.player_trig_geom
                .triggers
                .event_ctx
                .get_event_target_unit(core.ctx_event_key),
        ),
        "GetTriggeringRegion" => handle_slot(
            core.player_trig_geom
                .triggers
                .event_ctx
                .get_triggering_region(core.ctx_event_key),
        ),
        "GetEventPlayerChatString" => {
            let ctx = &core.player_trig_geom.triggers.event_ctx;
            if ctx.chat_string_allowed(core.ctx_event_key) {
                string_slot_for(core, ctx.chat_string_id, &ctx.chat_string)
            } else {
                string_slot(0)
            }
        }
        "GetEventPlayerChatStringMatched" => {
            let ctx = &core.player_trig_geom.triggers.event_ctx;
            if ctx.chat_matched_allowed(core.ctx_event_key) {
                string_slot_for(core, ctx.chat_string_matched_id, &ctx.chat_string_matched)
            } else {
                string_slot(0)
            }
        }
        // --- P3 协程休眠与同步帧（对齐 E-0324 D4 SoundWaitFrame） ---
        "TriggerSleepAction" => {
            let dur = real_arg(args, 0);
            core.player_trig_geom.coroutine.sleep_action(dur);
            core.doodad_audio.wait_sound_frame =
                Some(core.player_trig_geom.coroutine.active_frame.as_sound_wait());
            null_slot()
        }
        "TriggerSyncStart" => {
            core.player_trig_geom.coroutine.sync_start();
            null_slot()
        }
        "TriggerSyncReady" => {
            core.player_trig_geom.coroutine.sync_ready();
            core.doodad_audio.wait_sound_frame =
                Some(core.player_trig_geom.coroutine.active_frame.as_sound_wait());
            null_slot()
        }
        _ => return None,
    };
    Some(Ok(slot))
}
