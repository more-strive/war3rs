//! `w3cli sim` / `w3cli replay` —— 无头对局与录像校验。
//!
//! sim 每 tick 用几何 oracle 复核全部玩家的下行快照——迷雾泄漏自检，发现即报错。
//! 墙钟只进报告，不进模拟（ARCHITECTURE §5.5：模拟时间 = tick 数）。

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;
use std::time::Instant;
use w3proto::{GameEvent, ServerMsg, TICK_RATE_HZ};
use w3server::{bots, Match, ViewAudit, HASH_CHECKPOINT_EVERY, KEYFRAME_INTERVAL};

pub(crate) fn run(
    max_ticks: u32,
    save_replay: Option<&Path>,
    checkpoint_every: u32,
) -> Result<(), Box<dyn std::error::Error>> {
    println!("无头对局：单路 3v3（自制竞技场），西队推进 vs 东队挂机，tick 上限 {max_ticks}");
    let started = Instant::now();
    let mut m = Match::new_3v3();
    if checkpoint_every != HASH_CHECKPOINT_EVERY {
        m.set_hash_checkpoints(checkpoint_every);
    }
    let roster: Vec<(u8, u8)> = m.slots.iter().map(|s| (s.player, s.team)).collect();
    for (p, _) in &roster {
        m.drain(*p); // 丢弃 Welcome
    }
    let mut views: BTreeMap<u8, ViewAudit> = roster
        .iter()
        .map(|(p, t)| (*p, ViewAudit::new(*t)))
        .collect();

    let mut ticks = 0u32;
    let (mut keyframes, mut deltas) = (0u64, 0u64);
    let (mut entity_sum, mut event_sum, mut died_sum) = (0u64, 0u64, 0u64);
    let (mut bytes_sent, mut bytes_full_equiv) = (0u64, 0u64);
    // 关键帧引发的单 tick 突发：错峰前后对比（未错峰相位下 tick%100==0 六人同时收全量）
    let (mut peak_keyframe_tick, mut peak_keyframe_tick_unstaggered) = (0u64, 0u64);
    let mut game_over_to: Vec<u8> = Vec::new();
    while m.world().winner.is_none() && ticks < max_ticks {
        for (p, o) in bots::orders(&m, bots::Policy::Push, bots::Policy::Passive) {
            if let Some(r) = m.submit(p, &[o]).into_iter().next() {
                return Err(format!("tick {}: 机器人指令被拒：{r}", m.world().tick).into());
            }
        }
        // tick 前可见集合：事件负载审计的白名单；tick 后再取一份 post，
        // 残影审计靠它判定"成影的实体此刻确实不在雾外"
        let pre: Vec<BTreeSet<w3proto::EntityId>> = (0..2).map(|t| m.visible_ids(t)).collect();
        m.tick();
        ticks += 1;
        let post: Vec<BTreeSet<w3proto::EntityId>> = (0..2).map(|t| m.visible_ids(t)).collect();
        let tick_now = m.world().tick;
        let (mut kf_tick, mut kf_tick_unstaggered) = (0u64, 0u64);
        for (p, team) in &roster {
            let view = views.get_mut(p).expect("每个玩家都有视角");
            for msg in m.drain(*p) {
                let n = msg.encode().len() as u64;
                bytes_sent += n;
                // 关键帧导致的单 tick 突发：错峰只影响这一项（增量与事件突发不受影响）
                if matches!(&msg, ServerMsg::Snapshot(_)) {
                    kf_tick += n;
                    kf_tick_unstaggered += n;
                } else if tick_now.is_multiple_of(KEYFRAME_INTERVAL) {
                    // 未错峰相位：这个 tick 六人本该同时收全量
                    kf_tick_unstaggered += 6 + 19 * m.visible_state(*team).len() as u64;
                }
                match &msg {
                    ServerMsg::Snapshot(s) => {
                        keyframes += 1;
                        entity_sum += s.entities.len() as u64;
                        event_sum += s.events.len() as u64;
                        died_sum += s
                            .events
                            .iter()
                            .filter(|e| matches!(e, GameEvent::Died { .. }))
                            .count() as u64;
                        view.apply_snapshot(
                            &m.world(),
                            &pre[*team as usize],
                            &post[*team as usize],
                            s,
                        )
                        .map_err(|leak| format!("{leak}（玩家 {p} 下行）"))?;
                        // 全量口径：假如同 tick 发全量快照要多少字节（19 B/实体 + 6 B 头）
                        bytes_full_equiv += 6 + 19 * s.entities.len() as u64;
                    }
                    ServerMsg::Delta(d) => {
                        deltas += 1;
                        event_sum += d.events.len() as u64;
                        died_sum += d
                            .events
                            .iter()
                            .filter(|e| matches!(e, GameEvent::Died { .. }))
                            .count() as u64;
                        view.apply_delta(
                            &m.world(),
                            &pre[*team as usize],
                            &post[*team as usize],
                            d,
                        )
                        .map_err(|leak| format!("{leak}（玩家 {p} 下行）"))?;
                        let visible = m.visible_state(*team).len() as u64;
                        bytes_full_equiv += 6 + 19 * visible;
                    }
                    ServerMsg::GameOver { winner: _ } => game_over_to.push(*p),
                    // 拒因回执不参与带宽账：它按需发送、量级是"每玩家几次"
                    ServerMsg::Rejected { .. } => {}
                    ServerMsg::Welcome { .. } => unreachable!("Welcome 只在开局"),
                }
            }
        }
        // 跳过开局 6 tick 的首次同步（那时人人都是关键帧，峰值不代表稳态）
        if ticks > 6 {
            peak_keyframe_tick = peak_keyframe_tick.max(kf_tick);
            peak_keyframe_tick_unstaggered =
                peak_keyframe_tick_unstaggered.max(kf_tick_unstaggered);
        }
    }
    let elapsed_ms = started.elapsed().as_secs_f64() * 1000.0;
    let frames = keyframes + deltas;
    let quiet = 6 * ticks as u64 - frames;

    let winner = m.world().winner;
    let secs = ticks / TICK_RATE_HZ;
    println!(
        "结束     : tick {ticks}（{}:{:02}，{}Hz），胜者 {}",
        secs / 60,
        secs % 60,
        TICK_RATE_HZ,
        winner.map_or_else(
            || "无（达上限）".to_string(),
            |w| format!("{}队", if w == 0 { "西" } else { "东" })
        )
    );
    if winner.is_none() {
        println!("警告     : 达到 tick 上限未分胜负（对局设计或机器人策略有 bug 的信号）");
    } else {
        println!("终局送达 : 玩家 {game_over_to:?}");
    }
    println!(
        "录像     : 命令 {} 条（重放可逐 tick 复现，见 w3server 泄漏测试）",
        m.replay().len()
    );
    println!(
        "下行     : 关键帧 {keyframes} / 增量 {deltas} / 静默 {quiet}（6 玩家 × {ticks} tick），实体均 {}/关键帧，事件合计 {event_sum}（阵亡 {died_sum}）",
        entity_sum / keyframes.max(1)
    );
    println!(
        "带宽     : 实发 {:.1} KiB，逐 tick 全量口径 {:.1} KiB（省 {:.0}%）",
        bytes_sent as f64 / 1024.0,
        bytes_full_equiv as f64 / 1024.0,
        if bytes_full_equiv == 0 {
            0.0
        } else {
            (1.0 - bytes_sent as f64 / bytes_full_equiv as f64) * 100.0
        }
    );
    println!(
        "突发     : 关键帧单 tick 峰值 {} B（未错峰相位 {} B，降 {:.0}%）",
        peak_keyframe_tick,
        peak_keyframe_tick_unstaggered,
        if peak_keyframe_tick_unstaggered == 0 {
            0.0
        } else {
            (1.0 - peak_keyframe_tick as f64 / peak_keyframe_tick_unstaggered as f64) * 100.0
        }
    );
    println!("模拟哈希 : {:#018x}（确定性指纹）", m.world().hash());
    println!("泄漏自检 : ✓ 几何 oracle + 事件 id 白名单 + 增量重建，全部 {frames} 帧（§6.1）");

    if let Some(path) = save_replay {
        // 半份录像不许落盘：没分出胜负就没有终局哈希，重放无法断言"是否复现"
        let doc = m
            .replay_doc()
            .ok_or("对局未结束（达到 tick 上限）：拒绝写出半份录像")?;
        doc.save(path)?;
        // 写完立刻读回重放：写盘成功不等于内容可用
        let back = w3replay::Replay::open(path)?;
        let (orders, cps) = back.counts();
        let pb = back.play()?;
        let size = std::fs::metadata(path)?.len();
        println!(
            "录像     : {} （{} 字节：命令 {orders} 条 + 检查点 {cps} 个，{:.1} 字节/tick）",
            path.display(),
            size,
            size as f64 / pb.tick.max(1) as f64
        );
        println!(
            "录像自检 : ✓ 在全新世界上重放 {} tick / {} 个检查点全过，终局哈希 {:#018x}",
            pb.tick, pb.checkpoints, pb.final_hash
        );
    }
    println!(
        "耗时     : {elapsed_ms:.0} ms（{:.2} µs/tick，墙钟仅报告）",
        elapsed_ms * 1000.0 / ticks.max(1) as f64
    );
    Ok(())
}

