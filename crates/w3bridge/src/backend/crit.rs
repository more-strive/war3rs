//! 暴击/被动装配域（140 刀 + 学习型刀）——画像逐级表、出生/学习双源
//! 与世界换装。`SimBackend` 三钩在 backend.rs 以一行委托接入（trait
//! impl 不可分块）；测试走 game/tests/catalog e2e（学习翻转/逐级取值/
//! 出生回退三件），行为面 w3sim combat 域锁定。

use super::WorldBackend;
use w3objdata::id_lookup;

impl WorldBackend {
    /// 画像注入（with_abilities → set_crit_profiles 委托）：逐级入表
    /// （索引 = 级-1；越界钳 4 级槽）
    pub(crate) fn install_crit_profiles(&mut self, profiles: Vec<w3jassvm::CritProfileWire>) {
        self.crit_profiles.clear();
        for p in profiles {
            let idx = (p.level as usize).saturating_sub(1).min(3);
            self.crit_profiles.entry(p.ability).or_default()[idx] = Some((p.chance, p.multiplier));
        }
    }

    /// 学习同步（ability_learned 委托）：非暴击族不动装配（学习暴击才
    /// 占槽——假设档）；后学覆盖先学与出生源（多源叠加规则未证）
    pub(crate) fn note_ability_learned(&mut self, world: u32, ability: i32, level: u8) {
        if !self.crit_profiles.contains_key(&ability) {
            return;
        }
        self.learned_crit.insert(world, (ability, level));
        self.refresh_crit(world);
    }

    /// 遗忘同步（ability_forgotten 委托）：只摘匹配槽的学习源（遗忘
    /// 别的技能不动暴击装配），摘后重算回出生源
    pub(crate) fn note_ability_forgotten(&mut self, world: u32, ability: i32) {
        if self
            .learned_crit
            .get(&world)
            .is_some_and(|&(a, _)| a == ability)
        {
            self.learned_crit.remove(&world);
            self.refresh_crit(world);
        }
    }

    /// abilList × 暴击表 → 出生源画像：首中即取（多暴击源叠加规则
    /// 未实证，v1 单源假设档）；出生面恒 1 级槽（uabi 入册同款）。
    /// 侧表查表走 id_lookup（跨源小写 id × 怪癖族目录键 casing 回退）
    pub(crate) fn crit_of(&self, typeid: i32) -> Option<w3sim::CritProfile> {
        let list = id_lookup(&self.unit_abilities, &typeid.to_be_bytes())?;
        let slots = list
            .iter()
            .find_map(|a| self.crit_profiles.get(&i32::from_be_bytes(*a)))?;
        let (chance, multiplier) = slots[0]?; // 出生面恒 1 级槽
        Some(w3sim::CritProfile { chance, multiplier })
    }

    /// 学习型刀的重算落点：学习槽（逐级取值）优先，无则回出生缓存；
    /// 落世界换装（Def.crit 入哈希——140 刀先例）
    fn refresh_crit(&mut self, world: u32) {
        let profile = match self.learned_crit.get(&world) {
            Some(&(ability, level)) => {
                let idx = (level as usize).saturating_sub(1).min(3);
                self.crit_profiles
                    .get(&ability)
                    .and_then(|slots| slots[idx])
                    .map(|(chance, multiplier)| w3sim::CritProfile { chance, multiplier })
            }
            None => self.born_crit.get(&world).copied().flatten(),
        };
        self.world_mut().set_crit_profile(world, profile);
    }
}
