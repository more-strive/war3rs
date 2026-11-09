//! 玩家指令（上行/录像存储单元）及其线格式。
//!
//! 编解码公开为流式原语（[`Order::encode_into`]/[`Order::decode`]）：
//! **命令流与录像共用同一份编码**，两处各写一份的话，新增指令类型时
//! 必然漏改一处，而录像的错误往往是几个月后才被发现。

use crate::wire::{Cur, ProtoError, Put};
use crate::EntityId;

/// 玩家指令（上行/录像存储单元）
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Order {
    /// 移动到世界坐标（量化后的）
    Move { unit: EntityId, x: i16, y: i16 },
    /// 攻击目标
    Attack { unit: EntityId, target: EntityId },
    /// 停止
    Stop { unit: EntityId },
    /// 攻击移动（A 键姿态令）：走到目标点 + 途中自动索敌交战，敌灭恢复行军
    AttackMove { unit: EntityId, x: i16, y: i16 },
    /// 施法（3.11a）：`target != 0` 为目标施法（`x`/`y` 写 0、解侧不读）；
    /// `target == 0` 为点/无目标施法，落点取 `(x, y)`。
    ///
    /// `level` 为旧线格式保留字段，不可信；玩家请求由服务器从技能册重算。
    Cast {
        unit: EntityId,
        ability: i32,
        level: u8,
        target: EntityId,
        x: i16,
        y: i16,
    },
    /// 商店购物（3.4 购买链）：`unit` = 买家（己方英雄/单位），`shop` =
    /// 售出商店实体，`item` = 物品 4CC。引擎侧落点：金查扣 + 库存 +
    /// 物品入包 + SELL_ITEM(271) 事件——语义闸在 VM（本令只带意图）
    BuyItem {
        unit: EntityId,
        shop: EntityId,
        item: i32,
    },
    /// 用物品（真人操作链）：`slot` = 背包槽位 0..5，**只报槽位不报物品**——
    /// 服务器从权威背包解析物品 4CC（客户端不可伪造），再走
    /// 「物品首技能 → cast_ability」引擎路径（UnitUseItem native 同构）。
    /// `target`/`(x, y)` 口径与 [`Order::Cast`] 相同：`target != 0` 为
    /// 目标使用（点不读）；`target == 0` 为点/无目标，落点取 `(x, y)`。
    UseItem {
        unit: EntityId,
        slot: u8,
        target: EntityId,
        x: i16,
        y: i16,
    },
    /// 以树为目标的用物品（吃树令族，G3 交互腿）：破坏物不在实体 id
    /// 空间（doo 种子序 = 世界 id 独立表，304），实体目标令装不下——
    /// 独立变体显式分码。`destructible` = 破坏物世界 id（下行静态册
    /// [`crate::ServerMsg::Destructables`] 同一 id 空间）；树全可见
    /// （GAMEPLAY §三语义档）无迷雾闸。可排队族（Shift 吃树连招），
    /// 线编码 1+4+1+4=10B < [`Order::Queued`] 缓冲 18B
    UseItemOnDestructable {
        unit: EntityId,
        slot: u8,
        destructible: u32,
    },
    /// 普攻杀树令族（G2 攻击目标臂第二段，A 键点树）：`destructible` =
    /// 破坏物世界 id（下行静态册同一 id 空间——与
    /// [`Order::UseItemOnDestructable`] 同口径）。树全可见（GAMEPLAY
    /// §三语义档）无迷雾闸；可攻性闸（下令单位 Hero|Script 限、树界内
    /// ∧存活）在 sim `order_attack_destructible` 单源（342 首段，apply
    /// 分发臂复用）。可排队族（Shift 杀树连招），线编码 1+4+4=9B <
    /// [`Order::Queued`] 缓冲 18B
    AttackTree { unit: EntityId, destructible: u32 },
    /// 拾取地面物品（真人操作链，G4 地面物品令族）：`item` = VM 句柄号
    /// （下行 [`crate::ServerMsg::GroundItems`] 的 id 同一 id 空间——
    /// 物品是 VM 域对象〔建档序句柄，会话内稳定〕，sim 无物品概念）。
    /// 槽位/背包闸在 VM（engine_pickup_item——入包满/物品不在地面同码
    /// 拒）；射程闸在 VM 消费拍（100 假设档——走触拾取 UX 归交互腿）。
    /// 可排队族（Shift 拾取连招），线编码 1+4+4=9B < 缓冲 18B
    PickupItem { unit: EntityId, item: u32 },
    /// 保持姿态（真人操作链 H 键，SOLO 行 118）：原地站桩、仅攻击
    /// **射程内**目标、永不追击——原版 H 核心语义（与 Stop 的差异是
    /// 保留自动采集姿态、与 attack-move 的差异是不 Follow 不推进）。
    /// 无坐标/目标形式——锚位在 sim 执行拍取当前位。可排队族
    /// （Shift+H），线编码 1+4=5B < 缓冲 18B
    Hold { unit: EntityId },
    /// 巡逻（真人操作链 P 键，SOLO 行 118）：到目标点后折返回出发点，
    /// 周而复始——原版 P 核心语义（地图控防/兵线拉扯用）。`(x, y)` =
    /// 巡逻目标点（编码同 Move 量化），出发点 = 执行拍当前位（sim 侧
    /// `Entity.patrol` 锚）。可排队族（Shift+P），线编码
    /// 1+4+2+2=9B < 缓冲 18B
    Patrol { unit: EntityId, x: i16, y: i16 },
    /// 槽位交换（真人操作链，S6 物品拖拽·服务侧半边）：拖格换位/拖到
    /// 空格=移动。`a`/`b` = 背包槽位 0..5，**只报槽位不报物品**（与
    /// [`Order::UseItem`] 同口径——服务器从权威背包解析，客户端不可
    /// 伪造）。同单位内槽位变化不动背包集合，语义闸（界内/双空 no-op）
    /// 在 VM（engine_swap_item_slots）。线编码 1+4+1+1=7B
    SwapItemSlots { unit: EntityId, a: u8, b: u8 },
    /// 丢弃物品落地（真人操作链，S6 物品拖拽·服务侧半边）：拖物品格
    /// 丢到地面。`slot` = 背包槽位 0..5（同 UseItem 口径），落地坐标 =
    /// 单位当前位（VM 记账）。语义闸（槽有物/`droppable`——
    /// SetItemDroppable 真值，锁定物不可手动丢）在 VM
    /// （engine_drop_item：detach_at_unit 同径，技能码/三围整表重算）。
    /// 线编码 1+4+1=6B
    DropItem { unit: EntityId, slot: u8 },
    /// 学技能（真人操作链第二刀）：`ability` = 技能 4CC。无坐标/目标形式
    /// ——学习不落点。语义闸在 VM 引擎面（技能点/技能册/上限/习得等级
    /// 门槛，数据来自 AbilityCatalog 的 levels/reqLevel 列），本令只带
    /// 意图；与 BuyItem/UseItem 同构走旁路队列（世界无技能概念）。
    /// 客户端只报本方英雄技能册里的 4CC，能否学由引擎判。
    LearnSkill { unit: EntityId, ability: i32 },
    /// 聊天上行（真人聊天链）：定长缓冲承载任意字节（UTF-8 直通）。
    /// **与命令流同编码进 .w3r**——真人打的 `-ap` 等模式命令是模拟输入，
    /// 录像必须能重放（2.6 先例：不进命令流的输入破坏 replay 保真）。
    /// 63 字节 v1 上限（DotA 命令足够；超长截断记假设档）——保住 Order
    /// 的 Copy 派生（String 进不来，全仓六 crate 的按值传递面不动）。
    Chat { len: u8, buf: [u8; 63] },
    /// Shift 排队令（ADR-0017 分刀 1）：载荷是按住 Shift 下达的**内令
    /// 线编码**——入队不立即生效，当前令完成后依序执行（war3 手感：
    /// shift+右键路点链 / shift+A 攻击链 / shift+技能续招）。
    ///
    /// **定长字节缓冲而非 `inner: Order` 直嵌**：Order 是 Copy 且不能
    /// Box（六 crate 按值传递面），类型递归内嵌无限大小（E0072 实证）；
    /// 字节缓冲让递归只发生在**解码期**（类型有限）。缓冲 18 字节 =
    /// 最大内令 Cast 的线编码长（1+4+4+1+4+2+2）——Chat（65 字节）
    /// 装不进即**天然不可排**（排队聊天无意义，[`Order::queued`]
    /// 构造返回 None 强制调用方面对）。位旗标方案（tag 腾 bit）否决
    /// 记档：bit3 对 tag 9 碰撞 + `Vec<Order>` 批通道载不动旗标。
    Queued { len: u8, buf: [u8; 18] },
}

