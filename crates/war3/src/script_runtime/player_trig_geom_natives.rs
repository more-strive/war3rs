//! E-0327 玩家（24）＋ 触发器/条件/事件（32）＋ 组/点/矩形/区域（23；另 2 名 `VolumeGroup*`
//! 复用 `doodad_audio_natives.rs` E-0324 D5）＋ 计时器/时间（8）＝ 87 名新入桥 JASS 分发桥
//! （2026-12-03 P2-W 纯消费写码窗）。
//!
//! 严格消费 `docs/evidence/e0327.md` P1–P5 与两处 E-0245 勘正，严守 U1–U4 边界；
//! 不遮蔽既有臂，经 `sync_legacy_*` 与 `tick_exec.rs` 原位容器保持单一真相。

use crate::jass::slot_kind;
use crate::script_runtime::stream_vm::{NativeUnsupported, Slot};
use crate::script_runtime::tick_exec::{StartLocationRecord, TickExecCore, PLAYER_HANDLE_BASE};
use crate::script_runtime::trigger_host::TrigObj;
use crate::world_runtime::motion_pathfind::{CELL_OVERLAY_EMPTY, CELL_TAG_MASK};
use crate::world_runtime::player_trig_geom::{
    clamp_and_fold_rect, compute_facing_timed, force_enum_players_counted, is_race_pref_set,
    move_rect_to, rect_center_x, rect_center_y, FacingTimedAction, FacingTurnCommit,
    TimedLifeEvent, DEG2RAD, PATHING_BIT_BLIGHT, UNIT_TYPE_SUMMONED_BIT,
};
use crate::world_runtime::softfloat::soft_mul;
use crate::world_runtime::terrain_widget::pathing_cell_of;
use crate::world_runtime::unit_attrs::{movement, unit_field_bits, unit_flags_5c};

const STR_UNREACHABLE: &str = "JASS 串实参为运行期串堆 id（会话域不达桥——文本不可取）";
const FILTER_UNSUPPORTED: &str =
    "boolexpr vt+0x78 求值体未取（E-0211 P② 沿留——非空 filter 枚举界外）";

#[inline]
fn int_arg(args: &[Slot], idx: usize) -> i32 {
    args.get(idx).map_or(0, |s| s.value)
}

#[inline]
fn bool_arg(args: &[Slot], idx: usize) -> bool {
    args.get(idx).is_some_and(|s| s.value != 0)
}

#[inline]
fn real_arg(args: &[Slot], idx: usize) -> f32 {
    args.get(idx)
        .map(|s| f32::from_bits(s.value as u32))
        .unwrap_or(0.0)
}

#[inline]
fn null_slot() -> Slot {
    Slot { kind: 0, value: 0 }
}

#[inline]
fn int_slot(v: i32) -> Slot {
    Slot {
        kind: slot_kind::INTEGER,
        value: v,
    }
}

#[inline]
fn bool_slot(v: bool) -> Slot {
    Slot {
        kind: slot_kind::BOOLEAN,
        value: i32::from(v),
    }
}

#[inline]
fn real_slot(v: f32) -> Slot {
    Slot {
        kind: slot_kind::REAL,
        value: v.to_bits() as i32,
    }
}

#[inline]
fn handle_slot(h: i32) -> Slot {
    Slot {
        kind: slot_kind::HANDLE,
        value: h,
    }
}

#[inline]
fn string_slot(id: i32) -> Slot {
    Slot {
        kind: slot_kind::STRING,
        value: id,
    }
}

fn unsupported(name: &str, what: &'static str) -> NativeUnsupported {
    let anchor = crate::jass::native(name).map_or(0, |e| e.fn_va);
    NativeUnsupported {
        name: name.to_string(),
        what,
        anchor,
    }
}

fn player_slot(handle: i32) -> Option<i32> {
    let slot = handle.checked_sub(PLAYER_HANDLE_BASE)?;
    (0..16).contains(&slot).then_some(slot)
}

