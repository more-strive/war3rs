//! 真人团战性能浸泡实测（acceptance 第 5 条首刀，2026-11-06）。
//!
//! capacity-and-performance.md 的单局核占比等估算（`*` 标记）待实测
//! 替换——本刀复用 187 十真人机器（**同策略同轨迹**，性能数字与已知
//! 终局 0@14903 对应〔224 勘误重锚，原 etoe 笔误期 15632〕）：逐 tick 计 `g.step()` 墙钟 → 分布统计；峰值
//! 实体数（负载画像）；**英雄册演化普查**——AInv 之外的技能是否随局
//! 出现（施法 e2e 可行性定案，真人链第 4 条余量顺手收口）。
//!
//! 断言：逐 tick < 50ms（20Hz 预算——实时对局的硬上限）+ 全程完成。
//! 观测数（p50/p90/p99/max、峰值实体）随提交记档进容量文档（标注
//! 机器/档位），后续语义刀挪动分布属预期、连数记档。

use super::{load_bridged_game, MAP};
use std::time::Instant;
use w3sim::Order;

/// 与 187 同策略（同轨迹——对齐其终局锚 0@14903，224 勘误重锚）
const DRIVE_EVERY: u32 = 40;
const TICK_CAP: u32 = 288_000;
/// 20Hz 实时预算的每 tick 墙钟上限（对局线程单核口径）
const TICK_BUDGET_MS: u128 = 50;
/// 勘误（第二百二十一刀）：etoe→etol（tenhumans 笔误家族——真图实存
/// 锚 etol）；修后天灾侧对称推进、轨迹与 dota_map/tenhumans 同源重锚
const ANCIENT: [i32; 2] = [i32::from_be_bytes(*b"etol"), i32::from_be_bytes(*b"unpl")];

fn heroes_of(w: &w3sim::World) -> Vec<(u32, u8)> {
    let mut v: Vec<_> = w
        .entities
        .iter()
        .filter(|e| {
            e.is_alive()
                && e.unit_definition
                    .is_some_and(|d| d.base.class.is_some_and(|c| c.is_hero))
        })
        .filter(|e| e.owner.is_some())
        .map(|e| (e.id, e.team))
        .collect();
    v.sort_unstable();
    v.dedup();
    v
}

fn ancient_pos(w: &w3sim::World, enemy_team: u8) -> Option<(f32, f32)> {
    w.entities
        .iter()
        .find(|e| {
            e.is_alive()
                && e.team == enemy_team
                && e.unit_definition
                    .is_some_and(|d| d.type_id == ANCIENT[enemy_team as usize % 2])
        })
        .map(|e| (e.x, e.y))
}

#[test]
#[ignore = "十真人性能浸泡（release ~20s；逐 tick 墙钟分布）"]
fn dota_ten_humans_performance_soak() {
    let Some(mut g) = load_bridged_game() else {
        eprintln!("跳过：缺少 {MAP}");
        return;
    };
    g.call("config").expect("config");
    g.call("main").expect("main");
    g.step().expect("聊天注册预热 1");
    g.step().expect("聊天注册预热 2");
    for player in 0..10u8 {
        let native = g.player_layout().native(player).expect("原生玩家槽");
        g.chat(native, "-ap").expect("模式输入");
    }
    w3cli::serve::enter_assisted_heroes(&mut g).expect("脚本选人及槽位映射");

    // 英雄册普查基线（出生册——187 已证 AInv×1）
    let mut book_kinds: std::collections::BTreeSet<i32> = std::collections::BTreeSet::new();
    for r in g.hero_panels() {
        let abilities = &r.abilities;
        for (code, _) in abilities {
            book_kinds.insert(*code);
        }
    }
    eprintln!("[book@spawn] {book_kinds:?}");

    let mut tick_ms: Vec<u128> = Vec::new();
    let mut entities_peak = 0usize;
    let mut winner = None;
    let total_start = Instant::now();
    for i in 0..TICK_CAP {
        let t0 = Instant::now();
        g.step().unwrap_or_else(|e| panic!("泵第 {i} tick: {e:?}"));
        let dt = t0.elapsed();
        if dt.as_millis() >= TICK_BUDGET_MS {
            panic!("tick {i} 墙钟 {}ms 超 20Hz 预算", dt.as_millis());
        }
        tick_ms.push(dt.as_micros());
        for _ in g.take_step_events() {}
        let tick = i + 1;
        if let Some(w) = g.winner() {
            winner = Some(w);
            break;
        }
        if tick % DRIVE_EVERY == 0 {
            let targets: Vec<(u32, f32, f32)> = {
                let w = g.world();
                heroes_of(&w)
                    .into_iter()
                    .filter_map(|(id, team)| ancient_pos(&w, 1 - team).map(|p| (id, p.0, p.1)))
                    .collect()
            };
            let mut world = g.world();
            for (id, ax, ay) in targets {
                let _ = world.apply(Order::AttackMove {
                    unit: id,
                    x: ax,
                    y: ay,
                });
            }
        }
        if tick % 1200 == 0 {
            let n = g.world().entities.len();
            entities_peak = entities_peak.max(n);
            // 册演化普查：AInv 之外是否出现
            let kinds: std::collections::BTreeSet<i32> = g
                .hero_panels()
                .iter()
                .flat_map(|r| r.abilities.iter().map(|(c, _)| *c))
                .collect();
            if kinds != book_kinds {
                eprintln!("[book@{tick}] 演化 {kinds:?}（基线 {book_kinds:?}）");
                book_kinds = kinds;
            }
        }
    }
    let total = total_start.elapsed();
    let tick = g.world().tick;

    tick_ms.sort_unstable();
    let q = |p: f64| -> u128 {
        let i = ((tick_ms.len() as f64 - 1.0) * p).round() as usize;
        tick_ms[i.min(tick_ms.len() - 1)]
    };
    eprintln!(
        "OBS soak: winner={winner:?} tick={tick} wall={:.1}s avg={:.0}µs p50={}µs p90={}µs p99={}µs max={}µs entities_peak={} book={:?}",
        total.as_secs_f64(),
        tick_ms.iter().sum::<u128>() as f64 / tick_ms.len() as f64,
        q(0.50),
        q(0.90),
        q(0.99),
        *tick_ms.last().unwrap_or(&0),
        entities_peak,
        book_kinds,
    );
    assert_eq!(
        winner,
        Some(0),
        "同策略应复现 bridge 类终局（0@14903，221 勘误重锚）"
    );
    assert_eq!(
        tick, 14_903,
        "轨迹漂移——与 dota_map/tenhumans 同源，数字逐位可比"
    );
    assert!(
        entities_peak > 100,
        "中期负载应显著（实体峰值 {entities_peak}）"
    );
}
