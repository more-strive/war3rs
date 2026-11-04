//! 线格式机器：错误类型 + 小端写入原语 + 带边界校验的只读游标。
//!
//! 不含任何消息语义——消息编解码在 client/server/order 各自的域文件里，
//! 这里只提供「字节 ↔ 数值」的最底层与「不可信输入不 panic」的纪律
//! （任何读取都先校验边界，截断报 [`ProtoError::Truncated`]）。

/// 解码错误：任何截断/坏 tag/计数超上限都如实报错，绝不 panic。
#[derive(Debug, thiserror::Error)]
pub enum ProtoError {
    #[error("数据截断：还需 {0} 字节")]
    Truncated(usize),
    #[error("未知 tag：{0}")]
    BadTag(u8),
    #[error("计数超上限：{what} {n} > {cap}")]
    TooMany {
        what: &'static str,
        n: usize,
        cap: usize,
    },
    #[error("名字过长：{0} > 32")]
    NameTooLong(usize),
}

// —— 编码原语（稳定小端；先 tag 后负载）——
pub(crate) trait Put {
    fn put(&mut self, b: u8);
    fn put_u16(&mut self, v: u16);
    fn put_u32(&mut self, v: u32);
    fn put_i16(&mut self, v: i16);
}
impl Put for Vec<u8> {
    fn put(&mut self, b: u8) {
        self.push(b);
    }
    fn put_u16(&mut self, v: u16) {
        self.extend_from_slice(&v.to_le_bytes());
    }
    fn put_u32(&mut self, v: u32) {
        self.extend_from_slice(&v.to_le_bytes());
    }
    fn put_i16(&mut self, v: i16) {
        self.extend_from_slice(&v.to_le_bytes());
    }
}

/// 只读游标（解码器面对不可信输入，任何读取都校验边界）
pub(crate) struct Cur<'a> {
    pub(crate) data: &'a [u8],
    pub(crate) pos: usize,
}

impl<'a> Cur<'a> {
    pub(crate) fn new(data: &'a [u8]) -> Self {
        Self { data, pos: 0 }
    }
    pub(crate) fn u8(&mut self) -> Result<u8, ProtoError> {
        let b = *self.data.get(self.pos).ok_or(ProtoError::Truncated(1))?;
        self.pos += 1;
        Ok(b)
    }
    pub(crate) fn u16(&mut self) -> Result<u16, ProtoError> {
        let b = self.take(2)?;
        Ok(u16::from_le_bytes([b[0], b[1]]))
    }
    pub(crate) fn u32(&mut self) -> Result<u32, ProtoError> {
        let b = self.take(4)?;
        Ok(u32::from_le_bytes([b[0], b[1], b[2], b[3]]))
    }
    pub(crate) fn i16(&mut self) -> Result<i16, ProtoError> {
        Ok(self.u16()? as i16)
    }
    pub(crate) fn take(&mut self, n: usize) -> Result<&'a [u8], ProtoError> {
        if self.pos + n > self.data.len() {
            return Err(ProtoError::Truncated(self.pos + n - self.data.len()));
        }
        let s = &self.data[self.pos..self.pos + n];
        self.pos += n;
        Ok(s)
    }
}
