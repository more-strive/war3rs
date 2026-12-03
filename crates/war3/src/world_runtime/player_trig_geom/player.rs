//! E-0327 契约 P1：玩家障碍系数、出生点强指、无符号税率与锁门、种族偏好屏蔽 `0x40`、
//! 25 臂 `GetPlayerScore` 与 12 槽独立计数 `ForceEnumPlayersCounted`（勘 E-0245 #1）。

use std::collections::BTreeMap;

use crate::world_runtime::softfloat::soft_sub;
use crate::world_runtime::terrain_widget::trunc_from_bits;

/// `[0x6fb59398]` `SetPlayerHandicap` 早退容差 `0.001f`。
pub const HANDICAP_EPS: f32 = f32::from_bits(0x3a83_126f);
/// `[0x6fb5939c]` 障碍系数下界 `0.01f`。
pub const HANDICAP_MIN: f32 = f32::from_bits(0x3c23_d70a);
/// `[0x6fbb8248]` 障碍系数上界 `100.0f`。
pub const HANDICAP_MAX: f32 = 100.0;
/// `MAP_LOCK_RESOURCE_TRADING` 位（`[mapInfo+0x38] & 0x100`）。
pub const MAP_LOCK_RESOURCE_TRADING: u32 = 0x100;
/// `RACE_PREF_USER_SELECTABLE` 位（`0x40`，`IsPlayerRacePrefSet` 强制屏蔽）。
pub const RACE_PREF_USER_SELECTABLE: u32 = 0x40;

/// 硬钳至 `[0.01f, 100.0f]`（`SetPlayerHandicap` / `SetPlayerHandicapXP` 共用）。
#[inline]
pub fn clamp_handicap(v: f32) -> f32 {
    if v < HANDICAP_MIN {
        HANDICAP_MIN
    } else if v > HANDICAP_MAX {
        HANDICAP_MAX
    } else {
        v
    }
}

/// 无符号夹取税率 `min(rate as u32, 100)`（`0x6f24cd90`/`0x6f24cf00` `cmp 100; cmovb`，故 `-1 -> 100`）。
#[inline]
pub const fn clamp_tax_rate_unsigned(rate: i32) -> u32 {
    let u = rate as u32;
    if u < 100 {
        u
    } else {
        100
    }
}

/// `IsPlayerRacePrefSet`（`0x6f1e8190`）：`((flags & pref) & !0x40) != 0`（屏蔽 bit6）。
#[inline]
pub const fn is_race_pref_set(race_flags: u32, pref: u32) -> bool {
    (race_flags & pref & !RACE_PREF_USER_SELECTABLE) != 0
}

/// 无符号定点数除 10（`0x6f24876d`：`mov eax, 0xcccccccd; mul ecx; shr edx, 3`）。
#[inline]
pub const fn div10_magic(v: u32) -> u32 {
    (((v as u64).wrapping_mul(0xcccc_cccd)) >> 35) as u32
}

/// `ForceEnumPlayersCounted` 核（`0x6f211290`，勘正 E-0245 #1）：
/// 仅遍历槽 `0..12`（排除中立槽 `12..15`），以独立计数 `cnt` 做无符号 `>= limit as u32` 提前终止。
pub fn force_enum_players_counted(
    slot_states: &BTreeMap<i32, i32>,
    count_limit: i32,
) -> (u32, u32) {
    let limit_u = count_limit as u32;
    let mut mask = 0u32;
    let mut cnt = 0u32;
    for slot in 0..12i32 {
        if cnt >= limit_u {
            break;
        }
        if slot_states.get(&slot).copied().unwrap_or(0) != 0 {
            mask |= 1u32 << slot;
            cnt += 1;
        }
    }
    (mask, cnt)
}

/// `ForcePlayerStartLocation` 写入的出生点标志（`gs + loc*0x2c + 0xc4 / +0xd4`）。
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct StartLocFlags {
    /// `+0xc4` 固定标志。
    pub fixed_c4: bool,
    /// `+0xd4` 已占标志。
    pub used_d4: bool,
}

/// `SetPlayerHandicap` 单位遍历回调记录（`0x6f661060(0x6f1da800 -> 0x6f64ca50)`；U1 边界显式留存）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct HandicapCallbackRecord {
    pub slot: i32,
    pub old_handicap: f32,
    pub raw_new: f32,
    pub clamped_new: f32,
}

