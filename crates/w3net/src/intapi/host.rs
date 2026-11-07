//! 宿主编排（4.5 P1-d1）：`/sessions` 分配回调的参考实现——把一条
//! [`AllocRequest`] 变成一场**真实对局**：动态端口起 `w3net::Server`、
//! 终局回调接 [`Reporter`] 战报上报（P1-c 管道）。P1-d2（w3cli serve
//! 集成）把这个组装挂进 CLI；本模块让接线缝先自洽可测。
//!
//! 职责边界：只做「起局 + 终局上报」两件——`make_match`（真图装载组装）
//! 由宿主注入（ADR-0010 `with_sim` 同款），stats 段/replay_path 精确值/
//! join_timeout 缺席判定归 d2（世界终态抽取挂 w3cli 面）。

use std::net::SocketAddr;

use crate::intapi::reporter::{MatchReport, ReportPlayer, Reporter};
use crate::intapi::{AllocError, AllocRequest};
use crate::server::Server;

/// 宿主配置（d1 面）：命令端口 bind 串、节奏、上报目标与密钥
pub struct HostConfig {
    /// 命令流 bind（"0.0.0.0:0" = 动态端口，回执用 local_addr）
    pub cmd_bind: String,
    /// 节奏（50/1 = 实时 20Hz；快进档给测试/无头局用）
    pub tick_ms: u64,
    pub burst: u32,
    /// lobby 内网面（战报上报目标；`None` = 不上报——纯本地局）
    pub lobby_base: Option<String>,
    /// 内网 HMAC 密钥（上报签名）
    pub internal_key: Vec<u8>,
    /// 录像目录（可选；与 serve --replay-dir 同语义）
    pub replay_dir: Option<std::path::PathBuf>,
}

impl Default for HostConfig {
    fn default() -> Self {
        Self {
            cmd_bind: "0.0.0.0:0".to_string(),
            tick_ms: 50,
            burst: 1,
            lobby_base: None,
            internal_key: Vec::new(),
            replay_dir: None,
        }
    }
}

/// 起一场被分配的对局：bind 动态端口 → 组装（sim 构造器 + 录像 +
/// 终局回调）→ 专用线程跑到终局。返回**回执地址**（客户端直连）。
///
/// 终局 → 战报：outcome 按 winner 队映射（v1 全员 win/lose 二值——
/// `leave_tick` 判定归 d2 的离场记账，如实空）；上报在独立线程异步
/// 重试（P1-c 指数退避），不阻塞对局收尾
///
/// 回执地址经 [`normalize_unspecified`]：unspecified bind（0.0.0.0/::）
/// 的 local_addr 不可直连——回 loopback 档。
fn normalize_unspecified(addr: SocketAddr) -> SocketAddr {
    use std::net::{IpAddr, Ipv4Addr, Ipv6Addr};
    if !addr.ip().is_unspecified() {
        return addr;
    }
    let ip = match addr {
        SocketAddr::V4(_) => IpAddr::V4(Ipv4Addr::LOCALHOST),
        SocketAddr::V6(_) => IpAddr::V6(Ipv6Addr::LOCALHOST),
    };
    SocketAddr::new(ip, addr.port())
}

