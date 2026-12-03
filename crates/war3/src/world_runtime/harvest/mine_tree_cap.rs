//! 普通金矿占位/扣金/爆矿、树目标对接、SLK 容量装载、`'rlum'` 升级非零门与 `FUN_6f668e40` 四种族表
//! （E-0258 增补一 H3 / H4 纯消费，2026-12-03 PROD-ATK-GATH-W）。
//!
//! 权威依据：`docs/evidence/e0258.md` 增补一 §三/§四（battle R67 A1-EV，静态 40/40
//! sha256 `ef9817c0b3cfd563…` + `uc_emu32` 真字节 Q2=46 组 sha256 `d9f6789bb5198eaf…`）。

use super::possessed_mine::{mine_check_ret, PLAYER_NEUTRAL_PASSIVE};
use crate::world_runtime::attack_tail_slots::hash_4cc;

/// H3/H4 地址锚（E-0258 增补一 §三）。
pub mod mine_tree_va {
    pub const FN_GOLD_MINE_CHECK_HARVESTER: u32 = 0x6f5a_c320;
    pub const FN_GOLD_MINE_TAKE_GOLD: u32 = 0x6f5c_8d80;
    pub const FN_CHECK_TREE_TARGET: u32 = 0x6f3e_1ec0;
    pub const FN_DESTRUCTABLE_CAST: u32 = 0x6f1d_3600;
    pub const FN_UNIT_RACE_LOOKUP: u32 = 0x6f66_8e40;
    pub const UNIT_BALANCE_TABLE_BASE: u32 = 0x6fbe_c48c;
    pub const FN_HARVEST_LOAD_DATA: u32 = 0x6f3f_de40;
    pub const FN_HARVEST_LUMBER_LOAD_DATA: u32 = 0x6f3f_df00;
    pub const FN_ADD_GOLD_CAP_VT338: u32 = 0x6f3d_e190;
    pub const FN_ADD_LUMBER_CAP_VT33C: u32 = 0x6f3d_e1c0;
    pub const FN_UPGRADE_RLUM_LUMBER: u32 = 0x6f69_8dd0;
    pub const FN_UPGRADE_RLUM_GOLD: u32 = 0x6f69_8f90;
    /// `self+0x20 bit30 (0x40000000)` 全局唯一写位点（后摇等待锁 + 挂 `0xd01bd`）。
    pub const VA_BACKSWING_LOCK_WRITE: u32 = 0x6f3e_dd14;
    pub const FN_BACKSWING_LOCK_HOST: u32 = 0x6f3e_dc40;
    /// `FUN_6f675070(5)` 任务/动画归位（`'tskA' = 0x74736b41` → 派发 `0xd0162` 附参 5）。
    pub const FN_TASK_RESET_6F675070: u32 = 0x6f67_5070;
    pub const FOURCC_TSKA: u32 = 0x7473_6b41;
}

/// 树目标特征位 `TARGET_TREE`（`CDestructable::vt+0x114() & 0x40`）。
pub const TARGET_TREE_BIT: u32 = 0x40;
/// 树无木/已倒标志位（`[CDestructable+0x20] & 0x40` → `0x2e`）。
pub const TREE_NO_LUMBER_BIT: u32 = 0x40;

// ===== H3：普通金矿 check_harvester / take_gold 与树目标校验 =====

/// 普通金矿状态（`CAbilityGoldMine` / `'Agld'`）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GoldMineState {
    /// 剩余金量 `[+0x6c]`。
    pub gold_remaining: u32,
    /// 当前占有玩家槽 `[agld+0xac]`（默认 `0x0f = PLAYER_NEUTRAL_PASSIVE`，允许任意玩家）。
    pub occupier_slot_ac: i32,
    /// 建造中标志（`[mine+0x5c] & 0x2000000 != 0` → `0x31`）。
    pub under_construction: bool,
    /// 静音计数（`[agld+0x3c] > 0` → `0xdd`）。
    pub silenced_count_3c: u32,
    /// 覆盖矿指针 `[+0xcc/+0xd0]`（闹鬼/缠绕矿存在时先转发其 `'Agmb'::vt+0x2f4`）。
    pub possessing_mine: Option<u32>,
    /// 矿是否已归零爆矿（`vt+0x124(0.0f)`）。
    pub killed: bool,
}

impl Default for GoldMineState {
    fn default() -> Self {
        Self {
            gold_remaining: 12_500,
            occupier_slot_ac: PLAYER_NEUTRAL_PASSIVE,
            under_construction: false,
            silenced_count_3c: 0,
            possessing_mine: None,
            killed: false,
        }
    }
}

