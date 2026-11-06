//! 单位声音绑定（A3b）：`Units\unitUI.slk` → 「单位 → 声音集 / 武器音 / 受击材质」。
//!
//! A3a 把「声音名 → 文件名列表」打通了，但没人告诉引擎「步兵该用哪一组声音」。
//! 这层绑定在原版是 `Units\unitUI.slk` 的三列：
//!
//! - `unitSound`：`UnitAckSounds` 的**基名**（`Footman` → `FootmanWhat` 等六事件）；
//! - `weap1`/`weap2`：本单位攻击命中时放的声音名（`_` = 空）；
//! - `armor`：本单位**受击**时的材质（`Flesh`/`Wood`/`Stone`/`Metal`/`Ethereal`）。
//!
//! 攻击命中音由此拼出：**攻击者的武器音 + 目标的受击材质**——
//! `MetalMediumSlice` + `Metal` = `MetalMediumSliceMetal`，在
//! `UI\SoundInfo\UnitCombatSounds.slk` 里查。那张表与 `UnitAckSounds`
//! **同 schema**（15 列的前 13 列），所以直接复用
//! [`SoundTable::from_slk_at`]，不另写一套解析。
//!
//! # 语料事实（2026-11-06 实测，四档级联）
//!
//! - **war3 463 行 / War3x 812 行 / War3Patch 836 行**（级联最后一份 836 生效；
//!   rawcode 全部 4 字符且唯一），War3xLocal 无此表。三档 listfile 都列得出它
//!   ——但**别用 `mpq list | head` 判断有无**：输出按名排序，`UI\SoundInfo\*`
//!   那一长串会把 `Units\unitUI.slk` 挤出截断视野（本刀第一版就这么误判成
//!   「只有 War3Patch 有」，被语料锁抓住）。
//! - `unitSound` 去重 **349** 个，另有 **49 个单位为空的**（`osp1`/`osp2`/`uloc`
//!   等占位/装饰）。349 个里 **19 个与 `UnitAckSounds` 的行键只差大小写**
//!   （`WolfRider`/`Wolfrider`、`Pitlord`/`PitLord`、`murloc`/`Murloc`、
//!   `AltarofKings`/`AltarOfKings`…），**52 个精确与不敏感都查不到**——建筑、
//!   装饰物、`CityBuilding*`、彩蛋（`TerranMarine`/`Zergling`/`SammyCube`）。
//!   所以绑定查表必须走 [`SoundTable::get_event_ci`]（精确优先、再忽略大小写）：
//!   只按精确查会白丢 19 组真单位的语音。**「单位 → 语音」也不是全覆盖映射**：
//!   查不到就是没有，别回退成「随便挑一组」。
//! - 武器音共 **12 种**：`weap1` 挂 284 个单位（其余 552 个是 `_`——建筑/无
//!   攻击动画的单位），`weap2` 只出现 `AxeMediumChop`（8 个单位，砍木专用）。
//!   `armor` 5 种材质**无一空缺**，合计正好 836（Flesh 447 / Wood 219 /
//!   Stone 98 / Metal 43 / Ethereal 29）。
//! - `UnitCombatSounds.slk` **60 行**，13 个武器音 × 5 材质 = 65 组合里缺 5 个
//!   （`AxeMediumChop` 的 4 个非 Wood 组合 + `MetalLightSliceStone`）。按单位表
//!   的上界口径（本单位武器 × 全 5 材质）缺 **4** 个，全是 `AxeMediumChop*`——
//!   这个音只在砍树时响，目标材质本来就只有 Wood，见
//!   [`UnitSoundTable::combat_gaps`] 与语料锁的白名单。
//!
//! # 死亡/施法声为什么不在本模块
//!
//! `UnitAckSounds` 没有 `Death` 后缀（A3a 已记档），死亡声的时间点是 MDX
//! 事件对象（`SND*`，`w3assets::mdx::EventObject`）给的——那是**模型侧时刻表**，
//! 与本节这张「单位侧绑定表」是两条独立链路，接线刀再合。

use std::collections::{BTreeMap, BTreeSet};

use w3formats::slk::{Cell, Slk};

use crate::sound_table::{SoundEntry, SoundEvent, SoundTable};

/// 单位 UI 表在 MPQ 里的路径（war3/War3x/War3Patch 都有，级联取最后一份）
pub const SLK_PATH: &str = "Units\\unitUI.slk";

