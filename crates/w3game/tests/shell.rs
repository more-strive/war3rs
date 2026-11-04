//! 客户端壳集成测试：起真服务端（bind_tuned 快进），只经 `NetBridge` 公开面操作。
//!
//! 与 w3net/tests/transport.rs 同一立场：一切走真 TCP，不碰服务器内部状态。
//! 注意 `NetBridge::connect` 会阻塞等握手，服务端任务必须能并行跑——
//! 所以这里全部用 multi_thread 风味的 tokio 测试。

use std::sync::Arc;
use std::time::{Duration, Instant};

use w3game::NetBridge;
use w3net::{Server, Stats};
use w3proto::{ClientView, EntityKind, Order, ServerMsg};

async fn start(tick_ms: u64) -> (String, Arc<Stats>, tokio::task::JoinHandle<()>) {
    let srv = Server::bind_tuned("127.0.0.1:0", tick_ms, 1).await.unwrap();
    let addr = srv.local_addr().unwrap();
    let stats = srv.stats();
    let h = tokio::spawn(async move {
        let _ = srv.run().await;
    });
    (addr.to_string(), stats, h)
}

fn frame(bridge: &NetBridge) -> ServerMsg {
    bridge
        .frames
        .recv_timeout(Duration::from_secs(2))
        .expect("两秒内应有帧")
}

/// 桥握手：meta 来自服务器分配；首帧恒为 Welcome；随后到的关键帧里
/// 必须有自己的英雄（与 transport.rs 的 welcome_carries_own_hero 同款断言，
/// 但走的是桥而非裸 Client——验证桥没把帧弄丢或弄乱）。
#[tokio::test(flavor = "multi_thread")]
async fn bridge_handshake_relays_welcome_and_snapshot() {
    let (addr, _stats, h) = start(5).await;
    let bridge = NetBridge::connect(&addr, "壳").expect("握手应成功");
    assert!(bridge.meta.player < 6, "槽位由服务器分配（0..=5）");
    assert_eq!(bridge.meta.tick_rate, w3proto::TICK_RATE_HZ);
    let hero = bridge.meta.hero.expect("玩家桥应有英雄");

    let mut view = ClientView::new();
    let mut got_snapshot = false;
    for _ in 0..32 {
        match frame(&bridge) {
            m @ ServerMsg::Welcome { .. } => {
                view.apply(&m);
            }
            ServerMsg::Snapshot(s) => {
                assert!(
                    s.entities.iter().any(|e| e.id == hero),
                    "自己的英雄必须在自己视野里"
                );
                view.apply(&ServerMsg::Snapshot(s));
                got_snapshot = true;
                break;
            }
            other => {
                view.apply(&other);
            }
        }
    }
    assert!(got_snapshot, "应收到含自己英雄的关键帧");
    drop(bridge); // 通道关闭应让桥线程自行退出
    h.abort();
}

/// 命令上行：经桥发出的 Move 必须被服务器接受（rejected_cmds 不涨），
/// 且英雄真的动了起来——「点击 → 命令 → 服务器 → 画面」链路的组装层断言。
#[tokio::test(flavor = "multi_thread")]
async fn bridge_orders_reach_server_and_move_the_hero() {
    let (addr, stats, h) = start(5).await;
    let bridge = NetBridge::connect(&addr, "壳").expect("握手应成功");
    let hero = bridge.meta.hero.expect("玩家桥应有英雄");

    // 等关键帧：拿到英雄当前位置，也让桥线程记录到 ack
    let mut view = ClientView::new();
    let mut hero_x = None;
    for _ in 0..32 {
        if let ServerMsg::Snapshot(s) = frame(&bridge) {
            hero_x = Some(
                s.entities
                    .iter()
                    .find(|e| e.id == hero)
                    .expect("关键帧里应有自己的英雄")
                    .x,
            );
            view.apply(&ServerMsg::Snapshot(s));
            break;
        }
    }
    let x0 = hero_x.expect("应收到关键帧");

    bridge
        .orders
        .send(vec![Order::Move {
            unit: hero,
            x: 300,
            y: 1024,
        }])
        .expect("命令通道应可用");

    let deadline = Instant::now() + Duration::from_secs(3);
    let mut moved = false;
    while Instant::now() < deadline {
        match bridge.frames.try_recv() {
            Ok(msg) => {
                view.apply(&msg);
                if let Some(e) = view.entities.get(&hero) {
                    if e.x != x0 {
                        moved = true;
                        break;
                    }
                }
            }
            Err(_) => std::thread::sleep(Duration::from_millis(10)),
        }
    }
    assert!(moved, "英雄应在 Move 命令后开始移动");
    assert_eq!(stats.get(&stats.rejected_cmds), 0, "合法命令不该被拒");
    drop(bridge);
    h.abort();
}

