//! 同图检查也覆盖自动重连；无英雄的玩家不能被误判为观察位。
use std::time::Duration;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use w3game::{LinkStatus, NetBridge, ReconnectPolicy};
use w3proto::ServerMsg;

#[tokio::test(flavor = "multi_thread")]
async fn reconnect_to_changed_map_stops_before_forwarding_its_welcome() {
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap().to_string();
    let server = tokio::spawn(async move {
        for map_hash in [11, 22] {
            let (mut stream, _) = listener.accept().await.unwrap();
            let size = stream.read_u32_le().await.unwrap();
            let mut join = vec![0; size as usize];
            stream.read_exact(&mut join).await.unwrap();
            let welcome = ServerMsg::Welcome {
                player: 0,
                tick_rate: 20,
                hero: 0,
                spectator: false,
                map_hash,
            }
            .encode();
            stream.write_u32_le(welcome.len() as u32).await.unwrap();
            stream.write_all(&welcome).await.unwrap();
            stream.flush().await.unwrap();
            // 接着断线，触发客户端自己的重连路径。
            stream.shutdown().await.unwrap();
        }
    });
    let bridge = NetBridge::connect_with_policy(
        &addr,
        "map-player",
        false,
        ReconnectPolicy {
            initial: Duration::from_millis(10),
            factor: 1,
            cap: Duration::from_millis(10),
            max_attempts: Some(2),
        },
    )
    .unwrap();
    assert_eq!(bridge.meta.hero, None);
    assert!(!bridge.meta.spectator, "未选人的玩家仍是玩家");
    let first = bridge.frames.recv_timeout(Duration::from_secs(2)).unwrap();
    assert!(matches!(first, ServerMsg::Welcome { map_hash: 11, .. }));
    assert!(
        bridge.frames.recv_timeout(Duration::from_secs(2)).is_err(),
        "新地图帧不得进入旧地图窗口"
    );
    assert_eq!(bridge.link_status(), LinkStatus::Abandoned);
    server.await.unwrap();
}
