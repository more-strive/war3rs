//! 破坏物名册消费面：DestructableData.slk 直读（轨道⑪ G1，GAMEPLAY.md）。
//!
//! **表族勘误（探针定案，2026-11-07）**：`Doodads\Doodads.slk`（469 行 65 列）
//! 是**装饰物**表（无 HP 列）；树/可破坏物的底表是
//! `Units\DestructableData.slk`（247 行 55 列——元数据键 bhps∈
//! DestructableMetaData 早有实证，M2 记档）。war3map.doo 的放置条目两族混居
//! （树 ATtr/NTtw 在本表、灌木 ZPsh 等在装饰物表）——分族判据 = 本表在册。
//!
//! 直读列（goldcost 先例——列名语料锚定，基表面不走元数据 4CC 链；
//! 图内 w3b 修改表合并见 [`GameData::destructible_catalog_with_mods`]——
//! 合并面切元数据链，G1b 兑现本记档）：
//!
//! | 列 | 消费方 |
//! |---|---|
//! | HP | G2 世界实体生命基值（树墙实值 50；doo `life` 字节是实例系数） |
//! | targType | **树族判据**（"tree"——引擎交互分族：吃树/链树技能只认树） |
//! | file | G3 渲染 MDX 路径（`Doodads\Terrain\AshenTree\AshenTree`） |
//! | armor | 3.6 减免族接线位（"Wood"） |
//! | walkable / selectable / selcircsize | 碰撞/选中面 |
//! | numVar | G3 模型变体数（ATtr 5 / BTtw 10） |
//! | Name | 原文透传（WESTRING_ 键——本地化解析归 UI 串链，v1 不译） |
//!
//! **doo 剖面（DotA 6.83d 实测，分布锁在 tests/destructibles.rs）**：
//! 5198 条 / 70 型，树族 top2 = ATtr ×2061 + NTtw ×1551；flags 实测
//! {2:4463, 3:734, 6:1}（doo.rs 注释的 0/1/2 三态模型不全——3/6 在档，
//! 位义待 G2 定案）；life 实测 {100:3871, 255:1327}。
//!
//! **w3b/w3d 表族再勘误（G1b 探针定案，2026-11-08——旧记「D00B×227/
//! D000×18 走 w3b」系误记）**：D0xx 266 条（D00B×227/D000×18/D009×17/
//! D001×4）真身 = `war3map.w3d`（装饰物修改表）custom=4 的自定义装饰物
//! （父本 AObd/AOnt/NOfl/ZPsh 全装饰族——瀑布/方尖碑/仙火特效等），
//! **非破坏物**；「缺行 1327」至此全解释为装饰物（基表 1061 + w3d 派生
//! 266），无破坏物缺口。真 w3b = orig=2/custom=8：标准段 ATtr 外观覆盖
//! （着色 190/190/190 + 缩放 1.1——DotA 深色树观感，渲染余量）+ YTlb；
//! 自定义段 B0xx 八型**脚本面破坏物**（doo 零放置，纯 CreateDestructable/
//! 技能创建：Treant 伪装树×2〔B002/B003〕+ Sprout 发芽树〔B005〕+
//! 9999HP 路障×2〔B000/B006〕+ 魔像〔B001〕/笼〔B004〕/陷阱〔B007〕），
//! 合并版目录已入册（tests/destructibles.rs 实值锁）。

use std::collections::BTreeMap;

use w3formats::slk::Cell;
use w3formats::w3o::{FieldValue, ObjKind, ObjectTable};

use crate::{GameData, MergeReport, Result};

/// 一个可破坏物类型的目录条目（底表直读投影）
#[derive(Debug, Clone, Default, PartialEq)]
pub struct DestructibleEntry {
    /// Name 列原文（WESTRING_ 键；本地化解析归 UI 串链）
    pub name: Option<String>,
    /// file 列（模型基路径，无扩展名——G3 渲染挂 .mdx）
    pub model_path: Option<String>,
    /// HP 列基值（doo life 字节为实例系数——G2 定案口径）
    pub hp: i32,
    /// armor 列（"Wood" 等——减免族接线位；缺席 None）
    pub armor: Option<String>,
    /// targType=="tree"（树族判据——引擎交互分族）
    pub is_tree: bool,
    /// walkable 列（可走）
    pub walkable: bool,
    /// selectable 列（可选中——树墙 0：树靠点击判定不靠 selectable）
    pub selectable: bool,
    /// selcircsize 列（选中/点击判定半径，世界单位；树墙 128）
    pub sel_radius: f32,
    /// numVar 列（模型变体数——G3 渲染）
    pub num_var: i32,
}

