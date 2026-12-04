//! S9：20 名 `IssueBuild*` / `IssueInstant*` / `IssueNeutral*` / `Group*Order*` 变体。
//!
//! 证据（`docs/evidence/e0310.md` 增补二 事实六；`e0310-e0309-e0308-e0247-closure.txt`
//! §Q1 的 B/P/T/N/Q/G/I/PP/TT 向量，共 180 条真字节断言）：每条变体都是
//! **入口校验 → 门（`Unit_CanIssue*` / `BuildOrder_Core`）→ `COrder*_Ctor` → `Unit_SubmitOrder`**
//! 的固定链。本模块只承载该链的**路由与返回值**，门值由 [`OrderGates`] 供给
//! （桥＝真链归并；测试＝钩子）。
//!
//! 逐族要点（真字节）：
//! - **Build**：`BuildOrder_Core` 先跑，只有 `0`/`0x45` 放行（`0xdc` 在 Build 里是**拒**）；
//!   随后 `gate620` 也只认 `0`（`0xdc` 同样拒），`COrderPoint(slot=owner)` 提交返 1。
//! - **InstantPoint**：`gate6d0`（`Unit_CanIssueWidgetPt`，`instant=true`）∈{0,0xdc} 放行，
//!   `COrderWidget(widget=0, instant=true, pos)` 提交返 1。
//! - **InstantTarget**：`gate780` 命中 `0` 或 `0xdc` → 直发（目标位取自目标 widget，目标空则
//!   取单位位）；**其余任意码都降级**再走 `gate6d0`（`instant=true`，点＝目标位），过则返 1。
//! - **NeutralImmediate**：`gate540`∈{0,0xdc} 放行，`COrderImm(slot=[player+0x30])` 返 1；
//!   `IssueImmediateOrderById` 共用同一核，只是 `slot=owner`。
//! - **NeutralPoint**：`flags=bar.GetOrderFlags(id)`，语义完全等同 [`super::issue_core::issue_pt_core`]：
//!   未注册（`0`）→ 已下发但**返 0**；`bit1` 位 → 返 1；仅 `bit3` → 以 owner 代 slot、已下发**返 0**；
//!   其余位 → 不进门返 0。
//! - **NeutralTarget**：语义等同 [`super::issue_core::issue_tgt_core`]（`bit2` → 目标置空、
//!   `bit1` 无 `bit2` → 降级点订单、`0x80` → 尾段复检）。
//! - **GroupImmediate**：逐单位 `gate540`，**只有 `0` 放行**（`0xdc` 在群组里是**拒**），
//!   无 12 人上限（`max=-1`），任一提交即返 1。
//! - **GroupPoint**：只取前 **12** 个单位（`max=0xc`），`gate620`∈{0,0xdc}，`bit1` 位 → `COrderPoint`
//!   否则 `COrderTarget(目标置空)`；**`flags==0` 也返 1**（与单发 point 核返 0 相反）；
//!   群组构造均带 `obj`（组对象）槽。
//! - **GroupTarget**：只取前 12 个；`gate830` **只认 `0`**（`0xdc` 不接受，与单发相反）；
//!   `flags` 无 `bit1/bit2/bit7` 且非 `0` → 不进门、不提交（`flags=1` 群组里什么都不发，
//!   而单发 tgt 核 `flags=1` 会走尾段——这是两核的真字节差异）。
//!
//! **产品近似（`U-S19` 续）**：`gate620/gate830/gate540` 内部「逐能力 `vt+0x25c/0x260` 订单匹配」
//! 与「全链最小错误码」归并次序仍未逐句建模（见 [`super::issue_core`] 模块头），此处只按
//! 真字节的**门返回值语义**分派。

use super::issue_core::{ctor_and_submit, order_error_ok, CtorArgs, IssueAction, OrderGates};
use super::order_table::ORDER_TABLE;

/// 群组点/目标订单的单位上限（真字节 `max = 0xc`）。
pub const GROUP_UNIT_CAP: u32 = 0xC;

/// `BuildOrder_Core@0x6f651920` 的第二放行码（`0x45`；`0xdc` 不放行）。
pub const BUILD_OK_ALT: u32 = 0x45;

