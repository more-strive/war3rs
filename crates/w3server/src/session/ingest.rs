//! 命令受理与定序域：所有权校验、(player, seq) 定序契约、单 tick 配额、
//! 待生效队列（`pending`）。生效（`world.apply`）在 [`super::Match::tick`]。

use std::collections::BTreeSet;

use w3proto::{EntityId, PlayerId};
use w3sim::Order as SimOrder;

use crate::view::visible_ids;
use crate::wire::Reject;
use crate::MAX_ORDERS_PER_TICK;

use super::slots::CONTROL_USER;
use super::Match;

impl Match {
    /// 提交命令批（seq 由服务器按该玩家自增），等价于
    /// `submit_seq(player, 上一条 + 1, orders)`。工具与测试用这个入口即可
    pub fn submit(&mut self, player: PlayerId, orders: &[SimOrder]) -> Vec<Reject> {
        let seq = self.last_seq.get(&player).copied().unwrap_or(0) + 1;
        self.submit_seq(player, seq, orders)
    }

    /// 提交命令批并指定序号：**校验所有权、按 seq 入队，等到 tick 边界才生效**。
    /// 返回被当场拒的命令（顺序对应）；生效期的拒绝见 [`Match::take_apply_errors`]。
    ///
    /// 定序契约在本层强制，而不是交给传输层：
    /// - 同玩家的 `seq` 必须严格递增，重复/倒退一律 [`Reject::StaleSeq`]——
    ///   迟到包不可能覆盖新命令，重放的命令流也不会被二次注入；
    /// - 应用顺序只由 `(player, seq)` 决定，与调用/到达顺序无关，
    ///   所以两个实例收到同一批命令的任何排列都会收敛到同一世界（可测：见
    ///   `submit_order_across_players_does_not_change_outcome`）。
    pub fn submit_seq(&mut self, player: PlayerId, seq: u64, orders: &[SimOrder]) -> Vec<Reject> {
        if self.slot_of(player).is_none() {
            return vec![Reject::NoSuchPlayer(player)];
        }
        // 2.6 组局刀·控制器闸：座位已非真人控制（AI 接管/脚本翻控）——
        // 整批拒。放在 seq 推进前：被接管座位的迟到/重放包不该推进
        // last_seq（否则交还真人后首令会被误判 StaleSeq）。聊天令不豁免：
        // 非真人座位没有聊天输入源，与单位令同一道门更诚实
        if self.player_control(player) != CONTROL_USER {
            return vec![Reject::NotUserControlled(player)];
        }
        let last = self.last_seq.get(&player).copied().unwrap_or(0);
        if seq <= last {
            return vec![Reject::StaleSeq { got: seq, last }];
        }
        // 刷包防护：单 tick 配额（含已排队未生效的）
        let queued = self.queued_orders(player);
        if queued + orders.len() > MAX_ORDERS_PER_TICK {
            return vec![Reject::OrderBudget {
                cap: MAX_ORDERS_PER_TICK,
            }];
        }
        let mut rejects = Vec::new();
        let mut accepted = Vec::new();
        // 攻击目标校验用：该玩家所属队伍的可见集合（受理时口径，纯函数于当前世界）。
        // 玩家在局已在前面上方校验过，这里直接取
        let team = self
            .slot_of(player)
            .unwrap_or_else(|| panic!("submit_seq 前置校验已保证玩家 {player} 在局"))
            .team;
        let vis: BTreeSet<EntityId> = visible_ids(&self.world(), team);
        for &o in orders {
            // 聊天令（真人聊天链）：无单位面——座位在局即受理（上方已校验），
            // 不走所有权/可见性闸：聊天不指向实体，构不成探测面
            if matches!(o, SimOrder::Chat { .. }) {
                accepted.push(o);
                continue;
            }
            // 排队令（ADR-0017 分刀 1）：闸按**内令**裁决（所有权/可见性
            // 是发令拍事实），通过后原样受理包裹形态——剥壳入队在 sim
            // apply。坏内码如实拒（同一码表；不静默放行坏字节）
            let gated = match o {
                SimOrder::Queued(intent) => intent.into_order(),
                plain => Some(plain),
            };
            let Some(gated) = gated else {
                rejects.push(Reject::NoSuchUnit(0));
                continue;
            };
            let actor = match gated {
                SimOrder::Move { unit, .. }
                | SimOrder::AttackMove { unit, .. }
                | SimOrder::Attack { unit, .. }
                | SimOrder::AttackTree { unit, .. }
                | SimOrder::Cast { unit, .. }
                | SimOrder::Stop { unit }
                | SimOrder::BuyItem { unit, .. }
                | SimOrder::UseItem { unit, .. }
                | SimOrder::UseItemOnDestructable { unit, .. }
                | SimOrder::PickupItem { unit, .. }
                | SimOrder::SwapItemSlots { unit, .. }
                | SimOrder::DropItem { unit, .. }
                | SimOrder::Hold { unit }
                | SimOrder::Patrol { unit, .. }
                | SimOrder::LearnSkill { unit, .. } => unit,
                // 上面已提前 continue，这里到不了——穷举护栏
                SimOrder::Chat { .. } => unreachable!("聊天令已在受理拍提前放行"),
                // 排队包裹已在 gated 归一展开——不可达；防御臂保 no-panic
                SimOrder::Queued(_) => 0,
            };
            // 三态：不存在/无主 → NoSuchUnit；属于别人 → NotYourUnit；属于你 → 受理。
            // 合成一个 bool 会把"我的英雄已阵亡"报成"不是你的单位"，
            // 而这两件事对玩家是完全不同的问题。
            // 先取值再 match：guard 若作为 scrutinee 会在整个 match（含 arms）
            // 存活，arms 内的 world() 重入即死锁（Mutex 不可重入）
            let owner = self.world().entity(actor).and_then(|e| e.owner);
            match owner {
                None => rejects.push(Reject::NoSuchUnit(actor)),
                Some(owner) if owner == player => {
                    // 敌方攻击目标必须此刻可见（隐身/雾外/残影/不存在一律同码）。
                    // 这道闸不做的话，改包客户端拿一串 id 挨个攻击试探，
                    // 单位的移动行为就是免费的隐身探测器。己方目标恒可见，不拦
                    // 攻击与目标施法共用同一道闸：指向的敌方必须此刻可见。
                    // 施法尤其不能漏——否则"能不能对雾里的 id 放出技能"就是
                    // 一台免费的隐身探测器（与攻击同码同义）
                    let aimed = match gated {
                        SimOrder::Attack { target, .. } => Some(target),
                        SimOrder::Cast { target, .. } => target,
                        SimOrder::BuyItem { shop, .. } => Some(shop),
                        // 目标形式用物品（Dagon 类）：与攻击/施法同一道
                        // 可见性闸——"能不能对雾里的 id 用物品"同样是探针
                        SimOrder::UseItem { target, .. } => target,
                        _ => None,
                    };
                    if let Some(target) = aimed {
                        let enemy = self.world().entity(target).is_none_or(|t| t.team != team);
                        if enemy && !vis.contains(&target) {
                            rejects.push(Reject::UnseenTarget(target));
                            continue;
                        }
                    }
                    accepted.push(o);
                }
                Some(_) => rejects.push(Reject::NotYourUnit(actor)),
            }
        }
        self.last_seq.insert(player, seq);
        if !accepted.is_empty() {
            self.pending.insert((player, seq), accepted);
        }
        rejects
    }

