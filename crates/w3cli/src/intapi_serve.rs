//! 4.5 P1-d2b：平台内网面 CLI（`w3cli intapi`，feature `intapi`）。
//!
//! 把 P1-a/b/c/d1/d2a 的零件装成 gs 进程形态：
//! `POST /sessions`（lobby 分配）→ `host::spawn_session` 起一场真实对局
//! （真图脚本组装 / builtin 3v3）→ 名册定槽进房（P1-d2a）→ 终局战报/
//! 进房窗缺席经 `Reporter` 回 lobby（P1-c）。另供 `/health`、`/join`
//! （房间令牌本地验签）。
//!
//! 密钥与地址全部走旗（部署时由编排下发）：`--room-key` 房间令牌 HS256
//! 密钥（hex）、`--internal-key` 内网调用 HMAC 密钥（hex）——缺省空串只
//! 为本地演示，生产必须给值（打印警告）。

use std::net::SocketAddr;
use std::path::{Path, PathBuf};

use w3net::intapi::host::{spawn_session, HostConfig};
use w3net::intapi::{AllocError, AllocRequest, IntApi};

/// CLI 参数（旗面见 `Command::Intapi`）
pub struct IntapiCli {
    pub addr: SocketAddr,
    pub game: Option<PathBuf>,
    pub map: Option<PathBuf>,
    /// 真图局是否跑英雄进场链 + AI（与 serve --map 同口径，缺省 true）
    pub heroes: bool,
    pub tick_ms: u64,
    pub burst: u32,
    /// lobby 内网面（战报/缺席上报目标；缺省只打日志不上报）
    pub lobby: Option<String>,
    /// gs 身份（心跳载荷；`None` 或无 lobby = 不发心跳——纯本地局）
    pub gs_id: Option<String>,
    pub room_key: Vec<u8>,
    pub internal_key: Vec<u8>,
    pub replay_dir: Option<PathBuf>,
    /// 绑定成功后回传实际地址（集成测试用；CLI 为 None）
    pub on_bound: Option<std::sync::mpsc::Sender<SocketAddr>>,
}

fn hex_decode(s: &str) -> Result<Vec<u8>, String> {
    let s: String = s.chars().filter(|c| !c.is_whitespace()).collect();
    if !s.len().is_multiple_of(2) {
        return Err("hex 长度须为偶数".to_string());
    }
    let mut out = Vec::with_capacity(s.len() / 2);
    for i in (0..s.len()).step_by(2) {
        let b = u8::from_str_radix(&s[i..i + 2], 16).map_err(|e| format!("hex 解析失败：{e}"))?;
        out.push(b);
    }
    Ok(out)
}

pub fn parse_hex_key(s: &str) -> Result<Vec<u8>, String> {
    hex_decode(s)
}

/// 阻塞主循环：起内网面直到进程退出。每次 `/sessions` 分配 = 一场对局
/// 平台局组装（196 刀与 CLI serve 同构）：heroes=false（缺省）走**裸组装**
/// ——不注入 `-ap`，模式选择交给真人聊天（173/176/185 链闭环）；heroes=true
/// 维持诊断链（注入 + 英雄进场 + AI）
fn assemble(
    map: &Path,
    game: &Path,
    heroes: bool,
) -> Result<Option<(w3server::Match, crate::serve::ScriptedServeInfo)>, String> {
    if heroes {
        crate::serve::scripted_match_opts(map, game, true)
    } else {
        crate::serve::scripted_match_raw(map, game)
    }
}