/// `GoldMine::TakeGold (0x6f5c8d80)` 返回结果。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TakeGoldOutcome {
    pub taken: u32,
    pub remaining: u32,
    pub mine_killed: bool,
}

impl GoldMineState {
    /// `CAbilityGoldMine::vt+0x2f4 (0x6f5ac320)` 采工准入校验：
    /// 1. 若覆盖矿指针 `[+0xcc/+0xd0]` 有效 → 先转发覆盖矿 `'Agmb'::vt+0x2f4`；
    /// 2. 建造中 `[mine+0x5c] & 0x2000000` → `0x31`；
    /// 3. 静音 `[agld+0x3c] > 0` → `0xdd`；
    /// 4. 占有槽 `== 0x0f`（中立被动）或采工归属 `== 0x0f` → `0`；
    /// 5. 同 owner 或双向互盟（`0x6f1cce70(a,b) && 0x6f1cce70(b,a)`）→ `0`；否则 `0x2b`。
    pub fn check_harvester_6f5ac320(
        &self,
        harvester_owner: i32,
        is_ally: impl Fn(i32, i32) -> bool,
        forward_possessing: impl Fn(u32) -> u32,
    ) -> u32 {
        if let Some(poss_id) = self.possessing_mine {
            return forward_possessing(poss_id);
        }
        if self.under_construction {
            return mine_check_ret::UNDER_CONSTRUCTION;
        }
        if self.silenced_count_3c > 0 {
            return mine_check_ret::REJECT;
        }
        if self.occupier_slot_ac == PLAYER_NEUTRAL_PASSIVE
            || harvester_owner == PLAYER_NEUTRAL_PASSIVE
        {
            return mine_check_ret::OK;
        }
        if self.occupier_slot_ac == harvester_owner
            || (is_ally(self.occupier_slot_ac, harvester_owner)
                && is_ally(harvester_owner, self.occupier_slot_ac))
        {
            return mine_check_ret::OK;
        }
        mine_check_ret::NOT_OWNER_OR_ALLY
    }

    /// `GoldMine::TakeGold (0x6f5c8d80)`：严格钳位 `taken = min(request, gold_remaining)`，
    /// 扣减并在归零时调用 `vt+0x124(0.0f)` 爆矿。
    pub fn take_gold_6f5c8d80(&mut self, request: u32) -> TakeGoldOutcome {
        let taken = request.min(self.gold_remaining);
        self.gold_remaining -= taken;
        let mine_killed = if self.gold_remaining == 0 {
            self.killed = true;
            true
        } else {
            false
        };
        TakeGoldOutcome {
            taken,
            remaining: self.gold_remaining,
            mine_killed,
        }
    }
}

/// 树实体目标读面（`CDestructable` 对接 `war3map.doo` + `SLK.HP * doo.lifePct / 100`）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct DestructableTreeFace {
    /// `vt+0x114()` 目标位掩码（须含 [`TARGET_TREE_BIT`] `0x40`）。
    pub target_bits_114: u32,
    /// `vt+0x13c()` 死亡/已倒标志（`!= 0` → `0xdd`）。
    pub is_dead_13c: bool,
    /// `[destructable+0x20]` 标志字（bit `0x40` 置位表示无木 → `0x2e`）。
    pub flags_20: u32,
    /// `0x6f654a10` 目标掩码过滤返值（`0` 表示通过）。
    pub filter_ret: u32,
}

/// `Harvest::CheckTreeTarget (0x6f3e1ec0)` 校验链：
/// - 缺 `TARGET_TREE (0x40)` → `0xdd`；
/// - 已倒 `vt+0x13c != 0` → `0xdd`；
/// - 掩码过滤 `0x6f654a10 != 0` → 透传拒码；
/// - 无木位 `[+0x20] & 0x40 != 0` → `0x2e`；
/// - 否则 `0`。
pub fn check_tree_target_6f3e1ec0(tree: &DestructableTreeFace) -> u32 {
    if (tree.target_bits_114 & TARGET_TREE_BIT) == 0 {
        return mine_check_ret::REJECT;
    }
    if tree.is_dead_13c {
        return mine_check_ret::REJECT;
    }
    if tree.filter_ret != 0 {
        return tree.filter_ret;
    }
    if (tree.flags_20 & TREE_NO_LUMBER_BIT) != 0 {
        return mine_check_ret::TREE_NO_LUMBER;
    }
    mine_check_ret::OK
}

// ===== H4：SLK 容量装载、'rlum' 升级非零门与 FUN_6f668e40 四种族表 =====

