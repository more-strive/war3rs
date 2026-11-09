//! 指令域——自 entity.rs 拆出（§4.1 职责拆模块，同 combat.rs）。
//! Order = 玩家/桥侧指令载荷（world.apply 的输入枚举），ApplyError =
//! apply 拒绝类（不分类纪律见枚举注释）。门面 re-export 保
//! crate::entity::* 路径稳定。

use super::queue::QueuedIntent;
use crate::EntityId;

/// 玩家指令（模拟层用 f32；线上/录像走 w3proto::Order 的 i16 量化，由服务器换算）
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Order {
    Move {
        unit: EntityId,
        x: f32,
        y: f32,
    },
    Attack {
        unit: EntityId,
        target: EntityId,
    },
    Stop {
        unit: EntityId,
    },
    /// 保持姿态（真人操作链 H 键）：原地站桩、仅射程内采集、永不追击
    /// ——锚位在执行拍取当前位；可排队族（Shift+H）
    Hold {
        unit: EntityId,
    },
    /// 巡逻（真人操作链 P 键）：到目标点折返出发位，周而复始——执行拍
    /// 取当前位为锚、目标为折返端；可排队族（Shift+P）
    Patrol {
        unit: EntityId,
        x: f32,
        y: f32,
    },
    /// 攻击移动（2.3 残余·玩家侧）：Move + 自动索敌姿态在 apply 内**原子**落地
    /// ——桥侧旧两步法（apply 后单独开位）保留兼容，但录像/命令流走本变体，
    /// 回放与实况同径（姿态不丢——desync 纪律）
    AttackMove {
        unit: EntityId,
        x: f32,
        y: f32,
    },
    /// 商店购物（3.4 购买链）：世界只做旁路记账（买家/商店存在 + 买家
    /// 存活的常规闸），语义闸（金/库存/满包）在 VM `engine_buy_item`——
    /// 世界不拥有物品/金币概念
    BuyItem {
        unit: EntityId,
        shop: EntityId,
        item: i32,
    },
    /// 施法（3.11a 玩家侧入口）：`target` 有值为目标施法（坐标随之由目标
    /// 位置决定，`x`/`y` 不参与），无值为点/无目标施法。
    ///
    /// `level` 由下令方给出——**等级权威在 VM 技能册**，桥侧脚本路径从
    /// `ability_level` 取；玩家路径 v1 信任客户端的自报等级（服务端只在
    /// (ability, level) 有画像时施加限制，未注册组合按既有「缺数据不限制」
    /// 语义），补权威面归 3.11b ById 刀。
    Cast {
        unit: EntityId,
        ability: i32,
        level: u8,
        target: Option<EntityId>,
        x: f32,
        y: f32,
    },
    /// 用物品（真人操作链第一刀）：与 [`Order::BuyItem`] 同构的世界旁路——
    /// **世界不拥有物品概念**，只做下令单位存在/存活与点形式界内常规闸，
    /// 语义闸（槽位有物、物品首技能、施法五闸）在桥消费拍
    /// `engine_use_item`。`slot` 是背包槽位 0..5；`target`/`(x, y)` 口径
    /// 与 [`Order::Cast`] 相同
    UseItem {
        unit: EntityId,
        slot: u8,
        target: Option<EntityId>,
        x: f32,
        y: f32,
    },
    /// 以树为目标的用物品（吃树令族，G3 交互腿）：与 [`Order::UseItem`]
    /// 同构的世界旁路——破坏物不在实体 id 空间（doo 种子序独立表，304）
    /// 实体目标令装不下树，显式分码。树半边常规闸（id 界内 ∧ 存活）
    /// **在世界侧**（世界拥有破坏物表——304 起），无坐标故越界闸不适用；
    /// 槽位/物品/充能闸在桥消费拍 `engine_use_item_on_destructable`。
    /// 可排队族（Shift 吃树连招——扁平槽 tag 11，队列语义同五族）
    UseItemOnDestructable {
        unit: EntityId,
        slot: u8,
        destructible: u32,
    },
    /// 普攻杀树令族（G2 攻击目标臂第二段，A 键点树）：世界直令（Move/
    /// Attack 同族，非旁路）——效果单源复用 [`World::order_attack_destructible`]
    /// （342 首段：下令单位 Hero|Script 限、树界内∧存活闸全在那，效果面
    /// 与 [`Order::Attack`] 同构——清 goal/path/hold/auto_acquire）。
    /// 树全可见（GAMEPLAY §三语义档）无迷雾闸。可排队族（Shift 杀树
    /// 连招——扁平槽 tag 17，队列语义同五族）
    AttackTree {
        unit: EntityId,
        destructible: u32,
    },
    /// 拾取地面物品（真人操作链，G4 地面物品令族）：与 [`Order::UseItem`]
    /// 同构的世界旁路——物品是 VM 域对象（建档序句柄，会话内稳定），sim
    /// 无物品概念纪律不动，只做下令单位常规闸（存在/存活）；物品在册/
    /// 在地面/射程闸全在桥消费拍 `engine_pickup_item`。可排队族（扁平槽
    /// tag 12——Shift 拾取连招）
    PickupItem {
        unit: EntityId,
        item: u32,
    },
    /// 槽位交换（真人操作链，S6 物品拖拽）：与 [`Order::PickupItem`]
    /// 同构的世界旁路——sim 无物品概念纪律不动，只做下令单位常规闸
    /// （存在/存活，无坐标——界内闸不适用）；槽界内/双空 no-op 语义闸
    /// 在桥消费拍 `engine_swap_item_slots`（拖格换位/拖空格=移动）
    SwapItemSlots {
        unit: EntityId,
        a: u8,
        b: u8,
    },
    /// 丢弃物品落地（真人操作链，S6 物品拖拽）：同构旁路——语义闸
    /// （槽有物/`droppable`——SetItemDroppable 真值）在桥消费拍
    /// `engine_drop_item`；落地坐标 = 单位当前位（VM 记账，引擎同构）
    DropItem {
        unit: EntityId,
        slot: u8,
    },
    /// 学技能（真人操作链第二刀）：与 [`Order::BuyItem`] 同构的世界旁路——
    /// **世界不拥有技能概念**，只做下令单位存在/存活常规闸（无坐标——
    /// 界内闸不适用），语义闸（技能点>0、册内有此技、级<上限、英雄级
    /// ≥习得门槛）在桥消费拍 `engine_learn_skill`
    LearnSkill {
        unit: EntityId,
        ability: i32,
    },
    /// 聊天上行（真人聊天链）：**宿主侧事件，世界零语义**——Match 在
    /// 生效拍拦截（记入录像命令流 + 转发 Pump::chat），不进
    /// `world.apply` 的实义路径；本变体存在于 sim 枚举只为
    /// RecordedOrder/命令流的类型完整。定长缓冲（63 字节 v1 上限）
    /// 保 Copy——与 w3proto::Order::Chat 同构
    Chat {
        len: u8,
        buf: [u8; 63],
    },
    /// Shift 排队令（ADR-0017 分刀 1）：载荷是**扁平内令**——`Order`
    /// 禁递归内嵌（Copy/无 Box），扁平五字段超集承载可排五族
    /// （Move/AttackMove/Attack/Cast/UseItem），语义还原在
    /// [`QueuedIntent::into_order`]。由 wire 换算点构造（w3proto tag 10
    /// →本变体），`apply` 剥壳入队；队列满/不可排的落穿语义见
    /// `world::orders`
    Queued(QueuedIntent),
}

impl Order {
    /// 聊天令便捷读回：按 len 截断的 UTF-8（非法序列以替代字符降级）
    pub fn chat_text(&self) -> &str {
        match self {
            Order::Chat { len, buf } => {
                std::str::from_utf8(&buf[..(*len as usize).min(63)]).unwrap_or("\u{FFFD}")
            }
            _ => "",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ApplyError {
    NoSuchUnit,
    UnitDead,
    OutOfBounds,
    /// 施法五闸任一不过（已施法中/冷却/法力/目标不存活/超出射程）。
    /// 刻意**不分类**：分类即泄漏（目标隐身与目标超距对客户端是同一种
    /// 「放不出来」，与 `UnseenTarget` 的同码纪律一致）
    CastRejected,
    BuyRejected,
    /// 用物品规则不满足；与 BuyRejected 分码——空槽/物品无主动/目标
    /// 不可用对客户端是可分辨的拒绝类，且不与购买语义混淆（同码纪律：
    /// 类内不细分，类间分码防探测）
    UseItemRejected,
}
