//! 网络桥：tokio 在后台线程，调用方（窗口 / 测试 / 无头循环）在任意线程。
//!
//! 线程体做五件事：握手、把积压下行帧搬给消费侧、把消费侧攒的命令按
//! 最新 ack 打包发出、**掉线后按名重连**（4.1：同名认座 + 退避重试 +
//! 断线期命令补发，服务端半边 52 刀已备——`reset_outbox` 重发 Welcome
//! 并强制关键帧，视图随之自愈）、空闲时让出（忙等会饿死 current_thread
//! runtime）。消费侧 drop [`NetBridge`]（两条通道关闭）后线程自行退出
//! 并断开连接；重连次数用尽（[`ReconnectPolicy::max_attempts`]）同样退出
//! ——消费侧表现为 `frames` 通道断开。

use std::collections::VecDeque;
use std::io;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{Receiver, Sender};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use w3proto::{EntityId, Order, PlayerId, ServerMsg};

use crate::latency::{LatencyLog, LatencyReport};

/// 握手拿到的会话参数（服务器分配，客户端只读）。
/// `spectator` 显式标记观察位；玩家在选人/阵亡阶段也可能 `hero = None`。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SessionMeta {
    pub player: u8,
    pub hero: Option<EntityId>,
    pub tick_rate: u32,
    pub map_hash: u64,
    pub spectator: bool,
}

/// 链路状态（4.1 会话 UX 的观测面）：桥线程写，消费侧 [`NetBridge::link_status`] 读。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LinkStatus {
    /// 首次握手进行中（[`NetBridge::connect`] 返回前）
    Connecting,
    /// 连接健康。`player` 是**当前**连接的座位——重连认座后以此为准，
    /// [`NetBridge::meta`] 只是首次握手的快照
    Online { player: PlayerId },
    /// 掉线重连中（`attempt` 从 1 起）
    Reconnecting { attempt: u32 },
    /// 重连次数用尽，桥线程已退出（`frames` 通道随之关闭）
    Abandoned,
}

/// 重连退避策略（4.1）。纯客户端本地行为——墙钟只决定"隔多久再试"，
/// 不触碰任何模拟路径（§5.5 约束的是模拟；客户端侧墙钟只进 UX）。
#[derive(Debug, Clone)]
pub struct ReconnectPolicy {
    /// 首次重连前等待
    pub initial: Duration,
    /// 每次失败的放大倍率（2 = 指数退避；0/1 视为不放大）
    pub factor: u32,
    /// 单次等待上限（顶格后不再放大）
    pub cap: Duration,
    /// 重连次数上限；`None` = 无限。默认无限的依据：座位按名保留到
    /// 对局终局（52 刀），人挂着的客户端回来就是原座——与 DotA 掌机
    /// 时代"掉线方重连进原局"的 UX 同构。代价：消费侧已 drop 桥且
    /// 服务器永不回来时线程会一直退避重试，无人值守场景请给上限。
    pub max_attempts: Option<u32>,
}

impl Default for ReconnectPolicy {
    fn default() -> Self {
        Self {
            initial: Duration::from_millis(250),
            factor: 2,
            cap: Duration::from_secs(4),
            max_attempts: None,
        }
    }
}

impl ReconnectPolicy {
    /// 第 `attempt` 次重连（1 起）前等多久：`initial × factor^(n-1)`，顶到
    /// cap 为止。全程饱和运算——离谱的策略参数不许 panic（宁可退避到
    /// 一个巨大但有限的值），factor 0/1 按不放大处理（0 会打成零间隔
    /// 热重试，那是对服务器的自残）。
    fn delay_at(&self, attempt: u32) -> Duration {
        let factor = u128::from(self.factor.max(1));
        let raw = self
            .initial
            .as_millis()
            .saturating_mul(factor.saturating_pow(attempt.saturating_sub(1)));
        let capped = raw.min(self.cap.as_millis());
        Duration::from_millis(u64::try_from(capped).unwrap_or(u64::MAX))
    }
}