/// 群组目标 widget 类型的预检结论（`GroupTargetOrder*` 在空组检查之前先看它）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GroupTargetKind {
    /// 类型记录为空 → 返 1、零回调。
    NoTypeRecord,
    /// 类型 tag 非目标类（真字节比对 `'lgal'`）→ 返 1、零回调。
    WrongTag,
    /// 类型记录 `+0x20 != 0`（不可作目标）→ 返 1、零回调。
    NotTargetable,
    /// 合法目标：进入逐单位门/构造/提交。
    Targetable,
}

impl GroupTargetKind {
    /// 预检是否「静默成功」（返 1 但不发任何订单）。
    fn silent_ok(self) -> bool {
        self != GroupTargetKind::Targetable
    }
}

/// 名形变体的串→ID 解析（`StrToOrderId` 静态表；未命中返 `None`＝入口直接返 0）。
pub fn resolve_order_id(name: &str) -> Option<u32> {
    ORDER_TABLE
        .iter()
        .find(|(n, _)| *n == name)
        .map(|(_, id)| *id)
}

// ===== 门调用＋记录的薄封装（与两核同序：先记录后取门值） =====

fn log_gate_pt(
    g: &mut dyn OrderGates,
    log: &mut Vec<IssueAction>,
    id: u32,
    slot: u32,
    x: f32,
    y: f32,
) -> u32 {
    log.push(IssueAction::GatePt { order_id: id, slot });
    g.can_issue_pt(id, slot, x, y)
}

fn log_gate_tgt(
    g: &mut dyn OrderGates,
    log: &mut Vec<IssueAction>,
    id: u32,
    slot: u32,
    widget: i32,
) -> u32 {
    log.push(IssueAction::GateTgt { order_id: id, slot });
    g.can_issue_tgt(id, slot, widget)
}

fn log_gate_imm(g: &mut dyn OrderGates, log: &mut Vec<IssueAction>, id: u32, slot: u32) -> u32 {
    log.push(IssueAction::GateImm { order_id: id, slot });
    g.can_issue_imm(id, slot)
}

fn log_gate_wpt(
    g: &mut dyn OrderGates,
    log: &mut Vec<IssueAction>,
    id: u32,
    slot: u32,
    x: f32,
    y: f32,
    instant: bool,
) -> u32 {
    log.push(IssueAction::GateWidgetPt { order_id: id, slot });
    g.can_issue_widget_pt(id, slot, x, y, instant)
}

fn log_gate_wtgt(
    g: &mut dyn OrderGates,
    log: &mut Vec<IssueAction>,
    id: u32,
    slot: u32,
    widget: i32,
    instant: bool,
) -> u32 {
    log.push(IssueAction::GateWidgetTgt { order_id: id, slot });
    g.can_issue_widget_tgt(id, slot, widget, instant)
}

// ===== Build =====

/// `IssueBuildOrderById(unit, orderId, x, y)`。
pub fn issue_build_order_by_id(
    gates: &mut dyn OrderGates,
    log: &mut Vec<IssueAction>,
    unit_ok: bool,
    order_id: u32,
    slot: u32,
    x: f32,
    y: f32,
) -> u32 {
    if !unit_ok {
        return 0;
    }
    log.push(IssueAction::BuildCore { order_id });
    let rc = gates.build_core(order_id);
    if rc != 0 && rc != BUILD_OK_ALT {
        return 0;
    }
    // Build 内的 gate620 只认 0（0xdc 是拒）。
    if log_gate_pt(gates, log, order_id, slot, x, y) != 0 {
        return 0;
    }
    ctor_and_submit(log, CtorArgs::point(order_id, slot, x, y));
    1
}

/// `IssueBuildOrder(unit, orderName, x, y)`：未知名 → 0、零调用。
pub fn issue_build_order(
    gates: &mut dyn OrderGates,
    log: &mut Vec<IssueAction>,
    unit_ok: bool,
    order_name: &str,
    slot: u32,
    x: f32,
    y: f32,
) -> u32 {
    let Some(id) = resolve_order_id(order_name) else {
        return 0;
    };
    issue_build_order_by_id(gates, log, unit_ok, id, slot, x, y)
}

// ===== InstantPoint =====

/// `IssueInstantPointOrderById(unit, orderId, x, y)`。
pub fn issue_instant_point_order_by_id(
    gates: &mut dyn OrderGates,
    log: &mut Vec<IssueAction>,
    unit_ok: bool,
    order_id: u32,
    slot: u32,
    x: f32,
    y: f32,
) -> u32 {
    if !unit_ok {
        return 0;
    }
    if !order_error_ok(log_gate_wpt(gates, log, order_id, slot, x, y, true)) {
        return 0;
    }
    ctor_and_submit(log, CtorArgs::widget(order_id, slot, None, true, x, y));
    1
}