/// 破坏物类型目录（id → 条目）
#[derive(Debug, Clone, Default)]
pub struct DestructibleCatalog {
    pub entries: BTreeMap<[u8; 4], DestructibleEntry>,
}

fn cell_str(row: &BTreeMap<String, Cell>, col: &str) -> Option<String> {
    let s = row.get(col)?.as_str().trim();
    (!s.is_empty() && s != "-" && s != "_").then(|| s.to_string())
}

fn cell_num(row: &BTreeMap<String, Cell>, col: &str) -> Option<f64> {
    match row.get(col) {
        Some(Cell::Num(s)) => s.parse::<f64>().ok(),
        _ => None,
    }
}

impl GameData {
    /// 破坏物类型目录：`Units\DestructableData.slk` 生效层直读
    /// （级联最新档；不含图内 w3b 修改——G1b 余量）。
    pub fn destructible_catalog(&mut self) -> Result<DestructibleCatalog> {
        let table = self.keyed("DestructableData")?.clone();
        let mut entries = BTreeMap::new();
        for (key, row) in &table {
            let Ok(id) = <[u8; 4]>::try_from(key.as_bytes()) else {
                continue;
            };
            let entry = DestructibleEntry {
                name: cell_str(row, "Name"),
                model_path: cell_str(row, "file"),
                hp: cell_num(row, "HP").map(|v| v.max(0.0) as i32).unwrap_or(0),
                armor: cell_str(row, "armor"),
                is_tree: cell_str(row, "targType").is_some_and(|t| t.eq_ignore_ascii_case("tree")),
                walkable: cell_num(row, "walkable").is_some_and(|v| v != 0.0),
                selectable: cell_num(row, "selectable").is_some_and(|v| v != 0.0),
                sel_radius: cell_num(row, "selcircsize").unwrap_or(0.0) as f32,
                num_var: cell_num(row, "numVar")
                    .map(|v| v.max(0.0) as i32)
                    .unwrap_or(0),
            };
            entries.insert(id, entry);
        }
        Ok(DestructibleCatalog { entries })
    }
}

impl GameData {
    /// 破坏物行在册判定（G3 渲染腿——props 实例到 G2 世界 id 的秩映射
    /// 消费面）：doo 种子序 = 在册序，与桥 `with_doodads` 的
    /// `catalog.entries.get` 精确判据**同源**（行键 4CC 原文精确命中，
    /// 不走大小写回退——跨源查行语义不适用本判据；doo id 与表键同为
    /// 大写原文，302/306 自洽口径）。装饰物族（Doodads 底表）与
    /// 图内自定义（w3b——合并版走 [`GameData::destructible_catalog_with_mods`]，
    /// 本判据仍底表口径至桥接线翻面）不在册答 false——不入秩
    pub fn destructable_known(&mut self, id: &[u8; 4]) -> Result<bool> {
        let key = String::from_utf8_lossy(id).to_string();
        Ok(self.keyed("DestructableData")?.contains_key(&key))
    }
}

/// 图内 w3b 修改表应用账（G1b）：通用合并账直通 + 目录投影计数
#[derive(Debug, Default)]
pub struct DestructibleModsReport {
    /// `merge_table` 通用账（orphan/未知字段/字段来源计数）
    pub merged: MergeReport,
    /// 标准段覆盖入册数（原册条目字段覆盖）
    pub standard_applied: usize,
    /// 自定义段派生入册数（父本条目克隆 + 覆盖；缺父本走孤儿仅覆盖字段）
    pub custom_derived: usize,
    /// 有元数据但列不在目录九列投影的字段数（变体列等——记账不落字段）
    pub ignored_fields: usize,
}

