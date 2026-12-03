//! `CItem_InitFromType@0x6f63b4e0`：行→实例装载（E-0309 增补三 U-I5 闭合，
//! 2026-12-03 HERO-ITEM-W 纯消费写码窗，零新取证）。
//!
//! 真字节结论（Unicorn `I5-FLAGS-*` 2 组全过）：从构造参数包 `esi` 向 `CItem+0x20`
//! 写入 **7 项位掩码**——
//!
//! | 判据 | 位 |
//! |---|---|
//! | `[+0x74] != 0`（`life` 包值） | `0x2000` |
//! | `[+0x70] != 0` | `0x0800` |
//! | `[+0x68] != 0` | `0x0400` |
//! | `[+0x60] != 0` | `0x0200` |
//! | `[+0x6c] != 0` | `0x0080` |
//! | `[+0x64] != 0` | `0x0040` |
//! | **`[+0x5c] == 0`（`uses == 0`）** | `0x1000` |
//!
//! 随后写 `charges ([+0x84]) = [+0x5c]`、`life ([+0x74]) = [+0x58]`、
//! `abilList ([+0x88]) = 0x6f04f160([+0x78])`。
//!
//! 冷却组键经 `FUN_6f639ed0`（U-I7 闭合）取 `CItemDB` 节点 `[node+0x70]`（fourCC），
//! 未命中/空表返 0。

use crate::world_runtime::item::slk::{ItemDb, ItemStats};
use crate::world_runtime::item::{ITEM_FLAG_POWERUP, ITEM_FLAG_USABLE};

/// 装载入口（`vt+0x1ac`）。
pub const FN_CITEM_INIT_FROM_TYPE: u32 = 0x6f63_b4e0;
/// 冷却组键读取体（U-I7）。
pub const FN_ITEM_COOLDOWN_ID: u32 = 0x6f63_9ed0;

/// `[+0x74] != 0` → 位。
pub const INIT_FLAG_2000: u32 = 0x2000;
/// `[+0x70] != 0` → 位。
pub const INIT_FLAG_0800: u32 = 0x0800;
/// `[+0x68] != 0` → 位。
pub const INIT_FLAG_0400: u32 = 0x0400;
/// `[+0x60] != 0` → 位。
pub const INIT_FLAG_0200: u32 = 0x0200;
/// `[+0x6c] != 0` → 位。
pub const INIT_FLAG_0080: u32 = 0x0080;
/// `[+0x64] != 0` → 位。
pub const INIT_FLAG_0040: u32 = 0x0040;
/// **`[+0x5c] == 0`（`uses == 0`）** → 位（无充能物品）。
pub const INIT_FLAG_1000: u32 = 0x1000;

/// 构造参数包（`esi` 指向的源结构；仅记本装载体消费的字段）。
#[derive(Debug, Clone, PartialEq, Default)]
pub struct InitPack {
    /// `[+0x5c]` `uses`（→ `charges`；`==0` 置 [`INIT_FLAG_1000`]）。
    pub uses_5c: i32,
    /// `[+0x58]` `life`（→ 实例 `[+0x74]`）。
    pub life_58: f32,
    /// `[+0x60]`。
    pub f60: i32,
    /// `[+0x64]`。
    pub f64: i32,
    /// `[+0x68]`。
    pub f68: i32,
    /// `[+0x6c]`。
    pub f6c: i32,
    /// `[+0x70]`。
    pub f70: i32,
    /// `[+0x74]`（判 `0x2000`；随后被 `life_58` 覆写）。
    pub f74: i32,
    /// `[+0x78]` `abilList`（经 `0x6f04f160` 转 id 表）。
    pub abil_list_78: Vec<u32>,
}

impl InitPack {
    /// 7 项位掩码（写入 `CItem+0x20` 的**赋值**值）。
    pub fn flags_20(&self) -> u32 {
        let mut f = 0u32;
        if self.f74 != 0 {
            f |= INIT_FLAG_2000;
        }
        if self.f70 != 0 {
            f |= INIT_FLAG_0800;
        }
        if self.f68 != 0 {
            f |= INIT_FLAG_0400;
        }
        if self.f60 != 0 {
            f |= INIT_FLAG_0200;
        }
        if self.f6c != 0 {
            f |= INIT_FLAG_0080;
        }
        if self.f64 != 0 {
            f |= INIT_FLAG_0040;
        }
        if self.uses_5c == 0 {
            f |= INIT_FLAG_1000;
        }
        f
    }
}

/// 装载结果（实例侧三写面＋冷却组键）。
#[derive(Debug, Clone, PartialEq)]
pub struct ItemInit {
    /// `[+0x20]` 标志字（7 项位掩码；`permanent`/`charged` 等列派生位不在本体内）。
    pub flags_20: u32,
    /// `[+0x84] = [+0x5c]`。
    pub charges_84: i32,
    /// `[+0x74] = [+0x58]`。
    pub life_74: f32,
    /// `[+0x88] = 0x6f04f160([+0x78])`（id 表）。
    pub abil_list_88: Vec<u32>,
    /// `[node+0x70]`（`FUN_6f639ed0`；未命中/空表 0）。
    pub cooldown_id: u32,
}

