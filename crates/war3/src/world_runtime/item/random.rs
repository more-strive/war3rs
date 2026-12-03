//! 物品随机抽取：软浮点阈值生成体、`PlaceRandomItem` 抽取核与
//! `ChooseRandomItem/Ex` 过滤核（E-0309 增补二 事实一/二/三，2026-12-03
//! HERO-ITEM-W 纯消费写码窗，零新取证）。
//!
//! - [`rand_threshold`]＝`RandThreshold_Gen@0x6f8806a0(ecx 任意; [out, &base, rng]) ret 0xc`
//!   （体 `[0x6f8806a0,0x6f8806e1)` 65B）：`rand=RNG_Next(rng)`（`ecx` 为第 3 实参）→
//!   `frac` 位型 `0x3f800000|(rand&0x7fffff)` → `t=软加(frac,−1.0)` → `out=软乘(base,t)`；
//!   返 `out` 指针（本产品返值）。
//! - [`place_random_item`]＝`CItemPool::PlaceRandomItem@0x6f222820`：`[pool+0x24]==0` →
//!   返 0 且**不抽随机数**；否则全软浮点的 `total`／`thr`／`cum`，取**首个 `cum > thr`**
//!   （严格 `comiss; ja`）；条目 id 为 `-1` 或全程未超 → 兜底条目 0。
//! - [`choose_candidates`]／[`choose_random_item`]＝`Item_ChooseRandomItemCore@0x6f639b20`
//!   （表序遍历五谓词＋`RNG_RangeIndex@0x6f675f30`＝`(rand×n)>>32`）。
//!
//! 边界：两处 RNG（`[0x6fbc5fb0]` 与 TLS 槽 `0x23`）的真实关系沿 U-I18——本产品由
//! 宿主显式给 `rand` 字（[`crate::world_runtime::hero::tables::DomainTables::next_rand`]）。

use crate::world_runtime::item::pool::ItemPool;
use crate::world_runtime::item::slk::{ItemDb, ITEM_TYPE_ANY};
use crate::world_runtime::softfloat::{soft_mul, soft_sub};

/// `RandThreshold_Gen@0x6f8806a0`。
pub const FN_RAND_THRESHOLD_GEN: u32 = 0x6f88_06a0;
/// `RNG_RangeIndex@0x6f675f30`（`(RNG_Next(slot 0x23) × n) >> 32`）。
pub const FN_RNG_RANGE_INDEX: u32 = 0x6f67_5f30;
/// `Item_ChooseRandomItemCore@0x6f639b20`。
pub const FN_CHOOSE_ITEM_CORE: u32 = 0x6f63_9b20;
/// `ChooseRandomItem@0x6f1db0c0`（→ 核 `(ecx=7, edx=level; [0,1,0])`）。
pub const FN_CHOOSE_RANDOM_ITEM: u32 = 0x6f1d_b0c0;
/// `ChooseRandomItemEx@0x6f1db0e0`（实参原样透传不夹取）。
pub const FN_CHOOSE_RANDOM_ITEM_EX: u32 = 0x6f1d_b0e0;
/// `1.0f` 位型基（`[0x6fbb81d8]`）。
pub const F32_ONE_BITS: u32 = 0x3f80_0000;

/// `RandThreshold_Gen@0x6f8806a0`：`r = base ×ₛ ((1.0f + (rand mod 2²³)/2²³) −ₛ 1.0f)`。
///
/// 真字节向量：`base=10, rand=0x7fffff → 9.999998092651367 (0x411ffffe)`、
/// `rand=0x400000 → 5.0`、`rand=1 → 1.1920928955078125e-06`。
pub fn rand_threshold(base: f32, rand: u32) -> f32 {
    let frac = f32::from_bits(F32_ONE_BITS | (rand & 0x7f_ffff));
    let t = soft_sub(frac, 1.0);
    soft_mul(base, t)
}

/// `PlaceRandomItem` 的抽取决策（`0x6f222820` 主体）：`None`＝空池返 0 且未抽随机数。
///
/// 与 [`ItemPool::place_random_pick`] 同判据，此处把**阈值生成**接到同一条链上。
pub fn place_random_item(pool: &ItemPool, rand: u32) -> Option<u32> {
    if pool.entries().is_empty() {
        return None;
    }
    let total = pool.total_weight();
    let thr = rand_threshold(total, rand);
    pool.place_random_pick(thr)
}

/// `Item_ChooseRandomItemCore` 的五谓词输入（`ecx=itemType, edx=level;
/// [exclude, arg2, arg3]`）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ChooseFilter {
    /// `ecx`：`7`＝`ITEM_TYPE_ANY`（类不比、等级键取**乙**）；`8`＝类门旁路、键取甲。
    pub item_type: i32,
    /// `edx`：等级门；`-1`＝不设门。
    pub level: i32,
    /// `exclude`：排除的 id（0＝不排除）。
    pub exclude: u32,
    /// `arg2`：`0` → 须过滤位甲非零。
    pub arg2: u32,
    /// `arg3`：`0` → 须过滤位乙非零。
    pub arg3: u32,
}

