//! 发令事件域（2.3 余量·发令事件族，第一百三十八刀）：Issue*Order 受理
//! 时点火三形事件 + GetOrder* 上下文读面。
//!
//! 选型数据驱动：真图 `GetIssuedOrderId` ×62、`TriggerRegisterUnitEvent(
//! EVENT_UNIT_ISSUED_*)` 成组注册（如 war3map.j:15568-15570 一个触发器
//! 挂三形）——此前八 native 在 jassvm 整体缺席。注册面走既有
//! TriggerRegisterUnitEvent/PlayerUnitEvent（码表 75/76/77 与 38/39/40，
//! 生效版 common.j:526-528/585-587 实证），本域只补「点火 + 上下文」。
//!
//! **order id 口径（铁证互证，非社区孤证）**：真图比较值 851971/851983/
//! 851986/852008-13 = **851968 + w3g 动作码**（0x03 右键 smart、0x0F 攻击、
//! 0x12 移动、0x28..0x2D 用物品槽 1-6）——与 w3replay w3g::orders 的
//! 真语料定案表（83/105 刀）逐值对上：`war3map.j:31594 GetIssuedOrderId()
//! != 851983`（attack）、`:19087 == 851971`（smart）、`:17374-17384 ==
//! 852008..852013`（物品槽）。**id↔串全表已落**（[`orders`]，2026-11-07
//! 外查定案：引擎内建递增枚举非哈希、Hive 双源交叉 350 行）——旧
//! 「长串（如 "thunderbolt"）v1 答 0 假设档」翻真（=852095）；表外
//! ≤4 可打印字符仍按 4CC（rawcode 令特例）。
//!
//! 假设档（记此处待真机/后续刀定案）：
//! - **只在受理（返回 true）时点火**——引擎是否对拒令也发事件未证；
//! - 世界侧玩家令不点火（网络命令不经 VM Issue*——需 backend 事件流，
//!   记余量）；`GetUnitCurrentOrder` 同源只记脚本令；
//! - 目标形/无目标形的 GetOrderPointX/Y 答 0（引擎是否回填目标位未证）；
//! - `GetOrderTarget`（widget 基型）解单位与破坏物两臂（后者归
//!   `AttackTree` 事件，见 [`super::sched::OrderCtx::destructible`]）；
//!   物品臂仍答 null（`GetOrderTargetItem`——世界侧 smart 点物令接线后补）；
//! - 杀树事件的 order id 按 attack 851983 记假设档（引擎是否另发独立
//!   id 未逆向）。

use crate::value::{Handle, Value};
use crate::ExecError;

/// 单位级三形（ConvertUnitEvent 实参，生效版 common.j:585-587）
pub(crate) const UNIT_ISSUED_ORDER: u32 = 75;
pub(crate) const UNIT_ISSUED_POINT_ORDER: u32 = 76;
pub(crate) const UNIT_ISSUED_TARGET_ORDER: u32 = 77;
/// 玩家单位级三形（ConvertPlayerUnitEvent 实参，common.j:526-528；
/// 40 兼作 ISSUED_UNIT_ORDER——官方同值别名）
pub(crate) const PLAYER_ISSUED_ORDER: u32 = 38;
pub(crate) const PLAYER_ISSUED_POINT_ORDER: u32 = 39;
pub(crate) const PLAYER_ISSUED_TARGET_ORDER: u32 = 40;

/// 引擎 order id↔串全表（OrderId/OrderId2String 数据面，350 行——
/// 基础命令段 + 技能段 + 物品/特殊段；来源双交叉与本仓锚点互证见其
/// 模块注释）。旧 BASE_ORDERS 六串小表（含 "hold" 假串——原版实为
/// "holdposition"=851993）已被全表吸收修正
mod orders;

/// order 串 → 引擎 order id：**全表优先**（表内含 "heal"/"load" 等
/// 4 字符串，先走 4CC 会撞 rawcode 编码）；表外 ≤4 可打印字符按
/// 4CC（对象编辑器 rawcode 令——建筑升级 orderId == rawcode 特例，
/// Hive #7 实证）；其余（表外长串）0
pub(crate) fn order_id_of(s: &str) -> i32 {
    if let Some(&(id, _)) = orders::ORDER_STRINGS.iter().find(|&&(_, x)| x == s) {
        return id;
    }
    let b = s.as_bytes();
    if b.len() == 4 && b.iter().all(u8::is_ascii_graphic) {
        return i32::from_be_bytes([b[0], b[1], b[2], b[3]]);
    }
    0
}

/// 引擎 order id → order 串（OrderId2String）：全表反查；表外 4CC 段
/// 反解四字符；未识（无串 id——如 FF4 实证 852625 AItb 显影尘，及
/// task/event 段）空串（引擎对未知 id 的口径未证，如实）
/// sim 域 Issue\*OrderById 反查共用（3.11b——Id→串→路由同源）
pub(crate) fn order_string_of(id: i32) -> String {
    if let Some(&(_, s)) = orders::ORDER_STRINGS.iter().find(|&&(x, _)| x == id) {
        return s.to_string();
    }
    let b = id.to_be_bytes();
    if b.iter().all(u8::is_ascii_graphic) {
        return String::from_utf8_lossy(&b).into_owned();
    }
    String::new()
}

