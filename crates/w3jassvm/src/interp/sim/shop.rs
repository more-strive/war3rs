//! 玩家购买必须有物品目录与店铺卖品条目；缺数据时拒绝，不生成免费物品。
use crate::{Handle, Interp};

impl Interp<'_> {
    pub fn can_buy_item(&mut self, buyer: Handle, shop: Handle, item: i32) -> bool {
        let Some(b) = self.units.get(buyer).filter(|b| b.alive) else {
            return false;
        };
        let Some(s) = self.units.get(shop).filter(|s| s.alive) else {
            return false;
        };
        let Some(info) = self.item.info_of(item) else {
            return false;
        };
        if self
            .players
            .gold_of(b.owner)
            .is_none_or(|gold| gold < info.gold_cost.max(0))
            || self.item.first_free(buyer).is_none()
            || self
                .cosmetic
                .stock_items
                .get(&shop)
                .and_then(|stock| stock.get(&item))
                .is_none_or(|entry| entry.cur <= 0)
        {
            return false;
        }
        if let Some(backend) = self.sim.backend.as_mut() {
            let (Some(b), Some(s)) = (
                self.sim.world_of.get(&buyer.0),
                self.sim.world_of.get(&shop.0),
            ) else {
                return false;
            };
            return backend.can_interact_shop(*b, *s);
        }
        let dx = b.x - s.x;
        let dy = b.y - s.y;
        let neutral = self.players.slot_of(s.owner).is_some_and(|slot| slot >= 12);
        (neutral || self.players.is_ally(b.owner, s.owner)) && dx * dx + dy * dy <= 600.0 * 600.0
    }
}
