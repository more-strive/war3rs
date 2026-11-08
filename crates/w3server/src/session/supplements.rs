//! 商店旁路下发与实体视图遵守同一可见性边界；缓存按连接隔离。
use super::Match;
use std::collections::BTreeSet;
use w3proto::{
    DestructableDelta, Destructables, DestructibleEntry, EntityId, GroundItems, ServerMsg,
    ShopCatalog, DESTRUCTABLES_CAP, DESTRUCT_KILL_CAP, GROUND_ITEMS_CAP,
};

impl Match {
    /// 破坏物下行（轨道⑪ G3 下行腿）：静态册一次下行 + 死亡/出生增量
    /// 变更才发。树全可见（GAMEPLAY §三语义档：静态地形件不进迷雾台账）
    /// ——广播 slots + 观察位；逐连接死亡/出生双台账对拍：缺席 = 整表
    /// 未发（新连接/重连，`reset_outbox` 清位）→ 整表按当前存活位重发
    /// （含出生树）+ 双台账播种当前集；其后每拍差分 `destruct_dead`/
    /// `destruct_born` 只报新死者/新生者（单 delta 合流，建树下行腿）。
    /// 空世界不发空册（客户端缺省空表同语义）。id 序遍历（§5.5）；超容
    /// 诚实截断，未发者留在台账外、下拍差分自愈
    pub(super) fn publish_destructables(&mut self) {
        // 世界快照面一次取齐（世界锁不横跨 outbox/台账写——借用分离）
        let (table, dead_now, born_now, born_entries) = {
            let world = self.world();
            if world.destructibles_len() == 0 {
                return;
            }
            let table: Vec<DestructibleEntry> = world
                .destructibles()
                .iter()
                .enumerate()
                .map(|(id, d)| DestructibleEntry {
                    id: id as u32,
                    kind: i32::from_be_bytes(d.kind),
                    variation: d.variation,
                    x: w3proto::quant::encode_pos(d.x),
                    y: w3proto::quant::encode_pos(d.y),
                    z: w3proto::quant::encode_pos(d.z),
                    hp: d.hp,
                    alive: d.alive,
                })
                .take(DESTRUCTABLES_CAP)
                .collect();
            let born_now = world.destruct_born().clone();
            // 出生条目快照（差分面消费；静态条目池直取——born id 恒在表内）
            let born_entries: std::collections::BTreeMap<u32, DestructibleEntry> = born_now
                .iter()
                .filter_map(|&id| {
                    world.destructibles().get(id as usize).map(|d| {
                        (
                            id,
                            DestructibleEntry {
                                id,
                                kind: i32::from_be_bytes(d.kind),
                                variation: d.variation,
                                x: w3proto::quant::encode_pos(d.x),
                                y: w3proto::quant::encode_pos(d.y),
                                z: w3proto::quant::encode_pos(d.z),
                                hp: d.hp,
                                alive: d.alive,
                            },
                        )
                    })
                })
                .collect();
            (table, world.destruct_dead().clone(), born_now, born_entries)
        };
        let recipients = self
            .slots
            .iter()
            .map(|s| s.player)
            .chain(self.observers.clone());
        for player in recipients {
            match self.destructs_sent.get_mut(&player) {
                None => {
                    // 首见：整表（当前存活位，含出生树）+ 双台账播种——
                    // 此后差分只报新死者/新生者
                    self.destructs_sent.insert(player, dead_now.clone());
                    self.destructs_born_sent.insert(player, born_now.clone());
                    if let Some(q) = self.outbox.get_mut(&player) {
                        q.push(ServerMsg::Destructables(Destructables {
                            entries: table.clone(),
                        }));
                    }
                }
                Some(sent) => {
                    let killed: Vec<u32> = dead_now
                        .difference(sent)
                        .copied()
                        .take(DESTRUCT_KILL_CAP)
                        .collect();
                    let born_sent = self.destructs_born_sent.entry(player).or_default();
                    let born: Vec<DestructibleEntry> = born_now
                        .difference(born_sent)
                        .filter_map(|id| born_entries.get(id).copied())
                        .take(DESTRUCT_KILL_CAP)
                        .collect();
                    if killed.is_empty() && born.is_empty() {
                        continue;
                    }
                    sent.extend(killed.iter().copied());
                    born_sent.extend(born.iter().map(|e| e.id));
                    if let Some(q) = self.outbox.get_mut(&player) {
                        q.push(ServerMsg::DestructableDelta(DestructableDelta {
                            killed,
                            born,
                        }));
                    }
                }
            }
        }
    }