/// `IssueInstantPointOrder(unit, orderName, x, y)`。
pub fn issue_instant_point_order(
    gates: &mut dyn OrderGates,
    log: &mut Vec<IssueAction>,
    unit_ok: bool,
    order_name: &str,
    slot: u32,
    x: f32,
    y: f32,
) -> u32 {
    let Some(id) = resolve_order_id(order_name) else {
        return 0;
    };
    issue_instant_point_order_by_id(gates, log, unit_ok, id, slot, x, y)
}

// ===== InstantTarget =====

/// `IssueInstantTargetOrderById(unit, orderId, targetWidget)`；`x/y`＝目标位（目标空时＝单位位）。
#[allow(clippy::too_many_arguments)]
pub fn issue_instant_target_order_by_id(
    gates: &mut dyn OrderGates,
    log: &mut Vec<IssueAction>,
    unit_ok: bool,
    order_id: u32,
    slot: u32,
    widget: Option<i32>,
    x: f32,
    y: f32,
) -> u32 {
    if !unit_ok {
        return 0;
    }
    let w = widget.unwrap_or(0);
    let r = log_gate_wtgt(gates, log, order_id, slot, w, true);
    // 直发：0 与 0xdc 都接受；目标为空也照发（位置取单位位）。
    if r == 0 || r == 0xDC {
        ctor_and_submit(log, CtorArgs::widget(order_id, slot, widget, true, x, y));
        return 1;
    }
    // 其余任意码都降级到「即时点」门，点＝目标位。
    if !order_error_ok(log_gate_wpt(gates, log, order_id, slot, x, y, true)) {
        return 0;
    }
    ctor_and_submit(log, CtorArgs::widget(order_id, slot, None, true, x, y));
    1
}

/// `IssueInstantTargetOrder(unit, orderName, targetWidget)`。
#[allow(clippy::too_many_arguments)]
pub fn issue_instant_target_order(
    gates: &mut dyn OrderGates,
    log: &mut Vec<IssueAction>,
    unit_ok: bool,
    order_name: &str,
    slot: u32,
    widget: Option<i32>,
    x: f32,
    y: f32,
) -> u32 {
    let Some(id) = resolve_order_id(order_name) else {
        return 0;
    };
    issue_instant_target_order_by_id(gates, log, unit_ok, id, slot, widget, x, y)
}

// ===== NeutralImmediate =====

/// `IssueNeutralImmediateOrderById(player, unit, orderId)`；`slot`＝`[player+0x30]`（不校验）。
pub fn issue_neutral_immediate_order_by_id(
    gates: &mut dyn OrderGates,
    log: &mut Vec<IssueAction>,
    player_ok: bool,
    unit_ok: bool,
    order_id: u32,
    slot: u32,
) -> u32 {
    if !player_ok || !unit_ok {
        return 0;
    }
    if !order_error_ok(log_gate_imm(gates, log, order_id, slot)) {
        return 0;
    }
    ctor_and_submit(log, CtorArgs::imm(order_id, slot));
    1
}

/// `IssueNeutralImmediateOrder(player, unit, orderName)`。
pub fn issue_neutral_immediate_order(
    gates: &mut dyn OrderGates,
    log: &mut Vec<IssueAction>,
    player_ok: bool,
    unit_ok: bool,
    order_name: &str,
    slot: u32,
) -> u32 {
    let Some(id) = resolve_order_id(order_name) else {
        return 0;
    };
    issue_neutral_immediate_order_by_id(gates, log, player_ok, unit_ok, id, slot)
}

// ===== NeutralPoint =====

/// `IssueNeutralPointOrderById(player, ui, bar, unit, orderId, x, y)`。
///
/// `flags` ＝ `bar->GetOrderFlags(orderId)`；路由与 [`super::issue_core::issue_pt_core`] 同。
#[allow(clippy::too_many_arguments)]
pub fn issue_neutral_point_order_by_id(
    gates: &mut dyn OrderGates,
    log: &mut Vec<IssueAction>,
    ui_ok: bool,
    bar_ok: bool,
    flags: u32,
    order_id: u32,
    slot: u32,
    owner_slot: u32,
    x: f32,
    y: f32,
) -> u32 {
    super::issue_core::issue_pt_core(
        gates, log, ui_ok, bar_ok, flags, order_id, slot, owner_slot, x, y,
    )
}