/// 底表列名 → 目录九列投影覆盖（与其余列记忽略）。返回是否落字段。
///
/// 数值/文本强转失败视为忽略（账面如实，不静默造 0）——w3b 值类型
/// 由元数据 `type` 列约束，真语料不一致属探针级事件。
fn apply_column(entry: &mut DestructibleEntry, column: &str, value: &FieldValue) -> bool {
    fn num(value: &FieldValue) -> Option<f64> {
        match value {
            FieldValue::Int(v) => Some(f64::from(*v)),
            FieldValue::Real(v) | FieldValue::Unreal(v) => Some(f64::from(*v)),
            FieldValue::Str(s) => s.trim().parse::<f64>().ok(),
        }
    }
    fn text(value: &FieldValue) -> Option<&str> {
        match value {
            FieldValue::Str(s) => Some(s),
            _ => None,
        }
    }
    // 文本列沿用直读过滤口径（空/-/_ 视缺省）
    fn keep(s: &str) -> bool {
        !s.trim().is_empty() && s.trim() != "-" && s.trim() != "_"
    }

    match column {
        "HP" => match num(value) {
            Some(v) => {
                entry.hp = v.max(0.0) as i32;
                true
            }
            None => false,
        },
        "numVar" => match num(value) {
            Some(v) => {
                entry.num_var = v.max(0.0) as i32;
                true
            }
            None => false,
        },
        "selcircsize" => match num(value) {
            Some(v) => {
                entry.sel_radius = v as f32;
                true
            }
            None => false,
        },
        "walkable" => match num(value) {
            Some(v) => {
                entry.walkable = v != 0.0;
                true
            }
            None => false,
        },
        "selectable" => match num(value) {
            Some(v) => {
                entry.selectable = v != 0.0;
                true
            }
            None => false,
        },
        "file" => match text(value) {
            Some(s) if keep(s) => {
                entry.model_path = Some(s.trim().to_string());
                true
            }
            _ => false,
        },
        "armor" => match text(value) {
            Some(s) if keep(s) => {
                entry.armor = Some(s.trim().to_string());
                true
            }
            _ => false,
        },
        "Name" => match text(value) {
            Some(s) if keep(s) => {
                entry.name = Some(s.trim().to_string());
                true
            }
            _ => false,
        },
        "targType" => match text(value) {
            Some(s) => {
                entry.is_tree = s.trim().eq_ignore_ascii_case("tree");
                true
            }
            None => false,
        },
        _ => false,
    }
}

impl GameData {
    /// 破坏物类型目录（图内 w3b 修改表合并版，G1b）：底表直读 +
    /// [`crate::merge_table`] 报告应用——标准段覆盖原册条目、自定义段
    /// 按父本条目克隆派生（缺父本 = 孤儿，仅覆盖字段落册）；列映射走
    /// 元数据链（4CC → `meta.field` 底表列名 → 目录九列投影），兑现
    /// G1 头注「届时切元数据链」记档。
    ///
    /// `table=None` 等价 [`GameData::destructible_catalog`]（零账直通）。
    /// 桥/serve 侧翻用本册（供给+种子+known 判据）归后续接线刀。
    pub fn destructible_catalog_with_mods(
        &mut self,
        table: Option<&ObjectTable>,
    ) -> Result<(DestructibleCatalog, DestructibleModsReport)> {
        let mut catalog = self.destructible_catalog()?;
        let Some(table) = table else {
            return Ok((catalog, DestructibleModsReport::default()));
        };
        let merged = crate::merge_table(self, table)?;
        // 元数据整表克隆（体量小），把 self 的可变借用留给逐字段应用
        let meta = self.meta(ObjKind::Destructables)?.clone();
        let mut report = DestructibleModsReport {
            merged,
            ..Default::default()
        };
        for obj in &report.merged.objects {
            // 条目基座：自定义段查父本（原册在册 = 全字段继承），标准段查自身
            let lookup = if obj.is_custom { obj.parent } else { obj.id };
            let mut entry = catalog.entries.get(&lookup).cloned().unwrap_or_default();
            for f in &obj.fields {
                // 元数据链：4CC → 列名（查无已在合并账 unknown_fields 记账）
                let Some(m) = meta.rows.get(&f.field) else {
                    continue;
                };
                if !apply_column(&mut entry, &m.field, &f.value) {
                    report.ignored_fields += 1;
                }
            }
            if obj.is_custom {
                report.custom_derived += 1;
            } else {
                report.standard_applied += 1;
            }
            catalog.entries.insert(obj.id, entry);
        }
        Ok((catalog, report))
    }
}
