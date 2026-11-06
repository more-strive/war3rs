//! 传输层集成测试（需要 `server` 特性）：一切走真 TCP，不碰服务器内部状态。
#![cfg(feature = "server")]

use std::net::SocketAddr;
use std::sync::Arc;
use std::time::{Duration, Instant};

use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpStream;

use w3net::{wait_snapshot, Client, Server, Stats, SLOT_COUNT, SPECTATOR_COUNT};
use w3proto::{ClientView, EntityKind, Order, PlayerId, ServerMsg, TICK_RATE_HZ};

/// 默认工厂（`Match::new_5v5`）的对局槽数——2.6 组局刀 SLOT_COUNT 12 化后
/// 与传输容量解耦：钉 5v5 整局形态的测试用本常数，满 16 槽形测试才用
/// SLOT_COUNT（配 12 槽工厂）
const FIVE_VS_FIVE: usize = 10;

async fn start(tick_ms: u64) -> (SocketAddr, Arc<Stats>, tokio::task::JoinHandle<()>) {
    let srv = Server::bind_tuned("127.0.0.1:0", tick_ms, 1).await.unwrap();
    let addr = srv.local_addr().unwrap();
    let stats = srv.stats();
    let h = tokio::spawn(async move {
        let _ = srv.run().await;
    });
    (addr, stats, h)
}

#[tokio::test]
async fn two_clients_join_get_distinct_slots_and_distinct_heroes() {
    let (addr, _stats, h) = start(50).await;
    let mut a = Client::connect(&addr.to_string(), "甲").await.unwrap();
    let mut b = Client::connect(&addr.to_string(), "乙").await.unwrap();
    assert_ne!(a.player, b.player, "槽位必须互斥");
    assert_ne!(a.hero, b.hero, "不同玩家掌控不同英雄");
    assert_eq!(a.tick_rate, TICK_RATE_HZ);
    assert!(wait_snapshot(&mut a).await.is_some());
    assert!(wait_snapshot(&mut b).await.is_some());
    h.abort();
}

#[tokio::test]
async fn welcome_carries_own_hero() {
    let (addr, _stats, h) = start(50).await;
    let mut c = Client::connect(&addr.to_string(), "甲").await.unwrap();
    let snap = wait_snapshot(&mut c).await.expect("应有快照");
    let me = snap
        .entities
        .iter()
        .find(|e| e.id == c.hero)
        .expect("自己的英雄必须在自己视野里");
    assert_eq!(me.kind, EntityKind::Hero);
    let heroes: Vec<u32> = snap
        .entities
        .iter()
        .filter(|e| e.kind == EntityKind::Hero)
        .map(|e| e.id)
        .collect();
    assert!(heroes.contains(&c.hero));
    h.abort();
}

#[tokio::test]
async fn seventh_client_is_refused() {
    // 12 槽脚本工厂（2.6 组局刀·容量 12 化）：传输池 SLOT_COUNT 张座
    // 全部可入，满员拒的是真正的第 13 人。默认 5v5 工厂只有 10 槽——
    // 第 11/12 人会更早被「对局无此槽位」拒掉（专门的哑座测试）
    let make: Box<dyn FnOnce() -> w3server::Match + Send> = Box::new(|| {
        let world = std::sync::Arc::new(std::sync::Mutex::new(w3sim::World::new_single_lane_5v5()));
        w3server::Match::new_scripted_with_slots(
            world,
            Box::new(w3server::SyntheticPump),
            (0..12).map(|p| (p, if p < 6 { 0 } else { 1 })).collect(),
        )
    });
    let srv = Server::bind_tuned("127.0.0.1:0", 50, 1)
        .await
        .unwrap()
        .with_sim(make);
    let addr = srv.local_addr().unwrap();
    let stats = srv.stats();
    let h = tokio::spawn(async move {
        let _ = srv.run().await;
    });
    let mut clients = Vec::new();
    for i in 0..SLOT_COUNT {
        clients.push(
            Client::connect(&addr.to_string(), &format!("p{i}"))
                .await
                .unwrap_or_else(|e| panic!("第 {i} 个客户端应成功：{e}")),
        );
    }
    // 满员 → 握手失败（连接被关）
    let extra = Client::connect(&addr.to_string(), "多余").await;
    assert!(extra.is_err(), "池满后的下一个客户端应被拒");
    assert_eq!(stats.get(&stats.refused), 1);
    h.abort();
}

/// 哑座收口（2.6 组局刀）：默认工厂 5v5（10 槽）+ 传输池 12 座——
/// 第 11 人拿到传输座但对局无此槽：**还池 + 握手拒**，而不是连上后
/// 永远收不到 Welcome 的哑座（reset_outbox 对无槽座不发）
#[tokio::test]
async fn seats_beyond_match_slots_are_refused_not_muted() {
    let (addr, stats, h) = start(50).await;
    let mut clients = Vec::new();
    for i in 0..10 {
        clients.push(
            Client::connect(&addr.to_string(), &format!("p{i}"))
                .await
                .unwrap_or_else(|e| panic!("5v5 局第 {i} 人应成功：{e}")),
        );
    }
    let extra = Client::connect(&addr.to_string(), "十一").await;
    assert!(extra.is_err(), "对局无此槽位 → 握手失败（非哑座）");
    assert_eq!(stats.get(&stats.refused), 1);
    // 座位已还池但局里始终无槽——再来一个同样拒
    let another = Client::connect(&addr.to_string(), "十二").await;
    assert!(another.is_err());
    assert_eq!(stats.get(&stats.refused), 2);
    // 玩家容量拒绝不应污染独立观察池：哑座还池后观察位仍可入局，
    // 且收到完整视图；这样锁定的是 12 个玩家传输座与 10 个对局槽的分离。
    let mut observer = Client::connect_spectate(&addr.to_string(), "观察者")
        .await
        .expect("玩家哑座拒绝不应占用观察位");
    assert!(observer.spectator);
    assert!(observer.player >= SLOT_COUNT as u8);
    assert!(
        wait_snapshot(&mut observer).await.is_some(),
        "独立观察位应正常收到快照"
    );
    assert_eq!(stats.get(&stats.joins), 11, "10 玩家 + 1 观察位入局");
    assert_eq!(stats.get(&stats.refused), 2, "只有两个哑座玩家被拒");
    // 已入座的 10 人不受影响（首帧照常）
    for (i, c) in clients.iter_mut().enumerate().take(2) {
        assert!(
            wait_snapshot(c).await.is_some(),
            "第 {i} 名在座玩家的快照不应受哑座拒绝影响"
        );
    }
    h.abort();
}