impl Order {
    /// 便捷构造：聊天令（超长截断到 63 字节）
    pub fn chat(text: &str) -> Order {
        let bytes = text.as_bytes();
        let len = bytes.len().min(63) as u8;
        let mut buf = [0u8; 63];
        buf[..len as usize].copy_from_slice(&bytes[..len as usize]);
        Order::Chat { len, buf }
    }
    /// 聊天令的文本读回（按 len 截断；非 UTF-8 以替代字符如实降级）
    pub fn chat_text(&self) -> &str {
        match self {
            Order::Chat { len, buf } => {
                std::str::from_utf8(&buf[..(*len as usize).min(63)]).unwrap_or("\u{FFFD}")
            }
            _ => "",
        }
    }

    /// Shift 排队包裹（ADR-0017 分刀 1）：内令线编码进 18 字节缓冲。
    /// 两重拒绝：**Chat 语义不可排**（排队聊天无意义，显式闸——短聊天
    /// 字节上装得进缓冲，长度闸挡不住）+ 超长装不下（长 Chat 是唯一
    /// 越界者）。**解码端无对称 unwrap 面**：内令还原归消费侧（w3sim
    /// 剥壳、w3server wire 换算），协议层只保真字节
    pub fn queued(inner: Order) -> Option<Order> {
        if matches!(inner, Order::Chat { .. }) {
            return None; // 聊天不可排（构造面语义闸）
        }
        let mut encoded = Vec::with_capacity(18);
        inner.encode_into(&mut encoded);
        let len = encoded.len();
        if len > 18 {
            return None; // 长聊天（>18 字节）装不进缓冲——长度闸兜底
        }
        let mut buf = [0u8; 18];
        buf[..len].copy_from_slice(&encoded);
        Some(Order::Queued {
            len: len as u8,
            buf,
        })
    }