    /// 地面物品下行（轨道⑪ G4）：**整表覆盖、变更才发**——泵直报当前
    /// 全集（VM 提取），逐连接全表缓存对拍，不同才重发（掉落/拾取/移除
    /// 那拍）；**空表参与对拍**（拾到最后一件那拍空表也要到达——客户端
    /// 清地面层；重连 reset_outbox 清台账 → 当前表含空表如实重发）。
    /// 物品全可见假设档（GAMEPLAY §三）——广播 slots + 观察位；id 序
    /// 排序对拍（确定性纪律）；超容诚实截断记余量
    pub(super) fn publish_ground_items(&mut self) {
        let mut table = self.pump.ground_items();
        table.sort_by_key(|e| e.id);
        table.truncate(GROUND_ITEMS_CAP);
        let recipients = self
            .slots
            .iter()
            .map(|s| s.player)
            .chain(self.observers.clone());
        for player in recipients {
            if self.ground_sent.get(&player) != Some(&table) {
                self.ground_sent.insert(player, table.clone());
                if let Some(q) = self.outbox.get_mut(&player) {
                    q.push(ServerMsg::GroundItems(GroundItems {
                        entries: table.clone(),
                    }));
                }
            }
        }
    }

    pub(super) fn publish_scoreboards(&mut self) {
        let boards: std::collections::BTreeMap<_, _> = self
            .pump
            .scoreboards()
            .into_iter()
            .filter(|(p, _)| self.slot_of(*p).is_some())
            .collect();
        let gone: Vec<_> = self
            .scoreboard_sent
            .keys()
            .filter(|p| !boards.contains_key(p))
            .copied()
            .collect();
        for player in gone {
            self.scoreboard_sent.remove(&player);
            if let Some(q) = self.outbox.get_mut(&player) {
                q.push(ServerMsg::Scoreboard(w3proto::Scoreboard {
                    title: String::new(),
                    rows: 0,
                    cols: 0,
                    cells: Vec::new(),
                }));
            }
        }
        for (player, board) in boards {
            if self.scoreboard_sent.get(&player) != Some(&board) {
                self.scoreboard_sent.insert(player, board.clone());
                if let Some(q) = self.outbox.get_mut(&player) {
                    q.push(ServerMsg::Scoreboard(board));
                }
            }
        }
    }

    /// 自家英雄面板 + 技能文本伴随（3.14 第二件 + tooltip 刀；第二百八十
    /// 六刀自 tick_inner 迁出——session.rs 顶 800 行硬上限，供给泵段归
    /// 本文件与 scoreboards/shops 同居）。行为逐字保持：面板逐玩家缓存
    /// 对拍、变更才入队（观察位不在此列：不指挥英雄，无面板语义）；
    /// 文本 panels 同拍（泵增量 + 会话去重双保险），广播 slots + 观察位
    /// （文本无玩家归属，观察位 hover 同语义）
    pub(super) fn publish_panels_and_texts(&mut self) {
        for (player, panel) in self.pump.panels() {
            if self.panel_sent.get(&player) != Some(&panel) {
                self.panel_sent.insert(player, panel.clone());
                if let Some(q) = self.outbox.get_mut(&player) {
                    q.push(w3proto::ServerMsg::HeroPanel(panel));
                }
            }
        }
        let texts = self.pump.ability_texts();
        if !texts.is_empty() {
            let fresh: Vec<_> = texts
                .into_iter()
                .filter(|e| self.texts_sent.insert((e.code, e.level)))
                .collect();
            if !fresh.is_empty() {
                let msg = w3proto::ServerMsg::AbilityTexts { entries: fresh };
                for slot in &self.slots {
                    if let Some(q) = self.outbox.get_mut(&slot.player) {
                        q.push(msg.clone());
                    }
                }
                for player in self.observers.clone() {
                    if let Some(q) = self.outbox.get_mut(&player) {
                        q.push(msg.clone());
                    }
                }
            }
        }
    }

