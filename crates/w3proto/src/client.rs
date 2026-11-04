//! 上行（客户端 → 服务器）：加入/观察位加入/命令批的编解码。
//!
//! 计数设上限（命令批 ≤64）、名字 ≤32、任何截断/坏 tag 都报错——
//! 上行同样面对不可信输入（伪造/损坏的客户端）。

use crate::order::{put_order, read_order, Order};
use crate::wire::{Cur, ProtoError, Put};
use crate::Tick;

/// 客户端 → 服务器
#[derive(Debug, Clone, PartialEq)]
pub enum ClientMsg {
    /// 加入对局（名字仅回显用）
    Join { name: String },
    /// 命令批（ack_tick = 客户端已收到并据此发出本批命令的 tick）
    Commands { ack_tick: Tick, orders: Vec<Order> },
    /// 以观察位加入：不占玩家槽、收全量无迷雾视图、不能发命令。
    /// 独立变体而非给 Join 加旗标——老 Join 的字节布局一字不动，
    /// 老服务端对新变体自然走 BadTag 拒绝（协议无版本协商，这是兜底）
    JoinSpectate { name: String },
    /// 带令牌加入（4.1 鉴权）：服务器把首占座的令牌记进名册，同名认座
    /// 必须令牌相符——闭「同名即本人」冒名洞。不带令牌的老 Join 语义
    /// 不变（LAN 无鉴权档：None==None 相符）；观察位无对抗性不设令牌。
    /// 同 JoinSpectate 的变体纪律：老字节布局一字不动
    JoinTok { name: String, token: [u8; 16] },
}

impl ClientMsg {
    pub fn encode(&self) -> Vec<u8> {
        let mut out = Vec::new();
        match self {
            ClientMsg::Join { name } => {
                out.put(1);
                out.put(name.len().min(255) as u8);
                out.extend_from_slice(name.as_bytes());
            }
            ClientMsg::Commands { ack_tick, orders } => {
                out.put(2);
                out.put_u32(*ack_tick);
                out.put_u16(orders.len().min(u16::MAX as usize) as u16);
                for o in orders {
                    put_order(&mut out, o);
                }
            }
            ClientMsg::JoinSpectate { name } => {
                out.put(3);
                out.put(name.len().min(255) as u8);
                out.extend_from_slice(name.as_bytes());
            }
            ClientMsg::JoinTok { name, token } => {
                out.put(4);
                out.put(name.len().min(255) as u8);
                out.extend_from_slice(name.as_bytes());
                out.extend_from_slice(token);
            }
        }
        out
    }

    pub fn decode(data: &[u8]) -> Result<Self, ProtoError> {
        let mut c = Cur::new(data);
        match c.u8()? {
            1 => {
                let name = read_name(&mut c)?;
                Ok(ClientMsg::Join { name })
            }
            2 => {
                let ack_tick = c.u32()?;
                let n = c.u16()? as usize;
                if n > 64 {
                    return Err(ProtoError::TooMany {
                        what: "命令",
                        n,
                        cap: 64,
                    });
                }
                let mut orders = Vec::with_capacity(n);
                for _ in 0..n {
                    orders.push(read_order(&mut c)?);
                }
                Ok(ClientMsg::Commands { ack_tick, orders })
            }
            3 => {
                let name = read_name(&mut c)?;
                Ok(ClientMsg::JoinSpectate { name })
            }
            4 => {
                let name = read_name(&mut c)?;
                let token: [u8; 16] = c
                    .take(16)?
                    .try_into()
                    .expect("take(16) 的长度恰为 16——try_into 不会失败");
                Ok(ClientMsg::JoinTok { name, token })
            }
            t => Err(ProtoError::BadTag(t)),
        }
    }
}

/// Join/JoinSpectate 共用的名字负载：长度 ≤32（超限报错），UTF-8 宽松解码
fn read_name(c: &mut Cur) -> Result<String, ProtoError> {
    let n = c.u8()? as usize;
    if n > 32 {
        return Err(ProtoError::NameTooLong(n));
    }
    let b = c.take(n)?;
    Ok(String::from_utf8_lossy(b).into_owned())
}

#[cfg(test)]
mod tests;
