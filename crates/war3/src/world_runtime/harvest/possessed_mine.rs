//! UD 侍僧闹鬼金矿（`'Aaha'` + `'Abgm'`）与 NE 小精灵缠绕金矿/采木（`'Awha'` + `'Aegm'`）
//! （E-0258 增补一 H1 / H2 纯消费，2026-12-03 PROD-ATK-GATH-W）。
//!
//! 权威依据：`docs/evidence/e0258.md` 增补一（battle R67 A1-EV，静态 40/40
//! sha256 `ef9817c0b3cfd563…` + `uc_emu32` 真字节 Q2=46 组 sha256 `d9f6789bb5198eaf…`）。

use crate::world_runtime::economy::{Economy, LedgerNote};
use crate::world_runtime::softfloat::{int_to_f32, soft_div};

/// H1/H2 地址与常量锚（E-0258 增补一 §一..§三）。
pub mod possessed_va {
    pub const FN_AAHA_CHECK_TARGET: u32 = 0x6f3d_f040;
    pub const FN_AAHA_ON_ARRIVED: u32 = 0x6f41_a7c0;
    pub const FN_AAHA_ON_ENTER_MINE: u32 = 0x6f41_aa50;
    pub const FN_ABGM_CAN_HARVEST: u32 = 0x6f4a_0440;
    pub const FN_ABGM_BASE_NO_SILENCE: u32 = 0x6f5a_c4c0;
    pub const FN_ABGM_LOAD_DATA: u32 = 0x6f4b_c6b0;
    pub const FN_ABGM_ADD_ACOLYTE: u32 = 0x6f49_c1d0;
    pub const FN_ABGM_REMOVE_ACOLYTE: u32 = 0x6f4c_b4e0;
    pub const FN_ABGM_IS_FULL: u32 = 0x6f4c_c0e0;
    pub const FN_POSSESSED_SET_RATE: u32 = 0x6f4c_be90;
    pub const FN_POSSESSED_ARM_TIMER: u32 = 0x6f4c_bf00;
    pub const FN_POSSESSED_STOP_TIMER: u32 = 0x6f4a_4380;
    pub const FN_POSSESSED_GOLD_TICK: u32 = 0x6f4d_22f0;
    pub const FN_POSSESSED_MINE_DEATH: u32 = 0x6f4a_b0b0;
    pub const FN_ABGM_UNSUMMON_EJECT: u32 = 0x6f49_d090;
    pub const FN_ABGM_COLLAPSE_UNSUMMON: u32 = 0x6f59_26e0;
    pub const FN_AEGM_CAN_HARVEST: u32 = 0x6f52_8100;
    pub const FN_AWHA_LUMBER_TICK: u32 = 0x6f59_2140;
    pub const FN_AWHA_LOAD_DATA: u32 = 0x6f57_fb10;
}

/// 采集与金矿 12 类 RTTI 完整谱系表（类标签, vtable VA, 4CC/职责；增补一 §一）。
pub const HARVEST_GOLDMINE_RTTI: [(&str, u32, &str); 12] = [
    ("CAbilityGoldMineBase", 0x6f9c_2ed0, "'Agmb' 金矿公共基类"),
    ("CAbilityGoldMine", 0x6fa3_2090, "'Agld' 普通中立金矿"),
    (
        "CAbilityPossessedGoldMine",
        0x6f9c_3250,
        "闹鬼/缠绕金矿公共基类",
    ),
    (
        "CAbilityBlightedGoldMine",
        0x6f9c_3564,
        "'Abgm' UD 闹鬼金矿 5 槽环",
    ),
    ("AcolyteRingSlot", 0x6f9c_31dc, "闹鬼金矿环槽记录"),
    (
        "CAbilityEntangledGoldMine",
        0x6f9f_7b8c,
        "'Aegm' NE 缠绕金矿",
    ),
    ("CAbilityAcolyteHarvest", 0x6f99_65d0, "'Aaha' UD 侍僧采金"),
    (
        "CAbilityWispHarvest",
        0x6fa1_2fdc,
        "'Awha' NE 小精灵采木/缠绕矿",
    ),
    ("CAbilityHarvestBase", 0x6f99_d580, "传统采集基类"),
    ("CAbilityHarvestReturn", 0x6f99_d8d8, "传统采集返城"),
    ("CAbilityHarvestLumber", 0x6f99_dc30, "传统伐木"),
    ("CAbilityHarvest", 0x6f99_df88, "传统采金伐木"),
];

