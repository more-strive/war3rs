//! 单位对象数据信息面（SELINFO-PORTRAIT-W，2026-12-21；纯消费零新 REA job）。
//!
//! # ① 定位
//!
//! 选中单位的信息显示数据面：对象 id → [`UnitObjFields`]（信息栏/肖像区
//! 消费）。查询＝`UnitObjDb::field_with_profile`（MetaData 驱动 fourCC→带→
//! 列；Profile 虚带=txt 串表）——**列映射零硬编码**：DotA/自定义对象值全部
//! 来自语料档（地图包覆写安装链），本模块只持 fourCC 键与读取序。
//!
//! # ② 证据锚（原版文件解析数据；查库命中零重复取证）
//!
//! - **MetaData 映射**（`Units\UnitMetaData.slk` 生效档〔War3Patch 66,482B〕
//!   原版字段表，本窗机械读数）：`unam`→Profile/Name、`upro`→Profile/
//!   Propernames、`ubdg`→UnitBalance/isbldg、`ulev`→UnitBalance/level、
//!   `uhpm`→UnitBalance/HP、`umpi`→UnitBalance/mana0、`umpm`→UnitBalance/
//!   manaN、`udef`→UnitBalance/def、`udty`→UnitBalance/defType、`ustr`/
//!   `uagi`/`uint`→UnitBalance/{STR,AGI,INT}、`ustp`/`uagp`/`uinp`→
//!   UnitBalance/{STRplus,AGIplus,INTplus}、`upra`→UnitBalance/Primary、
//!   `ufma`/`ufoo`→UnitBalance/{fmade,fused}、`ugol`/`ulum`→UnitBalance/
//!   {goldcost,lumbercost}、`uaen`/`uwu1`/`ua1d`/`ua1s`/`ua1b`/`ua1t`→
//!   UnitWeapons/{weapsOn,showUI1,dice1,sides1,dmgplus1,atkType1}、
//!   `umdl`→UnitUI/file（E-0281 e0 同键）、`uarm`→UnitUI/armor。
//! - **带装载**：`UnitObjDb::load_effective`（`unitui_for_map` 先例〔E-0323
//!   OPENING-A B〕推广——地图包 `Units\<带>.slk` 在档=整档替换）。
//! - **Profile 串带**：地图包内嵌 `Units\*Strings.txt` 覆写安装链（真档读数：
//!   Campaign 113,340B 含 `[Hmbr] Name="Lord of Olympus"`；安装链 zh-CN）——
//!   merge 后表覆写（R532 先例）。
//! - **英雄主属性词法**：`PrimaryAttr::from_slk_str`（`world_runtime::hero`
//!   在档；首字母 I/i/A/a 分派）。
//!
//! # ③ 机械/语义转录说明
//!
//! 逐字段 `field_with_profile` 查询；`Unset`=格缺（引擎缺失默认值块不复制，
//! e0229 产品语义分界）；`UnknownObject`（五带全缺）＝对象不可解析 →
//! [`resolve_unit_obj_fields`] 返 `None`（调用方=结构化缺席如实）。数值读＝
//! 词法 typed（MetaData type 列驱动，objdb `lexical_value` 同源）。
//!
//! # ④ 显式未决/UNPROVEN 边界
//!
//! - `portraitModelPath`（外观定义查表值源）不在本面：Units 族六带与
//!   MetaData **均无 portrait 列**（本窗全档扫描；E-0249 L54 仅
//!   DestructableData 有 Portrait 列）——肖像模型内容缺席沿留（R649 沿留③）。
//! - TRIGSTR 串引用不换链（e0229 沿留维持）。
//! - `attack` 只装武器 1 槽（信息栏 IconDamage 单图标域；武器 2 槽沿留）。

use crate::objdb::{FieldValue, QueryError, UnitObjDb};
use crate::objtxt::TxtObjectTable;
use crate::world_runtime::hero::PrimaryAttr;

/// fourCC 字面 → MetaData 键（`MetaTable::by_id` 键形＝ID 串字节 **LE**
/// u32——objdb `MetaTable::load` 同构；与 `UnitRecord::unit_id` 的大端位型
/// 互为字节反转，两域键形不同＝在档事实）。
const fn cc(s: &str) -> u32 {
    let b = s.as_bytes();
    u32::from_le_bytes([b[0], b[1], b[2], b[3]])
}

/// Profile 串值引号剥离（对称包围 `"` 一对；ini 值面惯例承载——引擎 Profile
/// 引号语义深证沿留，值非对称/无引号＝原样）。TRIGSTR 引用原样透出
/// （e0229 沿留维持）。
fn unquote(v: String) -> String {
    let b = v.as_bytes();
    if b.len() >= 2 && b[0] == b'"' && b[b.len() - 1] == b'"' {
        return v[1..v.len() - 1].to_string();
    }
    v
}

