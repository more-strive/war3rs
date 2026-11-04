//! 物品名册消费面：ItemData.slk 基值 × w3t 覆盖（3.4 物品线的数据前置）。
//!
//! 字段 4CC → 底表列映射（生效层 Items 元数据反查定案，2026-11-04，
//! 273 底表行 / 29 个 i\*\*\* 字段全走正规链——物品复用单位元数据）：
//!
//! | 4CC | 列 | type | 消费方 |
//! |---|---|---|---|
//! | ilev | Level | int | GetItemLevel（DropTable 档位） |
//! | icla | class | itemClass | GetItemType 族（7 值域全表实证，见 [`ItemClass`]） |
//! | igol | goldcost | int | 商店/合成价格 |
//! | ilum | lumbercost | int | 同上 |
//! | iuse | uses | int | 充能数（Charged 初始充能；"-" 记 None） |
//! | iabi | abilList | abilityList | 物品携带技能（衔接 [`crate::AbilityData`]——mnst=Mana Stone 带 AIm2,AIrn） |
//! | iusa/iper/idro/isel/ipaw/ipow/iprn | usable/perishable/droppable/sellable/pawnable/powerup/pickRandom | bool | 行为旗标 |
//!
//! **名字源**：`Units\ItemStrings.txt` 段内 `Name=`（本地化字符串表——
//! 语言随安装，本机 1.27 中文版给中文；英文 1.26 基准同键英文，数据侧
//! 只透传不翻译）。ItemFunc.txt 只有 Art 图标键，非名字源（探针实证）。
//! w3t 的 unam（Profile 层名字覆盖）属 3.4 消费刀，本刀不接。
//! 商店库存三件（isst/isto/istr）记余量（M5 商店线）。

use std::collections::BTreeMap;

use w3formats::w3o::{FieldValue, ObjKind, ObjectModification, ObjectTable};

use crate::profile;
use crate::{resolve_base, GameData, ObjDataError, Result};

const FIELDS: &[[u8; 4]] = &[
    *b"ilev", *b"icla", *b"igol", *b"ilum", *b"iuse", *b"iabi", *b"iusa", *b"iper", *b"idro",
    *b"isel", *b"ipaw", *b"ipow", *b"iprn",
];

/// 物品分类（class 列值域——全表实证 7 值：Permanent/Charged/PowerUp/
/// Artifact/Purchasable/Campaign/Miscellaneous）。GetItemType 常量族按此映射
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum ItemClass {
    #[default]
    Miscellaneous,
    Permanent,
    Charged,
    PowerUp,
    Artifact,
    Purchasable,
    Campaign,
}

impl ItemClass {
    /// SLK token（大小写不敏感）；未知 token → Miscellaneous（假设档记此）
    pub fn from_slk(s: &str) -> Self {
        match s.trim().to_ascii_lowercase().as_str() {
            "permanent" => Self::Permanent,
            "charged" => Self::Charged,
            "powerup" => Self::PowerUp,
            "artifact" => Self::Artifact,
            "purchasable" => Self::Purchasable,
            "campaign" => Self::Campaign,
            _ => Self::Miscellaneous,
        }
    }
}

/// 一件物品的名册面数值（未计运行时状态——充能余量/归属在 sim/VM 侧）
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ItemData {
    /// 物品等级（ilev → Level；DropTable 档位，rat9 爪 +9 = 3）
    pub level: i32,
    /// 分类（icla → class）
    pub class: ItemClass,
    /// 金价（igol → goldcost）
    pub gold_cost: i32,
    /// 木价（ilum → lumbercost）
    pub lumber_cost: i32,
    /// 充能数（iuse → uses；"-" 记 None——非 Charged 物品常态）
    pub uses: Option<u32>,
    /// 携带技能（iabi → abilList 逗号 4CC 表；喂 3.3 时与 ability_catalog 联查）
    pub ability_ids: Vec<[u8; 4]>,
    pub usable: bool,
    pub perishable: bool,
    pub droppable: bool,
    pub sellable: bool,
    pub pawnable: bool,
    /// 力量提升类（gold/lumber 拾取即消）
    pub powerup: bool,
    /// 随机掉落池候选（iprn → pickRandom）
    pub pick_random: bool,
    /// 显示名（ItemStrings.txt 段内 Name=；本地化层语言随安装，
    /// 段缺/键缺记 None——w3t unam 覆盖属 3.4 消费刀）
    pub name: Option<String>,
}