fn text_arg(
    core: &TickExecCore,
    name: &str,
    args: &[Slot],
    idx: usize,
) -> Result<(String, i32), NativeUnsupported> {
    let Some(slot) = args.get(idx) else {
        return Ok((String::new(), 0));
    };
    if slot.value == 0 {
        return Ok((String::new(), 0));
    }
    if slot.kind == slot_kind::STRING {
        let s = core
            .literal_text(slot.value)
            .map(str::to_string)
            .ok_or_else(|| unsupported(name, STR_UNREACHABLE))?;
        Ok((s, slot.value))
    } else {
        Ok((String::new(), slot.value))
    }
}

fn string_slot_for(core: &TickExecCore, id: i32, text: &str) -> Slot {
    if id != 0 {
        return string_slot(id);
    }
    if text.is_empty() {
        return string_slot(0);
    }
    core.literal_string_id(text)
        .map(|lit| string_slot(lit as i32))
        .unwrap_or_else(|| string_slot(0))
}

/// E-0327 87 名新入桥 native 总分派入口（`VolumeGroupReset`/`VolumeGroupSetVolume` 归 `doodad_audio_natives`）。
pub fn try_call_player_trig_geom(
    core: &mut TickExecCore,
    name: &str,
    args: &[Slot],
) -> Option<Result<Slot, NativeUnsupported>> {
    if let Some(res) = dispatch_player(core, name, args) {
        return Some(res);
    }
    if let Some(res) = dispatch_trigger_coroutine(core, name, args) {
        return Some(res);
    }
    if let Some(res) = dispatch_geom_region(core, name, args) {
        return Some(res);
    }
    dispatch_timer_unit(core, name, args)
}

