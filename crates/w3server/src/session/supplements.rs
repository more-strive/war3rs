//! 商店旁路下发与实体视图遵守同一可见性边界；缓存按连接隔离。
use super::Match;
use std::collections::BTreeSet;
use w3proto::{EntityId, ServerMsg, ShopCatalog};

impl Match {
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
