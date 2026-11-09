//! 不可信玩家意图的语义校验。脚本内部指令继续使用独立的宿主接口。
use crate::ScriptedGame;
use w3sim::{ApplyError, Order};

impl ScriptedGame<'_> {
    pub fn authorize_player_order(&mut self, order: Order) -> Result<Order, ApplyError> {
        match order {
            Order::Cast {
                unit,
                ability,
                target,
                x,
                y,
                ..
            } => {
                let handle = self
                    .vm
                    .handle_of_world(unit)
                    .ok_or(ApplyError::CastRejected)?;
                let level = self
                    .vm
                    .player_ability_level(handle, ability)
                    .ok_or(ApplyError::CastRejected)?;
                if !self.world().has_spell_profile(ability, level) {
                    return Err(ApplyError::CastRejected);
                }
                Ok(Order::Cast {
                    unit,
                    ability,
                    level,
                    target,
                    x,
                    y,
                })
            }
            Order::BuyItem { unit, shop, item } => {
                let buyer = self
                    .vm
                    .handle_of_world(unit)
                    .ok_or(ApplyError::BuyRejected)?;
                let shop = self
                    .vm
                    .handle_of_world(shop)
                    .ok_or(ApplyError::BuyRejected)?;
                // 单位货架分流（180 刀）：酒馆卖英雄的 BuyItem 在 stock_units
                // ——与 buy 泵同款路由（175），预检走 can_buy_unit（价走
                // unit_prices）；物品路径维持原判。此前单位 4CC 过物品名册
                // info_of 必 None——真网络选人令全部卡在预检（合成 e2e 直灌
                // apply 不经此闸，未暴露）
                if self.vm.shop_sells_unit(shop, item) {
                    let cost = self.unit_prices.get(&item).copied().unwrap_or(0);
                    if !self.vm.can_buy_unit(buyer, shop, item, cost) {
                        return Err(ApplyError::BuyRejected);
                    }
                } else if !self.vm.can_buy_item(buyer, shop, item) {
                    return Err(ApplyError::BuyRejected);
                }
                Ok(order)
            }
            // 用物品（真人操作链）：槽位解析权威在 VM 背包——空槽/越界/
            // 被动物品同码拒；施法五闸（法力/冷却/射程/目标）在执行期
            // cast_ability 裁决（与 Cast 的"authority 校验册、五闸在
            // order_cast"同一分层）
            Order::UseItem { unit, slot, .. } => {
                let user = self
                    .vm
                    .handle_of_world(unit)
                    .ok_or(ApplyError::UseItemRejected)?;
                if !self.vm.can_use_item(user, slot) {
                    return Err(ApplyError::UseItemRejected);
                }
                Ok(order)
            }
            // 吃树令族（G3 交互腿）：槽位闸同 UseItem（VM 背包权威）；
            // 树半边闸（id 界内 ∧ 存活）在世界 apply 期——两层各守一半
            Order::UseItemOnDestructable { unit, slot, .. } => {
                let user = self
                    .vm
                    .handle_of_world(unit)
                    .ok_or(ApplyError::UseItemRejected)?;
                if !self.vm.can_use_item(user, slot) {
                    return Err(ApplyError::UseItemRejected);
                }
                Ok(order)
            }
            // 拾取令族（G4 地面物品）：物品在地面闸在 VM（句柄号权威——
            // 下行 GroundItems 同 id 空间）；射程/背包闸在执行期
            // engine_pickup_item（UseItem 同分层）
            Order::PickupItem { unit, item, .. } => {
                let user = self
                    .vm
                    .handle_of_world(unit)
                    .ok_or(ApplyError::UseItemRejected)?;
                if !self.vm.can_pickup_item(user, item) {
                    return Err(ApplyError::UseItemRejected);
                }
                Ok(order)
            }
            // 槽位交换/丢弃令族（S6 物品拖拽）：槽位是 VM 背包权威的
            // 内部位（令只带槽位号，客户端不可伪造），权限面只验单位
            // 世界映射存在；槽位/物品闸（界内/双空/有物/droppable）全在
            // 执行期 engine 面（PickupItem 同分层）
            Order::SwapItemSlots { unit, .. } | Order::DropItem { unit, .. } => {
                self.vm
                    .handle_of_world(unit)
                    .ok_or(ApplyError::UseItemRejected)?;
                Ok(order)
            }
            _ => Ok(order),
        }
    }
}
