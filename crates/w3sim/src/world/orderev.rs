//! 发令事件域（世界侧半边，139 余量闭账）：`apply` 受理成功的命令入队
//! 供宿主回灌 VM 发令三形事件（脚本 Issue 与网络玩家令**同径**——单一
//! 事件源去重：139 的 native 侧直接点火已删，本域是唯一生产点）。
//!
//! 事件只带**语义 kind**不带数字 order id——id 表（851968+w3g 动作码）
//! 归消费侧（w3jassvm orderev，双 crate 同值集先例：classify 分类位）。
//! `Cast` 不入队：技能令的事件面由施法五相位（Channel..Endcast）覆盖，
//! 重复发令事件只会制造双计（记档）。

use crate::entity::Order;
use crate::EntityId;

use super::World;

/// 发令事件语义形（消费侧映射三形事件与 order id）
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OrderEventKind {
    /// 显式移动（POINT 形，id=851986 move）
    Move,
    /// 攻击移动（POINT 形，id=851983 attack——引擎对 attack-move 发何 id
    /// 未证，按 attack 姿态记假设档）
    AttackMove,
    /// 显式攻击（TARGET 形，id=851983）
    Attack,
    /// 停止（无目标形，id=851972）
    Stop,
}

/// 一条已受理命令的事件镜像（apply Ok 即入队，drain 取走即清）
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct OrderEvent {
    pub unit: EntityId,
    pub kind: OrderEventKind,
    /// 点形才有坐标（目标/无目标形 0,0——与 VM 侧 OrderCtx 口径一致）
    pub x: f32,
    pub y: f32,
    /// 目标形的目标实体（Attack）；其余 None
    pub target: Option<EntityId>,
}

impl World {
    /// 取走累积的发令事件（宿主每泵调；取走即清——spell/buff 事件同款）
    pub fn drain_order_events(&mut self) -> Vec<OrderEvent> {
        std::mem::take(&mut self.order_events)
    }
}

/// apply 受理成功后的入队点（world.rs apply 尾部调；Cast 不入队）
pub(super) fn push(world: &mut World, o: &Order) {
    let ev = match *o {
        Order::Move { unit, x, y } => OrderEvent {
            unit,
            kind: OrderEventKind::Move,
            x,
            y,
            target: None,
        },
        Order::AttackMove { unit, x, y } => OrderEvent {
            unit,
            kind: OrderEventKind::AttackMove,
            x,
            y,
            target: None,
        },
        Order::Attack { unit, target } => OrderEvent {
            unit,
            kind: OrderEventKind::Attack,
            x: 0.0,
            y: 0.0,
            target: Some(target),
        },
        Order::Stop { unit } => OrderEvent {
            unit,
            kind: OrderEventKind::Stop,
            x: 0.0,
            y: 0.0,
            target: None,
        },
        // 技能令：五相位事件已覆盖（模块注释），不入队
        Order::Cast { .. } => return,
        // 购物令（3.4 购买链）：order id 挂在物品上（ById 面），v1 不镜像
        // ——SELL_ITEM(271) 事件已是购物的脚本可见面
        Order::BuyItem { .. } => return,
        // 用物品令（真人操作链）：order id 同样挂在物品上（ById 面），
        // v1 不镜像——施法若成立，五相位事件已是脚本可见面
        Order::UseItem { .. } => return,
        // 学技能令（真人操作链第二刀）：学习令 id 未证（引擎内部 + 按钮
        // 不走 Issue*Order），v1 不镜像
        Order::LearnSkill { .. } => return,
        // 聊天令（真人聊天链）：无单位面，无发令事件可镜像
        Order::Chat { .. } => return,
        // 排队包裹不镜像（ADR-0017：apply 剥壳后按**内令**推送——排队令
        // 的发令镜像已在入队拍以内令形态发生；此臂是穷举护栏）
        Order::Queued(_) => return,
    };
    world.order_events.push(ev);
}

#[cfg(test)]
mod tests;
