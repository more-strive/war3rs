//! 小端字节游标：全部格式解析的公共底座，越界一律返回错误而非 panic

use crate::{FormatError, Result};

pub struct Reader<'a> {
    data: &'a [u8],
    pos: usize,
}

impl<'a> Reader<'a> {
    pub fn new(data: &'a [u8]) -> Self {
        Self { data, pos: 0 }
    }

    pub fn pos(&self) -> usize {
        self.pos
    }

    pub fn remaining(&self) -> usize {
        self.data.len() - self.pos
    }

    /// 取 n 字节并推进游标
    pub fn take(&mut self, n: usize) -> Result<&'a [u8]> {
        let end = self
            .pos
            .checked_add(n)
            .ok_or_else(|| FormatError::Invalid("长度溢出".into()))?;
        if end > self.data.len() {
            return Err(FormatError::UnexpectedEof(n, self.remaining()));
        }
        let s = &self.data[self.pos..end];
        self.pos = end;
        Ok(s)
    }

    pub fn u8(&mut self) -> Result<u8> {
        Ok(self.take(1)?[0])
    }

    pub fn i16(&mut self) -> Result<i16> {
        let b = self.take(2)?;
        Ok(i16::from_le_bytes(b.try_into().unwrap()))
    }

    pub fn u16(&mut self) -> Result<u16> {
        let b = self.take(2)?;
        Ok(u16::from_le_bytes(b.try_into().unwrap()))
    }

    pub fn u32(&mut self) -> Result<u32> {
        let b = self.take(4)?;
        Ok(u32::from_le_bytes(b.try_into().unwrap()))
    }

    pub fn i32(&mut self) -> Result<i32> {
        let b = self.take(4)?;
        Ok(i32::from_le_bytes(b.try_into().unwrap()))
    }

    pub fn f32(&mut self) -> Result<f32> {
        Ok(f32::from_bits(self.u32()?))
    }

    /// 三个连续 f32（坐标/法线/包围盒的通用步长）
    pub fn f32x3(&mut self) -> Result<[f32; 3]> {
        Ok([self.f32()?, self.f32()?, self.f32()?])
    }

    /// 四字符码（rawcode，如单位/物品 ID 'AHtc'）
    pub fn fourcc(&mut self) -> Result<[u8; 4]> {
        let b = self.take(4)?;
        Ok(b.try_into().unwrap())
    }

    /// 空终止字符串（UTF-8 有损转换）
    pub fn cstring(&mut self) -> Result<String> {
        let start = self.pos;
        let nul = self.data[start..]
            .iter()
            .position(|&b| b == 0)
            .ok_or_else(|| FormatError::UnexpectedEof(1, self.remaining()))?;
        let s = String::from_utf8_lossy(&self.data[start..start + nul]).into_owned();
        self.pos = start + nul + 1;
        Ok(s)
    }

    /// 检查魔数
    pub fn expect_magic(&mut self, magic: &[u8], name: &'static str) -> Result<()> {
        let b = self.take(magic.len())?;
        if b == magic {
            Ok(())
        } else {
            Err(FormatError::BadMagic {
                expected: name,
                actual: b.to_vec(),
            })
        }
    }

    /// 只看不读
    pub fn peek_u8(&self) -> Option<u8> {
        self.data.get(self.pos).copied()
    }

    /// 带上限防护的计数（防损坏文件的天量表）
    pub fn count(&mut self, what: &str, max: usize) -> Result<usize> {
        let n = self.u32()? as usize;
        if n > max {
            return Err(FormatError::Invalid(format!(
                "{what} 数量非法: {n} > {max}"
            )));
        }
        Ok(n)
    }
}
