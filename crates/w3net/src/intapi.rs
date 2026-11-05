//! 内网分配面（4.5 P1-a，[platform-architecture.md §5/§8](../../../docs/platform-architecture.md)）。
//!
//! lobby → gs 的控制面 HTTP（内网，HMAC/mTLS 部署时加——本刀先裸 JSON，
//! 鉴权归 P1-b/c）：`GET /health` 存活与在管会话数、`POST /sessions`
//! 分配对局。**分配语义回调化**（[`AllocHook`]）：宿主（P1 后续的 serve
//! 集成刀）实现真实组装——造 `Match`、起命令端口、返回 `cmd_addr`；
//! 本模块只管协议形状、幂等与记账，不碰 Match 生命周期（组装链在
//! w3cli serve / `Server::with_sim` 既有面）。
//!
//! **落点勘误**（架构 §8 表写 w3server）：依赖方向 w3net→w3server 单向，
//! `/sessions` 要组装对局必须住 w3net——板面记档。
//!
//! 确定性纪律不涉及：本面是控制面元数据（墙钟/HTTP），永不进模拟路径
//! （§5.5——模拟侧零触碰，w3sim 零改动是架构 §0 的硬承诺）。

use std::collections::BTreeMap;
use std::net::SocketAddr;
use std::sync::{Arc, Mutex};

use axum::extract::State;
use axum::http::StatusCode;
use axum::routing::{get, post};
use axum::{Json, Router};
use serde::{Deserialize, Serialize};

/// 分配请求（架构 §5 ①的 Rust 面；`callback`/`jti` 等 P1-b/c 字段到用
/// 时再加——先锁本刀消费的字段形状）
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AllocRequest {
    /// 平台侧对局 id（幂等键）
    pub session_id: String,
    pub map: String,
    pub seed: u64,
    pub ruleset: String,
    pub players: Vec<AllocPlayer>,
    /// 进房齐人窗口（秒；超时缺席上报归 P1-b）
    #[serde(default = "default_join_timeout")]
    pub join_timeout_sec: u32,
}

fn default_join_timeout() -> u32 {
    120
}

/// 分配名单行（slot 即命令流玩家 id——w3proto 玩家 id 由服务器分配，
/// 平台侧建局时一次定死）
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AllocPlayer {
    pub slot: u8,
    pub user_id: u64,
    pub name: String,
    pub race: String,
}

/// 分配回执：客户端**直连**的锁步命令端口（数据面不穿网关——架构 §2）
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct AllocResponse {
    pub session_id: String,
    pub cmd_addr: String,
}

/// 分配失败（宿主定状态码与原因；外显只走 HTTP 状态 + message）
#[derive(Debug, Clone)]
pub struct AllocError {
    pub status: u16,
    pub message: String,
}

/// 分配回调：返回命令端口地址即成功。实现方负责组装对局与端口生命周期
pub type AllocHook = Arc<dyn Fn(AllocRequest) -> Result<String, AllocError> + Send + Sync>;

/// 已分配会话台账行：直连地址 + 进房名单（/join 验签后的对槽依据）
#[derive(Debug, Clone)]
pub struct SessionRecord {
    pub cmd_addr: String,
    pub players: Vec<AllocPlayer>,
}

/// 房间令牌声明（架构 §5 ⑤）：lobby 签发，gs 本地验签零回调
#[derive(Debug, Serialize, Deserialize, PartialEq)]
pub struct RoomClaims {
    pub match_id: String,
    pub user_id: u64,
    pub slot: u8,
    /// 过期时刻（Unix 秒）——签发侧 TTL 5min
    pub exp: u64,
}

/// 内网面状态：分配回调 + 已分配台账（幂等重放直接回存档，不再回调——
/// lobby 重试风暴下组装侧只见一次）
#[derive(Clone)]
pub struct IntApi {
    alloc: AllocHook,
    /// 验签密钥（HS256 对称秘密——内部面 HMAC 同族口径；RS256 公钥的
    /// 部署升档记架构余量，见模块注释）
    room_key: Vec<u8>,
    sessions: Arc<Mutex<BTreeMap<String, SessionRecord>>>,
}

impl IntApi {
    pub fn new(alloc: AllocHook, room_key: Vec<u8>) -> Self {
        Self {
            alloc,
            room_key,
            sessions: Arc::new(Mutex::new(BTreeMap::new())),
        }
    }

    /// 在管会话数（/health 回显）
    pub fn active_sessions(&self) -> usize {
        self.sessions.lock().expect("台账锁中毒").len()
    }
}

/// 路由表（测试 oneshot 与 serve 共用）
fn router(api: IntApi) -> Router {
    Router::new()
        .route("/health", get(health))
        .route("/sessions", post(allocate))
        .route("/join", post(join))
        .with_state(api)
}

async fn health(State(api): State<IntApi>) -> Json<HealthReport> {
    Json(HealthReport {
        status: "ok".to_string(),
        active_sessions: api.active_sessions(),
    })
}

#[derive(Serialize)]
struct HealthReport {
    status: String,
    active_sessions: usize,
}

