//! E-0327 玩家（24）＋ 触发器/条件/事件（32）＋ 组/点/矩形/区域（23；另 2 名 `VolumeGroup*`
//! 复用 `doodad_audio_natives.rs` E-0324 D5）＋ 计时器/时间（8）＝ 87 名新入桥 JASS 分发桥
//! （2026-12-03 P2-W 纯消费写码窗）。
//!
//! 严格消费 `docs/evidence/e0327.md` P1–P5 与两处 E-0245 勘正，严守 U1–U4 边界；
//! 不遮蔽既有臂，经 `sync_legacy_*` 与 `tick_exec.rs` 原位容器保持单一真相。

use crate::jass::slot_kind;
use crate::script_runtime::stream_vm::{NativeUnsupported, Slot};
use crate::script_runtime::tick_exec::{
    FilterVerdict, ForceEnumStation, ForceFinish, RectRecord, StartLocationRecord, TickExecCore,
    PLAYER_HANDLE_BASE,
};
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

// ── 子模块注记：四族分派体各自成文件；共享助手表、总分派入口与 tick_exec 同步钩子留根 ──
mod geom_region;
mod player;
mod timer_unit;
mod trigger_coroutine;

pub(crate) use geom_region::apply_blight_pathing_bit;
use geom_region::dispatch_geom_region;
use player::dispatch_player;
use timer_unit::dispatch_timer_unit;
use trigger_coroutine::dispatch_trigger_coroutine;

const STR_UNREACHABLE: &str = "JASS 串实参为运行期串堆 id（会话域不达桥——文本不可取）";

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
            .or_else(|| core.strings.get(slot.value).map(str::to_string))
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

/// `tick_exec.rs` 既有 `TimerStart` 同步镜像钩子。`node_due`＝族1 链首节点
/// due（TIMER-EV2 ⑥：分层臂=档位翻转点）；`tier`＝分层链态。
pub(crate) fn sync_legacy_timer_start(
    core: &mut TickExecCore,
    handle: i32,
    timeout: f32,
    periodic: bool,
    node_due: f32,
    tier: Option<crate::tick_consumers::TimerTierChain>,
) {
    core.player_trig_geom
        .timers_units
        .on_timer_start(handle, timeout, periodic, node_due, tier);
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

/// `TriggerClearActions`（`0x6f1f90a0`→`FUN_6f278dc0`，E-0245 增补 JGAP-EV Q2）
/// 的动作包装同步钩子。
///
/// 清链核逐节点释放载荷：`dec [载荷+4]`→0 时 `call [载荷 vt]`（`vt[0]` 析构）。
/// 产品侧对应语义＝清空瞬间全部 triggeraction 句柄不再解析（引擎句柄表注销
/// 动作在 `vt[0]` 深体内，未逐——见 `docs/evidence/e0245.md` 消费注记未决 U-1），
/// 故摘除本触发器的 `action_wrappers` 映射：旧包装句柄对 `TriggerRemoveAction`
/// 成为 no-op，**不会误删此后注册的同 code 入口新动作**。
///
/// 先做触发器类型门：无效／错误类型句柄零副作用（与壳 null 支静默同形）。
/// 条件、事件注册与计数不经此处（清链只触 `+0x44`）。
pub(crate) fn sync_legacy_clear_actions(core: &mut TickExecCore, trigger: i32) {
    if !matches!(core.host.object(trigger), Some(TrigObj::Trigger { .. })) {
        return;
    }
    core.player_trig_geom
        .triggers
        .action_wrappers
        .retain(|_, (owner, _)| *owner != trigger);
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
