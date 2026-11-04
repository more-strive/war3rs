//! 4.1 客户端自动重连（真 TCP 集成）：只经 [`NetBridge`] 公开面。
//!
//! 服务端半边（同名认座 + `reset_outbox`：Welcome 重发 + 强制关键帧 +
//! seq 归零）52 刀已在 w3net 侧证毕；这里证客户端半边——掉线进入重连、
//! 同名认回原座并恢复帧流、断线期命令补发生效、次数用尽放弃并关通道。

use std::sync::Arc;
use std::time::{Duration, Instant};

use w3game::{LinkStatus, NetBridge, ReconnectPolicy};
use w3net::{Server, Stats};
use w3proto::{ClientView, Order, ServerMsg};

async fn start(tick_ms: u64) -> (String, Arc<Stats>, tokio::task::JoinHandle<()>) {
    let srv = Server::bind_tuned("127.0.0.1:0", tick_ms, 1).await.unwrap();
    let addr = srv.local_addr().unwrap();
    let stats = srv.stats();
    let h = tokio::spawn(async move {
        let _ = srv.run().await;
    });
    (addr.to_string(), stats, h)
}

/// 快退避策略：`initial_ms` 起步、×2、200ms 封顶
fn quick_policy(initial_ms: u64, max_attempts: Option<u32>) -> ReconnectPolicy {
    ReconnectPolicy {
        initial: Duration::from_millis(initial_ms),
        factor: 2,
        cap: Duration::from_millis(200),
        max_attempts,
    }
}

fn frame(bridge: &NetBridge) -> ServerMsg {
    bridge
        .frames
        .recv_timeout(Duration::from_secs(2))
        .expect("两秒内应有帧")
}

/// 轮询等链路状态满足条件（重连路径是异步的，状态由桥线程推进）
fn wait_link(bridge: &NetBridge, want: &str, pred: impl Fn(LinkStatus) -> bool) {
    let deadline = Instant::now() + Duration::from_secs(3);
    while Instant::now() < deadline {
        if pred(bridge.link_status()) {
            return;
        }
        std::thread::sleep(Duration::from_millis(10));
    }
    panic!(
        "3 秒内未等到链路状态 {want}，当前 {:?}",
        bridge.link_status()
    );
}

/// kill → 重连 → 同名认回原座，帧流恢复（Welcome + 强制关键帧）
#[tokio::test(flavor = "multi_thread")]
async fn reconnect_reclaims_seat_and_resumes_stream() {
    let (addr, stats, h) = start(5).await;
    let bridge = NetBridge::connect_with_policy(&addr, "甲", false, quick_policy(40, None))
        .expect("握手应成功");
    let player = match bridge.link_status() {
        LinkStatus::Online { player } => player,
        other => panic!("握手后应 Online，实际 {other:?}"),
    };
    // 吃到首帧关键帧（确认流就绪再断线）
    let mut got_snapshot = false;
    for _ in 0..32 {
        if let ServerMsg::Snapshot(_) = frame(&bridge) {
            got_snapshot = true;
            break;
        }
    }
    assert!(got_snapshot, "应先收到关键帧");

    bridge.kill_link();
    wait_link(&bridge, "Reconnecting", |s| {
        matches!(s, LinkStatus::Reconnecting { .. })
    });
    // 排掉断线前积压在通道里的旧帧——连接已死，排干净后通道里出现的
    // 帧只能来自重连建立的新连接
    while bridge
        .frames
        .recv_timeout(Duration::from_millis(50))
        .is_ok()
    {}

    let mut re_welcomed = false;
    let mut re_snapshot = false;
    let deadline = Instant::now() + Duration::from_secs(3);
    while Instant::now() < deadline && !re_snapshot {
        match frame(&bridge) {
            ServerMsg::Welcome { player: p, .. } => {
                assert_eq!(p, player, "同名重连应认回原座");
                re_welcomed = true;
            }
            ServerMsg::Snapshot(_) => re_snapshot = true,
            _ => {}
        }
    }
    assert!(re_welcomed, "重连后应重发 Welcome（reset_outbox）");
    assert!(re_snapshot, "重连后应强制关键帧");
    assert_eq!(bridge.link_status(), LinkStatus::Online { player });
    // 服务器侧账目：两次加入（首连 + 认回）、一次离座
    assert_eq!(stats.get(&stats.joins), 2);
    assert_eq!(stats.get(&stats.leaves), 1);
    drop(bridge);
    h.abort();
}