/// 一条已握手的客户端连接：下行帧 / 上行命令两条通道 + 会话参数。
///
/// 消费侧从 `frames` 收 [`ServerMsg`]（首条恒为 Welcome，喂给
/// `ClientView::apply` 即得初始世界）；往 `orders` 投 `Vec<Order>`，
/// 桥线程按它自己跟踪的最新帧 tick 作为 ack 发出。掉线后自动重连，
/// 每次重连成功都会再发一条 Welcome（服务器认座 + 强制关键帧）。
pub struct NetBridge {
    pub meta: SessionMeta,
    pub frames: Receiver<ServerMsg>,
    pub orders: Sender<Vec<Order>>,
    /// 命令延迟账本（net_thread 写、消费侧读报告；观察位恒零样本）
    latency: Arc<Mutex<LatencyLog>>,
    /// 链路状态（net_thread 写、消费侧 [`NetBridge::link_status`] 读）
    link: Arc<Mutex<LinkStatus>>,
    /// 模拟掉线的测试/演示缝（[`NetBridge::kill_link`]）
    kill: Arc<AtomicBool>,
}

impl NetBridge {
    /// 连接并握手（阻塞至 Welcome 或失败），占玩家槽。掉线自动重连（默认策略）
    pub fn connect(addr: &str, name: &str) -> io::Result<Self> {
        Self::spawn(addr, name, false, ReconnectPolicy::default())
    }

    /// 以观察位连接：全量无迷雾视图、不占玩家槽、命令一律 NotInMatch。
    /// 观察位同名重连同座认回（52 刀），掉线自动重连与玩家位同一条路
    pub fn connect_spectate(addr: &str, name: &str) -> io::Result<Self> {
        Self::spawn(addr, name, true, ReconnectPolicy::default())
    }

    /// 全参数形态：测试/演示用（快退避、有上限的放弃口径都从这里给）
    pub fn connect_with_policy(
        addr: &str,
        name: &str,
        spectator: bool,
        policy: ReconnectPolicy,
    ) -> io::Result<Self> {
        Self::spawn(addr, name, spectator, policy)
    }

    fn spawn(addr: &str, name: &str, spectator: bool, policy: ReconnectPolicy) -> io::Result<Self> {
        let (frame_tx, frame_rx) = std::sync::mpsc::channel::<ServerMsg>();
        let (order_tx, order_rx) = std::sync::mpsc::channel::<Vec<Order>>();
        // meta 通道三态：Ok(meta)＝握手成功 / Err(原因)＝失败 / 断开＝线程未起来
        let (meta_tx, meta_rx) = std::sync::mpsc::channel::<io::Result<SessionMeta>>();
        let latency = Arc::new(Mutex::new(LatencyLog::default()));
        let link = Arc::new(Mutex::new(LinkStatus::Connecting));
        let kill = Arc::new(AtomicBool::new(false));
        let (addr, name) = (addr.to_string(), name.to_string());
        let thread_latency = Arc::clone(&latency);
        let thread_link = Arc::clone(&link);
        let thread_kill = Arc::clone(&kill);
        std::thread::Builder::new()
            .name("w3game-net".into())
            .spawn(move || {
                net_thread(
                    addr,
                    name,
                    spectator,
                    policy,
                    Pipes {
                        meta_tx,
                        frame_tx,
                        order_rx,
                        latency: thread_latency,
                        link: thread_link,
                        kill: thread_kill,
                    },
                );
            })?;
        let meta = meta_rx
            .recv()
            .map_err(|_| io::Error::new(io::ErrorKind::BrokenPipe, "网络线程未启动"))??;
        Ok(NetBridge {
            meta,
            frames: frame_rx,
            orders: order_tx,
            latency,
            link,
            kill,
        })
    }

    /// 命令延迟汇总（点击→首个可能生效帧到达，M5 DoD「≤150ms」取值面；
    /// 观察位/未发包 = count 0）
    pub fn latency_report(&self) -> LatencyReport {
        self.latency.lock().map(|l| l.report()).unwrap_or_default()
    }

    /// 链路状态快照（4.1 会话 UX）：窗口/无头侧据此显示"重连中（第 N 次）"
    pub fn link_status(&self) -> LinkStatus {
        self.link
            .lock()
            .map(|s| *s)
            .unwrap_or(LinkStatus::Abandoned)
    }

    /// 链路状态读取闭包（HUD 探针用）：拿走一份共享句柄，任意线程可轮询
    /// ——窗口层（w3render）不认识 w3game 类型，宿主壳用它桥接两边
    pub fn link_status_fn(&self) -> impl Fn() -> LinkStatus + Send + Sync + 'static {
        let link = Arc::clone(&self.link);
        move || link.lock().map(|s| *s).unwrap_or(LinkStatus::Abandoned)
    }

    /// 模拟一次网络中断（测试/演示缝）：桥线程下一拍丢弃当前连接、
    /// 走与真实掉线完全相同的重连流程。真实断线不需要它——读侧死亡
    /// （`w3net::Client::is_open` 翻 false）与写侧失败自然触发同一条路。
    pub fn kill_link(&self) {
        self.kill.store(true, Ordering::Relaxed);
    }
}

