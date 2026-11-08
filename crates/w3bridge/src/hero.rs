//! 英雄观测提取域（W5 冷却下行数据件三，第二百九十一刀；game.rs 顶体量
//! 上限后的分域文件——spell.rs 同构）。
//!
//! [`ScriptedGame::hero_panels`]（game.rs）同族的活体提取行：世界扫描
//! `owner == slot ∧ UnitClass.is_hero`，读回引擎侧冷却记账。

use std::collections::BTreeMap;

use crate::ScriptedGame;

/// 英雄冷却提取行（W5 冷却下行数据链）：槽 + 英雄 + 在冷却技能三元组。
/// **快变行**——服务端逐 tick 对拍（战斗期近乎恒发，条目小）
#[derive(Debug)]
pub struct HeroCooldownRow {
    pub slot: u8,
    pub hero: u32,
    /// `(4CC, 剩余 tick, 总 tick)`；总 tick 缺席（册/画像缺席）如实 0
    pub entries: Vec<(i32, u32, u32)>,
    /// 物品格冷却（G5 物品 CD）：`(槽位, 剩余 tick, 总 tick)` 按槽序——
    /// 服务端 join（VM 背包 × 物品首技能 × ability_cds × 画像）
    pub items: Vec<(u8, u32, u32)>,
}

impl<'a> ScriptedGame<'a> {
    /// 英雄技能冷却提取（W5 冷却下行数据链）：hero_panels 同款活体扫描
    /// 定位各槽英雄，世界侧 `ability_cds`（cast 完成置、逐 tick 减、死亡
    /// 清）直读剩余；总时长经 VM 技能册等级 → `World::spell_profile` 查
    /// （册缺席/无 profile 如实 0——客户端只显数字不显比例条）。物品冷
    /// 却引擎侧无状态（UseItem 无 CD 记账），3.4 落账后随行扩。
    /// &self 纯读（hero_panels 的 &mut 来自学技余量读，本面无此需求）；
    /// 单锁贯穿——ability_book 是 VM 注册表查询不碰世界锁
    pub fn hero_cooldowns(&self) -> Vec<HeroCooldownRow> {
        let world = self.world();
        // (slot, world_id)：id 序扫描定序（§5.5），同槽多英雄取首个
        let mut owned: Vec<(u8, u32)> = world
            .entities
            .iter()
            .filter(|e| {
                e.is_alive()
                    && e.unit_definition
                        .is_some_and(|d| d.base.class.is_some_and(|c| c.is_hero))
            })
            .filter_map(|e| e.owner.map(|slot| (slot, e.id)))
            .collect();
        owned.sort_unstable();
        owned.dedup_by_key(|(slot, _)| *slot);
        let rows = owned
            .into_iter()
            .map(|(slot, id)| {
                let book: BTreeMap<i32, u8> = self
                    .vm
                    .handle_of_world(id)
                    .map(|h| self.vm.ability_book(h).into_iter().collect())
                    .unwrap_or_default();
                let (entries, items) = world
                    .entities
                    .iter()
                    .find(|e| e.id == id)
                    .map(|e| {
                        let entries: Vec<(i32, u32, u32)> = e
                            .ability_cds
                            .iter()
                            .map(|&(a, r)| {
                                let total = book
                                    .get(&a)
                                    .and_then(|lv| world.spell_profile(a, *lv))
                                    .map(|p| p.cooldown)
                                    .unwrap_or(0);
                                (a, r, total)
                            })
                            .collect();
                        // 物品格 join（G5 物品 CD）：背包槽 → 物品首技能 →
                        // ability_cds 剩余 × 画像总时长。CD 源假设档：引擎
                        // 物品 CD 挂物品技能、UseItem 即启动（DotA 特例项
                        // 脚本化覆盖真机/REA 定案归后续）。物品是 VM 域
                        // 对象——槽表与技能映射全在 VM 侧
                        let handle = self
                            .vm
                            .handle_of_world(id)
                            .unwrap_or(w3jassvm::Handle(0));
                        // 物品技能不在英雄册（book）——总时长直查画像
                        // 1 级（物品技能无等级成长）
                        let mut items: Vec<(u8, u32, u32)> = self
                            .vm
                            .item_slots_abilities(handle)
                            .into_iter()
                            .map(|(slot, ability)| {
                                let remaining = e
                                    .ability_cds
                                    .iter()
                                    .find(|&&(a, _)| a == ability)
                                    .map(|&(_, r)| r)
                                    .unwrap_or(0);
                                let total = world
                                    .spell_profile(ability, 1)
                                    .map(|p| p.cooldown)
                                    .unwrap_or(0);
                                (slot, remaining, total)
                            })
                            .collect();
                        items.sort_unstable();
                        (entries, items)
                    })
                    .unwrap_or_default();
                HeroCooldownRow {
                    slot,
                    hero: id,
                    entries,
                    items,
                }
            })
            .collect();
        drop(world);
        rows
    }
}

impl<'a> ScriptedGame<'a> {
    /// 技能耗魔行（W2 法力门）：VM 技能册槽序 → (4CC, 级) → amcs 快照
    /// 查表（round）；册/表缺席答 0（免费不灰）。行序与
    /// [`HeroPanelRow::abilities`]（game.rs hero_panels）槽序天然对齐
    pub(crate) fn hero_mana_costs(&self, h: w3jassvm::Handle) -> Vec<i32> {
        self.vm
            .ability_book(h)
            .into_iter()
            .map(|(code, lv)| self.mana_costs.get(&(code, lv)).copied().unwrap_or(0))
            .collect()
    }
}
