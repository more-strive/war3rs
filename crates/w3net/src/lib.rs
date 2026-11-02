//! w3net —— 传输层（M3）：长度前缀 TCP + 会话 + 20Hz 下发
//!
//! 职责边界：**只搬运 w3proto 的字节，不碰模拟语义**。线格式与传输解耦，
//! 换 QUIC / WebSocket 时本 crate 整个替换，`w3proto` 与 `w3server` 不动。
//!
//! 三条纪律（对应 ARCHITECTURE §5.6）：
//! 1. **玩家 id 由服务器分配**：`ClientMsg` 里根本没有玩家字段，客户端无法自称是别人；
//! 2. **慢客户端不反压模拟线程**：每连接有界队列 + `try_send`，满了就丢这一帧
//!    （全量快照自包含，丢旧不破坏一致性），丢帧数计入 [`Stats`]；
//! 3. **命令带 seq 交给对局层，由对局层在 tick 边界按 (player, seq) 统一应用**：
//!    网络乱序不影响模拟，两个服务器实例收到同批命令的不同排列不会分叉。
//!    seq 由服务器按连接自增（`ClientMsg` 里没有这个字段，客户端伪造不了），
//!    乱序/重复的 seq 由 `Match::submit_seq` 当场拒绝——定序契约不在传输层，
//!    换传输时不需要重新实现一遍。
//!
//! 线程模型：一个模拟任务（固定 20Hz）+ 每连接两个 I/O 任务（读/写），
//! 之间只通过有界 channel 交接——模拟线程从不 await 网络。

use std::collections::{BTreeMap, BTreeSet};
use std::io::{Error as IoError, ErrorKind, Result as IoResult};
use std::net::SocketAddr;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;
use std::time::Duration;

use tokio::io::{AsyncRead, AsyncReadExt, AsyncWrite, AsyncWriteExt};
use tokio::net::tcp::OwnedWriteHalf;
use tokio::net::{TcpListener, TcpStream};
use tokio::sync::{mpsc, oneshot};

use w3proto::{ClientMsg, Order, PlayerId, ServerMsg, Tick, TICK_RATE_HZ};
use w3server::Match;

/// 单帧上限（命令批 64 条 × 9 B ≪ 64 KiB；超限即视为攻击/坏客户端）
pub const MAX_FRAME: usize = 64 * 1024;
/// 每连接下行队列深度（帧）。满即丢帧，模拟线程绝不等待
pub const OUTBOX_DEPTH: usize = 8;
/// 控制通道深度（会话事件 + 命令批）
const CTRL_DEPTH: usize = 256;
/// 对局槽位数（自制单路 3v3）
pub const SLOT_COUNT: usize = 6;

// ---------------------------------------------------------------- 帧

/// 读一帧：`[u32 LE 长度][负载]`。长度 0 或超 [`MAX_FRAME`] 一律拒绝——
/// 这条路面对的是不可信输入，绝不为对方声明的长度分配内存
pub async fn read_frame<R: AsyncRead + Unpin>(r: &mut R, buf: &mut Vec<u8>) -> IoResult<usize> {
    let mut len = [0u8; 4];
    r.read_exact(&mut len).await?;
    let n = u32::from_le_bytes(len) as usize;
    if n == 0 || n > MAX_FRAME {
        return Err(IoError::new(
            ErrorKind::InvalidData,
            format!("帧长非法：{n}（上限 {MAX_FRAME}）"),
        ));
    }
    buf.clear();
    buf.resize(n, 0);
    r.read_exact(buf).await?;
    Ok(n)
}

/// 写一帧
pub async fn write_frame<W: AsyncWrite + Unpin>(w: &mut W, payload: &[u8]) -> IoResult<()> {
    if payload.is_empty() || payload.len() > MAX_FRAME {
        return Err(IoError::new(
            ErrorKind::InvalidData,
            format!("帧长非法：{}", payload.len()),
        ));
    }
    let mut head = (payload.len() as u32).to_le_bytes().to_vec();
    head.extend_from_slice(payload);
    w.write_all(&head).await
}

// ---------------------------------------------------------------- 统计

/// 服务端计数器（运维/测试用；全部原子，无锁读）
#[derive(Debug, Default)]
pub struct Stats {
    pub joins: AtomicU64,
    pub leaves: AtomicU64,
    /// 被拒绝的槽位申请（满员）
    pub refused: AtomicU64,
    /// 被拒绝的命令（越权/不合法的 ack_tick）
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
}

