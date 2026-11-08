//! 数据注入装配面（§4.1 从 game.rs 拆出——G2 with_doodads 入场推破
//! 800 硬上限，职责线=「目录/表/图侧数据 → VM/世界」的搬运装配）：
//! item 名册（3.4）、dummy↔物品映射（S3）、破坏物种子（G2）。装配语义
//! 与字段面零改动，路径零漂移（方法仍在 `ScriptedGame` 上）。

use super::ScriptedGame;

impl<'a> ScriptedGame<'a> {
    /// 挂 item 名册（3.4 ItemData 消费面）：从 w3objdata ItemCatalog 拷贝成
    /// VM 侧名册（构建图隔离——桥做数值搬运，classify 分类位同款先例）。
    /// GetItemName/Level/Type 与 IsItem(Powerup|Sellable)/IsItemId 族自此
    /// 答真值；ItemClass → ITEM_TYPE_* 码按 1.27 生效版 common.j 实证序映射
    pub fn with_item_catalog(mut self, catalog: &w3objdata::ItemCatalog) -> Self {
        let entries = catalog.items.iter().map(|(id, d)| {
            let item_type = match d.class {
                w3objdata::ItemClass::Permanent => 0,
                w3objdata::ItemClass::Charged => 1,
                w3objdata::ItemClass::PowerUp => 2,
                w3objdata::ItemClass::Artifact => 3,
                w3objdata::ItemClass::Purchasable => 4,
                w3objdata::ItemClass::Campaign => 5,
                w3objdata::ItemClass::Miscellaneous => 6,
            };
            (
                u32::from_be_bytes(*id) as i32,
                w3jassvm::ItemInfo {
                    name: d.name.clone(),
                    level: d.level,
                    item_type,
                    powerup: d.powerup,
                    sellable: d.sellable,
                    pawnable: d.pawnable,
                    gold_cost: d.gold_cost,
                    // 三围层（第二百零二刀）：宿主须已调 apply_attribute_bonuses
                    // 联查能力表（serve 组装序），未联查面恒 0
                    attr_str: d.attr_str.round() as i32,
                    attr_agi: d.attr_agi.round() as i32,
                    attr_int: d.attr_int.round() as i32,
                    ability_ids: d
                        .ability_ids
                        .iter()
                        .map(|a| u32::from_be_bytes(*a) as i32)
                        .collect(),
                },
            )
        });
        // 价目拷贝（商店面 v1）：目录提取用——VM 名册不回读价
        // 名字快照（S3 物品名刀）：物品面条目与 dummy 映射取名源
        self.item_names = catalog
            .items
            .iter()
            .filter_map(|(id, d)| {
                d.name
                    .as_ref()
                    .map(|n| (u32::from_be_bytes(*id) as i32, n.clone()))
            })
            .collect();
        self.item_prices = catalog
            .items
            .iter()
            .map(|(id, d)| (u32::from_be_bytes(*id) as i32, d.gold_cost.max(0) as u32))
            .collect();
        self.vm.set_item_catalog(entries);
        // 补货表（3.4 商店库存消费）：istr（stockRegen 秒）——95 刀数据
        // 三件的首个消费闭环（AddItemToStock 条目 cur<max 时按此计时 +1）
        let restock = catalog
            .items
            .iter()
            .filter_map(|(id, d)| d.stock_regen.map(|s| (u32::from_be_bytes(*id) as i32, s)))
            .collect::<Vec<_>>();
        self.vm.set_stock_restock(restock);
        self
    }

    /// 挂破坏物（G2，GAMEPLAY.md 刀表）：doo 放置 × 破坏物目录直读
    /// （302 DestructibleCatalog）——世界侧种子建表 + VM 侧同序句柄映射
    /// （inject_destructables；种子序 = 世界 id 确定性，两侧零协商）。
    ///
    /// 目录缺行（图内自定义型 D00B 族——w3b 修改表覆盖归 G1b 余量）跳过
    /// 并计数，不加影子实体：诚实缺位优于伪数值。life 字节按百分比口径
    /// （100=满值；255 封顶作满值——100/255 双峰语料的现行读法，REA/真机
    /// 定案前记档，见 w3sim destructs 模块注释）。
    pub fn with_doodads(
        mut self,
        doods: &w3formats::doo::DoodadFile,
        catalog: &w3objdata::DestructibleCatalog,
    ) -> Self {
        let mut seeds = Vec::new();
        let mut skipped = 0usize;
        let mut trees = 0usize;
        for d in &doods.doodads {
            let Some(e) = catalog.entries.get(&d.id) else {
                skipped += 1;
                continue;
            };
            let life_pct = (d.life.min(100) as f32) / 100.0;
            trees += usize::from(e.is_tree);
            seeds.push(w3jassvm::DestructibleSeedWire {
                kind: d.id,
                variation: d.variation,
                x: d.x,
                y: d.y,
                z: d.z,
                hp: ((e.hp as f32) * life_pct).round().max(1.0) as i32,
                blocks_path: !e.walkable,
                is_tree: e.is_tree,
            });
        }
        let count = seeds.len();
        self.vm
            .with_sim_backend(|b| b.seed_destructibles(std::mem::take(&mut seeds)));
        self.vm.inject_destructables(count);
        // 建树模板表（CreateDestructable 族 v1）：目录全量快照（含图内
        // w3b 合并册条目——313 的 B0xx 脚本树），动态查表真值源
        let templates: Vec<([u8; 4], w3jassvm::DestructibleTemplateWire)> = catalog
            .entries
            .iter()
            .map(|(kind, e)| {
                (
                    *kind,
                    w3jassvm::DestructibleTemplateWire {
                        hp: e.hp,
                        blocks_path: !e.walkable,
                        is_tree: e.is_tree,
                    },
                )
            })
            .collect();
        self.vm
            .with_sim_backend(|b| b.register_destructible_templates(templates));
        println!("破坏物   : {count} 实体（树族 {trees}）入世界，目录缺行跳过 {skipped}");
        self
    }

    /// 挂 dummy↔物品映射（S3 物品名刀）：图脚本 Recipe_Definitions
    /// 字面量表（`w3objdata::parse_shop_item_map` 在 serve 装配点解析）。
    /// 只供 shop_catalogs 显示层取名——交易身份仍是 dummy（引擎卖单位链）
    pub fn with_dummy_item_map(
        mut self,
        map: &std::collections::BTreeMap<[u8; 4], [u8; 4]>,
    ) -> Self {
        self.dummy_items = map
            .iter()
            .map(|(d, i)| (u32::from_be_bytes(*d) as i32, u32::from_be_bytes(*i) as i32))
            .collect();
        self
    }
}