impl ItemData {
    /// w3t 覆盖写入（名字不在 FIELDS 链上，只能由装配段填）
    fn set(&mut self, field: [u8; 4], value: &FieldValue) {
        match &field {
            b"icla" => {
                if let FieldValue::Str(s) = value {
                    self.class = ItemClass::from_slk(s);
                }
            }
            b"iabi" => {
                if let FieldValue::Str(s) = value {
                    self.ability_ids = parse_ability_list(s);
                }
            }
            b"iuse" => {
                self.uses = match value {
                    FieldValue::Int(v) => Some((*v).max(0) as u32),
                    FieldValue::Str(s) => s.trim().parse::<i32>().ok().map(|v| v.max(0) as u32),
                    _ => None,
                };
            }
            b"ilev" | b"igol" | b"ilum" => {
                if let FieldValue::Int(v) = value {
                    match &field {
                        b"ilev" => self.level = *v,
                        b"igol" => self.gold_cost = *v,
                        _ => self.lumber_cost = *v,
                    }
                }
            }
            b"iusa" | b"iper" | b"idro" | b"isel" | b"ipaw" | b"ipow" | b"iprn" => {
                let flag = match value {
                    FieldValue::Int(v) => *v != 0,
                    FieldValue::Str(s) => s.trim().parse::<i32>().is_ok_and(|v| v != 0),
                    _ => false,
                };
                match &field {
                    b"iusa" => self.usable = flag,
                    b"iper" => self.perishable = flag,
                    b"idro" => self.droppable = flag,
                    b"isel" => self.sellable = flag,
                    b"ipaw" => self.pawnable = flag,
                    b"ipow" => self.powerup = flag,
                    _ => self.pick_random = flag,
                }
            }
            _ => {}
        }
    }
}

/// abilityList 逗号表 → 4CC 列表（"-" 记空；非 4 字节 token 忽略）
fn parse_ability_list(s: &str) -> Vec<[u8; 4]> {
    s.split(',')
        .map(str::trim)
        .filter(|t| !t.is_empty() && *t != "_" && *t != "-")
        .filter_map(|t| t.as_bytes().try_into().ok())
        .collect()
}

/// 确定顺序的物品名册；孤儿保留记录（同 [`crate::UnitCatalog`]）
#[derive(Debug, Clone, Default)]
pub struct ItemCatalog {
    pub items: BTreeMap<[u8; 4], ItemData>,
    pub orphans: Vec<[u8; 4]>,
}

impl GameData {
    /// 读取全部标准物品基值（ItemData.slk × Items 元数据），并覆盖 w3t
    /// 标准段与自定义段；名字另走 ItemStrings.txt 段表
    pub fn item_catalog(&mut self, changes: Option<&ObjectTable>) -> Result<ItemCatalog> {
        if let Some(table) = changes {
            if table.kind != ObjKind::Items {
                return Err(ObjDataError::NotItems(table.kind));
            }
        }
        let meta = self.meta(ObjKind::Items)?.clone();
        let ids: Vec<[u8; 4]> = self
            .keyed("ItemData")?
            .keys()
            .filter_map(|key| key.as_bytes().try_into().ok())
            .collect();
        let mut base = BTreeMap::new();
        for id in ids {
            let mut data = ItemData::default();
            for field in FIELDS {
                if let Some(row) = meta.rows.get(field) {
                    if let (_, Some(value)) = resolve_base(self, row, id, 0)? {
                        data.set(*field, &value);
                    }
                }
            }
            base.insert(id, data);
        }
        // 名字层：ItemStrings.txt 段内 Name=（本地化字符串表，语言随安装）。
        // 表缺席（合成夹具/精简安装）→ 名字全 None，名册照用
        let names = self
            .read(r"Units\ItemStrings.txt")
            .and_then(|b| String::from_utf8(b).ok())
            .map(|text| profile::parse(&text));
        if let Some(names) = &names {
            for (id, data) in base.iter_mut() {
                data.name = names
                    .get(&String::from_utf8_lossy(id), "Name")
                    .map(str::to_string);
            }
        }
        let mut catalog = ItemCatalog {
            items: base.clone(),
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
    base: &BTreeMap<[u8; 4], ItemData>,
    catalog: &mut ItemCatalog,
    id: [u8; 4],
    obj: &ObjectModification,
) {
    let mut data = base.get(&obj.original).cloned().unwrap_or_default();
    if !base.contains_key(&obj.original) {
        catalog.orphans.push(id);
    }
    for field in &obj.fields {
        data.set(field.field, &field.value);
    }
    catalog.items.insert(id, data);
}

#[cfg(test)]
mod tests;
