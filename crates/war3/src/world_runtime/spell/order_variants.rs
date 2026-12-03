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
mod tests {
    use super::*;
    use std::collections::BTreeMap;

    /// 测试钩子：各族一个固定码；群组立即可选按槽覆盖。
    #[derive(Default)]
    struct Hooks {
        pt: u32,
        tgt: u32,
        imm: u32,
        wpt: u32,
        wtgt: u32,
        build: u32,
        imm_by_slot: BTreeMap<u32, u32>,
        /// 前 N 次 `gate620` 调用固定返 5（模拟「个别单位不可令」）。
        pt_fail_first: u32,
        pt_calls: u32,
    }

    impl OrderGates for Hooks {
        fn can_issue_pt(&mut self, _: u32, _: u32, _: f32, _: f32) -> u32 {
            self.pt_calls += 1;
            if self.pt_calls <= self.pt_fail_first {
                5
            } else {
                self.pt
            }
        }
        fn can_issue_tgt(&mut self, _: u32, _: u32, _: i32) -> u32 {
            self.tgt
        }
        fn can_issue_imm(&mut self, _: u32, slot: u32) -> u32 {
            self.imm_by_slot.get(&slot).copied().unwrap_or(self.imm)
        }
        fn can_issue_widget_pt(&mut self, _: u32, _: u32, _: f32, _: f32, _: bool) -> u32 {
            self.wpt
        }
        fn can_issue_widget_tgt(&mut self, _: u32, _: u32, _: i32, _: bool) -> u32 {
            self.wtgt
        }
        fn build_core(&mut self, _: u32) -> u32 {
            self.build
        }
    }