/// 金矿公共基类 4CC `'Agmb'`（增补一未决④勘正：非采方，属矿侧基类）。
pub const FOURCC_AGMB: u32 = 0x4167_6d62;
/// 普通金矿 4CC `'Agld'`。
pub const FOURCC_AGLD: u32 = 0x4167_6c64;
/// UD 闹鬼金矿 4CC `'Abgm'`。
pub const FOURCC_ABGM: u32 = 0x4162_676d;
/// NE 缠绕金矿 4CC `'Aegm'`。
pub const FOURCC_AEGM: u32 = 0x4165_676d;
/// UD 侍僧采金 4CC `'Aaha'`。
pub const FOURCC_AAHA: u32 = 0x4161_6861;
/// NE 小精灵采木/采缠绕金矿 4CC `'Awha'`。
pub const FOURCC_AWHA: u32 = 0x4177_6861;
/// 反召唤 buff 4CC `'Buns'`。
pub const FOURCC_BUNS: u32 = 0x4275_6e73;
/// 反召唤技能 4CC `'Auns'`。
pub const FOURCC_AUNS: u32 = 0x4175_6e73;
/// NE 小精灵单位类型 4CC `'ewsp'`。
pub const FOURCC_EWSP: u32 = 0x6577_7370;

/// 中立敌对玩家槽（`0x0d = 13`）。
pub const PLAYER_NEUTRAL_HOSTILE: i32 = 0x0d;
/// 中立被动玩家槽（`0x0f = 15`，E-0258 未决②定谳）。
pub const PLAYER_NEUTRAL_PASSIVE: i32 = 0x0f;

/// 闹鬼/缠绕矿最大槽数硬钳（`min(DataA, 8)`，UD 默认 5）。
pub const POSSESSED_MAX_SLOTS_CLAMP: u32 = 8;
/// `SetRate (0x6f4cbe90)` 零速率停表阈值（`0x3727c5ac = 1e-5f`）。
pub const SETRATE_ZERO_EPS: f32 = f32::from_bits(0x3727_c5ac);
/// 低矿告警事件码 `0xdf`（跨过 `Misc/LowGoldAmount` 时触发）。
pub const ALERT_LOW_GOLD_0XDF: u32 = 0xdf;
/// 矿尽告警事件码 `0xde`。
pub const ALERT_DEPLETED_0XDE: u32 = 0xde;

/// 采集/矿侧校验返回码表（E-0258 增补一真字节对拍）。
pub mod mine_check_ret {
    pub const OK: u32 = 0;
    /// `Aegm`: 采方非暗夜精灵（`race != 4`）。
    pub const NOT_NIGHT_ELF: u32 = 0x21;
    /// `Abgm`: 采方非不死族（`race != 3`）。
    pub const NOT_UNDEAD: u32 = 0x22;
    /// `Aegm`: 暗夜族但非 `'ewsp'` 小精灵。
    pub const NOT_WISP: u32 = 0x23;
    /// `Aaha`: 目标无 `'Abgm'`（非闹鬼金矿）。
    pub const NOT_HAUNTED_MINE: u32 = 0x28;
    /// `Aaha`: 闹鬼金矿 5 槽已满（`IsFull != 0`）。
    pub const MINE_FULL: u32 = 0x2a;
    /// 非同属 owner / 非双向互盟。
    pub const NOT_OWNER_OR_ALLY: u32 = 0x2b;
    /// 树无木材位（`[destructable+0x20] & 0x40 != 0`）。
    pub const TREE_NO_LUMBER: u32 = 0x2e;
    /// 普通金矿建造中（`[mine+0x5c] & 0x2000000 != 0`）。
    pub const UNDER_CONSTRUCTION: u32 = 0x31;
    /// 闹鬼金矿正处于 `'Buns'` 反召唤状态。
    pub const UNSUMMONING: u32 = 0xa1;
    /// 侍僧已在采集同一闹鬼金矿（`[+0x20] & 0x80` 且目标一致）。
    pub const ALREADY_HARVESTING: u32 = 0xb0;
    /// 通用拒绝（非活单位 / 普通金矿静音 / 非树 / 已倒树）。
    pub const REJECT: u32 = 0xdd;
}