/// 单位命中音表（与 `UnitAckSounds` 同 schema，13 列）
pub const COMBAT_SLK_PATH: &str = "UI\\SoundInfo\\UnitCombatSounds.slk";

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("SLK 解析失败：{0}")]
    Slk(#[from] w3formats::FormatError),
    #[error("{SLK_PATH} 缺表头列 `{0}`")]
    MissingColumn(&'static str),
    #[error("{SLK_PATH} 没有数据行")]
    Empty,
}

/// 受击材质 = 命中音名的后缀（语料只有这 5 种，且在 `armor` 列**无空缺**）
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum ArmorMaterial {
    Ethereal,
    Flesh,
    Metal,
    Stone,
    Wood,
}

impl ArmorMaterial {
    /// 全部候选项（语料实测 5 种全出现，合计 836）
    pub const ALL: [ArmorMaterial; 5] = [
        ArmorMaterial::Ethereal,
        ArmorMaterial::Flesh,
        ArmorMaterial::Metal,
        ArmorMaterial::Stone,
        ArmorMaterial::Wood,
    ];

    /// 音名里的后缀原文（`MetalMediumSlice` + `Metal`）
    pub fn as_str(self) -> &'static str {
        match self {
            ArmorMaterial::Ethereal => "Ethereal",
            ArmorMaterial::Flesh => "Flesh",
            ArmorMaterial::Metal => "Metal",
            ArmorMaterial::Stone => "Stone",
            ArmorMaterial::Wood => "Wood",
        }
    }

    /// 文本 → 材质（**大小写敏感**：语料恒为首字母大写；未知值返回 `None`，
    /// 由调用方连同原文一起报出，不静默归到某一类）
    pub fn from_text(text: &str) -> Option<ArmorMaterial> {
        ArmorMaterial::ALL
            .iter()
            .copied()
            .find(|m| m.as_str() == text)
    }
}

/// 武器槽（`weap1` / `weap2`）
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WeaponSlot {
    Primary,
    Secondary,
}

/// 一个单位的声音绑定行
#[derive(Debug, Clone, PartialEq)]
pub struct UnitSoundRow {
    /// `unitUIID` = 单位 rawcode（4 字符，唯一）
    pub rawcode: String,
    /// `unitSound` = `UnitAckSounds` 基名；空/`_` → `None`（语料 49 个）
    pub sound_set: Option<String>,
    /// `weap1`（空/`_` → `None`）
    pub weap1: Option<String>,
    /// `weap2`（语料只出现 `AxeMediumChop`）
    pub weap2: Option<String>,
    /// `armor` 原文（未知材质时仍可读）
    pub armor_text: String,
    /// `armor` 解释（语料 836/836 可解释）
    pub armor: Option<ArmorMaterial>,
}

impl UnitSoundRow {
    /// 本单位可用的武器音（`weap1` 在前；空槽跳过）
    pub fn weapons(&self) -> impl Iterator<Item = &str> + '_ {
        [self.weap1.as_deref(), self.weap2.as_deref()]
            .into_iter()
            .flatten()
    }

    /// 取某个槽位的武器音
    pub fn weapon(&self, slot: WeaponSlot) -> Option<&str> {
        match slot {
            WeaponSlot::Primary => self.weap1.as_deref(),
            WeaponSlot::Secondary => self.weap2.as_deref(),
        }
    }
}

/// 命中音名 = 武器音 + 目标材质
///
/// 这只是拼名——**不保证表里有这一行**（65 个组合里缺 5，见模块头）。
/// 查表用 [`UnitSoundTable::attack`]。
pub fn combat_sound_name(weapon: &str, target: ArmorMaterial) -> String {
    let mut out = String::with_capacity(weapon.len() + 8);
    out.push_str(weapon);
    out.push_str(target.as_str());
    out
}

/// 单位声音绑定表（rawcode → 行）
#[derive(Debug, Clone, Default)]
pub struct UnitSoundTable {
    rows: BTreeMap<String, UnitSoundRow>,
}

impl UnitSoundTable {
    /// 从 SLK 字节解析（列名以表头为准，不按列号硬编码）
    pub fn from_slk(data: &[u8]) -> Result<UnitSoundTable, Error> {
        let slk = Slk::parse(data)?;
        let headers: Vec<String> = slk.header().into_iter().map(|(_, n)| n).collect();
        for column in ["unitUIID", "unitSound", "weap1", "weap2", "armor"] {
            if !headers.iter().any(|h| h == column) {
                return Err(Error::MissingColumn(column));
            }
        }
        let mut rows = BTreeMap::new();
        for (rawcode, row) in slk.by_key() {
            rows.insert(rawcode.clone(), UnitSoundRow::from_row(rawcode, &row));
        }
        if rows.is_empty() {
            return Err(Error::Empty);
        }
        Ok(UnitSoundTable { rows })
    }

