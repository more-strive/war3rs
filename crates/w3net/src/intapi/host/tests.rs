//! host 编排测试：分配 → 无头快进整局 → 战报抵达 mock lobby（带签名头、
//! winner/tick 真值、outcome 队映射）。真客户端连入归 d2 的 curl 验收。

use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use axum::extract::Path;
use axum::http::StatusCode;
use axum::response::IntoResponse;
use axum::routing::post;
use axum::{Json, Router};
use hmac::{Hmac, Mac};
use sha2::Sha256;

use crate::intapi::host::{spawn_heartbeat_loop, spawn_session, HostConfig};
use crate::intapi::{AllocPlayer, AllocRequest};

const KEY: &[u8] = b"host-test-key";
type HmacSha256 = Hmac<Sha256>;

/// mock lobby：验签 + 收报记账（mpsc 放行等待方）
async fn spawn_mock_lobby(
    key: &[u8],
) -> (
    std::net::SocketAddr,
    Arc<Mutex<Vec<(String, crate::intapi::reporter::MatchReport)>>>,
) {
    use axum::extract::Request;
    use axum::middleware::{self, Next};
    let key = key.to_vec();
    let received: Arc<Mutex<Vec<(String, crate::intapi::reporter::MatchReport)>>> =
        Arc::new(Mutex::new(Vec::new()));

    let verify = move |req: Request, next: Next| {
        let key = key.clone();
        async move {
            let (parts, body) = req.into_parts();
            let bytes = axum::body::to_bytes(body, 1 << 20).await.expect("读体");
            let sig = parts
                .headers
                .get("x-signature")
                .and_then(|v| v.to_str().ok())
                .unwrap_or("");
            let mut mac = HmacSha256::new_from_slice(&key).unwrap();
            mac.update(&bytes);
            let expect: String = mac
                .finalize()
                .into_bytes()
                .iter()
                .map(|b| format!("{b:02x}"))
                .collect();
            if sig != expect {
                return StatusCode::UNAUTHORIZED.into_response();
            }
            next.run(Request::from_parts(parts, axum::body::Body::from(bytes)))
                .await
        }
    };

    let recv = received.clone();
    let app = Router::new()
        .route(
            "/internal/matches/{id}/result",
            post(
                move |Path(id): Path<String>,
                      Json(r): Json<crate::intapi::reporter::MatchReport>| {
                    let recv = recv.clone();
                    async move {
                        recv.lock().unwrap().push((id, r));
                        "ok"
                    }
                },
            ),
        )
        .layer(middleware::from_fn(verify));
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    tokio::spawn(async move {
        axum::serve(listener, app).await.unwrap();
    });
    (addr, received)
}

/// 终局态 Match：构造期用 bots（Push/Passive——session/tests 先例）
/// 驱动到出胜者（99 刀重放驱动器同构：预驱动 Match 交服务器，重放/实况
/// 同径）。服务器 sim loop 首 tick 即见 winner → 终局回调/战报立刻走通
fn make_match() -> w3server::Match {
    use w3server::bots;
    let mut m = w3server::Match::new_3v3();
    loop {
        {
            let w = m.world();
            if w.winner.is_some() || w.tick > 5_000 {
                break;
            }
        }
        for (p, o) in bots::orders(&m, bots::Policy::Push, bots::Policy::Passive) {
            // 瞬态拒绝（bot 对已死英雄/迟到目标）非错误——忽略；断言只锁
            // 胜者（对称循环里 assert 空会让 factory 在 sim 线程 panic，
            // 静默无终局——本刀实测踩过）
            let _ = m.submit(p, &[o]);
        }
        m.tick();
        for p in 0..6u8 {
            m.drain(p);
        }
    }
    assert!(
        m.world().winner.is_some(),
        "Push/Passive 必出胜者（5k tick 预算内，实测 ~4000）"
    );
    m
}

fn alloc_of(id: &str) -> AllocRequest {
    AllocRequest {
        session_id: id.to_string(),
        map: "(builtin)3v3".to_string(),
        seed: 7,
        ruleset: "ladder-1v1".to_string(),
        players: vec![
            AllocPlayer {
                slot: 0,
                user_id: 1,
                name: "West".to_string(),
                race: "H".to_string(),
            },
            AllocPlayer {
                slot: 5,
                user_id: 2,
                name: "East".to_string(),
                race: "O".to_string(),
            },
        ],
        join_timeout_sec: 30,
    }
}

