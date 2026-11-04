//! 连接会话域：首帧必须 Join/JoinSpectate → 经控制通道申请槽位 →
//! 读循环（命令批转交模拟任务）+ 写任务（下发队列 → TCP 帧）。
//! 坏帧只影响本连接——坏客户端只死自己。

use std::io::{Error as IoError, ErrorKind, Result as IoResult};
use std::sync::Arc;

use tokio::io::AsyncWriteExt;
use tokio::net::tcp::OwnedWriteHalf;
use tokio::net::TcpStream;
use tokio::sync::{mpsc, oneshot};
use w3proto::ClientMsg;

use crate::frame::{read_frame, write_frame};

use super::{Ctrl, Stats};

/// 单连接：首帧必须 Join → 申请槽位 → 读循环 + 写任务
pub(super) async fn handle_conn(
    stream: TcpStream,
    ctrl: mpsc::Sender<Ctrl>,
    stats: Arc<Stats>,
    sink_depth: usize,
) -> IoResult<()> {
    stream.set_nodelay(true)?;
    let (mut rd, wr) = stream.into_split();
    let mut buf = Vec::new();

    // 首帧：Join 或 JoinSpectate（其余一律视为协议违规）
    let n = match read_frame(&mut rd, &mut buf).await {
        Ok(n) => n,
        Err(e) => {
            stats
                .bad_frames
                .fetch_add(1, std::sync::atomic::Ordering::Relaxed);
            return Err(e);
        }
    };
    let (name, spectator, token) = match ClientMsg::decode(&buf[..n]) {
        Ok(ClientMsg::Join { name }) => (name, false, None),
        Ok(ClientMsg::JoinSpectate { name }) => (name, true, None),
        // 4.1 鉴权：带令牌加入（观察位无对抗性不设令牌——tag 4 只走玩家槽）
        Ok(ClientMsg::JoinTok { name, token }) => (name, false, Some(token)),
        Ok(_) => {
            stats
                .bad_frames
                .fetch_add(1, std::sync::atomic::Ordering::Relaxed);
            return Err(IoError::new(
                ErrorKind::InvalidData,
                "首帧必须是 Join/JoinSpectate",
            ));
        }
        Err(e) => {
            stats
                .bad_frames
                .fetch_add(1, std::sync::atomic::Ordering::Relaxed);
            return Err(IoError::new(ErrorKind::InvalidData, e.to_string()));
        }
    };

    let (sink_tx, mut sink_rx) = mpsc::channel::<Vec<u8>>(sink_depth.max(1));
    let (reply_tx, reply_rx) = oneshot::channel();
    if ctrl
        .send(Ctrl::Join {
            name,
            spectator,
            token,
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
            Ok(ClientMsg::Join { .. })
            | Ok(ClientMsg::JoinSpectate { .. })
            | Ok(ClientMsg::JoinTok { .. }) => {
                stats
                    .bad_frames
                    .fetch_add(1, std::sync::atomic::Ordering::Relaxed); // 重复 Join：忽略
            }
            Err(_) => {
                stats
                    .bad_frames
                    .fetch_add(1, std::sync::atomic::Ordering::Relaxed);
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
