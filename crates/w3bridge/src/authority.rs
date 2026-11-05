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
                if !self.vm.can_buy_item(buyer, shop, item) {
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
            _ => Ok(order),
        }
    }
}
