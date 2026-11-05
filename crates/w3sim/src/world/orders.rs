//! 指令应用域：[`World::apply`] 的常规闸与逐令改写 + 旁路队列取走。
//!
//! 从 world.rs 拆出（§4.1 体量：一个命令域一个文件）。购买/用物品走
//! **旁路队列**——世界无物品/金币概念，语义闸在桥消费拍（VM 引擎面）；
//! 其余令直接改写实体意图态。

use super::World;
use crate::{ApplyError, EntityId, Order};

impl World {
    /// 取走累积的购买请求（桥泵每步后调；取走即清——3.4 购买链）
    pub fn drain_buy_requests(&mut self) -> Vec<(EntityId, EntityId, i32)> {
        std::mem::take(&mut self.buy_requests)
    }

    /// 取走累积的用物品请求（真人操作链第一刀；取走即清，桥泵每步后调）
    pub fn drain_use_item_requests(&mut self) -> Vec<super::UseItemRequest> {
        std::mem::take(&mut self.use_item_requests)
    }

    /// 取走累积的学技能请求（真人操作链第二刀；取走即清，桥泵每步后调）
    pub fn drain_learn_requests(&mut self) -> Vec<(EntityId, i32)> {
        std::mem::take(&mut self.learn_requests)
    }

    /// 应用一条玩家指令（存在性/存活/越界校验；**所有权校验在 w3server**）
    pub fn apply(&mut self, o: Order) -> Result<(), ApplyError> {
        let id = match o {
            Order::Move { unit, x, y } | Order::AttackMove { unit, x, y } => {
                if !self.arena.contains(x, y) {
                    return Err(ApplyError::OutOfBounds);
                }
                unit
            }
            // 点施法同样不许把落点甩到界外（目标施法的坐标由目标位置定，不查）
            Order::Cast {
                unit,
                x,
                y,
                target: None,
                ..
            } => {
                if !self.arena.contains(x, y) {
                    return Err(ApplyError::OutOfBounds);
                }
                unit
            }
            // 点/无目标用物品同口径查界内（目标形式坐标由目标位置定，不查）
            Order::UseItem {
                unit,
                x,
                y,
                target: None,
                ..
            } => {
                if !self.arena.contains(x, y) {
                    return Err(ApplyError::OutOfBounds);
                }
                unit
            }
            Order::Attack { unit, .. }
            | Order::Stop { unit }
            | Order::Cast { unit, .. }
            | Order::BuyItem { unit, .. }
            | Order::UseItem { unit, .. }
            | Order::LearnSkill { unit, .. } => unit,
            // 聊天＝宿主侧事件（真人聊天链）：世界零语义。正常路径下
            // Match 在生效拍已拦截、不会 apply 到这里；臂的存在是穷举性
            // 要求（重放驱动器等直连 apply 的调用方不炸）
            Order::Chat { .. } => return Ok(()),
        };
        // 先无借用校验，再改写（避免跨调用持有实体引用）
        if self.entity(id).is_none() {
            return Err(ApplyError::NoSuchUnit);
        }
        if !self.entity(id).unwrap().is_alive() {
            return Err(ApplyError::UnitDead);
        }
        match o {
            Order::Move { x, y, .. } => {
                let e = self.entity_mut(id).unwrap();
                e.backswing = 0; // 移动令取消后摇（war3 手感）
                e.goal = Some((x, y));
                e.path.clear(); // 缓存失效，移动拍按新 goal 重算
                e.attack = None;
                e.auto_acquire = false; // 新显式指令取消姿态（attack-move 由桥随后单独开启）
            }
            // 攻击移动 = Move 的全部效果 + 姿态开启（原子——录像回放与桥侧
            // order_attack_move 两步法语义等价，命令流形态自此对齐）
            Order::AttackMove { x, y, .. } => {
                let e = self.entity_mut(id).unwrap();
                e.backswing = 0; // 同上：新姿态令取消后摇
                e.goal = Some((x, y));
                e.path.clear();
                e.attack = None;
                e.auto_acquire = true;
            }
            Order::Attack { target, .. } => {
                if self.entity(target).is_some_and(|t| t.invulnerable) {
                    return Err(ApplyError::NoSuchUnit);
                }
                // 目标须存在且存活；已死者视同无目标（对局中目标可能刚死）
                let ok = self.entity(target).map(|t| t.is_alive()).unwrap_or(false);
                let e = self.entity_mut(id).unwrap();
                e.attack = ok.then_some(target);
                e.auto_acquire = false;
                if ok {
                    e.goal = None;
                    e.path.clear();
                }
            }
            Order::Stop { .. } => {
                let e = self.entity_mut(id).unwrap();
                e.backswing = 0; // 停止同样打断后摇
                e.goal = None;
                e.path.clear();
                e.attack = None;
                e.auto_acquire = false;
            }
            // 购物＝旁路入队（世界无物品/金币概念——语义闸在 VM；商店
            // 须存在且存活，买家常规闸已在上方共用路径过）。不镜像发令
            // 事件（141 的 order-id 面——购物的 order id 挂在物品上，
            // v1 记余量）
            Order::BuyItem { unit, shop, item } => {
                let ok = self.entity(shop).is_some_and(|s| s.is_alive());
                if !ok {
                    return Err(ApplyError::NoSuchUnit);
                }
                self.buy_requests.push((unit, shop, item));
            }
            // 用物品＝旁路入队（BuyItem 同构：世界无物品概念，语义闸在桥
            // 消费拍 engine_use_item——槽位有物/物品首技能/施法五闸都在那）。
            // 不镜像发令事件（order id 挂在物品上，v1 记余量——同 BuyItem）
            Order::UseItem {
                unit,
                slot,
                target,
                x,
                y,
            } => {
                self.use_item_requests.push((unit, slot, target, (x, y)));
            }
            // 学技能＝旁路入队（UseItem 同构：世界无技能概念，语义闸在桥
            // 消费拍 engine_learn_skill——技能点/技能册/上限/习得等级四闸
            // 都在那。无坐标形式——越界闸不适用）。不镜像发令事件（学习
            // 令 id 未证，v1 记余量——同 BuyItem/UseItem）
            Order::LearnSkill { unit, ability } => {
                self.learn_requests.push((unit, ability));
            }
            // 聊天＝宿主侧事件：世界零语义（正常路径 Match 生效拍已拦截，
            // 此臂为直连 apply 调用方的穷举护栏）
            Order::Chat { .. } => {}
            // 施法＝进入 3.3 状态机（五闸都在 order_cast 里）。被拒即执行期
            // 拒绝：客户端拿**同一个原因码**（不分类，见 ApplyError 注）
            Order::Cast {
                ability,
                level,
                target,
                x,
                y,
                ..
            } => {
                let point = target.is_none().then_some((x, y));
                if !self.order_cast(id, ability, level, target, point) {
                    return Err(ApplyError::CastRejected);
                }
            }
        }
        // 发令事件入队（141：受理成功的命令镜像——脚本/网络/回放同径；
        // Cast 不入队见 orderev 模块注释）
        super::orderev::push(self, &o);
        Ok(())
    }
}