/// 无串 order id → 引擎关联技能 4CC（直连路由数据面，278 刀——
/// [`orders::ORDER_ABILITIES`]；消费在 sim 域 ById 第三级：FF4 宝石
/// `IssueImmediateOrderById(852625)` → AItb 显影尘）。无关联 → None
pub(crate) fn order_ability_of(id: i32) -> Option<i32> {
    orders::ORDER_ABILITIES
        .iter()
        .find(|&&(x, _)| x == id)
        .map(|&(_, a)| a)
}

/// 命中本域 native → Some；None = 不是本域的，交给下一层分发
pub(crate) fn native(
    it: &mut super::Interp<'_>,
    name: &str,
    args: &[Value],
    _line: u32,
) -> Option<Result<Value, ExecError>> {
    let r = |v: Value| Some(Ok(v));
    match name {
        "GetIssuedOrderId" => r(Value::Int(it.sched.order_ctx().map_or(0, |c| c.id))),
        "GetOrderPointX" => r(Value::Real(it.sched.order_ctx().map_or(0.0, |c| c.x))),
        "GetOrderPointY" => r(Value::Real(it.sched.order_ctx().map_or(0.0, |c| c.y))),
        // widget 基型：单位臂优先、破坏物臂兜底（TARGET 形两种目标语义
        // 互斥——Attack 是单位、AttackTree 是树）
        "GetOrderTarget" => r(it
            .sched
            .order_ctx()
            .and_then(|c| c.target.or(c.destructible))
            .map_or(Value::Null, Value::Handle)),
        // 只解单位：杀树事件此臂答 null（树不是单位）
        "GetOrderTargetUnit" => r(it
            .sched
            .order_ctx()
            .and_then(|c| c.target)
            .map_or(Value::Null, Value::Handle)),
        "GetOrderTargetItem" => r(Value::Null),
        // 杀树事件的目标树（348 客户端点树后的读面；脚本 IssueTargetOrder
        // 带树句柄同径）。非目标形/目标是单位 → null
        "GetOrderTargetDestructable" => r(it
            .sched
            .order_ctx()
            .and_then(|c| c.destructible)
            .map_or(Value::Null, Value::Handle)),
        "OrderId" => {
            let s = match args.first() {
                Some(Value::Str(s)) => s.as_ref(),
                _ => "",
            };
            r(Value::Int(order_id_of(s)))
        }
        "OrderId2String" => {
            let id = args.first().map_or(0, |v| match v {
                Value::Int(i) => *i,
                _ => 0,
            });
            r(Value::Str(order_string_of(id).into()))
        }
        "GetUnitCurrentOrder" => {
            let lvl = args
                .first()
                .and_then(Value::as_handle)
                .and_then(|h| it.units.get(h))
                .map_or(0, |u| u.current_order);
            r(Value::Int(lvl))
        }
        _ => None,
    }
}

/// 发令事件点火（Issue* 受理路径调）：单位级 + 玩家单位级两轮，
/// 注册序即触发序（fire_unit_event_pair 同构；filter 门在触发器外求值）。
/// ctx 经 Firing.order 栈顶供 handler 读（pop 前同步恢复）
pub(crate) fn fire(
    it: &mut super::Interp<'_>,
    unit: Handle,
    unit_code: u32,
    player_code: u32,
    ctx: super::sched::OrderCtx,
) -> Result<(), ExecError> {
    let Some(owner) = it.units.get(unit).map(|u| u.owner) else {
        return Ok(()); // 已移出表：无主可发（fire_unit_event_pair 同规）
    };
    let unit_regs = it.events.unit_event_regs(unit, unit_code);
    let player_regs = it.events.player_unit_event_regs(owner, player_code);
    for (t, ev) in unit_regs {
        it.sched.push_firing(super::Firing {
            trigger: Some(t),
            unit: Some(unit),
            event: Some(ev),
            order: Some(ctx),
            ..Default::default()
        });
        let res = super::triggers::fire(it, t);
        it.sched.pop_firing();
        res?;
    }
    for (t, ev, filter) in player_regs {
        if let Some(f) = filter {
            it.sched.push_firing(super::Firing {
                unit: Some(unit), // filter 在触发器外：GetTriggeringTrigger 为 null
                player: Some(owner),
                event: Some(ev),
                order: Some(ctx),
                ..Default::default()
            });
            let pass = it.call_code(&f, 0);
            it.sched.pop_firing();
            if !matches!(pass?, Value::Bool(true)) {
                continue;
            }
        }
        it.sched.push_firing(super::Firing {
            trigger: Some(t),
            unit: Some(unit),
            player: Some(owner),
            event: Some(ev),
            order: Some(ctx),
            ..Default::default()
        });
        let res = super::triggers::fire(it, t);
        it.sched.pop_firing();
        res?;
    }
    Ok(())
}

#[cfg(test)]
mod tests;
