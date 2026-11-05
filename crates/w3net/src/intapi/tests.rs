//! 内网面测试（oneshot——不开真端口，tower::ServiceExt 先例）：
//! JSON 往返全字段 / 幂等重放回存档 / 失败映射状态码 / 坏 JSON 422。

use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};

use axum::body::Body;
use axum::http::{Request, StatusCode};
use axum::Router;
use tower::ServiceExt;

use super::{AllocError, AllocHook, AllocPlayer, AllocRequest, IntApi};

fn req_of(id: &str) -> AllocRequest {
    AllocRequest {
        session_id: id.to_string(),
        map: "(2)ConcealedHill.w3x".to_string(),
        seed: 123456789012,
        ruleset: "ladder-1v1".to_string(),
        players: vec![
            AllocPlayer {
                slot: 0,
                user_id: 42,
                name: "Nevermore".to_string(),
                race: "O".to_string(),
            },
            AllocPlayer {
                slot: 1,
                user_id: 87,
                name: "Thrall".to_string(),
                race: "H".to_string(),
            },
        ],
        join_timeout_sec: 90,
    }
}

/// 测试对称密钥（dev 签发/验签同钥——签发侧本来就在 lobby）
const KEY: &[u8] = b"intapi-test-room-key";

fn app(hook: AllocHook) -> Router {
    super::router_for_tests(IntApi::new(hook, KEY.to_vec()))
}

/// dev 签发：claims → JWT（lobby 侧动作的在测试里的化身）
fn room_token(claims: &super::RoomClaims, key: &[u8]) -> String {
    jsonwebtoken::encode(
        &jsonwebtoken::Header::new(jsonwebtoken::Algorithm::HS256),
        claims,
        &jsonwebtoken::EncodingKey::from_secret(key),
    )
    .unwrap()
}

async fn body_json(res: axum::response::Response) -> serde_json::Value {
    let bytes = axum::body::to_bytes(res.into_body(), 1 << 20)
        .await
        .expect("读体");
    serde_json::from_slice(&bytes).expect("JSON 体")
}

#[tokio::test]
async fn alloc_roundtrip_full_fields_and_health_count() {
    let seen: Arc<Mutex<Vec<AllocRequest>>> = Arc::new(Mutex::new(Vec::new()));
    let seen_hook = seen.clone();
    let app = app(Arc::new(move |r| {
        seen_hook.lock().unwrap().push(r);
        Ok("10.0.0.7:9200".to_string())
    }));

    let res = app
        .clone()
        .oneshot(
            Request::post("/sessions")
                .header("content-type", "application/json")
                .body(Body::from(serde_json::to_string(&req_of("m_1")).unwrap()))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::OK);
    let v = body_json(res).await;
    assert_eq!(v["session_id"], "m_1");
    assert_eq!(v["cmd_addr"], "10.0.0.7:9200", "回调产物回执");

    // 全字段到达回调（serde 往返在 handler 解析侧已验，这里锁业务字段）
    // health 计数（先 await 后锁——await_holding_lock 纪律）
    let res = app
        .oneshot(Request::get("/health").body(Body::empty()).unwrap())
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::OK);
    let v = body_json(res).await;
    assert_eq!(v["status"], "ok");
    assert_eq!(v["active_sessions"], 1);

    let got = seen.lock().unwrap();
    assert_eq!(got.len(), 1);
    assert_eq!(got[0], req_of("m_1"), "请求逐字段抵达分配回调");
}