impl Default for ChooseFilter {
    fn default() -> Self {
        // native 两外壳的实参形：`[0, 1, 0]`。
        ChooseFilter {
            item_type: ITEM_TYPE_ANY as i32,
            level: 0,
            exclude: 0,
            arg2: 1,
            arg3: 0,
        }
    }
}

/// 单条目入选判定（五谓词全真）。
pub fn item_matches(stats: &crate::world_runtime::item::slk::ItemStats, f: &ChooseFilter) -> bool {
    // 1. id ≠ exclude。
    if f.exclude != 0 && stats.item_id == f.exclude {
        return false;
    }
    // 2. 类门 + 等级键选择。
    let any = f.item_type == ITEM_TYPE_ANY as i32;
    if !any && f.item_type != 8 && stats.class as i32 != f.item_type {
        return false;
    }
    let key = if any {
        stats.level_key_b
    } else {
        stats.level_key_a
    };
    // 3. 等级门（-1 不设门）。
    if f.level != -1 && key != f.level {
        return false;
    }
    // 4./5. 过滤位。
    if f.arg2 == 0 && stats.filter_a == 0 {
        return false;
    }
    if f.arg3 == 0 && stats.filter_b == 0 {
        return false;
    }
    true
}

/// 候选数组（**表序**；`Item_ChooseRandomItemCore` 遍历 `CItemDB` 全表）。
pub fn choose_candidates(db: &ItemDb, f: &ChooseFilter) -> Vec<u32> {
    db.iter()
        .filter(|s| item_matches(s, f))
        .map(|s| s.item_id)
        .collect()
}

/// `RNG_RangeIndex@0x6f675f30`：`(rand × n) >> 32`（`n == 0` → 0）。
pub fn range_index(rand: u32, n: usize) -> usize {
    if n == 0 {
        return 0;
    }
    ((rand as u64 * n as u64) >> 32) as usize
}