    /// 排队令内码读回（薄读：缓冲原样出——解码归消费侧 [`Order::decode`]）
    pub fn queued_inner(&self) -> Option<&[u8]> {
        match self {
            Order::Queued { len, buf } => Some(&buf[..(*len as usize).min(18)]),
            _ => None,
        }
    }
}

pub(crate) fn put_order(out: &mut Vec<u8>, o: &Order) {
    match *o {
        Order::Move { unit, x, y } => {
            out.put(1);
            out.put_u32(unit);
            out.put_i16(x);
            out.put_i16(y);
        }
        Order::Attack { unit, target } => {
            out.put(2);
            out.put_u32(unit);
            out.put_u32(target);
        }
        Order::Stop { unit } => {
            out.put(3);
            out.put_u32(unit);
        }
        Order::AttackMove { unit, x, y } => {
            out.put(4);
            out.put_u32(unit);
            out.put_i16(x);
            out.put_i16(y);
        }
        Order::Cast {
            unit,
            ability,
            level,
            target,
            x,
            y,
        } => {
            out.put(5);
            out.put_u32(unit);
            out.put_u32(ability as u32);
            out.put(level);
            out.put_u32(target);
            out.put_i16(x);
            out.put_i16(y);
        }
        Order::BuyItem { unit, shop, item } => {
            out.put(6);
            out.put_u32(unit);
            out.put_u32(shop);
            out.put_u32(item as u32);
        }
        Order::UseItem {
            unit,
            slot,
            target,
            x,
            y,
        } => {
            out.put(7);
            out.put_u32(unit);
            out.put(slot);
            out.put_u32(target);
            out.put_i16(x);
            out.put_i16(y);
        }
        Order::LearnSkill { unit, ability } => {
            out.put(8);
            out.put_u32(unit);
            out.put_u32(ability as u32);
        }
        // 吃树令族（G3 交互腿）：纯 id 面（slot + 破坏物世界 id），无量化
        Order::UseItemOnDestructable {
            unit,
            slot,
            destructible,
        } => {
            out.put(11);
            out.put_u32(unit);
            out.put(slot);
            out.put_u32(destructible);
        }
        // 普攻杀树令族（G2 攻击目标臂第二段）：纯 id 面（吃树同形），无量化
        Order::AttackTree { unit, destructible } => {
            out.put(17);
            out.put_u32(unit);
            out.put_u32(destructible);
        }
        // 拾取令族（G4 地面物品）：纯 id 面（VM 句柄号），无量化
        Order::PickupItem { unit, item } => {
            out.put(12);
            out.put_u32(unit);
            out.put_u32(item);
        }
        // 保持姿态（H 键）：纯 id 面，无量化（Stop 同形）
        Order::Hold { unit } => {
            out.put(13);
            out.put_u32(unit);
        }
        // 巡逻（P 键）：落点量化（Move 同款）
        Order::Patrol { unit, x, y } => {
            out.put(14);
            out.put_u32(unit);
            out.put_i16(x);
            out.put_i16(y);
        }
        // 槽位交换（S6 物品拖拽）：纯槽位面，无量化
        Order::SwapItemSlots { unit, a, b } => {
            out.put(15);
            out.put_u32(unit);
            out.put(a);
            out.put(b);
        }
        // 丢弃物品落地（S6 物品拖拽）：纯槽位面，无量化
        Order::DropItem { unit, slot } => {
            out.put(16);
            out.put_u32(unit);
            out.put(slot);
        }
        Order::Chat { len, ref buf } => {
            out.put(9);
            out.put(len);
            out.extend_from_slice(&buf[..len as usize]);
        }
        // Shift 排队（ADR-0017 分刀 1）：tag 10 + 内令线编码原样出——
        // 缓冲内容由 [`Order::queued`] 构造期保证（≤18 且自描述）
        Order::Queued { len, buf } => {
            out.put(10);
            out.put(len);
            out.extend_from_slice(&buf[..len as usize]);
        }
    }
}

