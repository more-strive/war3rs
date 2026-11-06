//! 无头 bot 客户端：连上服务器 → 用 `ClientView` 维护自己的世界 →
//! 按**只读视图**决策并发命令。
//!
//! 与 Bevy 客户端共用同一套协议与视图类型，区别只在渲染——
//! 所以这条路径能在无 GPU 环境里先一步验穿整条链路（CI / 冒烟）。

use w3proto::{ClientView, EntityKind, Order, ServerMsg};

/// 无头客户端的运行模式
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ClientMode {
    /// 真打：只读视图驱动机器人发命令
    Play,
    /// 沉默玩家：占玩家槽、吃单侧迷雾流，但不发命令
    Watch,
    /// 观察位：不占玩家槽、全量无迷雾流，命令一律被拒
    Spectate,
}

/// 连上服务器打一局（或跑到时限）。
///
/// 收到 `GameOver` 打印本方视角终局后退回；三种模式共用同一条收帧/视图管线，
/// 区别只在加入方式与是否发命令。
pub fn run_headless(
    addr: &str,
    name: &str,
    mode: ClientMode,
    seconds: u64,
) -> Result<(), Box<dyn std::error::Error>> {
    let rt = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()?;
    rt.block_on(async move {
        let mut c = match mode {
            ClientMode::Spectate => w3net::Client::connect_spectate(addr, name).await?,
            _ => w3net::Client::connect(addr, name).await?,
        };
        if c.spectator {
            println!(
                "已加入   : 观察位 {}（{}Hz，服务器 {addr}）",
                c.player, c.tick_rate
            );
        } else {
            println!(
                "已加入   : 玩家 {} / 英雄 {} / {}Hz（服务器 {addr}）",
                c.player, c.hero, c.tick_rate
            );
        }
        let team = c.player / 3; // 观察位 ≥6 时无意义，但 Play 模式以外不会用到
        let mut view = ClientView::new();
        let mut last_send = u32::MAX;
        let mut commands = 0u32;
        // 命令延迟账本（与 NetBridge 同款；墙钟只进报告不进模拟 §5.5）
        let mut latency = crate::latency::LatencyLog::default();
        let deadline = tokio::time::Instant::now() + std::time::Duration::from_secs(seconds);

        while tokio::time::Instant::now() < deadline {
            // 吃干净积压的帧（真实客户端在渲染循环里做同样的事）
            while let Some(msg) = c.try_recv() {
                view.apply(&msg);
                match &msg {
                    ServerMsg::Snapshot(s) => latency.note_frame(s.tick),
                    ServerMsg::Delta(d) => latency.note_frame(d.tick),
                    _ => {}
                }
                if let ServerMsg::GameOver { winner } = msg {
                    println!(
                        "对局结束 : {}队胜（本地视图 tick {}，关键帧 {} / 增量 {} / 过期 {}）",
                        if winner == 0 { "西" } else { "东" },
                        view.tick,
                        view.keyframes,
                        view.deltas,
                        view.stale_frames
                    );
                    // 收尾：打印自己视角的最后一眼 + 命令延迟（DoD 取值面）
                    dump_view(&view);
                    dump_latency(&latency);
                    return Ok(());
                }
            }

            // 决策：每 20 tick 一次（与服务器机器人同节奏），只用自己的视图
            if mode == ClientMode::Play && view.tick != last_send && view.tick.is_multiple_of(20) {
                if let Some(o) = bot_order(&view, c.hero, team) {
                    last_send = view.tick;
                    if c.send_orders(view.tick, &[o]).await.is_ok() {
                        latency.note_send(view.tick);
                        commands += 1;
                    }
                }
            }
            tokio::time::sleep(std::time::Duration::from_millis(5)).await;
        }
        println!("超时退出 : tick {}，命令 {commands} 条", view.tick);
        dump_view(&view);
        dump_latency(&latency);
        Ok::<(), Box<dyn std::error::Error>>(())
    })
}

/// 命令延迟收尾报告（点击→首个可能生效帧到达；DoD「≤150ms」看 p50/max）
fn dump_latency(log: &crate::latency::LatencyLog) {
    let r = log.report();
    if r.count == 0 {
        println!("命令延迟 : 无样本（观察位/未发命令）");
        return;
    }
    println!(
        "命令延迟 : {} 样本，均值 {:.0}ms / p50 {:.0}ms / 最大 {:.0}ms（M5 DoD 线 150ms）",
        r.count,
        r.mean.as_millis(),
        r.p50.as_millis(),
        r.max.as_millis()
    );
}