/// 采集能力 SLK 数据字段（`0x6f3fde40` / `0x6f3fdf00` / `0x6f57fb10` 装载面）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct HarvestSlkData {
    /// `DataA` → `[+0x1d8]`（砍树单次伤害/小精灵采木单跳量）。
    pub data_a_tree_dmg: i32,
    /// `DataB` → `[+0x198]`（载木上限）。
    pub data_b_lumber_cap: i32,
    /// `DataC` → `[+0x194]`（载金上限）。
    pub data_c_gold_cap: i32,
    /// `Area` → `[+0x18c]`（寻树/采集搜索半径）。
    pub area_18c: f32,
    /// `Dur` → `[+0x1d4]`（砍伐/采集周期秒）。
    pub dur_1d4: f32,
    /// `Rng`（小精灵采集施放距离）。
    pub rng: f32,
}

/// `CAbilityHarvest::AddGoldCap (0x6f3de190, vt+0x338)`（`'rlum'` 金升级 `0x6f698f90` 下游）：
/// 严格守非零门 `if *gold_cap != 0 { *gold_cap += delta }`，防止纯伐木单位被误加采金槽。
pub fn add_gold_cap_6f3de190(gold_cap: &mut i32, delta: i32) -> bool {
    if *gold_cap == 0 {
        return false;
    }
    *gold_cap += delta;
    true
}

/// `CAbilityHarvest::AddLumberCap (0x6f3de1c0, vt+0x33c)`（`'rlum'`/`'Rhlh'` 木升级 `0x6f698dd0` 下游）：
/// 严格守非零门 `if *lumber_cap != 0 { *lumber_cap += delta }`，防止纯采金单位被误加采木槽。
pub fn add_lumber_cap_6f3de1c0(lumber_cap: &mut i32, delta: i32) -> bool {
    if *lumber_cap == 0 {
        return false;
    }
    *lumber_cap += delta;
    true
}

/// `FUN_6f668e40` 单位种族枚举常量（`[rec+0x1c0]`，E-0258 未决⑥定谳）。
pub mod unit_race {
    pub const UNKNOWN: u32 = 0;
    pub const HUMAN: u32 = 1;
    pub const ORC: u32 = 2;
    pub const UNDEAD: u32 = 3;
    pub const NIGHT_ELF: u32 = 4;
}

/// `FUN_6f668e40` 单位平衡哈希表种族查询模型（`[0x6fbec48c]`，复用 `HASHKEY_4CC::Hash 0x6f17a710`）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UnitRaceTable {
    buckets: Vec<Vec<(u32, u32, u32)>>,
}

impl Default for UnitRaceTable {
    fn default() -> Self {
        Self::new(16)
    }
}

impl UnitRaceTable {
    pub fn new(bucket_count: usize) -> Self {
        assert!(bucket_count.is_power_of_two());
        Self {
            buckets: vec![Vec::new(); bucket_count],
        }
    }

    /// 预置原版四族标准采集与基础单位条目（对齐 `uc_emu32` Q2_B1 5 组向量）。
    pub fn with_standard_workers() -> Self {
        let mut t = Self::new(16);
        for (k, r) in [
            (*b"hpea", unit_race::HUMAN),
            (*b"hfoo", unit_race::HUMAN),
            (*b"opeo", unit_race::ORC),
            (*b"ogru", unit_race::ORC),
            (*b"uaco", unit_race::UNDEAD),
            (*b"ugho", unit_race::UNDEAD),
            (*b"ewsp", unit_race::NIGHT_ELF),
            (*b"earc", unit_race::NIGHT_ELF),
        ] {
            t.insert(u32::from_be_bytes(k), r);
        }
        t
    }

    pub fn insert(&mut self, type_id: u32, race: u32) {
        let h = hash_4cc(type_id);
        let mask = self.buckets.len() - 1;
        let b = &mut self.buckets[(h as usize) & mask];
        if let Some(entry) = b.iter_mut().find(|e| e.0 == h && e.1 == type_id) {
            entry.2 = race;
        } else {
            b.push((h, type_id, race));
        }
    }

    /// `FUN_6f668e40(type_id)`：命中返种族枚举 `1..=4`，未命中返 `0`。
    pub fn lookup_6f668e40(&self, type_id: u32) -> u32 {
        let h = hash_4cc(type_id);
        let mask = self.buckets.len() - 1;
        self.buckets[(h as usize) & mask]
            .iter()
            .find(|e| e.0 == h && e.1 == type_id)
            .map(|e| e.2)
            .unwrap_or(unit_race::UNKNOWN)
    }
}