/// 攻击武器 1 槽（UnitWeapons 带；信息栏 IconDamage 行）。
#[derive(Debug, Clone, PartialEq)]
pub struct AttackWeapon {
    /// `ua1d` dice1（骰数）。
    pub dice: i32,
    /// `ua1s` sides1（面数）。
    pub sides: i32,
    /// `ua1b` dmgplus1（基础伤害加数）。
    pub damage_plus: i32,
    /// `ua1t` atkType1（武器类型词原样）。
    pub attack_type: Option<String>,
}

/// 单位对象数据字段面（一次解析的快照；None=格缺/Unset）。
#[derive(Debug, Clone, Default, PartialEq)]
pub struct UnitObjFields {
    /// 对象 id（fourCC 大端字节；与查询入参同形）。
    pub obj_id: [u8; 4],
    /// `unam` Profile/Name（txt 串表；TRIGSTR 原样）。
    pub name: Option<String>,
    /// `upro` Profile/Propernames（英雄称谓逗号表原样）。
    pub propernames: Option<String>,
    /// `ubdg` UnitBalance/isbldg（非零=建筑——Detail 类判别数据面）。
    pub is_building: Option<bool>,
    /// `ulev` UnitBalance/level（对象基础等级）。
    pub base_level: Option<i32>,
    /// `uhpm` UnitBalance/HP（生命上限对象面；运行期 vitals 优先）。
    pub max_life: Option<f32>,
    /// `umpi` UnitBalance/mana0（初始法力）。
    pub mana0: Option<f32>,
    /// `umpm` UnitBalance/manaN（法力上限；负值=无法力域——ncop −1000000
    /// 真档读数，与肖像 MP 上限门 ≤0 同源缺席）。
    pub max_mana: Option<f32>,
    /// `udef` UnitBalance/def（基础防御）。
    pub defense: Option<i32>,
    /// `udty` UnitBalance/defType（防御类型词原样）。
    pub defense_type: Option<String>,
    /// `ustr` UnitBalance/STR。
    pub strength: Option<i32>,
    /// `uagi` UnitBalance/AGI。
    pub agility: Option<i32>,
    /// `uint` UnitBalance/INT。
    pub intellect: Option<i32>,
    /// `ustp` UnitBalance/STRplus。
    pub str_plus: Option<f32>,
    /// `uagp` UnitBalance/AGIplus。
    pub agi_plus: Option<f32>,
    /// `uinp` UnitBalance/INTplus。
    pub int_plus: Option<f32>,
    /// `upra` UnitBalance/Primary（英雄主属性词法分派）。
    pub primary: Option<PrimaryAttr>,
    /// `ufma` UnitBalance/fmade（人口产出）。
    pub food_made: Option<i32>,
    /// `ufoo` UnitBalance/fused（人口占用）。
    pub food_used: Option<i32>,
    /// `ugol` UnitBalance/goldcost。
    pub gold_cost: Option<i32>,
    /// `ulum` UnitBalance/lumbercost。
    pub lumber_cost: Option<i32>,
    /// 武器 1 槽（`uaen` weapsOn 位 0 ∧ `uwu1` showUI1 非零才装——引擎双门
    /// 语义按位测承载，深体沿留）。
    pub attack: Option<AttackWeapon>,
    /// `umdl` UnitUI/file（模型路径，无扩展名原样；E-0281 e0 同键）。
    pub model_file: Option<String>,
    /// `uarm` UnitUI/armor（护甲类型词原样）。
    pub armor_type_ui: Option<String>,
}

impl UnitObjFields {
    /// 攻击面显示值域（骰×面＋加数；格缺项=缺席不补零）。
    pub fn damage_span(&self) -> Option<(i32, i32)> {
        let a = self.attack.as_ref()?;
        let min = a.damage_plus.checked_add(a.dice)?;
        let max = a.damage_plus.checked_add(a.dice.checked_mul(a.sides)?)?;
        Some((min, max))
    }
}

fn as_i32(v: &FieldValue) -> Option<i32> {
    match v {
        FieldValue::Int(i) => Some(*i),
        _ => None,
    }
}

fn as_f32(v: &FieldValue) -> Option<f32> {
    match v {
        FieldValue::Int(i) => Some(*i as f32),
        FieldValue::Real(r) => Some(*r),
        _ => None,
    }
}

fn as_str(v: &FieldValue) -> Option<String> {
    match v {
        FieldValue::Str(b) => String::from_utf8(b.to_vec()).ok(),
        _ => None,
    }
}

/// 位串/整型宽容读（`uaen` weapsOn＝attackBits 型——MetaData 词法面 Str 承载
/// 〔objdb `lexical_value` 未知 type=Str〕，数值前缀解析承载；非数值=0）。
fn as_bits_i32(v: &FieldValue) -> Option<i32> {
    match v {
        FieldValue::Int(i) => Some(*i),
        FieldValue::Str(b) => {
            let s = std::str::from_utf8(b).ok()?;
            let trimmed = s.trim_start();
            trimmed.parse::<i32>().ok()
        }
        _ => None,
    }
}

/// Enabled slots from UnitWeapons.weapsOn, independent of weapon stat visibility.
pub fn enabled_weapon_slots(obj_id: &[u8], db: &UnitObjDb) -> u8 {
    effective_weapon_slots(obj_id, db, None)
}

