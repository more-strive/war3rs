//! `w3cli client` —— 真客户端（无头版）。
//!
//! 连上服务器 → 用 `ClientView` 维护自己的世界 → 按**只读视图**决策并发命令。
//! 与 Bevy 客户端共用同一套协议与视图类型，区别只在渲染——
//! 所以这条路径能先一步验穿整条链路。

use w3proto::{ClientView, EntityKind, Order, ServerMsg};

pub(crate) fn run(
    addr: &str,
    name: &str,
    watch: bool,
    seconds: u64,
) -> Result<(), Box<dyn std::error::Error>> {
    let rt = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()?;
    rt.block_on(async move {
        let mut c = w3net::Client::connect(addr, name).await?;
        println!(
            "已加入   : 玩家 {} / 英雄 {} / {}Hz（服务器 {addr}）",
            c.player, c.hero, c.tick_rate
        );
        let team = c.player / 3;
        let mut view = ClientView::new();
        let mut last_send = u32::MAX;
        let mut commands = 0u32;
        let deadline = tokio::time::Instant::now() + std::time::Duration::from_secs(seconds);

        while tokio::time::Instant::now() < deadline {
            // 吃干净积压的帧（真实客户端在渲染循环里做同样的事）
            while let Some(msg) = c.try_recv() {
                view.apply(&msg);
                if let ServerMsg::GameOver { winner } = msg {
                    println!(
                        "对局结束 : {}队胜（本地视图 tick {}，关键帧 {} / 增量 {} / 过期 {}）",
                        if winner == 0 { "西" } else { "东" },
                        view.tick,
                        view.keyframes,
                        view.deltas,
                        view.stale_frames
                    );
                    // 收尾：打印自己视角的最后一眼
                    dump_view(&view);
                    return Ok(());
                }
            }

            // 决策：每 20 tick 一次（与服务器机器人同节奏），只用自己的视图
            if !watch && view.tick != last_send && view.tick.is_multiple_of(20) {
                if let Some(o) = bot_order(&view, c.hero, team) {
                    last_send = view.tick;
                    if c.send_orders(view.tick, &[o]).await.is_ok() {
                        commands += 1;
                    }
                }
            }
            tokio::time::sleep(std::time::Duration::from_millis(5)).await;
        }
        println!("超时退出 : tick {}，命令 {commands} 条", view.tick);
        dump_view(&view);
        Ok::<(), Box<dyn std::error::Error>>(())
    })
}

/// 客户端 lawful 策略：视野内有敌人就打最近的，否则往敌方半场推进。
/// 注意它**只读 `ClientView`**——客户端拿不到的东西，机器人也拿不到。
fn bot_order(view: &ClientView, hero: u32, team: u8) -> Option<Order> {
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