fn dispatch_player(
    core: &mut TickExecCore,
    name: &str,
    args: &[Slot],
) -> Option<Result<Slot, NativeUnsupported>> {
    let slot = match name {
        "GetPlayerHandicap" => {
            let v = match player_slot(int_arg(args, 0)) {
                Some(s) => core.player_trig_geom.players.get_handicap(s),
                None => 1.0,
            };
            real_slot(v)
        }
        "GetPlayerHandicapXP" => {
            let v = match player_slot(int_arg(args, 0)) {
                Some(s) => core.player_trig_geom.players.get_handicap_xp(s),
                None => 1.0,
            };
            real_slot(v)
        }
        "SetPlayerHandicap" => {
            if let Some(s) = player_slot(int_arg(args, 0)) {
                core.player_trig_geom
                    .players
                    .set_handicap(s, real_arg(args, 1));
            }
            null_slot()
        }
        "SetPlayerHandicapXP" => {
            if let Some(s) = player_slot(int_arg(args, 0)) {
                core.player_trig_geom
                    .players
                    .set_handicap_xp(s, real_arg(args, 1));
            }
            null_slot()
        }
        "GetPlayerStartLocationX" => {
            let v = match player_slot(int_arg(args, 0)) {
                Some(s) => {
                    let idx = core
                        .map_host
                        .players_state
                        .get(&s)
                        .map_or(0, |r| r.start_location);
                    core.map_host
                        .start_locations
                        .get(&idx)
                        .map_or(0.0, |sl| sl.x)
                }
                None => 0.0,
            };
            real_slot(v)
        }
        "GetPlayerStartLocationY" => {
            let v = match player_slot(int_arg(args, 0)) {
                Some(s) => {
                    let idx = core
                        .map_host
                        .players_state
                        .get(&s)
                        .map_or(0, |r| r.start_location);
                    core.map_host
                        .start_locations
                        .get(&idx)
                        .map_or(0.0, |sl| sl.y)
                }
                None => 0.0,
            };
            real_slot(v)
        }
        "ForcePlayerStartLocation" => {
            if let Some(s) = player_slot(int_arg(args, 0)) {
                let loc = int_arg(args, 1);
                core.map_host
                    .players_state
                    .entry(s)
                    .or_default()
                    .start_location = loc;
                core.player_trig_geom.players.force_start_location(s, loc);
            }
            null_slot()
        }
        "GetPlayerTaxRate" => {
            let v = match (player_slot(int_arg(args, 0)), player_slot(int_arg(args, 1))) {
                (Some(src), Some(dst)) => {
                    core.player_trig_geom
                        .players
                        .get_tax_rate(src, dst, int_arg(args, 2))
                }
                _ => 0,
            };
            int_slot(v)
        }
        "SetPlayerTaxRate" => {
            if let (Some(src), Some(dst)) =
                (player_slot(int_arg(args, 0)), player_slot(int_arg(args, 1)))
            {
                let flags = core.map_host.map_flags.unwrap_or(0);
                core.player_trig_geom.players.set_tax_rate(
                    src,
                    dst,
                    int_arg(args, 2),
                    int_arg(args, 3),
                    flags,
                );
            }
            null_slot()
        }
        "GetPlayerColor" => {
            let v = match player_slot(int_arg(args, 0)) {
                Some(s) => core.map_host.players_state.get(&s).map_or(0, |r| r.color),
                None => 0,
            };
            handle_slot(v)
        }
        "GetPlayerTeam" => {
            let v = match player_slot(int_arg(args, 0)) {
                Some(s) => core
                    .map_host
                    .players_state
                    .get(&s)
                    .and_then(|r| r.team)
                    .unwrap_or(0),
                None => 0,
            };
            int_slot(v)
        }
        "GetPlayers" => int_slot(core.map_host.players.unwrap_or(0)),
        "SetPlayerName" => {
            if let Some(s) = player_slot(int_arg(args, 0)) {
                let (txt, _) = match text_arg(core, name, args, 1) {
                    Ok(v) => v,
                    Err(e) => return Some(Err(e)),
                };
                core.player_trig_geom.players.slot_mut(s).name = txt;
            }
            null_slot()
        }
        "SetPlayerOnScoreScreen" => {
            if let Some(s) = player_slot(int_arg(args, 0)) {
                core.player_trig_geom.players.slot_mut(s).on_score_screen = bool_arg(args, 1);
            }
            null_slot()
        }
        "IsPlayerRacePrefSet" => {
            let v = match player_slot(int_arg(args, 0)) {
                Some(s) => {
                    let flags = core
                        .map_host
                        .players_state
                        .get(&s)
                        .map_or(0, |r| r.race_flags);
                    is_race_pref_set(flags, int_arg(args, 1) as u32)
                }
                None => false,
            };
            bool_slot(v)
        }
        "IsPlayerAlly" => {
            let v = match (player_slot(int_arg(args, 0)), player_slot(int_arg(args, 1))) {
                (Some(src), Some(dst)) => (core.alliance_mask(src, 0) & (1u32 << (dst & 31))) != 0,
                _ => false,
            };
            bool_slot(v)
        }
        "IsPlayerEnemy" => {
            let v = match (player_slot(int_arg(args, 0)), player_slot(int_arg(args, 1))) {
                (Some(src), Some(dst)) => (core.alliance_mask(src, 0) & (1u32 << (dst & 31))) == 0,
                _ => false,
            };
            bool_slot(v)
        }
        "GetFilterPlayer" => {
            handle_slot(core.player_trig_geom.triggers.event_ctx.slot8_filter_player)
        }
        "GetWinningPlayer" => handle_slot(
            core.player_trig_geom
                .triggers
                .event_ctx
                .get_winning_player(core.ctx_event_key, core.ctx_slot3),
        ),
        "GetTournamentFinishNowPlayer" => {
            let h = core
                .player_trig_geom
                .triggers
                .event_ctx
                .get_tournament_finish_now_player_slot(core.ctx_event_key)
                .map_or(0, |s| PLAYER_HANDLE_BASE.wrapping_add(s));
            handle_slot(h)
        }
        "GetPlayerScore" => {
            let v = match player_slot(int_arg(args, 0)) {
                Some(s) => core.player_trig_geom.players.get_score(s, int_arg(args, 1)),
                None => 0,
            };
            int_slot(v)
        }
        "ForceEnumPlayersCounted" => {
            let f = int_arg(args, 0);
            let filter = int_arg(args, 1);
            let limit = int_arg(args, 2);
            if filter != 0 {
                return Some(Err(unsupported(name, FILTER_UNSUPPORTED)));
            }
            if let Some(rec) = core.forces.get_mut(&f) {
                let (mask, cnt) = force_enum_players_counted(&core.map_host.slot_states, limit);
                rec.mask = mask;
                core.player_trig_geom.players.force_counts.insert(f, cnt);
            }
            null_slot()
        }
        "IsMaskedToPlayer" => {
            let x = real_arg(args, 0);
            let y = real_arg(args, 1);
            let v = is_world_point_masked(core, x, y, int_arg(args, 2));
            bool_slot(v)
        }
        "IsLocationMaskedToPlayer" => {
            let loc_h = int_arg(args, 0);
            let p_h = int_arg(args, 1);
            let v = match core.locations.get(&loc_h).copied() {
                Some(loc) => is_world_point_masked(core, loc.x, loc.y, p_h),
                None => false,
            };
            bool_slot(v)
        }
        _ => return None,
    };
    Some(Ok(slot))
}

