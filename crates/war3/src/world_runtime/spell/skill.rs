//! S15：技能残余 5 名——`AbilityId`、`AbilityId2String`、`GetLearnedSkill`、
//! `GetLearnedSkillLevel`、`UnitModifySkillPoints`（`U-S16-②` 结清）。
//!
//! 证据（`docs/evidence/e0310.md` 增补四 事实二；`e0256-e0310-prod-order-static.txt` §2
//! 18 条 + `e0256-e0310-prod-order-emu.txt` §4 19 条）。
//!
//! 真字节要点：
//! - `AbilityId@0x6f1d9b60`：4CC → 名串 → **驻留 id**（`0x6f0516f0`/`0x6f1c25d0`）；
//!   未命中（id `-1`）→ 返 0；
//! - `AbilityId2String@0x6f1d9b30`：4CC → 名串 → JASS 串（`0x6f1c2640`/`0x6f1da520`）；
//!   空串门 `cmp byte [eax], 0` → 返 0；
//! - `GetLearnedSkill`/`GetLearnedSkillLevel`：键门 `0x8022a`（玩家 42）与
//!   `0x8024f`＝`0x8022a + 0x25`（单位 79）；单位级读 `[+0x2c]`/`[+0x30]`、
//!   玩家级读 `[+0x44]`/`[+0x48]`；事件源另过 `0x6f1e5db0`/`0x6f1e5d70`；
//! - `UnitModifySkillPoints@0x6f1faff0` 六门：句柄→单位（`0x6f1d1550`）→ 类型标签
//!   `[+0xc]==0x2b61676c` → 忙碌位 `[+0x20]!=0` 早退 → 字母域 `byte[+0x33]-'A' ∈ 0..=0x19`
//!   → `[+0x5c]&0x40000000==0` → 落地 `0x6f671b60(unit, delta)`（delta 原样透传）。

/// 玩家级 `EVENT_PLAYER_HERO_SKILL`（42）键。
pub const EV_PLAYER_HERO_SKILL: u32 = 0x802_2A;
/// 单位级 `EVENT_UNIT_HERO_SKILL`（79）键 ＝ 首键 `+0x25`。
pub const EV_UNIT_HERO_SKILL: u32 = 0x802_4F;
/// 单位记录的「可作技能点宿主」类型标签（`[+0xc]`）。
pub const UNIT_TYPE_TAG_ABIL: u32 = 0x2B61_676C;
/// 单位 `+0x5c` 的「技能点冻结」位（`0x40000000`）。
pub const UNIT_FLAG_SKILL_POINTS_FROZEN: u32 = 0x4000_0000;
/// 字母域上界（`'Z' - 'A'`）。
pub const SKILL_LETTER_MAX: u8 = b'Z' - b'A';

/// 技能事件对象视图（玩家级/单位级双读）。
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct SkillEventCtx {
    /// 当前事件键。
    pub event: u32,
    /// 玩家级 `[+0x44]` 技能 id。
    pub player_skill_id: u32,
    /// 玩家级 `[+0x48]` 技能等级。
    pub player_skill_level: i32,
    /// 单位级 `[+0x2c]` 技能 id。
    pub unit_skill_id: u32,
    /// 单位级 `[+0x30]` 技能等级。
    pub unit_skill_level: i32,
}

/// 双键门：`0x8022a` 或 `0x8024f`。
pub fn is_hero_skill_event(event: u32) -> bool {
    event == EV_PLAYER_HERO_SKILL || event == EV_UNIT_HERO_SKILL
}

/// `GetLearnedSkill`：失配事件 → 0；单位级读 `[+0x2c]`、玩家级读 `[+0x44]`。
pub fn get_learned_skill(ctx: &SkillEventCtx) -> u32 {
    match ctx.event {
        EV_PLAYER_HERO_SKILL => ctx.player_skill_id,
        EV_UNIT_HERO_SKILL => ctx.unit_skill_id,
        _ => 0,
    }
}

/// `GetLearnedSkillLevel`：失配事件 → 0；单位级读 `[+0x30]`、玩家级读 `[+0x48]`。
pub fn get_learned_skill_level(ctx: &SkillEventCtx) -> i32 {
    match ctx.event {
        EV_PLAYER_HERO_SKILL => ctx.player_skill_level,
        EV_UNIT_HERO_SKILL => ctx.unit_skill_level,
        _ => 0,
    }
}

/// 4CC ↔ 驻留 id / 名串表（`AbilityId` 与 `AbilityId2String` 的共同底座）。
#[derive(Debug, Clone, Default)]
pub struct AbilityIdTable {
    ids: std::collections::BTreeMap<u32, i32>,
    names: std::collections::BTreeMap<u32, String>,
}

impl AbilityIdTable {
    /// 登记一条：4CC ＋ 驻留 id ＋ 名串。
    pub fn insert(&mut self, four_cc: &str, id: i32, name: &str) {
        let key = super::data::fourcc(four_cc);
        self.ids.insert(key, id);
        self.names.insert(key, name.to_string());
    }

    /// `AbilityId@0x6f1d9b60`：未命中（或 id `-1`）→ 0。
    pub fn ability_id(&self, four_cc: &str) -> i32 {
        let key = super::data::fourcc(four_cc);
        match self.ids.get(&key) {
            Some(id) if *id != -1 => *id,
            _ => 0,
        }
    }

    /// `AbilityId2String@0x6f1d9b30`：空串/未命中 → `None`（native 侧返 0）。
    pub fn ability_id2string(&self, four_cc: &str) -> Option<&str> {
        let key = super::data::fourcc(four_cc);
        self.names
            .get(&key)
            .map(|s| s.as_str())
            .filter(|s| !s.is_empty())
    }

