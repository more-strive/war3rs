//! 英雄初始状态的对象数据装配（E-0308 Q1/Q3/Q4/Q5 消费；纯消费零新取证）。
//!
//! 引擎 `CAbilityHero` 安装器 `0x6f50b930` 的字段来源已在 E-0308 Q1 锁定：
//! - 三围基础/成长取 `UnitBalance.slk`（`STR/AGI/INT/STRplus/AGIplus/INTplus`）；
//! - 主属性取 `UnitBalance.slk::Primary`（[`PrimaryAttr::from_slk_str`]）；
//! - `heroAbilList`（`UnitAbilities.slk`，MetaData 键 `uhab`）按分隔符 `" ,-_"`
//!   拆分，最多 5 槽填入 `+0x0f4..+0x104`；每槽最大等级/基础需求等级/跳级步长
//!   取 `AbilityDef+0x3c/+0x40/+0x44`（E-0333 段二字段映射：`levels`/`reqLevel`/
//!   `levelSkip`）；
//! - `Setup` 置能力标志 bit7 (`0x80`) 且技能点初值 `min(1, sum(max_lv))`。
//! - 复活初值 `mana0` 取对象库 `UnitBalance.slk::mana0`（E-0308 Q5
//!   `Unit_ReviveFinalize → FUN_6f67cec0(type_id)`，缺省 100.0）；人口占用取
//!   `UnitBalance.slk::fused`（`ufoo`，Q5 人口上限门 `Unit_GetFoodUsed`）。
//!
//! 显式未决/UNPROVEN 边界（不猜测填补）：
//! - `Setup` 安装器体级执行序未逐指令转录；本模块只装配 E-0308 Q1 明确列出处
//!   的字段，`level_0based`/`xp` 保持构造器初值 0，`derived_cache` 保持空
//!   （衍生刷新 `0x6f50cfa0` 在创建站的调用未取）；
//! - `max_life` 保留 `HeroState::default()` 占位值：`ReviveHero` 所需的是
//!   `vt+0x130` 的完整最大生命（含 Str 加成），对象面 `uhpm` 只是基础值，
//!   且单位最大生命初始化链未逐站取证，故不把 `uhpm` 冒充完整最大生命；
//! - 称谓索引/后缀（`proper_name_idx/suffix`）分配器 `0x6f26c800` 未展开（U-H1）；
//! - 技能定义缺行/缺格按 `0` 如实承载（`Setup` 直读 AbilityDef 字段，不套
//!   `GetMaxLevel` 的无效回退 1）；
//! - 生成站只装配 `HeroState`，不创建运行期能力实例（`hero_learned_abilities`
//!   与 `spell_abilities` 仍由后续学习/挂接链产生）。

use std::collections::BTreeMap;

use crate::objability::AbilityObjDb;
use crate::objdb::{FieldValue, UnitObjDb};
use crate::objinfo::resolve_unit_obj_fields;
use crate::objtxt::TxtObjectTable;

use super::{is_hero_unit_id, HeroAbilitySlot, PrimaryAttr};

/// `AbilityMetaData` LE 键形（`objability::cc` 同构）。
const fn cc(s: &str) -> u32 {
    let b = s.as_bytes();
    u32::from_le_bytes([b[0], b[1], b[2], b[3]])
}

/// 单个英雄类型的初始状态档案（对象数据→`HeroState` 的纯数据载体）。
#[derive(Debug, Clone, PartialEq)]
pub struct HeroSetupProfile {
    /// 主属性（`upra`；缺格回退 `Str`，与 `from_slk_str` 语义一致）。
    pub primary_attr: PrimaryAttr,
    /// `ustr` 初始力量。
    pub strength: i32,
    /// `uagi` 初始敏捷。
    pub agility: i32,
    /// `uint` 初始智力。
    pub intellect: i32,
    /// `ustp` 每级力量成长。
    pub str_plus: f32,
    /// `uagp` 每级敏捷成长。
    pub agi_plus: f32,
    /// `uinp` 每级智力成长。
    pub int_plus: f32,
    /// `uhab` 拆出的 5 槽技能定义（空槽＝[`HeroAbilitySlot::empty`]）。
    pub ability_slots: [HeroAbilitySlot; 5],
    /// `umpi` 初始法力（复活初值；缺格回退 `HeroState::default().mana0`）。
    pub mana0: f32,
    /// `ufoo` 人口占用（缺格回退 `HeroState::default().food_used`）。
    pub food_used: i32,
}

/// 英雄初始状态表（键＝fourCC 大端 u32，与 `UnitRecord::unit_id` 同形）。
#[derive(Debug, Clone, PartialEq, Default)]
pub struct HeroSetupTable {
    profiles: BTreeMap<u32, HeroSetupProfile>,
}

