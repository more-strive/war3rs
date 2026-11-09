//! 线格式边界 —— 拒绝码与坐标量化换算。
//!
//! **服务器是唯一换算点**：协议层（w3proto）只传 i16 量化值，模拟层（w3sim）
//! 只认 f32 世界坐标，两者之间的转换集中在本文件，量化误差不散落到业务逻辑。
//! `Reject` 同样只在这里定义：受理期（submit）与生效期（apply）两类拒绝
//! 在客户端眼里是同一张原因码表。

use w3proto::{EntityId, PlayerId};
use w3sim::{ApplyError, Order as SimOrder};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Reject {
    /// 不是你的单位（所有权红线：他人英雄/小兵/古树一律拒）
    NotYourUnit(EntityId),
    /// 世界里没有这个实体（已阵亡清理 / 无主单位）
    ///
    /// 与 [`Reject::NotYourUnit`] 分开的理由：玩家点自己**已阵亡**的英雄时，
    /// 实体已被清理、所有权无从查起，若笼统报"不是你的单位"，玩家会以为
    /// 是权限问题去翻设置——实际只是兵已经死了。
    NoSuchUnit(EntityId),
    /// 该玩家不在本对局
    NoSuchPlayer(PlayerId),
    /// 命令序号不递增（重复投递/乱序/重放注入）：整批丢弃
    StaleSeq { got: u64, last: u64 },
    /// 该玩家本 tick 命令配额已满（刷包防护）
    OrderBudget { cap: usize },
    /// 攻击目标当前不可见（隐身 / 雾外 / 残影 / 已不存在）。
    ///
    /// 反探测关键：**这些情形共用一个码**。若"不存在"与"隐身"分码下发，
    /// 改包客户端扫一遍 id 空间就能绘出全图隐身单位的位置——
    /// 拒绝原因本身就是情报，这里是泄漏面而不只是 UX
    UnseenTarget(EntityId),
    /// 座位控制器非真人（AI 接管 / 脚本翻控，2.6 组局刀）——整批拒。
    ///
    /// 与 [`Reject::NoSuchPlayer`] 分开：玩家还在对局里（重连/观战合法），
    /// 只是这个座位不再受真人指挥；「我不在局里」与「我的座位被 AI 拿了」
    /// 对客户端是完全不同的状态
    NotUserControlled(PlayerId),
}

impl std::fmt::Display for Reject {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Reject::NotYourUnit(id) => write!(f, "单位 {id} 不属于你"),
            Reject::NoSuchUnit(id) => write!(f, "单位 {id} 不存在（可能已阵亡）"),
            Reject::NoSuchPlayer(p) => write!(f, "玩家 {p} 不在对局中"),
            Reject::StaleSeq { got, last } => {
                write!(f, "命令序号过期：收到 {got}，该玩家已接受 {last}")
            }
            Reject::OrderBudget { cap } => {
                write!(f, "本 tick 命令配额已满（每 tick 上限 {cap} 条）")
            }
            Reject::UnseenTarget(id) => write!(f, "目标 {id} 不可见（隐身或雾外）"),
            Reject::NotUserControlled(p) => write!(f, "玩家 {p} 的座位已非真人控制"),
        }
    }
}

impl Reject {
    /// 线上原因码（下行 [`w3proto::ServerMsg::Rejected`] 用）。
    ///
    /// 刻意丢掉具体 id：客户端知道自己刚点了谁，回显 id 只是把上行数据
    /// 原样送回，白占带宽；出问题时服务端日志里有完整版本。
    pub fn code(&self) -> w3proto::RejectCode {
        use w3proto::RejectCode as C;
        match self {
            // 未授权主体与不存在主体必须同码，不能通过错误响应枚举隐藏 id。
            Reject::NotYourUnit(_) => C::NoSuchUnit,
            Reject::NoSuchUnit(_) => C::NoSuchUnit,
            Reject::NoSuchPlayer(_) => C::NotInMatch,
            Reject::StaleSeq { .. } => C::StaleSeq,
            Reject::OrderBudget { .. } => C::Budget,
            Reject::UnseenTarget(_) => C::UnseenTarget,
            Reject::NotUserControlled(_) => C::NotUserControlled,
        }
    }
}