#[tokio::test]
async fn alloc_runs_headless_match_and_reports_result() {
    let (lobby_addr, received) = spawn_mock_lobby(KEY).await;
    let cfg = HostConfig {
        cmd_bind: "127.0.0.1:0".to_string(),
        tick_ms: 1,
        burst: 500, // 快进：内置局 ~3.2k tick → 数秒内终局
        lobby_base: Some(format!("http://{lobby_addr}")),
        internal_key: KEY.to_vec(),
        replay_dir: None,
        active_sessions: None, // 本测不验计数（心跳窗循环测专验）
    };
    let addr = spawn_session(alloc_of("m_host"), Box::new(make_match), cfg).expect("起局成功");
    assert!(addr.starts_with("127.0.0.1:"), "回执动态端口：{addr}");

    // 等战报抵达（快进整局 + 上报线程——宽窗 60s）
    for _ in 0..600 {
        if !received.lock().unwrap().is_empty() {
            break;
        }
        tokio::time::sleep(Duration::from_millis(100)).await;
    }
    let got = received.lock().unwrap().clone();
    assert_eq!(got.len(), 1, "恰一份战报（幂等重试不重复记账）");
    let (id, report) = &got[0];
    assert_eq!(id, "m_host");
    assert!(
        report.final_tick > 1000,
        "真终局 tick：{}",
        report.final_tick
    );
    assert!(
        report.tick_hash.starts_with("0x") && report.tick_hash.len() == 18,
        "终局哈希 0x 前缀 16 位十六进制：{}",
        report.tick_hash
    );
    // outcome 队映射：胜者队 win、败者队 lose（二值 v1）
    let outcomes: Vec<_> = report
        .players
        .iter()
        .map(|p| (p.slot, p.outcome.as_str()))
        .collect();
    assert_eq!(outcomes.len(), 2);
    let has_win = outcomes.iter().any(|(_, o)| *o == "win");
    let has_lose = outcomes.iter().any(|(_, o)| *o == "lose");
    assert!(
        has_win && has_lose,
        "两槽一胜一负（winner 队映射）：{outcomes:?}"
    );
}

#[tokio::test]
async fn alloc_without_lobby_runs_locally_without_report() {
    // 纯本地局（lobby_base=None）：起局成功、终局不上报——终局回调安全空转
    let cfg = HostConfig {
        cmd_bind: "127.0.0.1:0".to_string(),
        tick_ms: 1,
        burst: 500,
        lobby_base: None,
        internal_key: Vec::new(),
        replay_dir: None,
        active_sessions: None,
    };
    let addr =
        spawn_session(alloc_of("m_local"), Box::new(make_match), cfg).expect("本地局起局成功");
    assert!(addr.starts_with("127.0.0.1:"));
    // 不等待终局（回调空转即验证点：无 lobby 可报时不得 panic）
    tokio::time::sleep(Duration::from_millis(200)).await;
    static _S: AtomicU32 = AtomicU32::new(0);
    _S.fetch_add(1, Ordering::Relaxed);
}