    /// 登记条数。
    pub fn len(&self) -> usize {
        self.ids.len()
    }

    /// 是否为空。
    pub fn is_empty(&self) -> bool {
        self.ids.is_empty()
    }
}

/// `UnitModifySkillPoints` 的六门前置（顺序即真字节顺序）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SkillPointGate {
    /// 句柄→单位是否成功（`0x6f1d1550`）。
    pub handle_ok: bool,
    /// 单位 `[+0xc]` 类型标签。
    pub type_tag: u32,
    /// 单位 `[+0x20]` 忙碌/标志字。
    pub busy_20: u32,
    /// 单位 `[+0x33]` 字母（技能热键域）。
    pub letter: u8,
    /// 单位 `[+0x5c]` 标志字。
    pub flags_5c: u32,
}

/// 六门判定：全过返 `Some(delta)`（原样透传落地点），任一不过返 `None`（native 返 0）。
pub fn unit_modify_skill_points(gate: &SkillPointGate, delta: i32) -> Option<i32> {
    if !gate.handle_ok {
        return None;
    }
    if gate.type_tag != UNIT_TYPE_TAG_ABIL {
        return None;
    }
    if gate.busy_20 != 0 {
        return None;
    }
    let offset = gate.letter.wrapping_sub(b'A');
    if offset > SKILL_LETTER_MAX {
        return None;
    }
    if gate.flags_5c & UNIT_FLAG_SKILL_POINTS_FROZEN != 0 {
        return None;
    }
    Some(delta)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ability_id_table_vectors() {
        let mut t = AbilityIdTable::default();
        t.insert("AHbt", 0x77, "AHbt");
        assert_eq!(t.ability_id("AHbt"), 0x77);
        assert_eq!(t.ability_id("AHxx"), 0, "未注册 → 0");
        assert_eq!(t.ability_id2string("AHbt"), Some("AHbt"));
        assert_eq!(t.ability_id2string("AHxx"), None);
        // 空串门。
        let mut t2 = AbilityIdTable::default();
        t2.insert("AHbt", 0x77, "");
        assert_eq!(t2.ability_id2string("AHbt"), None);
        // id -1 视作未命中。
        let mut t3 = AbilityIdTable::default();
        t3.insert("AHbt", -1, "AHbt");
        assert_eq!(t3.ability_id("AHbt"), 0);
        assert_eq!(t.len(), 1);
        assert!(!t.is_empty());
    }

    #[test]
    fn learned_skill_vectors() {
        let mut c = SkillEventCtx {
            event: EV_PLAYER_HERO_SKILL,
            player_skill_id: 0xAABB_0002,
            player_skill_level: 5,
            unit_skill_id: 0xAABB_0001,
            unit_skill_level: 3,
        };
        assert_eq!(get_learned_skill(&c), 0xAABB_0002);
        assert_eq!(get_learned_skill_level(&c), 5);
        c.event = EV_UNIT_HERO_SKILL;
        assert_eq!(get_learned_skill(&c), 0xAABB_0001);
        assert_eq!(get_learned_skill_level(&c), 3);
        // 失配事件。
        for ev in [0u32, 41, 78, 80] {
            c.event = 0x80200 + ev;
            assert_eq!(get_learned_skill(&c), 0, "事件 {ev} 应拒");
            assert_eq!(get_learned_skill_level(&c), 0);
        }
        // 0x8024f = 0x8022a + 0x25。
        assert_eq!(EV_UNIT_HERO_SKILL - EV_PLAYER_HERO_SKILL, 0x25);
    }

    fn gate() -> SkillPointGate {
        SkillPointGate {
            handle_ok: true,
            type_tag: UNIT_TYPE_TAG_ABIL,
            busy_20: 0,
            letter: b'A',
            flags_5c: 0,
        }
    }

    #[test]
    fn modify_skill_points_vectors() {
        assert_eq!(unit_modify_skill_points(&gate(), 3), Some(3));
        // 句柄失配。
        assert_eq!(
            unit_modify_skill_points(
                &SkillPointGate {
                    handle_ok: false,
                    ..gate()
                },
                3
            ),
            None
        );
        // 类型标签不符。
        assert_eq!(
            unit_modify_skill_points(
                &SkillPointGate {
                    type_tag: 0,
                    ..gate()
                },
                3
            ),
            None
        );
        // 忙碌位。
        assert_eq!(
            unit_modify_skill_points(
                &SkillPointGate {
                    busy_20: 1,
                    ..gate()
                },
                3
            ),
            None
        );
        // 字母域：'Z' 在内，'a'/'0'/'[' 域外。
        assert_eq!(
            unit_modify_skill_points(
                &SkillPointGate {
                    letter: b'Z',
                    ..gate()
                },
                1
            ),
            Some(1)
        );
        for ch in [b'a', b'0', b'['] {
            assert_eq!(
                unit_modify_skill_points(
                    &SkillPointGate {
                        letter: ch,
                        ..gate()
                    },
                    1
                ),
                None,
                "字母 {} 应域外",
                ch as char
            );
        }
        // 冻结位。
        assert_eq!(
            unit_modify_skill_points(
                &SkillPointGate {
                    flags_5c: 0x4000_0000,
                    ..gate()
                },
                3
            ),
            None
        );
        // delta 原样透传（负数亦然）。
        assert_eq!(unit_modify_skill_points(&gate(), -2), Some(-2));
        assert_eq!(unit_modify_skill_points(&gate(), 0), Some(0));
    }
}