/// 生效期错误 → 线上原因码。分开写是因为两类拒绝的触发点不同：
/// `Reject` 在**受理**时判（越权/序号/配额），`ApplyError` 在**执行**时判
/// （单位已死/目标越界），但发给客户端的只有同一张表。
pub fn apply_error_code(e: ApplyError) -> w3proto::RejectCode {
    use w3proto::RejectCode as C;
    match e {
        ApplyError::NoSuchUnit => C::NoSuchUnit,
        ApplyError::UnitDead => C::UnitDead,
        ApplyError::OutOfBounds => C::OutOfBounds,
        ApplyError::CastRejected => C::CastRejected,
        ApplyError::BuyRejected => C::BuyRejected,
        ApplyError::UseItemRejected => C::UseItemRejected,
    }
}

/// 线上指令（i16 量化坐标）→ 模拟指令（f32 世界单位）
pub fn order_from_wire(o: &w3proto::Order) -> SimOrder {
    use w3proto::quant;
    match *o {
        w3proto::Order::Move { unit, x, y } => SimOrder::Move {
            unit,
            x: quant::decode_pos(x),
            y: quant::decode_pos(y),
        },
        w3proto::Order::Attack { unit, target } => SimOrder::Attack { unit, target },
        w3proto::Order::Stop { unit } => SimOrder::Stop { unit },
        w3proto::Order::AttackMove { unit, x, y } => SimOrder::AttackMove {
            unit,
            x: quant::decode_pos(x),
            y: quant::decode_pos(y),
        },
        // 目标施法：坐标在线上是 0 填充，这里归一成 0.0（消费方忽略），
        // 保证 wire→sim→wire 往返逐字节稳定（录像对拍靠这条）
        w3proto::Order::Cast {
            unit,
            ability,
            level,
            target,
            x,
            y,
        } => SimOrder::Cast {
            unit,
            ability,
            level,
            target: (target != 0).then_some(target),
            x: quant::decode_pos(x),
            y: quant::decode_pos(y),
        },
        // 购物（3.4 购买链）：纯 id 面，无量化
        w3proto::Order::BuyItem { unit, shop, item } => SimOrder::BuyItem { unit, shop, item },
        // 用物品（真人操作链）：target/点与 Cast 同一归一（目标形式线上
        // x/y 是 0 填充，解侧不读）
        w3proto::Order::UseItem {
            unit,
            slot,
            target,
            x,
            y,
        } => SimOrder::UseItem {
            unit,
            slot,
            target: (target != 0).then_some(target),
            x: quant::decode_pos(x),
            y: quant::decode_pos(y),
        },
        // 学技能（真人操作链第二刀）：纯 id 面，无量化（BuyItem 同形）
        w3proto::Order::LearnSkill { unit, ability } => SimOrder::LearnSkill { unit, ability },
        // 普攻杀树令族（G2 攻击目标臂第二段）：纯 id 面，无量化（吃树
        // 同形）——可攻性闸在 sim apply（order_attack_destructible 单源）
        w3proto::Order::AttackTree { unit, destructible } => {
            SimOrder::AttackTree { unit, destructible }
        }
        // 吃树令族（G3 交互腿）：纯 id 面，无量化——破坏物世界 id 与下行
        // 静态册同一 id 空间；树半边闸在 sim apply（界内 ∧ 存活）
        w3proto::Order::UseItemOnDestructable {
            unit,
            slot,
            destructible,
        } => SimOrder::UseItemOnDestructable {
            unit,
            slot,
            destructible,
        },
        // 保持姿态（H 键）：纯 id 面（Stop 同形）
        w3proto::Order::Hold { unit } => SimOrder::Hold { unit },
        // 巡逻（P 键）：落点量化（Move 同款）
        w3proto::Order::Patrol { unit, x, y } => SimOrder::Patrol {
            unit,
            x: quant::decode_pos(x),
            y: quant::decode_pos(y),
        },
        // 拾取令族（G4 地面物品）：纯 id 面，无量化（吃树同形）
        w3proto::Order::PickupItem { unit, item } => SimOrder::PickupItem { unit, item },
        // 槽位交换/丢弃（S6 物品拖拽）：纯槽位面，无量化（拾取同形）
        w3proto::Order::SwapItemSlots { unit, a, b } => SimOrder::SwapItemSlots { unit, a, b },
        w3proto::Order::DropItem { unit, slot } => SimOrder::DropItem { unit, slot },
        // 聊天（真人聊天链）：字节面直通，无量化
        w3proto::Order::Chat { len, buf } => SimOrder::Chat { len, buf },
        // Shift 排队（ADR-0017 分刀 1）：内码字节 → proto 内令 → sim 内令
        // （量化换算复用本文件既有路径）→ 扁平载荷。坏内码/不可排内族
        // 落零值 tag 意图——sim 剥壳如实拒收（NoSuchUnit），不 panic 不
        // 静默放行（no-panic 契约 + 拒绝面单点）
        w3proto::Order::Queued { len, buf } => {
            let bytes = &buf[..(len as usize).min(18)];
            let intent = w3proto::Order::decode(bytes)
                .ok()
                .map(|(o, _)| o)
                .map(|o| order_from_wire(&o))
                .and_then(w3sim::QueuedIntent::from_order)
                .unwrap_or(w3sim::QueuedIntent::BAD_PAYLOAD);
            SimOrder::Queued(intent)
        }
    }
}

