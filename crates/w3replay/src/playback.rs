//! 回放域：★确定性重放——在全新世界上按原 tick 顺序重新应用命令、逐检查点
//! 比对哈希；成功 = 终局哈希与录像一致，失败 = 精确指出第一个对不上的 tick。
//! 这是本项目最实用的调试杠杆：任何 bug 都能被钉到一个可复现的 tick 上。

use crate::model::{Playback, Record, Replay, ReplayError};

impl Replay {
    /// ★ 确定性回放：在全新世界上重跑整局，逐检查点比对哈希。
    ///
    /// 成功 = 终局哈希与录像一致；失败 = 精确指出第一个对不上的 tick。
    pub fn play(&self) -> Result<Playback, ReplayError> {
        let mut world = self.setup.new_world()?;
        if world.hash() != self.start_hash {
            return Err(ReplayError::StartHashMismatch {
                expected: self.start_hash,
                actual: world.hash(),
            });
        }
        let end = self.end().ok_or(ReplayError::MissingEnd)?;
        // 按 tick 分组（记录已校验单调，可直接顺序消费）
        let mut idx = 0usize;
        let recs = &self.records;
        let (mut orders, mut checkpoints) = (0u64, 0u64);

        // tick 0 的检查点（可选）：起点状态的第二道校验证
        while idx < recs.len() {
            match recs[idx] {
                Record::Checkpoint { tick: 0, hash } => {
                    if world.hash() != hash {
                        return Err(ReplayError::StartHashMismatch {
                            expected: hash,
                            actual: world.hash(),
                        });
                    }
                    checkpoints += 1;
                    idx += 1;
                }
                _ => break,
            }
        }

        for t in 1..=end.0 {
            // 本 tick 生效的命令：顺序 = 文件顺序 = 原对局的 (player, seq) 序
            while idx < recs.len() {
                match recs[idx] {
                    Record::Order(o) if o.tick == t => {
                        world.apply(to_sim_order(&o.order)).map_err(|e| {
                            ReplayError::OrderRejected {
                                tick: t,
                                reason: format!("{e:?}"),
                            }
                        })?;
                        orders += 1;
                        idx += 1;
                    }
                    Record::Order(o) if o.tick < t => {
                        return Err(ReplayError::RecordsOutOfOrder {
                            tick: o.tick,
                            prev: t,
                        })
                    }
                    _ => break,
                }
            }
            world.step();
            // 本 tick 的检查点
            while idx < recs.len() {
                match recs[idx] {
                    Record::Checkpoint { tick, hash } if tick == t => {
                        checkpoints += 1;
                        idx += 1;
                        if world.hash() != hash {
                            return Err(ReplayError::Diverged {
                                tick: t,
                                expected: hash,
                                actual: world.hash(),
                            });
                        }
                    }
                    _ => break,
                }
            }
        }
        let final_hash = world.hash();
        if final_hash != end.2 {
            return Err(ReplayError::Diverged {
                tick: end.0,
                expected: end.2,
                actual: final_hash,
            });
        }
        Ok(Playback {
            tick: end.0,
            orders,
            checkpoints,
            final_hash,
            winner: end.1,
        })
    }
}