#[test]
fn unspecified_receipt_is_normalized_to_loopback() {
    // 0.0.0.0:9 → 127.0.0.1:9（Windows connect(0.0.0.0) = 10049 拒连）
    let got = normalize_unspecified("0.0.0.0:9".parse().unwrap());
    assert_eq!(got.to_string(), "127.0.0.1:9");
    let got6 = normalize_unspecified("[::]:9".parse().unwrap());
    assert_eq!(got6.to_string(), "[::1]:9");
    // 已可连地址原样透传
    let direct: SocketAddr = "192.168.1.5:7777".parse().unwrap();
    assert_eq!(normalize_unspecified(direct), direct);
}
pub fn spawn_session(
    req: AllocRequest,
    make_match: Box<dyn FnOnce() -> w3server::Match + Send>,
    cfg: HostConfig,
) -> Result<String, AllocError> {
    // 装配与运行都在专属线程（current_thread runtime——sim.rs「脚本泵
    // 单线程」同款纪律）；地址经 std channel 回传——本函数对调用方上下文
    // 无要求（axum handler / CLI 同步面皆可直调）
    let (tx, rx) = std::sync::mpsc::channel::<Result<String, AllocError>>();
    let tx_err = tx.clone();
    let bind_str = cfg.cmd_bind.clone();
    let tick_ms = cfg.tick_ms;
    let burst = cfg.burst;
    let replay_dir = cfg.replay_dir.clone();

    let session_id = req.session_id.clone();
    let players = req.players.clone();
    let lobby_base = cfg.lobby_base.clone();
    let key = cfg.internal_key.clone();

    let make_and_run = move || {
        let rt = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .expect("对局 runtime");
        let tx_inner = tx.clone();
        rt.block_on(async move {
            let srv = Server::bind_tuned(&bind_str, tick_ms, burst)
                .await
                .map_err(|e| AllocError {
                    status: 500,
                    message: format!("命令端口 bind 失败：{e}"),
                })?;
            let local: SocketAddr = srv.local_addr().map_err(|e| AllocError {
                status: 500,
                message: format!("local_addr：{e}"),
            })?;
            // 名册（P1-d2）：分配请求的 (slot,name) 一次定死进房布局
            let roster: Vec<(w3proto::PlayerId, String)> = req
                .players
                .iter()
                .map(|p| (w3proto::PlayerId::from(p.slot), p.name.clone()))
                .collect();
            // 缺席上报（join_timeout 到期未入册）——与战报同款独立线程
            let srv = srv
                .with_roster(roster)
                .with_join_timeout(req.join_timeout_sec, {
                    let session_id = req.session_id.clone();
                    let lobby_base = cfg.lobby_base.clone();
                    let key = cfg.internal_key.clone();
                    Box::new(move |missing: Vec<w3proto::PlayerId>| {
                        let Some(base) = lobby_base else {
                            return;
                        };
                        let slots: Vec<u8> = missing.to_vec();
                        std::thread::spawn(move || {
                            let rt = tokio::runtime::Builder::new_current_thread()
                                .enable_all()
                                .build()
                                .expect("缺席上报 runtime");
                            let reporter = Reporter::new(base, key);
                            if let Err(e) = rt.block_on(reporter.absent(&session_id, &slots)) {
                                eprintln!("缺席上报失败：{e:?}");
                            }
                        });
                    })
                });
            let mut srv = srv.with_sim(make_match).with_on_over(Box::new(move |over| {
                // 战报：终局三件 + 名单 outcome 映射（slot<5 = 西队 / >=5 = 东队，
                // 与内置槽位布局同构——d2 换真图 10 人局时按 match 名册映射）
                let report = MatchReport {
                    final_tick: over.tick,
                    tick_hash: format!("{:#018x}", over.hash),
                    players: players
                        .iter()
                        .map(|p| ReportPlayer {
                            slot: p.slot,
                            outcome: if (p.slot < 5) == (over.winner == 0) {
                                "win".to_string()
                            } else {
                                "lose".to_string()
                            },
                            leave_tick: None,
                        })
                        .collect(),
                    stats: vec![],              // d2：世界终态直抽（§7 表）
                    replay_path: String::new(), // d2：write_replay 路径回填
                    duration_ms: 0,             // d2：墙钟只进报告（§5.5 例外面）
                };
                let Some(base) = lobby_base else {
                    return; // 纯本地局：不上报
                };
                // 独立线程 + 小 runtime：上报的重试退避不占对局线程
                std::thread::spawn(move || {
                    let rt = tokio::runtime::Builder::new_current_thread()
                        .enable_all()
                        .build()
                        .expect("上报 runtime");
                    let reporter = Reporter::new(base, key);
                    if let Err(e) = rt.block_on(reporter.report(&session_id, &report)) {
                        eprintln!("战报上报失败：{e:?}");
                    }
                });
            }));
            if let Some(dir) = replay_dir.clone() {
                srv = srv.with_replay_dir(dir);
            }
            // 先回地址（客户端可直连），再进入 accept 循环跑到终局。
            // 回执归一：cmd_bind 常给 0.0.0.0:0（全网卡动态端口），其
            // local_addr 对客户端**不可连**（Windows 10049 拒连——L3 真进程
            // 对拍实证）；unspecified → loopback。多网卡/跨机部署档：宿主
            // 应显式给可路由 bind，归 P3 部署面记档。
            let reachable = normalize_unspecified(local);
            let _ = tx_inner.send(Ok(reachable.to_string()));
            srv.run().await.map_err(|e| AllocError {
                status: 500,
                message: format!("对局服务退出：{e}"),
            })?;
            Ok::<(), AllocError>(())
        })
    };

    std::thread::spawn(move || {
        // bind/装配失败回传错误；run 阶段失败已打日志（地址已回执）
        if let Err(e) = make_and_run() {
            let _ = tx_err.send(Err(e));
        }
    });
    rx.recv().map_err(|_| AllocError {
        status: 500,
        message: "对局线程启动即退出".to_string(),
    })?
}

#[cfg(test)]
mod tests;