pub fn run(cfg: IntapiCli) -> Result<(), String> {
    let game_dir = cfg.game.clone().unwrap_or_else(|| {
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../testdata/WarcraftIIIFrozenThrone")
    });

    // 真图工厂预检（一次）：装载链错误在启动时暴露，而不是首局分配时 panic
    if let Some(map) = &cfg.map {
        match assemble(map, &game_dir, cfg.heroes) {
            Ok(Some(_)) => {}
            Ok(None) => return Err(format!("地图不存在：{}", map.display())),
            Err(e) => return Err(format!("脚本对局预检失败：{e}")),
        }
    }

    let host_cfg = HostConfig {
        cmd_bind: "0.0.0.0:0".to_string(),
        tick_ms: cfg.tick_ms,
        burst: cfg.burst,
        lobby_base: cfg.lobby.clone(),
        internal_key: cfg.internal_key.clone(),
        replay_dir: cfg.replay_dir.clone(),
        active_sessions: None, // 下面按需装（心跳面开启才有计数）
    };
    // gs 心跳循环（心跳窗）：gs_id + lobby 双全才起——周期常量
    // HEARTBEAT_SECS 单点在 w3net host 面；活跃对局计数 Arc 宿主建一份，
    // 逐分配克隆进 HostConfig（spawn_session 起止守卫读写）
    let sessions = std::sync::Arc::new(std::sync::atomic::AtomicUsize::new(0));
    match (&cfg.lobby, &cfg.gs_id) {
        (Some(base), Some(gs_id)) => {
            let hb_key = cfg.internal_key.clone();
            w3net::intapi::host::spawn_heartbeat_loop(
                base.clone(),
                hb_key,
                gs_id.clone(),
                sessions.clone(),
            );
            println!("gs 心跳    : {base}/internal/heartbeat（每 10s，gs_id={gs_id}）");
        }
        _ => eprintln!("gs 心跳    : 未配置（--lobby/--gs-id 双全才启用）"),
    }
    let host_cfg = HostConfig {
        active_sessions: Some(sessions.clone()),
        ..host_cfg
    };
    let map = cfg.map.clone();
    let game = game_dir.clone();
    let heroes = cfg.heroes;
    let host_cfg = std::sync::Arc::new(host_cfg);
    // AllocHook：每次分配构造一场（真图工厂在模拟线程内装载——w3cli 组装，
    // w3net 不依赖 w3bridge 的边界纪律不变）
    let hook: w3net::intapi::AllocHook = std::sync::Arc::new(move |req: AllocRequest| {
        let make: Box<dyn FnOnce() -> w3server::Match + Send> = match &map {
            Some(m) => {
                let (m, g) = (m.clone(), game.clone());
                Box::new(move || match assemble(&m, &g, heroes) {
                    Ok(Some((mm, _))) => mm,
                    Ok(None) => panic!("地图不存在：{}", m.display()),
                    Err(e) => panic!("脚本对局组装失败：{e}"),
                })
            }
            None => Box::new(w3server::Match::new_3v3),
        };
        let host = (host_cfg.clone()).as_ref().to_host_config();
        spawn_session(req, make, host).map_err(|e: AllocError| AllocError {
            status: e.status,
            message: e.message,
        })
    });

    let api = IntApi::new(hook, cfg.room_key.clone());
    if cfg.room_key.is_empty() || cfg.internal_key.is_empty() {
        eprintln!("警告：--room-key/--internal-key 为空——仅限本地演示，生产必须配置");
    }
    println!("内网分配面: http://{}（/health /sessions /join）", cfg.addr);
    if let Some(l) = &cfg.lobby {
        println!("战报上报  : {l}/internal/...");
    }
    match cfg.on_bound {
        Some(tx) => w3net::intapi::serve_blocking_notify(cfg.addr, api, move |a| {
            let _ = tx.send(a);
        }),
        None => w3net::intapi::serve_blocking(cfg.addr, api),
    }
    .map_err(|e| format!("内网面退出：{e}"))
}

/// HostConfig 需要每次分配给一份（spawn_session 取所有权）——Arc 里只存
/// 不变参数字段，这里逐字段克隆
trait ToHostConfig {
    fn to_host_config(&self) -> HostConfig;
}

impl ToHostConfig for HostConfig {
    fn to_host_config(&self) -> HostConfig {
        HostConfig {
            cmd_bind: self.cmd_bind.clone(),
            tick_ms: self.tick_ms,
            burst: self.burst,
            lobby_base: self.lobby_base.clone(),
            internal_key: self.internal_key.clone(),
            replay_dir: self.replay_dir.clone(),
            active_sessions: self.active_sessions.clone(),
        }
    }
}