impl HeroSetupTable {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn insert(&mut self, unit_id: u32, profile: HeroSetupProfile) {
        self.profiles.insert(unit_id, profile);
    }

    pub fn get(&self, unit_id: u32) -> Option<&HeroSetupProfile> {
        self.profiles.get(&unit_id)
    }

    pub fn len(&self) -> usize {
        self.profiles.len()
    }

    pub fn is_empty(&self) -> bool {
        self.profiles.is_empty()
    }

    pub fn iter(&self) -> impl Iterator<Item = (&u32, &HeroSetupProfile)> {
        self.profiles.iter()
    }
}

fn field_u32(v: FieldValue) -> u32 {
    match v {
        FieldValue::Int(i) if i >= 0 => i as u32,
        FieldValue::Real(r) if r.is_finite() && r >= 0.0 => r as u32,
        FieldValue::Str(b) => std::str::from_utf8(&b)
            .ok()
            .and_then(|s| s.trim().parse::<u32>().ok())
            .unwrap_or(0),
        _ => 0,
    }
}

/// `heroAbilList` 按 `" ,-_"` 拆分（E-0308 Q1 `Setup` 分隔符），取前 5 个
/// 4 字节 fourCC。
pub fn split_hero_abil_list(raw: &str) -> [u32; 5] {
    let mut out = [0u32; 5];
    let mut idx = 0usize;
    for seg in raw.split(|c: char| matches!(c, ' ' | ',' | '-' | '_')) {
        if idx >= out.len() {
            break;
        }
        let b = seg.as_bytes();
        if b.len() == 4 {
            out[idx] = u32::from_be_bytes([b[0], b[1], b[2], b[3]]);
            idx += 1;
        }
    }
    out
}

/// 从生效对象库构建英雄初始状态表：遍历 `UnitBalance` 行键中
/// [`is_hero_unit_id`] 为真的行，逐行读取 `UnitObjFields`（`upra`/三围/成长/
/// `umpi`/`ufoo`）、`uhab` 与 `AbilityData` 的 `alev`/`arlv`/`alsk`。
pub fn build_hero_setup_table(
    unit_db: &UnitObjDb,
    ability_db: &AbilityObjDb,
    profile: &TxtObjectTable,
) -> HeroSetupTable {
    let mut table = HeroSetupTable::new();
    let Some(balance) = unit_db.band("UnitBalance") else {
        return table;
    };
    let defaults = super::HeroState::default();
    let row_keys: Vec<Vec<u8>> = balance.row_keys().map(|k| k.to_vec()).collect();
    for key in row_keys {
        if key.len() != 4 {
            continue;
        }
        let unit_id = u32::from_be_bytes([key[0], key[1], key[2], key[3]]);
        if !is_hero_unit_id(unit_id) {
            continue;
        }
        let Some(fields) = resolve_unit_obj_fields(&key, unit_db, profile) else {
            continue;
        };
        let abil_raw = match unit_db.field_with_profile(&key, cc("uhab"), profile) {
            Ok(FieldValue::Str(b)) => std::str::from_utf8(&b).unwrap_or("").to_string(),
            _ => String::new(),
        };
        let ids = split_hero_abil_list(&abil_raw);
        let mut ability_slots = [HeroAbilitySlot::empty(); 5];
        for (i, id) in ids.into_iter().enumerate() {
            if id == 0 {
                continue;
            }
            let id_bytes = id.to_be_bytes();
            let max_level = match ability_db.standard_field(&id_bytes, cc("alev")) {
                Ok(v) => field_u32(v),
                Err(_) => 0,
            };
            let req_level = match ability_db.standard_field(&id_bytes, cc("arlv")) {
                Ok(v) => field_u32(v),
                Err(_) => 0,
            };
            let level_skip = match ability_db.standard_field(&id_bytes, cc("alsk")) {
                Ok(v) => field_u32(v),
                Err(_) => 0,
            };
            ability_slots[i] = HeroAbilitySlot::new(id, max_level, req_level, level_skip);
        }
        let profile = HeroSetupProfile {
            primary_attr: fields.primary.unwrap_or(PrimaryAttr::Str),
            strength: fields.strength.unwrap_or(0),
            agility: fields.agility.unwrap_or(0),
            intellect: fields.intellect.unwrap_or(0),
            str_plus: fields.str_plus.unwrap_or(0.0),
            agi_plus: fields.agi_plus.unwrap_or(0.0),
            int_plus: fields.int_plus.unwrap_or(0.0),
            ability_slots,
            mana0: fields.mana0.unwrap_or(defaults.mana0),
            food_used: fields.food_used.unwrap_or(defaults.food_used),
        };
        table.insert(unit_id, profile);
    }
    table
}