#[tokio::test]
async fn alloc_idempotent_replays_archived_addr() {
    let calls = Arc::new(AtomicUsize::new(0));
    let c = calls.clone();
    let app = app(Arc::new(move |_r| {
        c.fetch_add(1, Ordering::SeqCst);
        Ok("10.0.0.7:9300".to_string())
    }));
    for _ in 0..2 {
        let res = app
            .clone()
            .oneshot(
                Request::post("/sessions")
                    .header("content-type", "application/json")
                    .body(Body::from(serde_json::to_string(&req_of("m_dup")).unwrap()))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(res.status(), StatusCode::OK);
        let v = body_json(res).await;
        assert_eq!(v["cmd_addr"], "10.0.0.7:9300", "重放回存档地址");
    }
    assert_eq!(calls.load(Ordering::SeqCst), 1, "组装回调只进一次");
}

#[tokio::test]
async fn alloc_failure_maps_status_and_message() {
    let app = app(Arc::new(|_r| {
        Err(AllocError {
            status: 409,
            message: "命令端口已满".to_string(),
        })
    }));
    let res = app
        .oneshot(
            Request::post("/sessions")
                .header("content-type", "application/json")
                .body(Body::from(serde_json::to_string(&req_of("m_x")).unwrap()))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::CONFLICT);
    let v = body_json(res).await;
    assert_eq!(v["message"], "命令端口已满");
}

#[tokio::test]
async fn malformed_json_is_unprocessable() {
    let app = app(Arc::new(|_r| Ok("x:1".to_string())));
    let res = app
        .oneshot(
            Request::post("/sessions")
                .header("content-type", "application/json")
                .body(Body::from("{not json"))
                .unwrap(),
        )
        .await
        .unwrap();
    // axum 0.8 的 Json 拒收走 400（BAD_REQUEST）——字节层错 vs 语义层
    // 422 的分界在框架侧如此，如实锁
    assert_eq!(res.status(), StatusCode::BAD_REQUEST);
}

#[tokio::test]
async fn join_timeout_defaults_when_absent() {
    let seen: Arc<Mutex<Vec<AllocRequest>>> = Arc::new(Mutex::new(Vec::new()));
    let hook = seen.clone();
    let app = app(Arc::new(move |r| {
        hook.lock().unwrap().push(r);
        Ok("x:1".to_string())
    }));
    let mut body = serde_json::to_value(req_of("m_t")).unwrap();
    body.as_object_mut().unwrap().remove("join_timeout_sec");
    let res = app
        .oneshot(
            Request::post("/sessions")
                .header("content-type", "application/json")
                .body(Body::from(body.to_string()))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::OK);
    assert_eq!(
        seen.lock().unwrap()[0].join_timeout_sec,
        120,
        "缺省 = 架构 §5 ①的 120s"
    );
}

// —— /join（P1-b：房间令牌本地验签零回调）——

#[tokio::test]
async fn join_roundtrip_after_alloc() {
    let app = app(Arc::new(|_r| Ok("10.0.0.7:9400".to_string())));
    // 先分配（名单 42/0 + 87/1）
    let res = app
        .clone()
        .oneshot(
            Request::post("/sessions")
                .header("content-type", "application/json")
                .body(Body::from(serde_json::to_string(&req_of("m_j")).unwrap()))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::OK);
    // 令牌（42, slot 0）→ 200 回直连地址与绑定槽
    let token = room_token(
        &super::RoomClaims {
            match_id: "m_j".into(),
            user_id: 42,
            slot: 0,
            exp: 4102444800, // 2100-01-01（测试恒未来）
        },
        KEY,
    );
    let res = app
        .oneshot(
            Request::post("/join")
                .header("content-type", "application/json")
                .body(Body::from(format!(r#"{{"token":"{token}"}}"#)))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::OK);
    let v = body_json(res).await;
    assert_eq!(v["session_id"], "m_j");
    assert_eq!(v["user_id"], 42);
    assert_eq!(v["slot"], 0);
    assert_eq!(v["cmd_addr"], "10.0.0.7:9400");
}

#[tokio::test]
async fn expired_or_wrong_key_token_is_unauthorized() {
    let app = app(Arc::new(|_r| Ok("x:1".to_string())));
    // 过期（exp 在过去）
    for (token, tag) in [
        (
            room_token(
                &super::RoomClaims {
                    match_id: "m_j".into(),
                    user_id: 42,
                    slot: 0,
                    exp: 1,
                },
                KEY,
            ),
            "过期",
        ),
        (
            room_token(
                &super::RoomClaims {
                    match_id: "m_j".into(),
                    user_id: 42,
                    slot: 0,
                    exp: 4102444800,
                },
                b"another-key",
            ),
            "错钥",
        ),
    ] {
        let res = app
            .clone()
            .oneshot(
                Request::post("/join")
                    .header("content-type", "application/json")
                    .body(Body::from(format!(r#"{{"token":"{token}"}}"#)))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(res.status(), StatusCode::UNAUTHORIZED, "{tag} → 401");
    }
}

#[tokio::test]
async fn join_unknown_session_is_not_found() {
    let app = app(Arc::new(|_r| Ok("x:1".to_string())));
    let token = room_token(
        &super::RoomClaims {
            match_id: "m_none".into(),
            user_id: 42,
            slot: 0,
            exp: 4102444800,
        },
        KEY,
    );
    let res = app
        .oneshot(
            Request::post("/join")
                .header("content-type", "application/json")
                .body(Body::from(format!(r#"{{"token":"{token}"}}"#)))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn join_slot_user_mismatch_is_conflict() {
    let app = app(Arc::new(|_r| Ok("10.0.0.7:9500".to_string())));
    let res = app
        .clone()
        .oneshot(
            Request::post("/sessions")
                .header("content-type", "application/json")
                .body(Body::from(serde_json::to_string(&req_of("m_c")).unwrap()))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::OK);
    // 名单是 (42,0)/(87,1)：令牌把 87 放 slot 0 —— 交叉不符
    let token = room_token(
        &super::RoomClaims {
            match_id: "m_c".into(),
            user_id: 87,
            slot: 0,
            exp: 4102444800,
        },
        KEY,
    );
    let res = app
        .oneshot(
            Request::post("/join")
                .header("content-type", "application/json")
                .body(Body::from(format!(r#"{{"token":"{token}"}}"#)))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::CONFLICT, "槽位交叉不符 → 409");
}