/// 附着矿类型（UD 闹鬼矿 `'Abgm'` vs NE 缠绕矿 `'Aegm'`）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PossessedMineKind {
    /// UD 闹鬼金矿（`'Abgm'`，耗尽施加 `'Buns'/'Auns'` 反召唤自毁）。
    Blighted,
    /// NE 缠绕金矿（`'Aegm'`，共用基类周期直入账）。
    Entangled,
}

/// 底层被覆盖隐藏的普通金矿（`[+0x84/+0x88]` 关联 `'Agld'`）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct UnderlyingGoldMine {
    pub unit_id: u32,
    pub gold_remaining: u32,
    pub hidden: bool,
    pub killed: bool,
}

/// `PossessedMine::SetRate (0x6f4cbe90)` 返回态。
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum SetRateOutcome {
    /// `[mine+0x6c] == 0` 矿已空：早退无操作（不停表也不重臂）。
    DepletedNoop,
    /// `|ratio| <= 1e-5`（0 采工）：调用 `0x6f4a4380` 停表。
    Stopped,
    /// `effective_interval = soft_div(base_interval_s, ratio)` 并经 `0xd01c5` 重臂 `0xd01c4`。
    Armed { effective_interval_s: f32 },
}

/// `PossessedMine::OnGoldTick (0x6f4d22f0, 0xd01c4)` 报告。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PossessedGoldTickReport {
    pub skipped_neutral: bool,
    pub credited_gold: u32,
    pub gold_remaining: u32,
    pub rearmed: bool,
    pub stopped_timer: bool,
    pub low_gold_alert_0xdf: bool,
    pub depleted_alert_0xde: bool,
    pub collapsed: bool,
    /// 闹鬼金矿耗尽爆矿施加 `'Buns'/'Auns'`（`0x6f5926e0`）。
    pub collapse_unsummon_buns: bool,
    pub floating_text_gold: u32,
}

/// `PossessedMine::OnMineDeath (0x6f4ab0b0, 0xd01a0)` 报告。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MineDeathOutcome {
    /// 无关联底层普通金矿。
    NoUnderlying,
    /// 矿尽而死（`[+0x6c] == 0`）：同步调用底层金矿 `vt+0x124(0.0f)` 彻底销毁。
    UnderlyingDestroyed { unit_id: u32 },
    /// 被敌摧毁或反召唤（`[+0x6c] > 0`）：残金写回 `[agld+0x6c]` 并恢复显示原矿。
    UnderlyingRestored { unit_id: u32, remaining_gold: u32 },
}

/// UD 闹鬼金矿 `'Abgm'` / NE 缠绕金矿 `'Aegm'` 5 槽周期直入账状态机（H1 / H2）。
#[derive(Debug, Clone, PartialEq)]
pub struct PossessedGoldMineState {
    pub kind: PossessedMineKind,
    /// 矿归属玩家槽（`mine->vt+0xec()`）。
    pub owner: i32,
    /// 最大槽位数 `[+0xe0] = min(slk_data_a, 8)`（UD 闹鬼矿 = 5）。
    pub max_miners: u32,
    /// 环槽数组 `[+0xd8]`（最多 8 槽，`AcolyteRingSlot`）。
    pub slots: [Option<u32>; 8],
    /// 剩余金量 `[+0x6c]`。
    pub gold_remaining: u32,
    /// 单跳采金量 `[+0x90]`（默认 10）。
    pub gold_per_interval: u32,
    /// 基础周期秒 `[+0x98]`（5/5 满员时 `effective_interval = base_interval_s`）。
    pub base_interval_s: f32,
    /// 当前有效周期（`None` = 停表）。
    pub effective_interval_s: Option<f32>,
    /// 周期定时器 `0xd01c4` 是否布防。
    pub timer_armed: bool,
    /// 是否正处于 `'Buns'` 反召唤状态。
    pub unsummoning: bool,
    /// 静音计数 `[+0x3c]`（基类 `0x6f5ac4c0` 恒返 0，不阻断闹鬼金矿采集）。
    pub silenced_count_3c: u32,
    /// 底层隐藏普通金矿（`[+0x84/+0x88]`）。
    pub underlying_mine: Option<UnderlyingGoldMine>,
}

impl PossessedGoldMineState {
    /// 构造闹鬼金矿（`'Abgm'`，`max_miners = slk_data_a.min(8)`）。
    pub fn new_blighted(
        owner: i32,
        slk_data_a: u32,
        gold_remaining: u32,
        gold_per_interval: u32,
        base_interval_s: f32,
        underlying_mine_id: Option<u32>,
    ) -> Self {
        Self::new_inner(
            PossessedMineKind::Blighted,
            owner,
            slk_data_a,
            gold_remaining,
            gold_per_interval,
            base_interval_s,
            underlying_mine_id,
        )
    }