// ---------------------------------------------------------------- 观察位

/// 观察位收全量无迷雾视图；对照同 tick 的西队玩家仍有迷雾——
/// 证明"看见双方古树"真的是观察位口径，不是服务端忘了过滤
#[tokio::test]
async fn spectator_sees_both_teams_while_players_have_fog() {
    let (addr, _stats, h) = start(5).await;
    let mut player = Client::connect(&addr.to_string(), "甲").await.unwrap();
    let mut spec = Client::connect_spectate(&addr.to_string(), "看戏")
        .await
        .unwrap();
    assert!(spec.spectator, "握手应带回观察位标记");
    assert_eq!(spec.hero, 0, "观察位 hero = 0 哨兵");
    assert!(spec.player >= SLOT_COUNT as u8, "观察位 id 在玩家槽之外");

    let p_snap = wait_snapshot(&mut player).await.unwrap();
    let s_snap = wait_snapshot(&mut spec).await.unwrap();
    let ancient = |s: &w3proto::Snapshot, team: u8| {
        s.entities
            .iter()
            .any(|e| e.kind == EntityKind::Ancient && e.team == team)
    };
    assert!(
        ancient(&s_snap, 0) && ancient(&s_snap, 1),
        "观察位应见双方古树"
    );
    assert!(!ancient(&p_snap, 1), "西队玩家开局不该见东古树（迷雾对照）");
    assert!(ancient(&p_snap, 0));
    assert!(s_snap.entities.iter().all(|e| !e.ghost), "观察位视图无残影");
    h.abort();
}

/// 观察位命令：走与玩家同一通道，由 Match 的槽位闸整批拒（NotInMatch 回执）
#[tokio::test]
async fn spectator_commands_are_rejected() {
    let (addr, stats, h) = start(5).await;
    let mut spec = Client::connect_spectate(&addr.to_string(), "看戏")
        .await
        .unwrap();
    let snap = wait_snapshot(&mut spec).await.unwrap();
    spec.send_orders(snap.tick, &[Order::Stop { unit: 3 }])
        .await
        .unwrap();

    let deadline = tokio::time::Instant::now() + std::time::Duration::from_secs(2);
    let mut got = false;
    while tokio::time::Instant::now() < deadline {
        while let Some(msg) = spec.try_recv() {
            if let ServerMsg::Rejected { code } = msg {
                assert_eq!(code, w3proto::RejectCode::NotInMatch);
                got = true;
            }
        }
        if got {
            break;
        }
        tokio::time::sleep(std::time::Duration::from_millis(10)).await;
    }
    assert!(got, "观察位命令应收到 NotInMatch 拒因");
    assert!(stats.get(&stats.rejected_cmds) >= 1);
    h.abort();
}

/// 观察位容量独立于玩家槽：满了拒绝，且不挤占玩家位
#[tokio::test]
async fn spectator_slots_are_limited() {
    let (addr, stats, h) = start(5).await;
    // 保活：连接在循环内 drop 会让槽位归还池子，测不出满员
    let mut held = Vec::new();
    for i in 0..SPECTATOR_COUNT {
        let mut c = Client::connect_spectate(&addr.to_string(), &format!("看{i}"))
            .await
            .unwrap_or_else(|e| panic!("观察位 {i} 应成功：{e}"));
        assert!(wait_snapshot(&mut c).await.is_some());
        held.push(c);
    }
    let extra = Client::connect_spectate(&addr.to_string(), "多余").await;
    assert!(extra.is_err(), "第 5 个观察位应被拒");
    assert_eq!(stats.get(&stats.refused), 1);
    // 玩家槽不受观察位占用影响
    let mut p = Client::connect(&addr.to_string(), "玩家").await.unwrap();
    assert!(p.player < SLOT_COUNT as u8);
    assert!(wait_snapshot(&mut p).await.is_some());
    drop(held);
    h.abort();
}

#[tokio::test]
async fn oversized_frame_closes_connection_but_server_survives() {
    let (addr, stats, h) = start(50).await;
    let mut raw = TcpStream::connect(addr).await.unwrap();
    // 声明 1 MiB 帧 → 服务端必须立刻拒绝，而不是分配 1 MiB 再说
    raw.write_all(&(1_048_576u32).to_le_bytes()).await.unwrap();
    let mut buf = [0u8; 1];
    let n = raw.read(&mut buf).await.unwrap_or(0);
    assert_eq!(n, 0, "服务端应关闭该连接");
    // 服务本身还活着
    let mut ok = Client::connect(&addr.to_string(), "正常").await.unwrap();
    assert!(wait_snapshot(&mut ok).await.is_some());
    assert!(stats.get(&stats.bad_frames) >= 1);
    h.abort();
}

#[tokio::test]
async fn garbage_first_frame_is_rejected() {
    let (addr, stats, h) = start(50).await;
    let mut raw = TcpStream::connect(addr).await.unwrap();
    let junk = vec![0xEEu8; 8];
    raw.write_all(&(junk.len() as u32).to_le_bytes())
        .await
        .unwrap();
    raw.write_all(&junk).await.unwrap();
    let mut buf = [0u8; 1];
    assert_eq!(raw.read(&mut buf).await.unwrap_or(0), 0);
    let mut ok = Client::connect(&addr.to_string(), "正常").await.unwrap();
    assert!(wait_snapshot(&mut ok).await.is_some());
    assert!(stats.get(&stats.bad_frames) >= 1);
    h.abort();
}

