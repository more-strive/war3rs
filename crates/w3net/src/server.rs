//! 服务端侧：连接接受 + 20Hz 模拟任务 + 有界下发（`server` 特性，默认开启）
//!
//! 只有这里链接 `w3server`/`w3sim`。客户端（`client` 特性路径）不链接模拟核心。

use std::collections::{BTreeMap, BTreeSet};
use std::io::{Error as IoError, ErrorKind, Result as IoResult};
use std::net::SocketAddr;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;
use std::time::Duration;

use tokio::io::AsyncWriteExt;
use tokio::net::tcp::OwnedWriteHalf;
use tokio::net::{TcpListener, TcpStream};
use tokio::sync::{mpsc, oneshot};

use w3proto::{ClientMsg, Order, PlayerId, ServerMsg, Tick, TICK_RATE_HZ};
use w3server::Match;

use crate::frame::{read_frame, write_frame};
use crate::OUTBOX_DEPTH;

/// 控制通道深度（会话事件 + 命令批）
const CTRL_DEPTH: usize = 256;
/// 对局槽位数（自制单路 3v3）
pub const SLOT_COUNT: usize = 6;

/// 正常运行的模拟步长（毫秒）：20Hz
fn default_tick_ms() -> u64 {
    (1000 / TICK_RATE_HZ.max(1)).max(1) as u64
}

// ---------------------------------------------------------------- 统计

/// 服务端计数器（运维/测试用；全部原子，无锁读）
#[derive(Debug, Default)]
pub struct Stats {
    pub joins: AtomicU64,
    pub leaves: AtomicU64,
    /// 被拒绝的槽位申请（满员）
    pub refused: AtomicU64,
    /// 被拒绝的命令（越权/不合法的 ack_tick/过期 seq/生效期失败）
    pub rejected_cmds: AtomicU64,
    /// 因下行队列满被丢弃的帧（背压信号）
    pub lagged_frames: AtomicU64,
    /// 坏帧/坏负载（超长、垃圾、非 Join 首帧）
    pub bad_frames: AtomicU64,
}

impl Stats {
    pub fn get(&self, v: &AtomicU64) -> u64 {
        v.load(Ordering::Relaxed)
    }
}

// ---------------------------------------------------------------- 会话控制

enum Ctrl {
    Join {
        name: String,
        sink: mpsc::Sender<Vec<u8>>,
        reply: oneshot::Sender<Option<PlayerId>>,
    },
    Leave(PlayerId),
    Cmds {
        player: PlayerId,
        seq: u64,
        ack: Tick,
        orders: Vec<Order>,
    },
}

// ---------------------------------------------------------------- 服务端

/// 已绑定的服务端：先 `bind` 拿端口（测试用 0 端口），再 `run`
pub struct Server {
    listener: TcpListener,
    stats: Arc<Stats>,
    /// 模拟步长（毫秒）。正常运行取 [`TICK_RATE_HZ`] 的倒数；
    /// 集成测试调小它，就能在几秒内跑完一整局而不必真等 55 秒
    tick_ms: u64,
    /// 每次定时器唤醒推进的 tick 数（默认 1 = 实时）。
    ///
    /// 测试快进用：Windows 的定时器粒度约 15.6 ms，光靠把 `tick_ms` 调到 1
    /// 并不能变快；一次唤醒连推 N 个 tick 才能让"跑完一局"落到秒级。
    /// **模拟语义不变**——下发仍逐 tick 做，背压/丢帧/关键帧逻辑照旧。
    burst: u32,
}

impl Server {
    pub async fn bind(addr: &str) -> IoResult<Self> {
        Self::bind_tuned(addr, default_tick_ms(), 1).await
    }

    /// 指定步长与每次唤醒推进的 tick 数（测试/压测用）
    pub async fn bind_tuned(addr: &str, tick_ms: u64, burst: u32) -> IoResult<Self> {
        let listener = TcpListener::bind(addr).await?;
        Ok(Self {
            listener,
            stats: Arc::new(Stats::default()),
            tick_ms: tick_ms.max(1),
            burst: burst.max(1),
        })
    }

    pub fn local_addr(&self) -> IoResult<SocketAddr> {
        self.listener.local_addr()
    }

    pub fn stats(&self) -> Arc<Stats> {
        self.stats.clone()
    }