pub(crate) fn read_order(c: &mut Cur) -> Result<Order, ProtoError> {
    match c.u8()? {
        1 => Ok(Order::Move {
            unit: c.u32()?,
            x: c.i16()?,
            y: c.i16()?,
        }),
        2 => Ok(Order::Attack {
            unit: c.u32()?,
            target: c.u32()?,
        }),
        3 => Ok(Order::Stop { unit: c.u32()? }),
        4 => Ok(Order::AttackMove {
            unit: c.u32()?,
            x: c.i16()?,
            y: c.i16()?,
        }),
        5 => Ok(Order::Cast {
            unit: c.u32()?,
            ability: c.u32()? as i32,
            level: c.u8()?,
            target: c.u32()?,
            x: c.i16()?,
            y: c.i16()?,
        }),
        6 => Ok(Order::BuyItem {
            unit: c.u32()?,
            shop: c.u32()?,
            item: c.u32()? as i32,
        }),
        7 => Ok(Order::UseItem {
            unit: c.u32()?,
            slot: c.u8()?,
            target: c.u32()?,
            x: c.i16()?,
            y: c.i16()?,
        }),
        8 => Ok(Order::LearnSkill {
            unit: c.u32()?,
            ability: c.u32()? as i32,
        }),
        11 => Ok(Order::UseItemOnDestructable {
            unit: c.u32()?,
            slot: c.u8()?,
            destructible: c.u32()?,
        }),
        17 => Ok(Order::AttackTree {
            unit: c.u32()?,
            destructible: c.u32()?,
        }),
        12 => Ok(Order::PickupItem {
            unit: c.u32()?,
            item: c.u32()?,
        }),
        13 => Ok(Order::Hold { unit: c.u32()? }),
        14 => Ok(Order::Patrol {
            unit: c.u32()?,
            x: c.i16()?,
            y: c.i16()?,
        }),
        15 => Ok(Order::SwapItemSlots {
            unit: c.u32()?,
            a: c.u8()?,
            b: c.u8()?,
        }),
        16 => Ok(Order::DropItem {
            unit: c.u32()?,
            slot: c.u8()?,
        }),
        9 => {
            let len = c.u8()?.min(63) as usize;
            let mut buf = [0u8; 63];
            for b in buf.iter_mut().take(len) {
                *b = c.u8()?;
            }
            Ok(Order::Chat {
                len: len as u8,
                buf,
            })
        }
        10 => {
            let len = (c.u8()? as usize).min(18);
            let mut buf = [0u8; 18];
            for b in buf.iter_mut().take(len) {
                *b = c.u8()?;
            }
            Ok(Order::Queued {
                len: len as u8,
                buf,
            })
        }
        t => Err(ProtoError::BadTag(t)),
    }
}