/// `CItem_InitFromType` 的产品面。
pub fn init_from_type(pack: &InitPack, stats: Option<&ItemStats>) -> ItemInit {
    ItemInit {
        flags_20: pack.flags_20(),
        charges_84: pack.uses_5c,
        life_74: pack.life_58,
        abil_list_88: pack.abil_list_78.clone(),
        cooldown_id: stats.map(|s| s.cooldown_id).unwrap_or(0),
    }
}

/// `FUN_6f639ed0(itemTypeId)`：`CItemDB` 节点 `[node+0x70]`；未命中/空表 0。
pub fn item_cooldown_id(db: &ItemDb, item_type_id: u32) -> u32 {
    db.get(item_type_id).map(|s| s.cooldown_id).unwrap_or(0)
}

/// `ItemData.slk` 派生位（`powerup`/`usable` 两列；E-0309 Q1 十枚标志位表中的
/// `ITEM_FLAG_POWERUP`/`ITEM_FLAG_USABLE`）——**不在** `0x6f63b4e0` 七项掩码内，
/// 由宿主单独并位，此处仅给出口。
pub fn column_flags(stats: &ItemStats) -> u32 {
    let mut f = 0u32;
    if stats.powerup {
        f |= ITEM_FLAG_POWERUP;
    }
    // `usable` 列未进 [`ItemStats`]（U-I16 残余：列→偏移未逐），故此处不并
    // `ITEM_FLAG_USABLE`；函数保留出口形状便于后续闭合时补位。
    let _ = ITEM_FLAG_USABLE;
    f
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn seven_bit_mask_order() {
        // 全非零、uses 非零 → 无 0x1000。
        let pack = InitPack {
            uses_5c: 3,
            f60: 1,
            f64: 1,
            f68: 1,
            f6c: 1,
            f70: 1,
            f74: 1,
            ..InitPack::default()
        };
        assert_eq!(
            pack.flags_20(),
            INIT_FLAG_2000
                | INIT_FLAG_0800
                | INIT_FLAG_0400
                | INIT_FLAG_0200
                | INIT_FLAG_0080
                | INIT_FLAG_0040
        );
        // uses == 0 → 补 0x1000。
        let pack = InitPack {
            uses_5c: 0,
            ..InitPack::default()
        };
        assert_eq!(pack.flags_20(), INIT_FLAG_1000);
        // 全零包、uses 非零 → 0。
        let pack = InitPack {
            uses_5c: 1,
            ..InitPack::default()
        };
        assert_eq!(pack.flags_20(), 0);
        // 逐位单测（掩码项一一对应）。
        for (bit, set) in [
            (INIT_FLAG_2000, 0usize),
            (INIT_FLAG_0800, 1),
            (INIT_FLAG_0400, 2),
            (INIT_FLAG_0200, 3),
            (INIT_FLAG_0080, 4),
            (INIT_FLAG_0040, 5),
        ] {
            let mut p = InitPack {
                uses_5c: 1,
                ..InitPack::default()
            };
            match set {
                0 => p.f74 = 1,
                1 => p.f70 = 1,
                2 => p.f68 = 1,
                3 => p.f60 = 1,
                4 => p.f6c = 1,
                _ => p.f64 = 1,
            }
            assert_eq!(p.flags_20(), bit);
        }
    }

    #[test]
    fn init_from_type_writes_three_fields_and_cooldown() {
        let pack = InitPack {
            uses_5c: 5,
            life_58: 12.5,
            abil_list_78: vec![0x4131_6e75, 0x4149_7478],
            f60: 1,
            ..InitPack::default()
        };
        let stats = ItemStats {
            cooldown_id: u32::from_be_bytes(*b"Adef"),
            ..ItemStats::default()
        };
        let out = init_from_type(&pack, Some(&stats));
        assert_eq!(out.charges_84, 5);
        assert_eq!(out.life_74, 12.5);
        assert_eq!(out.abil_list_88.len(), 2);
        assert_eq!(out.cooldown_id, u32::from_be_bytes(*b"Adef"));
        assert_eq!(out.flags_20, INIT_FLAG_0200);
        // 查无 → 冷却组键 0。
        let out = init_from_type(&pack, None);
        assert_eq!(out.cooldown_id, 0);
    }

    #[test]
    fn cooldown_id_lookup_by_table() {
        let mut db = ItemDb::new();
        db.insert(ItemStats {
            item_id: 0x7068_6561,
            cooldown_id: 0x4142_4344,
            ..ItemStats::default()
        });
        assert_eq!(item_cooldown_id(&db, 0x7068_6561), 0x4142_4344);
        assert_eq!(item_cooldown_id(&db, 0xdead_beef), 0);
        assert_eq!(item_cooldown_id(&ItemDb::new(), 0x7068_6561), 0);
    }

    #[test]
    fn column_flags_only_powerup_proven() {
        let mut stats = ItemStats::default();
        assert_eq!(column_flags(&stats), 0);
        stats.powerup = true;
        assert_eq!(column_flags(&stats), ITEM_FLAG_POWERUP);
    }
}
