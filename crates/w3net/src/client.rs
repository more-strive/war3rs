//! 客户端侧：连接、握手、（后台）收帧解码、发命令。
//!
//! **本模块及其依赖不链接模拟核心**（`w3server`/`w3sim` 在 `server` 特性后面）：
//! 客户端拿不到任何权威世界，只能读服务器发来的字节——这正是反开图的物理边界。
//! 关心"自己的世界长什么样"请用 [`w3proto::ClientView`]。

use std::io::{Error as IoError, ErrorKind, Result as IoResult};

use tokio::io::AsyncWriteExt;
use tokio::net::TcpStream;
use tokio::sync::mpsc;

use w3proto::{ClientMsg, EntityId, Order, PlayerId, ServerMsg, Tick};

use crate::frame::{read_frame, write_frame};
use crate::OUTBOX_DEPTH;

/// 已加入对局的客户端句柄：后台任务读帧、解码、入队
pub struct Client {
    pub player: PlayerId,
    pub tick_rate: u32,
    /// 自己开局掌控的英雄（服务器在 Welcome 里告知，客户端据此发命令）。
    /// 观察位恒 0（不指挥任何实体）——配 [`Client::spectator`] 判定
    pub hero: EntityId,
    /// 观察位：收全量无迷雾视图、命令一律被拒（NotInMatch）
    pub spectator: bool,
    pub map_hash: u64,
    rx: mpsc::Receiver<ServerMsg>,
    tx: mpsc::Sender<Vec<u8>>,
}

impl Client {
    /// 连接并完成 Join 握手（首帧必须是 Welcome）
    pub async fn connect(addr: &str, name: &str) -> IoResult<Self> {
        Self::connect_with(
            addr,
            ClientMsg::Join {
                name: name.to_string(),
            },
        )
        .await
    }

    /// 带令牌连接（4.1 鉴权）：服务器按名+令牌认座——重连必须带同一
    /// 令牌才能拿回原座（闭「同名即本人」冒名洞）。令牌不符时服务器
    /// 关连接，本握手以 Err 收场
    pub async fn connect_with_token(addr: &str, name: &str, token: [u8; 16]) -> IoResult<Self> {
        Self::connect_with(
            addr,
            ClientMsg::JoinTok {
                name: name.to_string(),
                token,
            },
        )
        .await
    }

    /// 以观察位连接：不占玩家槽、收全量无迷雾视图、不能发命令
    pub async fn connect_spectate(addr: &str, name: &str) -> IoResult<Self> {
        Self::connect_with(
            addr,
            ClientMsg::JoinSpectate {
                name: name.to_string(),
            },
        )
        .await
    }

    /// 连接并完成握手（首帧必须是 Welcome）；玩家与观察位共用
    async fn connect_with(addr: &str, join: ClientMsg) -> IoResult<Self> {
        let stream = TcpStream::connect(addr).await?;
        stream.set_nodelay(true)?;
        let (mut rd, mut wr) = stream.into_split();

        write_frame(&mut wr, &join.encode()).await?;

        let mut buf = Vec::new();
        let n = read_frame(&mut rd, &mut buf).await?;
        let (player, tick_rate, hero, spectator, map_hash) = match ServerMsg::decode(&buf[..n]) {
            Ok(ServerMsg::Welcome {
                player,
                tick_rate,
                hero,
                spectator,
                map_hash,
            }) => (player, tick_rate, hero, spectator, map_hash),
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
            let _ = wr.shutdown().await;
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
            hero,
            spectator,
            map_hash,
            rx: msg_rx,
            tx: out_tx,
        })
    }

    /// 取下一条下行消息（服务端断开时返回 None）
    pub async fn recv(&mut self) -> Option<ServerMsg> {
        self.rx.recv().await
    }

    /// 非阻塞取帧：一帧一帧剥干净（渲染循环里"把积压的都吃掉"用它）
    pub fn try_recv(&mut self) -> Option<ServerMsg> {
        self.rx.try_recv().ok()
    }

    /// 连接是否还活着：读任务退出（对端断开/坏帧/写侧关停）后翻 false。
    ///
    /// 掉线检测的最小信号面（4.1 客户端自动重连）：写侧失败由
    /// [`Client::send_orders`] 的 `Err` 表达，读侧断开由本方法表达。
    /// 观察的是读任务存活性——TCP 半关后还能"活"一小会儿，彻底死亡
    /// 的判定以本方法翻 false 为准（秒级内，操作系统报错即退）。
    pub fn is_open(&self) -> bool {
        !self.rx.is_closed()
    }

    /// 发送聊天（真人聊天链）：作为一条命令搭 send_orders 便车——服务器
    /// 在生效拍拦截转发泵并记入录像（重放保真）。`ack_tick` 与普通令同规
    /// （不得来自未来）
    pub async fn chat(&self, ack_tick: Tick, text: &str) -> IoResult<()> {
        self.send_orders(ack_tick, &[Order::chat(text)]).await
    }

    /// 发一批命令（ack_tick = 已收到的最后 tick）。
    /// 批上限 64——对端 decode 拒收超批（ProtoError::TooMany），这里
    /// **发送前拦下**：静默编出对端必拒的帧只会让调用方以为发出去了
    /// （第一百一十三刀 fuzz 种子自证撞出的 encode/decode 对称缺口）
    pub async fn send_orders(&self, ack_tick: Tick, orders: &[Order]) -> IoResult<()> {
        if orders.len() > 64 {
            return Err(IoError::new(
                ErrorKind::InvalidData,
                format!(
                    "命令批 {} 条超上限 64（对端必拒——发送前拦下）",
                    orders.len()
                ),
            ));
        }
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