    /// 接受连接直到出错（测试里 `spawn` + `abort` 收尾）
    pub async fn run(self) -> IoResult<()> {
        let (ctrl_tx, ctrl_rx) = mpsc::channel::<Ctrl>(CTRL_DEPTH);
        let stats = self.stats.clone();
        let tick_ms = self.tick_ms;
        let burst = self.burst;
        let sim = tokio::spawn(async move { sim_loop(ctrl_rx, stats, tick_ms, burst).await });

        loop {
            let (stream, _peer) = match self.listener.accept().await {
                Ok(v) => v,
                Err(e) => {
                    sim.abort();
                    return Err(e);
                }
            };
            let tx = ctrl_tx.clone();
            let st = self.stats.clone();
            // 快进模式下（burst > 1）一次下发可能连出 burst 帧，队列深度要跟得上，
            // 否则每轮都在丢帧——那是快进造成的失真，不是背压该证明的东西
            let depth = (self.burst as usize).max(OUTBOX_DEPTH);
            tokio::spawn(async move {
                if let Err(e) = handle_conn(stream, tx, st, depth).await {
                    // 连接级错误不是服务级错误：坏客户端只死自己
                    let _ = e;
                }
            });
        }
    }
}

/// 阻塞式入口（CLI 用）：内部建 runtime
pub fn run_blocking(addr: &str) -> IoResult<()> {
    let rt = tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()?;
    rt.block_on(async {
        let srv = Server::bind(addr).await?;
        println!(
            "监听     : {}（{}Hz，{} 槽位）",
            srv.local_addr()?,
            TICK_RATE_HZ,
            SLOT_COUNT
        );
        srv.run().await
    })
}

/// 模拟任务：固定步长推进 + 会话/命令交接 + 有界下发
async fn sim_loop(mut ctrl: mpsc::Receiver<Ctrl>, stats: Arc<Stats>, tick_ms: u64, burst: u32) {
    let mut m = Match::new_3v3();
    let mut free: BTreeSet<PlayerId> = (0..SLOT_COUNT as PlayerId).collect();
    let mut sinks: BTreeMap<PlayerId, mpsc::Sender<Vec<u8>>> = BTreeMap::new();
    // 送不出去的终局消息（客户端队列满），逐 tick 重试直到送达
    let mut pending_over: BTreeMap<PlayerId, u8> = BTreeMap::new();
    let tick_ms = tick_ms.max(1);
    let mut interval = tokio::time::interval(Duration::from_millis(tick_ms));
    interval.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Delay);

    loop {
        interval.tick().await;

        // —— 收集本 tick 窗口内的全部控制消息（非阻塞；到点即封口）——
        let mut cmds: Vec<(PlayerId, u64, Vec<Order>)> = Vec::new();
        loop {
            match ctrl.try_recv() {
                Ok(Ctrl::Join { name, sink, reply }) => {
                    // 槽位按 id 升序分配（确定性），发完 Welcome 才进 sinks
                    let Some(p) = free.iter().next().copied() else {
                        stats.refused.fetch_add(1, Ordering::Relaxed);
                        println!("拒绝加入：{name}（满员）");
                        let _ = reply.send(None);
                        continue;
                    };
                    free.remove(&p);
                    m.reset_outbox(p);
                    sinks.insert(p, sink);
                    stats.joins.fetch_add(1, Ordering::Relaxed);
                    println!("加入：{name} → 槽位 {p}");
                    let _ = reply.send(Some(p));
                }
                Ok(Ctrl::Leave(p)) => {
                    sinks.remove(&p);
                    pending_over.remove(&p);
                    m.drain(p); // 丢弃该玩家积压，避免重连者继承旧包
                    free.insert(p);
                    stats.leaves.fetch_add(1, Ordering::Relaxed);
                }
                Ok(Ctrl::Cmds {
                    player,
                    seq,
                    ack,
                    orders,
                }) => {
                    // ack 来自"未来"= 坏客户端；越权/过期 seq 由 Match 拒
                    if ack > m.world().tick {
                        stats.rejected_cmds.fetch_add(1, Ordering::Relaxed);
                        continue;
                    }
                    cmds.push((player, seq, orders));
                }
                Err(mpsc::error::TryRecvError::Empty) => break,
                Err(mpsc::error::TryRecvError::Disconnected) => return,
            }
        }

        // —— 定序应用：seq 由本层按连接自增，排序与"到达顺序"的脱钩在 Match 内部生效 ——
        for (p, seq, orders) in &cmds {
            let sim_orders: Vec<w3server::SimOrder> =
                orders.iter().map(w3server::order_from_wire).collect();
            let rejects = m.submit_seq(*p, *seq, &sim_orders);
            if !rejects.is_empty() {
                stats
                    .rejected_cmds
                    .fetch_add(rejects.len() as u64, Ordering::Relaxed);
            }
        }

        // 一次唤醒推进 burst 个 tick（正常 = 1）。下发仍逐 tick 做：
        // 背压、丢帧、关键帧自愈的路径与实时完全一致，只是时钟被快进了
        for _ in 0..burst {
            m.tick();
            // 生效期拒绝（目标已死/越界）也计入拒绝数：命令合法不等于能执行
            let late = m.take_apply_errors().len() as u64;
            if late > 0 {
                stats.rejected_cmds.fetch_add(late, Ordering::Relaxed);
            }
            deliver(&mut m, &sinks, &mut pending_over, &stats);
        }
    }
}