impl Server {
    pub async fn bind(addr: &str) -> IoResult<Self> {
        let listener = TcpListener::bind(addr).await?;
        Ok(Self {
            listener,
            stats: Arc::new(Stats::default()),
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
        let sim = tokio::spawn(async move { sim_loop(ctrl_rx, stats).await });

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
            tokio::spawn(async move {
                if let Err(e) = handle_conn(stream, tx, st).await {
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
        println!("监听     : {}（{}Hz，{} 槽位）", srv.local_addr()?, TICK_RATE_HZ, SLOT_COUNT);
        srv.run().await
    })
}

/// 模拟任务：固定步长推进 + 会话/命令交接 + 有界下发
async fn sim_loop(mut ctrl: mpsc::Receiver<Ctrl>, stats: Arc<Stats>) {
    let mut m = Match::new_3v3();
    let mut free: BTreeSet<PlayerId> = (0..SLOT_COUNT as PlayerId).collect();
    let mut sinks: BTreeMap<PlayerId, mpsc::Sender<Vec<u8>>> = BTreeMap::new();
    // 送不出去的终局消息（客户端队列满），逐 tick 重试直到送达
    let mut pending_over: BTreeMap<PlayerId, u8> = BTreeMap::new();
    let tick_ms = (1000 / TICK_RATE_HZ.max(1)).max(1) as u64;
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
                        println!("拒绝加入：{}（满员）", name);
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
                    // ack 来自"未来"= 坏客户端；越权由 Match::submit 拒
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

        m.tick();
        // 生效期拒绝（目标已死/越界）也计入拒绝数：命令合法不等于能执行
        let late = m.take_apply_errors().len() as u64;
        if late > 0 {
            stats.rejected_cmds.fetch_add(late, Ordering::Relaxed);
        }

        // —— 下发：try_send，满了丢帧，绝不 await ——
        for (player, sink) in &sinks {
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
}

/// 单连接：首帧必须 Join → 申请槽位 → 读循环 + 写任务
async fn handle_conn(
    stream: TcpStream,
    ctrl: mpsc::Sender<Ctrl>,
    stats: Arc<Stats>,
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

    let (sink_tx, mut sink_rx) = mpsc::channel::<Vec<u8>>(OUTBOX_DEPTH);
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

// ---------------------------------------------------------------- 客户端（测试/未来 Bevy 客户端的起点）

/// 已加入对局的客户端句柄：后台任务读帧、解码、入队
pub struct Client {
    pub player: PlayerId,
    pub tick_rate: u32,
    rx: mpsc::Receiver<ServerMsg>,
    tx: mpsc::Sender<Vec<u8>>,
}

impl Client {
    /// 连接并完成 Join 握手（首帧必须是 Welcome）
    pub async fn connect(addr: &str, name: &str) -> IoResult<Self> {
        let stream = TcpStream::connect(addr).await?;
        stream.set_nodelay(true)?;
        let (mut rd, mut wr) = stream.into_split();

        let join = ClientMsg::Join {
            name: name.to_string(),
        };
        write_frame(&mut wr, &join.encode()).await?;

        let mut buf = Vec::new();
        let n = read_frame(&mut rd, &mut buf).await?;
        let (player, tick_rate) = match ServerMsg::decode(&buf[..n]) {
            Ok(ServerMsg::Welcome { player, tick_rate }) => (player, tick_rate),
            other => {
                return Err(IoError::new(
                    ErrorKind::InvalidData,
                    format!("握手失败：{other:?}"),
                ))
            }
        };

        let (out_tx, mut out_rx) = mpsc::channel::<Vec<u8>>(OUTBOX_DEPTH);
        tokio::spawn(async move {
            while let Some(frame) = out_rx.recv().await {
                if write_frame(&mut wr, &frame).await.is_err() {
                    break;
                }
            }
        });

        let (msg_tx, msg_rx) = mpsc::channel::<ServerMsg>(256);
        tokio::spawn(async move {
            let mut buf = Vec::new();
            loop {
                let n = match read_frame(&mut rd, &mut buf).await {
                    Ok(n) => n,
                    Err(_) => break,
                };
                match ServerMsg::decode(&buf[..n]) {
                    Ok(msg) => {
                        if msg_tx.send(msg).await.is_err() {
                            break;
                        }
                    }
                    Err(_) => break,
                }
            }
        });

        Ok(Self {
            player,
            tick_rate,
            rx: msg_rx,
            tx: out_tx,
        })
    }

    /// 取下一条下行消息（服务端断开时返回 None）
    pub async fn recv(&mut self) -> Option<ServerMsg> {
        self.rx.recv().await
    }

    /// 发一批命令（ack_tick = 已收到的最后 tick）
    pub async fn send_orders(&self, ack_tick: Tick, orders: &[Order]) -> IoResult<()> {
        let msg = ClientMsg::Commands {
            ack_tick,
            orders: orders.to_vec(),
        };
        self.tx
            .send(msg.encode())
            .await
            .map_err(|_| IoError::new(ErrorKind::BrokenPipe, "写任务已退出"))
    }
}

/// 便捷：连接后阻塞等到第一条快照（测试/冒烟用）
pub async fn wait_snapshot(client: &mut Client) -> Option<w3proto::Snapshot> {
    while let Some(msg) = client.recv().await {
        if let ServerMsg::Snapshot(s) = msg {
            return Some(s);
        }
    }
    None
}

// ---------------------------------------------------------------- 测试

#[cfg(test)]
mod tests {
    use super::*;
    use tokio::net::TcpStream as TokioStream;

    async fn start() -> (SocketAddr, Arc<Stats>, tokio::task::JoinHandle<IoResult<()>>) {
        let srv = Server::bind("127.0.0.1:0").await.unwrap();
        let addr = srv.local_addr().unwrap();
        let stats = srv.stats();
        let h = tokio::spawn(async move { srv.run().await });
        (addr, stats, h)
    }

    #[tokio::test]
    async fn two_clients_join_get_distinct_slots_and_snapshots() {
        let (addr, _stats, h) = start().await;
        let mut a = Client::connect(&addr.to_string(), "甲").await.unwrap();
        let mut b = Client::connect(&addr.to_string(), "乙").await.unwrap();
        assert_ne!(a.player, b.player, "槽位必须互斥");
        assert_eq!(a.tick_rate, TICK_RATE_HZ);

        let sa = wait_snapshot(&mut a).await.expect("应有快照");
        let sb = wait_snapshot(&mut b).await.expect("应有快照");
        assert!(sa.tick > 0 && sb.tick > 0);
        // 两队视野不同：西队玩家看得到己方古树 1，东队看得到 2
        let west = if a.player < 3 { &sa } else { &sb };
        assert!(west.entities.iter().any(|e| e.id == 1), "己方古树恒可见");
        h.abort();
    }

    #[tokio::test]
    async fn seventh_client_is_refused() {
        let (addr, stats, h) = start().await;
        let mut clients = Vec::new();
        for i in 0..SLOT_COUNT {
            clients.push(
                Client::connect(&addr.to_string(), &format!("p{i}"))
                    .await
                    .unwrap_or_else(|e| panic!("第 {i} 个客户端应成功：{e}")),
            );
        }
        // 第 7 个：满员 → 握手失败（连接被关）
        let extra = Client::connect(&addr.to_string(), "多余").await;
        assert!(extra.is_err(), "第 7 个客户端应被拒");
        assert_eq!(stats.get(&stats.refused), 1);
        h.abort();
    }

    #[tokio::test]
    async fn oversized_frame_closes_connection_but_server_survives() {
        let (addr, stats, h) = start().await;
        let mut raw = TokioStream::connect(addr).await.unwrap();
        // 声明 1 MiB 帧 → 服务端必须立刻拒绝，而不是分配 1 MiB 再说
        raw.write_all(&(1_048_576u32).to_le_bytes()).await.unwrap();
        let mut buf = [0u8; 1];
        let n = raw.read(&mut buf).await.unwrap_or(0);
        assert_eq!(n, 0, "服务端应关闭该连接");
        // 服务本身还活着
        let mut ok = Client::connect(&addr.to_string(), "正常").await.unwrap();
        assert!(wait_snapshot(&mut ok).await.is_some());
        assert!(stats.get(&stats.bad_frames) >= 1);
        h.abort();
    }

    #[tokio::test]
    async fn garbage_first_frame_is_rejected() {
        let (addr, stats, h) = start().await;
        let mut raw = TokioStream::connect(addr).await.unwrap();
        let junk = vec![0xEEu8; 8];
        raw.write_all(&(junk.len() as u32).to_le_bytes()).await.unwrap();
        raw.write_all(&junk).await.unwrap();
        let mut buf = [0u8; 1];
        assert_eq!(raw.read(&mut buf).await.unwrap_or(0), 0);
        let mut ok = Client::connect(&addr.to_string(), "正常").await.unwrap();
        assert!(wait_snapshot(&mut ok).await.is_some());
        assert!(stats.get(&stats.bad_frames) >= 1);
        h.abort();
    }

    #[tokio::test]
    async fn commands_flow_and_out_of_order_ack_is_rejected() {
        let (addr, stats, h) = start().await;
        let mut c = Client::connect(&addr.to_string(), "甲").await.unwrap();
        let snap = wait_snapshot(&mut c).await.unwrap();
        // 自己的英雄可以动
        let hero = c.player as u32 + 3; // 槽位→英雄 id（v0 分配序，测试内已知）
        c.send_orders(snap.tick, &[Order::Move { unit: hero, x: 100, y: 100 }])
            .await
            .unwrap();
        // 越权命令（指挥别人的兵/古树）应被 Match 拒
        c.send_orders(snap.tick, &[Order::Stop { unit: 9999 }])
            .await
            .unwrap();
        // ack 来自未来 = 坏客户端，直接拒
        c.send_orders(snap.tick + 10_000, &[Order::Stop { unit: hero }])
            .await
            .unwrap();
        tokio::time::sleep(Duration::from_millis(200)).await;
        assert!(stats.get(&stats.rejected_cmds) >= 2, "应记录至少 2 条拒绝");
        h.abort();
    }
}
