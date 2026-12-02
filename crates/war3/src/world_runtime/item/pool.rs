//! `CItemPool` 权重表与随机抽取（E-0309 契约 I6＋增补一 U-I4；2026-12-02 I2-W
//! 写码窗，纯消费零新取证）。
//!
//! 证据：`docs/evidence/e0309.md` Q5 与增补一 U-I4——
//! - `CItemPool` `vt=0x6f970898`：`+0x20`=cap、`+0x24`=count、`+0x28`=条目数组
//!   （stride 8：`[u32 itemId, f32 weight]`）；
//! - `ItemPool_Add@0x6f2098a0`（native `ItemPoolAddItemType@0x6f1e9980`）：已存在
//!   同 `itemId` 则覆写权重，否则尾部追加；真字节 5/5；
//! - `CItemPool::PlaceRandomItem@0x6f222820`（native `PlaceRandomItem@0x6f1f1cc0`）：
//!   空池返 0；软浮点加 `0x6f0529d0` 累加权重得 `total`；调全局 RNG
//!   `[0x6fbc5fb0]` 经 `0x6f8806a0` 生成阈值 `r`；顺序累加取首个 `acc > r`
//!   （`comiss; ja`）的条目（兜底槽 0）；调 `CreateItem_core@0x6f63a040` 创建；
//!   真字节 3/3（含边界 `r=4.0` 严格大于切到下一槽）；
//! - `CItemPool::RemoveItemType@0x6f226c60`（native `ItemPoolRemoveItemType@
//!   0x6f1e99a0`）：线性查找，保序左移覆盖，`count--`；真字节 2/2；
//! - `ChooseRandomItem@0x6f1db0c0`＝`ChooseRandomItemEx(ITEM_TYPE_ANY=7, level)`→
//!   `0x6f639b20(ecx=itemType, edx=level, excludeId=0, checkPickRandom=1, 0)` 遍历
//!   `CItemDB` 链表 `0x6fbec244` 过滤。
//!
//! 边界：
//! - **阈值 r 的生成体 `0x6f8806a0` 未取证（U-I8）**——本模块只落抽取核，`r`
//!   由调用方显式给定；`ItemPool_Add` 的「2 的幂/32 对齐扩容」容量策略不入
//!   可观察行为（真字节向量预置 `cap=8`，未覆盖扩容），产品用动态数组承载；
//! - **`ChooseRandomItem/Ex` 过滤规则（`0x6f639b20` 及随机过滤字段读取体
//!   `0x6f639420/0x6f639480`）未逐（U-I9）**——零落码，仅钉 native 参数契约常量；
//! - `CreateItemPool@0x6f1de230`／`DestroyItemPool@0x6f1df680` 构造/析构体未取证
//!   （U-I13）——池由宿主显式建立。

use crate::world_runtime::softfloat::soft_add;

/// `CItemPool` vtable（RTTI，E-0309 Q5）。
pub const CITEMPOOL_VTABLE: u32 = 0x6f97_0898;

/// `ItemPool_Add@0x6f2098a0`（真字节 5/5）。
pub const FN_ITEM_POOL_ADD: u32 = 0x6f20_98a0;
/// `CItemPool::PlaceRandomItem@0x6f222820`（抽取核，真字节 3/3）。
pub const FN_ITEM_POOL_PLACE_RANDOM: u32 = 0x6f22_2820;
/// `CItemPool::RemoveItemType@0x6f226c60`（真字节 2/2）。
pub const FN_ITEM_POOL_REMOVE_ITEM_TYPE: u32 = 0x6f22_6c60;

/// `ChooseRandomItem` 调 `ChooseRandomItemEx` 时传入的 `ITEM_TYPE_ANY`（7；E-0309 Q5）。
pub const CHOOSE_RANDOM_ITEM_TYPE_ANY: u32 = 7;

/// `ChooseRandomItem(level)`＝`ChooseRandomItemEx(ITEM_TYPE_ANY, level)` 的 native 地址。
pub const FN_CHOOSE_RANDOM_ITEM: u32 = 0x6f1d_b0c0;
/// `ChooseRandomItemEx(itemType, level)` 的 native 地址。
pub const FN_CHOOSE_RANDOM_ITEM_EX: u32 = 0x6f1d_b0e0;
/// `ChooseRandomItem/Ex` 过滤核（体未取证＝U-I9）。
pub const FN_CHOOSE_RANDOM_ITEM_CORE: u32 = 0x6f63_9b20;
/// `PlaceRandomItem` 的阈值 r 生成体（体未取证＝U-I8）。
pub const FN_PLACE_RANDOM_THRESHOLD: u32 = 0x6f88_06a0;