    /// 该玩家本 tick 已排队、尚未生效的命令条数
    pub(super) fn queued_orders(&self, player: PlayerId) -> usize {
        self.pending
            .range((player, 0)..=(player, u64::MAX))
            .map(|(_, v)| v.len())
            .sum()
    }

    /// 入队后单位可能改主、目标可能进入迷雾；执行边界再次校验。
    pub(super) fn authorize_pending(
        &self,
        player: PlayerId,
        order: SimOrder,
    ) -> Result<SimOrder, w3sim::ApplyError> {
        // 排队令剥壳递归（ADR-0017）：授权按**内令**裁决（所有权/可见性
        // 是发令拍事实），通过后原样回包——sim apply 剥壳再入队
        if let SimOrder::Queued(intent) = order {
            let inner = intent.into_order().ok_or(w3sim::ApplyError::NoSuchUnit)?;
            let ok = self.authorize_pending(player, inner)?;
            let re = w3sim::QueuedIntent::from_order(ok).ok_or(w3sim::ApplyError::NoSuchUnit)?;
            return Ok(SimOrder::Queued(re));
        }
        let unit = match order {
            SimOrder::Move { unit, .. }
            | SimOrder::AttackMove { unit, .. }
            | SimOrder::Attack { unit, .. }
            | SimOrder::AttackTree { unit, .. }
            | SimOrder::Cast { unit, .. }
            | SimOrder::Stop { unit }
            | SimOrder::BuyItem { unit, .. }
            | SimOrder::UseItem { unit, .. }
            | SimOrder::UseItemOnDestructable { unit, .. }
            | SimOrder::PickupItem { unit, .. }
            | SimOrder::SwapItemSlots { unit, .. }
            | SimOrder::DropItem { unit, .. }
            | SimOrder::Hold { unit }
            | SimOrder::Patrol { unit, .. }
            | SimOrder::LearnSkill { unit, .. } => unit,
            // 排队包裹在本函数入口已剥壳递归（上方 pre-arm return）——
            // 逻辑不可达；防御臂保穷举（坏形态如实拒）
            SimOrder::Queued(_) => return Err(w3sim::ApplyError::NoSuchUnit),
            // 聊天在 tick 生效拍被提前拦截，不会走到这里——直连调用方的
            // 穷举护栏（放行即由 Pump::chat 面处理）
            SimOrder::Chat { .. } => return Ok(order),
        };
        let world = self.world();
        let actor = world
            .entity(unit)
            .filter(|e| e.owner == Some(player))
            .ok_or(w3sim::ApplyError::NoSuchUnit)?;
        let target = match order {
            SimOrder::Attack { target, .. } => Some(target),
            SimOrder::Cast { target, .. } => target,
            SimOrder::BuyItem { shop, .. } => Some(shop),
            SimOrder::UseItem { target, .. } => target,
            _ => None,
        };
        if let Some(target) = target {
            if !visible_ids(&world, actor.team).contains(&target) {
                return Err(match order {
                    SimOrder::Cast { .. } => w3sim::ApplyError::CastRejected,
                    SimOrder::BuyItem { .. } => w3sim::ApplyError::BuyRejected,
                    SimOrder::UseItem { .. } => w3sim::ApplyError::UseItemRejected,
                    _ => w3sim::ApplyError::NoSuchUnit,
                });
            }
        }
        Ok(order)
    }
}