    fn kinds(log: &[IssueAction]) -> Vec<&'static str> {
        log.iter()
            .map(|a| match a {
                IssueAction::GatePt { .. } => "pt",
                IssueAction::GateTgt { .. } => "tgt",
                IssueAction::GateImm { .. } => "imm",
                IssueAction::GateWidgetPt { .. } => "wpt",
                IssueAction::GateWidgetTgt { .. } => "wtgt",
                IssueAction::BuildCore { .. } => "build",
                IssueAction::Ctor(_) => "ctor",
                IssueAction::Submit { .. } => "submit",
            })
            .collect()
    }

    fn submits(log: &[IssueAction]) -> usize {
        log.iter()
            .filter(|a| matches!(a, IssueAction::Submit { .. }))
            .count()
    }

    const MOVE: u32 = 0xD0012;
    const ATTA: u32 = 0xD000F;
    const STOP: u32 = 0xD0004;

    #[test]
    fn build_variant_true_byte_vectors() {
        let mut log = Vec::new();
        let mut g = Hooks::default();
        // B1：build_core=0 → gate620 → ctor_point(slot=owner) → submit → 1。
        assert_eq!(
            issue_build_order_by_id(&mut g, &mut log, true, 0x6862_6172, 2, 1234.0, -567.0),
            1
        );
        assert_eq!(kinds(&log), vec!["build", "pt", "ctor", "submit"]);
        assert!(matches!(
            log[2],
            IssueAction::Ctor(CtorArgs {
                kind: super::super::issue_core::CtorKind::Point,
                slot: 2,
                ..
            })
        ));
        // B4：0x45 也放行。
        log.clear();
        let mut g45 = Hooks {
            build: 0x45,
            ..Default::default()
        };
        assert_eq!(
            issue_build_order_by_id(&mut g45, &mut log, true, 0x6862_6172, 2, 1.0, 2.0),
            1
        );
        assert_eq!(submits(&log), 1);
        // B5/B5b：0xdc / 7 都在 Build 里被拒。
        for rc in [0xDCu32, 7] {
            log.clear();
            let mut gr = Hooks {
                build: rc,
                ..Default::default()
            };
            assert_eq!(
                issue_build_order_by_id(&mut gr, &mut log, true, 0x6862_6172, 2, 1.0, 2.0),
                0
            );
            assert_eq!(kinds(&log), vec!["build"], "build rc {rc:#x}");
        }
        // B7：gate620=0xdc 在 Build 里是拒（严格 0）。
        log.clear();
        let mut gdc = Hooks {
            pt: 0xDC,
            ..Default::default()
        };
        assert_eq!(
            issue_build_order_by_id(&mut gdc, &mut log, true, 0x6862_6172, 2, 1.0, 2.0),
            0
        );
        assert_eq!(kinds(&log), vec!["build", "pt"]);
        // B3：单位空 → 零调用。
        log.clear();
        assert_eq!(
            issue_build_order_by_id(&mut g, &mut log, false, 0x6862_6172, 2, 1.0, 2.0),
            0
        );
        assert!(log.is_empty());
        // B2：未知名 → 0、零调用。
        assert_eq!(
            issue_build_order(&mut g, &mut log, true, "no-such-order", 2, 1.0, 2.0),
            0
        );
        assert!(log.is_empty());
        // 名形转发（'hfoo' 不在静态表 → 用 'build' 验转发）。
        assert_eq!(
            issue_build_order(&mut g, &mut log, true, "build", 2, 1.0, 2.0),
            1
        );
        assert_eq!(kinds(&log), vec!["build", "pt", "ctor", "submit"]);
    }

    #[test]
    fn instant_variants_true_byte_vectors() {
        let mut log = Vec::new();
        let mut g = Hooks::default();
        // P2：wpt=0 → widget(instant) → 1。
        assert_eq!(
            issue_instant_point_order_by_id(&mut g, &mut log, true, ATTA, 2, 1.0, 2.0),
            1
        );
        assert_eq!(kinds(&log), vec!["wpt", "ctor", "submit"]);
        assert!(matches!(
            log[1],
            IssueAction::Ctor(CtorArgs {
                kind: super::super::issue_core::CtorKind::Widget,
                instant: true,
                ..
            })
        ));
        // P6：0xdc 放行。
        log.clear();
        let mut gdc = Hooks {
            wpt: 0xDC,
            ..Default::default()
        };
        assert_eq!(
            issue_instant_point_order_by_id(&mut gdc, &mut log, true, ATTA, 2, 1.0, 2.0),
            1
        );
        // P5：其余码拒。
        log.clear();
        let mut g9 = Hooks {
            wpt: 9,
            ..Default::default()
        };
        assert_eq!(
            issue_instant_point_order_by_id(&mut g9, &mut log, true, ATTA, 2, 1.0, 2.0),
            0
        );
        assert_eq!(kinds(&log), vec!["wpt"]);
        // P3：单位空 → 零调用。
        log.clear();
        assert_eq!(
            issue_instant_point_order_by_id(&mut g, &mut log, false, ATTA, 2, 1.0, 2.0),
            0
        );
        assert!(log.is_empty());

        // T2：wtgt=0 → 直发，目标 widget 入构造。
        log.clear();
        assert_eq!(
            issue_instant_target_order_by_id(
                &mut g,
                &mut log,
                true,
                ATTA,
                2,
                Some(0x77),
                300.0,
                400.0
            ),
            1
        );
        assert_eq!(kinds(&log), vec!["wtgt", "ctor", "submit"]);
        assert!(matches!(
            log[1],
            IssueAction::Ctor(CtorArgs {
                kind: super::super::issue_core::CtorKind::Widget,
                widget: Some(0x77),
                instant: true,
                ..
            })
        ));
        // T3：0xdc 也直发。
        log.clear();
        let mut gdc = Hooks {
            wtgt: 0xDC,
            ..Default::default()
        };
        assert_eq!(
            issue_instant_target_order_by_id(
                &mut gdc,
                &mut log,
                true,
                ATTA,
                2,
                Some(0x77),
                1.0,
                2.0
            ),
            1
        );
        assert_eq!(kinds(&log), vec!["wtgt", "ctor", "submit"]);
        // T4：目标空 → 仍下发（位置取单位位）。
        log.clear();
        assert_eq!(
            issue_instant_target_order_by_id(&mut g, &mut log, true, ATTA, 2, None, 100.0, 200.0),
            1
        );
        assert!(matches!(
            log[1],
            IssueAction::Ctor(CtorArgs {
                widget: None,
                point: Some((100.0, 200.0)),
                ..
            })
        ));
        // T5/T6：wtgt 非 0/0xdc → 降级即时点。
        log.clear();
        let mut g7 = Hooks {
            wtgt: 7,
            ..Default::default()
        };
        assert_eq!(
            issue_instant_target_order_by_id(
                &mut g7,
                &mut log,
                true,
                ATTA,
                2,
                Some(0x77),
                300.0,
                400.0
            ),
            1
        );
        assert_eq!(kinds(&log), vec!["wtgt", "wpt", "ctor", "submit"]);
        // T7：降级门 4 → 0。
        log.clear();
        let mut g74 = Hooks {
            wtgt: 7,
            wpt: 4,
            ..Default::default()
        };
        assert_eq!(
            issue_instant_target_order_by_id(
                &mut g74,
                &mut log,
                true,
                ATTA,
                2,
                Some(0x77),
                1.0,
                2.0
            ),
            0
        );
        assert_eq!(kinds(&log), vec!["wtgt", "wpt"]);
    }

    #[test]
    fn neutral_variants_true_byte_vectors() {
        let mut log = Vec::new();
        let mut g = Hooks::default();
        // N3：slot=[player+0x30] → imm 构造。
        assert_eq!(
            issue_neutral_immediate_order_by_id(&mut g, &mut log, true, true, ATTA, 3),
            1
        );
        assert_eq!(kinds(&log), vec!["imm", "ctor", "submit"]);
        assert!(matches!(
            log[1],
            IssueAction::Ctor(CtorArgs {
                kind: super::super::issue_core::CtorKind::Imm,
                slot: 3,
                ..
            })
        ));
        // N4：slot 200 不校验。
        log.clear();
        assert_eq!(
            issue_neutral_immediate_order_by_id(&mut g, &mut log, true, true, ATTA, 200),
            1
        );
        // N6：0xdc 放行；N7：5 拒。
        log.clear();
        let mut gdc = Hooks {
            imm: 0xDC,
            ..Default::default()
        };
        assert_eq!(
            issue_neutral_immediate_order_by_id(&mut gdc, &mut log, true, true, ATTA, 3),
            1
        );
        log.clear();
        let mut g5 = Hooks {
            imm: 5,
            ..Default::default()
        };
        assert_eq!(
            issue_neutral_immediate_order_by_id(&mut g5, &mut log, true, true, ATTA, 3),
            0
        );
        assert_eq!(kinds(&log), vec!["imm"]);
        // N1/N2：player/unit 空。
        log.clear();
        assert_eq!(
            issue_neutral_immediate_order_by_id(&mut g, &mut log, false, true, ATTA, 3),
            0
        );
        assert_eq!(
            issue_neutral_immediate_order_by_id(&mut g, &mut log, true, false, ATTA, 3),
            0
        );
        assert!(log.is_empty());

        // Q3：flags 0（未注册）→ 已下发但返 0。
        log.clear();
        assert_eq!(
            issue_neutral_point_order_by_id(
                &mut g,
                &mut log,
                true,
                true,
                0,
                0x7A65_726F,
                3,
                2,
                1.0,
                2.0
            ),
            0
        );
        assert_eq!(kinds(&log), vec!["pt", "ctor", "submit"]);
        // Q4：flags 2 → 点构造、返 1。
        log.clear();
        assert_eq!(
            issue_neutral_point_order_by_id(&mut g, &mut log, true, true, 2, STOP, 3, 2, 1.0, 2.0),
            1
        );
        assert!(matches!(
            log[1],
            IssueAction::Ctor(CtorArgs {
                kind: super::super::issue_core::CtorKind::Point,
                ..
            })
        ));
        // Q6：flags 8 → 以 owner 代 slot、返 0。
        log.clear();
        assert_eq!(
            issue_neutral_point_order_by_id(&mut g, &mut log, true, true, 8, STOP, 3, 2, 1.0, 2.0),
            0
        );
        assert_eq!(
            log[0],
            IssueAction::GatePt {
                order_id: STOP,
                slot: 2
            }
        );
        // Q11：flags 16/1 → 零调用。
        for f in [16u32, 1] {
            log.clear();
            assert_eq!(
                issue_neutral_point_order_by_id(
                    &mut g, &mut log, true, true, f, STOP, 3, 2, 1.0, 2.0
                ),
                0
            );
            assert!(log.is_empty(), "flags {f} 不进门");
        }
        // Q1/Q2：UI/bar 空 → 零调用。
        log.clear();
        assert_eq!(
            issue_neutral_point_order_by_id(&mut g, &mut log, false, true, 2, STOP, 3, 2, 1.0, 2.0),
            0
        );
        assert!(log.is_empty());

        // G7：flags 6、gate830=5、gate620=0 → 目标置空。
        log.clear();
        let mut g5t = Hooks {
            tgt: 5,
            ..Default::default()
        };
        assert_eq!(
            issue_neutral_target_order_by_id(
                &mut g5t, &mut log, true, true, 6, STOP, 3, 0x77, 300.0, 400.0
            ),
            1
        );
        assert!(matches!(
            log[2],
            IssueAction::Ctor(CtorArgs {
                kind: super::super::issue_core::CtorKind::Target,
                widget: None,
                ..
            })
        ));
        // G8：flags 2 → 降级点订单。
        log.clear();
        assert_eq!(
            issue_neutral_target_order_by_id(
                &mut g5t, &mut log, true, true, 2, STOP, 3, 0x77, 300.0, 400.0
            ),
            1
        );
        assert!(matches!(
            log[2],
            IssueAction::Ctor(CtorArgs {
                kind: super::super::issue_core::CtorKind::Point,
                ..
            })
        ));
        // G11：flags 0x80、gate830=5 → 复检后 0（两次门）。
        log.clear();
        assert_eq!(
            issue_neutral_target_order_by_id(
                &mut g5t, &mut log, true, true, 0x80, STOP, 3, 0x77, 1.0, 2.0
            ),
            0
        );
        assert_eq!(kinds(&log), vec!["tgt", "tgt"]);
        // G15/G16：目标/单位空。
        log.clear();
        assert_eq!(
            issue_neutral_target_order_by_id(
                &mut g, &mut log, true, true, 2, STOP, 3, 0x77, 1.0, 2.0
            ),
            1
        );
    }

    #[test]
    fn group_immediate_true_byte_vectors() {
        let mut log = Vec::new();
        let mut g = Hooks::default();
        // I3：3 单位 → 3 提交、返 1。
        let slots = [2u32, 3, 4];
        assert_eq!(
            group_immediate_order_by_id(&mut g, &mut log, true, &slots, ATTA),
            1
        );
        assert_eq!(submits(&log), 3);
        assert_eq!(
            kinds(&log),
            vec!["imm", "ctor", "submit", "imm", "ctor", "submit", "imm", "ctor", "submit"]
        );
        // I4：中间单位门=1 → 2 提交、仍返 1。
        log.clear();
        let mut g4 = Hooks::default();
        g4.imm_by_slot.insert(3, 1);
        assert_eq!(
            group_immediate_order_by_id(&mut g4, &mut log, true, &slots, ATTA),
            1
        );
        assert_eq!(submits(&log), 2);
        // I6：0xdc 在群组里是拒。
        log.clear();
        let mut g6 = Hooks::default();
        g6.imm_by_slot.insert(3, 0xDC);
        assert_eq!(
            group_immediate_order_by_id(&mut g6, &mut log, true, &slots, ATTA),
            1
        );
        assert_eq!(submits(&log), 2);
        // I5：全拒 → 0。
        log.clear();
        let mut g7 = Hooks {
            imm: 1,
            ..Default::default()
        };
        assert_eq!(
            group_immediate_order_by_id(&mut g7, &mut log, true, &slots, ATTA),
            0
        );
        assert_eq!(submits(&log), 0);
        // I7：15 单位无上限（max=-1）。
        log.clear();
        let many: Vec<u32> = (0..15).collect();
        let mut gall = Hooks::default();
        assert_eq!(
            group_immediate_order_by_id(&mut gall, &mut log, true, &many, ATTA),
            1
        );
        assert_eq!(submits(&log), 15);
        // I1/I2：组空。
        log.clear();
        assert_eq!(
            group_immediate_order_by_id(&mut g7, &mut log, false, &slots, ATTA),
            0
        );
        assert_eq!(
            group_immediate_order_by_id(&mut g7, &mut log, true, &[], ATTA),
            0
        );
        assert!(log.is_empty());
    }

    #[test]
    fn group_point_true_byte_vectors() {
        let mut log = Vec::new();
        let mut g = Hooks::default();
        // PP3：flags 0、15 单位 → 12 提交、目标构造（带 obj）。
        assert_eq!(
            group_point_order_by_id(
                &mut g,
                &mut log,
                true,
                15,
                0,
                0x7A65_726F,
                2,
                1234.0,
                -567.0
            ),
            1
        );
        assert_eq!(submits(&log), 12, "12 人上限");
        assert!(matches!(
            log[1],
            IssueAction::Ctor(CtorArgs {
                kind: super::super::issue_core::CtorKind::Target,
                obj_present: true,
                ..
            })
        ));
        // PP4：flags 2 → 点构造。
        log.clear();
        assert_eq!(
            group_point_order_by_id(&mut g, &mut log, true, 12, 2, STOP, 2, 1.0, 2.0),
            1
        );
        assert!(matches!(
            log[1],
            IssueAction::Ctor(CtorArgs {
                kind: super::super::issue_core::CtorKind::Point,
                obj_present: true,
                ..
            })
        ));
        // PP5：仅第 1 次门=5（其余 pt=0 放行）→ 11 提交、返 1（仍门 12 次）。
        log.clear();
        let mut g5 = Hooks {
            pt: 0,
            pt_fail_first: 1,
            ..Default::default()
        };
        assert_eq!(
            group_point_order_by_id(&mut g5, &mut log, true, 12, 2, STOP, 2, 1.0, 2.0),
            1
        );
        assert_eq!(submits(&log), 11);
        assert_eq!(kinds(&log).iter().filter(|k| **k == "pt").count(), 12);
        // PP6：全拒 → 0。
        log.clear();
        let mut g5all = Hooks {
            pt: 5,
            ..Default::default()
        };
        assert_eq!(
            group_point_order_by_id(&mut g5all, &mut log, true, 12, 2, STOP, 2, 1.0, 2.0),
            0
        );
        assert_eq!(submits(&log), 0);
        assert_eq!(kinds(&log), vec!["pt"; 12]);
        // PP7：0xdc 放行。
        log.clear();
        let mut gdc = Hooks {
            pt: 0xDC,
            ..Default::default()
        };
        assert_eq!(
            group_point_order_by_id(&mut gdc, &mut log, true, 12, 2, STOP, 2, 1.0, 2.0),
            1
        );
        assert_eq!(submits(&log), 12);
        // PP1/PP2：组空。
        log.clear();
        assert_eq!(
            group_point_order_by_id(&mut g, &mut log, false, 15, 2, STOP, 2, 1.0, 2.0),
            0
        );
        assert_eq!(
            group_point_order_by_id(&mut g, &mut log, true, 0, 2, STOP, 2, 1.0, 2.0),
            0
        );
        assert!(log.is_empty());
    }

    #[test]
    fn group_target_true_byte_vectors() {
        let mut log = Vec::new();
        let mut g = Hooks::default();
        // TT7：flags 0 → 12 提交。
        assert_eq!(
            group_target_order_by_id(
                &mut g,
                &mut log,
                true,
                15,
                Some(0x77),
                GroupTargetKind::Targetable,
                0,
                0x7A65_726F,
                2,
                300.0,
                400.0
            ),
            1
        );
        assert_eq!(submits(&log), 12);
        // TT14：flags 1 → 零调用、返 0。
        log.clear();
        assert_eq!(
            group_target_order_by_id(
                &mut g,
                &mut log,
                true,
                12,
                Some(0x77),
                GroupTargetKind::Targetable,
                1,
                STOP,
                2,
                1.0,
                2.0
            ),
            0
        );
        assert!(log.is_empty(), "群组核 flags=1 不进门");
        // TT9：flags 2、gate830=5、gate620=0 → 降级点构造。
        log.clear();
        let mut g5 = Hooks {
            tgt: 5,
            ..Default::default()
        };
        assert_eq!(
            group_target_order_by_id(
                &mut g5,
                &mut log,
                true,
                12,
                Some(0x77),
                GroupTargetKind::Targetable,
                2,
                STOP,
                2,
                300.0,
                400.0
            ),
            1
        );
        assert_eq!(submits(&log), 12);
        assert!(matches!(
            log[2],
            IssueAction::Ctor(CtorArgs {
                kind: super::super::issue_core::CtorKind::Point,
                obj_present: true,
                ..
            })
        ));
        // TT10：gate830=0xdc 不接受 → 走 gate620 降级。
        log.clear();
        let mut gdc = Hooks {
            tgt: 0xDC,
            ..Default::default()
        };
        assert_eq!(
            group_target_order_by_id(
                &mut gdc,
                &mut log,
                true,
                12,
                Some(0x77),
                GroupTargetKind::Targetable,
                2,
                STOP,
                2,
                1.0,
                2.0
            ),
            1
        );
        assert_eq!(kinds(&log)[..3], ["tgt", "pt", "ctor"]);
        // TT12：flags 4（无 bit1/bit7）、gate830=5 → 每单位一次门、不发单。
        log.clear();
        assert_eq!(
            group_target_order_by_id(
                &mut g5,
                &mut log,
                true,
                12,
                Some(0x77),
                GroupTargetKind::Targetable,
                4,
                STOP,
                2,
                1.0,
                2.0
            ),
            0
        );
        assert_eq!(kinds(&log), vec!["tgt"; 12]);
        // TT16：flags 0x84、gate830=5 → 每单位两次门（bit7 复检）。
        log.clear();
        assert_eq!(
            group_target_order_by_id(
                &mut g5,
                &mut log,
                true,
                12,
                Some(0x77),
                GroupTargetKind::Targetable,
                0x84,
                STOP,
                2,
                1.0,
                2.0
            ),
            0
        );
        assert_eq!(kinds(&log).len(), 24);
        // TT15：flags 0x80、gate830=0 → 直发。
        log.clear();
        let mut g0 = Hooks::default();
        assert_eq!(
            group_target_order_by_id(
                &mut g0,
                &mut log,
                true,
                12,
                Some(0x77),
                GroupTargetKind::Targetable,
                0x80,
                STOP,
                2,
                1.0,
                2.0
            ),
            1
        );
        assert_eq!(submits(&log), 12);
        // TT3/TT4/TT5：类型预检不合格 → 静默返 1、零回调。
        for kind in [
            GroupTargetKind::NoTypeRecord,
            GroupTargetKind::WrongTag,
            GroupTargetKind::NotTargetable,
        ] {
            log.clear();
            assert_eq!(
                group_target_order_by_id(
                    &mut g0,
                    &mut log,
                    true,
                    12,
                    Some(0x77),
                    kind,
                    0,
                    STOP,
                    2,
                    1.0,
                    2.0
                ),
                1
            );
            assert!(log.is_empty(), "{kind:?} 应零回调");
        }
        // TT1/TT2/TT6：目标空 / 组空 / 空组。
        log.clear();
        assert_eq!(
            group_target_order_by_id(
                &mut g0,
                &mut log,
                true,
                12,
                None,
                GroupTargetKind::Targetable,
                0,
                STOP,
                2,
                1.0,
                2.0
            ),
            0
        );
        assert_eq!(
            group_target_order_by_id(
                &mut g0,
                &mut log,
                false,
                12,
                Some(0x77),
                GroupTargetKind::Targetable,
                0,
                STOP,
                2,
                1.0,
                2.0
            ),
            0
        );
        assert_eq!(
            group_target_order_by_id(
                &mut g0,
                &mut log,
                true,
                0,
                Some(0x77),
                GroupTargetKind::Targetable,
                0,
                STOP,
                2,
                1.0,
                2.0
            ),
            0
        );
        assert!(log.is_empty());
    }

    #[test]
    fn name_forms_resolve_and_reject_unknown() {
        assert_eq!(resolve_order_id("move"), Some(MOVE));
        assert_eq!(resolve_order_id("attack"), Some(ATTA));
        assert_eq!(resolve_order_id("no-such-order"), None);
        let mut log = Vec::new();
        let mut g = Hooks::default();
        for name in [
            "no-such-order",
            "no-such-order-2",
            "no-such-order-3",
            "no-such-order-4",
        ] {
            assert_eq!(
                group_point_order(&mut g, &mut log, true, 12, 2, name, 2, 1.0, 2.0),
                0
            );
            assert_eq!(group_immediate_order(&mut g, &mut log, true, &[2], name), 0);
            assert_eq!(
                group_target_order(
                    &mut g,
                    &mut log,
                    true,
                    12,
                    Some(0x77),
                    GroupTargetKind::Targetable,
                    2,
                    name,
                    2,
                    1.0,
                    2.0
                ),
                0
            );
        }
        assert!(log.is_empty());
    }
}
