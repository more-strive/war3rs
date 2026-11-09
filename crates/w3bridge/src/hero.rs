//! 英雄观测提取域（W5 冷却下行数据件三，第二百九十一刀；game.rs 顶体量
//! 上限后的分域文件——spell.rs 同构）。
//!
//! [`ScriptedGame::hero_panels`]（本文件，344+5 拆分刀归位）同族的活体提取行：世界扫描
//! `owner == slot ∧ UnitClass.is_hero`，读回引擎侧冷却记账。

use std::collections::BTreeMap;

use crate::ScriptedGame;

/// 英雄面板提取行：`(玩家槽, 世界 id, 学技余量, 技能册 [(4CC, lv)], 背包 [(槽, 4CC, 充能)])`
/// 英雄面板观测行（HUD 数值面）：桥 → 服务器泵的单体。原为五元组，
/// 第二百二十九刀加三围后结构化（可读 + 后续数值面免再拆签名）
#[derive(Debug)]
pub struct HeroPanelRow {
    pub slot: u8,
    pub hero: u32,
    pub skill_points: i32,
    pub abilities: Vec<(i32, u8)>,
    pub items: Vec<(u8, i32, u8)>,
    /// 三围合成值（基值 + 装备层，S4 数值面）；未建档如实 None
    pub stats: Option<(i32, i32, i32)>,
    /// 技能耗魔（W2 法力门）：槽序对齐 abilities（amcs round）；缺席 0
    pub mana_costs: Vec<i32>,
    /// 战斗属性四件（333 余量·数据半边，2026-11-09）：世界定义活值——
    /// 装备属性折定义=单点真值（EquipStatBonus 注），与战斗数学同源，
    /// 面板不重算防漂移。`(伤害下限, 上限)` 骰面区间；未建档如实 None
    pub damage: Option<(u32, u32)>,
    /// 护甲（定义活值，f32——线侧 ×10 量化一位小数档）；未建档 None
    pub armor: Option<f32>,
    /// 移速（原版 ms 口径：def 每 tick 位移 ÷ TICK_SECONDS round）；
    /// 不含 Entity.speed_bonus 乘法通道（减速/加速现状，显示归消费侧
    /// 记余量）；未建档 None
    pub move_speed: Option<u32>,
    /// 等级（VM `GetHeroLevel` 读面；native 未建档答 0，此处按「英雄
    /// 恒 ≥1」抬 1）
    pub level: u8,
}

/// hero_panels 扫描中间行（341 卫生行：复杂元组 lint 收口——
/// (slot, 世界 id, 伤害骰面区间, 护甲, 移速 ms)，字段义见 hero_panels）
type HeroScanRow = (u8, u32, Option<(u32, u32)>, Option<f32>, Option<u32>);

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
                        let handle = self.vm.handle_of_world(id).unwrap_or(w3jassvm::Handle(0));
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

    pub fn hero_panels(&mut self) -> Vec<HeroPanelRow> {
        let world = self.world();
        // (slot, world_id)：id 序扫描定序（§5.5），同槽多英雄取首个
        // (slot, id, 伤害区间, 护甲, 移速)：定义活值在扫描拍一次取走
        // （装备折定义后即战斗真值——面板与 combat/减免数学同源）
        let mut owned: Vec<HeroScanRow> = world
            .entities
            .iter()
            .filter(|e| {
                e.is_alive()
                    && e.unit_definition
                        .is_some_and(|d| d.base.class.is_some_and(|c| c.is_hero))
            })
            .filter_map(|e| {
                let slot = e.owner?;
                let (damage, armor, speed) =
                    e.unit_definition.as_ref().map_or((None, None, None), |d| {
                        (
                            Some((d.base.damage, d.damage_max)),
                            Some(d.armor),
                            Some((d.base.speed / crate::TICK_SECONDS).round() as u32),
                        )
                    });
                Some((slot, e.id, damage, armor, speed))
            })
            .collect();
        drop(world);
        // f32 无 Ord——显式 (slot, id) 键序（id 唯一破并列，确定性同旧整序）
        owned.sort_unstable_by_key(|&(slot, id, ..)| (slot, id));
        owned.dedup_by_key(|(slot, ..)| *slot);
        owned
            .into_iter()
            .filter_map(|(slot, id, damage, armor, speed)| {
                let h = self.vm.handle_of_world(id)?;
                Some(HeroPanelRow {
                    slot,
                    hero: id,
                    skill_points: self.vm.hero_skill_points(h),
                    abilities: self.vm.ability_book(h),
                    items: self.vm.inventory_of(h),
                    stats: self.vm.hero_stats(h),
                    mana_costs: self.hero_mana_costs(h),
                    damage,
                    armor,
                    move_speed: speed,
                    level: self.vm.hero_level(h).clamp(1, i32::from(u8::MAX)) as u8,
                })
            })
            .collect()
    }
}
