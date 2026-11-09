//! 技能目录装配（自 abilities.rs 拆出，§4.1 随刀拆分——G6 壳扩列刀）：
//! SLK 基值逐列构建 × w3a 标准段/自定义段覆盖 × Profile Order 串 ×
//! Aspb 容器两表——装配序与字段语义不变，纯搬家。

use std::collections::BTreeMap;

use w3formats::w3o::{ObjKind, ObjectModification, ObjectTable};

use crate::{resolve_base, GameData, ObjDataError, Result};

use super::hero_stats::from_data_columns;
use super::{
    spellbook, AbilityCatalog, AbilityData, MorphUnits, LEVEL_FIELDS, MAX_ABILITY_LEVELS,
    SCALAR_FIELDS,
};

impl GameData {
    /// 读取全部标准技能基值，并覆盖 w3a 标准段与自定义段；无 w3a 的图照用基值
    pub fn ability_catalog(&mut self, changes: Option<&ObjectTable>) -> Result<AbilityCatalog> {
        if let Some(table) = changes {
            if table.kind != ObjKind::Abilities {
                return Err(ObjDataError::NotAbilities(table.kind));
            }
        }
        let meta = self.meta(ObjKind::Abilities)?.clone();
        let ids: Vec<[u8; 4]> = self
            .keyed("AbilityData")?
            .keys()
            .filter_map(|key| key.as_bytes().try_into().ok())
            .collect();
        // 施法命令串（aord → Profile 段 Order=，3.11b）：与弹道速度
        // Missilespeed 同机制（元数据 slk=Profile / field=Order）。
        // 先按 id 批量取好再进装配循环（借用分离；只查不遍历）
        let order_of: BTreeMap<[u8; 4], String> = {
            let funcs = self.unit_funcs()?;
            ids.iter()
                .filter_map(|id| {
                    let section = std::str::from_utf8(id).ok()?;
                    funcs
                        .get(section, "Order")
                        .map(|s| (*id, s.trim().to_string()))
                })
                .collect()
        };
        let mut base = BTreeMap::new();
        for id in ids {
            let mut data = AbilityData {
                order: order_of.get(&id).filter(|s| !s.is_empty()).cloned(),
                ..Default::default()
            };
            for field in SCALAR_FIELDS {
                if let Some(row) = meta.rows.get(field) {
                    if let (_, Some(value)) = resolve_base(self, row, id, 0)? {
                        data.set(*field, 0, &value);
                    }
                }
            }
            for field in LEVEL_FIELDS {
                let Some(row) = meta.rows.get(field) else {
                    continue;
                };
                for level in 1..=MAX_ABILITY_LEVELS as i32 {
                    if let (_, Some(value)) = resolve_base(self, row, id, level)? {
                        data.set(*field, level, &value);
                    }
                }
            }
            // DataA/DataB1..4 移速/攻速保留系数（减速刀 + 107 攻速侧）：
            // **字面列名直读**——元数据把 Data 系压平为 field=Data 的短码
            // 族（sla1/spb1…），无法从元数据定位槽位列，只能按 TFT 表列名
            // 直取；ROC 表 Data11 形不接（级联后 TFT 表覆盖，记档）。
            // 防御：非正/非有限值不收（保留系数域 (0,1]，坏数据不减速）
            {
                let key_s = String::from_utf8_lossy(&id).to_string();
                if let Some(row) = self.keyed("AbilityData")?.get(&key_s) {
                    // 行为基座码（第一百八十六刀）：同为字面列直读——
                    // 元数据不覆盖 code（它是 alias 之外的族标识）
                    if let Some(c) = row.get("code").map(w3formats::slk::Cell::as_str) {
                        if let Ok(b) = <[u8; 4]>::try_from(c.as_bytes()) {
                            data.code = Some(b);
                        }
                    }
                    for (i, (col_a, col_b, col_c)) in [
                        ("DataA1", "DataB1", "DataC1"),
                        ("DataA2", "DataB2", "DataC2"),
                        ("DataA3", "DataB3", "DataC3"),
                        ("DataA4", "DataB4", "DataC4"),
                    ]
                    .iter()
                    .enumerate()
                    {
                        if let Some(v) = row.get(*col_a).and_then(w3formats::slk::Cell::as_f64) {
                            if v.is_finite() {
                                // 原值（族语义留给消费方）+ 保留系数域过滤
                                data.data_a[i] = Some(v as f32);
                            }
                            if v.is_finite() && v > 0.0 {
                                data.move_factors[i] = Some(v as f32);
                            }
                        }
                        // B/C 原值（第二百零二刀）：data_b 与 attack_factors
                        // 双读并存（AIab 的 DataB=10 是智力整数，>1 被
                        // 保留系数域滤掉，互不污染）
                        if let Some(v) = row.get(*col_b).and_then(w3formats::slk::Cell::as_f64) {
                            if v.is_finite() {
                                data.data_b[i] = Some(v as f32);
                            }
                            if v.is_finite() && v > 0.0 {
                                data.attack_factors[i] = Some(v as f32);
                            }
                        }
                        if let Some(v) = row.get(*col_c).and_then(w3formats::slk::Cell::as_f64) {
                            if v.is_finite() {
                                data.data_c[i] = Some(v as f32);
                            }
                        }
                    }
                }
                // Aamk「属性加点」阶梯建档（本刀）：族门 = code 列
                //（A0NR/A0QM 同族残行同建档——零引用死码，入册无害）。
                // SLK DataA/B/C 只播前 min(levels, 4) 槽；L5+ 与逐槽
                // 覆写全走 w3a set() 三码臂。levels 此刻已由 SCALAR 段
                // 先行入档（真值——图内 levels 列 =10）
                if data.code == Some(*b"Aamk") {
                    data.hero_stats = Some(Box::new(from_data_columns(
                        data.levels,
                        &data.data_a,
                        &data.data_b,
                        &data.data_c,
                    )));
                }
                // 变身形态对（幻象/变身勘察切片③）：族门只认 AEme——
                // ANcl 复用行 402 条零 UnitID（优化器底码噪音，探针实证），
                // DataA 的 4CC 串在数值读径上恒 None，须专读字符串列。
                // 两列同级齐备才入档（半对 = 坏数据不变身）
                if data.code == Some(*b"AEme") {
                    if let Some(row) = self.keyed("AbilityData")?.get(&key_s) {
                        for (i, (col_alt, col_rev)) in [
                            ("UnitID1", "DataA1"),
                            ("UnitID2", "DataA2"),
                            ("UnitID3", "DataA3"),
                            ("UnitID4", "DataA4"),
                        ]
                        .iter()
                        .enumerate()
                        {
                            let code4 = |col: &str| -> Option<[u8; 4]> {
                                let s = row.get(col).map(w3formats::slk::Cell::as_str)?.trim();
                                <[u8; 4]>::try_from(s.as_bytes()).ok()
                            };
                            if let (Some(alt), Some(revert)) = (code4(col_alt), code4(col_rev)) {
                                data.morphs[i] = Some(MorphUnits { alt, revert });
                            }
                        }
                    }
                }
            }
            base.insert(id, data);
        }
        let mut catalog = AbilityCatalog {
            abilities: base.clone(),
            orphans: Vec::new(),
            spellbooks: BTreeMap::new(),
            spellbook_extras: BTreeMap::new(),
        };
        if let Some(table) = changes {
            for obj in &table.original {
                apply(&base, &mut catalog, obj.original, obj);
            }
            for obj in &table.custom {
                apply(&base, &mut catalog, obj.new, obj);
            }
        }
        // Aspb 容器面（279 刀）：keyed 级联表直读（图内导入 SLK 的
        // 485 行容器全在这层）；w3a 对容器 DataA 的修改不覆盖此表——
        // DotA 实证容器全走图内 SLK，w3a 容器修改归后续记档
        let (books, extras) = spellbook::collect(self);
        catalog.spellbooks = books;
        catalog.spellbook_extras = extras;
        Ok(catalog)
    }
}

fn apply(
    base: &BTreeMap<[u8; 4], AbilityData>,
    catalog: &mut AbilityCatalog,
    id: [u8; 4],
    obj: &ObjectModification,
) {
    let mut data = base.get(&obj.original).cloned().unwrap_or_default();
    if !base.contains_key(&obj.original) {
        catalog.orphans.push(id);
    }
    for field in &obj.fields {
        data.set(field.field, field.level, &field.value);
    }
    catalog.abilities.insert(id, data);
}
