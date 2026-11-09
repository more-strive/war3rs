//! Shift 排队载荷（299 体量拆分刀，纯搬家零语义）：`Order::Queued`
//! 的扁平内令——可排族的定长超集。语义闸/还原单点在本模块，剥壳与
//! 弹栈消费见 `world::orders`（队列语义 ADR-0017）。

use crate::{EntityId, Order};

/// Shift 排队载荷（扁平内令，ADR-0017 分刀 1）。字段是可排七族的（含吃树
/// 令族 tag 11，G3 交互腿；杀树令族 tag 17，G2 攻击目标臂第二段）定长
/// 超集：`tag` = w3sim [`Order`] 变体档（1/2/4/5/7/11/12/13/14/17），
/// `a/b/c` 是各族
/// 的 id 槽（target/shop 兜底，`b` 为目标哨兵 0=无），`level` 技能
/// 级，`(x, y)` 点坐标。构造只经 [`QueuedIntent::from_order`]（语义闸
/// 单点），还原走 [`QueuedIntent::into_order`]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct QueuedIntent {
    pub tag: u8,
    pub unit: EntityId,
    pub a: i32,
    pub b: i32,
    pub c: i32,
    pub level: u8,
    pub x: f32,
    pub y: f32,
}

impl QueuedIntent {
    /// 零值坏载荷（tag 0 未知档）：wire 换算遇坏内码的兜底——sim 剥壳
    /// 对未知 tag 如实拒收（「malformed_intent_payload_is_rejected」锁），
    /// 拒绝面单点、不 panic 不静默放行
    pub const BAD_PAYLOAD: Self = Self {
        tag: 0,
        unit: 0,
        a: 0,
        b: 0,
        c: 0,
        level: 0,
        x: 0.0,
        y: 0.0,
    };

    /// 可排七族 → 扁平载荷；其余族（Stop/学技/购物/聊天）= `None`
    /// （调用方落穿为立即执行——排队语义见 `world::orders`）
    pub fn from_order(o: Order) -> Option<Self> {
        let (tag, unit, a, b, c, level, x, y) = match o {
            Order::Move { unit, x, y } => (1u8, unit, 0, 0, 0, 0u8, x, y),
            Order::Attack { unit, target } => (2, unit, target as i32, 0, 0, 0, 0.0, 0.0),
            Order::AttackMove { unit, x, y } => (4, unit, 0, 0, 0, 0, x, y),
            Order::Cast {
                unit,
                ability,
                level,
                target,
                x,
                y,
            } => (
                5,
                unit,
                ability,
                target.map(|t| t as i32).unwrap_or(0),
                0,
                level,
                x,
                y,
            ),
            Order::UseItem {
                unit,
                slot,
                target,
                x,
                y,
            } => (
                7,
                unit,
                slot as i32,
                target.map(|t| t as i32).unwrap_or(0),
                0,
                0,
                x,
                y,
            ),
            // 吃树令族（G3 交互腿第六支）：纯 id 面——a=槽位、b=破坏物
            // 世界 id（下行静态册同一 id 空间），无坐标
            Order::UseItemOnDestructable {
                unit,
                slot,
                destructible,
            } => (
                11u8,
                unit,
                slot as i32,
                destructible as i32,
                0,
                0u8,
                0.0,
                0.0,
            ),
            // 拾取令族（G4 地面物品第七支）：纯 id 面——a=VM 句柄号（下行
            // GroundItems 同一 id 空间），无坐标
            Order::PickupItem { unit, item } => (12u8, unit, item as i32, 0, 0, 0u8, 0.0, 0.0),
            // 普攻杀树令族（G2 攻击目标臂第二段）：纯 id 面——a=破坏物
            // 世界 id（下行静态册同一 id 空间），无坐标
            Order::AttackTree { unit, destructible } => {
                (17u8, unit, destructible as i32, 0, 0, 0u8, 0.0, 0.0)
            }
            Order::Hold { unit } => (13u8, unit, 0, 0, 0, 0u8, 0.0, 0.0),
            Order::Patrol { unit, x, y } => (14u8, unit, 0, 0, 0, 0u8, x, y),
            _ => return None,
        };
        Some(Self {
            tag,
            unit,
            a,
            b,
            c,
            level,
            x,
            y,
        })
    }

    /// 扁平载荷 → 内令（弹栈执行形态；未知 tag = 坏载荷，`None` 由
    /// 调用方弃——不 panic 是世界契约）
    pub fn into_order(self) -> Option<Order> {
        let unit = self.unit;
        match self.tag {
            1 => Some(Order::Move {
                unit,
                x: self.x,
                y: self.y,
            }),
            2 => Some(Order::Attack {
                unit,
                target: self.a as u32,
            }),
            4 => Some(Order::AttackMove {
                unit,
                x: self.x,
                y: self.y,
            }),
            5 => Some(Order::Cast {
                unit,
                ability: self.a,
                level: self.level,
                target: (self.b != 0).then_some(self.b as u32),
                x: self.x,
                y: self.y,
            }),
            7 => Some(Order::UseItem {
                unit,
                slot: self.a.max(0) as u8,
                target: (self.b != 0).then_some(self.b as u32),
                x: self.x,
                y: self.y,
            }),
            11 => Some(Order::UseItemOnDestructable {
                unit,
                slot: self.a.max(0) as u8,
                destructible: self.b.max(0) as u32,
            }),
            12 => Some(Order::PickupItem {
                unit,
                item: self.a.max(0) as u32,
            }),
            13 => Some(Order::Hold { unit }),
            14 => Some(Order::Patrol {
                unit,
                x: self.x,
                y: self.y,
            }),
            17 => Some(Order::AttackTree {
                unit,
                destructible: self.a.max(0) as u32,
            }),
            _ => None,
        }
    }
}