/// 桥线程持有的全部通道与共享句柄（spawn 侧构造、线程内只读引用）
struct Pipes {
    meta_tx: Sender<io::Result<SessionMeta>>,
    frame_tx: Sender<ServerMsg>,
    order_rx: Receiver<Vec<Order>>,
    latency: Arc<Mutex<LatencyLog>>,
    link: Arc<Mutex<LinkStatus>>,
    kill: Arc<AtomicBool>,
}

fn set_status(link: &Mutex<LinkStatus>, s: LinkStatus) {
    if let Ok(mut cur) = link.lock() {
        *cur = s;
    }
}

/// 连接 + 握手（首条 Welcome 由调用侧转发），玩家与观察位共用。
/// 玩家位带一次性令牌（4.1 鉴权）：桥实例生成、重连同令牌——掉线
/// 期间同名冒名者拿不到原座；观察位无对抗性不设令牌
async fn join(
    addr: &str,
    name: &str,
    spectator: bool,
    token: [u8; 16],
) -> io::Result<w3net::Client> {
    if spectator {
        w3net::Client::connect_spectate(addr, name).await
    } else {
        w3net::Client::connect_with_token(addr, name, token).await
    }
}

/// 客户端侧一次性令牌（4.1）：墙钟 + 进程号熵喂 splitmix64 风格字节流。
/// 客户端 UX 代码非模拟路径——墙钟在此合法（§5.5 约束的是模拟）
fn fresh_token() -> [u8; 16] {
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos() as u64)
        .unwrap_or(0);
    let mut s = nanos ^ (std::process::id() as u64).rotate_left(32) ^ 0x9E37_79B9_7F4A_7C15;
    let mut out = [0u8; 16];
    for b in out.iter_mut() {
        s = s
            .wrapping_mul(0x2545_F491_4F6C_DD1D)
            .wrapping_add(0x9E37_79B9_7F4A_7C15);
        *b = (s >> 33) as u8;
    }
    out
}

/// Client 字段 → 线格式 Welcome。初连与每次重连都给消费侧发一份：
/// 重连后服务器强制关键帧、视图随之重建（Welcome 本身不动世界状态）
fn welcome_of(c: &w3net::Client) -> ServerMsg {
    ServerMsg::Welcome {
        player: c.player,
        tick_rate: c.tick_rate,
        hero: c.hero,
        spectator: c.spectator,
        map_hash: c.map_hash,
    }
}