#[tokio::test]
async fn commands_flow_and_bad_ones_are_rejected() {
    let (addr, stats, h) = start(50).await;
    let mut c = Client::connect(&addr.to_string(), "甲").await.unwrap();
    let snap = wait_snapshot(&mut c).await.unwrap();
    let hero = c.hero;
    c.send_orders(
        snap.tick,
        &[Order::Move {
            unit: hero,
            x: 300,
            y: 1024,
        }],
    )
    .await
    .unwrap();
    // 越权命令（指挥别人的兵）应被 Match 拒——用**他人单位的真实 id**
    // （→ NotYourUnit 硬拒；不存在 id 会撞 NoSuchUnit 的迟到目标歧义，
    // 七十一刀起被归入容忍族——越权语义须用真实他人单位来锁）
    let my_team = snap
        .entities
        .iter()
        .find(|e| e.id == hero)
        .map(|e| e.team)
        .unwrap_or(0);
    // 同队他人英雄：共享视野可见、owner 是别的玩家——迷雾内看不到敌方
    // 英雄（泄漏过滤在工作），越权语义用队友兵锁
    let foe = snap
        .entities
        .iter()
        .find(|e| e.kind == w3proto::EntityKind::Hero && e.team == my_team && e.id != hero)
        .map(|e| e.id)
        .unwrap_or(hero.wrapping_add(1));
    c.send_orders(snap.tick, &[Order::Stop { unit: foe }])
        .await
        .unwrap();
    // ack 来自未来 = 坏客户端，直接拒
    c.send_orders(snap.tick + 10_000, &[Order::Stop { unit: hero }])
        .await
        .unwrap();
    tokio::time::sleep(Duration::from_millis(200)).await;
    assert!(stats.get(&stats.rejected_cmds) >= 2, "应记录至少 2 条拒绝");
    h.abort();
}

// ---------------------------------------------------------------- 端到端：真客户端打完整一局

