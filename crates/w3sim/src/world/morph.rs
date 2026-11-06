//! 变身形态域（幻象/变身勘察切片③）：AEme 族施法 → 施法者
//! UnitDefinition 换装 + 寿命 tick 回归。
//!
//! 换装 = 定义整体替换——攻速/射程/移速/血魔上限等派生面全走既有
//! 管线（`definition()` 单点事实源）；哈希经 `unit_definition.hash()`
//! 自动可分（hash.rs 既有纪律），本域另计寿命态（决定回归时刻）。
//!
//! v1 假设档（记档待真机终审）：血/魔按上限钳位（原版按百分比换算）；
//! `DataA` 回归形码不消费（回归 = 施法前快照，链式变身取最近快照）；
//! 变身期间死亡按变身形态结算（无打断/无提前回归）。

use crate::EntityId;
use crate::entity::{MorphState, UnitDefinition};

use super::World;

/// 已解析的变身画像（桥按 AEme 族逐级注册；定义解析在桥——
/// UnitCatalog 持有方，世界零数据依赖）
#[derive(Debug, Clone, PartialEq)]
pub struct MorphProfile {
    /// 变形态定义（全组数值列：攻速/射程/血魔上限/移速…）
    pub def: UnitDefinition,
    /// 持续 tick（HeroDur 秒换算）
    pub duration: u32,
}

impl World {
    /// 注册变身画像（serve 装配期；同键覆盖）
    pub fn register_morph_profile(&mut self, ability: i32, level: u8, profile: MorphProfile) {
        self.morph_profiles.insert((ability, level), profile);
    }

    /// 换装：存当前定义为回归快照、替换为变身定义、hp/mana 钳新上限
    pub fn morph_unit(&mut self, id: EntityId, profile: &MorphProfile) -> bool {
        let Some(e) = self.entities.iter_mut().find(|e| e.id == id) else {
            return false;
        };
        let revert = e.unit_definition;
        e.hp = e.hp.min(profile.def.base.max_hp);
        e.mana = e.mana.min(profile.def.max_mana);
        e.unit_definition = Some(profile.def);
        e.morph = Some(MorphState {
            remaining: profile.duration,
            revert,
        });
        true
    }

    /// Effect 相位挂钩（cast.rs）：注册了画像的技能在效果拍换装施法者
    pub(crate) fn apply_cast_morph(&mut self, caster: EntityId, ability: i32, level: u8) {
        if let Some(p) = self.morph_profiles.get(&(ability, level)).cloned() {
            self.morph_unit(caster, &p);
        }
    }
}

/// timers 拍（step 内与 recloak/buff 同段）：寿命递减，归零回归快照
/// ——buff::tick_down 同款自由函数形
pub(crate) fn tick(world: &mut World) {
    for e in &mut world.entities {
        let Some(m) = &mut e.morph else {
            continue;
        };
        m.remaining = m.remaining.saturating_sub(1);
        if m.remaining > 0 {
            continue;
        }
        let revert = m.revert;
        e.morph = None;
        match revert {
            Some(def) => {
                e.hp = e.hp.min(def.base.max_hp);
                e.mana = e.mana.min(def.max_mana);
                e.unit_definition = Some(def);
            }
            None => e.unit_definition = None,
        }
    }
}