async fn allocate(
    State(api): State<IntApi>,
    Json(req): Json<AllocRequest>,
) -> Result<(StatusCode, Json<AllocResponse>), (StatusCode, Json<Reject>)> {
    {
        let sessions = api.sessions.lock().expect("台账锁中毒");
        if let Some(rec) = sessions.get(&req.session_id) {
            // 幂等重放：同 session_id 回存档地址（组装侧零重入）
            return Ok((
                StatusCode::OK,
                Json(AllocResponse {
                    session_id: req.session_id,
                    cmd_addr: rec.cmd_addr.clone(),
                }),
            ));
        }
    }
    match (api.alloc)(req.clone()) {
        Ok(cmd_addr) => {
            api.sessions.lock().expect("台账锁中毒").insert(
                req.session_id.clone(),
                SessionRecord {
                    cmd_addr: cmd_addr.clone(),
                    players: req.players.clone(),
                },
            );
            Ok((
                StatusCode::OK,
                Json(AllocResponse {
                    session_id: req.session_id,
                    cmd_addr,
                }),
            ))
        }
        Err(e) => {
            let status =
                StatusCode::from_u16(e.status).unwrap_or(StatusCode::INTERNAL_SERVER_ERROR);
            Err((status, Json(Reject { message: e.message })))
        }
    }
}

#[derive(Serialize)]
struct Reject {
    message: String,
}

/// 进房交换请求体（只带令牌——其余声明全在 JWT 里，客户端伪造不了）
#[derive(Deserialize)]
struct JoinRequest {
    token: String,
}

/// 进房回执：绑定槽位 + 直连地址（客户端拿到后走 TCP 锁步流；TCP 侧
/// 直接带 JWT 认座归 P1-d——JWT↔JoinTok 形态统一是架构已记余量）
#[derive(Serialize)]
struct JoinResponse {
    session_id: String,
    user_id: u64,
    slot: u8,
    cmd_addr: String,
}

/// `POST /join`（架构 §5 ⑤）：本地验签零回调——签名/过期 → 401；
/// 局未分配 → 404；名单对不上（user_id × slot）→ 409
async fn join(
    State(api): State<IntApi>,
    Json(req): Json<JoinRequest>,
) -> Result<(StatusCode, Json<JoinResponse>), (StatusCode, Json<Reject>)> {
    let claims: RoomClaims = jsonwebtoken::decode(
        &req.token,
        &jsonwebtoken::DecodingKey::from_secret(&api.room_key),
        &jsonwebtoken::Validation::new(jsonwebtoken::Algorithm::HS256),
    )
    .map(|data| data.claims)
    .map_err(|e| {
        (
            StatusCode::UNAUTHORIZED,
            Json(Reject {
                message: format!("房间令牌无效：{e}"),
            }),
        )
    })?;
    let rec = api
        .sessions
        .lock()
        .expect("台账锁中毒")
        .get(&claims.match_id)
        .cloned();
    let Some(rec) = rec else {
        return Err((
            StatusCode::NOT_FOUND,
            Json(Reject {
                message: format!("局 {} 未分配", claims.match_id),
            }),
        ));
    };
    if !rec
        .players
        .iter()
        .any(|p| p.slot == claims.slot && p.user_id == claims.user_id)
    {
        return Err((
            StatusCode::CONFLICT,
            Json(Reject {
                message: format!(
                    "槽位不符：令牌 (u{}, slot {}) 不在局 {} 名单",
                    claims.user_id, claims.slot, claims.match_id
                ),
            }),
        ));
    }
    Ok((
        StatusCode::OK,
        Json(JoinResponse {
            session_id: claims.match_id,
            user_id: claims.user_id,
            slot: claims.slot,
            cmd_addr: rec.cmd_addr,
        }),
    ))
}

/// 阻塞服务入口（宿主线程模型与 `run_blocking` 家族同款；axum 的
/// tokio 运行时在内部自建——gs 进程通常一个内网面端口）
pub fn serve_blocking(bind: SocketAddr, api: IntApi) -> std::io::Result<()> {
    let rt = tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()?;
    rt.block_on(async move {
        let listener = tokio::net::TcpListener::bind(bind).await?;
        axum::serve(listener, router(api)).await
    })
}

/// 同 [`serve_blocking`]，绑定成功即回传**实际地址**（`127.0.0.1:0`
/// 动态端口——CLI 打印/集成测试用）
pub fn serve_blocking_notify(
    bind: SocketAddr,
    api: IntApi,
    on_bound: impl FnOnce(SocketAddr) + Send + 'static,
) -> std::io::Result<()> {
    let rt = tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()?;
    rt.block_on(async move {
        let listener = tokio::net::TcpListener::bind(bind).await?;
        on_bound(listener.local_addr()?);
        axum::serve(listener, router(api)).await
    })
}

/// gs → lobby 方向（战报上报/心跳，HMAC 签名 + 指数退避）
pub mod reporter;

/// 宿主编排（P1-d1）：分配请求 → 真实对局 → 终局战报的接线缝
pub mod host;

/// 测试用路由出口（oneshot 直打，不开真端口）
#[cfg(test)]
pub(crate) fn router_for_tests(api: IntApi) -> Router {
    router(api)
}

#[cfg(test)]
mod tests;