    /// 构造缠绕金矿（`'Aegm'`，`max_miners = slk_data_a.min(8)`）。
    pub fn new_entangled(
        owner: i32,
        slk_data_a: u32,
        gold_remaining: u32,
        gold_per_interval: u32,
        base_interval_s: f32,
        underlying_mine_id: Option<u32>,
    ) -> Self {
        Self::new_inner(
            PossessedMineKind::Entangled,
            owner,
            slk_data_a,
            gold_remaining,
            gold_per_interval,
            base_interval_s,
            underlying_mine_id,
        )
    }

    fn new_inner(
        kind: PossessedMineKind,
        owner: i32,
        slk_data_a: u32,
        gold_remaining: u32,
        gold_per_interval: u32,
        base_interval_s: f32,
        underlying_mine_id: Option<u32>,
    ) -> Self {
        Self {
            kind,
            owner,
            max_miners: slk_data_a.min(POSSESSED_MAX_SLOTS_CLAMP),
            slots: [None; 8],
            gold_remaining,
            gold_per_interval,
            base_interval_s,
            effective_interval_s: None,
            timer_armed: false,
            unsummoning: false,
            silenced_count_3c: 0,
            underlying_mine: underlying_mine_id.map(|unit_id| UnderlyingGoldMine {
                unit_id,
                gold_remaining,
                hidden: true,
                killed: false,
            }),
        }
    }

    /// 已占用槽数 `[+0xe4]`。
    pub fn occupied_count(&self) -> u32 {
        let cap = (self.max_miners as usize).min(8);
        self.slots[..cap].iter().filter(|s| s.is_some()).count() as u32
    }

    /// `CAbilityBlightedGoldMine::IsFull (0x6f4cc0e0)`：`[+0xe4] >= [+0xe0]`。
    pub fn is_full_6f4cc0e0(&self) -> bool {
        self.occupied_count() >= self.max_miners
    }

    /// `CAbilityBlightedGoldMine::vt+0x2f4 (0x6f4a0440)`：
    /// `race==3`（否→`0x22`）→ 同属 owner（否→`0x2b`）→ 无 `'Buns'`（有→`0xa1`）→ 基类 `0x6f5ac4c0` 恒 `0`（不查静音位）。
    pub fn can_harvest_blighted_6f4a0440(&self, harvester_race: u32, harvester_owner: i32) -> u32 {
        if harvester_race != 3 {
            return mine_check_ret::NOT_UNDEAD;
        }
        if harvester_owner != self.owner {
            return mine_check_ret::NOT_OWNER_OR_ALLY;
        }
        if self.unsummoning {
            return mine_check_ret::UNSUMMONING;
        }
        // 尾调基类 0x6f5ac4c0 恒返 0（真字节实证不检 silenced_count_3c）。
        mine_check_ret::OK
    }

    /// `CAbilityEntangledGoldMine::vt+0x2f4 (0x6f528100)`：
    /// `race==4`（否→`0x21`）→ `type_id=='ewsp'`（否→`0x23`）→ 同属 owner（否→`0x2b`）→ `0`。
    pub fn can_harvest_entangled_6f528100(
        &self,
        harvester_race: u32,
        harvester_type_id: u32,
        harvester_owner: i32,
    ) -> u32 {
        if harvester_race != 4 {
            return mine_check_ret::NOT_NIGHT_ELF;
        }
        if harvester_type_id != FOURCC_EWSP {
            return mine_check_ret::NOT_WISP;
        }
        if harvester_owner != self.owner {
            return mine_check_ret::NOT_OWNER_OR_ALLY;
        }
        mine_check_ret::OK
    }

    /// `PossessedMine::SetRate (0x6f4cbe90)`：
    /// - `[+0x6c] == 0` → `DepletedNoop`；
    /// - `|ratio| <= 1e-5f` → 停表（`0x6f4a4380`）；
    /// - 否则 `effective_interval = soft_div(base_interval_s, ratio)` 并重臂定时器。
    pub fn set_rate_6f4cbe90(&mut self, ratio: f32) -> SetRateOutcome {
        if self.gold_remaining == 0 {
            return SetRateOutcome::DepletedNoop;
        }
        if ratio.abs() <= SETRATE_ZERO_EPS {
            self.timer_armed = false;
            self.effective_interval_s = None;
            return SetRateOutcome::Stopped;
        }
        let eff = soft_div(self.base_interval_s, ratio);
        self.effective_interval_s = Some(eff);
        self.timer_armed = true;
        SetRateOutcome::Armed {
            effective_interval_s: eff,
        }
    }

