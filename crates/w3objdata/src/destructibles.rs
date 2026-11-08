//! 破坏物名册消费面：DestructableData.slk 直读（轨道⑪ G1，GAMEPLAY.md）。
//!
//! **表族勘误（探针定案，2026-11-07）**：`Doodads\Doodads.slk`（469 行 65 列）
//! 是**装饰物**表（无 HP 列）；树/可破坏物的底表是
//! `Units\DestructableData.slk`（247 行 55 列——元数据键 bhps∈
//! DestructableMetaData 早有实证，M2 记档）。war3map.doo 的放置条目两族混居
//! （树 ATtr/NTtw 在本表、灌木 ZPsh 等在装饰物表）——分族判据 = 本表在册。
//!
//! 直读列（goldcost 先例——列名语料锚定，不走元数据 4CC 链；w3b 修改表
//! 覆盖合并归 G1b 余量，届时切元数据链）：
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
//! 位义待 G2 定案）；life 实测 {100:3871, 255:1327}。图内自定义 D00B×227/
//! D000×18 走 w3b 修改表（G1b）。

use std::collections::BTreeMap;

use w3formats::slk::Cell;

use crate::{GameData, Result};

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
    /// 图内自定义（w3b，G1b 余量）不在册答 false——不入秩
    pub fn destructable_known(&mut self, id: &[u8; 4]) -> Result<bool> {
        let key = String::from_utf8_lossy(id).to_string();
        Ok(self.keyed("DestructableData")?.contains_key(&key))
    }
}