/// 物品池条目（`+0x28` 数组 stride 8）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ItemPoolEntry {
    /// `itemId`（fourCC）。
    pub item_id: u32,
    /// 权重（f32）。
    pub weight: f32,
}

/// `CItemPool` 权重表（E-0309 I6）。
#[derive(Debug, Clone, PartialEq, Default)]
pub struct ItemPool {
    entries: Vec<ItemPoolEntry>,
}

impl ItemPool {
    /// 空池（构造体未取证＝U-I13；初值＝零条目）。
    pub fn new() -> Self {
        ItemPool {
            entries: Vec::new(),
        }
    }

    /// 条目数（`+0x24` count）。
    pub fn len(&self) -> usize {
        self.entries.len()
    }

    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    /// 条目表（池序）。
    pub fn entries(&self) -> &[ItemPoolEntry] {
        &self.entries
    }

    /// `ItemPool_Add@0x6f2098a0`：已存在同 `itemId` → 覆写权重（保位）；否则尾部追加。
    pub fn add_item_type(&mut self, item_id: u32, weight: f32) {
        if let Some(e) = self.entries.iter_mut().find(|e| e.item_id == item_id) {
            e.weight = weight;
        } else {
            self.entries.push(ItemPoolEntry { item_id, weight });
        }
    }

    /// `RemoveItemType@0x6f226c60`：线性查找首个匹配条目，保序左移覆盖，
    /// `count--`；未命中＝无动作（返 false）。
    pub fn remove_item_type(&mut self, item_id: u32) -> bool {
        let Some(i) = self.entries.iter().position(|e| e.item_id == item_id) else {
            return false;
        };
        self.entries.remove(i);
        true
    }

    /// 权重总和（软浮点加 `0x6f0529d0` 自 0.0 顺序累加——`PlaceRandomItem` 的 `total`）。
    pub fn total_weight(&self) -> f32 {
        self.entries
            .iter()
            .fold(0.0, |acc, e| soft_add(acc, e.weight))
    }

    /// 抽取核下标（`0x6f222820` 主体）：顺序软浮点累加 `acc`，取首个 `acc > r`
    /// （严格大于）；走完未命中＝兜底槽 0；空池＝None（native 返 0）。
    /// `r`＝调用方显式给定的阈值（生成体 `0x6f8806a0` 未取证＝U-I8）。
    pub fn place_random_pick_index(&self, r: f32) -> Option<usize> {
        if self.entries.is_empty() {
            return None;
        }
        let mut acc = 0.0f32;
        for (i, e) in self.entries.iter().enumerate() {
            acc = soft_add(acc, e.weight);
            if acc > r {
                return Some(i);
            }
        }
        Some(0)
    }

    /// 抽取核（返回选中条目的 `itemId`；`CreateItem_core` 创建为调用方职责）。
    pub fn place_random_pick(&self, r: f32) -> Option<u32> {
        self.place_random_pick_index(r)
            .map(|i| self.entries[i].item_id)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn id(s: &[u8; 4]) -> u32 {
        u32::from_be_bytes(*s)
    }

    #[test]
    fn empty_pool_and_fallback_slot() {
        let mut pool = ItemPool::new();
        assert_eq!(pool.place_random_pick(0.0), None, "空池返 0");
        assert_eq!(pool.total_weight(), 0.0);
        assert!(!pool.remove_item_type(id(b"ckng")));

        // r ≥ total：全程不命中 → 兜底槽 0。
        let mut pool = ItemPool::new();
        pool.add_item_type(id(b"aaaa"), 1.0);
        pool.add_item_type(id(b"bbbb"), 2.0);
        assert_eq!(pool.place_random_pick(3.0), Some(id(b"aaaa")));
        assert_eq!(pool.place_random_pick(100.0), Some(id(b"aaaa")));
        // 全零权重同样兜底槽 0。
        let mut zero = ItemPool::new();
        zero.add_item_type(id(b"cccc"), 0.0);
        zero.add_item_type(id(b"dddd"), 0.0);
        assert_eq!(zero.place_random_pick(0.0), Some(id(b"cccc")));
    }

    #[test]
    fn remove_keeps_order_and_removes_first_match_only() {
        let mut pool = ItemPool::new();
        for (i, w) in [(id(b"aaaa"), 1.0), (id(b"bbbb"), 2.0), (id(b"cccc"), 3.0)] {
            pool.add_item_type(i, w);
        }
        assert!(pool.remove_item_type(id(b"bbbb")));
        assert_eq!(
            pool.entries().iter().map(|e| e.item_id).collect::<Vec<_>>(),
            vec![id(b"aaaa"), id(b"cccc")]
        );
        assert!(pool.remove_item_type(id(b"cccc")));
        assert!(pool.remove_item_type(id(b"aaaa")));
        assert!(pool.is_empty());
    }
}
