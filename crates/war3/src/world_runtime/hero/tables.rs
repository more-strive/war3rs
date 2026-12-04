//! 英雄/物品域共用表容器（窗口约束：`tick_exec.rs` 零触碰，故承载于既有
//! `TickExecCore.hero_constants` 容器内部——`MiscGameHeroConstants.tables`）。
//!
//! 承载理由（均为引擎同一套按 `type_id` 的节点缓存/静态表的读侧产品面）：
//! - [`DomainTables::profiles`]：Unit Profile 节点缓存（`0x6fbe6114`；
//!   `0x6f327020` 取节点、`0x6f338a20` 逐列装载）——E-0308 增补二 事实五／H12；
//! - [`DomainTables::item_db`]：`CItemDB` 快照（`[0x6fbec244]` 表头 / `[0x6fbec260]`
//!   计数；**表序敏感**——`ChooseRandomItem` 过滤器按表序遍历）——E-0309 增补二 事实三；
//! - [`DomainTables::shops`]：`CAbilitySellItem`（`'Asid'`）12 槽库存实例状态，
//!   键＝宿主单位句柄（E-0309 增补二 事实四／增补四 事实六）；
//! - [`DomainTables::rand_words`]：无通道 RNG 字（`RandThreshold_Gen@0x6f8806a0`、
//!   `RNG_RangeIndex@0x6f675f30` 的 `rand`）——执行域 `rng` 字段私有且本窗零触碰
//!   `tick_exec.rs`，故由宿主按需注入；`H7` 分配器另有 `GetRandomInt` 同式通道
//!   （见 [`crate::world_runtime::hero::proper_name`]）。

use std::collections::{BTreeMap, BTreeSet, VecDeque};

use crate::world_runtime::hero::profile::ProfileCache;
use crate::world_runtime::item::enumerate::ItemEnumContext;
use crate::world_runtime::item::shop::ShopStock;
use crate::world_runtime::item::slk::ItemDb;

/// `GetItemName@0x6f1e2c20` 查无时的缺省名（`"Default string"@0x6f9882dc`）。
pub const DEFAULT_ITEM_NAME: &str = "Default string";

/// 域表容器（见模块头注）。
#[derive(Debug, Clone, PartialEq, Default)]
pub struct DomainTables {
    pub profiles: ProfileCache,
    pub item_db: ItemDb,
    pub shops: BTreeMap<i32, ShopStock>,
    pub rand_words: VecDeque<u32>,
    /// `GetItemName` 的 `ItemData.slk` `name` 列（无该列时宿主注入；缺省 `"Default string"`）。
    pub item_names: BTreeMap<u32, String>,
    /// 宿主登记的物品主动能力（`'AAsp'` 派生判定的替身——类链数据不可得，U-I11）。
    pub item_active_abilities: BTreeSet<u32>,
    /// `EnumItemsInRect`／`GetEnumItem`／`GetFilterItem` 的栈与计划队列。
    pub item_enum: ItemEnumContext,
}

impl DomainTables {
    pub fn new() -> Self {
        Self::default()
    }

    /// 宿主注入物品显示名（`ItemData.slk` 无 `name` 列）。
    pub fn set_item_name(&mut self, type_id: u32, name: impl Into<String>) {
        self.item_names.insert(type_id, name.into());
    }

    /// `GetItemName` 读面：查无 → `"Default string"`。
    pub fn item_name(&self, type_id: u32) -> &str {
        self.item_names
            .get(&type_id)
            .map(String::as_str)
            .unwrap_or(DEFAULT_ITEM_NAME)
    }

    /// 登记主动能力 fourCC（`CItem_GetOrder` 的派生检索替身）。
    pub fn register_item_active_ability(&mut self, fourcc: u32) {
        self.item_active_abilities.insert(fourcc);
    }

    pub fn is_item_active_ability(&self, fourcc: u32) -> bool {
        self.item_active_abilities.contains(&fourcc)
    }

    /// 取一个显式注入的 RNG 字（缺省 0——`rand_words` 空时等价起点 0）。
    pub fn next_rand(&mut self) -> u32 {
        self.rand_words.pop_front().unwrap_or(0)
    }

    /// 宿主注入 RNG 字（FIFO）。
    pub fn push_rand(&mut self, word: u32) {
        self.rand_words.push_back(word);
    }

    pub fn shop(&self, unit: i32) -> Option<&ShopStock> {
        self.shops.get(&unit)
    }

    /// 惰性建店（引擎侧 `'Asid'` 能力由对象库挂载；本窗由首个库存 native 建）。
    pub fn shop_mut(&mut self, unit: i32) -> &mut ShopStock {
        self.shops.entry(unit).or_default()
    }

    pub fn shop_remove(&mut self, unit: i32) -> bool {
        self.shops.remove(&unit).is_some()
    }

    /// `xpFactorCount@0x6f327450`（按 `type_id`）。
    pub fn xp_factor_count(&self, type_id: u32) -> u32 {
        self.profiles.xp_factor_count(type_id)
    }

    /// `xpFactor@0x6f327400`（按 `type_id`；空层 0.0f）。
    pub fn xp_factor(&self, type_id: u32, idx: i32) -> f32 {
        self.profiles.xp_factor(type_id, idx)
    }
}