/// `GetPlayerScore`（`0x6f1e3d90`）25 臂得分数据面（含 U2 边界显式供给字段）。
#[derive(Debug, Clone, Default, PartialEq)]
pub struct PlayerScoreRecord {
    /// 臂 `0..=3`：`[player+0x2d0]` 统计表整型成员。
    pub tech_table_0_3: [i32; 4],
    /// 臂 `4`：`0x6f24d590` 返回浮点经 `0x6f052f30` 截断。
    pub tech_table_4_f32: f32,
    /// 臂 `5..=9`：直读 `[player+0x248..=+0x258]`。
    pub direct_5_9: [i32; 5],
    /// 臂 `11`（`+0x130`，原值×10，读出经 `div10_magic`）。
    pub gold_mined_upkeep_raw: u32,
    /// 臂 `12`（`+0x150`，原值×10）。
    pub gold_lost_upkeep_raw: u32,
    /// 臂 `13`（`+0x170`，原值×10）。
    pub gold_lost_tax_raw: u32,
    /// 臂 `14`（`+0x1b0`，直读）。
    pub gold_given: i32,
    /// 臂 `15`（`+0x190`，直读）。
    pub gold_received: i32,
    /// 臂 `16`（`+0x140`，原值×10）。
    pub lumber_total_raw: u32,
    /// 臂 `17`（`+0x160`，原值×10）。
    pub lumber_lost_upkeep_raw: u32,
    /// 臂 `18`（`+0x180`，原值×10）。
    pub lumber_lost_tax_raw: u32,
    /// 臂 `19`（`+0x1c0`，直读）。
    pub lumber_given: i32,
    /// 臂 `20`（`+0x1a0`，直读）。
    pub lumber_received: i32,
    /// 臂 `21`（`[player+0x2d0]` → `0x6f22d750`）。
    pub tech_table_21: i32,
    /// 臂 `22`（`0x6f248bb0` 英雄得分聚合；U2 边界显式供给）。
    pub hero_score_22: i32,
}

impl PlayerScoreRecord {
    /// 25 臂跳表 `@ 0x6f1e3f58` 全精确求值（`score_id as u32 >= 25` 返 0）。
    pub fn eval(&self, score_id: i32) -> i32 {
        let arm = score_id as u32;
        if arm >= 25 {
            return 0;
        }
        match arm {
            0..=3 => self.tech_table_0_3[arm as usize],
            4 => trunc_from_bits(self.tech_table_4_f32.to_bits()),
            5..=9 => self.direct_5_9[(arm - 5) as usize],
            10 => (div10_magic(self.gold_mined_upkeep_raw) as i32)
                .wrapping_add(div10_magic(self.gold_lost_upkeep_raw) as i32),
            11 => div10_magic(self.gold_mined_upkeep_raw) as i32,
            12 => div10_magic(self.gold_lost_upkeep_raw) as i32,
            13 => div10_magic(self.gold_lost_tax_raw) as i32,
            14 => self.gold_given,
            15 => self.gold_received,
            16 => div10_magic(self.lumber_total_raw) as i32,
            17 => div10_magic(self.lumber_lost_upkeep_raw) as i32,
            18 => div10_magic(self.lumber_lost_tax_raw) as i32,
            19 => self.lumber_given,
            20 => self.lumber_received,
            21 => self.tech_table_21,
            22 => self.hero_score_22,
            23 => (div10_magic(self.gold_mined_upkeep_raw) as i32)
                .wrapping_add(div10_magic(self.lumber_total_raw) as i32),
            24 => {
                let arm23 = (div10_magic(self.gold_mined_upkeep_raw) as i32)
                    .wrapping_add(div10_magic(self.lumber_total_raw) as i32);
                self.hero_score_22
                    .wrapping_add(arm23)
                    .wrapping_add(self.tech_table_21)
            }
            _ => 0,
        }
    }
}

/// 单玩家槽 E-0327 扩展状态。
#[derive(Debug, Clone, PartialEq)]
pub struct PlayerExtRecord {
    /// `[player+0x29c]` 障碍系数（初值 `1.0f`）。
    pub handicap: f32,
    /// `[player+0x2a4]` 经验障碍系数（初值 `1.0f`）。
    pub handicap_xp: f32,
    /// `[player+0x24]` 玩家名（`SetPlayerName`）。
    pub name: String,
    /// `[player+0x31c]` 是否在结算记分板显示（初值 `true`）。
    pub on_score_screen: bool,
    /// `[player+0xd0]` 出生点绑定状态（`ForcePlayerStartLocation` 写 1）。
    pub start_loc_state_d0: i32,
    /// `[src + dst*4 + 0x1e4]` 金币税率（`state == 1`）。
    pub gold_tax_rates: [u32; 16],
    /// `[src + dst*4 + 0x218]` 木材税率（`state == 2`）。
    pub lumber_tax_rates: [u32; 16],
    /// 25 臂得分表。
    pub score: PlayerScoreRecord,
}

impl Default for PlayerExtRecord {
    fn default() -> Self {
        Self {
            handicap: 1.0,
            handicap_xp: 1.0,
            name: String::new(),
            on_score_screen: true,
            start_loc_state_d0: 0,
            gold_tax_rates: [0; 16],
            lumber_tax_rates: [0; 16],
            score: PlayerScoreRecord::default(),
        }
    }
}