    /// 本玩家己方单位列表（酒馆选人链；迁出同上）：逐玩家缓存对拍——
    /// 观察位不在 slots（不指挥单位），名册外玩家目标如实丢弃
    /// 英雄冷却（W5 冷却下行）：逐玩家对拍、变更才入队——快变战场
    /// 状态，空表也参与对拍（全冷却结束那拍要发，客户端遮罩全隐）
    pub(super) fn publish_cooldowns(&mut self) {
        for (player, cds) in self.pump.cooldowns() {
            if self.cooldowns_sent.get(&player) != Some(&cds) {
                self.cooldowns_sent.insert(player, cds.clone());
                if let Some(q) = self.outbox.get_mut(&player) {
                    q.push(w3proto::ServerMsg::Cooldowns(cds));
                }
            }
        }
    }

    pub(super) fn publish_player_units(&mut self) {
        for (player, units) in self.pump.player_units() {
            if self.units_sent.get(&player) != Some(&units) {
                self.units_sent.insert(player, units.clone());
                if let Some(q) = self.outbox.get_mut(&player) {
                    q.push(w3proto::ServerMsg::PlayerUnits(w3proto::PlayerUnits {
                        units,
                    }));
                }
            }
        }
    }

    /// 玩家资源（W5 资源下行）：HeroPanel 同款逐玩家缓存对拍、变更才
    /// 入队——被动收入/购买/赏金都会触发重发。按玩家定向（观察位无
    /// 资源语义：不买不卖，不显示资源栏）
    pub(super) fn publish_resources(&mut self) {
        for (player, res) in self.pump.resources() {
            if self.resources_sent.get(&player) != Some(&res) {
                self.resources_sent.insert(player, res);
                if let Some(q) = self.outbox.get_mut(&player) {
                    q.push(w3proto::ServerMsg::PlayerResources(res));
                }
            }
        }
    }

    pub(super) fn publish_shops(&mut self, visible: &[BTreeSet<EntityId>]) {
        let catalogs = self.pump.shops();
        for slot in &self.slots {
            let player = slot.player;
            let allowed = &visible[slot.team as usize];
            let current: BTreeSet<_> = catalogs
                .iter()
                .filter(|c| allowed.contains(&c.shop))
                .map(|c| c.shop)
                .collect();
            let gone: Vec<_> = self
                .shop_sent
                .keys()
                .filter(|(p, shop)| *p == player && !current.contains(shop))
                .copied()
                .collect();
            for key in gone {
                self.shop_sent.remove(&key);
                if let Some(q) = self.outbox.get_mut(&player) {
                    q.push(ServerMsg::ShopCatalog(ShopCatalog {
                        shop: key.1,
                        entries: Vec::new(),
                    }));
                }
            }
            for catalog in catalogs.iter().filter(|c| current.contains(&c.shop)) {
                let key = (player, catalog.shop);
                if self.shop_sent.get(&key) != Some(&catalog.entries) {
                    self.shop_sent.insert(key, catalog.entries.clone());
                    if let Some(q) = self.outbox.get_mut(&player) {
                        q.push(ServerMsg::ShopCatalog(catalog.clone()));
                    }
                }
            }
        }
    }
}
