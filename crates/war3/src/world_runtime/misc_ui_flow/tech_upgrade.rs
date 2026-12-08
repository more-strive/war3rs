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

// ─────────────────────────
// 'AUnP' 施加臂体级（E-0333 增补（HUD-EV6）契约 F4；HUD-W7 消费，
// 2026-12-07——EV5 未决⑥闭合；零桥 listing 对拍＝摘要 §6 站钉）
// ─────────────────────────

/// 施加臂 `FUN_6f471b90`（64 条钉；`ecx=unit`、栈参 pct、ret 4）。
pub const APPLY_ARM_VA: u32 = 0x6f47_1b90;
/// 父 tag `'AInP'`（`0x41496e50`；`FUN_6f3f8090` 常量体 2 条）。
pub const FOURCC_AINP: u32 = 0x4149_6e50;
/// AGILE 类型查询壳 `FUN_6f58c430`（6 条：push 父句柄槽→父常量体→
/// `mov edx,eax`→`mov ecx,'AUnP'`→[`TYPE_NODE_QUERY_VA`]）。
pub const TYPE_QUERY_SHELL_VA: u32 = 0x6f58_c430;
/// 父 tag 常量体 `FUN_6f3f8090`（`mov eax,0x41496e50; ret`）。
pub const PARENT_TAG_GETTER_VA: u32 = 0x6f3f_8090;
/// AGILE 类型节点查询 `FUN_6f0308c0`（E-0239 在档；ecx=own、edx=父）。
pub const TYPE_NODE_QUERY_VA: u32 = 0x6f03_08c0;
/// 类型校验门 `FUN_6f02fbf0`（E-0239 在档；ecx=记录 tag、edx=期望 tag）。
pub const TYPE_CHECK_GATE_VA: u32 = 0x6f02_fbf0;
/// `'PnUA'` 常量体 `FUN_6f57b710`（EV4 在档 21 宿主 get——期望 tag 源）。
pub const PNUA_CONST_BODY_VA: u32 = 0x6f57_b710;
/// FindAbility `FUN_6f46f440`（E-0308 在档；调用形 `('AUnP',0,0,1,1)`、
/// 接收者=unit）。
pub const FIND_ABILITY_VA: u32 = 0x6f46_f440;
/// 查询壳父句柄槽 `[0x6fbea8b4]`。
pub const TYPE_QUERY_HOST_SLOT_VA: u32 = 0x6fbe_a8b4;
/// 记录引用计数字段 `+4`（inc 0x6f471bf1／dec 0x6f471c1c）。
pub const RECORD_REFCOUNT_OFF: usize = 0x4;
/// 记录 tag getter 虚槽 `vt+0x1c`（0x6f471be1）。
pub const RECORD_TAG_VT_SLOT: usize = 0x1c;
/// 施加虚槽 `vt+0x2fc`（0x6f471c0b；e0328 K-6 升格体级）。
pub const RECORD_APPLY_VT_SLOT: usize = 0x2fc;
/// 归零析构虚槽 `vt+0`（0x6f471c25）。
pub const RECORD_DTOR_VT_SLOT: usize = 0;
/// `'AInP'` .text imm 站恰 3（0x6f3f8091/0x6f3fce91/0x6f40d72d）。
pub const AINP_TEXT_SITES: [u32; 3] = [0x6f3f_8091, 0x6f3f_ce91, 0x6f40_d72d];
/// FindAbility 尾四实参（`0,0,1,1`——体 0x6f471bb6..0x6f471bbd 钉）。
pub const FIND_ABILITY_TAIL_ARGS: [u32; 4] = [0, 0, 1, 1];

/// 施加臂出口（决策链面；引用计数语义随出口登记——产品记录无独立计数
/// 字段，inc/dec/dtor 为引擎面观察位）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ApplyArmOutcome {
    /// FindAbility 未命中（0x6f471bd2 je）——零调零引用。
    NoRecord,
    /// 类型门拒（`FUN_6f02fbf0(记录 tag, 'PnUA')`==0，0x6f471bed je）——
    /// 引用未 inc（引擎 inc 在门后）。
    TypeGateReject,
    /// 已施加：引用 +1 → `vt+0x2fc(pct)` → 引用 −1（归零 ⇒ `vt+0` 析构）。
    Applied { refcount_dtor: bool },
}

/// 施加臂决策链（`FUN_6f471b90` 体级转录；FindAbility／tag getter／类型
/// 门／施加四 callee＝named 显式输入——产品侧以 [`TickResearchedState::
/// upgrade_progress`] 记录承载施加结果）。
///
/// 体序（0x6f471bbe..0x6f471c25）：`FindAbility(unit,'AUnP',0,0,1,1)`→
/// 未命中即退→期望 tag=`FUN_6f57b710()`→记录 `vt+0x1c` 实 tag→
/// `FUN_6f02fbf0(实, 期望)` 门→引用 inc→`vt+0x2fc(pct)` 施加→引用 dec
/// （归零 ⇒ `vt+0` 析构）→ret 4。
pub fn upgrade_apply_arm(
    pct: i32,
    find_ability_hit: bool,
    record_tag_matches_pnua: bool,
    apply: &mut dyn FnMut(i32),
) -> ApplyArmOutcome {
    if !find_ability_hit {
        return ApplyArmOutcome::NoRecord;
    }
    if !record_tag_matches_pnua {
        return ApplyArmOutcome::TypeGateReject;
    }
    apply(pct); // vt+0x2fc 施加（引用 inc/dec 包夹＝引擎面语义登记）
    ApplyArmOutcome::Applied {
        // 单引用临时（inc 后唯一使用点）→ dec 归零 ⇒ 析构。
        refcount_dtor: true,
    }
}
