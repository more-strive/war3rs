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
//! | isst | stockStart | int | 商店首发延迟秒（"-" 记 None） |
//! | isto | stockMax | int | 商店最大库存（"-" 记 None） |
//! | istr | stockRegen | int | 补货间隔秒（"-" 记 None） |
//! | iusa/iper/idro/isel/ipaw/ipow/iprn | usable/perishable/droppable/sellable/pawnable/powerup/pickRandom | bool | 行为旗标 |
//!
//! **库存三件的 4CC 反直觉**：`isst` 是 stock**Start**（首发延迟）、`isto` 是
//! stock**Max**、`istr` 是 stock**Regen**（补货秒）——按字面猜 max/start 会
//! 全错；元数据行 Y97/Y98/Y109 与 ItemData.slk 真值（afac=1/120/0）双锁。
//!
//! **名字源**：`Units\ItemStrings.txt` 段内 `Name=`（本地化字符串表——
//! 语言随安装，本机 1.27 中文版给中文；英文 1.26 基准同键英文，数据侧
//! 只透传不翻译）。ItemFunc.txt 只有 Art 图标键，非名字源（探针实证）。
//! w3t 的 unam（Profile 层名字覆盖）在覆盖段写入 [`ItemData::name`]——
//! 自定义物品的显示名以地图修改表为准，ItemStrings 只做底。

use std::collections::BTreeMap;

use w3formats::w3o::{FieldValue, ObjKind, ObjectModification, ObjectTable};

use crate::profile;
use crate::{resolve_base, GameData, ObjDataError, Result};

const FIELDS: &[[u8; 4]] = &[
    *b"ilev", *b"icla", *b"igol", *b"ilum", *b"iuse", *b"iabi", *b"isst", *b"isto", *b"istr",
    *b"iusa", *b"iper", *b"idro", *b"isel", *b"ipaw", *b"ipow", *b"iprn",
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
    /// 商店首发延迟秒（isst → stockStart；"-" 记 None = 无延迟/不售）
    pub stock_start: Option<u32>,
    /// 商店最大库存（isto → stockMax；"-" 记 None = 不补货）
    pub stock_max: Option<u32>,
    /// 补货间隔秒（istr → stockRegen；"-" 记 None）
    pub stock_regen: Option<u32>,
    pub usable: bool,
    pub perishable: bool,
    pub droppable: bool,
    pub sellable: bool,
    pub pawnable: bool,
    /// 力量提升类（gold/lumber 拾取即消）
    pub powerup: bool,
    /// 随机掉落池候选（iprn → pickRandom）
    pub pick_random: bool,
    /// 按钮图标路径（`Units\ItemFunc.txt` 段内 `Art=` 打底——iico →
    /// Profile/Art；w3t 覆盖段 `iico` 改写）。ItemData.slk **没有** art 列
    /// （2026-11-05 探针：Items 元数据 iico 走 slk=Profile），与名字的
    /// ItemStrings 同族。HUD 物品格真图标消费
    pub art: Option<String>,
    /// 显示名（ItemStrings.txt 段内 Name= 为底；w3t `unam` 在覆盖段改写。
    /// 本地化层语言随安装，段缺/键缺记 None）
    pub name: Option<String>,
    /// 三围加成和（第二百零二刀）：携带技能码里 `AIab` 族的逐码
    /// [`crate::ItemAttributeBonus`] 求和（装备恒 1 级）——由
    /// [`ItemCatalog::apply_attribute_bonuses`] 联查能力表填入，未联查
    /// （图标/渲染面）恒 0。消费走 VM 记账户装备层 + 97 刀派生链
    pub attr_agi: f32,
    /// 同上（智力）
    pub attr_int: f32,
    /// 同上（力量）
    pub attr_str: f32,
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
            b"iuse" => self.uses = count_of(value),
            b"isst" | b"isto" | b"istr" => {
                let n = count_of(value);
                match &field {
                    b"isst" => self.stock_start = n,
                    b"isto" => self.stock_max = n,
                    _ => self.stock_regen = n,
                }
            }
            // w3t 自定义名字（元数据 unam → Profile/Name；ItemStrings 只做底）。
            // 只在覆盖段出现——底表字段链不含 unam，故不会覆盖 ItemStrings
            b"unam" => {
                if let FieldValue::Str(s) = value {
                    self.name = Some(s.clone());
                }
            }
            // 按钮图标（iico → Profile 段 Art=）：w3t 覆盖段改写；
            // `-`/空记 None（覆盖段写空 = 摘图标）
            b"iico" => {
                if let FieldValue::Str(s) = value {
                    let t = s.trim();
                    self.art = (!t.is_empty() && t != "-" && t != "_").then(|| t.to_string());
                }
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

/// 计数字段（w3o 可能存 Int 或 Str；非数值 → None，`"-"` 同径，负值钳 0）
fn count_of(value: &FieldValue) -> Option<u32> {
    match value {
        FieldValue::Int(v) => Some((*v).max(0) as u32),
        FieldValue::Str(s) => s.trim().parse::<i32>().ok().map(|v| v.max(0) as u32),
        _ => None,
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
        // 图标层：ItemFunc.txt 段内 Art=（iico → Profile/Art——ItemData.slk
        // 没有 art 列，探针定案同名字层同族）。表缺席 → 图标全 None
        let arts = self
            .read(r"Units\ItemFunc.txt")
            .and_then(|b| String::from_utf8(b).ok())
            .map(|text| profile::parse(&text));
        if let Some(arts) = &arts {
            for (id, data) in base.iter_mut() {
                if let Some(p) = arts.get(&String::from_utf8_lossy(id), "Art") {
                    let t = p.trim();
                    data.art = (!t.is_empty() && t != "-" && t != "_").then(|| t.to_string());
                }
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

impl ItemCatalog {
    /// 三围层联查（第二百零二刀）：按各物品 `ability_ids`（w3t 覆盖定稿后）
    /// 逐码求 `AIab` 族三槽值，和入 `ItemData::attr_*`。显式一步而非
    /// `item_catalog` 内联——能力表有自己的 w3a 覆盖链，组装序
    /// （item_catalog → ability_catalog → 本方法）由宿主定；
    /// 图标/渲染等非游戏面不调即全零
    pub fn apply_attribute_bonuses(&mut self, abilities: &crate::AbilityCatalog) {
        for d in self.items.values_mut() {
            let mut sum = crate::ItemAttributeBonus::default();
            for code in &d.ability_ids {
                if let Some(a) = abilities.abilities.get(code) {
                    if let Some(b) = a.item_attribute_bonus(1) {
                        sum.agility += b.agility;
                        sum.intelligence += b.intelligence;
                        sum.strength += b.strength;
                    }
                }
            }
            d.attr_agi = sum.agility;
            d.attr_int = sum.intelligence;
            d.attr_str = sum.strength;
        }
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