/// 校验一份录像：解码 → 在全新世界上重放 → 逐检查点比哈希。
/// 失败时刻意打印分叉 tick —— 这正是录像存在的意义（把 bug 钉到一个可复现的 tick）
pub(crate) fn replay_run(file: &Path) -> Result<(), Box<dyn std::error::Error>> {
    let size = std::fs::metadata(file)?.len();
    let r = w3replay::Replay::open(file)?;
    let (orders, cps) = r.counts();
    let span = r.last_tick().max(1);
    println!("录像     : {} （{} 字节）", file.display(), size);
    println!(
        "格式     : W3RP v1，{}Hz，初始化 {:?}，槽位 {} 个",
        r.tick_rate,
        r.setup,
        r.slots.len()
    );
    println!(
        "内容     : 命令 {orders} 条 + 检查点 {cps} 个，跨度 {} tick（{:.1} s）",
        r.last_tick(),
        r.last_tick() as f64 / r.tick_rate.max(1) as f64
    );
    println!(
        "密度     : {:.1} 字节/tick（{:.1} KiB/s），初始哈希 {:#018x}",
        size as f64 / span as f64,
        size as f64 / span as f64 * r.tick_rate.max(1) as f64 / 1024.0,
        r.start_hash
    );
    for s in &r.slots {
        println!(
            "           玩家 {} → {}队，英雄 {}",
            s.player,
            if s.team == 0 { "西" } else { "东" },
            s.hero
        );
    }
    match r.play() {
        Ok(pb) => {
            println!(
                "重放     : ✓ {} tick / {} 条命令 / {} 个检查点全部一致，终局哈希 {:#018x}，胜者 {}",
                pb.tick,
                pb.orders,
                pb.checkpoints,
                pb.final_hash,
                pb.winner
                    .map_or_else(|| "无（未分胜负）".to_string(), |w| format!("{}队", if w == 0 { "西" } else { "东" }))
            );
            Ok(())
        }
        Err(e) => Err(format!(
            "{e}\n这条录像无法被本程序精确复现——先怀疑模拟逻辑改动，而不是录像损坏"
        )
        .into()),
    }
}