    /// 按当前已占槽数重算软浮点 `ratio = occupied / max_miners` 并调 [`Self::set_rate_6f4cbe90`]。
    pub fn recompute_rate(&mut self) -> SetRateOutcome {
        if self.max_miners == 0 {
            return self.set_rate_6f4cbe90(0.0);
        }
        let ratio = soft_div(
            int_to_f32(self.occupied_count() as i32),
            int_to_f32(self.max_miners as i32),
        );
        self.set_rate_6f4cbe90(ratio)
    }

    /// 入槽 `AddAcolyte (0x6f49c1d0)`：分配空槽并重算速率。满槽返回 `None`。
    pub fn add_miner(&mut self, unit_id: u32) -> Option<(usize, SetRateOutcome)> {
        let cap = (self.max_miners as usize).min(8);
        let free_idx = self.slots[..cap].iter().position(|s| s.is_none())?;
        self.slots[free_idx] = Some(unit_id);
        let rate = self.recompute_rate();
        Some((free_idx, rate))
    }

    /// 离槽 `RemoveAcolyte (0x6f4cb4e0)`：清槽并重算速率（0 人停表）。
    pub fn remove_miner(&mut self, unit_id: u32) -> Option<SetRateOutcome> {
        let cap = (self.max_miners as usize).min(8);
        let idx = self.slots[..cap].iter().position(|&s| s == Some(unit_id))?;
        self.slots[idx] = None;
        Some(self.recompute_rate())
    }

    /// 周期直入账 `PossessedMine::OnGoldTick (0x6f4d22f0, 0xd01c4)`（无需往返主城）。
    pub fn on_gold_tick_6f4d22f0(
        &mut self,
        low_gold_amount: u32,
        one_unit_flag: bool,
        eco: &mut Economy,
        eco_notes: &mut Vec<LedgerNote>,
    ) -> PossessedGoldTickReport {
        if self.owner == PLAYER_NEUTRAL_HOSTILE || self.owner == PLAYER_NEUTRAL_PASSIVE {
            return PossessedGoldTickReport {
                skipped_neutral: true,
                credited_gold: 0,
                gold_remaining: self.gold_remaining,
                rearmed: false,
                stopped_timer: false,
                low_gold_alert_0xdf: false,
                depleted_alert_0xde: false,
                collapsed: false,
                collapse_unsummon_buns: false,
                floating_text_gold: 0,
            };
        }
        let amt = if one_unit_flag {
            1
        } else {
            self.gold_per_interval
        };
        let before = self.gold_remaining;
        let credited = amt.min(before);
        let (rearmed, stopped_timer, low_alert, dep_alert, collapsed, collapse_buns) =
            if amt < before {
                self.gold_remaining = before - amt;
                self.timer_armed = true;
                let low = before > low_gold_amount && self.gold_remaining <= low_gold_amount;
                (true, false, low, false, false, false)
            } else {
                self.gold_remaining = 0;
                self.timer_armed = false;
                self.effective_interval_s = None;
                let buns = self.kind == PossessedMineKind::Blighted;
                if buns {
                    self.unsummoning = true;
                }
                (false, true, false, true, true, buns)
            };

        if credited > 0 {
            eco.gold_display(self.owner, credited as i32, true, true, true, eco_notes);
        }

        PossessedGoldTickReport {
            skipped_neutral: false,
            credited_gold: credited,
            gold_remaining: self.gold_remaining,
            rearmed,
            stopped_timer,
            low_gold_alert_0xdf: low_alert,
            depleted_alert_0xde: dep_alert,
            collapsed,
            collapse_unsummon_buns: collapse_buns,
            floating_text_gold: credited,
        }
    }