/// 过滤核：候选空 → 0（无抽取）；否则返 `候选[(rand×n)>>32]`。
pub fn choose_random_item(db: &ItemDb, f: &ChooseFilter, rand: u32) -> u32 {
    let cands = choose_candidates(db, f);
    if cands.is_empty() {
        return 0;
    }
    let idx = range_index(rand, cands.len());
    cands[idx]
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::world_runtime::item::pool::ItemPool;
    use crate::world_runtime::item::slk::{ItemStats, ITEM_CLASS_CHARGED, ITEM_CLASS_PERMANENT};

    #[test]
    fn rand_threshold_matches_evidence_vectors() {
        assert_eq!(rand_threshold(10.0, 0x7f_ffff).to_bits(), 0x411f_fffe);
        assert_eq!(rand_threshold(10.0, 0x40_0000), 5.0);
        assert_eq!(rand_threshold(10.0, 1), 1.1920929e-06);
        assert_eq!(rand_threshold(10.0, 0), 0.0);
        assert_eq!(rand_threshold(0.0, 0x7f_ffff), 0.0);
        // 只取低 23 位（高位被掩）。
        assert_eq!(
            rand_threshold(10.0, 0xffff_ffff),
            rand_threshold(10.0, 0x7f_ffff)
        );
    }

    #[test]
    fn place_random_strict_threshold_and_fallback() {
        // pool{I1:7, I3:3}：rand 0x00599999 → thr 6.999999 → I1；
        // rand 0x0059999a → thr 7.0000004 → I3。
        let mut pool = ItemPool::new();
        pool.add_item_type(1, 7.0);
        pool.add_item_type(3, 3.0);
        assert_eq!(place_random_item(&pool, 0x0059_9999), Some(1));
        assert_eq!(place_random_item(&pool, 0x0059_999a), Some(3));
        // 阈值恒 < total（`t < 1`）⇒ 生成体路径下「全程未超」不可达；末项命中。
        assert_eq!(place_random_item(&pool, 0xffff_ffff), Some(3));
        // 全零权重 → thr = 0 且 cum 恒 0（严格 > 不成立）→ 兜底条目 0。
        let mut zero = ItemPool::new();
        zero.add_item_type(1, 0.0);
        zero.add_item_type(3, 0.0);
        assert_eq!(place_random_item(&zero, 0x40_0000), Some(1));
        // 空池 → None（不抽随机数）。
        let empty = ItemPool::new();
        assert_eq!(place_random_item(&empty, 0), None);
    }

    fn stats(id: &[u8; 4], class: u8, lvl: i32) -> ItemStats {
        ItemStats {
            item_id: u32::from_be_bytes(*id),
            class,
            level_key_a: lvl,
            level_key_b: lvl,
            filter_a: 1,
            filter_b: 1,
            ..ItemStats::default()
        }
    }

    #[test]
    fn choose_core_predicates() {
        let mut db = ItemDb::new();
        db.insert(stats(b"i001", ITEM_CLASS_PERMANENT, 2));
        db.insert(stats(b"i002", ITEM_CLASS_CHARGED, 2));
        db.insert(stats(b"i003", ITEM_CLASS_PERMANENT, 9));
        let f = ChooseFilter {
            item_type: ITEM_TYPE_ANY as i32,
            level: 2,
            ..ChooseFilter::default()
        };
        // ANY L2：两类皆入（ANY 不比类）。
        assert_eq!(choose_candidates(&db, &f).len(), 2);
        // 端点向量（n=2 时仅最高位决定：`(rand×2)>>32`）。
        assert_eq!(range_index(0, 2), 0);
        assert_eq!(range_index(1, 2), 0);
        assert_eq!(range_index(0x4000_0000, 2), 0);
        assert_eq!(range_index(0x7fff_ffff, 2), 0);
        assert_eq!(range_index(0x8000_0000, 2), 1);
        assert_eq!(range_index(0xffff_ffff, 2), 1);
        // 具体类门。
        let f = ChooseFilter {
            item_type: ITEM_CLASS_CHARGED as i32,
            level: 2,
            ..ChooseFilter::default()
        };
        assert_eq!(
            choose_candidates(&db, &f),
            vec![u32::from_be_bytes(*b"i002")]
        );
        // L9 空集 → 0。
        let f = ChooseFilter {
            level: 9,
            item_type: ITEM_CLASS_CHARGED as i32,
            ..ChooseFilter::default()
        };
        assert_eq!(choose_random_item(&db, &f, 0), 0);
        // 无此类（9）→ 0。
        let f = ChooseFilter {
            item_type: 9,
            level: -1,
            ..ChooseFilter::default()
        };
        assert!(choose_candidates(&db, &f).is_empty());
        // item_type 8：类门旁路、键取甲。
        let f = ChooseFilter {
            item_type: 8,
            level: 9,
            ..ChooseFilter::default()
        };
        assert_eq!(choose_candidates(&db, &f).len(), 1, "甲=9 唯一");
        // exclude。
        let f = ChooseFilter {
            level: 2,
            exclude: u32::from_be_bytes(*b"i001"),
            ..ChooseFilter::default()
        };
        assert_eq!(choose_candidates(&db, &f).len(), 1);
        // level == -1 → 不设等级门（三类全入）。
        let f = ChooseFilter {
            level: -1,
            ..ChooseFilter::default()
        };
        assert_eq!(choose_candidates(&db, &f).len(), 3);
    }

    #[test]
    fn choose_core_item_type_seven_uses_key_b() {
        let mut db = ItemDb::new();
        let mut a = stats(b"i001", ITEM_CLASS_PERMANENT, 3);
        a.level_key_b = 2;
        db.insert(a);
        // itemType==7 → 等级键乙。
        let f = ChooseFilter {
            level: 2,
            ..ChooseFilter::default()
        };
        assert_eq!(choose_candidates(&db, &f).len(), 1);
        // itemType==6（具体类）→ 等级键甲（3），L2 空集。
        let f = ChooseFilter {
            item_type: 6,
            level: 2,
            ..ChooseFilter::default()
        };
        assert!(choose_candidates(&db, &f).is_empty());
    }

    #[test]
    fn choose_core_filter_bits() {
        let mut db = ItemDb::new();
        let mut a = stats(b"i001", ITEM_CLASS_PERMANENT, 1);
        a.filter_a = 0;
        db.insert(a);
        let mut b = stats(b"i002", ITEM_CLASS_PERMANENT, 1);
        b.filter_b = 0;
        db.insert(b);
        // arg2==0 → 须甲非零；arg3==0 → 须乙非零。
        let f = ChooseFilter {
            level: 1,
            arg2: 0,
            arg3: 0,
            ..ChooseFilter::default()
        };
        assert!(choose_candidates(&db, &f).is_empty());
        let f = ChooseFilter {
            level: 1,
            arg2: 1,
            arg3: 0,
            ..ChooseFilter::default()
        };
        // 只查乙位 → `i001`（`filter_b` 保持默认 1）入选，`i002` 落选。
        assert_eq!(
            choose_candidates(&db, &f),
            vec![u32::from_be_bytes(*b"i001")]
        );
        let f = ChooseFilter {
            level: 1,
            arg2: 0,
            arg3: 1,
            ..ChooseFilter::default()
        };
        // 只查甲位 → `i002`（`filter_a` 保持默认 1）入选。
        assert_eq!(
            choose_candidates(&db, &f),
            vec![u32::from_be_bytes(*b"i002")]
        );
    }

    #[test]
    fn choose_core_keeps_table_order() {
        let mut db = ItemDb::new();
        db.insert(stats(b"zzzz", ITEM_CLASS_PERMANENT, 1));
        db.insert(stats(b"aaaa", ITEM_CLASS_PERMANENT, 1));
        let f = ChooseFilter {
            level: 1,
            ..ChooseFilter::default()
        };
        assert_eq!(
            choose_candidates(&db, &f),
            vec![u32::from_be_bytes(*b"zzzz"), u32::from_be_bytes(*b"aaaa")],
            "候选序＝表序，随机下标落于其上"
        );
        assert_eq!(choose_random_item(&db, &f, 0), u32::from_be_bytes(*b"zzzz"));
        assert_eq!(
            choose_random_item(&db, &f, 0xffff_ffff),
            u32::from_be_bytes(*b"aaaa")
        );
    }
}