/// `IssueNeutralPointOrder(player, unit, orderName, x, y)`。
#[allow(clippy::too_many_arguments)]
pub fn issue_neutral_point_order(
    gates: &mut dyn OrderGates,
    log: &mut Vec<IssueAction>,
    ui_ok: bool,
    bar_ok: bool,
    flags: u32,
    order_name: &str,
    slot: u32,
    owner_slot: u32,
    x: f32,
    y: f32,
) -> u32 {
    let Some(id) = resolve_order_id(order_name) else {
        return 0;
    };
    issue_neutral_point_order_by_id(gates, log, ui_ok, bar_ok, flags, id, slot, owner_slot, x, y)
}

// ===== NeutralTarget =====

/// `IssueNeutralTargetOrderById(player, unit, orderId, targetWidget)`。
#[allow(clippy::too_many_arguments)]
pub fn issue_neutral_target_order_by_id(
    gates: &mut dyn OrderGates,
    log: &mut Vec<IssueAction>,
    ui_ok: bool,
    bar_ok: bool,
    flags: u32,
    order_id: u32,
    slot: u32,
    widget: i32,
    x: f32,
    y: f32,
) -> u32 {
    super::issue_core::issue_tgt_core(
        gates, log, ui_ok, bar_ok, flags, order_id, slot, widget, x, y,
    )
}

/// `IssueNeutralTargetOrder(player, unit, orderName, targetWidget)`。
#[allow(clippy::too_many_arguments)]
pub fn issue_neutral_target_order(
    gates: &mut dyn OrderGates,
    log: &mut Vec<IssueAction>,
    ui_ok: bool,
    bar_ok: bool,
    flags: u32,
    order_name: &str,
    slot: u32,
    widget: i32,
    x: f32,
    y: f32,
) -> u32 {
    let Some(id) = resolve_order_id(order_name) else {
        return 0;
    };
    issue_neutral_target_order_by_id(gates, log, ui_ok, bar_ok, flags, id, slot, widget, x, y)
}

// ===== GroupImmediate =====

/// `GroupImmediateOrderById(group, orderId)`：`slots`＝组内有效成员的 owner 槽。
///
/// 无 12 人上限（真字节 `max=-1`）；`gate540` **只认 `0`**；无效引用在入口已被剔除，
/// 此处只按给定槽逐发。
pub fn group_immediate_order_by_id(
    gates: &mut dyn OrderGates,
    log: &mut Vec<IssueAction>,
    group_ok: bool,
    slots: &[u32],
    order_id: u32,
) -> u32 {
    if !group_ok || slots.is_empty() {
        return 0;
    }
    let mut any = 0;
    for slot in slots {
        if log_gate_imm(gates, log, order_id, *slot) != 0 {
            continue;
        }
        ctor_and_submit(log, CtorArgs::imm(order_id, *slot));
        any = 1;
    }
    any
}

/// `GroupImmediateOrder(group, orderName)`。
pub fn group_immediate_order(
    gates: &mut dyn OrderGates,
    log: &mut Vec<IssueAction>,
    group_ok: bool,
    slots: &[u32],
    order_name: &str,
) -> u32 {
    let Some(id) = resolve_order_id(order_name) else {
        return 0;
    };
    group_immediate_order_by_id(gates, log, group_ok, slots, id)
}

// ===== GroupPoint =====

/// `GroupPointOrderById(group, orderId, x, y)`：前 12 个单位，`bit1` → 点构造，否则目标构造。
#[allow(clippy::too_many_arguments)]
pub fn group_point_order_by_id(
    gates: &mut dyn OrderGates,
    log: &mut Vec<IssueAction>,
    group_ok: bool,
    unit_count: u32,
    flags: u32,
    order_id: u32,
    owner_slot: u32,
    x: f32,
    y: f32,
) -> u32 {
    if !group_ok || unit_count == 0 {
        return 0;
    }
    let f = flags & super::command_bar::ORDER_FLAG_ROUTE_MASK;
    let n = unit_count.min(GROUP_UNIT_CAP);
    let mut any = 0;
    for _ in 0..n {
        if !order_error_ok(log_gate_pt(gates, log, order_id, owner_slot, x, y)) {
            continue;
        }
        let args = if f & super::command_bar::ORDER_FLAG_POINT != 0 {
            CtorArgs::point(order_id, owner_slot, x, y)
        } else {
            CtorArgs::target(order_id, owner_slot, None, x, y)
        };
        ctor_and_submit(log, args.with_obj());
        any = 1;
    }
    any
}