    /// 反召唤驱逐 `BlightMine::vt+0x1a4 (0x6f49d090)`：收到 `'Buns'` buff 时驱逐全部在槽侍僧并清槽停表。
    pub fn on_unsummon_buns_6f49d090(&mut self) -> Vec<u32> {
        self.unsummoning = true;
        let cap = (self.max_miners as usize).min(8);
        let mut ejected = Vec::new();
        for slot in &mut self.slots[..cap] {
            if let Some(uid) = slot.take() {
                ejected.push(uid);
            }
        }
        self.timer_armed = false;
        self.effective_interval_s = None;
        ejected
    }

    /// 主矿死亡 `PossessedMine::OnMineDeath (0x6f4ab0b0, 0xd01a0)`：
    /// 矿尽（`gold_remaining == 0`）同步摧毁底层 `'Agld'`；否则写回残金并恢复显示原金矿。
    pub fn on_mine_death_6f4ab0b0(&mut self) -> MineDeathOutcome {
        let Some(ref mut base) = self.underlying_mine else {
            return MineDeathOutcome::NoUnderlying;
        };
        if self.gold_remaining == 0 {
            base.gold_remaining = 0;
            base.killed = true;
            MineDeathOutcome::UnderlyingDestroyed {
                unit_id: base.unit_id,
            }
        } else {
            base.gold_remaining = self.gold_remaining;
            base.hidden = false;
            MineDeathOutcome::UnderlyingRestored {
                unit_id: base.unit_id,
                remaining_gold: self.gold_remaining,
            }
        }
    }
}

/// `CAbilityAcolyteHarvest::CheckTarget (0x6f3df040)` 目标校验链：
/// 非活 CUnit → `0xdd`；`'Agmb'::vt+0x2f4` 失败透传；缺 `'Abgm'` → `0x28`；
/// 已在采同一矿 → `0xb0`；矿满 → `0x2a`；通过 → `0`。
pub fn acolyte_check_target_6f3df040(
    target_is_live_cunit: bool,
    agmb_ret: u32,
    has_abgm: bool,
    already_harvesting_same_mine: bool,
    is_full: bool,
) -> u32 {
    if !target_is_live_cunit {
        return mine_check_ret::REJECT;
    }
    if agmb_ret != mine_check_ret::OK {
        return agmb_ret;
    }
    if !has_abgm {
        return mine_check_ret::NOT_HAUNTED_MINE;
    }
    if already_harvesting_same_mine {
        return mine_check_ret::ALREADY_HARVESTING;
    }
    if is_full {
        return mine_check_ret::MINE_FULL;
    }
    mine_check_ret::OK
}

// ===== H2：NE 小精灵 'Awha' 周期直入木（不伤树、不返城） =====

/// NE 小精灵采木状态（`CAbilityWispHarvest::OnLumberTick 0x6f592140`）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct WispLumberHarvestState {
    pub owner: i32,
    /// 单跳木材量 `[+0x1a4]`（来自 SLK `DataA`）。
    pub lumber_per_tick_1a4: i32,
    /// 采集周期秒（来自 SLK `Dur`）。
    pub duration_s: f32,
    /// 采集距离（来自 SLK `Rng`）。
    pub range: f32,
    /// 绑定树目标。
    pub target_tree: Option<u32>,
    /// `0xd01c1` 周期定时器布防态。
    pub timer_armed_0xd01c1: bool,
}

/// NE 小精灵采木单跳报告。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WispLumberTickReport {
    pub credited_lumber: i32,
    pub tree_damaged: bool,
    pub returned_to_hall: bool,
    pub rearmed_0xd01c1: bool,
    pub floating_text_lumber: i32,
}

impl WispLumberHarvestState {
    /// `WispHarvest::OnLumberTick (0x6f592140)`：直接调 `db50(owner, [+0x1a4], 1, 1, 1)` 进木库 +
    /// 飘绿字 + 重臂 `0xd01c1`，**不伤树、不返城**。
    pub fn on_lumber_tick_6f592140(
        &mut self,
        eco: &mut Economy,
        eco_notes: &mut Vec<LedgerNote>,
    ) -> WispLumberTickReport {
        if self.lumber_per_tick_1a4 > 0 {
            eco.lumber_display(
                self.owner,
                self.lumber_per_tick_1a4,
                true,
                true,
                true,
                eco_notes,
            );
        }
        self.timer_armed_0xd01c1 = true;
        WispLumberTickReport {
            credited_lumber: self.lumber_per_tick_1a4.max(0),
            tree_damaged: false,
            returned_to_hall: false,
            rearmed_0xd01c1: true,
            floating_text_lumber: self.lumber_per_tick_1a4.max(0),
        }
    }
}