/// 模拟指令 → 线上指令（录像回放、测试与未来观战流用）
pub fn order_to_wire(o: &SimOrder) -> w3proto::Order {
    use w3proto::quant;
    match *o {
        SimOrder::Move { unit, x, y } => w3proto::Order::Move {
            unit,
            x: quant::encode_pos(x),
            y: quant::encode_pos(y),
        },
        SimOrder::Attack { unit, target } => w3proto::Order::Attack { unit, target },
        SimOrder::Stop { unit } => w3proto::Order::Stop { unit },
        SimOrder::AttackMove { unit, x, y } => w3proto::Order::AttackMove {
            unit,
            x: quant::encode_pos(x),
            y: quant::encode_pos(y),
        },
        SimOrder::Cast {
            unit,
            ability,
            level,
            target,
            x,
            y,
        } => match target {
            // 目标施法不带坐标（哨兵 0 表示"不是点施法"）
            Some(t) => w3proto::Order::Cast {
                unit,
                ability,
                level,
                target: t,
                x: 0,
                y: 0,
            },
            None => w3proto::Order::Cast {
                unit,
                ability,
                level,
                target: 0,
                x: quant::encode_pos(x),
                y: quant::encode_pos(y),
            },
        },
        SimOrder::BuyItem { unit, shop, item } => w3proto::Order::BuyItem { unit, shop, item },
        // 用物品（真人操作链）：与 Cast 同一两形往返（目标形式哨兵 0 +
        // 坐标 0 填充；点形式带量化坐标）
        SimOrder::UseItem {
            unit,
            slot,
            target,
            x,
            y,
        } => match target {
            Some(t) => w3proto::Order::UseItem {
                unit,
                slot,
                target: t,
                x: 0,
                y: 0,
            },
            None => w3proto::Order::UseItem {
                unit,
                slot,
                target: 0,
                x: quant::encode_pos(x),
                y: quant::encode_pos(y),
            },
        },
        // 学技能（真人操作链第二刀）：纯 id 面（BuyItem 同形）
        SimOrder::LearnSkill { unit, ability } => w3proto::Order::LearnSkill { unit, ability },
        // 吃树令族（G3 交互腿）：纯 id 面往返（BuyItem 同形）
        SimOrder::UseItemOnDestructable {
            unit,
            slot,
            destructible,
        } => w3proto::Order::UseItemOnDestructable {
            unit,
            slot,
            destructible,
        },
        SimOrder::Hold { unit } => w3proto::Order::Hold { unit },
        SimOrder::Patrol { unit, x, y } => w3proto::Order::Patrol {
            unit,
            x: quant::encode_pos(x),
            y: quant::encode_pos(y),
        },
        // 普攻杀树令族（G2 攻击目标臂第二段）：纯 id 面往返（吃树同形）
        SimOrder::AttackTree { unit, destructible } => {
            w3proto::Order::AttackTree { unit, destructible }
        }
        // 拾取令族（G4 地面物品）：纯 id 面往返（吃树同形）
        SimOrder::PickupItem { unit, item } => w3proto::Order::PickupItem { unit, item },
        // 槽位交换/丢弃（S6 物品拖拽）：纯槽位面往返（拾取同形）
        SimOrder::SwapItemSlots { unit, a, b } => w3proto::Order::SwapItemSlots { unit, a, b },
        SimOrder::DropItem { unit, slot } => w3proto::Order::DropItem { unit, slot },
        SimOrder::Chat { len, buf } => w3proto::Order::Chat { len, buf },
        // Shift 排队（ADR-0017 分刀 1）：扁平载荷 → sim 内令 → 线内令 →
        // 包裹。坏载荷（into_order None）在录制面不可达（replay 只存
        // 受理成功的令）；防御兜底零位 Stop（lossy 但不 panic）
        SimOrder::Queued(intent) => {
            let inner = intent.into_order().unwrap_or(SimOrder::Stop { unit: 0 });
            w3proto::Order::queued(order_to_wire(&inner))
                .expect("非 Chat 内令必可排（Chat 在构造面被拒）")
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 用物品两形 wire↔sim 往返逐字节稳定（真人操作链；Cast 同款纪律：
    /// 目标形式 0 填充归一，录像对拍靠这条不变量）
    #[test]
    fn use_item_wire_roundtrip_both_forms() {
        let target_form = w3proto::Order::UseItem {
            unit: 3,
            slot: 2,
            target: 7,
            x: 0,
            y: 0,
        };
        assert_eq!(order_to_wire(&order_from_wire(&target_form)), target_form);
        let point_form = w3proto::Order::UseItem {
            unit: 3,
            slot: 1,
            target: 0,
            x: 512,
            y: -256,
        };
        assert_eq!(order_to_wire(&order_from_wire(&point_form)), point_form);
    }

    /// 学技能 wire↔sim 往返稳定（真人操作链第二刀；纯 id 面，无两形）
    #[test]
    fn learn_skill_wire_roundtrip() {
        let o = w3proto::Order::LearnSkill {
            unit: 3,
            ability: i32::from_be_bytes(*b"AHbz"),
        };
        assert_eq!(order_to_wire(&order_from_wire(&o)), o);
    }

    /// 普攻杀树 wire↔sim 往返稳定（G2 攻击目标臂第二段；纯 id 面，吃树
    /// 同形）+ 排队包裹内令往返（Shift 杀树连招线形态）
    #[test]
    fn attack_tree_wire_roundtrip_and_queued() {
        let o = w3proto::Order::AttackTree {
            unit: 6,
            destructible: 1533,
        };
        assert_eq!(order_to_wire(&order_from_wire(&o)), o);
        // 排队包裹：内令经 from_wire → from_order → Queued 还原（坏载荷
        // 兜底不触——合法内令全链保真）
        let wrapped = w3proto::Order::queued(o).expect("杀树令应可排");
        match order_from_wire(&wrapped) {
            SimOrder::Queued(intent) => {
                assert_eq!(
                    intent.into_order(),
                    Some(SimOrder::AttackTree {
                        unit: 6,
                        destructible: 1533,
                    })
                );
            }
            other => panic!("排队包裹应还原 Queued 意图，实测 {other:?}"),
        }
    }
}
