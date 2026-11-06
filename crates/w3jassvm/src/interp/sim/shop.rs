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

    /// 卖单位预检（175 刀选人链）：`cost` = 单位金价（ugol，桥经目录
    /// 换算传入——VM 无单位目录）；stock_units 有货才可卖（缺席 = 不可卖，
    /// 与物品侧「缺席即不限」相反——DotA 酒馆脚本显式上货，无行 = 不卖）。
    /// 存活/距离/金面与 can_buy_item 同码
    pub fn can_buy_unit(&mut self, buyer: Handle, shop: Handle, unit_code: i32, cost: i32) -> bool {
        let Some(b) = self.units.get(buyer).filter(|b| b.alive) else {
            eprintln!("[probe] buyer 不存在/死");
            return false;
        };
        let Some(s) = self.units.get(shop).filter(|s| s.alive) else {
            eprintln!("[probe] shop 不存在/死");
            return false;
        };
        eprintln!(
            "[probe] buyer={} owner={:?} gold={:?} cost={} stock={:?}",
            buyer.0,
            b.owner,
            self.players.gold_of(b.owner),
            cost,
            self.cosmetic
                .stock_units
                .get(&shop)
                .and_then(|m| m.get(&unit_code))
                .map(|e| (e.cur, e.max))
        );
        if self
            .players
            .gold_of(b.owner)
            .is_none_or(|gold| gold < cost.max(0))
            || self
                .cosmetic
                .stock_units
                .get(&shop)
                .and_then(|stock| stock.get(&unit_code))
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

    /// 店铺 units 库存探针（175 刀）：有行即真（路由判定用——buy 泵
    /// 据此分流物品/单位路径；余量/金面由 can_buy_unit 全查）
    pub fn shop_sells_unit(&self, shop: Handle, code: i32) -> bool {
        self.cosmetic
            .stock_units
            .get(&shop)
            .is_some_and(|m| m.contains_key(&code))
    }
}
