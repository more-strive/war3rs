//! 测试脚手架（`#[cfg(test)]`）：造一段有真实命令流的对局、模拟↔线上指令
//! 换算、用 `Vec<u8>` 当文件的编码器。reader/writer/playback 三域的 tests
//! 共用，避免各复制一份后悄悄漂移。

use crate::model::{OrderRecord, Record, Replay, Setup, SlotInfo};
use crate::writer::{ReplayHeader, ReplayWriter};
use w3proto::{quant, Tick};
use w3sim::{Kind, Order as SimOrder};

/// 造一段有真实命令流的对局：每 20 tick 让两个英雄前压，跑 `ticks` tick 后收尾
pub(crate) fn scripted_match(ticks: Tick, hash_every: u32) -> Replay {
    let mut w = Setup::SingleLane3v3
        .new_world()
        .expect("testkit 只造内置形态");
    let start_hash = w.hash();
    let slots: Vec<SlotInfo> = w
        .entities
        .iter()
        .filter(|e| e.kind == Kind::Hero)
        .filter_map(|e| {
            e.owner.map(|p| SlotInfo {
                player: p,
                team: e.team,
                hero: e.id,
            })
        })
        .collect();
    let mut records = Vec::new();
    for t in 1..=ticks {
        if t % 20 == 1 {
            for (p, hero, tx) in [(0u8, 3u32, 1500.0f32), (3, 6, 600.0)] {
                let o = SimOrder::Move {
                    unit: hero,
                    x: tx,
                    y: 1024.0,
                };
                w.apply(o).unwrap();
                records.push(Record::Order(OrderRecord {
                    tick: t,
                    player: p,
                    seq: (t as u64) / 20 + 1,
                    order: order_to_wire(&o),
                }));
            }
        }
        w.step();
        if hash_every > 0 && t.is_multiple_of(hash_every) {
            records.push(Record::Checkpoint {
                tick: t,
                hash: w.hash(),
            });
        }
    }
    records.push(Record::End {
        tick: w.tick,
        winner: w.winner,
        hash: w.hash(),
    });
    Replay {
        tick_rate: 20,
        hash_every,
        setup: Setup::SingleLane3v3,
        start_hash,
        slots,
        records,
    }
}

pub(crate) fn order_to_wire(o: &SimOrder) -> w3proto::Order {
    // 排队令（ADR-0017 分刀 1）：扁平载荷 → sim 内令 → 线内令 → 包裹——
    // 与 w3server::wire 同形（坏载荷防御兜底零位 Stop，录制面不可达）
    if let SimOrder::Queued(intent) = *o {
        let inner = intent.into_order().unwrap_or(SimOrder::Stop { unit: 0 });
        return w3proto::Order::queued(order_to_wire(&inner))
            .expect("非 Chat 内令必可排（Chat 在构造面被拒）");
    }
    order_to_wire_plain(o)
}

fn order_to_wire_plain(o: &SimOrder) -> w3proto::Order {
    match *o {
        SimOrder::Move { unit, x, y } => w3proto::Order::Move {
            unit,
            x: quant::encode_pos(x),
            y: quant::encode_pos(y),
        },
        // 排队包裹在 order_to_wire 入口已展开——穷举护栏（防御不炸）
        SimOrder::Queued(_) => w3proto::Order::Stop { unit: 0 },
        SimOrder::Attack { unit, target } => w3proto::Order::Attack { unit, target },
        SimOrder::Stop { unit } => w3proto::Order::Stop { unit },
        SimOrder::AttackMove { unit, x, y } => w3proto::Order::AttackMove {
            unit,
            x: quant::encode_pos(x),
            y: quant::encode_pos(y),
        },
        SimOrder::Cast {
            unit,
            ability,
            level,
            target,
            x,
            y,
        } => match target {
            Some(t) => w3proto::Order::Cast {
                unit,
                ability,
                level,
                target: t,
                x: 0,
                y: 0,
            },
            None => w3proto::Order::Cast {
                unit,
                ability,
                level,
                target: 0,
                x: quant::encode_pos(x),
                y: quant::encode_pos(y),
            },
        },
        SimOrder::BuyItem { unit, shop, item } => w3proto::Order::BuyItem { unit, shop, item },
        // 用物品（真人操作链）：与 Cast 同一两形往返
        SimOrder::UseItem {
            unit,
            slot,
            target,
            x,
            y,
        } => match target {
            Some(t) => w3proto::Order::UseItem {
                unit,
                slot,
                target: t,
                x: 0,
                y: 0,
            },
            None => w3proto::Order::UseItem {
                unit,
                slot,
                target: 0,
                x: quant::encode_pos(x),
                y: quant::encode_pos(y),
            },
        },
        // 学技能（真人操作链第二刀）：纯 id 面
        SimOrder::LearnSkill { unit, ability } => w3proto::Order::LearnSkill { unit, ability },
        // 普攻杀树令族（G2 攻击目标臂第二段）：纯 id 面直传（吃树同形）
        SimOrder::AttackTree { unit, destructible } => {
            w3proto::Order::AttackTree { unit, destructible }
        }
        SimOrder::UseItemOnDestructable {
            unit,
            slot,
            destructible,
        } => w3proto::Order::UseItemOnDestructable {
            unit,
            slot,
            destructible,
        },
        SimOrder::PickupItem { unit, item } => w3proto::Order::PickupItem { unit, item },
        // 物品槽两令（328 遗漏的第二处——playback 侧 177 已覆，本 match
        // 漏补致 workspace 红）：sim↔proto 同形直传
        SimOrder::SwapItemSlots { unit, a, b } => w3proto::Order::SwapItemSlots { unit, a, b },
        SimOrder::DropItem { unit, slot } => w3proto::Order::DropItem { unit, slot },
        SimOrder::Hold { unit } => w3proto::Order::Hold { unit },
        SimOrder::Patrol { unit, x, y } => w3proto::Order::Patrol {
            unit,
            x: w3proto::quant::encode_pos(x),
            y: w3proto::quant::encode_pos(y),
        },
        SimOrder::Chat { len, buf } => w3proto::Order::Chat { len, buf },
    }
}

/// 用 Vec<u8> 当文件：不碰磁盘也能测全部编解码路径
pub(crate) fn encode_to_vec(r: &Replay) -> Vec<u8> {
    let header = ReplayHeader {
        tick_rate: r.tick_rate,
        hash_every: r.hash_every,
        setup: r.setup,
        start_hash: r.start_hash,
        slots: r.slots.clone(),
    };
    let mut w = ReplayWriter::new(Vec::new(), &header).unwrap();
    for rec in &r.records {
        match rec {
            Record::Checkpoint { tick, hash } => w.checkpoint(*tick, *hash).unwrap(),
            Record::Order(o) => w.order(o).unwrap(),
            Record::End { tick, winner, hash } => w.finish(*tick, *winner, *hash).unwrap(),
        }
    }
    w.out
}
