//! M4 科技升级域（E-0328 §5.1 契约；2026-12-03 M2-W 消费，同日续作窗收口）。
//!
//! 字节级事实（`e0328-misc-ui-flow-{static,emu}.txt` §5＋`TECH-1/2`，并引在档
//! E-0256 §七的生产线伪码 `0x6f1da190`/`0x6f1f6440`/`0x6f1fb2d0`）：
//! - `AddPlayerTechResearched(player,techId,levels)` `0x6f1da190`：玩家解析
//!   `FUN_6f1d03d0` 失败即返；`while (remaining > 0 && FUN_6f24d580(techId,3) != 0)`
//!   { `FUN_6f6ad030()` 非 0 才 `FUN_6f23ddd0(techId,0)` 递增已研究等级；
//!   `remaining--` }，收尾 `FUN_6f3599f0()`（UI 刷新——呈现层）；
//! - `SetPlayerTechResearched(player,techId,setToLevel)` `0x6f1f6440`：读当前等级
//!   `cur = 0x6f2486d0(techId,0x10)`，`delta = setToLevel - cur`，`delta > 0` 才
//!   尾调 `Add`——**严格单调递增，不支持降级**；
//! - `GetPlayerTechCount(player,techId,specificOnly)` `0x6f1e4190 → 0x6f2486d0 →
//!   0x6f215f40`：`flags = (specificOnly ? 0 : 8) | 0x10`（`TECH-2` 真字节）——
//!   计数体＝E-0278m 已转录的类型树递归（节点 `[+0x28]`＋依赖表递归；`0x18`
//!   额外走 `dependencyEquivalents` `0x6f3272e0` 第二族并 `flags |= 2`）；
//! - `UnitSetUpgradeProgress(unit,pct)` `0x6f1fb2d0`：单位解析 `FUN_6f1d1550`
//!   失败即返；入口**无符号** `min(pct, 0x64)`（**K-6**，`TECH-1` 真字节：
//!   `(-5,0,42,100,150) → [100,0,42,100,100]`）后传 `0x6f471b90(unit,pct)`——
//!   核内查 `'AUnP'`（`0x41556e50`）升级能力并调 `vt+0x2fc`。
//!
//! **单一真相**：已研究等级的承载是既有注入域
//! `TickExecCore.tech_levels`（`GetPlayerTechResearched` 的读侧同表）——本域不留
//! 第二份等级副本，只在 [`TechResearchedState::add_researched`] 里就地改写。

use std::collections::BTreeMap;

/// 已研究等级表（＝`TickExecCore.tech_levels`：键 `(玩家槽, techId)` → 等级）。
pub type TechLevelTable = BTreeMap<(i32, i32), i32>;

/// `UnitSetUpgradeProgress` 钳位上界（`0x64 = 100`）。
pub const UPGRADE_PROGRESS_CLAMP: i32 = 100;
/// `'AUnP'` 升级能力 fourCC（`0x41556e50`）。
pub const FOURCC_AUNP: u32 = 0x4155_6e50;

/// `UnitSetUpgradeProgress` 无符号 `cmovb` 钳位（**K-6**；`0x6f1fb2d0` 伪码
/// `uVar2 = 100; if (param_2 <u 100) uVar2 = param_2`）。
///
/// 参数以 u32 位型比较：负数（如 `-5 = 0xfffffffb`）在无符号比较中**大于** `100`，
/// 因而钳到 `100`；`0/42/100` 原样；`150` 钳到 `100`。
#[inline]
pub fn clamp_upgrade_progress(pct: i32) -> i32 {
    let v = pct as u32;
    let clamp = UPGRADE_PROGRESS_CLAMP as u32;
    let out = if v < clamp { v } else { clamp };
    out as i32
}

/// `GetPlayerTechCount` 的查询旗标（`TECH-2`）。
#[inline]
pub fn tech_count_flags(specific_only: bool) -> u32 {
    (if specific_only { 0 } else { 8 }) | 0x10
}

/// 科技升级域状态（等级本体在 [`TechLevelTable`]，不在此）。
#[derive(Debug, Clone, Default, PartialEq)]
pub struct TechResearchedState {
    /// 每科技等级上限（`FUN_6f24d580(techId,3)` 的「未满」判定产品面；键=techId）。
    /// 缺项＝无上限——上限查询体未转录、objdb 未集成，宿主显式供给。
    pub max_levels: BTreeMap<i32, i32>,
    /// 升级生效派发记录（`(player, techId, level)`，每递增一级一条）。
    pub researched_events: Vec<(i32, i32, i32)>,
    /// `UnitSetUpgradeProgress` 最近下发值（`FUN_6f471b90(unit, pct)` 的入口实参；
    /// 核内 `'AUnP'` 查找门未转录——记录形承载）。
    pub upgrade_progress: BTreeMap<i32, i32>,
}

impl TechResearchedState {
    /// `AddPlayerTechResearched` 循环核（E-0256 `0x6f1da190` 伪码）：每轮先判
    /// 「未满」（`FUN_6f24d580(techId,3) != 0`），未满则等级 +1 并派发；
    /// `FUN_6f6ad030()` 门体未转录——恒过注记。返实际递增级数。
    pub fn add_researched(
        &mut self,
        levels: &mut TechLevelTable,
        player: i32,
        tech_id: i32,
        mut remaining: i32,
    ) -> i32 {
        let mut gained = 0;
        while remaining > 0 && !self.cap_reached(levels, player, tech_id) {
            let key = (player, tech_id);
            let cur = levels.get(&key).copied().unwrap_or(0);
            levels.insert(key, cur + 1);
            self.researched_events.push((player, tech_id, cur + 1));
            gained += 1;
            remaining -= 1;
        }
        gained
    }

    /// `SetPlayerTechResearched`：`cur`＝`specificOnly` 读法（`0x10`）的当前计数
    /// （可含依赖表等效项——由调用方按同一递归核算得），`delta > 0` 才尾调 `Add`。
    pub fn set_researched(
        &mut self,
        levels: &mut TechLevelTable,
        current_count: i32,
        player: i32,
        tech_id: i32,
        set_to: i32,
    ) -> i32 {
        let delta = set_to - current_count;
        if delta > 0 {
            self.add_researched(levels, player, tech_id, delta)
        } else {
            0
        }
    }

    fn cap_reached(&self, levels: &TechLevelTable, player: i32, tech_id: i32) -> bool {
        match self.max_levels.get(&tech_id) {
            Some(max) => levels.get(&(player, tech_id)).copied().unwrap_or(0) >= *max,
            None => false,
        }
    }

    /// `UnitSetUpgradeProgress`：K-6 无符号钳位后的下发值。
    pub fn set_upgrade_progress(&mut self, unit: i32, pct: i32) -> i32 {
        let v = clamp_upgrade_progress(pct);
        self.upgrade_progress.insert(unit, v);
        v
    }
}
