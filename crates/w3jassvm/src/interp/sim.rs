//! 模拟后端桥域：backend 在场时 CreateUnit 同步落模拟世界。
//!
//! 分层契约（对齐 ARCHITECTURE §3 "handle 表 id 语义可插拔"）：VM 持句柄
//! 语义——句柄分配/单位表/事件分发/region 穿越全在既有域，本域**不重写**；
//! backend 持模拟（世界实体/tick/战斗），由桥接 crate 实现（w3bridge，
//! 拥有 w3sim::World）经 [`crate::Interp::set_sim_backend`] 注入，w3jassvm
//! 自身不依赖 w3sim（构建图保持 VM 纯净，语料测试可独立跑）。
//!
//! 创建路径：units 域分配并落表 → 本域 on_unit_created 落世界、初始化对象
//! 状态、建立双向映射 → region enter。回调读到的已经是完整出生状态。
//! backend 缺席时创建钩子空转——保留 units 域独立行为。
//! CreateUnitAtLoc 同径并入（真图出兵走 Blizzard.j 的 CreateNUnitsAtLoc
//! 包装 → 循环 CreateUnitAtLoc，不并它则出兵全空转）。
//!
//! 地形读三件套（GetTerrainType/Variance、IsPointBlighted）也走 backend：
//! 真值是 w3e 地图数据（w3bridge 持有），不是 VM 容器——零值桩溢出真图
//! `-terrain` 扫描的边界就是本分派接上的动机。写侧（SetTerrainType/
//! SetBlight/SetTerrainPathable）后续刀。
//!
//! 分文件（§4.1 体量）：[`wire`] 跨界数据形 / [`backend`] 后端契约 /
//! `native` 分派 / `hooks` 生命周期钩子 / `api` 宿主读面——本文件只留
//! 桥状态与门面。

mod api;
mod backend;
mod hooks;
pub(crate) mod invulnerability;
mod native;
mod shop;
pub(crate) mod spatial;
pub(crate) mod vitals;
mod wire;

pub use backend::{
    DropItemWire, PickupItemWire, SimBackend, SwapItemSlotsWire, UseItemOnDestructableWire,
    UseItemRequestWire,
};
pub use wire::{
    AbilityProfileWire, AttributeBonusesWire, BuffEffectWire, BuffProfileWire, CritProfileWire,
    DestructibleSeedWire, DestructibleTemplateWire, HeroSeed, MorphProfileWire, PathGridWire,
    StepEventWire, UnitInitialState, WorldBuffEvent, WorldDeath, WorldOrderEvent, WorldSpell,
};

pub(crate) use hooks::{
    on_hero_stats, on_unit_created, on_unit_killed, on_unit_owner, sync_world_deaths,
};
pub(crate) use native::native;

use std::collections::HashMap;

/// 无主单位的槽位兜底（与 units 域 NEUTRAL_PASSIVE 同值：bj_ 实证 15）
const NEUTRAL_SLOT: u8 = 15;

/// 桥接状态（Interp 字段）。两张映射只查不遍历——确定性纪律同 sched/units。
/// 键用裸 u32（句柄 id / 世界 id），不给 Handle 造 Hash 依赖
pub(crate) struct SimBridge {
    pub(crate) backend: Option<Box<dyn SimBackend>>,
    /// VM 句柄 id → 世界实体 id
    pub(crate) world_of: HashMap<u32, u32>,
    /// 世界实体 id → VM 句柄 id
    pub(crate) handle_of: HashMap<u32, u32>,
    /// ConvertPathingType memo（码↔柄双向——IsTerrainPathable 的参数解码与
    /// 常量 == 惯用法；players Convert 族同款，只查不迭代）
    pub(crate) pathing_h: HashMap<i32, u32>,
    pub(crate) pathing_c: HashMap<u32, i32>,
    /// 技能 order 串表（3.11b）：技能 4CC → 施法命令串（aord=Order 真值，
    /// 如 AHtb="thunderbolt"）。Issue*Order 字符串路由的技能匹配源——
    /// 只查不遍历（确定性纪律）；桥 with_abilities 注入
    pub(crate) ability_orders: HashMap<i32, String>,
    /// Aspb 容器表（279 刀）：容器 4CC → 内含技能 4CC 表（图内 SLK
    /// code==Aspb 族 DataA1 逗号列表）。UnitAdd/RemoveAbility 的展开源
    /// ——只查不迭代；桥 with_abilities 注入
    pub(crate) spellbooks: HashMap<i32, Vec<i32>>,
    /// 破坏物句柄映射（G2）：VM 句柄 id → 世界破坏物 id（种子序）。
    /// 预置树经宿主 inject_destructables 建表，destructables 域消费；
    /// 只查不遍历（确定性纪律同 world_of）
    pub(crate) destruct_of: HashMap<u32, u32>,
    /// 世界破坏物 id → VM 句柄 id（`destruct_of` 的反向面）。事件回灌
    /// 用：sim 的 `OrderEvent.destructible` 是世界 id，`GetOrderTarget-
    /// Destructable` 要句柄。两表只经 [`Self::map_destructible`] 单点
    /// 建档，防漂移；只查不遍历
    pub(crate) destruct_handle_of: HashMap<u32, u32>,
}

impl SimBridge {
    pub(crate) fn new() -> Self {
        Self {
            backend: None,
            world_of: HashMap::new(),
            handle_of: HashMap::new(),
            pathing_h: HashMap::new(),
            pathing_c: HashMap::new(),
            ability_orders: HashMap::new(),
            spellbooks: HashMap::new(),
            destruct_of: HashMap::new(),
            destruct_handle_of: HashMap::new(),
        }
    }

    /// 破坏物双向映射建档（句柄 ↔ 世界 id）：**唯一**写入点（注入面与
    /// CreateDestructable 同径）——两表分开 insert 会漂移，反向面缺席
    /// 会让 `GetOrderTargetDestructable` 对已存在树答 null
    pub(crate) fn map_destructible(&mut self, handle: u32, world_id: u32) {
        self.destruct_of.insert(handle, world_id);
        self.destruct_handle_of.insert(world_id, handle);
    }
}

impl Default for SimBridge {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests;
