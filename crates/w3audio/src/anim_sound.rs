//! 动画声音表（A3d）：`AnimSounds.slk` + `AnimLookups.slk` → 战斗声。
//!
//! §4.6 考古（2026-11-06）的兑现：**死亡声/施法弹道声不在
//! `UnitAckSounds`**（A3a 定案），在 `AnimSounds`（594 行，schema 与
//! UnitAckSounds 同族——15 列，直接复用 [`sound_table::SoundTable`]）。
//! 行键 = `<基名><动画事件>`：`FootmanDeath`、`HeroPaladinDeath`（英雄形
//! `Hero<名>Death`）、`<Label>Launch/Impact`（弹道）、`<基名>Attack1/2`
//! （出手，近战 `MeleeAttack`/远程 `MissileAttack` 变体）。
//!
//! `AnimLookups.slk`（614 行 × 3 列）是**技能 4CC → AnimSounds 基名**的
//! 映射层（`ABLO` → `Bloodlust`）——施法声链的钥匙：技能 4CC → 基名 →
//! `<基名>Launch/Impact`。
//!
//! 攻击命中声不在此表——按「攻方武器音 × 受方材质」拼名查
//! `UnitCombatSounds.slk`（A3b 的 [`crate::unit_sound::UnitSoundTable::attack`]）。

use std::collections::BTreeMap;

use crate::sound_table::{SoundEntry, SoundTable};

/// 两表在 MPQ 里的路径（`w3cli` 抽取用；本模块只吃字节）
pub const SLK_PATH: &str = "UI\\SoundInfo\\AnimSounds.slk";
pub const LOOKUPS_SLK_PATH: &str = "UI\\SoundInfo\\AnimLookups.slk";

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("AnimSounds 解析失败：{0}")]
    Sounds(#[from] crate::sound_table::Error),
    #[error("{LOOKUPS_SLK_PATH} 缺表头列 `{0}`")]
    MissingLookupColumn(&'static str),
    #[error("AnimLookups 解析失败：{0}")]
    Lookups(#[from] w3formats::FormatError),
}

/// 动画声音 + 4CC 映射的合体表
#[derive(Debug, Default)]
pub struct AnimSoundTable {
    sounds: SoundTable,
    /// 技能/事件 4CC（如 `ABLO`）→ AnimSounds 行基名（如 `Bloodlust`）
    lookups: BTreeMap<String, String>,
}

impl AnimSoundTable {
    /// 两表字节 → 合体表。AnimSounds 走 [`SoundTable::from_slk_at`]（同
    /// schema 复用，报错带真路径）；AnimLookups 只取两列（忽略 InBeta）。
    pub fn from_slk(sounds: &[u8], lookups: &[u8]) -> Result<AnimSoundTable, Error> {
        let sounds = SoundTable::from_slk_at(SLK_PATH, sounds)?;
        let slk = w3formats::slk::Slk::parse(lookups)?;
        let headers: Vec<String> = slk.header().into_iter().map(|(_, n)| n).collect();
        if !headers.iter().any(|h| h == "SoundLabel") {
            return Err(Error::MissingLookupColumn("SoundLabel"));
        }
        // by_key 以首列（AnimSoundEvent）为键且不进内层 map——事件值就是键本身
        let mut map = BTreeMap::new();
        for (ev, row) in slk.by_key() {
            let Some(label) = row.get("SoundLabel").map(|c| c.as_str()) else {
                continue;
            };
            if !ev.is_empty() && !label.is_empty() {
                map.insert(ev.clone(), label.to_string());
            }
        }
        Ok(AnimSoundTable {
            sounds,
            lookups: map,
        })
    }

    pub fn len(&self) -> usize {
        self.sounds.len()
    }

    pub fn is_empty(&self) -> bool {
        self.sounds.is_empty()
    }

    /// 单位死亡声：`<声音集基名>Death`（大小写不敏感——A3b 定案 19 个
    /// 绑定与行键差在大小写，两表同族沿用）。英雄形 `Hero<名>Death`
    /// 由声音集基名天然携带（`HeroPaladin` 基名 + `Death` 后缀）。
    pub fn death(&self, sound_set: &str) -> Option<&SoundEntry> {
        self.sounds.get_ci(&format!("{sound_set}Death"))
    }

    /// 技能 4CC → AnimSounds 基名（施法声链第一跳）
    pub fn label(&self, fourcc: &str) -> Option<&str> {
        self.lookups.get(fourcc).map(String::as_str)
    }

    /// 施法发射声：基名 + `Launch`（弹道出手）
    pub fn launch(&self, label: &str) -> Option<&SoundEntry> {
        self.sounds.get_ci(&format!("{label}Launch"))
    }

    /// 施法命中声：基名 + `Impact`（弹道落地）
    pub fn impact(&self, label: &str) -> Option<&SoundEntry> {
        self.sounds.get_ci(&format!("{label}Impact"))
    }

    /// 出手声·类未知降级口（`<基名>Attack1`，近战 `MeleeAttack1`/远程
    /// `MissileAttack1` 变体）：不知武器类时先试 `Melee`、再 `Missile`、
    /// 再裸 `Attack1`。知类请走 [`AnimSoundTable::attack_swing_class`]
    /// （出手声分档窗的精确口）。
    pub fn attack_swing(&self, sound_set: &str) -> Option<&SoundEntry> {
        for name in [
            format!("{sound_set}MeleeAttack1"),
            format!("{sound_set}MissileAttack1"),
            format!("{sound_set}Attack1"),
        ] {
            if let Some(e) = self.sounds.get_ci(&name) {
                return Some(e);
            }
        }
        None
    }

    /// 出手声·变体查询（出手声分档窗，**语料翻案后语义**）：变体类由
    /// 消费者传。**语料实证（真表全量，2026-11-08）**：类行全表仅
    /// AncientProtector 一家（`MeleeAttack1/MeleeAttack2/ MissileAttack`
    /// ——无数字！双攻击槽建筑的槽位选音），裸 `<set>Attack1/2`
    /// （32+13 行）是绝对主流，`MissileAttack1` 形零存在——§4.6「近战
    /// MeleeAttack1/远程 MissileAttack1 变体」假设推翻。故本查询的
    /// 真实语义 = **双攻击单位按槽位/变体选音**：ranged=true 优先
    /// `{set}MissileAttack`（语料形，无数字）、false 优先
    /// `{set}MeleeAttack1`，类行缺席回退裸 `{set}Attack1`（主流路径）。
    /// 引擎选音真判据（槽位/动画事件映射）挂真机/REA，本层只做查表。
    pub fn attack_swing_class(&self, sound_set: &str, ranged: bool) -> Option<&SoundEntry> {
        let (class, bare) = if ranged {
            ("MissileAttack", "Attack1")
        } else {
            ("MeleeAttack1", "Attack1")
        };
        self.sounds
            .get_ci(&format!("{sound_set}{class}"))
            .or_else(|| self.sounds.get_ci(&format!("{sound_set}{bare}")))
    }

    /// AnimSounds 任意行（大小写不敏感）——调试/验收口
    pub fn get(&self, name: &str) -> Option<&SoundEntry> {
        self.sounds.get_ci(name)
    }
}

#[cfg(test)]
mod tests;