/// P1 玩家域扩展仓库。
#[derive(Debug, Clone, Default)]
pub struct PlayerExtStore {
    pub slots: BTreeMap<i32, PlayerExtRecord>,
    /// 出生点强制标志表（键 = `loc` 索引）。
    pub start_loc_flags: BTreeMap<i32, StartLocFlags>,
    /// `ForceEnumPlayersCounted` 独立计数槽 `[force+0x40]`（键 = `force` 句柄）。
    pub force_counts: BTreeMap<i32, u32>,
    /// `SetPlayerHandicap` 单位回调触发日志（U1 边界对拍面）。
    pub handicap_callbacks: Vec<HandicapCallbackRecord>,
}

impl PlayerExtStore {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn slot_or_default(&self, slot: i32) -> PlayerExtRecord {
        self.slots.get(&slot).cloned().unwrap_or_default()
    }

    pub fn slot_mut(&mut self, slot: i32) -> &mut PlayerExtRecord {
        self.slots.entry(slot).or_default()
    }

    /// `GetPlayerHandicap`（空句柄在桥层直接返 `1.0f`）。
    pub fn get_handicap(&self, slot: i32) -> f32 {
        self.slots.get(&slot).map_or(1.0, |r| r.handicap)
    }

    /// `GetPlayerHandicapXP`（空句柄在桥层直接返 `1.0f`）。
    pub fn get_handicap_xp(&self, slot: i32) -> f32 {
        self.slots.get(&slot).map_or(1.0, |r| r.handicap_xp)
    }

    /// `SetPlayerHandicap`（`0x6f1f6120`）：`|cur - new| < 0.001f` 早退；
    /// 否则记录单位遍历回调（U1），再钳 `[0.01f, 100.0f]` 落账。
    pub fn set_handicap(&mut self, slot: i32, new_val: f32) -> bool {
        let cur = self.get_handicap(slot);
        let diff = f32::from_bits(soft_sub(cur, new_val).to_bits() & 0x7fff_ffff);
        if diff < HANDICAP_EPS {
            return false;
        }
        let clamped = clamp_handicap(new_val);
        self.handicap_callbacks.push(HandicapCallbackRecord {
            slot,
            old_handicap: cur,
            raw_new: new_val,
            clamped_new: clamped,
        });
        self.slot_mut(slot).handicap = clamped;
        true
    }

    /// `SetPlayerHandicapXP`（`0x6f1f61e0`）：无早退，直接钳 `[0.01f, 100.0f]`。
    pub fn set_handicap_xp(&mut self, slot: i32, new_val: f32) -> f32 {
        let clamped = clamp_handicap(new_val);
        self.slot_mut(slot).handicap_xp = clamped;
        clamped
    }

    /// `GetPlayerTaxRate`（`0x6f1e4110`）：仅 `state == 1 (GOLD)` / `2 (LUMBER)`。
    pub fn get_tax_rate(&self, src: i32, dst: i32, state: i32) -> i32 {
        if !(0..16).contains(&src) || !(0..16).contains(&dst) {
            return 0;
        }
        let Some(rec) = self.slots.get(&src) else {
            return 0;
        };
        match state {
            1 => rec.gold_tax_rates[dst as usize] as i32,
            2 => rec.lumber_tax_rates[dst as usize] as i32,
            _ => 0,
        }
    }

    /// `SetPlayerTaxRate`（`0x6f1f6380`）：`map_flags & 0x100` 锁门；仅受理 `state ∈ {1, 2}`，无符号夹 `100`。
    pub fn set_tax_rate(
        &mut self,
        src: i32,
        dst: i32,
        state: i32,
        rate: i32,
        map_flags: u32,
    ) -> bool {
        if (map_flags & MAP_LOCK_RESOURCE_TRADING) != 0 {
            return false;
        }
        if !(0..16).contains(&src) || !(0..16).contains(&dst) {
            return false;
        }
        let clamped = clamp_tax_rate_unsigned(rate);
        let rec = self.slot_mut(src);
        match state {
            1 => {
                rec.gold_tax_rates[dst as usize] = clamped;
                true
            }
            2 => {
                rec.lumber_tax_rates[dst as usize] = clamped;
                true
            }
            _ => false,
        }
    }

    /// `GetPlayerScore`（`0x6f1e3d90`）。
    pub fn get_score(&self, slot: i32, score_id: i32) -> i32 {
        self.slots.get(&slot).map_or(0, |r| r.score.eval(score_id))
    }

    /// `ForcePlayerStartLocation` 标记出生点 `+0xc4/+0xd4` 与玩家 `+0xd0`。
    pub fn force_start_location(&mut self, slot: i32, loc: i32) {
        let flags = self.start_loc_flags.entry(loc).or_default();
        flags.fixed_c4 = true;
        flags.used_d4 = true;
        self.slot_mut(slot).start_loc_state_d0 = 1;
    }
}
