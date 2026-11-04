//! 网络桥：tokio 在后台线程，调用方（窗口 / 测试 / 无头循环）在任意线程。
//!
//! 线程体只做四件事：握手、把积压下行帧搬给消费侧、把消费侧攒的命令按
//! 最新 ack 打包发出、空闲时让出（忙等会饿死 current_thread runtime）。
//! 消费侧 drop [`NetBridge`]（两条通道关闭）后线程自行退出并断开连接。

use std::io;
use std::sync::mpsc::{Receiver, Sender};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use w3proto::{EntityId, Order, ServerMsg};

use crate::latency::{LatencyLog, LatencyReport};

/// 握手拿到的会话参数（服务器分配，客户端只读）。
/// `hero = None` ⟺ 观察位（不指挥任何实体，命令一律被拒）
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SessionMeta {
    pub player: u8,
    pub hero: Option<EntityId>,
    pub tick_rate: u32,
}

/// 一条已握手的客户端连接：下行帧 / 上行命令两条通道 + 会话参数。
///
/// 消费侧从 `frames` 收 [`ServerMsg`]（首条恒为 Welcome，喂给
/// `ClientView::apply` 即得初始世界）；往 `orders` 投 `Vec<Order>`，
/// 桥线程按它自己跟踪的最新帧 tick 作为 ack 发出。
pub struct NetBridge {
    pub meta: SessionMeta,
    pub frames: Receiver<ServerMsg>,
    pub orders: Sender<Vec<Order>>,
    /// 命令延迟账本（net_thread 写、消费侧读报告；观察位恒零样本）
    latency: Arc<Mutex<LatencyLog>>,
}

impl NetBridge {
    /// 连接并握手（阻塞至 Welcome 或失败），占玩家槽
    pub fn connect(addr: &str, name: &str) -> io::Result<Self> {
        Self::spawn(addr, name, false)
    }

    /// 以观察位连接：全量无迷雾视图、不占玩家槽、命令一律 NotInMatch
    pub fn connect_spectate(addr: &str, name: &str) -> io::Result<Self> {
        Self::spawn(addr, name, true)
    }

    fn spawn(addr: &str, name: &str, spectator: bool) -> io::Result<Self> {
        let (frame_tx, frame_rx) = std::sync::mpsc::channel::<ServerMsg>();
        let (order_tx, order_rx) = std::sync::mpsc::channel::<Vec<Order>>();
        // meta 通道三态：Ok(meta)＝握手成功 / Err(原因)＝失败 / 断开＝线程未起来
        let (meta_tx, meta_rx) = std::sync::mpsc::channel::<io::Result<SessionMeta>>();
        let latency = Arc::new(Mutex::new(LatencyLog::default()));
        let (addr, name) = (addr.to_string(), name.to_string());
        let thread_latency = Arc::clone(&latency);
        std::thread::Builder::new()
            .name("w3game-net".into())
            .spawn(move || {
                net_thread(
                    addr,
                    name,
                    spectator,
                    meta_tx,
                    frame_tx,
                    order_rx,
                    thread_latency,
                )
            })?;
        let meta = meta_rx
            .recv()
            .map_err(|_| io::Error::new(io::ErrorKind::BrokenPipe, "网络线程未启动"))??;
        Ok(NetBridge {
            meta,
            frames: frame_rx,
            orders: order_tx,
            latency,
        })
    }

    /// 命令延迟汇总（点击→首个可能生效帧到达，M5 DoD「≤150ms」取值面；
    /// 观察位/未发包 = count 0）
    pub fn latency_report(&self) -> LatencyReport {
        self.latency.lock().map(|l| l.report()).unwrap_or_default()
    }
}

fn net_thread(
    addr: String,
    name: String,
    spectator: bool,
    meta_tx: Sender<io::Result<SessionMeta>>,
    frame_tx: Sender<ServerMsg>,
    order_rx: Receiver<Vec<Order>>,
    latency: Arc<Mutex<LatencyLog>>,
) {
    let rt = match tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
    {
        Ok(rt) => rt,
        Err(e) => {
            let _ = meta_tx.send(Err(io::Error::other(format!(
                "无法创建 tokio runtime: {e}"
            ))));
            return;
        }
    };
    rt.block_on(async move {
        let joined = if spectator {
            w3net::Client::connect_spectate(&addr, &name).await
        } else {
            w3net::Client::connect(&addr, &name).await
        };
        let mut c = match joined {
            Ok(c) => c,
            Err(e) => {
                let _ = meta_tx.send(Err(io::Error::new(
                    e.kind(),
                    format!("连接 {addr} 失败: {e}（先起服务器）"),
                )));
                return;
            }
        };
        let _ = meta_tx.send(Ok(SessionMeta {
            player: c.player,
            hero: if c.spectator { None } else { Some(c.hero) },
            tick_rate: c.tick_rate,
        }));
        // Welcome 既是给渲染层的会话参数，也是 ClientView 的初始化
        if frame_tx
            .send(ServerMsg::Welcome {
                player: c.player,
                tick_rate: c.tick_rate,
                hero: c.hero, // 观察位恒 0 哨兵
                spectator: c.spectator,
            })
            .is_err()
        {
            return;
        }
        let mut ack = 0u32;
        loop {
            let mut idle = true;
            // 收：把积压帧全吃掉（消费侧只关心最新状态）；帧号推进即结算
            // 挂起的延迟样本（账本被消费侧短暂锁住时跳过本帧结算，下帧补）
            while let Some(msg) = c.try_recv() {
                idle = false;
                match &msg {
                    ServerMsg::Snapshot(s) => {
                        ack = s.tick;
                        if let Ok(mut l) = latency.lock() {
                            l.note_frame(s.tick);
                        }
                    }
                    ServerMsg::Delta(d) => {
                        ack = d.tick;
                        if let Ok(mut l) = latency.lock() {
                            l.note_frame(d.tick);
                        }
                    }
                    _ => {}
                }
                if frame_tx.send(msg).is_err() {
                    return; // 消费侧关了
                }
            }
            // 发：消费侧攒的命令，按最新 ack 打包（发包即记延迟账）
            while let Ok(orders) = order_rx.try_recv() {
                idle = false;
                if let Ok(mut l) = latency.lock() {
                    l.note_send(ack);
                }
                if c.send_orders(ack, &orders).await.is_err() {
                    return;
                }
            }
            // 必须让出：忙等会把 current_thread runtime 饿死（这里踩过）
            if idle {
                tokio::time::sleep(Duration::from_millis(3)).await;
            }
        }
    });
}