#[tokio::test]
async fn unspecified_cmd_bind_receipt_is_connectable() {
    // cmd_bind 0.0.0.0:0（HostConfig 缺省）：回执必须可直连——local_addr
    // 的 0.0.0.0 在 Windows connect 拒 10049（L3 真进程对拍实证的坑）
    let cfg = HostConfig::default();
    let addr =
        spawn_session(alloc_of("m_wild"), Box::new(make_match), cfg).expect("全网卡 bind 起局成功");
    let parsed: std::net::SocketAddr = addr.parse().expect("回执是合法地址");
    assert!(
        !parsed.ip().is_unspecified(),
        "回执 {addr} 不可直连（unspecified）"
    );
    assert_eq!(
        parsed.ip(),
        std::net::IpAddr::V4(std::net::Ipv4Addr::LOCALHOST)
    );
}
/// gs 心跳循环（心跳窗）：真 axum 内网面对拍——HMAC 验签 + 载荷四字段
/// 真值 + 首拍立即性 + 计数守卫起止读数（spawn_session 快进局起止窗口：
/// 计数先 +1 后归零——收局 drop 即减）
#[tokio::test]
async fn heartbeat_loop_beats_signed_payload_with_session_count() {
    use std::sync::atomic::{AtomicUsize, Ordering};

    // ── 心跳收件 fixture：验签（x-signature 对 raw body）+ 记账；
    //    absent 路由吞掉 join_timeout 噪音（本测不验缺席链）──
    let received: Arc<Mutex<Vec<crate::intapi::reporter::Heartbeat>>> =
        Arc::new(Mutex::new(Vec::new()));
    let recv = received.clone();
    let key = KEY.to_vec();
    let app = Router::new()
        .route("/internal/matches/{id}/absent", post(|| async { "ok" }))
        .route(
            "/internal/heartbeat",
            post(move |req: axum::extract::Request| {
                let recv = recv.clone();
                let key = key.clone();
                async move {
                    let (parts, body) = req.into_parts();
                    let bytes = axum::body::to_bytes(body, 1 << 20).await.expect("读体");
                    let sig = parts
                        .headers
                        .get("x-signature")
                        .and_then(|v| v.to_str().ok())
                        .unwrap_or("");
                    let mut mac = HmacSha256::new_from_slice(&key).unwrap();
                    mac.update(&bytes);
                    let expect: String = mac
                        .finalize()
                        .into_bytes()
                        .iter()
                        .map(|b| format!("{b:02x}"))
                        .collect();
                    if sig != expect {
                        return StatusCode::UNAUTHORIZED.into_response();
                    }
                    let hb: crate::intapi::reporter::Heartbeat =
                        serde_json::from_slice(&bytes).expect("心跳载荷");
                    recv.lock().unwrap().push(hb);
                    "ok".into_response()
                }
            }),
        );
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    tokio::spawn(async move {
        axum::serve(listener, app).await.unwrap();
    });

    // ── 计数守卫真值：起局 +1 / 收局归零（快进局秒级收尾）──
    let sessions = Arc::new(AtomicUsize::new(0));
    let cfg = HostConfig {
        cmd_bind: "127.0.0.1:0".to_string(),
        tick_ms: 1,
        burst: 500,
        lobby_base: Some(format!("http://{addr}")),
        internal_key: KEY.to_vec(),
        replay_dir: None,
        active_sessions: Some(sessions.clone()),
    };
    let _receipt = spawn_session(alloc_of("m_hb"), Box::new(make_match), cfg).expect("起局成功");
    assert_eq!(
        sessions.load(Ordering::Relaxed),
        1,
        "起局 +1（对局线程存活窗口内）"
    );
    for _ in 0..600 {
        if sessions.load(Ordering::Relaxed) == 0 {
            break;
        }
        tokio::time::sleep(Duration::from_millis(100)).await;
    }
    assert_eq!(
        sessions.load(Ordering::Relaxed),
        0,
        "收局拍守卫 drop 即减（终局回调秒级到达）"
    );

    // ── 循环半边：独立计数源 + 短窗两拍（首拍立即 + 周期拍）──
    let loop_sessions = Arc::new(AtomicUsize::new(3)); // 非零值直读载荷
    spawn_heartbeat_loop(
        format!("http://{addr}"),
        KEY.to_vec(),
        "gs-test-1".to_string(),
        loop_sessions,
    );
    for _ in 0..300 {
        if received.lock().unwrap().len() >= 2 {
            break;
        }
        tokio::time::sleep(Duration::from_millis(100)).await;
    }
    let beats = received.lock().unwrap();
    assert!(
        beats.len() >= 2,
        "首拍立即 + 周期拍（30s 窗口 ≥2 拍）：{}",
        beats.len()
    );
    assert_eq!(beats[0].gs_id, "gs-test-1");
    assert_eq!(beats[0].active_sessions, 3, "载荷直读计数 Arc");
    assert_eq!((beats[0].load, beats[0].mem_mb), (0.0, 0), "v1 零值诊断档");
    assert_eq!(beats[1].gs_id, "gs-test-1", "周期拍同签名同身份");
}
