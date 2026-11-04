//! `w3cli replay` —— 录像校验（重放对拍）。内置形态（3v3/5v5）直接在
//! 全新世界上重放（`w3replay::Replay::play`）；**脚本局**（serve --map
//! 真图局，Setup::ScriptedDota）走本文件的驱动器：组装链重建世界 →
//! 命令经 `Match::submit_seq` 走与实况同一道受理闸 → 逐拍 `Match::tick`
//! → 逐检查点比对世界哈希。成功 = 终局哈希与胜者与录像一致——
//! 「网络→模拟」链路无污染 + 组装确定性（93 刀两跑同终局哈希）之外的
//! 第三条腿：**从录像重建**。

use std::path::Path;
use std::time::Instant;
use w3replay::{Record, Replay, Setup};
use w3server::{order_from_wire, Match};

use crate::serve;

/// 脚本局重放结果（与 w3replay::Playback 同形，多一个组装锚）
#[derive(Debug)]
pub struct ScriptedPlayback {
    /// 重放到的最后 tick
    pub tick: u32,
    /// 组装锚（进场泵完成时的世界 tick）——录像命令/检查点的 tick 基准
    pub start_tick: u32,
    /// 应用的命令条数
    pub orders: u64,
    /// 比对通过的检查点数
    pub checkpoints: u64,
    /// 终局世界哈希
    pub final_hash: u64,
    pub winner: Option<u8>,
}

/// 校验一份录像：解码 → 重放 → 逐检查点比哈希。失败时刻意打印分叉
/// tick——这正是录像存在的意义（把 bug 钉到一个可复现的 tick 上）。
/// 脚本局需要 `--map`/`--game` 重建世界（组装链在本 crate，w3replay 侧
/// 对该形态直接拒收——见 ReplayError::ScriptedNeedsHost）。
pub fn replay_run(
    file: &Path,
    map: Option<&Path>,
    game: Option<&Path>,
) -> Result<(), Box<dyn std::error::Error>> {
    let size = std::fs::metadata(file)?.len();
    let r = Replay::open(file)?;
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
    let started = Instant::now();
    match r.setup {
        Setup::ScriptedDota => {
            let map =
                map.ok_or("脚本局录像需要 --map <地图.w3x> 重建世界（serve --map 落盘的对局）")?;
            let game = game.ok_or(
                "脚本局录像需要 --game <游戏安装目录> 重建世界（组装链要引擎脚本/对象数据）",
            )?;
            let pb = replay_scripted(&r, map, game)?;
            println!(
                "重放     : ✓ 组装锚 {} → 终局 {}，{} 条命令 / {} 个检查点全部一致，\
                 终局哈希 {:#018x}，胜者 {}（组装+重放耗时 {:.0}s，墙钟仅报告）",
                pb.start_tick,
                pb.tick,
                pb.orders,
                pb.checkpoints,
                pb.final_hash,
                pb.winner.map_or_else(
                    || "无（未分胜负）".to_string(),
                    |w| format!("{}队", if w == 0 { "西" } else { "东" })
                ),
                started.elapsed().as_secs_f64(),
            );
            Ok(())
        }
        // 内置形态：w3replay 自足重放（全新世界从 tick 1 起跑）
        _ => match r.play() {
            Ok(pb) => {
                println!(
                    "重放     : ✓ {} tick / {} 条命令 / {} 个检查点全部一致，终局哈希 {:#018x}，胜者 {}",
                    pb.tick,
                    pb.orders,
                    pb.checkpoints,
                    pb.final_hash,
                    pb.winner.map_or_else(
                        || "无（未分胜负）".to_string(),
                        |w| format!("{}队", if w == 0 { "西" } else { "东" })
                    )
                );
                Ok(())
            }
            Err(e) => Err(format!(
                "{e}\n这条录像无法被本程序精确复现——先怀疑模拟逻辑改动，而不是录像损坏"
            )
            .into()),
        },
    }
}

/// 脚本局重放入口：组装链重建世界（装载 + config/main + 英雄进场泵，
/// 与实况 serve 同一代码路径），起点哈希对上录像头后进驱动循环。
pub fn replay_scripted(r: &Replay, map: &Path, game: &Path) -> Result<ScriptedPlayback, String> {
    let (mut m, info) = serve::scripted_match_opts(map, game, true)
        .map_err(|e| format!("脚本世界组装失败：{e}"))?
        .ok_or_else(|| format!("地图缺席：{}", map.display()))?;
    let pb = drive_scripted(&mut m, r)?;
    eprintln!(
        "脚本重放 ：进场锚 {}，英雄 {} 名（组装回执）",
        info.entry_tick,
        info.heroes.len()
    );
    Ok(pb)
}