fn net_thread(addr: String, name: String, spectator: bool, policy: ReconnectPolicy, p: Pipes) {
    let rt = match tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
    {
        Ok(rt) => rt,
        Err(e) => {
            let _ = p.meta_tx.send(Err(io::Error::other(format!(
                "无法创建 tokio runtime: {e}"
            ))));
            return;
        }
    };
    rt.block_on(async move {
        // —— 首连：失败即整体失败（"先起服务器"是调用侧的事，不重试）——
        // 桥实例一次性令牌：初连与每次重连同令牌（4.1 鉴权的客户端半边）
        let token = fresh_token();
        let mut c = match join(&addr, &name, spectator, token).await {
            Ok(c) => c,
            Err(e) => {
                let _ = p.meta_tx.send(Err(io::Error::new(
                    e.kind(),
                    format!("连接 {addr} 失败: {e}（先起服务器）"),
                )));
                return;
            }
        };
        // 握手成功即 Online（不等进泵循环——connect 返回时消费侧就该
        // 能读到 Online，状态翻转与 meta 到达之间存在竞态窗口）
        let expected_map = c.map_hash;
        set_status(&p.link, LinkStatus::Online { player: c.player });
        let _ = p.meta_tx.send(Ok(SessionMeta {
            player: c.player,
            hero: (!c.spectator && c.hero != 0).then_some(c.hero),
            tick_rate: c.tick_rate,
            map_hash: c.map_hash,
            spectator: c.spectator,
        }));
        // Welcome 既是给渲染层的会话参数，也是 ClientView 的初始化
        if p.frame_tx.send(welcome_of(&c)).is_err() {
            return;
        }
        let mut ack = 0u32;
        // 断线在途没发出去的命令批：重连成功后先于新命令补发（4.1）
        let mut stash: VecDeque<Vec<Order>> = VecDeque::new();
        'session: loop {
            set_status(&p.link, LinkStatus::Online { player: c.player });
            loop {
                // 测试/演示缝：模拟掉线（真实掉线走下面两条自然发现路径）
                if p.kill.swap(false, Ordering::Relaxed) {
                    break;
                }
                let mut idle = true;
                // 收：把积压帧全吃掉（消费侧只关心最新状态）；帧号推进即结算
                // 挂起的延迟样本（账本被消费侧短暂锁住时跳过本帧结算，下帧补）
                while let Some(msg) = c.try_recv() {
                    idle = false;
                    match &msg {
                        ServerMsg::Snapshot(s) => {
                            ack = s.tick;
                            if let Ok(mut l) = p.latency.lock() {
                                l.note_frame(s.tick);
                            }
                        }
                        ServerMsg::Delta(d) => {
                            ack = d.tick;
                            if let Ok(mut l) = p.latency.lock() {
                                l.note_frame(d.tick);
                            }
                        }
                        _ => {}
                    }
                    if p.frame_tx.send(msg).is_err() {
                        return; // 消费侧关了
                    }
                }
                // 读侧死亡：连接没了（对端消失/网络断）——与 kill 同一条恢复路
                if !c.is_open() {
                    break;
                }
                // 发：断线期攒下的命令先冲（先进先出），再吃新命令。
                // 发送失败 = 写侧死亡——压回 stash 转重连，一条不丢
                let mut broken = false;
                while let Some(batch) = stash.pop_front() {
                    if c.send_orders(ack, &batch).await.is_err() {
                        stash.push_front(batch);
                        broken = true;
                        break;
                    }
                    if let Ok(mut l) = p.latency.lock() {
                        l.note_send(ack);
                    }
                    idle = false;
                }
                while !broken {
                    match p.order_rx.try_recv() {
                        Ok(orders) => {
                            if c.send_orders(ack, &orders).await.is_err() {
                                stash.push_back(orders); // 在途失败：重连后补发
                                broken = true;
                                break;
                            }
                            if let Ok(mut l) = p.latency.lock() {
                                l.note_send(ack);
                            }
                            idle = false;
                        }
                        Err(std::sync::mpsc::TryRecvError::Empty) => break,
                        // 消费侧 drop 了桥：同 frame_tx.send 失败一个语义
                        Err(std::sync::mpsc::TryRecvError::Disconnected) => return,
                    }
                }
                if broken {
                    break;
                }
                // 必须让出：忙等会把 current_thread runtime 饿死（这里踩过）
                if idle {
                    tokio::time::sleep(Duration::from_millis(3)).await;
                }
            }
            // 连接已死（kill / 读死 / 写死）：主动关掉让服务器走 Leave——
            // 座位按名保留，重连认回的另一半在服务端（52 刀）
            drop(c);
            let mut attempt = 0u32;
            loop {
                attempt += 1;
                if policy.max_attempts.is_some_and(|m| attempt > m) {
                    set_status(&p.link, LinkStatus::Abandoned);
                    println!("重连放弃 : {addr}（已试 {} 次）", attempt - 1);
                    return;
                }
                let delay = policy.delay_at(attempt);
                set_status(&p.link, LinkStatus::Reconnecting { attempt });
                println!(
                    "掉线     : {}ms 后第 {attempt} 次重连（{addr}）",
                    delay.as_millis()
                );
                tokio::time::sleep(delay).await;
                match join(&addr, &name, spectator, token).await {
                    Ok(back) => {
                        if back.map_hash != expected_map {
                            set_status(&p.link, LinkStatus::Abandoned);
                            println!("重连停止 : 服务器地图已变更，请使用对应地图重新连接");
                            return;
                        }
                        c = back;
                        // ack 归零：对端可能已重启（世界 tick 从头走），旧 ack 会
                        // 成"来自未来"被拒；重连首帧是关键帧，到达即重建
                        ack = 0;
                        if p.frame_tx.send(welcome_of(&c)).is_err() {
                            return; // 消费侧关了
                        }
                        println!("重连成功 : 座位 {} 认回（第 {attempt} 次）", c.player);
                        continue 'session;
                    }
                    Err(_) => continue, // 退避后再试
                }
            }
        }
    });
}

#[cfg(test)]
mod tests;