/// 断线期间发出的命令不丢：重连后补发、英雄真的动起来
#[tokio::test(flavor = "multi_thread")]
async fn orders_sent_during_outage_flush_after_reconnect() {
    let (addr, stats, h) = start(5).await;
    // 首退避 300ms：kill 之后有确定的断线窗口，命令落在窗口里
    let bridge = NetBridge::connect_with_policy(&addr, "乙", false, quick_policy(300, None))
        .expect("握手应成功");
    let hero = bridge.meta.hero.expect("玩家桥应有英雄");
    let mut view = ClientView::new();
    let mut x0 = None;
    for _ in 0..32 {
        if let ServerMsg::Snapshot(s) = frame(&bridge) {
            x0 = Some(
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
    let x0 = x0.expect("应收到关键帧");

    bridge.kill_link();
    std::thread::sleep(Duration::from_millis(100)); // 进入断线窗口（重连在 300ms 后）
                                                    // 断线期发令：此刻连接已死，命令只能被桥攒下
    bridge
        .orders
        .send(vec![Order::Move {
            unit: hero,
            x: 300,
            y: 1024,
        }])
        .expect("命令通道应可用");

    wait_link(&bridge, "Online", |s| {
        matches!(s, LinkStatus::Online { .. })
    });
    // 命令应已补发：等英雄动
    let deadline = Instant::now() + Duration::from_secs(5);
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
    assert!(moved, "断线期的命令应在重连后生效");
    assert_eq!(stats.get(&stats.rejected_cmds), 0, "合法命令不该被拒");
    drop(bridge);
    h.abort();
}

/// 次数用尽：状态翻 Abandoned，桥线程退出（frames 通道断开）——
/// 消费侧据此知道"别再等了"。用 `max_attempts = Some(0)`（零次真实
/// 尝试即放弃）保持确定性：不依赖"对死端口 connect 必须快速被拒"——
/// Windows 上对刚关掉的端口重连可能慢拒甚至挂起，那是传输层时序，
/// 不是放弃口径的一部分
#[tokio::test(flavor = "multi_thread")]
async fn gives_up_after_max_attempts_and_closes_channels() {
    let (addr, _stats, h) = start(5).await;
    let policy = ReconnectPolicy {
        initial: Duration::from_millis(20),
        factor: 1,
        cap: Duration::from_millis(20),
        max_attempts: Some(0),
    };
    let bridge = NetBridge::connect_with_policy(&addr, "丙", false, policy).expect("握手应成功");
    wait_link(&bridge, "Online", |s| {
        matches!(s, LinkStatus::Online { .. })
    });
    bridge.kill_link();
    wait_link(&bridge, "Abandoned", |s| s == LinkStatus::Abandoned);
    // 线程退出 = 下行通道关死（排掉残留帧后 recv 必须报 Disconnected）
    let mut closed = false;
    for _ in 0..64 {
        match bridge.frames.recv_timeout(Duration::from_millis(50)) {
            Ok(_) => continue, // 断线前积压的帧
            Err(std::sync::mpsc::RecvTimeoutError::Disconnected) => {
                closed = true;
                break;
            }
            Err(std::sync::mpsc::RecvTimeoutError::Timeout) => continue,
        }
    }
    assert!(closed, "放弃后桥线程应退出（frames 通道断开）");
    drop(bridge);
    h.abort();
}
