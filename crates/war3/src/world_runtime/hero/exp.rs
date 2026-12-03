//! 击杀经验收人链（E-0308 增补二 事实一／契约 H8）。
//!
//! 证据锚：
//! - 范围收人 `0x6f66aa80(ecx=mgr; [unit]) ret 4`：首门 `[0x6fb69e68]`
//!   （`Misc::MaxLevelHeroesDrainExp`）≠ 0 **或** `0x6f66e760(unit) == 0` 才继续
//!   （满级英雄在该键为 0 时不入列）；拒收位 `[unit+0x5c] & 0x40000100`
//!   （死亡/隐藏/不可选）；`0x6f1cd090(CGameState, [mgr+8], unit)` 校验归属。
//! - 分发：`[0x6fb69e64]`（`Misc::GlobalExperience`）≠ 0 ⇒ 单次 `0x6f671e30(mgr+0xdc)`
//!   收入**全局列表**；为 0 ⇒ 按 `0x6f0528b0` 与 `[mgr+4]`／`[mgr+0xc]` 两轮距离
//!   比较（`comiss` + `ja`）经 `0x6f671e30(mgr+0x10)` 收入**范围列表**。
//! - 真字节 `H2-LISTS`：同一函数体内 `0x6f671e30` 出现 ≥2 次。
//! - 入口 thunk `0x6f66aa40(ecx=self; edx=mgr)`：`owner = [self+0x30] ?: 0x6f038ae0(self)`
//!   → `0x6f66aa80(mgr, owner)`，恒返 1（唯一调用者 `0x6f66aa52`）。
//! - 英雄序数 `0x6f66aa60(ecx=unit)`：`0x6f668890()` 的 `[+0x334]` 减
//!   `[[unit+0x1f0]+0x138]`（`'AHer'` 英雄序数差）。
//!
//! 边界（`U-H2` 沿留）：全局/范围列表之后的**英雄数量平分**与
//! `GrantHeroXPFormula` 的消费体未定位；`HeroExpRange` 键在 `0x6f642e99`／
//! `0x6f66ab92` 之后的实际比较体未逐指令对齐——故两轮半径作为显式输入。

/// 收人拒收位（`[unit+0x5c] & 0x40000100`：死亡 `0x100`＋隐藏/不可选 `0x40000000`）。
pub const EXP_REJECT_MASK: u32 = 0x4000_0100;

/// `Misc::MaxLevelHeroesDrainExp`（`[0x6fb69e68]`）键锚。
pub const VA_MAX_LEVEL_HEROES_DRAIN_EXP: u32 = 0x6fb6_9e68;
/// `Misc::GlobalExperience`（`[0x6fb69e64]`）键锚。
pub const VA_GLOBAL_EXPERIENCE: u32 = 0x6fb6_9e64;
/// 范围收人核 `0x6f66aa80`。
pub const FN_EXP_COLLECT: u32 = 0x6f66_aa80;
/// 入口 thunk `0x6f66aa40`（唯一调用者 `0x6f66aa52`）。
pub const FN_EXP_COLLECT_THUNK: u32 = 0x6f66_aa40;
/// 英雄序数体 `0x6f66aa60`。
pub const FN_HERO_ORDINAL: u32 = 0x6f66_aa60;
/// 全局列表容器槽 `mgr+0xdc`（`0x6f671e30` 的实参）。
pub const EXP_LIST_GLOBAL_OFF: u32 = 0xdc;
/// 范围列表容器槽 `mgr+0x10`。
pub const EXP_LIST_RANGE_OFF: u32 = 0x10;
/// 收人列表写入原语 `0x6f671e30`。
pub const FN_EXP_LIST_PUSH: u32 = 0x6f67_1e30;

/// 收人结论（`0x6f66aa80` 的三个出口）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExpCollectOutcome {
    /// 门拒（满级且不吸经验／拒收位／归属校验失败／两轮半径均越界）。
    Rejected,
    /// 全局列表（`GlobalExperience != 0`）。
    Global,
    /// 范围列表（两轮距离任一在界内）。
    Range,
}

/// `0x6f66aa80` 显式输入（深体内部门与距离源未逐＝两轮半径显式给定）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ExpCollectInput {
    /// `[unit+0x5c]`。
    pub flags_5c: u32,
    /// `Misc::MaxLevelHeroesDrainExp != 0`。
    pub max_level_heroes_drain_exp: bool,
    /// `0x6f66e760(unit) != 0`（英雄已满级）。
    pub at_max_level: bool,
    /// `0x6f1cd090(CGameState, [mgr+8], unit) != 0`（单位归属校验通过）。
    pub owner_valid: bool,
    /// `Misc::GlobalExperience != 0`。
    pub global_experience: bool,
    /// 单位到经验源的距离。
    pub distance: f32,
    /// 第一轮半径（`[mgr+4]` 侧）。
    pub range_primary: f32,
    /// 第二轮半径（`[mgr+0xc]` 侧）。
    pub range_secondary: f32,
}

