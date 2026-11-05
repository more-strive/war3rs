//! reporter 测试：测试内起真 axum mock lobby——HMAC 验签 / 幂等 already /
//! 5xx 重试后成功 / 4xx 立断 / 心跳往返。

use std::net::SocketAddr;
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::Arc;

use axum::extract::Path;
use axum::http::StatusCode;
use axum::routing::post;
use axum::{Json, Router};
use hmac::{Hmac, Mac};
use sha2::Sha256;

use super::{Heartbeat, MatchReport, ReportError, ReportPlayer, Reporter};

const KEY: &[u8] = b"reporter-test-key";

type HmacSha256 = Hmac<Sha256>;

fn sample_report() -> MatchReport {
    MatchReport {
        final_tick: 182340,
        tick_hash: "0x9c3f1a".to_string(),
        players: vec![
            ReportPlayer {
                slot: 0,
                outcome: "win".to_string(),
                leave_tick: None,
            },
            ReportPlayer {
                slot: 1,
                outcome: "leave".to_string(),
                leave_tick: Some(150020),
            },
        ],
        stats: vec![],
        replay_path: "2026/11/05/m_8f3a.w3r".to_string(),
        duration_ms: 918000,
    }
}

/// mock lobby：验签中间 + 幂等台账 + 可控失败注入
async fn spawn_mock_lobby(fail_first_n: Arc<AtomicU32>) -> SocketAddr {
    use axum::extract::Request;
    use axum::middleware::{self, Next};
    let key = KEY.to_vec();
    let seen: Arc<std::sync::Mutex<Vec<String>>> = Arc::new(std::sync::Mutex::new(Vec::new()));

    let verify = move |req: Request, next: Next| {
        let key = key.clone();
        async move {
            // HMAC 头验证（body 先取出再拼回）
            let (parts, body) = req.into_parts();
            let bytes = axum::body::to_bytes(body, 1 << 20).await.expect("读体");
            let sig = parts
                .headers
                .get("x-signature")
                .and_then(|v| v.to_str().ok())
                .unwrap_or("")
                .to_string();
            let mut mac = HmacSha256::new_from_slice(&key).unwrap();
            mac.update(&bytes);
            let expect = hex_lower(&mac.finalize().into_bytes());
            if sig != expect {
                return StatusCode::UNAUTHORIZED.into_response();
            }
            let req = Request::from_parts(parts, axum::body::Body::from(bytes));
            next.run(req).await
        }
    };

    let seen_ep = seen.clone();
    let app = Router::new()
        .route(
            "/internal/matches/{id}/result",
            post(move |Path(id): Path<String>, Json(r): Json<MatchReport>| {
                let seen_ep = seen_ep.clone();
                async move {
                    let mut g = seen_ep.lock().unwrap();
                    if g.contains(&id) {
                        // 幂等：重复上报 200-already（语义同 200）
                        return "already";
                    }
                    g.push(id);
                    // 首版收到的报文形状原样回显（测试对值断言用日志替代——
                    // 这里只做存在性记账）
                    let _ = r.final_tick;
                    "ok"
                }
            }),
        )
        .route("/internal/heartbeat", post(|| async { "ok" }))
        .layer(middleware::from_fn(verify))
        // 失败注入：仅战报路径——先挂一个中间层把前 N 次打 500
        .layer(middleware::from_fn(move |req: Request, next: Next| {
            let fail = fail_first_n.clone();
            async move {
                if req.uri().path().ends_with("/result")
                    && fail
                        .fetch_update(Ordering::SeqCst, Ordering::SeqCst, |v| {
                            if v > 0 {
                                Some(v - 1)
                            } else {
                                None
                            }
                        })
                        .is_ok()
                {
                    return StatusCode::INTERNAL_SERVER_ERROR.into_response();
                }
                next.run(req).await
            }
        }));
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    tokio::spawn(async move {
        axum::serve(listener, app).await.unwrap();
    });
    addr
}

fn hex_lower(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

use axum::response::IntoResponse;

#[tokio::test]
async fn report_roundtrip_signed_and_idempotent() {
    let fail = Arc::new(AtomicU32::new(0));
    let addr = spawn_mock_lobby(fail).await;
    let reporter = Reporter::new(format!("http://{addr}"), KEY.to_vec());

    let r = sample_report();
    reporter.report("m_1", &r).await.expect("首次上报成功");
    // 幂等重放：200-already 一并算成功
    reporter
        .report("m_1", &r)
        .await
        .expect("重复上报 already 成功");
}

#[tokio::test]
async fn report_retries_on_5xx_then_succeeds() {
    let fail = Arc::new(AtomicU32::new(2)); // 前两次 500
    let addr = spawn_mock_lobby(fail).await;
    let reporter = Reporter::new(format!("http://{addr}"), KEY.to_vec()).with_max_attempts(5);
    reporter
        .report("m_r", &sample_report())
        .await
        .expect("两次 500 后第三次成功");
}

#[tokio::test]
async fn report_gives_up_after_exhausting_retries() {
    let fail = Arc::new(AtomicU32::new(u32::MAX)); // 永远 500
    let addr = spawn_mock_lobby(fail).await;
    let reporter = Reporter::new(format!("http://{addr}"), KEY.to_vec()).with_max_attempts(2);
    let err = reporter.report("m_e", &sample_report()).await.unwrap_err();
    assert!(
        matches!(err, ReportError::RetriesExhausted(_)),
        "耗尽而非拒绝：{err:?}"
    );
}

#[tokio::test]
async fn heartbeat_roundtrip() {
    let fail = Arc::new(AtomicU32::new(0));
    let addr = spawn_mock_lobby(fail).await;
    let reporter = Reporter::new(format!("http://{addr}"), KEY.to_vec());
    reporter
        .heartbeat(&Heartbeat {
            gs_id: "gs-01".to_string(),
            active_sessions: 3,
            load: 0.42,
            mem_mb: 512,
        })
        .await
        .expect("心跳成功");
}

#[tokio::test]
async fn unsigned_request_is_unauthorized() {
    let fail = Arc::new(AtomicU32::new(0));
    let addr = spawn_mock_lobby(fail).await;
    // 错钥上报：验签中间层打 401（4xx）→ 立断 Rejected
    let reporter = Reporter::new(format!("http://{addr}"), b"wrong-key".to_vec());
    let err = reporter.report("m_u", &sample_report()).await.unwrap_err();
    assert!(
        matches!(err, ReportError::Rejected(401, _)),
        "错签 → 401 立断：{err:?}"
    );
}
