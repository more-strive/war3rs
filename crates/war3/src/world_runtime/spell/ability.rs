//! S1/S2：`CAbility` 基类布局、`FindAbility` 七硬编码槽＋链表、增删与等级/永久/
//! 玩家禁用门（E-0310 Q1；2026-12-02 S2-W 写码窗，纯消费零新取证）。
//!
//! 证据（`docs/evidence/e0310.md` Q1 + `evidence/summaries/e0310-spell-emu.txt` §2/§3）：
//! - `+0x20` 标志（`0x8` 移除中防重入、`0x20` 物品/隐藏源位）、`+0x30` 施法者、
//!   `+0x34` fourCC、`+0x38` 永久引用计数、`+0x3c/+0x40/+0x44` 三重禁用计数、
//!   `+0x4c` targs、`+0x50` 0-based 等级、`+0x54` def 指针；
//! - `Unit_FindAbility@0x6f46f440`：7 硬编码槽（'AInv'→+0x1f8、'AHer'→+0x1f0、
//!   'Aatk'→+0x1e8、'Amov'→+0x1ec、6 建造→+0x1f4）零遍历，其余走
//!   `[unit+0x1dc/+0x1e0]` 单链表按 `[+0x20]&0x20` 过滤并比对 fourCC；
//! - `GetUnitAbilityLevel@0x6f1e5ef0` 返 `[+0x50]+1`（null→0）；
//!   `SetUnitAbilityLevel@0x6f1f7140` clamp `[1,max]` 并刷新 `[+0x4c]`；
//!   `IncUnitAbilityLevel@0x6f1e7340` 原版 `max+1` 越界（0-based 与 1-based max 直接
//!   比较——真字节 3/3 实锤）；`DecUnitAbilityLevel@0x6f1df1b0` 最低 0-based 0；
//!   `UnitMakeAbilityPermanent@0x6f1fafa0` `+0x38` 引用计数（真字节 3/3）；
//! - `Player_IsAbilAvail@0x6f2097e0` 未登记默认可用=1，`SetAvail@0x6f229900` 置/清 bit0。

use std::collections::BTreeMap;

use super::data::{fourcc, AbilityDefData};

/// `+0x20` 标志：施法活跃。
pub const ABIL_FLAG_ACTIVE: u32 = 0x1;
/// `+0x20` 标志：正在移除中（防重入）。
pub const ABIL_FLAG_REMOVING: u32 = 0x8;
/// `+0x20` 标志：物品/隐藏源位（链表 FindAbility 过滤）。
pub const ABIL_FLAG_HIDDEN_SRC: u32 = 0x20;
/// `+0x20` 标志：跳过链表插入。
pub const ABIL_FLAG_NO_INSERT: u32 = 0x40;
/// `+0x20` 标志：冷却中（bit9）。
pub const ABIL_FLAG_ON_COOLDOWN: u32 = 0x200;
/// `+0x20` 标志：冷却免疫/旁路（bit31）。
pub const ABIL_FLAG_CD_IMMUNE: u32 = 0x8000_0000;

/// `CAbility` 基类字段布局（Rust 承载；偏移名即引擎偏移）。
#[derive(Debug, Clone, PartialEq)]
pub struct CAbility {
    /// +0x20 标志位。
    pub flags_20: u32,
    /// +0x24/+0x28 链表后继（产品＝list 索引，`None` 表尾）。
    pub next: Option<usize>,
    /// +0x30 施法者句柄（引擎＝`CUnit*`；空时经 `0x6f038ae0` 解析）。
    pub caster_30: i32,
    /// +0x34 实例 fourCC。
    pub id_34: u32,
    /// +0x38 永久引用计数（`UnitMakeAbilityPermanent`）。
    pub perm_38: i32,
    /// +0x3c 禁用计数 1（`CanIssue`→`0xb9`、`PreCheck`→`0xdd`）。
    pub disable_3c: i32,
    /// +0x40 隐藏计数（`CanIssue`→`0xdd`）。
    pub disable_40: i32,
    /// +0x44 沉默/眩晕计数（`CanIssue`/`PreCheck`→`0xb9`）。
    pub disable_44: i32,
    /// +0x4c targs 目标类型位掩码（升降级时刷新）。
    pub targs_4c: u32,
    /// +0x50 0-based 等级（`GetUnitAbilityLevel` 返 +1）。
    pub level_50: i32,
    /// +0x54 def 数据（引擎＝`CAbilityDefData*`；产品内联承载，空＝未装载）。
    pub def: Option<AbilityDefData>,
}

impl CAbility {
    /// 由 fourCC 与 def 构造（等级 0-based 0、targs 取 lv0）。
    pub fn new(id: u32, def: Option<AbilityDefData>) -> Self {
        let targs = def.as_ref().map(|d| d.targs(0)).unwrap_or(0);
        CAbility {
            flags_20: 0,
            next: None,
            caster_30: 0,
            id_34: id,
            perm_38: 0,
            disable_3c: 0,
            disable_40: 0,
            disable_44: 0,
            targs_4c: targs,
            level_50: 0,
            def,
        }
    }

