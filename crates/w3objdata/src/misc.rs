//! war3mapMisc.txt（gameplay constants）最小消费面——3.5 英雄循环只取
//! XP 相关键。INI 骨架（`[Misc]` 段 + `key=value`）复用 profile.rs 同款
//! 容错：未知键忽略、坏值跳过（None = 键缺席，消费方走默认）。
//!
//! 语料锚（DotA 6.83d，2026-11-04 提取实证）：
//! - `NeedHeroXP=200,500,900,…,32400`（24 值，升到 2..=25 级所需累计 XP）
//! - `HeroExpRange=0.0`（**DotA 把引擎邻近分摊关了**——XP 分发是它的脚本
//!   系统的职责；引擎侧如实惰性，不与脚本双发）
//!
//! 其余键记档不解析（消费刀标注）：
//! - `DamageBonus{Magic,Normal,Pierce,Siege,Chaos}` 攻甲乘数表——与 3.6a
//!   硬编码表**逐列吻合**（Normal 克 Medium 1.5 / Pierce 克 Light 2.0 /
//!   Siege 克 Fortified 1.5 / Magic 克 Heavy 2.0），3.6a 社区表就此获得
//!   真图实证；换表消费归 3.6 后续
//! - `StrHitPointBonus/IntManaBonus/AgiDefenseBonus/…AttrBonus` 三围换算
//!   键——喂 3.3 属性→战斗数值
//! - `Revive*Factor/HeroAwaken*` 复活时长/资源键——喂 3.5 复活管线
//! - `MaxHeroLevel/MaxUnitLevel`（DotA 均 25——≠25 的表当前不支持）

/// gameplay constants 的 XP 消费面（解析自 war3mapMisc.txt）
#[derive(Debug, Clone, Default, PartialEq)]
pub struct MiscData {
    /// NeedHeroXP：升到 2..=25 级所需累计 XP（24 值；宿主经
    /// `Interp::set_hero_xp_thresholds` 注入换表）
    pub hero_xp_needed: Option<Vec<i32>>,
    /// HeroExpRange：引擎邻近分摊圈半径（DotA=0.0 → 引擎分摊惰性）
    pub hero_xp_range: Option<f32>,
}

impl MiscData {
    pub fn parse(bytes: &[u8]) -> Self {
        let mut data = Self::default();
        for line in String::from_utf8_lossy(bytes).lines() {
            let Some((k, v)) = line.split_once('=') else {
                continue;
            };
            match k.trim() {
                "NeedHeroXP" => {
                    data.hero_xp_needed = Some(
                        v.split(',')
                            .filter_map(|s| s.trim().parse::<i32>().ok())
                            .collect(),
                    );
                }
                "HeroExpRange" => {
                    if let Ok(r) = v.trim().parse::<f32>() {
                        data.hero_xp_range = Some(r);
                    }
                }
                _ => {}
            }
        }
        data
    }
}

#[cfg(test)]
mod tests;
