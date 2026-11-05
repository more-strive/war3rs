//! P1-d2 名册/进房窗测试（真 TCP）：lobby 名单定槽（非先到先得）、
//! 名册外拒绝、到期缺席回调、全齐静默。
#![cfg(feature = "server")]

use std::net::SocketAddr;
use std::sync::mpsc;
use std::time::Duration;

use w3net::{Client, Server};

async fn start_with<F>(cfg: F) -> (SocketAddr, tokio::task::JoinHandle<()>)
where
    F: FnOnce(Server) -> Server,
{
    let srv = Server::bind_tuned("127.0.0.1:0", 20, 1).await.unwrap();
    let addr = srv.local_addr().unwrap();
    let srv = cfg(srv);
    let h = tokio::spawn(async move {
        let _ = srv.run().await;
    });
    (addr, h)
}

/// 名单定槽：入房顺序与名单顺序相反，槽位仍按名单
#[tokio::test]
async fn roster_binds_names_to_allocated_slots() {
    let (addr, h) =
        start_with(|srv| srv.with_roster(vec![(5, "甲".to_string()), (0, "乙".to_string())])).await;
    // 乙先连：按旧先到先得会拿 0；名册语义下 0 正是乙的槽……换用能区分的
    // 顺序：甲（名单槽 5）先连——旧行为会给 0，名册必须给 5
    let a = Client::connect(&addr.to_string(), "甲").await.unwrap();
    let b = Client::connect(&addr.to_string(), "乙").await.unwrap();
    assert_eq!(a.player, 5, "甲按名单落槽 5（非先到先得的 0）");
    assert_eq!(b.player, 0, "乙按名单落槽 0");
    // 名册外的人直接拒（connect 失败）
    assert!(
        Client::connect(&addr.to_string(), "丙").await.is_err(),
        "名册外玩家拒绝加入"
    );
    h.abort();
}

/// 进房窗到期：未入册槽位一次上报（[0,5] 全缺）
#[tokio::test]
async fn join_timeout_reports_missing_slots() {
    let (tx, rx) = mpsc::channel::<Vec<u8>>();
    let (addr, h) = start_with(move |srv| {
        srv.with_roster(vec![(0, "甲".to_string()), (5, "乙".to_string())])
            .with_join_timeout(
                1,
                Box::new(move |missing| {
                    let _ = tx.send(missing);
                }),
            )
    })
    .await;
    let _ = addr;
    // 无客户端：到期回调应携两槽
    let missing = tokio::task::spawn_blocking(move || rx.recv_timeout(Duration::from_secs(5)))
        .await
        .unwrap()
        .expect("到期必回调");
    assert_eq!(missing, vec![0, 5], "未入册槽位全报");
    h.abort();
}

/// 全齐静默：名单两人都在窗口内到齐 → 到期不空报
#[tokio::test]
async fn join_timeout_silent_when_all_present() {
    let (tx, rx) = mpsc::channel::<Vec<u8>>();
    let (addr, h) = start_with(move |srv| {
        srv.with_roster(vec![(0, "甲".to_string()), (5, "乙".to_string())])
            .with_join_timeout(
                1,
                Box::new(move |missing| {
                    let _ = tx.send(missing);
                }),
            )
    })
    .await;
    let _a = Client::connect(&addr.to_string(), "甲").await.unwrap();
    let _b = Client::connect(&addr.to_string(), "乙").await.unwrap();
    let rx = tokio::task::spawn_blocking(move || rx.recv_timeout(Duration::from_millis(2500)))
        .await
        .unwrap();
    assert!(rx.is_err(), "全齐不应有缺席回调（实际收到 {rx:?}）");
    h.abort();
}