    /// 按当前 0-based 等级刷新 `[+0x4c]` targs（`0x6f3fa750`）。
    fn refresh_targs(&mut self) {
        if let Some(d) = self.def.as_ref() {
            self.targs_4c = d.targs(self.level_50);
        }
    }
}

/// `Unit_FindAbility` 七硬编码槽的类别（6 建造 fourCC 共用一个槽）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum FastSlot {
    AInv,
    AHer,
    Aatk,
    Amov,
    ABuild,
}

/// fourCC→硬编码加速槽（零链表遍历）。
pub fn fast_slot_of(id: u32) -> Option<FastSlot> {
    match id {
        x if x == fourcc("AInv") => Some(FastSlot::AInv),
        x if x == fourcc("AHer") => Some(FastSlot::AHer),
        x if x == fourcc("Aatk") => Some(FastSlot::Aatk),
        x if x == fourcc("Amov") => Some(FastSlot::Amov),
        _ if matches!(
            id,
            a if [
                fourcc("ANbu"),
                fourcc("AHbu"),
                fourcc("AEbu"),
                fourcc("AGbu"),
                fourcc("AObu"),
                fourcc("AUbu"),
            ]
            .contains(&a)
        ) =>
        {
            Some(FastSlot::ABuild)
        }
        _ => None,
    }
}

/// 单位能力容器＝7 硬编码槽＋单链表（头插 `[unit+0x1dc]`）。
#[derive(Debug, Clone, Default)]
pub struct UnitAbilities {
    /// 硬编码槽（值＝链表下标）。
    pub slots: BTreeMap<FastSlot, usize>,
    /// 能力链表（头＝index 0；`next` 指后继）。
    pub list: Vec<CAbility>,
}

impl UnitAbilities {
    /// `Unit_FindAbility(id, …, include_hidden=…)`：硬编码槽零遍历，其余链表按
    /// `[+0x20]&0x20` 过滤并比对 fourCC（首个匹配）。
    pub fn find(&self, id: u32) -> Option<usize> {
        if let Some(slot) = fast_slot_of(id) {
            if let Some(&idx) = self.slots.get(&slot) {
                if self.list.get(idx).is_some_and(|a| a.id_34 == id) {
                    return Some(idx);
                }
            }
        }
        let mut cur = 0usize;
        while let Some(a) = self.list.get(cur) {
            if a.flags_20 & ABIL_FLAG_HIDDEN_SRC == 0 && a.id_34 == id {
                return Some(cur);
            }
            match a.next {
                Some(n) => cur = n,
                None => break,
            }
        }
        None
    }

    /// `Unit_AddAbility_core@0x6f454eb0` 头插（含硬编码槽登记）；返回新下标。
    pub fn insert_head(&mut self, abil: CAbility) -> usize {
        let id = abil.id_34;
        let had_old_head = !self.list.is_empty();
        let mut a = abil;
        // 旧头插入后位于 1；先写 0 再统一 +1（含本元素）即得其新下标。
        a.next = if had_old_head { Some(0) } else { None };
        self.list.insert(0, a);
        // 下标整体右移：修正**全部**链表 next（含新头，否则自环）与槽索引。
        for elem in &mut self.list {
            if let Some(n) = elem.next.as_mut() {
                *n += 1;
            }
        }
        for idx in self.slots.values_mut() {
            *idx += 1;
        }
        if let Some(slot) = fast_slot_of(id) {
            self.slots.insert(slot, 0);
        }
        0
    }

    /// `Unit_RemoveAbility_core@0x6f471160`：置 `+0x20|=8`、摘链（产品＝从 list 移除
    /// 并重排下标与槽）、返是否命中。
    pub fn remove(&mut self, id: u32) -> bool {
        let Some(idx) = self.find(id) else {
            return false;
        };
        self.list[idx].flags_20 |= ABIL_FLAG_REMOVING;
        self.list.remove(idx);
        for a in &mut self.list {
            if let Some(n) = a.next.as_mut() {
                if *n > idx {
                    *n -= 1;
                }
            }
        }
        let mut drop_slot = None;
        for (slot, v) in self.slots.iter_mut() {
            if *v > idx {
                *v -= 1;
            } else if *v == idx {
                drop_slot = Some(*slot);
            }
        }
        if let Some(slot) = drop_slot {
            self.slots.remove(&slot);
        }
        true
    }
}

/// `GetUnitAbilityLevel@0x6f1e5ef0`（null ability→0；否则 `[+0x50]+1`）。
pub fn get_level(abil: Option<&CAbility>) -> i32 {
    match abil {
        Some(a) => a.level_50 + 1,
        None => 0,
    }
}

/// `SetUnitAbilityLevel@0x6f1f7140`：target 1-based clamp `[1, max]`，刷新 targs，
/// 返回新 1-based 等级。
pub fn set_level(abil: &mut CAbility, target_1based: i32) -> i32 {
    let max = abil.def.as_ref().map(|d| d.max_level()).unwrap_or(1);
    let clamped = target_1based.clamp(1, max);
    abil.level_50 = clamped - 1;
    abil.refresh_targs();
    clamped
}