    pub fn len(&self) -> usize {
        self.rows.len()
    }

    pub fn is_empty(&self) -> bool {
        self.rows.is_empty()
    }

    /// 按 rawcode 查（`hfoo` 步兵）
    pub fn get(&self, rawcode: &str) -> Option<&UnitSoundRow> {
        self.rows.get(rawcode)
    }

    /// 全部行（rawcode 升序）
    pub fn iter(&self) -> impl Iterator<Item = &UnitSoundRow> {
        self.rows.values()
    }

    /// 去重后的声音集名（`unitSound` 非空者，升序；语料 349 个）
    pub fn sound_sets(&self) -> BTreeSet<&str> {
        self.rows
            .values()
            .filter_map(|r| r.sound_set.as_deref())
            .collect()
    }

    /// 没有声音集的单位（语料 49 个：占位/装饰）
    pub fn units_without_sound(&self) -> impl Iterator<Item = &UnitSoundRow> + '_ {
        self.rows.values().filter(|r| r.sound_set.is_none())
    }

    /// 事件接线的正门：单位 + 事件 → 语音条目
    ///
    /// 走**大小写不敏感**查（[`SoundTable::get_event_ci`]）：19 个声音集与 ack 表
    /// 行键只差大小写，精确查会白丢（见模块头）。
    ///
    /// `None` 有三种来源，**都不该被同一个兜底掩盖**：单位不在表里 / 单位没有
    /// 声音集（49 个）/ 声音集在 `UnitAckSounds` 里没有该事件的行。需要区分时
    /// 用 [`Self::get`] + [`SoundTable::get_event_ci`] 自己走两步。
    pub fn ack<'a>(
        &self,
        ack: &'a SoundTable,
        rawcode: &str,
        event: SoundEvent,
    ) -> Option<&'a SoundEntry> {
        let base = self.get(rawcode)?.sound_set.as_deref()?;
        ack.get_event_ci(base, event)
    }

    /// 攻击命中音：本单位（按槽位取武器音）× 目标材质 → 条目
    ///
    /// 组合缺失（`AxeMediumChopFlesh` 等 5 个）→ `None`，由调用方按玩法决定
    /// 兜底（原版这几个组合在玩法里不会被要求：`AxeMediumChop` 只在砍树时响）。
    pub fn attack<'a>(
        &self,
        combat: &'a SoundTable,
        rawcode: &str,
        slot: WeaponSlot,
        target: ArmorMaterial,
    ) -> Option<&'a SoundEntry> {
        let weapon = self.get(rawcode)?.weapon(slot)?;
        combat.get(&combat_sound_name(weapon, target))
    }

    /// 诊断：单位表**会要求**、但命中音表里**没有**的组合（升序去重）
    ///
    /// 「会要求」按「本单位武器音 × 全 5 种材质」算——比真实玩法更宽（目标材质
    /// 取决于对手），所以它是上界；语料实测只漏 `AxeMediumChopFlesh` 一个。
    pub fn combat_gaps(&self, combat: &SoundTable) -> Vec<String> {
        let mut out = BTreeSet::new();
        for row in self.iter() {
            for weapon in row.weapons() {
                for material in ArmorMaterial::ALL {
                    let name = combat_sound_name(weapon, material);
                    if combat.get(&name).is_none() {
                        out.insert(name);
                    }
                }
            }
        }
        out.into_iter().collect()
    }

    /// 诊断：声音集在 `UnitAckSounds` 里没有任何行（大小写不敏感算有）
    ///
    /// 语料 **52** 个（精确查是 71，差的那 19 个只差大小写——见模块头）。
    pub fn sets_without_ack(&self, ack: &SoundTable) -> BTreeSet<&str> {
        self.sound_sets()
            .into_iter()
            .filter(|s| ack.events_ci(s).is_empty())
            .collect()
    }
}

impl UnitSoundRow {
    fn from_row(rawcode: String, row: &BTreeMap<String, Cell>) -> UnitSoundRow {
        let text = |column: &str| -> Option<String> {
            // `_` 注释格 parse 阶段已丢；空串按缺失处理（语料 49 个单位的写法）
            row.get(column)
                .map(|cell| cell.as_str().trim().to_string())
                .filter(|s| !s.is_empty())
        };
        let armor_text = text("armor").unwrap_or_default();
        UnitSoundRow {
            rawcode,
            sound_set: text("unitSound"),
            weap1: text("weap1"),
            weap2: text("weap2"),
            armor: ArmorMaterial::from_text(&armor_text),
            armor_text,
        }
    }
}

#[cfg(test)]
mod tests;