/// 把一个 tick 的下行消息推给各连接：`try_send`，满了丢帧，绝不 await
fn deliver(
    m: &mut Match,
    sinks: &BTreeMap<PlayerId, mpsc::Sender<Vec<u8>>>,
    pending_over: &mut BTreeMap<PlayerId, u8>,
    stats: &Stats,
) {
    for (player, sink) in sinks {
        // GameOver 丢不得：上一轮没送出去的，先补
        if let Some(winner) = pending_over.get(player).copied() {
            if sink
                .try_send(ServerMsg::GameOver { winner }.encode())
                .is_ok()
            {
                pending_over.remove(player);
            }
        }
        for msg in m.drain(*player) {
            let over = match msg {
                ServerMsg::GameOver { winner } => Some(winner),
                _ => None,
            };
            if sink.try_send(msg.encode()).is_err() {
                stats.lagged_frames.fetch_add(1, Ordering::Relaxed);
                // 丢帧即失同步：让模拟端下一帧改发全量关键帧自愈
                m.mark_needs_keyframe(*player);
                if let Some(w) = over {
                    pending_over.insert(*player, w);
                }
            }
        }
    }
}

/// 单连接：首帧必须 Join → 申请槽位 → 读循环 + 写任务
async fn handle_conn(
    stream: TcpStream,
    ctrl: mpsc::Sender<Ctrl>,
    stats: Arc<Stats>,
    sink_depth: usize,
) -> IoResult<()> {
    stream.set_nodelay(true)?;
    let (mut rd, wr) = stream.into_split();
    let mut buf = Vec::new();

    // 首帧：Join（其余一律视为协议违规）
    let n = match read_frame(&mut rd, &mut buf).await {
        Ok(n) => n,
        Err(e) => {
            stats.bad_frames.fetch_add(1, Ordering::Relaxed);
            return Err(e);
        }
    };
    let name = match ClientMsg::decode(&buf[..n]) {
        Ok(ClientMsg::Join { name }) => name,
        Ok(_) => {
            stats.bad_frames.fetch_add(1, Ordering::Relaxed);
            return Err(IoError::new(ErrorKind::InvalidData, "首帧必须是 Join"));
        }
        Err(e) => {
            stats.bad_frames.fetch_add(1, Ordering::Relaxed);
            return Err(IoError::new(ErrorKind::InvalidData, e.to_string()));
        }
    };

    let (sink_tx, mut sink_rx) = mpsc::channel::<Vec<u8>>(sink_depth.max(1));
    let (reply_tx, reply_rx) = oneshot::channel();
    if ctrl
        .send(Ctrl::Join {
            name,
            sink: sink_tx,
            reply: reply_tx,
        })
        .await
        .is_err()
    {
        return Ok(());
    }
    let Some(player) = reply_rx.await.unwrap_or(None) else {
        // 满员：直接关连接（不占槽位、不占队列）
        return Ok(());
    };

    let writer: tokio::task::JoinHandle<()> = tokio::spawn(async move {
        let mut wr: OwnedWriteHalf = wr;
        while let Some(frame) = sink_rx.recv().await {
            if write_frame(&mut wr, &frame).await.is_err() {
                break;
            }
        }
        let _ = wr.shutdown().await;
    });

    // 读循环：命令批转交模拟任务；坏负载只影响本连接
    let mut seq = 0u64;
    let mut close_reason: Option<IoError> = None;
    loop {
        let n = match read_frame(&mut rd, &mut buf).await {
            Ok(n) => n,
            Err(e) => {
                close_reason = Some(e);
                break;
            }
        };
        match ClientMsg::decode(&buf[..n]) {
            Ok(ClientMsg::Commands { ack_tick, orders }) => {
                seq += 1;
                let sent = ctrl
                    .send(Ctrl::Cmds {
                        player,
                        seq,
                        ack: ack_tick,
                        orders,
                    })
                    .await;
                if sent.is_err() {
                    break;
                }
            }
            Ok(ClientMsg::Join { .. }) => {
                stats.bad_frames.fetch_add(1, Ordering::Relaxed); // 重复 Join：忽略
            }
            Err(_) => {
                stats.bad_frames.fetch_add(1, Ordering::Relaxed);
            }
        }
    }

    let _ = ctrl.send(Ctrl::Leave(player)).await;
    writer.abort();
    match close_reason {
        // 正常断开（对端关闭/坏帧）不算服务错误
        None => Ok(()),
        Some(e) if e.kind() == ErrorKind::UnexpectedEof => Ok(()),
        Some(e) if e.kind() == ErrorKind::InvalidData => Ok(()),
        Some(e) => Err(e),
    }
}