/// `IncUnitAbilityLevel@0x6f1e7340` 原版 `max+1` 越界特性：把 0-based `[+0x50]`
/// 与 1-based `GetMaxLevel` 直接比较（`cmp esi,eax; jge`），故 lv max 可升到 max+1。
pub fn inc_level(abil: &mut CAbility) -> i32 {
    let max = abil.def.as_ref().map(|d| d.max_level()).unwrap_or(1);
    if abil.level_50 < max {
        abil.level_50 += 1;
    }
    abil.refresh_targs();
    abil.level_50 + 1
}

/// `DecUnitAbilityLevel@0x6f1df1b0`：仅 `[+0x50]>0` 时减，最低保持 0-based 0。
pub fn dec_level(abil: &mut CAbility) -> i32 {
    if abil.level_50 > 0 {
        abil.level_50 -= 1;
    }
    abil.refresh_targs();
    abil.level_50 + 1
}

/// `UnitMakeAbilityPermanent@0x6f1fafa0`：`perm!=0 → ++`、`perm==0 → --`（`+0x38`），
/// 命中返 1（未命中 0）。
pub fn make_permanent(abil: Option<&mut CAbility>, perm: bool) -> i32 {
    match abil {
        Some(a) => {
            if perm {
                a.perm_38 += 1;
            } else {
                a.perm_38 -= 1;
            }
            1
        }
        None => 0,
    }
}

/// `Player_SetAbilAvail@0x6f1f6000` / `Player_IsAbilAvail@0x6f2097e0`：
/// per-(player, abil) 可用表，未登记默认 1。
#[derive(Debug, Clone, Default)]
pub struct PlayerAbilityAvailability {
    table: BTreeMap<(i32, u32), bool>,
}

impl PlayerAbilityAvailability {
    pub fn is_available(&self, player: i32, abil: u32) -> bool {
        self.table.get(&(player, abil)).copied().unwrap_or(true)
    }
    pub fn set_available(&mut self, player: i32, abil: u32, available: bool) {
        self.table.insert((player, abil), available);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::world_runtime::spell::data::LevelRecord;

    fn three_level_def() -> AbilityDefData {
        AbilityDefData {
            valid: true,
            code: fourcc("AHbz"),
            alias: fourcc("AHbz"),
            levels: 3,
            records: [(0x11, 75), (0x33, 90), (0x77, 110)]
                .into_iter()
                .map(|(targs, cost)| LevelRecord {
                    targs,
                    cost,
                    ..Default::default()
                })
                .collect(),
        }
    }

    #[test]
    fn get_set_inc_dec_and_permanent() {
        let mut a = CAbility::new(fourcc("AHbz"), Some(three_level_def()));
        assert_eq!(get_level(None), 0);
        assert_eq!(get_level(Some(&a)), 1);
        a.level_50 = 2;
        assert_eq!(get_level(Some(&a)), 3);
        assert_eq!(set_level(&mut a, 9), 3);
        assert_eq!(a.targs_4c, 0x77);
        assert_eq!(set_level(&mut a, 0), 1);
        assert_eq!(a.targs_4c, 0x11);
        assert_eq!(set_level(&mut a, 2), 2);
        assert_eq!(a.targs_4c, 0x33);
        // Inc max+1 quirk: 0-based 1 → 2（返 3）→ 3（返 4）→ 停（返 4）。
        a.level_50 = 1;
        assert_eq!(inc_level(&mut a), 3);
        assert_eq!(inc_level(&mut a), 4);
        assert_eq!(inc_level(&mut a), 4);
        assert_eq!(dec_level(&mut a), 3);
        assert_eq!(dec_level(&mut a), 2);
        assert_eq!(dec_level(&mut a), 1);
        assert_eq!(make_permanent(Some(&mut a), true), 1);
        assert_eq!(a.perm_38, 1);
        assert_eq!(make_permanent(Some(&mut a), true), 1);
        assert_eq!(a.perm_38, 2);
        assert_eq!(make_permanent(Some(&mut a), false), 1);
        assert_eq!(a.perm_38, 1);
    }

    #[test]
    fn find_fast_slots_and_chain() {
        let mut u = UnitAbilities::default();
        u.insert_head(CAbility::new(fourcc("AHbz"), None));
        u.insert_head(CAbility::new(fourcc("AInv"), None));
        assert_eq!(u.find(fourcc("AInv")), Some(0));
        assert_eq!(u.find(fourcc("AHbz")), Some(1));
        assert_eq!(u.find(fourcc("Anone")), None);
        assert!(u.remove(fourcc("AInv")));
        assert_eq!(u.find(fourcc("AInv")), None);
        assert_eq!(u.find(fourcc("AHbz")), Some(0));
    }

    #[test]
    fn availability_default_one() {
        let mut avail = PlayerAbilityAvailability::default();
        assert!(avail.is_available(0, fourcc("AHbz")));
        avail.set_available(0, fourcc("AHbz"), false);
        assert!(!avail.is_available(0, fourcc("AHbz")));
        assert!(avail.is_available(1, fourcc("AHbz")));
        avail.set_available(0, fourcc("AHbz"), true);
        assert!(avail.is_available(0, fourcc("AHbz")));
    }
}
