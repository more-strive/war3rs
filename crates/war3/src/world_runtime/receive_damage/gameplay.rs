// ── GamePlay 常量两级 getter（FUN_6f02a4b0 结构转录） ────────────────────

use super::*;
use crate::profile::{self, Document, Section};

/// GamePlay 常量源（FUN_6f02a4b0 两级结构；表内容=运行期数据=实现方供给）。
pub trait GamePlaySource {
    /// FUN_6f021fb0 自定义表在场（[+4]/[+8] 非零任一）。
    fn custom_table_present(&self) -> bool;
    /// FUN_6f022250 命中（非零）→FUN_6f0221d0 读；None=miss（回落默认表）。
    fn custom_read(&self, key: &str, index: u32) -> Option<f32>;
    /// FUN_6f18b070 默认表读；None=缺省（引擎缺省值 0.0=DAT_6fbb81d4）。
    fn default_read(&self, key: &str, index: u32) -> Option<f32>;
}

/// E-0240 班 J：生效安装档与地图 `war3mapMisc.txt` 的两级数值表。
#[derive(Debug)]
pub struct GameplayMisc {
    base: Document,
    map: Option<Document>,
}

impl GameplayMisc {
    pub fn parse(base: &str, map: Option<&str>) -> Self {
        Self {
            base: profile::parse(base.as_bytes()),
            map: map.map(|text| profile::parse(text.as_bytes())),
        }
    }
}

impl GamePlaySource for GameplayMisc {
    fn custom_table_present(&self) -> bool {
        self.map.is_some()
    }

    fn custom_read(&self, key: &str, index: u32) -> Option<f32> {
        read_misc(self.map.as_ref()?.section("Misc")?, key, index)
    }

    fn default_read(&self, key: &str, index: u32) -> Option<f32> {
        read_misc(self.base.section("Misc")?, key, index)
    }
}

fn read_misc(section: &Section, key: &str, index: u32) -> Option<f32> {
    let values = section.values(key);
    if values.is_empty() {
        return None;
    }
    // 0x6f18b070 预置零。命中键后的索引越界仍以零结束本次查询。
    Some(
        values
            .get(index as usize)
            .and_then(|value| value.trim().parse().ok())
            .unwrap_or(0.0),
    )
}

/// FUN_6f02a4b0 转录：自定义表在场∧命中→自定义值；否则默认表；缺省 0.0。
pub fn gameplay_constant(src: &dyn GamePlaySource, key: &str, index: u32) -> f32 {
    if src.custom_table_present() {
        if let Some(v) = src.custom_read(key, index) {
            return v;
        }
    }
    src.default_read(key, index).unwrap_or(0.0)
}

/// DamageBonus/Ethereal 惰初始化缓存（FUN_6f64d7f0：DAT_6fb69e6c 一次性旗——
/// 首查全量填充后不再刷新；表基 0x6fbec368 平坦 56 项+0x6fbec34c 七槽乱序带）。
#[derive(Debug, Clone, PartialEq)]
pub struct BonusCache {
    initialized: bool,
    /// 展平表：`flat[attack_class*8 + armor_idx]`（原版 `[base][armor_idx+class*8]`）。
    flat: [f32; 56],
    /// Ethereal 槽带（按 attacktype 直索引；槽序=乱序映射后的内存像）。
    ethereal: [f32; 7],
}

impl Default for BonusCache {
    fn default() -> Self {
        BonusCache {
            initialized: false,
            flat: [0.0; 56],
            ethereal: [0.0; 7],
        }
    }
}

/// EtherealDamageBonus 乱序槽映射（班I 伪码逐行）：cfg0→槽1/1→2/2→3/3→4/4→5/
/// 5→0/6→6（槽=attacktype 直索引位）。
const ETHEREAL_CFG_TO_SLOT: [usize; 7] = [1, 2, 3, 4, 5, 0, 6];

/// 七类 DamageBonus 键（班I 伪码逐名）。
const DAMAGE_BONUS_KEYS: [&str; 7] = [
    "DamageBonusSpells",
    "DamageBonusNormal",
    "DamageBonusPierce",
    "DamageBonusSiege",
    "DamageBonusMagic",
    "DamageBonusChaos",
    "DamageBonusHero",
];

impl BonusCache {
    /// 惰初始化（一次性：DAT_6fb69e6c 旗形——首查填充 56+7 项，后续读缓存）。
    fn ensure(&mut self, gameplay: &dyn GamePlaySource) {
        if self.initialized {
            return;
        }
        for (class, key) in DAMAGE_BONUS_KEYS.iter().enumerate() {
            for idx in 0..8u32 {
                self.flat[class * 8 + idx as usize] = gameplay_constant(gameplay, key, idx);
            }
        }
        for (cfg, slot) in ETHEREAL_CFG_TO_SLOT.iter().enumerate() {
            self.ethereal[*slot] = gameplay_constant(gameplay, "EtherealDamageBonus", cfg as u32);
        }
        self.initialized = true;
    }

    /// 已初始化？（审计面——ensure 由查表路径自驱）。
    pub fn is_initialized(&self) -> bool {
        self.initialized
    }

    /// FUN_6f64d7f0 查表：`[0x6fbec368][armor_idx + attack_class*8]`。
    ///
    /// attack_class=packet.attack_type（入口域 0..7；开放点 R-RD-2）。armor_idx
    /// （unit+0xE4）=无界运行期值：idx<0 或 ≥56=原版野读域→结构化拒绝；
    /// 56 内跨界（如 armor_idx=9 读到 Normal 带）按平坦表如实承载。
    pub fn damage_bonus(
        &mut self,
        gameplay: &dyn GamePlaySource,
        armor_idx: i32,
        attack_class: u32,
    ) -> Result<f32, NumericRefusal> {
        self.ensure(gameplay);
        let idx = armor_idx as i64 + attack_class as i64 * 8;
        if idx < 0 || idx >= 56 {
            return Err(NumericRefusal::DamageBonusIndexOutOfRange { index: idx });
        }
        Ok(self.flat[idx as usize])
    }

    /// Ethereal 槽带查表：`[0x6fbec34c + attacktype*4]`；attacktype=7 越出七槽
    /// 带读 0x6fbec368=平坦表首项（原版内存布局如实承载）。
    pub fn ethereal_bonus(&mut self, gameplay: &dyn GamePlaySource, attack_class: u32) -> f32 {
        self.ensure(gameplay);
        match attack_class {
            0..=6 => self.ethereal[attack_class as usize],
            _ => self.flat[0],
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{gameplay_constant, GameplayMisc};

    #[test]
    fn custom_key_hides_all_default_indices() {
        let misc = GameplayMisc::parse(
            "[Misc]\nDefenseArmor=0.06\nDamageBonusNormal=1,1.5",
            Some("[Misc]\ndamagebonusnormal=1.25"),
        );
        assert_eq!(gameplay_constant(&misc, "DefenseArmor", 0), 0.06);
        assert_eq!(gameplay_constant(&misc, "DamageBonusNormal", 0), 1.25);
        assert_eq!(gameplay_constant(&misc, "DamageBonusNormal", 1), 0.0);
        assert_eq!(gameplay_constant(&misc, "Missing", 0), 0.0);
    }
}