/// 线上指令（量化坐标）→ 模拟指令（世界坐标）。
/// 唯一换算点在 w3server，这里复刻一份只是因为 w3replay 不能依赖 w3server
/// （那会把对局逻辑拖进回放工具）；两处都由 [`w3proto::quant`] 保证同一量化格。
fn to_sim_order(o: &w3proto::Order) -> w3sim::Order {
    match *o {
        w3proto::Order::Move { unit, x, y } => w3sim::Order::Move {
            unit,
            x: w3proto::quant::decode_pos(x),
            y: w3proto::quant::decode_pos(y),
        },
        w3proto::Order::Attack { unit, target } => w3sim::Order::Attack { unit, target },
        w3proto::Order::Stop { unit } => w3sim::Order::Stop { unit },
        // 攻击移动（姿态令）：与 w3server::wire 同一换算（quant 同格）——
        // 回放侧依赖 apply 的原子语义，姿态随令落不丢
        w3proto::Order::AttackMove { unit, x, y } => w3sim::Order::AttackMove {
            unit,
            x: w3proto::quant::decode_pos(x),
            y: w3proto::quant::decode_pos(y),
        },
        // 施法：与 w3server::wire 同一归一（目标施法的 x/y 在线上是 0 填充）
        w3proto::Order::Cast {
            unit,
            ability,
            level,
            target,
            x,
            y,
        } => w3sim::Order::Cast {
            unit,
            ability,
            level,
            target: (target != 0).then_some(target),
            x: w3proto::quant::decode_pos(x),
            y: w3proto::quant::decode_pos(y),
        },
        // 购物（3.4 购买链）：纯 id 面——与 w3server::wire 同形
        w3proto::Order::BuyItem { unit, shop, item } => w3sim::Order::BuyItem { unit, shop, item },
        // 用物品（真人操作链）：target/点 与 Cast 同一归一（目标形式线上
        // x/y 是 0 填充，解侧不读）
        w3proto::Order::UseItem {
            unit,
            slot,
            target,
            x,
            y,
        } => w3sim::Order::UseItem {
            unit,
            slot,
            target: (target != 0).then_some(target),
            x: w3proto::quant::decode_pos(x),
            y: w3proto::quant::decode_pos(y),
        },
        // 学技能（真人操作链第二刀）：纯 id 面——与 w3server::wire 同形
        w3proto::Order::LearnSkill { unit, ability } => w3sim::Order::LearnSkill { unit, ability },
        // 吃树令族（G3 交互腿）：纯 id 面（回放换算与 wire 同格——289
        // 「playback/testkit 同格复刻」纪律）
        w3proto::Order::UseItemOnDestructable {
            unit,
            slot,
            destructible,
        } => w3sim::Order::UseItemOnDestructable {
            unit,
            slot,
            destructible,
        },
        // 拾取令族（G4 地面物品）：纯 id 面（回放换算同格）
        w3proto::Order::PickupItem { unit, item } => w3sim::Order::PickupItem { unit, item },
        // 保持姿态（H 键）：纯 id 面（回放换算同格）
        w3proto::Order::Hold { unit } => w3sim::Order::Hold { unit },
        // 巡逻（P 键）：纯 id+量化面（回放换算同格）
        w3proto::Order::Patrol { unit, x, y } => w3sim::Order::Patrol {
            unit,
            x: w3proto::quant::decode_pos(x),
            y: w3proto::quant::decode_pos(y),
        },
        w3proto::Order::SwapItemSlots { unit, a, b } => w3sim::Order::SwapItemSlots { unit, a, b },
        w3proto::Order::DropItem { unit, slot } => w3sim::Order::DropItem { unit, slot },
        w3proto::Order::AttackTree { unit, destructible } => {
            w3sim::Order::AttackTree { unit, destructible }
        }
        // 聊天（真人聊天链）：字节面直通——重放侧经 Match 同一道生效拍拦截
        w3proto::Order::Chat { len, buf } => w3sim::Order::Chat { len, buf },
        // Shift 排队（ADR-0017 分刀 1）：内码 → proto 内令 → sim 内令 →
        // 扁平载荷——与 w3server::wire 同一换算格（本文件是它的回放复刻，
        // quant 同格纪律）；坏内码落零值 tag 意图，sim 剥壳如实拒收
        w3proto::Order::Queued { len, buf } => {
            let bytes = &buf[..(len as usize).min(18)];
            let intent = w3proto::Order::decode(bytes)
                .ok()
                .map(|(o, _)| o)
                .map(|o| to_sim_order(&o))
                .and_then(w3sim::QueuedIntent::from_order)
                .unwrap_or(w3sim::QueuedIntent::BAD_PAYLOAD);
            w3sim::Order::Queued(intent)
        }
    }
}

#[cfg(test)]
mod tests;
