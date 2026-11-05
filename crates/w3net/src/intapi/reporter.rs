//! 战报上报与心跳（4.5 P1-c，架构 §5 ②③——gs → lobby 方向）。
//!
//! 两个动作都走 lobby 的 `/internal` 面，带 **HMAC-SHA256 签名头**
//! （`x-signature`：hex(hmac(key, body))——架构「内网全部带 HMAC 签名头
//! （或 mTLS）」的最小实现；mTLS 部署档记余量）：
//! - **战报上报** [`Reporter::report`]：`POST {base}/internal/matches/{id}/
//!   result`，**有界指数退避**（默认 5 次，200ms × 2ⁿ——5xx/网络错才
//!   重试，4xx 是永久失败立断）+ **幂等**（lobby 对已见 `matches.id` 回
//!   200-already，本侧一并视为成功）；
//! - **心跳** [`Reporter::heartbeat`]：`POST {base}/internal/heartbeat`
//!   单发（10s 周期循环的驱动归宿主任务——三十年先例：周期策略是宿主
//!   编排，传输层只管一发）。
//!
//! 与 w3sim 零接触（架构 §0 硬承诺）：本模块只有 serde 类型与 HTTP。

use hmac::{Hmac, Mac};
use serde::{Deserialize, Serialize};
use sha2::Sha256;

type HmacSha256 = Hmac<Sha256>;

/// 战报（架构 §5 ②）：gs 终局从世界终态直抽（权威侧原生——§7 表）。
/// `stats` 段 v1 可空（世界终态抽表归 P1-d 集成时接）
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct MatchReport {
    pub final_tick: u32,
    pub tick_hash: String,
    pub players: Vec<ReportPlayer>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub stats: Vec<ReportStats>,
    pub replay_path: String,
    pub duration_ms: u64,
}

/// 胜负行（slot 即命令流玩家 id——与分配名单同键）
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ReportPlayer {
    pub slot: u8,
    /// win / lose / leave
    pub outcome: String,
    #[serde(default)]
    pub leave_tick: Option<u32>,
}

/// 战绩行（09 同构的 KDA/补刀/GPM 面——P1-d 从世界终态抽）
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ReportStats {
    pub slot: u8,
    pub hero: String,
    pub kills: u32,
    pub deaths: u32,
    pub assists: u32,
    pub cs: u32,
    pub gpm: u32,
    pub hero_damage: u32,
}

/// 心跳（架构 §5 ③：10s 周期，active_sessions/load/mem；30s 未见判死）
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Heartbeat {
    pub gs_id: String,
    pub active_sessions: usize,
    pub load: f32,
    pub mem_mb: u32,
}

/// 上报失败（重试耗尽 / 永久拒绝）——宿主决定落盘重放策略
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ReportError {
    /// 重试耗尽（最后一步的错误描述）
    RetriesExhausted(String),
    /// lobby 永久拒绝（4xx——重试无意义）
    Rejected(u16, String),
}

/// 内网客户端（reqwest 直连 http——内网面无 TLS，mTLS 部署档记余量）
pub struct Reporter {
    base: String,
    key: Vec<u8>,
    client: reqwest::Client,
    /// 最大尝试次数（含首次）
    max_attempts: u32,
}

impl Reporter {
    pub fn new(base: impl Into<String>, key: Vec<u8>) -> Self {
        Self {
            base: base.into(),
            key,
            client: reqwest::Client::new(),
            max_attempts: 5,
        }
    }

    /// 覆写重试上限（测试用它压墙钟）
    pub fn with_max_attempts(mut self, n: u32) -> Self {
        self.max_attempts = n.max(1);
        self
    }

    /// 战报上报：POST /internal/matches/{id}/result（幂等键 = session id）
    pub async fn report(&self, session_id: &str, report: &MatchReport) -> Result<(), ReportError> {
        let body = serde_json::to_vec(report).expect("serde 不失败（无 map 键）");
        self.post_with_retry(
            format!("/internal/matches/{session_id}/result"),
            body,
            false, // 2xx 全算成功（含 200-already 幂等回）
        )
        .await
    }

    /// 缺席上报（P1-d2，架构 §5 ⑤「join_timeout 未到齐 → gs 报缺席 →
    /// lobby 判负/回队列」）：名单槽到期未入册一次上报
    pub async fn absent(&self, session_id: &str, slots: &[u8]) -> Result<(), ReportError> {
        #[derive(Serialize)]
        struct Absent<'a> {
            slots: &'a [u8],
        }
        let body = serde_json::to_vec(&Absent { slots }).expect("serde 不失败");
        self.post_with_retry(
            format!("/internal/matches/{session_id}/absent"),
            body,
            false,
        )
        .await
    }

    /// 心跳单发（周期循环归宿主任务）
    pub async fn heartbeat(&self, hb: &Heartbeat) -> Result<(), ReportError> {
        let body = serde_json::to_vec(hb).expect("serde 不失败（无 map 键）");
        self.post_with_retry("/internal/heartbeat".to_string(), body, false)
            .await
    }

    /// 带 HMAC 头的有界指数退避 POST：5xx/网络错重试（200ms × 2ⁿ），
    /// 4xx 立断（永久拒绝），2xx 成功
    async fn post_with_retry(
        &self,
        path: String,
        body: Vec<u8>,
        _unused: bool,
    ) -> Result<(), ReportError> {
        let url = format!("{}{path}", self.base);
        let mut delay_ms = 200u64;
        for attempt in 1..=self.max_attempts {
            let mut mac = HmacSha256::new_from_slice(&self.key).expect("HMAC 接受任意长密钥");
            mac.update(&body);
            let sig = hex(&mac.finalize().into_bytes());
            let res = self
                .client
                .post(&url)
                .header("content-type", "application/json")
                .header("x-signature", &sig)
                .body(body.clone())
                .send()
                .await;
            match res {
                Ok(r) if r.status().is_success() => return Ok(()),
                Ok(r) => {
                    let status = r.status().as_u16();
                    if (400..500).contains(&status) {
                        let message = r.text().await.unwrap_or_default();
                        return Err(ReportError::Rejected(status, message));
                    }
                    // 5xx：可重试
                }
                Err(e) => {
                    // 网络错：可重试
                    let _ = e;
                }
            }
            if attempt == self.max_attempts {
                return Err(ReportError::RetriesExhausted(format!("{url} 重试耗尽")));
            }
            tokio::time::sleep(std::time::Duration::from_millis(delay_ms)).await;
            delay_ms *= 2;
        }
        unreachable!("循环内必返回")
    }
}

/// 小写 hex（u8 → 两字符）——不引 hex crate
fn hex(bytes: &[u8]) -> String {
    const TAB: &[u8; 16] = b"0123456789abcdef";
    let mut out = String::with_capacity(bytes.len() * 2);
    for &b in bytes {
        out.push(TAB[(b >> 4) as usize] as char);
        out.push(TAB[(b & 0xf) as usize] as char);
    }
    out
}

#[cfg(test)]
mod tests;
