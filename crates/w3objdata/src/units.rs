//! 数值消费面：SLK 元数据解析基值，再叠加 w3u；不加载模型和 Profile 文本。
//! 自定义对象继承父本的原始 SLK 行（同 merge_table），不继承父本的地图修改。

use std::collections::BTreeMap;

use w3formats::w3o::{FieldValue, ObjKind, ObjectModification, ObjectTable};

use crate::{resolve_base, GameData, ObjDataError, Result};

const FIELDS: &[[u8; 4]] = &[
    *b"uhpm", *b"umpm", *b"umpi", *b"umvs", *b"udef", *b"ua1b", *b"ua1d", *b"ua1s", *b"ua1r",
    *b"ua1c", *b"uacq", *b"usid", *b"usin",
];

/// 未计升级、英雄属性、技能或光环的基础数值；单位和秒均保持 SLK 口径。
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct UnitData {
    pub max_life: f32,
    pub max_mana: f32,
    pub initial_mana: f32,
    pub move_speed: f32,
    pub armor: f32,
    pub damage_base: f32,
    pub damage_dice: f32,
    pub damage_sides: f32,
    pub attack_range: f32,
    pub attack_interval: f32,
    pub acquisition_range: f32,
    pub day_vision: f32,
    pub night_vision: f32,
}

impl UnitData {
    fn set(&mut self, field: [u8; 4], value: &FieldValue) {
        let v = match value {
            FieldValue::Int(v) => *v as f32,
            FieldValue::Real(v) | FieldValue::Unreal(v) if v.is_finite() => *v,
            _ => return,
        };
        match &field {
            b"uhpm" => self.max_life = v.max(0.0),
            b"umpm" => self.max_mana = v.max(0.0),
            b"umpi" => self.initial_mana = v.max(0.0),
            b"umvs" => self.move_speed = v.max(0.0),
            b"udef" => self.armor = v,
            b"ua1b" => self.damage_base = v,
            b"ua1d" => self.damage_dice = v.max(0.0),
            b"ua1s" => self.damage_sides = v.max(0.0),
            b"ua1r" => self.attack_range = v.max(0.0),
            b"ua1c" => self.attack_interval = v.max(0.0),
            b"uacq" => self.acquisition_range = v.max(0.0),
            b"usid" => self.day_vision = v.max(0.0),
            b"usin" => self.night_vision = v.max(0.0),
            _ => {}
        }
    }

    /// 骰子尚未接 RNG，消费方可明确选择范围端点；不把范围伪装为实际掷骰。
    pub fn damage_range(&self) -> (f32, f32) {
        let dice = self.damage_dice.floor();
        let sides = self.damage_sides.floor();
        if sides < 1.0 {
            let base = self.damage_base.max(0.0);
            return (base, base);
        }
        (
            (self.damage_base + dice).max(0.0),
            (self.damage_base + dice * sides).max(0.0),
        )
    }
}

/// 确定顺序的单位目录；孤儿保留记录，调用方可在报告中识别缺父本的保护图对象。
#[derive(Debug, Clone, Default)]
pub struct UnitCatalog {
    pub units: BTreeMap<[u8; 4], UnitData>,
    pub orphans: Vec<[u8; 4]>,
}

impl GameData {
    /// 读取全部标准单位基值，并覆盖标准段与自定义段；无 w3u 的图照用基值。
    pub fn unit_catalog(&mut self, changes: Option<&ObjectTable>) -> Result<UnitCatalog> {
        if let Some(table) = changes {
            if table.kind != ObjKind::Units {
                return Err(ObjDataError::NotUnits(table.kind));
            }
        }
        let meta = self.meta(ObjKind::Units)?.clone();
        let ids: Vec<[u8; 4]> = self
            .keyed("UnitData")?
            .keys()
            .filter_map(|key| key.as_bytes().try_into().ok())
            .collect();
        let mut base = BTreeMap::new();
        for id in ids {
            let mut data = UnitData::default();
            for field in FIELDS {
                if let Some(row) = meta.rows.get(field) {
                    if let (_, Some(value)) = resolve_base(self, row, id, 0)? {
                        data.set(*field, &value);
                    }
                }
            }
            base.insert(id, data);
        }
        let mut catalog = UnitCatalog {
            units: base.clone(),
            orphans: Vec::new(),
        };
        if let Some(table) = changes {
            for obj in &table.original {
                apply(&base, &mut catalog, obj.original, obj);
            }
            for obj in &table.custom {
                apply(&base, &mut catalog, obj.new, obj);
            }
        }
        Ok(catalog)
    }
}

fn apply(
    base: &BTreeMap<[u8; 4], UnitData>,
    catalog: &mut UnitCatalog,
    id: [u8; 4],
    obj: &ObjectModification,
) {
    let mut data = base.get(&obj.original).copied().unwrap_or_default();
    if !base.contains_key(&obj.original) {
        catalog.orphans.push(id);
    }
    for field in &obj.fields {
        data.set(field.field, &field.value);
    }
    catalog.units.insert(id, data);
}

#[cfg(test)]
mod tests;
