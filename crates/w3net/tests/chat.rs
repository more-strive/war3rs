//! 真人聊天链下行广播 e2e（真 TCP，builtin 5v5）：发言 → 全座位
//! （含发送者回显）与观察位都收到 `ServerMsg::Chat`，顺序 = 生效序。
//! 聊天广播在 session 层（与图/泵无关），builtin 局即覆盖全下行链
//! （session 广播 → wire → 客户端 ClientView）；真图上行链另由
//! tenhumans/tavern e2e 锁定。
#![cfg(feature = "server")]

use std::time::{Duration, Instant};

use w3net::{Client, Server};
use w3proto::ClientView;

fn drain(c: &mut Client, v: &mut ClientView) {
    while let Some(msg) = c.try_recv() {
        v.apply(&msg);
    }
}

/// 两座位 + 一观察位：alice 发两条 → 三视图各收两条（升序）、发送者回显
#[tokio::test]
async fn chat_broadcasts_to_all_seats_with_sender_echo() {
    let srv = Server::bind_tuned("127.0.0.1:0", 5, 20).await.unwrap();
    let addr = srv.local_addr().unwrap();
    let addr_s = addr.to_string();
    let h = tokio::spawn(async move {
        let _ = srv.run().await;
    });

    let mut a = Client::connect(&addr_s, "alice").await.unwrap();
    let mut b = Client::connect(&addr_s, "bob").await.unwrap();
    let mut obs = Client::connect_spectate(&addr_s, "obs").await.unwrap();
    assert_eq!(a.player, 0, "先到先得：alice 落槽 0");

    // 先追帧到两端都见到世界（ack 路径在线；观察位同取首帧）
    let (mut va, mut vb, mut vo) = (ClientView::new(), ClientView::new(), ClientView::new());
    let deadline = Instant::now() + Duration::from_secs(10);
    while (va.tick == 0 || vb.tick == 0 || vo.tick == 0) && Instant::now() < deadline {
        drain(&mut a, &mut va);
        drain(&mut b, &mut vb);
        drain(&mut obs, &mut vo);
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
    assert!(va.tick > 0 && vb.tick > 0, "两端应先见到世界");

    // alice 发两条（分批）：三视图的到达序都应是生效序升序
    a.chat(va.tick, "-ap").await.unwrap();
    a.chat(va.tick, "gl hf").await.unwrap();

    let deadline = Instant::now() + Duration::from_secs(10);
    loop {
        drain(&mut a, &mut va);
        drain(&mut b, &mut vb);
        drain(&mut obs, &mut vo);
        if va.chats.len() >= 2 && vb.chats.len() >= 2 && vo.chats.len() >= 2 {
            break;
        }
        assert!(
            Instant::now() < deadline,
            "广播超时：a={:?} b={:?} obs={:?}",
            va.chats,
            vb.chats,
            vo.chats
        );
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
    for (name, v) in [
        ("alice(回显)", &va),
        ("bob(邻座)", &vb),
        ("obs(观察位)", &vo),
    ] {
        assert_eq!(
            v.chats.front(),
            Some(&(0u8, "-ap".to_string())),
            "{name} 第一条应按生效序到达"
        );
        assert_eq!(
            v.chats.back(),
            Some(&(0u8, "gl hf".to_string())),
            "{name} 第二条应按生效序到达"
        );
    }
    h.abort();
}
