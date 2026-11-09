//! w3sim —— 确定性模拟核心（M3 v0）
//!
//! **服务器专用**：客户端永不链接本 crate（构建图物理隔离，防"顺手"在客户端跑模拟）。
//!
//! 确定性纪律（ARCHITECTURE §5.5，机器强制的部分靠 CI 逐 tick 哈希回归）：
//! - 只用 f32 的 `+ - * / sqrt`（IEEE 精确操作），无超越函数、无 rand；
//! - 无 HashMap 遍历：实体存 `Vec` 且**顺序恒为 id 升序**（分配单调递增 + retain 保序），
//!   所有遍历按 id 序进行——遍历顺序即规范；
//! - 时间 = tick 计数，不读墙钟。
//!
//! tick 流水（§5.4 的 v0 子集，顺序即规范）：
//! `timers(冷却) → 回复(HP/MP，3.5 regen) → AI 指令(小兵索敌) → 移动 → 弹道+战斗(同 tick 伤害同时结算) → 出兵 → 清理 → 胜负`
//!
//! v0 已知简化：~~无寻路~~（**v1 已上**：显式 goal 走"网格 A* + 视线拉直"，见 [`pathing`]；
//! 追击/推进仍直线）、~~无弹道~~（**战斗 v1 已上**：攻击点 windup + homing 弹道，见
//! [`world::combat`]；默认画像 = 即时近战，真实时序由桥接层注入）、~~伤害无掷骰~~
//! （**3.6a 已上**：原版 PRNG 逐骰真分布 + 攻击×护甲乘数表 + 护甲值公式，见
//! [`rng`] 与 [`world::combat`]）、无 buff/光环。
//! 这些按里程碑逐项替换，流水结构保持。
//! 隐身（v0）：出生即永隐（每队 3 号英雄"影袭者"），攻击不破隐、无渐隐时间；
//! 真视仅古树自带（Def.true_sight），塔/守卫/道具的真视等 M5 技能体系。
//!
//! 模块划分：[`entity`]（类型与数值表）｜[`arena`]（竞技场几何）｜[`pathing`]（网格
//! A* + 视线拉直，确定性）｜[`rng`]（原版 1.26 PRNG 同规格副本，掷骰种子流）｜
//! [`world`]（行为：指令应用、tick 流水、确定性哈希）。

pub mod arena;
pub mod entity;
pub mod pathing;
pub mod world;

mod rng;

pub use arena::{anchors, single_lane_3v3, Arena};
pub(crate) use entity::TYPE_MULTIPLIER;
pub use entity::{
    def, ApplyError, ArmorType, AttackProfile, AttackType, BuffEvent, Cast, CastPhase, CritProfile,
    Def, Entity, EquipStatBonus, Kind, Order, Projectile, QueuedIntent, SimEvent, SpellEvent,
    SpellProfile, TargetRef, UnitClass, UnitDefinition, Windup, BUFF_DETECTED, CLOAK_FADE_TICKS,
};
pub use world::buff::{BuffEffect, BuffKind};
pub use world::destructs::{Destructible, DestructibleSeed};
pub use world::morph::MorphProfile;
pub use world::orderev::{OrderEvent, OrderEventKind, OrderEventPhase};
pub use world::{
    DayCycle, World, FIRST_WAVE, MAX_ALIVE_MELEE, TICK_SECONDS, WAVE_INTERVAL, WAVE_SIZE,
};

pub use w3proto::{EntityId, PlayerId, Tick};
