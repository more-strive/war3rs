//! 订单名/单位/目标位置/玩家槽等实参解析与下发记账助手（分派体共用）。

use super::*;

/// 名形变体取订单 id：静态表 → 对象名回退 → 4 字符 fourCC（对象名表同构）。
///
/// 未命中（非 4 字符且不在表内）返 0，调用方据此零调用返假（真字节 B2/Q12/G14）。
fn resolve_order_name(core: &TickExecCore, name: &str) -> u32 {
    if name.is_empty() {
        return 0;
    }
    let id = core.spell_orders.str_to_order_id(name);
    if id != 0 {
        return id;
    }
    if name.len() == 4 {
        return crate::world_runtime::spell::data::fourcc(name);
    }
    0
}

/// 变体第 `idx` 实参取订单 id（`ById` 形＝整数实参，名形＝串解析）。
///
/// 解析不出（`0`）时返 `None`：真字节「未知名 → 零调用返假」（B2/Q12/G14），
/// 且订单 id `0` 本身不可能是合法订单。
pub(super) fn variant_order_id(
    core: &TickExecCore,
    args: &[Slot],
    idx: usize,
    by_id: bool,
) -> Option<u32> {
    let id = if by_id {
        int_arg(args, idx) as u32
    } else {
        let name = core
            .literal_text(int_arg(args, idx))
            .unwrap_or("")
            .to_string();
        resolve_order_name(core, &name)
    };
    if id == 0 {
        None
    } else {
        Some(id)
    }
}

/// 单位存在则返其归属玩家槽（`owner`）。
pub(super) fn unit_owner(core: &TickExecCore, unit: i32) -> Option<i32> {
    core.units.get(&unit).map(|u| u.owner)
}

/// 目标 widget 位置；widget 缺失时退回施法者位置（真字节 T4：目标空仍下发）。
pub(super) fn widget_pos(core: &TickExecCore, widget: i32, fallback_unit: i32) -> (f32, f32) {
    if let Some(u) = core.units.get(&widget) {
        return (u.x, u.y);
    }
    if let Some(u) = core.units.get(&fallback_unit) {
        return (u.x, u.y);
    }
    (0.0, 0.0)
}

/// 定位器坐标（`[loc+0x24]/[loc+0x28]`；未命中返 `None`）。
pub(super) fn loc_xy(core: &TickExecCore, loc: i32) -> Option<(f32, f32)> {
    core.locations().get(&loc).map(|l| (l.x, l.y))
}

/// E-0310 L1–L4 and R4: resolve the two native wrappers and feed the shared point-order core.
pub(super) fn issue_unit_point_order(core: &mut TickExecCore, name: &str, args: &[Slot]) -> bool {
    let unit = int_arg(args, 0);
    let Some(record) = core.units.get(&unit).filter(|record| !record.removed) else {
        return false;
    };
    let owner = record.owner as u32;
    let dead = record.flags_5c & 0x100 != 0;
    let Some(order_id) = unit_order_id(core, name, args) else {
        return false;
    };
    let (x, y) = if name.ends_with("Loc") {
        let Some(point) = loc_xy(core, int_arg(args, 2)) else {
            return false;
        };
        point
    } else {
        (real_arg(args, 2), real_arg(args, 3))
    };
    let flags = order_flags(core, order_id);
    let ui = ui_present(core);
    let mut log = Vec::new();
    let ret = crate::world_runtime::spell::issue_core::issue_pt_core(
        &mut RuntimeGates::single(core, unit),
        &mut log,
        ui,
        true,
        flags,
        order_id,
        owner,
        owner,
        x,
        y,
    );
    if let [.., IssueAction::Ctor(order), IssueAction::Submit { .. }] = log.as_slice() {
        let accepted = core.spell_order_queues.entry(unit).or_default().submit(order_id, dead);
        if accepted {
            if let Some(record) = core.units.get_mut(&unit) {
                record.point_orders.push(*order);
            }
            use crate::world_runtime::unit_orders::{ORDER_ATTACK, ORDER_MOVE};
            if matches!(order_id, ORDER_MOVE | ORDER_ATTACK) {
                core.pending_movement_orders.push((unit, *order));
            }
        }
    }
    ret != 0
}

pub(super) fn unit_order_id(core: &TickExecCore, name: &str, args: &[Slot]) -> Option<u32> {
    let id = int_arg(args, 1);
    if name.contains("ById") {
        return Some(id as u32);
    }
    let text = core.literal_text(id).or_else(|| core.strings.get(id))?;
    let order_id = core.spell_orders.str_to_order_id(text);
    (order_id != 0).then_some(order_id)
}

/// E-0310 R4: `IssueTargetOrder` and `IssueTargetOrderById` share the target core.
pub(super) fn issue_unit_target_order(core: &mut TickExecCore, name: &str, args: &[Slot]) -> bool {
    let Some(order_id) = unit_order_id(core, name, args) else {
        return false;
    };
    submit_unit_target_order(core, int_arg(args, 0), order_id, int_arg(args, 2))
}