/// 驱动循环：与 `w3replay::Replay::play` 同构，三处差异（注释互指）：
/// 1. 世界来自组装链（进场泵后 tick = entry_tick），tick 基准是它而非 0；
/// 2. 命令经 `Match::submit_seq` 走与实况同一道受理闸（所有权/seq/可见性
///    ——录像里都是实况放行过的命令，重放再被拒即世界已分叉的信号）；
/// 3. 每拍 `Match::tick` 含视图投影（无消费者，drain 丢弃）——保真优先。
fn drive_scripted(m: &mut Match, r: &Replay) -> Result<ScriptedPlayback, String> {
    // 起点校验：组装确定性跨录像自证（实况与重放各自组装，同一装载链
    // 应产出同一世界——start_hash 对不上时先怀疑版本/装载顺序漂移）
    let start_tick = m.world().tick;
    let start_hash = m.world().hash();
    if start_hash != r.start_hash {
        return Err(format!(
            "起点哈希不符：录像 {:#018x}，本次组装 {:#018x}\
             （装载链或模拟版本漂移；93 刀口径下组装是确定性的）",
            r.start_hash, start_hash
        ));
    }
    let (end_tick, end_winner, end_hash) = r
        .end()
        .ok_or_else(|| "录像无 End 记录（对局未结束，写入被中断？）".to_string())?;
    if end_tick <= start_tick {
        return Err(format!(
            "终局 tick {end_tick} 不晚于组装锚 {start_tick}（录像与组装链不配套？）"
        ));
    }
    // tick 0 检查点（构造时手动推的起点）：start_hash 已校验，直接跳过
    let recs = &r.records[..];
    let mut idx = 0usize;
    while matches!(recs.get(idx), Some(Record::Checkpoint { tick: 0, .. })) {
        idx += 1;
    }
    let players: Vec<u8> = m.slots.iter().map(|s| s.player).collect();
    let (mut orders, mut checkpoints) = (0u64, 0u64);
    for t in (start_tick + 1)..=end_tick {
        // 本 tick 生效的命令：在拍边界前经受理闸注入（实况里它们也是
        // 在两拍之间到达的——生效 tick = world.tick + 1 = t）
        loop {
            match recs.get(idx) {
                Some(Record::Order(o)) if o.tick == t => {
                    let sim = order_from_wire(&o.order);
                    let rejects = m.submit_seq(o.player, o.seq, std::slice::from_ref(&sim));
                    if !rejects.is_empty() {
                        return Err(format!(
                            "tick {t} 命令被受理闸拒绝（实况曾放行）：{rejects:?}\
                             ——世界已分叉，先比对更早的检查点"
                        ));
                    }
                    orders += 1;
                    idx += 1;
                }
                Some(Record::Order(o)) if o.tick < t => {
                    return Err(format!(
                        "命令 tick {} 落在驱动 tick {t} 之前（记录乱序或起点锚漂移）",
                        o.tick
                    ));
                }
                _ => break,
            }
        }
        m.tick();
        // 无消费者：丢弃投影（与 w3net 每帧 drain 同位，防 outbox 无界堆积）
        for p in &players {
            let _ = m.drain(*p);
        }
        // 本 tick 的检查点
        loop {
            match recs.get(idx) {
                Some(Record::Checkpoint { tick, hash }) if *tick == t => {
                    checkpoints += 1;
                    idx += 1;
                    let actual = m.world().hash();
                    if actual != *hash {
                        return Err(format!(
                            "★ 回放分叉：tick {t} 哈希不符（录像 {hash:#018x}，重放 {actual:#018x}）"
                        ));
                    }
                }
                _ => break,
            }
        }
        if t.is_multiple_of(2000) {
            eprintln!("脚本重放 ：tick {t}/{end_tick}（命令 {orders}，检查点 {checkpoints}）");
        }
    }
    let final_hash = m.world().hash();
    if final_hash != end_hash {
        return Err(format!(
            "★ 终局哈希不符：录像 {end_hash:#018x}，重放 {final_hash:#018x}"
        ));
    }
    let winner = m.world().winner;
    if winner != end_winner {
        return Err(format!(
            "终局胜者不符：录像 {end_winner:?}，重放 {winner:?}"
        ));
    }
    Ok(ScriptedPlayback {
        tick: end_tick,
        start_tick,
        orders,
        checkpoints,
        final_hash,
        winner,
    })
}

#[cfg(test)]
mod tests;
