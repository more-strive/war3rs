//! war3mapMisc.txt（gameplay constants）最小消费面——3.5 英雄循环只取
//! XP 相关键。INI 骨架（`[Misc]` 段 + `key=value`）复用 profile.rs 同款
//! 容错：未知键忽略、坏值跳过（None = 键缺席，消费方走默认）。
//!
//! 语料锚（DotA 6.83d，2026-11-04 提取实证）：
//! - `NeedHeroXP=200,500,900,…,32400`（24 值，升到 2..=25 级所需累计 XP）
//! - `HeroExpRange=0.0`（**DotA 把引擎邻近分摊关了**——XP 分发是它的脚本
//!   系统的职责；引擎侧如实惰性，不与脚本双发）
//!
//! **底表加载语义（2026-11-04 实测勘误）**：`Units\MiscData.txt` 在
//! War3Patch.mpq 里是 **44 键稀疏覆盖**（war3.mpq 底表 92 键）——按
//! 「后开归档整文件命中」读会丢掉 53 个键（含 `DefenseArmor`）。底表探针
//! 按加载序**合并键**（引擎内部是键合并还是缺键走内置默认，本机不可区分，
//! 记假设档）；见 `misc/tests.rs::game_misc_defense_armor_corpus`。
//!
//! 已解析键：
//! - `DefenseArmor=0.06`（正甲减伤系数 A·x/(1+A·x)；负甲公式的 0.94 =
//!   1−x 同源）——3.6a 硬编码常量的数据真值源；换表消费归 3.6 后续
//!
//! 其余键记档不解析（消费刀标注）：
//! - `DamageBonus{Magic,Normal,Pierce,Siege,Chaos}` 攻甲乘数表——与 3.6a
//!   硬编码表**逐列吻合**（Normal 克 Medium 1.5 / Pierce 克 Light 2.0 /
//!   Siege 克 Fortified 1.5 / Magic 克 Heavy 2.0），3.6a 社区表就此获得
//!   真图实证；换表消费归 3.6 后续
//! - 三围加成键族**已接**（八键，3.5 三围换算数据半边；DotA 覆盖层
//!   实测 ≠ 原版缺省——StrHitPointBonus 19（1.27 底表 25）、IntManaBonus 13
//!   （底表 15）、AgiDefenseBase -1.0（底表 -2.0，负底是原版机制）——走
//!   覆盖层的必要性实证）。regen/攻速三键消费已挂管线（96 刀：世界回复拍
//!   + 攻速缩放，见 w3bridge/definition.rs）
//! - `Revive*Factor/HeroAwaken*` 复活时长/资源键——喂 3.5 复活管线
//! - `MaxHeroLevel/MaxUnitLevel`（DotA 均 25——≠25 的表当前不支持）

/// gameplay constants 的消费面（解析自 war3mapMisc.txt）
#[derive(Debug, Clone, Default, PartialEq)]
pub struct MiscData {
    /// NeedHeroXP：升到 2..=25 级所需累计 XP（24 值；宿主经
    /// `Interp::set_hero_xp_thresholds` 注入换表）
    pub hero_xp_needed: Option<Vec<i32>>,
    /// HeroExpRange：引擎邻近分摊圈半径（DotA=0.0 → 引擎分摊惰性）
    pub hero_xp_range: Option<f32>,
    /// DefenseArmor：护甲减伤系数（正甲 `A·x/(1+A·x)`；负甲 `2-(1-x)^(-A)`；
    /// 1.27 底表 0.06、DotA 未覆盖时沿用）。3.6a 公式常量的数据真值源
    pub defense_armor: Option<f32>,
    /// StrHitPointBonus：每点力量加 HP（DotA=19.0；1.27 底表=25.0，
    /// `game_misc_defense_armor_corpus` 锁）。消费侧默认值换表归 3.5 后续
    pub str_hit_point_bonus: Option<f32>,
    /// StrRegenBonus：每点力量加 HP 回复（DotA=0.03；回复管线未接）
    pub str_regen_bonus: Option<f32>,
    /// AgiDefenseBase：敏捷护甲底（DotA=-1.0；1.27 底表=-2.0——负底是
    /// 原版就有的，DotA 只是调浅，非"特有"）
    pub agi_defense_base: Option<f32>,
    /// AgiDefenseBonus：每点敏捷加护甲（DotA=0.14）
    pub agi_defense_bonus: Option<f32>,
    /// AgiAttackSpeedBonus：每点敏捷加攻速系数（DotA=0.01；攻速管线未接）
    pub agi_attack_speed_bonus: Option<f32>,
    /// AgiMoveBonus：每点敏捷加移速（DotA=0.0 即关）
    pub agi_move_bonus: Option<f32>,
    /// IntManaBonus：每点智力加 MP（DotA=13.0；1.27 底表=15.0）
    pub int_mana_bonus: Option<f32>,
    /// IntRegenBonus：每点智力加 MP 回复（DotA=0.04；回复管线未接）
    pub int_regen_bonus: Option<f32>,
    /// DayLength：一整个昼夜的现实秒数（1.27 底表 = War3Patch = **480**；
    /// DotA 未覆盖——图内 war3mapMisc 只有 HeroFactorXP）。世界钟推进率
    /// 真值源（24 小时 / DayLength 秒）
    pub day_length: Option<f32>,
    /// Dawn：黎明小时（底表 = 6）。夜界下沿：`t < dawn` 为夜
    pub dawn: Option<f32>,
    /// Dusk：黄昏小时（底表 = 18）。夜界上沿：`t >= dusk` 为夜
    pub dusk: Option<f32>,
    /// InvisSpeed：隐身渐隐/重隐的过渡时长（秒；底表 = War3Patch =
    /// **0.4**）。破隐重隐窗口（w3sim `CLOAK_FADE_TICKS`）的数据真值源
    /// ——底表 8 tick。语义 = 引擎全局过渡时长（社区常量表交叉 + 官方
    /// 补丁「修 Wind Walk 2/3 级渐隐时间」互证）；每技能的 transition
    /// 字段覆盖归各自画像，假设档记档
    pub invis_speed: Option<f32>,
}

/// f32 单值键的解析简写（坏值 = 键缺席路径）
fn f32_of(v: &str) -> Option<f32> {
    v.trim().parse::<f32>().ok()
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
                "HeroExpRange" => data.hero_xp_range = f32_of(v),
                "DefenseArmor" => data.defense_armor = f32_of(v),
                "StrHitPointBonus" => data.str_hit_point_bonus = f32_of(v),
                "StrRegenBonus" => data.str_regen_bonus = f32_of(v),
                "AgiDefenseBase" => data.agi_defense_base = f32_of(v),
                "AgiDefenseBonus" => data.agi_defense_bonus = f32_of(v),
                "AgiAttackSpeedBonus" => data.agi_attack_speed_bonus = f32_of(v),
                "AgiMoveBonus" => data.agi_move_bonus = f32_of(v),
                "IntManaBonus" => data.int_mana_bonus = f32_of(v),
                "IntRegenBonus" => data.int_regen_bonus = f32_of(v),
                "DayLength" => data.day_length = f32_of(v),
                "Dawn" => data.dawn = f32_of(v),
                "Dusk" => data.dusk = f32_of(v),
                "InvisSpeed" => data.invis_speed = f32_of(v),
                _ => {}
            }
        }
        data
    }
}

#[cfg(test)]
mod tests;