fn is_world_point_masked(core: &TickExecCore, x: f32, y: f32, player_handle: i32) -> bool {
    let Some(slot) = player_slot(player_handle) else {
        return false;
    };
    // 0x6f1ce680：槽 >= 12（中立槽 12..15）返 0
    if !(0..12).contains(&slot) {
        return false;
    }
    let dom = core.terrain_widget.terrain.domain();
    let (cx, cy) = dom.clamp_xy(x, y);
    core.camera_fog.fog_map.is_masked_to_player(cx, cy, slot)
}

fn dispatch_trigger_coroutine(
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

fn dispatch_geom_region(
    core: &mut TickExecCore,
    name: &str,
    args: &[Slot],
) -> Option<Result<Slot, NativeUnsupported>> {
    let slot = match name {
        "FirstOfGroup" => {
            let g = int_arg(args, 0);
            let first = core
                .groups
                .get(&g)
                .and_then(|r| r.members.first().copied())
                .unwrap_or(0);
            handle_slot(first)
        }
        "GroupClear" => {
            if let Some(rec) = core.groups.get_mut(&int_arg(args, 0)) {
                rec.members.clear();
            }
            null_slot()
        }
        "MoveLocation" => {
            if let Some(loc) = core.locations.get_mut(&int_arg(args, 0)) {
                loc.x = real_arg(args, 1);
                loc.y = real_arg(args, 2);
            }
            null_slot()
        }
        "DefineStartLocationLoc" => {
            let idx = int_arg(args, 0);
            if let Some(loc) = core.locations.get(&int_arg(args, 1)).copied() {
                core.map_host.start_locations.insert(
                    idx,
                    StartLocationRecord {
                        x: loc.x,
                        y: loc.y,
                        defined: true,
                        ..StartLocationRecord::default()
                    },
                );
            }
            null_slot()
        }
        "GetLocationZ" => {
            let z = match core.locations.get(&int_arg(args, 0)).copied() {
                Some(loc) => core.player_trig_geom.geom.query_location_z(loc.x, loc.y),
                None => 0.0,
            };
            real_slot(z)
        }
        "GetRectCenterX" => {
            let v = core
                .rects
                .get(&int_arg(args, 0))
                .copied()
                .map_or(0.0, rect_center_x);
            real_slot(v)
        }
        "GetRectCenterY" => {
            let v = core
                .rects
                .get(&int_arg(args, 0))
                .copied()
                .map_or(0.0, rect_center_y);
            real_slot(v)
        }
        "MoveRectTo" => {
            let rh = int_arg(args, 0);
            if let Some(cur) = core.rects.get(&rh).copied() {
                let moved = move_rect_to(cur, real_arg(args, 1), real_arg(args, 2));
                core.rects.insert(rh, moved);
            }
            null_slot()
        }
        "MoveRectToLoc" => {
            let rh = int_arg(args, 0);
            if let (Some(cur), Some(loc)) = (
                core.rects.get(&rh).copied(),
                core.locations.get(&int_arg(args, 1)).copied(),
            ) {
                let moved = move_rect_to(cur, loc.x, loc.y);
                core.rects.insert(rh, moved);
            }
            null_slot()
        }
        "SetRect" => {
            let rh = int_arg(args, 0);
            if core.rects.contains_key(&rh) {
                let dom = core.terrain_widget.terrain.domain();
                let updated = clamp_and_fold_rect(
                    &dom,
                    real_arg(args, 1),
                    real_arg(args, 2),
                    real_arg(args, 3),
                    real_arg(args, 4),
                );
                core.rects.insert(rh, updated);
            }
            null_slot()
        }
        "SetRectFromLoc" => {
            let rh = int_arg(args, 0);
            if core.rects.contains_key(&rh) {
                if let (Some(l1), Some(l2)) = (
                    core.locations.get(&int_arg(args, 1)).copied(),
                    core.locations.get(&int_arg(args, 2)).copied(),
                ) {
                    let dom = core.terrain_widget.terrain.domain();
                    let updated = clamp_and_fold_rect(&dom, l1.x, l1.y, l2.x, l2.y);
                    core.rects.insert(rh, updated);
                }
            }
            null_slot()
        }
        "RectFromLoc" => {
            let h = match (
                core.locations.get(&int_arg(args, 0)).copied(),
                core.locations.get(&int_arg(args, 1)).copied(),
            ) {
                (Some(l1), Some(l2)) => {
                    let dom = core.terrain_widget.terrain.domain();
                    let rec = clamp_and_fold_rect(&dom, l1.x, l1.y, l2.x, l2.y);
                    core.alloc_rect_crate(rec)
                }
                _ => 0,
            };
            handle_slot(h)
        }
        "CreateRegion" => handle_slot(core.player_trig_geom.geom.create_region()),
        "RemoveRegion" => {
            core.player_trig_geom.geom.remove_region(int_arg(args, 0));
            null_slot()
        }
        "RegionAddCell" => {
            let dom = core.terrain_widget.terrain.domain();
            core.player_trig_geom.geom.set_cell(
                int_arg(args, 0),
                real_arg(args, 1),
                real_arg(args, 2),
                dom.min_x,
                dom.min_y,
                true,
            );
            null_slot()
        }
        "RegionClearCell" => {
            let dom = core.terrain_widget.terrain.domain();
            core.player_trig_geom.geom.set_cell(
                int_arg(args, 0),
                real_arg(args, 1),
                real_arg(args, 2),
                dom.min_x,
                dom.min_y,
                false,
            );
            null_slot()
        }
        "RegionAddCellAtLoc" => {
            if let Some(loc) = core.locations.get(&int_arg(args, 1)).copied() {
                let dom = core.terrain_widget.terrain.domain();
                core.player_trig_geom.geom.set_cell(
                    int_arg(args, 0),
                    loc.x,
                    loc.y,
                    dom.min_x,
                    dom.min_y,
                    true,
                );
            }
            null_slot()
        }
        "RegionClearCellAtLoc" => {
            if let Some(loc) = core.locations.get(&int_arg(args, 1)).copied() {
                let dom = core.terrain_widget.terrain.domain();
                core.player_trig_geom.geom.set_cell(
                    int_arg(args, 0),
                    loc.x,
                    loc.y,
                    dom.min_x,
                    dom.min_y,
                    false,
                );
            }
            null_slot()
        }
        "RegionAddRect" => {
            if let Some(rect) = core.rects.get(&int_arg(args, 1)).copied() {
                let dom = core.terrain_widget.terrain.domain();
                core.player_trig_geom.geom.set_rect(
                    int_arg(args, 0),
                    rect,
                    dom.min_x,
                    dom.min_y,
                    true,
                );
            }
            null_slot()
        }
        "RegionClearRect" => {
            if let Some(rect) = core.rects.get(&int_arg(args, 1)).copied() {
                let dom = core.terrain_widget.terrain.domain();
                core.player_trig_geom.geom.set_rect(
                    int_arg(args, 0),
                    rect,
                    dom.min_x,
                    dom.min_y,
                    false,
                );
            }
            null_slot()
        }
        "IsPointInRegion" => {
            let dom = core.terrain_widget.terrain.domain();
            let hit = core.player_trig_geom.geom.is_point_in_region(
                int_arg(args, 0),
                real_arg(args, 1),
                real_arg(args, 2),
                dom.min_x,
                dom.min_y,
            );
            bool_slot(hit)
        }
        "IsLocationInRegion" => {
            let hit = match core.locations.get(&int_arg(args, 1)).copied() {
                Some(loc) => {
                    let dom = core.terrain_widget.terrain.domain();
                    core.player_trig_geom.geom.is_point_in_region(
                        int_arg(args, 0),
                        loc.x,
                        loc.y,
                        dom.min_x,
                        dom.min_y,
                    )
                }
                None => false,
            };
            bool_slot(hit)
        }
        "SetBlightRect" => {
            if let (Some(slot), Some(rect)) = (
                player_slot(int_arg(args, 0)),
                core.rects.get(&int_arg(args, 1)).copied(),
            ) {
                let add = bool_arg(args, 2);
                let rec = core
                    .player_trig_geom
                    .geom
                    .apply_blight_rect(slot, rect, add);
                apply_blight_pathing_bit(core, rec.aligned_rect, add);
            }
            null_slot()
        }
        _ => return None,
    };
    Some(Ok(slot))
}

pub(crate) fn apply_blight_pathing_bit(core: &mut TickExecCore, aligned: [f32; 4], add_blight: bool) {
    let dom = core.terrain_widget.terrain.domain();
    let (c0, r0) = pathing_cell_of(aligned[1], aligned[0], dom.min_x, dom.min_y);
    let (c1, r1) = pathing_cell_of(aligned[3], aligned[2], dom.min_x, dom.min_y);
    let grid = &mut core.terrain_widget.pathing;
    let max_c = grid.width() as i32;
    let max_r = grid.height() as i32;
    let x0 = c0.max(0);
    let y0 = r0.max(0);
    let x1 = c1.min(max_c);
    let y1 = r1.min(max_r);
    let mask_hi = u32::from(PATHING_BIT_BLIGHT) << 24;
    for row in y0..y1 {
        for col in x0..x1 {
            if let Some(old) = grid.get_cell(col as u32, row as u32) {
                let new_hi = if add_blight {
                    (old & CELL_TAG_MASK) | mask_hi
                } else {
                    (old & !mask_hi) & CELL_TAG_MASK
                };
                grid.set_cell(col as u32, row as u32, (old & CELL_OVERLAY_EMPTY) | new_hi);
            }
        }
    }
}

fn dispatch_timer_unit(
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

/// `tick_exec.rs` 既有 `TimerStart` 同步镜像钩子。
pub(crate) fn sync_legacy_timer_start(
    core: &mut TickExecCore,
    handle: i32,
    timeout: f32,
    periodic: bool,
) {
    let now = core.family_now_crate();
    core.player_trig_geom
        .timers_units
        .on_timer_start(handle, timeout, periodic, now);
}

/// `tick_exec.rs` 既有 `PauseTimer` 同步镜像钩子（保存剩余到 `+0x50`）。
pub(crate) fn sync_legacy_timer_pause(core: &mut TickExecCore, handle: i32) {
    let now = core.family_now_crate();
    core.player_trig_geom
        .timers_units
        .on_timer_pause(handle, now);
}

/// `tick_exec.rs` 既有 `TriggerAddCondition` 同步跟踪钩子（供 `TriggerRemoveCondition` 精确定位）。
pub(crate) fn sync_legacy_add_condition(
    core: &mut TickExecCore,
    trigger: i32,
    expr: i32,
    wrapper: i32,
) {
    if wrapper != 0 {
        core.player_trig_geom
            .triggers
            .condition_wrappers
            .insert(wrapper, (trigger, expr));
    }
}

/// `tick_exec.rs` 既有 `TriggerAddAction` 同步跟踪钩子（供 `TriggerRemoveAction` 精确定位）。
pub(crate) fn sync_legacy_add_action(
    core: &mut TickExecCore,
    trigger: i32,
    entry: u32,
    wrapper: i32,
) {
    if wrapper != 0 {
        core.player_trig_geom
            .triggers
            .action_wrappers
            .insert(wrapper, (trigger, entry));
    }
}

/// 驱动 `CBuffTimedLife` 到期（`0xd01c4` → `vt+0x1a8` → `SetWidgetLife(0.0f)`，对拍 D4.7）。
pub fn expire_unit_timed_life(core: &mut TickExecCore, unit: i32) -> bool {
    if !core.player_trig_geom.timers_units.expire_timed_life(unit) {
        return false;
    }
    if let Some(rec) = core.units.get_mut(&unit) {
        rec.states.insert(0, 0.0);
    }
    if let Some(w) = core.terrain_widget.widgets.get_mut(&unit) {
        w.set_life(0.0);
    }
    true
}
