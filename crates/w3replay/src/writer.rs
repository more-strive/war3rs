//! 写域：流式录像写入器（边跑边写，不在内存里攒整局）与内存版整份落盘。
//!
//! 写入纪律：`ReplayWriter` 直接落到 `Write` 并边写边算校验和——服务端跑
//! 几小时也不该把录像全攒在内存里；页脚校验和覆盖此前全部字节（自身除外）。

use std::io::Write;
use std::path::Path;

use crate::model::{
    Fnv, OrderRecord, Record, Replay, ReplayError, Setup, SlotInfo, MAGIC, TAG_CHECKPOINT, TAG_END,
    TAG_FOOTER, TAG_ORDER, VERSION,
};
use w3proto::Tick;

/// 流式录像写入器：边跑边写，不在内存里攒整局
pub struct ReplayWriter<W: Write> {
    pub(crate) out: W,
    sum: Fnv,
    orders: u32,
    checkpoints: u32,
    finished: bool,
}

/// 文件头信息（与 [`Replay`] 的前半段同构）
#[derive(Debug, Clone, PartialEq)]
pub struct ReplayHeader {
    pub tick_rate: u32,
    pub hash_every: u32,
    pub setup: Setup,
    pub start_hash: u64,
    pub slots: Vec<SlotInfo>,
}

impl ReplayWriter<std::io::BufWriter<std::fs::File>> {
    /// 建文件并写好文件头（父目录须已存在）
    pub fn create(path: &Path, header: &ReplayHeader) -> Result<Self, ReplayError> {
        let f = std::fs::File::create(path)?;
        let mut w = ReplayWriter::new(std::io::BufWriter::new(f), header)?;
        w.out.flush()?;
        Ok(w)
    }
}

impl<W: Write> ReplayWriter<W> {
    pub fn new(mut out: W, header: &ReplayHeader) -> Result<Self, ReplayError> {
        let mut sum = Fnv::new();
        let mut buf = Vec::with_capacity(32 + header.slots.len() * 6);
        buf.extend_from_slice(&MAGIC);
        buf.extend_from_slice(&VERSION.to_le_bytes());
        buf.extend_from_slice(&header.tick_rate.to_le_bytes());
        buf.extend_from_slice(&header.hash_every.to_le_bytes());
        buf.push(header.setup.tag());
        buf.extend_from_slice(&header.start_hash.to_le_bytes());
        buf.push(header.slots.len().min(u8::MAX as usize) as u8);
        for s in &header.slots {
            buf.push(s.player);
            buf.push(s.team);
            buf.extend_from_slice(&s.hero.to_le_bytes());
        }
        sum.feed(&buf);
        out.write_all(&buf)?;
        Ok(Self {
            out,
            sum,
            orders: 0,
            checkpoints: 0,
            finished: false,
        })
    }

    fn push(&mut self, bytes: &[u8]) -> Result<(), ReplayError> {
        self.sum.feed(bytes);
        self.out.write_all(bytes)?;
        Ok(())
    }

    /// 记一个哈希检查点
    pub fn checkpoint(&mut self, tick: Tick, hash: u64) -> Result<(), ReplayError> {
        self.checkpoints += 1;
        let mut b = Vec::with_capacity(13);
        b.push(TAG_CHECKPOINT);
        b.extend_from_slice(&tick.to_le_bytes());
        b.extend_from_slice(&hash.to_le_bytes());
        self.push(&b)
    }

    /// 记一条已生效的命令
    pub fn order(&mut self, r: &OrderRecord) -> Result<(), ReplayError> {
        if r.seq > u32::MAX as u64 {
            return Err(ReplayError::TooManyRecords); // seq 溢出：正常对局不可能
        }
        let mut b = Vec::with_capacity(16);
        b.push(TAG_ORDER);
        b.extend_from_slice(&r.tick.to_le_bytes());
        b.push(r.player);
        b.extend_from_slice(&(r.seq as u32).to_le_bytes());
        r.order.encode_into(&mut b);
        self.orders += 1;
        self.push(&b)
    }

    /// 收尾：写 End 与页脚，并 flush。调用后本对象不可再用
    pub fn finish(&mut self, tick: Tick, winner: Option<u8>, hash: u64) -> Result<(), ReplayError> {
        if self.finished {
            return Ok(());
        }
        let mut b = Vec::with_capacity(14);
        b.push(TAG_END);
        b.extend_from_slice(&tick.to_le_bytes());
        b.push(winner.unwrap_or(255));
        b.extend_from_slice(&hash.to_le_bytes());
        self.push(&b)?;

        // 页脚：校验和覆盖此前全部字节（含 footer 标记与计数），自身除外
        let mut b = Vec::with_capacity(10);
        b.push(TAG_FOOTER);
        b.extend_from_slice(&self.orders.to_le_bytes());
        b.extend_from_slice(&self.checkpoints.to_le_bytes());
        self.sum.feed(&b);
        self.out.write_all(&b)?;
        self.out.write_all(&self.sum.0.to_le_bytes())?;
        self.out.flush()?;
        self.finished = true;
        Ok(())
    }
}

impl Replay {
    /// 一次性把整份录像写成文件（内存版录像用；服务端走流式 [`ReplayWriter`]）。
    ///
    /// 没有 `End` 记录就报错——半局的录像不该冒充完整对局落盘
    pub fn save(&self, path: &Path) -> Result<(), ReplayError> {
        self.end().ok_or(ReplayError::MissingEnd)?;
        let header = ReplayHeader {
            tick_rate: self.tick_rate,
            hash_every: self.hash_every,
            setup: self.setup,
            start_hash: self.start_hash,
            slots: self.slots.clone(),
        };
        let mut w = ReplayWriter::create(path, &header)?;
        for r in &self.records {
            match r {
                Record::Checkpoint { tick, hash } => w.checkpoint(*tick, *hash)?,
                Record::Order(o) => w.order(o)?,
                Record::End { tick, winner, hash } => w.finish(*tick, *winner, *hash)?,
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests;