/// 客户端 lawful 策略：**只读自己的视图**。
/// 视野内有敌人就打最近的；视野内没有目标就往敌方半场走
/// （坐标是静态地图数据，不是隐藏状态——人类玩家也看得见地图）。
///
/// 只打 600 单位内的敌人这点很关键：无差别攻击最近的可见敌人会被兵线牵着走，
/// 永远推不到对面基地（第一版就是这么写的，一局要跑 9000+ tick）。
fn push_orders(view: &ClientView, hero: u32, team: u8) -> Option<Order> {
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

/// 十个真客户端（真 TCP、真服务器、真增量）打完一局（DoD 10 人局，
/// 组局 12 化刀起 6→10）：
/// - 同队客户端的视图必须**逐帧一致**（增量合并与关键帧重建的正确性）
/// - 必须收到 GameOver，且胜者只有一个
/// - 机器人命令不该被拒（配额、seq、越权任一环节出问题都会在这里暴露）
#[tokio::test]
async fn ten_clients_play_a_full_match_over_tcp() {
    // 快进：每次唤醒推进 20 个 tick（模拟语义不变，下发仍逐 tick）。
    // Windows 的定时器粒度约 15.6 ms，老老实实 1 tick/唤醒跑一局要 17 s。
    let srv = Server::bind_tuned("127.0.0.1:0", 5, 20).await.unwrap();
    let addr = srv.local_addr().unwrap();
    let stats = srv.stats();
    let h = tokio::spawn(async move {
        let _ = srv.run().await;
    });
    let addr_s = addr.to_string();

    let mut clients: Vec<Client> = Vec::new();
    for i in 0..FIVE_VS_FIVE {
        clients.push(
            Client::connect(&addr_s, &format!("bot{i}"))
                .await
                .unwrap_or_else(|e| panic!("第 {i} 个客户端应连上：{e}")),
        );
    }
    let players: Vec<PlayerId> = clients.iter().map(|c| c.player).collect();
    let heroes: Vec<u32> = clients.iter().map(|c| c.hero).collect();
    let mut views: Vec<ClientView> = (0..FIVE_VS_FIVE).map(|_| ClientView::new()).collect();
    let mut sent_at: Vec<u32> = vec![u32::MAX; FIVE_VS_FIVE];

    let deadline = Instant::now() + Duration::from_secs(30);
    let mut winner_seen = 0usize;
    let mut frames = 0u32;

    while Instant::now() < deadline && winner_seen < FIVE_VS_FIVE {
        let mut got = false;
        for i in 0..FIVE_VS_FIVE {
            while let Some(msg) = clients[i].try_recv() {
                views[i].apply(&msg);
                frames += 1;
                got = true;
                if matches!(msg, ServerMsg::GameOver { .. }) {
                    winner_seen += 1;
                }
            }
        }
        // 决策：按自己视图，每 20 tick 一次（与服务器机器人同节奏）
        for i in 0..FIVE_VS_FIVE {
            let team = players[i] / (FIVE_VS_FIVE as PlayerId / 2);
            if team != 0 {
                continue; // 东队挂机，对局才有明确走向
            }
            let tick = views[i].tick;
            if tick == sent_at[i] || !tick.is_multiple_of(20) {
                continue;
            }
            if let Some(o) = push_orders(&views[i], heroes[i], team) {
                sent_at[i] = tick;
                let _ = clients[i].send_orders(tick, &[o]).await;
            }
        }
        // ★ 必须无条件让出：单线程 runtime 上忙等会把模拟任务饿死
        //   （踩过一次：only-sleep-when-idle 让每 tick 变成 13 ms）
        let _ = got;
        tokio::time::sleep(Duration::from_millis(1)).await;
    }

    eprintln!(
        "端到端：终局 tick={} 帧数={} lagged={} keyframes={}",
        views[0].tick,
        frames,
        stats.get(&stats.lagged_frames),
        views[0].keyframes
    );
    assert_eq!(
        winner_seen, FIVE_VS_FIVE,
        "十个客户端都应收到 GameOver（实际 {winner_seen}；{} tick 后超时）",
        views[0].tick
    );
    let winner = views[0].winner.expect("应有胜者");
    assert!(
        views.iter().all(|v| v.winner == Some(winner)),
        "胜者必须一致"
    );

    // 同队视图逐字段一致：增量的 removed/upsert 只要错一次就会在这里炸
    for team in 0..2u8 {
        let idx: Vec<usize> = (0..FIVE_VS_FIVE)
            .filter(|i| players[*i] / (FIVE_VS_FIVE as PlayerId / 2) == team)
            .collect();
        let a = &views[idx[0]];
        for &j in &idx[1..] {
            assert_eq!(a.entities, views[j].entities, "同队客户端视图必须一致");
            assert_eq!(a.tick, views[j].tick, "同队客户端 tick 必须一致");
        }
    }

    // 每个客户端都真的合并过增量（否则"一致"可能只是都没收到东西）
    assert!(
        views.iter().all(|v| v.deltas > 0 || v.keyframes > 1),
        "每个客户端都该有真实帧流"
    );
    assert!(frames > 0);

    // 命令通道健康：硬拒绝（配额/seq/越权任一环节坏了都会红）必须为零；
    // "目标不可见"是合法偶发——机器人按最新帧选中的目标可能在命令落地前
    // 阵亡/出雾，服务器正确地拒了它。给它一个宽松上限只为防退化成无视野乱点
    assert_eq!(stats.get(&stats.rejected_cmds), 0, "机器人命令不该被硬拒");
    // 生效期迟到（目标 mid-flight 死亡等）合法偶发——真实碰撞散开后常态，
    // 只设防退化上限（与 unseen 同口径）
    assert!(
        stats.get(&stats.apply_late_cmds) < 100,
        "生效期迟到拒绝异常地多：{}",
        stats.get(&stats.apply_late_cmds)
    );
    // 迟到目标族上限随组局人数缩放（20/人——10 人局 = 200；72 刀分账口径）
    let late_bound = 20 * FIVE_VS_FIVE as u64;
    assert!(
        stats.get(&stats.unseen_target_rejects) < late_bound,
        "unseen 目标拒绝异常地多：{}",
        stats.get(&stats.unseen_target_rejects)
    );
    assert_eq!(stats.get(&stats.joins), FIVE_VS_FIVE as u64);
    h.abort();
}

/// ★ 落盘验收：一局真 TCP 对局结束后，服务端写出的录像必须能被读回并精确重放。
/// 录像里只有命令流，能重放出同一个终局哈希 —— 这等于证明了"网络 → 模拟"这条链路
/// 没有在传输中被污染（乱序、丢帧、越权都不可能悄悄改变对局结果）。
#[tokio::test]
async fn server_writes_a_verifiable_replay() {
    let dir = std::env::temp_dir().join(format!("w3net-replay-{}", std::process::id()));
    std::fs::remove_dir_all(&dir).ok();
    let srv = Server::bind_tuned("127.0.0.1:0", 5, 20)
        .await
        .unwrap()
        .with_replay_dir(&dir);
    let addr = srv.local_addr().unwrap();
    let addr_s = addr.to_string();
    let h = tokio::spawn(async move {
        let _ = srv.run().await;
    });

    let mut clients: Vec<Client> = Vec::new();
    for i in 0..FIVE_VS_FIVE {
        clients.push(
            Client::connect(&addr_s, &format!("rec{i}"))
                .await
                .unwrap_or_else(|e| panic!("第 {i} 个客户端应连上：{e}")),
        );
    }
    let players: Vec<PlayerId> = clients.iter().map(|c| c.player).collect();
    let heroes: Vec<u32> = clients.iter().map(|c| c.hero).collect();
    let mut views: Vec<ClientView> = (0..FIVE_VS_FIVE).map(|_| ClientView::new()).collect();
    let mut sent_at: Vec<u32> = vec![u32::MAX; FIVE_VS_FIVE];

    let deadline = Instant::now() + Duration::from_secs(30);
    while Instant::now() < deadline && views[0].winner.is_none() {
        for i in 0..FIVE_VS_FIVE {
            while let Some(msg) = clients[i].try_recv() {
                views[i].apply(&msg);
            }
        }
        for i in 0..FIVE_VS_FIVE {
            let team = players[i] / (FIVE_VS_FIVE as PlayerId / 2);
            if team != 0 {
                continue; // 东队挂机，对局才有明确走向
            }
            let tick = views[i].tick;
            if tick == sent_at[i] || !tick.is_multiple_of(20) {
                continue;
            }
            if let Some(o) = push_orders(&views[i], heroes[i], team) {
                sent_at[i] = tick;
                let _ = clients[i].send_orders(tick, &[o]).await;
            }
        }
        tokio::time::sleep(Duration::from_millis(1)).await;
    }
    let winner = views[0].winner.expect("一局应分出胜负");
    drop(clients);

    // 录像在检测到终局的那次唤醒里写盘，等它落地（最多 4 s）
    let mut found: Option<std::path::PathBuf> = None;
    for _ in 0..200 {
        if let Ok(rd) = std::fs::read_dir(&dir) {
            if let Some(Ok(e)) = rd.into_iter().next() {
                found = Some(e.path());
                break;
            }
        }
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
    h.abort();
    let path = found.expect("对局结束后应写出录像文件");

    let r = w3replay::Replay::open(&path).expect("服务端写出的录像应能解码");
    let pb = r
        .play()
        .expect("录像应精确重放（否则说明传输改变了模拟结果）");
    assert_eq!(
        pb.winner,
        Some(winner),
        "重放出的胜者必须与客户端看到的一致"
    );
    assert!(pb.orders > 0, "录像里应有命令，实际 {}", pb.orders);
    assert!(pb.checkpoints > 5, "应有检查点，实际 {}", pb.checkpoints);
    std::fs::remove_dir_all(&dir).ok();
}

/// ★ 169 刀验收台账：真人链第 4 条「记录每项操作、拒绝和网络流」的
/// 取证件。快进真 TCP 整局跑满终局后，`ledger.tsv` 必须能独立回放整局
/// 的操作面（J 进场 / C 逐令 / R 受理拒绝 / K 未来 ack 门 / F 帧账 /
/// O 终局 winner+hash）。注入两类确定性拒绝（越权令 + 未来 ack）锁住
/// R/K 两族；C/J/F/O 由整局驱动自然产生。
#[tokio::test]
async fn ledger_records_full_game_flow() {
    let dir = std::env::temp_dir().join(format!("w3net-ledger-{}", std::process::id()));
    std::fs::remove_dir_all(&dir).ok();
    let srv = Server::bind_tuned("127.0.0.1:0", 5, 20)
        .await
        .unwrap()
        .with_ledger_dir(&dir);
    let addr = srv.local_addr().unwrap();
    let addr_s = addr.to_string();
    let h = tokio::spawn(async move {
        let _ = srv.run().await;
    });

    let mut clients: Vec<Client> = Vec::new();
    for i in 0..FIVE_VS_FIVE {
        clients.push(
            Client::connect(&addr_s, &format!("led{i}"))
                .await
                .unwrap_or_else(|e| panic!("第 {i} 个客户端应连上：{e}")),
        );
    }
    let players: Vec<PlayerId> = clients.iter().map(|c| c.player).collect();
    let heroes: Vec<u32> = clients.iter().map(|c| c.hero).collect();
    let mut views: Vec<ClientView> = (0..FIVE_VS_FIVE).map(|_| ClientView::new()).collect();
    let mut sent_at: Vec<u32> = vec![u32::MAX; FIVE_VS_FIVE];

    // 注入两类确定性拒绝：越权令（NotYourUnit 硬拒——须用他人真实单位，
    // 不存在 id 撞迟到目标歧义）与未来 ack（K 门）
    {
        let snap = wait_snapshot(&mut clients[0]).await.expect("首帧快照");
        let foe = snap
            .entities
            .iter()
            .find(|e| e.kind == EntityKind::Hero && e.team == 0 && e.id != heroes[0])
            .map(|e| e.id)
            .unwrap_or(heroes[0].wrapping_add(1));
        clients[0]
            .send_orders(snap.tick, &[Order::Stop { unit: foe }])
            .await
            .unwrap();
        clients[0]
            .send_orders(snap.tick + 10_000, &[Order::Stop { unit: heroes[0] }])
            .await
            .unwrap();
    }

    let deadline = Instant::now() + Duration::from_secs(30);
    while Instant::now() < deadline && views[0].winner.is_none() {
        for i in 0..FIVE_VS_FIVE {
            while let Some(msg) = clients[i].try_recv() {
                views[i].apply(&msg);
            }
        }
        for i in 0..FIVE_VS_FIVE {
            let team = players[i] / (FIVE_VS_FIVE as PlayerId / 2);
            if team != 0 {
                continue; // 东队挂机，对局才有明确走向
            }
            let tick = views[i].tick;
            if tick == sent_at[i] || !tick.is_multiple_of(20) {
                continue;
            }
            if let Some(o) = push_orders(&views[i], heroes[i], team) {
                sent_at[i] = tick;
                let _ = clients[i].send_orders(tick, &[o]).await;
            }
        }
        tokio::time::sleep(Duration::from_millis(1)).await;
    }
    let winner = views[0].winner.expect("一局应分出胜负");
    drop(clients);

    // O 行在 winner 首现的唤醒里写出并 flush——等它落地（最多 4s）
    let path = dir.join("ledger.tsv");
    let mut text = String::new();
    for _ in 0..200 {
        if let Ok(s) = std::fs::read_to_string(&path) {
            if s.contains("\nO\t") {
                text = s;
                break;
            }
        }
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
    h.abort();
    assert!(text.contains("\nO\t"), "台账应有终局行（O）");

    let count = |k: &str| text.lines().filter(|l| l.starts_with(k)).count();
    assert_eq!(count("J"), FIVE_VS_FIVE, "每客户端一行进场");
    assert!(count("C") > 0, "应有逐令提交行");
    assert!(text.contains("NotYourUnit"), "R 行应含越权拒因：{text}");
    assert!(count("R") >= 1, "应有受理拒绝行");
    assert!(count("K") >= 1, "应有未来 ack 门行");
    assert!(count("F") >= 1, "应有帧账行");
    let o_line = text
        .lines()
        .find(|l| l.starts_with("O\t"))
        .expect("已断言存在");
    assert!(
        o_line.contains(&format!("winner={winner}")),
        "O 行胜者与客户端一致：{o_line}"
    );
    assert!(o_line.contains("hash="), "O 行应带终局哈希");
    std::fs::remove_dir_all(&dir).ok();
}

// —— 4.1 断线重连：座位按名保留，同名认回原座（异名不可顶替） ——

/// 等服务器把断线（TCP EOF → Leave）处理完：下一次 tick 轮的控制消息排空
async fn settle() {
    tokio::time::sleep(Duration::from_millis(160)).await;
}

#[tokio::test]
async fn reconnect_same_name_reclaims_seat_and_gets_keyframe() {
    let (addr, _stats, h) = start(50).await;
    let first = Client::connect(&addr.to_string(), "甲").await.unwrap();
    let (seat, hero) = (first.player, first.hero);
    drop(first); // 断线：TCP 关闭 → 服务器 Leave（座按名保留）
    settle().await;
    let mut again = Client::connect(&addr.to_string(), "甲").await.unwrap();
    assert_eq!(again.player, seat, "同名重连应认回原座");
    assert_eq!(again.hero, hero, "原座 = 原英雄");
    // 重连恢复 = reset_outbox 钩子：强制关键帧（对局在离线期间继续推进）
    let snap = wait_snapshot(&mut again).await.expect("重连首帧应是关键帧");
    assert!(snap.tick > 0, "离线期间对局推进中，快照 tick 应 > 0");
    h.abort();
}

#[tokio::test]
async fn departed_seat_is_not_given_to_a_newcomer() {
    let (addr, _stats, h) = start(50).await;
    let gone = Client::connect(&addr.to_string(), "甲").await.unwrap();
    let seat = gone.player;
    drop(gone);
    settle().await;
    let mut other = Client::connect(&addr.to_string(), "乙").await.unwrap();
    assert_ne!(other.player, seat, "异名新人不得顶替离线座");
    // 原主随后仍可认回（保留不是留给先到的新人，是留给原主）
    let mut back = Client::connect(&addr.to_string(), "甲").await.unwrap();
    assert_eq!(back.player, seat, "原主应认回原座");
    assert!(wait_snapshot(&mut back).await.is_some());
    assert!(wait_snapshot(&mut other).await.is_some());
    h.abort();
}

#[tokio::test]
async fn spectator_reconnect_reclaims_same_observer_seat() {
    let (addr, _stats, h) = start(50).await;
    let first = Client::connect_spectate(&addr.to_string(), "观察")
        .await
        .unwrap();
    let seat = first.player;
    assert!((seat as usize) >= SLOT_COUNT, "观察位 id 应在观察槽池");
    drop(first);
    settle().await;
    let again = Client::connect_spectate(&addr.to_string(), "观察")
        .await
        .unwrap();
    assert_eq!(again.player, seat, "观察位同名重连同座");
    h.abort();
}

/// 掉线可观测（4.1 客户端重连的检测原语）：对端消失后 `Client::is_open`
/// 必须翻 false——这是客户端发现"不是我主动断，是连接没了"的唯一信号。
/// 用假服务器（只做握手就整个消失）而不是真服务器：真服务器侧没有
/// "踢单个连接"的入口，能稳定复现的服务端断开只有进程消失这一种。
#[tokio::test]
async fn client_detects_server_side_close() {
    use w3net::{read_frame, write_frame};
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    let fake = tokio::spawn(async move {
        let (mut sock, _) = listener.accept().await.unwrap();
        // 只做握手：读 Join、回 Welcome，然后连接整个 drop（服务器"死了"）
        let mut buf = Vec::new();
        let n = read_frame(&mut sock, &mut buf).await.unwrap();
        assert!(matches!(
            w3proto::ClientMsg::decode(&buf[..n]),
            Ok(w3proto::ClientMsg::Join { .. })
        ));
        let welcome = ServerMsg::Welcome {
            player: 0,
            tick_rate: TICK_RATE_HZ,
            hero: 7,
            spectator: false,
            map_hash: 0,
        }
        .encode();
        write_frame(&mut sock, &welcome).await.unwrap();
        drop(sock);
    });
    let c = Client::connect(&addr.to_string(), "甲").await.unwrap();
    assert!(c.is_open(), "刚握手完连接应当活着");
    fake.await.unwrap();
    // 读任务退出需要一点时间（TCP 关闭传播）；轮询至翻 false
    let deadline = Instant::now() + Duration::from_secs(2);
    while c.is_open() && Instant::now() < deadline {
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
    assert!(!c.is_open(), "对端消失后 is_open 应翻 false");
}

// —— 2.6 会话槽台账：座位事件 → VM 16 槽布局（入座 PLAYING / 断线 LEFT /
//    同名认回 PLAYING；观察位不产生玩家槽，16 槽逐槽有真值） ——

#[tokio::test]
async fn session_slot_ledger_tracks_join_leave_and_reclaim() {
    let srv = Server::bind_tuned("127.0.0.1:0", 50, 1).await.unwrap();
    let addr = srv.local_addr().unwrap();
    let ledger = srv.slot_ledger();
    let h = tokio::spawn(async move {
        let _ = srv.run().await;
    });

    let a = Client::connect(&addr.to_string(), "甲").await.unwrap();
    let b = Client::connect(&addr.to_string(), "乙").await.unwrap();
    let c = Client::connect(&addr.to_string(), "丙").await.unwrap();
    let obs = Client::connect_spectate(&addr.to_string(), "观")
        .await
        .unwrap();
    assert!((obs.player as usize) >= SLOT_COUNT, "观察位在玩家槽池外");
    let seat_b = b.player as usize;

    // connect 返回 = Join 已被 sim_loop 处理完（reply 在馈线之后发），
    // 台账即时可读：入座三槽 PLAYING/USER，其余 EMPTY/NONE（含观察位 id 槽）
    let seated = [a.player as usize, seat_b, c.player as usize];
    for (slot, info) in ledger.layout().iter().enumerate() {
        let is_seated = seated.contains(&slot);
        assert_eq!(
            info.state,
            if is_seated {
                w3server::SLOT_STATE_PLAYING
            } else {
                w3server::SLOT_STATE_EMPTY
            },
            "槽 {slot} 状态"
        );
        assert_eq!(
            info.control,
            if is_seated {
                w3server::CONTROL_USER
            } else {
                w3server::CONTROL_NONE
            },
            "槽 {slot} 控制器"
        );
    }

    // 断线（TCP EOF → Leave）：翻 LEFT，controller 不随离座翻转（假设档）
    drop(b);
    settle().await;
    let after_leave = ledger.layout()[seat_b];
    assert_eq!(after_leave.state, w3server::SLOT_STATE_LEFT, "断线翻 LEFT");
    assert_eq!(after_leave.control, w3server::CONTROL_USER);

    // 同名认回原座（4.1）：LEFT → PLAYING
    let again = Client::connect(&addr.to_string(), "乙").await.unwrap();
    assert_eq!(again.player as usize, seat_b, "同名认回原座");
    assert_eq!(
        ledger.layout()[seat_b].state,
        w3server::SLOT_STATE_PLAYING,
        "认回翻回 PLAYING"
    );
    h.abort();
}

/// M5 DoD 观察位全形：**10 玩家 + 2 观察位同场打完整局**。
///
/// 既有 spectate 四件是短局快照式（首帧全量/命令拒/容量/重连认回）——
/// 本件补「陪打整局」：观察位与玩家同场从开图到 GameOver，验收
/// ①观察位全量无迷雾口径（首帧即见双方古树、全程无残影）；
/// ②观察位与玩家同收 GameOver 且胜者一致（终局不旁落）；
/// ③观察位命令整局被 NotInMatch 拒（不进玩家命令流）；
/// ④玩家侧通道健康同 ten_clients（观察位在场零影响）。
#[tokio::test]
async fn ten_players_plus_two_spectators_full_match() {
    let srv = Server::bind_tuned("127.0.0.1:0", 5, 20).await.unwrap();
    let addr = srv.local_addr().unwrap();
    let stats = srv.stats();
    let h = tokio::spawn(async move {
        let _ = srv.run().await;
    });
    let addr_s = addr.to_string();
    // 2.6 组局刀：TEN 已 12 化（传输容量），本测试钉的是默认
    // 5v5 工厂（10 槽）的整局形态——对局人数与传输容量解耦后各表各的
    const TEN: usize = 10;

    let mut clients: Vec<Client> = Vec::new();
    for i in 0..TEN {
        clients.push(
            Client::connect(&addr_s, &format!("bot{i}"))
                .await
                .unwrap_or_else(|e| panic!("第 {i} 个玩家应连上：{e}")),
        );
    }
    let players: Vec<PlayerId> = clients.iter().map(|c| c.player).collect();
    let heroes: Vec<u32> = clients.iter().map(|c| c.hero).collect();
    let mut views: Vec<ClientView> = (0..TEN).map(|_| ClientView::new()).collect();
    let mut sent_at: Vec<u32> = vec![u32::MAX; TEN];

    // 两个观察位（观察池 id 在玩家槽之外）
    let mut specs: Vec<Client> = Vec::new();
    for i in 0..2 {
        let s = Client::connect_spectate(&addr_s, &format!("spec{i}"))
            .await
            .unwrap_or_else(|e| panic!("观察位 {i} 应连上：{e}"));
        assert!(s.player >= TEN as u8, "观察位 id 在玩家槽之外");
        specs.push(s);
    }
    let mut spec_views: Vec<ClientView> = (0..2).map(|_| ClientView::new()).collect();
    let mut spec_seen = 0usize;
    let mut spec_ghost = false;
    let mut first_spec_snapshot_checked = false;

    // 观察位命令必须被整局拒（拼一条移动令，首个回执即 NotInMatch）
    let mut spec_reject_seen = false;
    let mut spec_reject_sent = false;

    let deadline = Instant::now() + Duration::from_secs(45);
    let mut winner_seen = 0usize;
    let mut frames = 0u32;

    while Instant::now() < deadline && (winner_seen < TEN || spec_seen < 2) {
        for i in 0..TEN {
            while let Some(msg) = clients[i].try_recv() {
                views[i].apply(&msg);
                frames += 1;
                if matches!(msg, ServerMsg::GameOver { .. }) {
                    winner_seen += 1;
                }
            }
        }
        for si in 0..2 {
            while let Some(msg) = specs[si].try_recv() {
                // 首帧关键帧即核全量口径：双方古树同现（迷雾下的玩家做不到）
                if !first_spec_snapshot_checked {
                    if let ServerMsg::Snapshot(s) = &msg {
                        let ancients = s
                            .entities
                            .iter()
                            .filter(|e| e.kind == w3proto::EntityKind::Ancient)
                            .count();
                        assert_eq!(ancients, 2, "观察位首帧应同见双方古树");
                        first_spec_snapshot_checked = true;
                    }
                }
                spec_views[si].apply(&msg);
                if let ServerMsg::Rejected { .. } = msg {
                    spec_reject_seen = true;
                }
                if matches!(msg, ServerMsg::GameOver { .. }) {
                    spec_seen += 1;
                }
            }
            if spec_views[si].entities.values().any(|e| e.ghost) {
                spec_ghost = true;
            }
        }
        // 观察位命令一条足够（NotInMatch 回执整局拒）
        if !spec_reject_sent && spec_views[0].tick > 20 {
            spec_reject_sent = true;
            let _ = specs[0]
                .send_orders(spec_views[0].tick, &[Order::Stop { unit: 1 }])
                .await;
        }
        for i in 0..TEN {
            let team = players[i] / (TEN as PlayerId / 2);
            if team != 0 {
                continue;
            }
            let tick = views[i].tick;
            if tick == sent_at[i] || !tick.is_multiple_of(20) {
                continue;
            }
            if let Some(o) = push_orders(&views[i], heroes[i], team) {
                sent_at[i] = tick;
                let _ = clients[i].send_orders(tick, &[o]).await;
            }
        }
        tokio::time::sleep(Duration::from_millis(1)).await;
    }

    eprintln!(
        "观察位全形：终局 tick={} 玩家帧={} 观察帧={} 观察位收到 GameOver={}",
        views[0].tick,
        frames,
        spec_views
            .iter()
            .map(|v| v.keyframes + v.deltas)
            .sum::<u32>(),
        spec_seen
    );
    assert_eq!(
        winner_seen, TEN,
        "十个玩家都应收到 GameOver（实际 {winner_seen}）"
    );
    assert_eq!(
        spec_seen, 2,
        "两个观察位都应收到 GameOver（实际 {spec_seen}）"
    );
    let winner = views[0].winner.expect("应有胜者");
    assert!(
        views.iter().all(|v| v.winner == Some(winner)),
        "玩家胜者必须一致"
    );
    assert!(
        spec_views.iter().all(|v| v.winner == Some(winner)),
        "观察位胜者必须与玩家一致"
    );
    assert!(!spec_ghost, "观察位全量口径全程不应出现残影");
    assert!(first_spec_snapshot_checked, "观察位应收到首帧关键帧");
    assert!(spec_reject_seen, "观察位命令应收到 NotInMatch 回执");
    // 恰 1 条：观察位那条 Stop 的 NotInMatch 回执（玩家 bot 命令零硬拒）
    assert_eq!(
        stats.get(&stats.rejected_cmds),
        1,
        "玩家命令不该被硬拒（观察位零影响；唯一一条为观察位 NotInMatch）"
    );
    // joins 含观察位入局（10 玩家 + 2 观察位 = 12）
    assert_eq!(stats.get(&stats.joins), TEN as u64 + 2);
    h.abort();
}

// —— 2.6 组局刀·容量 12 化：满 16 槽形 ——

/// 12 玩家 + 4 观察位 = 16 槽合满（与 VM 的 16 槽空间同值）——war3
/// 最大对局形的传输实证：12 张玩家座全可入、观察池恰好排在 12..=15、
/// 第 17 人拒。对局槽数由工厂的 `new_scripted_with_slots` 给出（12 槽），
/// 传输容量（TEN=12）与对局容量在此对齐
#[tokio::test]
async fn twelve_players_and_four_spectators_fill_the_16_slot_form() {
    let make: Box<dyn FnOnce() -> w3server::Match + Send> = Box::new(|| {
        let world = std::sync::Arc::new(std::sync::Mutex::new(w3sim::World::new_single_lane_5v5()));
        w3server::Match::new_scripted_with_slots(
            world,
            Box::new(w3server::SyntheticPump),
            (0..12).map(|p| (p, if p < 6 { 0 } else { 1 })).collect(),
        )
    });
    let srv = Server::bind_tuned("127.0.0.1:0", 20, 5)
        .await
        .unwrap()
        .with_sim(make);
    let addr = srv.local_addr().unwrap();
    let stats = srv.stats();
    let h = tokio::spawn(async move {
        let _ = srv.run().await;
    });
    let addr_s = addr.to_string();

    let mut players: Vec<Client> = Vec::new();
    for i in 0..SLOT_COUNT {
        let c = Client::connect(&addr_s, &format!("p{i}"))
            .await
            .unwrap_or_else(|e| panic!("12 槽局第 {i} 人应连上：{e}"));
        assert!((c.player as usize) < SLOT_COUNT, "玩家座须在玩家池");
        players.push(c);
    }
    let seats: Vec<PlayerId> = players.iter().map(|c| c.player).collect();
    let mut uniq = seats.clone();
    uniq.sort_unstable();
    uniq.dedup();
    assert_eq!(uniq.len(), SLOT_COUNT, "12 张玩家座互异");

    let mut specs: Vec<Client> = Vec::new();
    for i in 0..SPECTATOR_COUNT {
        let s = Client::connect_spectate(&addr_s, &format!("spec{i}"))
            .await
            .unwrap_or_else(|e| panic!("观察位 {i} 应连上：{e}"));
        assert!((s.player as usize) >= SLOT_COUNT, "观察位 id 须在观察池");
        specs.push(s);
    }
    let spec_seats: Vec<PlayerId> = specs.iter().map(|c| c.player).collect();
    let mut spec_uniq = spec_seats.clone();
    spec_uniq.sort_unstable();
    spec_uniq.dedup();
    assert_eq!(spec_uniq.len(), SPECTATOR_COUNT, "4 张观察座互异");
    assert_eq!(
        spec_uniq.first().copied(),
        Some(SLOT_COUNT as PlayerId),
        "观察池从 SLOT_COUNT 起连续分配（12..=15）"
    );

    // 满形后第 17 人拒
    let extra = Client::connect(&addr_s, "十七").await;
    assert!(extra.is_err(), "16 槽合满后应拒新人");
    assert_eq!(stats.get(&stats.refused), 1);

    // 玩家/观察位各自收流（12 玩家全有快照 = 没有哑座）
    for (i, c) in players.iter_mut().enumerate() {
        assert!(
            wait_snapshot(c).await.is_some(),
            "第 {i} 名玩家应有快照（12 槽全形无哑座）"
        );
    }
    for (i, s) in specs.iter_mut().enumerate() {
        assert!(wait_snapshot(s).await.is_some(), "观察位 {i} 应有快照");
    }
    assert_eq!(
        stats.get(&stats.joins),
        (SLOT_COUNT + SPECTATOR_COUNT) as u64
    );
    h.abort();
}

/// 令牌相符：同名重连同令牌认回原座
#[tokio::test]
async fn token_reclaim_accepts_matching_token() {
    let (addr, _stats, h) = start(50).await;
    let tok = [0xABu8; 16];
    let first = Client::connect_with_token(&addr.to_string(), "甲", tok)
        .await
        .unwrap();
    let seat = first.player;
    drop(first);
    settle().await;
    let again = Client::connect_with_token(&addr.to_string(), "甲", tok)
        .await
        .expect("同令牌应认回原座");
    assert_eq!(again.player, seat);
    h.abort();
}

/// 令牌不符：拒绝入座且座位完好——原主带原令牌仍可认回
#[tokio::test]
async fn token_mismatch_is_refused_and_owner_keeps_seat() {
    let (addr, stats, h) = start(50).await;
    let tok = [0x01u8; 16];
    let first = Client::connect_with_token(&addr.to_string(), "甲", tok)
        .await
        .unwrap();
    let seat = first.player;
    drop(first);
    settle().await;
    // 冒名者：同名异令牌——服务器关连接，握手失败
    let imposter = Client::connect_with_token(&addr.to_string(), "甲", [0x02u8; 16]).await;
    assert!(imposter.is_err(), "异令牌不得认座");
    assert!(stats.get(&stats.refused) >= 1, "拒因应计入 refused");
    // 原主带原令牌仍可回
    let back = Client::connect_with_token(&addr.to_string(), "甲", tok)
        .await
        .expect("原主令牌未受冒名尝试影响");
    assert_eq!(back.player, seat);
    h.abort();
}

/// 带令牌抢无令牌座：拒（防令牌注入劫持无鉴权座位）
#[tokio::test]
async fn no_token_seat_rejects_token_claim() {
    let (addr, _stats, h) = start(50).await;
    let first = Client::connect(&addr.to_string(), "甲").await.unwrap();
    let seat = first.player;
    drop(first);
    settle().await;
    let hijack = Client::connect_with_token(&addr.to_string(), "甲", [0x03u8; 16]).await;
    assert!(hijack.is_err(), "带令牌不得认无令牌座");
    // 老无令牌路径不受影响（LAN 无鉴权档兼容）
    let back = Client::connect(&addr.to_string(), "甲").await.unwrap();
    assert_eq!(back.player, seat);
    h.abort();
}

/// 命令批上限对称缝（第一百一十三刀记档缺口闭环）：发送前拦 >64 批
#[tokio::test]
async fn send_orders_rejects_oversized_batch() {
    let (addr, _stats, h) = start(50).await;
    let mut c = Client::connect(&addr.to_string(), "甲").await.unwrap();
    assert!(wait_snapshot(&mut c).await.is_some());
    let batch: Vec<Order> = (0..65).map(|i| Order::Stop { unit: i }).collect();
    let err = c
        .send_orders(0, &batch)
        .await
        .expect_err("超批应在发送前被拦");
    assert!(
        err.to_string().contains("64"),
        "错误应点名上限，实际：{err}"
    );
    // 恰 64 条仍可发（边界不含 65）
    let edge: Vec<Order> = (0..64).map(|i| Order::Stop { unit: i }).collect();
    assert!(c.send_orders(0, &edge).await.is_ok());
    h.abort();
}

/// 4.2 余量：观战延迟可在对局中经 [`Control`] 句柄调节。
/// 语义细节由 w3server 三锚单测锁死；这里验真 TCP 接线——控制消息经
/// 模拟线程消费后观察位流不断，切直播后仍有帧送达
#[tokio::test]
async fn runtime_spectator_delay_control_keeps_stream_alive() {
    let srv = Server::bind_tuned("127.0.0.1:0", 5, 5)
        .await
        .unwrap()
        .with_spectator_delay(50);
    let addr = srv.local_addr().unwrap();
    let ctl = srv.control();
    let h = tokio::spawn(async move {
        let _ = srv.run().await;
    });
    let mut spec = Client::connect_spectate(&addr.to_string(), "看戏")
        .await
        .unwrap();
    // 延迟窗内的首帧（加入点 + D 的关键帧）
    let first = tokio::time::timeout(Duration::from_secs(5), wait_snapshot(&mut spec))
        .await
        .expect("延迟窗内的首帧应在 5s 内到达")
        .expect("观察位首帧不应缺席");
    // 运行中切直播：控制面不阻塞对局，流继续
    ctl.set_spectator_delay(0);
    let next = tokio::time::timeout(Duration::from_secs(5), wait_snapshot(&mut spec))
        .await
        .expect("切直播后应继续有帧")
        .expect("观察位流不应因控制消息断开");
    assert!(
        next.tick >= first.tick,
        "切直播后帧 tick 不应回退（{} vs {}）",
        next.tick,
        first.tick
    );
    h.abort();
}