pub(crate) fn submit_unit_target_order(
    core: &mut TickExecCore, unit: i32, order_id: u32, widget: i32,
) -> bool {
    let Some(record) = core.units.get(&unit).filter(|record| !record.removed) else {
        return false;
    };
    let owner = record.owner as u32;
    let dead = record.flags_5c & 0x100 != 0;
    let Some((x, y)) = core.widget_position(widget) else {
        return false;
    };
    let flags = order_flags(core, order_id);
    let ui = ui_present(core);
    let mut log = Vec::new();
    let result = crate::world_runtime::spell::issue_core::issue_tgt_core(
        &mut RuntimeGates::single(core, unit), &mut log, ui, true, flags,
        order_id, owner, widget, x, y,
    );
    if let [.., IssueAction::Ctor(order), IssueAction::Submit { .. }] = log.as_slice() {
        if core.spell_order_queues.entry(unit).or_default().submit(order_id, dead) {
            if let Some(record) = core.units.get_mut(&unit) {
                record.target_orders.push((order_id as i32, widget, true));
                if order.widget.is_none() {
                    record.point_orders.push(*order);
                }
            }
            use crate::world_runtime::unit_orders::{ORDER_ATTACK, ORDER_MOVE};
            if matches!(order_id, ORDER_MOVE | ORDER_ATTACK) {
                core.pending_movement_orders.push((unit, *order));
            }
        }
    }
    result != 0
}

/// 玩家句柄→0 基槽号（`FUN_6f1d03d0` 解析器的产品面）。
///
/// 句柄域＝`PLAYER_HANDLE_BASE + slot`（`tick_exec::player_slot_of` 同算术；该函数私有，
/// 故此处复刻同一约定）。`Player(i)` 出的句柄是 `0x30000000+i`，**不是**裸索引。
fn player_slot_of(handle: i32) -> Option<i32> {
    let slot = handle.checked_sub(PLAYER_HANDLE_BASE)?;
    (0..16).contains(&slot).then_some(slot)
}

/// 发令槽（`[player+0x30]`）：玩家存在取 0 基槽，否则 0（真字节 N4：不校验仍下发）。
pub(super) fn player_slot(_core: &TickExecCore, player: i32) -> i32 {
    player_slot_of(player).unwrap_or(0)
}

/// 玩家存在性（真字节 N1/N2：解析失败 → 立即返假、零调用）。
pub(super) fn player_exists(_core: &TickExecCore, player: i32) -> bool {
    player_slot_of(player).is_some()
}

/// CGameUI 是否在场（模型层恒在场：`IssueNeutral*` 的 `UI/bar` 空门在本产品面不触发）。
pub(super) fn ui_present(_core: &TickExecCore) -> bool {
    true
}

/// 取 `bar->GetOrderFlags(orderId)`（首次调用装载 33 处已知站点）。
pub(super) fn order_flags(core: &mut TickExecCore, order_id: u32) -> u32 {
    core.spell_orders.ensure_bar();
    core.spell_orders.bar().get_order_flags(order_id)
}

/// 组内有效成员（句柄序；无效引用在入口剔除）。
pub(super) fn group_members(core: &TickExecCore, group: i32) -> Vec<i32> {
    core.group_members(group)
        .map(|m| {
            m.iter()
                .copied()
                .filter(|u| core.units.contains_key(u))
                .collect()
        })
        .unwrap_or_default()
}

/// 把下发日志里的每次 `Submit` 记到对应单位（订单队列＋记录面）。
pub(super) fn apply_issue_log(core: &mut TickExecCore, targets: &[i32], actions: &[IssueAction]) {
    let mut it = targets.iter().copied();
    for a in actions {
        let IssueAction::Submit { order_id } = a else {
            continue;
        };
        let Some(unit) = it.next() else { break };
        if let Some(rec) = core.units.get_mut(&unit) {
            rec.immediate_orders.push((*order_id as i32, true));
        }
        core.spell_order_queues
            .entry(unit)
            .or_default()
            .submit(*order_id, false);
    }
}

/// 4CC 整数值 → 可读串（四字节皆可打印 ASCII 才算）。
pub(super) fn four_cc_text(key: u32) -> Option<String> {
    let b = key.to_le_bytes();
    if b.iter().all(|c| c.is_ascii_graphic() || *c == b' ') {
        Some(String::from_utf8_lossy(&b).to_string())
    } else {
        None
    }
}

/// `AbilityId@0x6f1d9b60`：4CC → def 表驻留 id（未登记 → 0）。
pub(super) fn ability_id_lookup(core: &TickExecCore, name: &str) -> i32 {
    if name.is_empty() {
        return 0;
    }
    let key = crate::world_runtime::spell::data::fourcc(name);
    core.spell_defs
        .keys()
        .position(|k| *k == key)
        .map(|i| (i + 1) as i32)
        .unwrap_or(0)
}
