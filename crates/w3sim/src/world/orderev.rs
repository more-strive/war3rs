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
    /// 保持姿态（H 键；id=851993 holdposition——orderev/orders 表互证）
    Hold,
    /// 巡逻（P 键；id=851990 patrol——orderev/orders 表互证）
    Patrol,
    /// 攻击破坏物（TARGET 形，id=851983 attack——**假设档**：引擎对杀树
    /// 发 attack 还是独立 order id 未逆向，按 attack 姿态记；真机/REA
    /// 定案归后续）。目标是破坏物而非实体 id，见 [`OrderEvent::destructible`]
    AttackTree,
}

/// 事件相位（ADR-0017 分刀 2）：同一事件线形携带三种触发语境——
/// 触发器点火与 `GetUnitCurrentOrder` 状态同步**解耦**（分刀 2 修 289
/// 遗留语义疣：入队拍事件曾把 current_order 翻到**尚未执行**的队令上，
/// 弹栈执行反而无人同步——脚本眼里「当前令」失真）
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OrderEventPhase {
    /// 显式令受理：点火触发 + 同步 current_order（既有行为）
    Issue,
    /// 队列入队镜像：点火触发（受理即镜像，289 假设档），**不**翻
    /// current_order——队令还没执行
    QueuedIssue,
    /// 队列弹栈开始执行：只同步 current_order（此刻才是真「当前令」），
    /// **不**点火——「弹栈不重发」（那是执行不是新发令，289 语义维持）
    PopExec,
}

/// 一条已受理命令的事件镜像（apply/弹栈 Ok 即入队，drain 取走即清）
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct OrderEvent {
    pub unit: EntityId,
    pub kind: OrderEventKind,
    /// 点形才有坐标（目标/无目标形 0,0——与 VM 侧 OrderCtx 口径一致）
    pub x: f32,
    pub y: f32,
    /// 目标形的目标实体（Attack）；其余 None
    pub target: Option<EntityId>,
    /// 目标形且目标是破坏物时的世界破坏物 id（AttackTree）；其余 None。
    /// 与 [`Self::target`] 互斥——304 定档：破坏物不在实体 id 空间，
    /// 两臂各占一个字段（不硬塞同一个 Option）
    pub destructible: Option<u32>,
    /// 触发语境（见 [`OrderEventPhase`]）
    pub phase: OrderEventPhase,
}

impl World {
    /// 取走累积的发令事件（宿主每泵调；取走即清——spell/buff 事件同款）
    pub fn drain_order_events(&mut self) -> Vec<OrderEvent> {
        std::mem::take(&mut self.order_events)
    }
}

/// 事件入队点（apply 尾部 Issue/QueuedIssue、advance_queue PopExec 调；
/// Cast 不入队）。PushExec 相名混称记档：枚举值是 [`OrderEventPhase`]，
/// 本函数按 phase 参数分形
pub(super) fn push(world: &mut World, o: &Order, phase: OrderEventPhase) {
    let ev = match *o {
        Order::Move { unit, x, y } => OrderEvent {
            unit,
            kind: OrderEventKind::Move,
            x,
            y,
            target: None,
            destructible: None,
            phase,
        },
        Order::AttackMove { unit, x, y } => OrderEvent {
            unit,
            kind: OrderEventKind::AttackMove,
            x,
            y,
            target: None,
            destructible: None,
            phase,
        },
        Order::Attack { unit, target } => OrderEvent {
            unit,
            kind: OrderEventKind::Attack,
            x: 0.0,
            y: 0.0,
            target: Some(target),
            destructible: None,
            phase,
        },
        // 攻击破坏物：目标形但目标在破坏物 id 空间——target 留空
        Order::AttackTree { unit, destructible } => OrderEvent {
            unit,
            kind: OrderEventKind::AttackTree,
            // 目标形无坐标（与 Attack 同口径，VM 侧 GetOrderPointX/Y 答 0）
            x: 0.0,
            y: 0.0,
            target: None,
            destructible: Some(destructible),
            phase,
        },
        Order::Stop { unit } => OrderEvent {
            unit,
            kind: OrderEventKind::Stop,
            x: 0.0,
            y: 0.0,
            target: None,
            destructible: None,
            phase,
        },
        Order::Hold { unit } => OrderEvent {
            unit,
            kind: OrderEventKind::Hold,
            x: 0.0,
            y: 0.0,
            target: None,
            destructible: None,
            phase,
        },
        Order::Patrol { unit, x, y } => OrderEvent {
            unit,
            kind: OrderEventKind::Patrol,
            x,
            y,
            target: None,
            destructible: None,
            phase,
        },
        // 技能令：五相位事件已覆盖（模块注释），不入队
        Order::Cast { .. } => return,
        // 购物令（3.4 购买链）：order id 挂在物品上（ById 面），v1 不镜像
        // ——SELL_ITEM(271) 事件已是购物的脚本可见面
        Order::BuyItem { .. } => return,
        // 用物品令（真人操作链）：order id 同样挂在物品上（ById 面），
        // v1 不镜像——施法若成立，五相位事件已是脚本可见面
        Order::UseItem { .. } => return,
        // 吃树令（G3 交互腿）：同 UseItem——order id 挂在物品上（ById
        // 面），v1 不镜像；施法若成立，五相位事件已是脚本可见面
        Order::UseItemOnDestructable { .. } => return,
        // 拾取令（G4 地面物品）：同 UseItem——令 id 挂在物品句柄上，
        // v1 不镜像（拾取若成立，物品换手事件面归 G4 续刀记余量）
        Order::PickupItem { .. } => return,
        // 槽位交换/丢弃令（S6 物品拖拽）：同 PickupItem——令 id 挂在
        // 物品上，v1 不镜像（拖拽是背包记账变化，无脚本可见的引擎
        // Issue*Order 面）
        Order::SwapItemSlots { .. } | Order::DropItem { .. } => return,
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
