//! 读域：从文件/字节解码整份录像——大小上限、全文件校验和、结构校验
//! （tick 单调、页脚计数与记录流自洽），任何一处不对都拒绝。

use std::io::Read;
use std::path::Path;

use crate::model::{
    Fnv, OrderRecord, Record, Replay, ReplayError, Setup, SlotInfo, FOOTER_TRAILER, MAGIC,
    MAX_RECORDS, MAX_REPLAY_BYTES, TAG_CHECKPOINT, TAG_END, TAG_FOOTER, TAG_ORDER, VERSION,
};
use w3proto::Tick;

fn check_order(tick: Tick, prev: &mut Tick) -> Result<(), ReplayError> {
    if tick < *prev {
        return Err(ReplayError::RecordsOutOfOrder { tick, prev: *prev });
    }
    *prev = tick;
    Ok(())
}

/// 只读游标（所有读取都校验边界；不解引用越界索引）
struct Cur<'a> {
    data: &'a [u8],
    pos: usize,
}

impl<'a> Cur<'a> {
    fn new(data: &'a [u8]) -> Self {
        Self { data, pos: 0 }
    }
    fn rest(&self) -> &'a [u8] {
        &self.data[self.pos..]
    }
    fn skip(&mut self, n: usize) -> Result<(), ReplayError> {
        if self.pos + n > self.data.len() {
            return Err(ReplayError::Truncated(self.pos + n - self.data.len()));
        }
        self.pos += n;
        Ok(())
    }
    fn take(&mut self, n: usize) -> Result<&'a [u8], ReplayError> {
        if self.pos + n > self.data.len() {
            return Err(ReplayError::Truncated(self.pos + n - self.data.len()));
        }
        let s = &self.data[self.pos..self.pos + n];
        self.pos += n;
        Ok(s)
    }
    fn u8(&mut self) -> Result<u8, ReplayError> {
        Ok(self.take(1)?[0])
    }
    fn u16(&mut self) -> Result<u16, ReplayError> {
        let b = self.take(2)?;
        Ok(u16::from_le_bytes([b[0], b[1]]))
    }
    fn u32(&mut self) -> Result<u32, ReplayError> {
        let b = self.take(4)?;
        Ok(u32::from_le_bytes([b[0], b[1], b[2], b[3]]))
    }
    fn u64(&mut self) -> Result<u64, ReplayError> {
        let b = self.take(8)?;
        Ok(u64::from_le_bytes(b.try_into().expect("恰好 8 字节")))
    }
}

impl Replay {
    /// 读文件（有上限、校验和、结构校验；任何一处不对都拒绝）
    pub fn open(path: &Path) -> Result<Self, ReplayError> {
        let mut f = std::fs::File::open(path)?;
        let size = f.metadata()?.len() as usize;
        if size > MAX_REPLAY_BYTES {
            return Err(ReplayError::TooLarge {
                size,
                cap: MAX_REPLAY_BYTES,
            });
        }
        let mut buf = Vec::with_capacity(size.min(MAX_REPLAY_BYTES));
        f.read_to_end(&mut buf)?;
        Self::decode(&buf)
    }

    /// 从字节解码（测试与网络投递用；同样做全部校验）
    pub fn decode(data: &[u8]) -> Result<Self, ReplayError> {
        if data.len() < 4 + 2 + 4 + 4 + 1 + 8 + 1 + FOOTER_TRAILER + 1 {
            return Err(ReplayError::Truncated(16));
        }
        if data[..4] != MAGIC {
            return Err(ReplayError::BadMagic);
        }
        // 校验和：除末 8 字节外全部参与
        let body = &data[..data.len() - FOOTER_TRAILER];
        let mut sum = Fnv::new();
        sum.feed(body);
        let stored = u64::from_le_bytes(
            data[data.len() - FOOTER_TRAILER..]
                .try_into()
                .expect("恰好 8 字节"),
        );
        if sum.0 != stored {
            return Err(ReplayError::ChecksumMismatch {
                expected: stored,
                actual: sum.0,
            });
        }

        let mut c = Cur::new(body);
        c.skip(4)?; // magic 已校验
        let version = c.u16()?;
        if version != VERSION {
            return Err(ReplayError::UnsupportedVersion { got: version });
        }
        let tick_rate = c.u32()?;
        let hash_every = c.u32()?;
        let setup = Setup::from_tag(c.u8()?)?;
        let start_hash = c.u64()?;
        let n = c.u8()? as usize;
        let mut slots = Vec::with_capacity(n.min(16));
        for _ in 0..n {
            slots.push(SlotInfo {
                player: c.u8()?,
                team: c.u8()?,
                hero: c.u32()?,
            });
        }

        let mut records = Vec::new();
        let mut prev_tick: Tick = 0;
        loop {
            if records.len() > MAX_RECORDS {
                return Err(ReplayError::TooManyRecords);
            }
            let tag = c.u8()?;
            match tag {
                TAG_FOOTER => break,
                TAG_CHECKPOINT => {
                    let tick = c.u32()?;
                    check_order(tick, &mut prev_tick)?;
                    records.push(Record::Checkpoint {
                        tick,
                        hash: c.u64()?,
                    });
                }
                TAG_ORDER => {
                    let tick = c.u32()?;
                    check_order(tick, &mut prev_tick)?;
                    let player = c.u8()?;
                    let seq = c.u32()? as u64;
                    let (order, used) =
                        w3proto::Order::decode(c.rest()).map_err(|e| ReplayError::BadOrder {
                            tick,
                            reason: e.to_string(),
                        })?;
                    c.skip(used)?;
                    records.push(Record::Order(OrderRecord {
                        tick,
                        player,
                        seq,
                        order,
                    }));
                }
                TAG_END => {
                    let tick = c.u32()?;
                    let w = c.u8()?;
                    records.push(Record::End {
                        tick,
                        winner: if w == 255 { None } else { Some(w) },
                        hash: c.u64()?,
                    });
                }
                t => return Err(ReplayError::BadTag(t)),
            }
        }
        // 页脚字段与记录流实际条数必须自洽（防止"计数被改、数据没改"）
        let orders = c.u32()?;
        let checkpoints = c.u32()?;
        let actual_orders = records
            .iter()
            .filter(|r| matches!(r, Record::Order(_)))
            .count() as u32;
        let actual_cp = records
            .iter()
            .filter(|r| matches!(r, Record::Checkpoint { .. }))
            .count() as u32;
        if orders != actual_orders || checkpoints != actual_cp {
            return Err(ReplayError::ChecksumMismatch {
                expected: ((orders as u64) << 32) | checkpoints as u64,
                actual: ((actual_orders as u64) << 32) | actual_cp as u64,
            });
        }

        Ok(Replay {
            tick_rate,
            hash_every,
            setup,
            start_hash,
            slots,
            records,
        })
    }
}

#[cfg(test)]
mod tests;