impl Order {
    /// 把一条指令追加到字节流末尾。
    ///
    /// 公开出来是为了让**命令流与录像共用同一份编码**：两处各写一份的话，
    /// 新增指令类型时必然漏改一处，而录像的错误往往是几个月后才被发现。
    pub fn encode_into(&self, out: &mut Vec<u8>) {
        put_order(out, self)
    }

    /// 从字节流头部解出一条指令，返回 `(指令, 消耗字节数)`。
    /// 余下字节不消费——录像记录是流式的，解码方自己决定边界。
    pub fn decode(data: &[u8]) -> Result<(Self, usize), ProtoError> {
        let mut c = Cur::new(data);
        let o = read_order(&mut c)?;
        Ok((o, c.pos))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn attack_move_roundtrip() {
        let o = Order::AttackMove {
            unit: 7,
            x: -123,
            y: 456,
        };
        let mut buf = Vec::new();
        o.encode_into(&mut buf);
        let (back, used) = Order::decode(&buf).unwrap();
        assert_eq!(back, o);
        assert_eq!(used, buf.len());
        // tag 4 定档（既有 1/2/3 不动）
        assert_eq!(buf[0], 4);
    }

    #[test]
    fn buy_item_roundtrip() {
        let o = Order::BuyItem {
            unit: 12,
            shop: 34,
            item: i32::from_be_bytes(*b"rst1"),
        };
        let mut buf = Vec::new();
        o.encode_into(&mut buf);
        let (back, used) = Order::decode(&buf).unwrap();
        assert_eq!(back, o);
        assert_eq!(used, buf.len());
        assert_eq!(buf[0], 6, "tag 6 定档");
    }

    #[test]
    fn use_item_roundtrip_both_forms() {
        for o in [
            // 目标使用：x/y 写 0（与 Cast 同口径）
            Order::UseItem {
                unit: 5,
                slot: 3,
                target: 42,
                x: 0,
                y: 0,
            },
            // 点/无目标使用：target 哨兵 0
            Order::UseItem {
                unit: 5,
                slot: 0,
                target: 0,
                x: -999,
                y: 888,
            },
        ] {
            let mut buf = Vec::new();
            o.encode_into(&mut buf);
            let (back, used) = Order::decode(&buf).unwrap();
            assert_eq!(back, o);
            assert_eq!(used, buf.len());
            assert_eq!(buf[0], 7, "tag 7 定档");
        }
    }

    /// Shift 排队令往返（ADR-0017 分刀 1）：包裹形态逐字节稳定 + tag 10
    /// 定档 + 内令字节可独立解回 + Chat 拒绝包裹
    #[test]
    fn queued_order_roundtrip() {
        let move_order = Order::Move {
            unit: 9,
            x: 512,
            y: -512,
        };
        let wrapped = Order::queued(move_order).expect("Move 应可排");
        let mut buf = Vec::new();
        wrapped.encode_into(&mut buf);
        assert_eq!(buf[0], 10, "tag 10 定档");
        let (back, used) = Order::decode(&buf).unwrap();
        assert_eq!(back, wrapped);
        assert_eq!(used, buf.len());
        // 内令字节独立解回（消费侧还原路径——w3sim/w3server 同径）
        let inner_bytes = wrapped.queued_inner().expect("排队令必有内码");
        assert_eq!(Order::decode(inner_bytes).unwrap().0, move_order);
        // 最大内令（Cast 18 字节）恰好装满缓冲
        let cast = Order::Cast {
            unit: 1,
            ability: i32::from_be_bytes(*b"AHbz"),
            level: 3,
            target: 0,
            x: 1024,
            y: -1024,
        };
        assert!(Order::queued(cast).is_some(), "Cast 18 字节应可排");
        // Chat 不可排：构造面语义闸（短聊天字节上装得进——长度闸不够）
        assert!(Order::queued(Order::chat("-ap")).is_none(), "聊天不可排");
    }

    /// 拾取令族往返（G4 地面物品）：tag 12 定档 + 纯 id 面逐字段 + 排队
    /// 装载（9B < 18B 缓冲——Shift 拾取连招可行）
    #[test]
    fn pickup_item_roundtrip() {
        let o = Order::PickupItem {
            unit: 4,
            item: 90_017,
        };
        let mut buf = Vec::new();
        o.encode_into(&mut buf);
        let (back, used) = Order::decode(&buf).unwrap();
        assert_eq!(back, o);
        assert_eq!(used, buf.len());
        assert_eq!(buf[0], 12, "tag 12 定档");
        let wrapped = Order::queued(o).expect("拾取令应可排");
        let inner = wrapped.queued_inner().unwrap();
        assert_eq!(Order::decode(inner).unwrap().0, o);
    }

    /// 保持姿态往返（H 键）：tag 13 定档 + 纯 id 面 + 排队装载（5B <
    /// 18B 缓冲——Shift+H 入队可行）
    #[test]
    fn hold_roundtrip() {
        let o = Order::Hold { unit: 7 };
        let mut buf = Vec::new();
        o.encode_into(&mut buf);
        let (back, used) = Order::decode(&buf).unwrap();
        assert_eq!(back, o);
        assert_eq!(used, buf.len());
        assert_eq!(buf[0], 13, "tag 13 定档");
        let wrapped = Order::queued(o).expect("Hold 应可排");
        let inner = wrapped.queued_inner().unwrap();
        assert_eq!(Order::decode(inner).unwrap().0, o);
    }

    /// 巡逻往返（P 键）：tag 14 定档 + 落点量化逐字段 + 排队装载（9B <
    /// 18B 缓冲——Shift+P 入队可行）
    #[test]
    fn patrol_roundtrip() {
        let o = Order::Patrol {
            unit: 9,
            x: 1024,
            y: -1024,
        };
        let mut buf = Vec::new();
        o.encode_into(&mut buf);
        let (back, used) = Order::decode(&buf).unwrap();
        assert_eq!(back, o);
        assert_eq!(used, buf.len());
        assert_eq!(buf[0], 14, "tag 14 定档");
        let wrapped = Order::queued(o).expect("Patrol 应可排");
        let inner = wrapped.queued_inner().unwrap();
        assert_eq!(Order::decode(inner).unwrap().0, o);
    }
    #[test]
    fn swap_item_slots_roundtrip() {
        let o = Order::SwapItemSlots {
            unit: 4,
            a: 0,
            b: 5,
        };
        let mut buf = Vec::new();
        o.encode_into(&mut buf);
        let (back, used) = Order::decode(&buf).unwrap();
        assert_eq!(back, o);
        assert_eq!(used, buf.len());
        assert_eq!(buf[0], 15, "tag 15 定档");
        assert_eq!(buf.len(), 7, "1+4+1+1 线编码");
    }
    #[test]
    fn drop_item_roundtrip() {
        let o = Order::DropItem { unit: 4, slot: 3 };
        let mut buf = Vec::new();
        o.encode_into(&mut buf);
        let (back, used) = Order::decode(&buf).unwrap();
        assert_eq!(back, o);
        assert_eq!(used, buf.len());
        assert_eq!(buf[0], 16, "tag 16 定档");
        assert_eq!(buf.len(), 6, "1+4+1 线编码");
    }
    #[test]
    fn use_item_on_destructable_roundtrip() {
        let o = Order::UseItemOnDestructable {
            unit: 6,
            slot: 2,
            destructible: 1533,
        };
        let mut buf = Vec::new();
        o.encode_into(&mut buf);
        let (back, used) = Order::decode(&buf).unwrap();
        assert_eq!(back, o);
        assert_eq!(used, buf.len());
        assert_eq!(buf[0], 11, "tag 11 定档");
        // 排队装载：内令 10 字节装得进 Shift 缓冲
        let wrapped = Order::queued(o).expect("吃树令应可排");
        let inner = wrapped.queued_inner().unwrap();
        assert_eq!(Order::decode(inner).unwrap().0, o);
    }

    /// 普攻杀树令族往返（G2 攻击目标臂第二段）：tag 17 定档 + 纯 id 面
    /// 逐字段 + 排队装载（9B < 18B 缓冲——Shift 杀树连招可行）
    #[test]
    fn attack_tree_roundtrip() {
        let o = Order::AttackTree {
            unit: 6,
            destructible: 1533,
        };
        let mut buf = Vec::new();
        o.encode_into(&mut buf);
        let (back, used) = Order::decode(&buf).unwrap();
        assert_eq!(back, o);
        assert_eq!(used, buf.len());
        assert_eq!(buf[0], 17, "tag 17 定档");
        assert_eq!(buf.len(), 9, "1+4+4 线编码");
        let wrapped = Order::queued(o).expect("杀树令应可排");
        let inner = wrapped.queued_inner().unwrap();
        assert_eq!(Order::decode(inner).unwrap().0, o);
    }

    #[test]
    fn learn_skill_roundtrip() {
        let o = Order::LearnSkill {
            unit: 9,
            ability: i32::from_be_bytes(*b"AHbz"),
        };
        let mut buf = Vec::new();
        o.encode_into(&mut buf);
        let (back, used) = Order::decode(&buf).unwrap();
        assert_eq!(back, o);
        assert_eq!(used, buf.len());
        assert_eq!(buf[0], 8, "tag 8 定档");
    }

    #[test]
    fn cast_roundtrip_both_forms() {
        for o in [
            // 目标施法：x/y 写 0，解侧保留原样（消费方在 target != 0 时忽略）
            Order::Cast {
                unit: 3,
                ability: i32::from_le_bytes(*b"AHtb"),
                level: 2,
                target: 9,
                x: 0,
                y: 0,
            },
            // 点施法：target 用哨兵 0
            Order::Cast {
                unit: 3,
                ability: i32::from_le_bytes(*b"AHbz"),
                level: 4,
                target: 0,
                x: -1234,
                y: 5678,
            },
        ] {
            let mut buf = Vec::new();
            o.encode_into(&mut buf);
            let (back, used) = Order::decode(&buf).unwrap();
            assert_eq!(back, o);
            assert_eq!(used, buf.len());
            assert_eq!(buf[0], 5, "tag 5 定档");
        }
    }
}