pub(crate) fn effective_weapon_slots(
    obj_id: &[u8], db: &UnitObjDb, map: Option<&crate::objdata::W3uFile>,
) -> u8 {
    let field = match map {
        Some(map) => db.effective_field(obj_id, cc("uaen"), map).map(|field| field.value),
        None => db.standard_field(obj_id, cc("uaen")),
    };
    field
        .ok()
        .and_then(|value| as_bits_i32(&value))
        .map_or(0, |bits| (bits & 3) as u8)
}

/// Read the unit type's display name from the effective Profile table.
pub(crate) fn resolve_unit_obj_name(
    obj_id: &[u8],
    db: &UnitObjDb,
    txt: &TxtObjectTable,
) -> Option<String> {
    let field = db.field_with_profile(obj_id, cc("unam"), txt).ok()?;
    as_str(&field).map(unquote)
}

/// 解析单位对象数据字段面（纯函数）：逐 fourCC 查询；对象不可解析
/// （五带全缺 [`QueryError::UnknownObject`]）→ `None`；单格缺失=该字段
/// `None`（不补零不猜缺省）。`ok`=首轮查询未判 UnknownObject（字段域可达）。
pub fn resolve_unit_obj_fields(
    obj_id: &[u8],
    db: &UnitObjDb,
    txt: &TxtObjectTable,
) -> Option<UnitObjFields> {
    let q = |fourcc: u32| -> Option<FieldValue> { db.field_with_profile(obj_id, fourcc, txt).ok() };
    // 对象可达门：任一字段查询报 UnknownObject ⇒ 面缺席。
    if matches!(
        db.field_with_profile(obj_id, cc("uhpm"), txt),
        Err(QueryError::UnknownObject { .. })
    ) {
        return None;
    }
    let name = resolve_unit_obj_name(obj_id, db, txt);
    let propernames = q(cc("upro")).and_then(|v| as_str(&v)).map(unquote);
    let is_building = q(cc("ubdg")).and_then(|v| as_i32(&v)).map(|v| v != 0);
    let base_level = q(cc("ulev")).and_then(|v| as_i32(&v));
    let max_life = q(cc("uhpm")).and_then(|v| as_f32(&v));
    let mana0 = q(cc("umpi")).and_then(|v| as_f32(&v));
    let max_mana = q(cc("umpm")).and_then(|v| as_f32(&v));
    let defense = q(cc("udef")).and_then(|v| as_i32(&v));
    let defense_type = q(cc("udty")).and_then(|v| as_str(&v));
    let strength = q(cc("ustr")).and_then(|v| as_i32(&v));
    let agility = q(cc("uagi")).and_then(|v| as_i32(&v));
    let intellect = q(cc("uint")).and_then(|v| as_i32(&v));
    let str_plus = q(cc("ustp")).and_then(|v| as_f32(&v));
    let agi_plus = q(cc("uagp")).and_then(|v| as_f32(&v));
    let int_plus = q(cc("uinp")).and_then(|v| as_f32(&v));
    let primary = q(cc("upra"))
        .and_then(|v| as_str(&v))
        .map(|s| PrimaryAttr::from_slk_str(&s));
    let food_made = q(cc("ufma")).and_then(|v| as_i32(&v));
    let food_used = q(cc("ufoo")).and_then(|v| as_i32(&v));
    let gold_cost = q(cc("ugol")).and_then(|v| as_i32(&v));
    let lumber_cost = q(cc("ulum")).and_then(|v| as_i32(&v));
    let model_file = q(cc("umdl")).and_then(|v| as_str(&v));
    let armor_type_ui = q(cc("uarm")).and_then(|v| as_str(&v));
    let weapons_on = enabled_weapon_slots(obj_id, db);
    let show_ui = q(cc("uwu1")).and_then(|v| as_i32(&v)).unwrap_or(0);
    let attack = (weapons_on & 1 != 0 && show_ui != 0).then(|| AttackWeapon {
        dice: q(cc("ua1d")).and_then(|v| as_i32(&v)).unwrap_or(0),
        sides: q(cc("ua1s")).and_then(|v| as_i32(&v)).unwrap_or(0),
        damage_plus: q(cc("ua1b")).and_then(|v| as_i32(&v)).unwrap_or(0),
        attack_type: q(cc("ua1t")).and_then(|v| as_str(&v)),
    });
    Some(UnitObjFields {
        obj_id: [
            obj_id.first().copied().unwrap_or(0),
            obj_id.get(1).copied().unwrap_or(0),
            obj_id.get(2).copied().unwrap_or(0),
            obj_id.get(3).copied().unwrap_or(0),
        ],
        name,
        propernames,
        is_building,
        base_level,
        max_life,
        mana0,
        max_mana,
        defense,
        defense_type,
        strength,
        agility,
        intellect,
        str_plus,
        agi_plus,
        int_plus,
        primary,
        food_made,
        food_used,
        gold_cost,
        lumber_cost,
        attack,
        model_file,
        armor_type_ui,
    })
}