/// `GroupPointOrder(group, orderName, x, y)`。
#[allow(clippy::too_many_arguments)]
pub fn group_point_order(
    gates: &mut dyn OrderGates,
    log: &mut Vec<IssueAction>,
    group_ok: bool,
    unit_count: u32,
    flags: u32,
    order_name: &str,
    owner_slot: u32,
    x: f32,
    y: f32,
) -> u32 {
    let Some(id) = resolve_order_id(order_name) else {
        return 0;
    };
    group_point_order_by_id(
        gates, log, group_ok, unit_count, flags, id, owner_slot, x, y,
    )
}

// ===== GroupTarget =====

/// `GroupTargetOrderById(group, orderId, targetWidget)`。
///
/// `gate830` 只认 `0`（`0xdc` 不接受）；`widget_kind` 为类型预检结论。
#[allow(clippy::too_many_arguments)]
pub fn group_target_order_by_id(
    gates: &mut dyn OrderGates,
    log: &mut Vec<IssueAction>,
    group_ok: bool,
    unit_count: u32,
    widget: Option<i32>,
    widget_kind: GroupTargetKind,
    flags: u32,
    order_id: u32,
    owner_slot: u32,
    x: f32,
    y: f32,
) -> u32 {
    let Some(w) = widget else {
        return 0;
    };
    if !group_ok {
        return 0;
    }
    if widget_kind.silent_ok() {
        // 类型不合格：静默返 1、零回调（真字节 TT3/TT4/TT5）。
        return 1;
    }
    if unit_count == 0 {
        return 0;
    }
    let f = flags & super::command_bar::ORDER_FLAG_ROUTE_MASK;
    // 真字节 TT14：群组核 flags 无 bit1/bit2/bit7 且非 0 → 不进门、不提交（返 0）。
    if f != 0 && f & 0x6 == 0 && f & super::command_bar::ORDER_FLAG_TAIL_RECHECK == 0 {
        return 0;
    }
    let n = unit_count.min(GROUP_UNIT_CAP);
    let mut any = 0;
    for _ in 0..n {
        if log_gate_tgt(gates, log, order_id, owner_slot, w) == 0 {
            ctor_and_submit(
                log,
                CtorArgs::target(order_id, owner_slot, Some(w), x, y).with_obj(),
            );
            any = 1;
            continue;
        }
        if f & super::command_bar::ORDER_FLAG_POINT != 0 {
            if order_error_ok(log_gate_pt(gates, log, order_id, owner_slot, x, y)) {
                let args = if f & super::command_bar::ORDER_FLAG_SPECIAL_POINT != 0 {
                    CtorArgs::target(order_id, owner_slot, None, x, y)
                } else {
                    CtorArgs::point(order_id, owner_slot, x, y)
                };
                ctor_and_submit(log, args.with_obj());
                any = 1;
                continue;
            }
        }
        // bit7：门再复检一次（`0xdc` 仍不接受）。
        if f & super::command_bar::ORDER_FLAG_TAIL_RECHECK != 0
            && log_gate_tgt(gates, log, order_id, owner_slot, w) == 0
        {
            ctor_and_submit(
                log,
                CtorArgs::target(order_id, owner_slot, Some(w), x, y).with_obj(),
            );
            any = 1;
        }
    }
    any
}

/// `GroupTargetOrder(group, orderName, targetWidget)`。
#[allow(clippy::too_many_arguments)]
pub fn group_target_order(
    gates: &mut dyn OrderGates,
    log: &mut Vec<IssueAction>,
    group_ok: bool,
    unit_count: u32,
    widget: Option<i32>,
    widget_kind: GroupTargetKind,
    flags: u32,
    order_name: &str,
    owner_slot: u32,
    x: f32,
    y: f32,
) -> u32 {
    let Some(id) = resolve_order_id(order_name) else {
        return 0;
    };
    group_target_order_by_id(
        gates,
        log,
        group_ok,
        unit_count,
        widget,
        widget_kind,
        flags,
        id,
        owner_slot,
        x,
        y,
    )
}

/// `GroupPointOrderByIdLoc` / `GroupPointOrderLoc`：定位器坐标（`[loc+0x24]`/`[loc+0x28]`）
/// 由调用方取出后走 [`group_point_order_by_id`]；定位器为空时入口返 0（真字节 PP8）。

#[cfg(test)]
mod tests;