/// 客户端 lawful 策略：视野内有敌人就打最近的，否则往敌方半场推进。
/// 注意它**只读 `ClientView`**——客户端拿不到的东西，机器人也拿不到。
pub fn bot_order(view: &ClientView, hero: u32, team: u8) -> Option<Order> {
    const ENGAGE_R2: i64 = 600 * 600;
    let me = view.entities.get(&hero)?;
    let mut best: Option<(i64, u32)> = None;
    for e in view.entities.values() {
        if e.team == team {
            continue;
        }
        let (dx, dy) = (e.x as i64 - me.x as i64, e.y as i64 - me.y as i64);
        let d2 = dx * dx + dy * dy;
        if d2 > ENGAGE_R2 {
            continue;
        }
        if best.map(|(bd, _)| d2 < bd).unwrap_or(true) {
            best = Some((d2, e.id));
        }
    }
    match best {
        Some((_, target)) => Some(Order::Attack { unit: hero, target }),
        // 自制单路竞技场：西古树 (128,1024)、东古树 (1920,1024)
        None => Some(Order::Move {
            unit: hero,
            x: if team == 0 { 1920 } else { 128 },
            y: 1024,
        }),
    }
}

/// 打印客户端视角的世界（无头客户端的"画面"）
fn dump_view(view: &ClientView) {
    println!(
        "本地视图 : tick {}，可见 {} 个实体（关键帧 {} / 增量 {} / 过期 {}）",
        view.tick,
        view.entities.len(),
        view.keyframes,
        view.deltas,
        view.stale_frames
    );
    let mut counts = std::collections::BTreeMap::new();
    for e in view.entities.values() {
        let k = match e.kind {
            EntityKind::Ancient => "古树",
            EntityKind::Hero => "英雄",
            EntityKind::Melee => "小兵",
            EntityKind::Script => "摆件",
        };
        *counts.entry((e.team, k)).or_insert(0usize) += 1;
    }
    for ((team, k), n) in &counts {
        println!(
            "           {}队 {k} × {n}",
            if *team == 0 { "西" } else { "东" }
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use w3proto::{EntityState, Snapshot};

    fn state(id: u32, team: u8, x: i16, y: i16) -> EntityState {
        EntityState {
            id,
            kind: EntityKind::Melee,
            team,
            x,
            y,
            hp: 100,
            max_hp: 100,
            mana: 0,
            max_mana: 0,
            illusion: false,
            ghost: false,
            action: Default::default(),
            facing: 255,
        }
    }

    fn view_of(entities: Vec<EntityState>) -> ClientView {
        let mut v = ClientView::new();
        v.apply(&ServerMsg::Snapshot(Snapshot {
            tick: 1,
            entities,
            events: vec![],
        }));
        v
    }

    #[test]
    fn attacks_nearest_visible_enemy() {
        let v = view_of(vec![
            state(7, 0, 1000, 1024),  // 我方英雄
            state(9, 0, 500, 500),    // 队友不算目标
            state(11, 1, 1200, 1024), // 敌人 200 近 ← 最近
            state(12, 1, 700, 1024),  // 敌人 300 远
            state(13, 1, 3000, 1024), // 视野外不接战
        ]);
        assert_eq!(
            bot_order(&v, 7, 0),
            Some(Order::Attack {
                unit: 7,
                target: 11
            })
        );
    }

    #[test]
    fn pushes_toward_enemy_half_without_targets() {
        let v = view_of(vec![state(7, 0, 1000, 1024)]);
        assert_eq!(
            bot_order(&v, 7, 0),
            Some(Order::Move {
                unit: 7,
                x: 1920,
                y: 1024
            })
        );
        let v = view_of(vec![state(8, 1, 1000, 1024)]);
        assert_eq!(
            bot_order(&v, 8, 1),
            Some(Order::Move {
                unit: 8,
                x: 128,
                y: 1024
            })
        );
    }

    #[test]
    fn no_hero_in_view_means_no_order() {
        let v = view_of(vec![state(9, 0, 500, 500)]);
        assert_eq!(bot_order(&v, 7, 0), None);
    }
}
