//! 帧封装：`[u32 LE 长度][负载]`。客户端与服务端共用（**不依赖任何一端**）

use std::io::{Error as IoError, ErrorKind, Result as IoResult};
use tokio::io::{AsyncRead, AsyncReadExt, AsyncWrite, AsyncWriteExt};

/// 单帧上限（命令批 64 条 × 9 B ≪ 64 KiB；超限即视为攻击/坏客户端）
pub const MAX_FRAME: usize = 64 * 1024;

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