/// 范围收人（`0x6f66aa80`）逐门转录：门序即证据列序，任一拒即 `Rejected`。
pub fn exp_collect(i: &ExpCollectInput) -> ExpCollectOutcome {
    // 门 1：满级英雄在 `MaxLevelHeroesDrainExp == 0` 时不入列。
    if !i.max_level_heroes_drain_exp && i.at_max_level {
        return ExpCollectOutcome::Rejected;
    }
    // 门 2：死亡/隐藏/不可选位。
    if i.flags_5c & EXP_REJECT_MASK != 0 {
        return ExpCollectOutcome::Rejected;
    }
    // 门 3：归属校验（`0x6f1cd090`）。
    if !i.owner_valid {
        return ExpCollectOutcome::Rejected;
    }
    // 分发：全局优先，否则两轮半径（`comiss; ja` 越界跳过 ⇒ 任一在界内即收）。
    if i.global_experience {
        return ExpCollectOutcome::Global;
    }
    if i.distance <= i.range_primary || i.distance <= i.range_secondary {
        return ExpCollectOutcome::Range;
    }
    ExpCollectOutcome::Rejected
}

/// 入口 thunk `0x6f66aa40`：`owner = [self+0x30] ?: 0x6f038ae0(self)` 后转收人，
/// 恒返 1（返回值为常量，与收人结论无关）。
pub fn exp_collect_thunk(owner: Option<i32>) -> (i32, bool) {
    (owner.unwrap_or(0), true)
}

/// `0x6f66aa60`：英雄序数差＝`[CGameState+0x334]` 减 `[[unit+0x1f0]+0x138]`。
#[inline]
pub fn hero_ordinal_delta(player_hero_count: i32, hero_ordinal_138: i32) -> i32 {
    player_hero_count.wrapping_sub(hero_ordinal_138)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn input() -> ExpCollectInput {
        ExpCollectInput {
            flags_5c: 0,
            max_level_heroes_drain_exp: false,
            at_max_level: false,
            owner_valid: true,
            global_experience: false,
            distance: 500.0,
            range_primary: 1200.0,
            range_secondary: 0.0,
        }
    }

    #[test]
    fn gates_in_evidence_order() {
        // 满级 + 不吸经验 → 拒。
        let mut i = input();
        i.at_max_level = true;
        assert_eq!(exp_collect(&i), ExpCollectOutcome::Rejected);
        // 吸经验键打开 → 满级也收（进范围列表）。
        i.max_level_heroes_drain_exp = true;
        assert_eq!(exp_collect(&i), ExpCollectOutcome::Range);

        // 拒收位（死亡 / 0x40000000）。
        for bits in [0x0000_0100u32, 0x4000_0000, 0x4000_0100] {
            let mut i = input();
            i.flags_5c = bits;
            assert_eq!(
                exp_collect(&i),
                ExpCollectOutcome::Rejected,
                "bits={bits:#x}"
            );
        }
        // 归属失败。
        let mut i = input();
        i.owner_valid = false;
        assert_eq!(exp_collect(&i), ExpCollectOutcome::Rejected);
    }

    #[test]
    fn global_list_takes_priority_and_range_needs_either_radius() {
        let mut i = input();
        i.global_experience = true;
        i.distance = 99_999.0;
        assert_eq!(
            exp_collect(&i),
            ExpCollectOutcome::Global,
            "全局优先，不看距离"
        );

        let mut i = input();
        i.range_primary = 100.0;
        i.range_secondary = 0.0;
        i.distance = 100.0;
        assert_eq!(exp_collect(&i), ExpCollectOutcome::Range, "边界在界内");
        i.distance = 100.5;
        assert_eq!(exp_collect(&i), ExpCollectOutcome::Rejected);
        // 第二轮半径命中即可收。
        i.range_secondary = 200.0;
        assert_eq!(exp_collect(&i), ExpCollectOutcome::Range);
    }

    #[test]
    fn ordinal_delta_subtracts_hero_ordinal() {
        assert_eq!(hero_ordinal_delta(3, 1), 2);
        assert_eq!(hero_ordinal_delta(0, 2), -2);
        let (owner, ok) = exp_collect_thunk(Some(7));
        assert_eq!((owner, ok), (7, true));
        assert_eq!(exp_collect_thunk(None), (0, true), "恒返 1");
    }
}