/// 连不上时 connect 应失败（而不是挂死或无声退出）——错误信息要能指路。
#[tokio::test(flavor = "multi_thread")]
async fn connect_failure_is_reported() {
    // 占一个端口再关掉：大概率连不上（端口无监听）
    let probe = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let addr = probe.local_addr().unwrap().to_string();
    drop(probe);
    let err = match NetBridge::connect(&addr, "壳") {
        Ok(_) => panic!("无监听端口应连接失败"),
        Err(e) => e,
    };
    assert!(
        err.to_string().contains("先起服务器"),
        "错误应指路（先起服务器），实际：{err}"
    );
}

/// 观察位桥：握手 meta 无英雄、id 在玩家槽之外；快照是全量口径（双方古树都在）
#[tokio::test(flavor = "multi_thread")]
async fn spectator_bridge_sees_both_sides() {
    let (addr, _stats, h) = start(5).await;
    let bridge = NetBridge::connect_spectate(&addr, "看戏").expect("观察位握手应成功");
    assert_eq!(bridge.meta.hero, None, "观察位没有英雄");
    assert!(bridge.meta.player >= 6, "观察位 id 在玩家槽之外");

    let mut view = ClientView::new();
    let mut got_both = false;
    for _ in 0..32 {
        if let ServerMsg::Snapshot(s) = frame(&bridge) {
            let ancient = |team: u8| {
                s.entities
                    .iter()
                    .any(|e| e.kind == EntityKind::Ancient && e.team == team)
            };
            if ancient(0) && ancient(1) {
                view.apply(&ServerMsg::Snapshot(s));
                got_both = true;
                break;
            }
        }
    }
    assert!(got_both, "观察位应同时看见双方古树");
    drop(bridge);
    h.abort();
}

/// 命令延迟测量面（M5 DoD「≤150ms」取值器）：真 TCP 往返要有样本、
/// 形状要 sane——本机 localhost 不锁 150ms 绝对值（数字归真机验收）
#[tokio::test(flavor = "multi_thread")]
async fn latency_report_collects_real_round_trips() {
    let (addr, stats, h) = start(5).await;
    let bridge = NetBridge::connect(&addr, "延迟").expect("握手应成功");
    let hero = bridge.meta.hero.expect("玩家桥应有英雄");

    // 等首个关键帧（桥线程记到 ack，命令才带得上帧号）
    for _ in 0..32 {
        if let ServerMsg::Snapshot(_) = frame(&bridge) {
            break;
        }
    }
    // 发几批命令，随后等帧推进把样本结算掉
    for i in 0..4u16 {
        bridge
            .orders
            .send(vec![Order::Move {
                unit: hero,
                x: 300 + i as i16 * 40,
                y: 1024,
            }])
            .expect("命令通道应可用");
        std::thread::sleep(Duration::from_millis(30));
    }
    // 帧推进 ≥ 发包 ack + 1 即结算；等两拍关键帧/增量足够
    let deadline = Instant::now() + Duration::from_secs(3);
    while Instant::now() < deadline && bridge.latency_report().count < 4 {
        std::thread::sleep(Duration::from_millis(20));
    }
    let r = bridge.latency_report();
    assert!(r.count >= 1, "真 TCP 往返应有延迟样本，实际 {r:?}");
    assert!(
        r.max < Duration::from_secs(5),
        "localhost 单跳不该离谱，实际 {r:?}"
    );
    assert!(r.p50 <= r.max);
    assert_eq!(stats.get(&stats.rejected_cmds), 0, "合法命令不该被拒");
    drop(bridge);
    h.abort();
}
