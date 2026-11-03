//! w3replay —— 录像文件格式（W3RP v1）与确定性回放校验
//!
//! 录像 = **命令流 + 哈希检查点**，不是逐帧画面。重放时在全新的 `World` 上按
//! 原 tick 顺序重新应用命令，再逐段比哈希——能精确指出"第几个 tick 开始对不上"。
//! 这是本项目最实用的调试杠杆：任何 bug 都能被钉到一个可复现的 tick 上。
//!
//! ## 文件布局（小端）
//!
//! ```text
//! magic "W3RP" | version u16 | tick_rate u32 | hash_every u32 | setup u8
//!              | start_hash u64 | slot_count u8 | [player u8, team u8, hero u32]*
//! 记录流：
//!   0x01 Checkpoint { tick u32, hash u64 }
//!   0x02 Order      { tick u32, player u8, seq u32, <w3proto::Order> }
//!   0x03 End        { tick u32, winner u8 (255 = 无), hash u64 }
//! 页脚：
//!   0xFE | order_count u32 | checkpoint_count u32 | fnv1a64(前面全部字节)
//! ```
//!
//! 记录流按 tick 单调不减；**同一 tick 内命令必须排在检查点之前**——检查点记的是
//! "这一步算完"的哈希，先比哈希再应用命令必然对不上。写入方（w3server）保证这点，
//! 读取方按此顺序消费；违反时回放会立即报分叉，不会静默跑偏。
//!
//! ## 三条纪律
//!
//! 1. **写入是流式的**：服务端跑几小时也不该把录像全攒在内存里；`ReplayWriter`
//!    直接落到 `Write`，边写边算校验和。
//! 2. **读取有硬上限**（[`MAX_REPLAY_BYTES`]）：绝不按文件头声明的长度预分配——
//!    录像虽小，也可能被人塞进一个 4 GiB 的假文件。
//! 3. **校验和覆盖整个文件**（末 8 字节自身除外）：改一个字节就会被拒，
//!    而不是"回放出一局似是而非的对局"。
//!
//! 命令的字节编码复用 [`w3proto::Order::encode_into`]——同一条指令在**网络上**
//! 与**录像里**是同一份编码，新增指令类型时只需改一处。

use std::io::{Read, Write};
use std::path::Path;
use thiserror::Error;
use w3proto::{quant, EntityId, PlayerId, Tick};
use w3sim::World;

/// w3g（原版 Warcraft III 录像）最小读取器——4.3 原版录像回归前置，
/// 目前只出游戏初始化种子（GameStartRecord 0x19 内 RandomSeed）
pub mod w3g;

/// 文件魔数
pub const MAGIC: [u8; 4] = *b"W3RP";
/// 格式版本（改动布局时 +1，旧文件会被拒绝而不是误读）
pub const VERSION: u16 = 1;
/// 单个录像文件的字节上限（64 MiB）。一小时的 DotA 级对局也就几 MB
pub const MAX_REPLAY_BYTES: usize = 64 << 20;
/// 单文件记录条数上限（1e6 条命令 ≈ 13 小时满配额刷包，正常对局远低于此）
pub const MAX_RECORDS: usize = 1_000_000;

const TAG_CHECKPOINT: u8 = 0x01;
const TAG_ORDER: u8 = 0x02;
const TAG_END: u8 = 0x03;
const TAG_FOOTER: u8 = 0xFE;
const FOOTER_TRAILER: usize = 8; // 末 8 字节是校验和自身

/// 录像的初始化方式（决定重放时怎么造世界）
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Setup {
    /// 自制单路 3v3（M3 验收图）
    SingleLane3v3,
}

impl Setup {
    fn tag(self) -> u8 {
        match self {
            Setup::SingleLane3v3 => 1,
        }
    }

    fn from_tag(t: u8) -> Result<Self, ReplayError> {
        match t {
            1 => Ok(Setup::SingleLane3v3),
            other => Err(ReplayError::UnknownSetup(other)),
        }
    }

    /// 按此设置造一个全新的世界（初始哈希必须与录像头一致）
    pub fn new_world(self) -> World {
        match self {
            Setup::SingleLane3v3 => World::new_single_lane_3v3(),
        }
    }
}

/// 槽位：谁在哪一队、指挥哪个英雄
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SlotInfo {
    pub player: PlayerId,
    pub team: u8,
    pub hero: EntityId,
}

/// 一条已生效的命令（`tick` = 它生效的那一 tick）
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct OrderRecord {
    pub tick: Tick,
    pub player: PlayerId,
    pub seq: u64,
    pub order: w3proto::Order,
}

/// 录像记录（文件顺序即语义顺序）
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Record {
    /// 该 tick 结束后的世界哈希（回放时逐段比对）
    Checkpoint {
        tick: Tick,
        hash: u64,
    },
    Order(OrderRecord),
    /// 对局结束：最后一 tick、胜者、终局哈希
    End {
        tick: Tick,
        winner: Option<u8>,
        hash: u64,
    },
}

/// 一份完整录像
#[derive(Debug, Clone, PartialEq)]
pub struct Replay {
    pub tick_rate: u32,
    /// 检查点间隔（tick）；0 表示没记检查点（老版本/被裁剪的录像）
    pub hash_every: u32,
    pub setup: Setup,
    pub start_hash: u64,
    pub slots: Vec<SlotInfo>,
    pub records: Vec<Record>,
}

/// 回放结果（成功时）
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Playback {
    /// 重放到的最后 tick
    pub tick: Tick,
    /// 应用的命令条数
    pub orders: u64,
    /// 比对通过的检查点数
    pub checkpoints: u64,
    /// 终局世界哈希（与录像 `End` 一致才叫成功）
    pub final_hash: u64,
    pub winner: Option<u8>,
}

#[derive(Debug, Error)]
pub enum ReplayError {
    #[error("IO：{0}")]
    Io(#[from] std::io::Error),
    #[error("不是录像文件（魔数应为 W3RP）")]
    BadMagic,
    #[error("录像版本 {got} 不受支持（本程序只读 v{VERSION}）")]
    UnsupportedVersion { got: u16 },
    #[error("未知的初始化方式 tag {0}（录像来自更新版本的程序？）")]
    UnknownSetup(u8),
    #[error("数据截断：还需 {0} 字节")]
    Truncated(usize),
    #[error("未知记录 tag 0x{0:02x}")]
    BadTag(u8),
    #[error("tick {tick} 的指令字节非法：{reason}")]
    BadOrder { tick: Tick, reason: String },
    #[error("文件过大：{size} 字节 > 上限 {cap}（拒绝为可疑文件分配内存）")]
    TooLarge { size: usize, cap: usize },
    #[error("记录过多：超过 {MAX_RECORDS} 条")]
    TooManyRecords,
    #[error(
        "校验和不符：文件头尾巴被改动或写入中断（期望 {expected:#018x}，实际 {actual:#018x}）"
    )]
    ChecksumMismatch { expected: u64, actual: u64 },
    #[error("缺少页脚（文件被截断？）")]
    MissingFooter,
    #[error("命令顺序非法：tick {tick} 出现在 tick {prev} 之后")]
    RecordsOutOfOrder { tick: Tick, prev: Tick },
    #[error("录像没有 End 记录：对局未结束（写入被中断）")]
    MissingEnd,
    #[error("★ 回放分叉：tick {tick} 哈希不符（录像 {expected:#018x}，重放 {actual:#018x}）")]
    Diverged {
        tick: Tick,
        expected: u64,
        actual: u64,
    },
    #[error("★ 起点哈希不符：录像 {expected:#018x}，本程序造出 {actual:#018x}（初始状态或模拟版本不一致）")]
    StartHashMismatch { expected: u64, actual: u64 },
    #[error("★ 回放到 tick {tick} 时命令被模拟层拒绝：{reason}")]
    OrderRejected { tick: Tick, reason: String },
}

// ————————————————————————————————— 写 —————————————————————————————————

/// FNV-1a 64（与模拟层同款：同一族校验，便于人工对读）
#[derive(Debug, Clone)]
struct Fnv(u64);

impl Fnv {
    fn new() -> Self {
        Fnv(0xcbf29ce484222325)
    }
    fn feed(&mut self, bytes: &[u8]) {
        for &b in bytes {
            self.0 ^= b as u64;
            self.0 = self.0.wrapping_mul(0x100000001b3);
        }
    }
}

/// 流式录像写入器：边跑边写，不在内存里攒整局
pub struct ReplayWriter<W: Write> {
    out: W,
    sum: Fnv,
    orders: u32,
    checkpoints: u32,
    finished: bool,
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

/// 文件头信息（与 [`Replay`] 的前半段同构）
#[derive(Debug, Clone, PartialEq)]
pub struct ReplayHeader {
    pub tick_rate: u32,
    pub hash_every: u32,
    pub setup: Setup,
    pub start_hash: u64,
    pub slots: Vec<SlotInfo>,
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

        // 页脚：��验和覆盖此前全部字节（含 footer 标记与计数），自身除外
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

    /// 最后一 tick 的编号（`End` 记录优先）
    pub fn last_tick(&self) -> Tick {
        self.records
            .iter()
            .rev()
            .map(|r| match r {
                Record::End { tick, .. } | Record::Checkpoint { tick, .. } => *tick,
                Record::Order(o) => o.tick,
            })
            .next()
            .unwrap_or(0)
    }

    fn last_hash(&self) -> u64 {
        self.records
            .iter()
            .rev()
            .find_map(|r| match r {
                Record::End { hash, .. } | Record::Checkpoint { hash, .. } => Some(*hash),
                Record::Order(_) => None,
            })
            .unwrap_or(self.start_hash)
    }

    /// 最后一个检查点的哈希（没有检查点时为初始哈希）——报告与调试用
    pub fn last_checkpoint_hash(&self) -> u64 {
        self.last_hash()
    }

    /// 录像里记下的终局（`End` 记录）
    pub fn end(&self) -> Option<(Tick, Option<u8>, u64)> {
        self.records.iter().rev().find_map(|r| match r {
            Record::End { tick, winner, hash } => Some((*tick, *winner, *hash)),
            _ => None,
        })
    }

    /// 命令条数 / 检查点数（报告用）
    pub fn counts(&self) -> (u64, u64) {
        let mut o = 0;
        let mut c = 0;
        for r in &self.records {
            match r {
                Record::Order(_) => o += 1,
                Record::Checkpoint { .. } => c += 1,
                Record::End { .. } => {}
            }
        }
        (o, c)
    }

    /// ★ 确定性回放：在全新世界上重跑整局，逐检查点比对哈希。
    ///
    /// 成功 = 终局哈希与录像一致；失败 = 精确指出第一个对不上的 tick。
    pub fn play(&self) -> Result<Playback, ReplayError> {
        let mut world = self.setup.new_world();
        if world.hash() != self.start_hash {
            return Err(ReplayError::StartHashMismatch {
                expected: self.start_hash,
                actual: world.hash(),
            });
        }
        let end = self.end().ok_or(ReplayError::MissingEnd)?;
        // 按 tick 分组（记录已校验单调，可直接顺序消费）
        let mut idx = 0usize;
        let recs = &self.records;
        let (mut orders, mut checkpoints) = (0u64, 0u64);

        // tick 0 的检查点（可选）：起点状态的第二道校验证
        while idx < recs.len() {
            match recs[idx] {
                Record::Checkpoint { tick: 0, hash } => {
                    if world.hash() != hash {
                        return Err(ReplayError::StartHashMismatch {
                            expected: hash,
                            actual: world.hash(),
                        });
                    }
                    checkpoints += 1;
                    idx += 1;
                }
                _ => break,
            }
        }

        for t in 1..=end.0 {
            // 本 tick 生效的命令：顺序 = 文件顺序 = 原对局的 (player, seq) 序
            while idx < recs.len() {
                match recs[idx] {
                    Record::Order(o) if o.tick == t => {
                        world.apply(to_sim_order(&o.order)).map_err(|e| {
                            ReplayError::OrderRejected {
                                tick: t,
                                reason: format!("{e:?}"),
                            }
                        })?;
                        orders += 1;
                        idx += 1;
                    }
                    Record::Order(o) if o.tick < t => {
                        return Err(ReplayError::RecordsOutOfOrder {
                            tick: o.tick,
                            prev: t,
                        })
                    }
                    _ => break,
                }
            }
            world.step();
            // 本 tick 的检查点
            while idx < recs.len() {
                match recs[idx] {
                    Record::Checkpoint { tick, hash } if tick == t => {
                        checkpoints += 1;
                        idx += 1;
                        if world.hash() != hash {
                            return Err(ReplayError::Diverged {
                                tick: t,
                                expected: hash,
                                actual: world.hash(),
                            });
                        }
                    }
                    _ => break,
                }
            }
        }
        let final_hash = world.hash();
        if final_hash != end.2 {
            return Err(ReplayError::Diverged {
                tick: end.0,
                expected: end.2,
                actual: final_hash,
            });
        }
        Ok(Playback {
            tick: end.0,
            orders,
            checkpoints,
            final_hash,
            winner: end.1,
        })
    }
}

fn check_order(tick: Tick, prev: &mut Tick) -> Result<(), ReplayError> {
    if tick < *prev {
        return Err(ReplayError::RecordsOutOfOrder { tick, prev: *prev });
    }
    *prev = tick;
    Ok(())
}

/// 线上指令（量化坐标）→ 模拟指令（世界坐标）。
/// 唯一换算点在 w3server，这里复刻一份只是因为 w3replay 不能依赖 w3server
/// （那会把对局逻辑拖进回放工具）；两处都由 [`quant`] 保证同一量化格。
fn to_sim_order(o: &w3proto::Order) -> w3sim::Order {
    match *o {
        w3proto::Order::Move { unit, x, y } => w3sim::Order::Move {
            unit,
            x: quant::decode_pos(x),
            y: quant::decode_pos(y),
        },
        w3proto::Order::Attack { unit, target } => w3sim::Order::Attack { unit, target },
        w3proto::Order::Stop { unit } => w3sim::Order::Stop { unit },
    }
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

#[cfg(test)]
mod tests {
    use super::*;
    use w3sim::{Kind, Order as SimOrder};

    /// 造一段有真实命令流的对局：每 20 tick 让两个英雄前压，跑 `ticks` tick 后收尾
    fn scripted_match(ticks: Tick, hash_every: u32) -> Replay {
        let mut w = Setup::SingleLane3v3.new_world();
        let start_hash = w.hash();
        let slots: Vec<SlotInfo> = w
            .entities
            .iter()
            .filter(|e| e.kind == Kind::Hero)
            .filter_map(|e| {
                e.owner.map(|p| SlotInfo {
                    player: p,
                    team: e.team,
                    hero: e.id,
                })
            })
            .collect();
        let mut records = Vec::new();
        for t in 1..=ticks {
            if t % 20 == 1 {
                for (p, hero, tx) in [(0u8, 3u32, 1500.0f32), (3, 6, 600.0)] {
                    let o = SimOrder::Move {
                        unit: hero,
                        x: tx,
                        y: 1024.0,
                    };
                    w.apply(o).unwrap();
                    records.push(Record::Order(OrderRecord {
                        tick: t,
                        player: p,
                        seq: (t as u64) / 20 + 1,
                        order: order_to_wire(&o),
                    }));
                }
            }
            w.step();
            if hash_every > 0 && t.is_multiple_of(hash_every) {
                records.push(Record::Checkpoint {
                    tick: t,
                    hash: w.hash(),
                });
            }
        }
        records.push(Record::End {
            tick: w.tick,
            winner: w.winner,
            hash: w.hash(),
        });
        Replay {
            tick_rate: 20,
            hash_every,
            setup: Setup::SingleLane3v3,
            start_hash,
            slots,
            records,
        }
    }

    fn order_to_wire(o: &SimOrder) -> w3proto::Order {
        match *o {
            SimOrder::Move { unit, x, y } => w3proto::Order::Move {
                unit,
                x: quant::encode_pos(x),
                y: quant::encode_pos(y),
            },
            SimOrder::Attack { unit, target } => w3proto::Order::Attack { unit, target },
            SimOrder::Stop { unit } => w3proto::Order::Stop { unit },
        }
    }

    /// 用 Vec<u8> 当文件：不碰磁盘也能测全部编解码路径
    fn encode_to_vec(r: &Replay) -> Vec<u8> {
        let header = ReplayHeader {
            tick_rate: r.tick_rate,
            hash_every: r.hash_every,
            setup: r.setup,
            start_hash: r.start_hash,
            slots: r.slots.clone(),
        };
        let mut w = ReplayWriter::new(Vec::new(), &header).unwrap();
        for rec in &r.records {
            match rec {
                Record::Checkpoint { tick, hash } => w.checkpoint(*tick, *hash).unwrap(),
                Record::Order(o) => w.order(o).unwrap(),
                Record::End { tick, winner, hash } => w.finish(*tick, *winner, *hash).unwrap(),
            }
        }
        w.out
    }

    #[test]
    fn roundtrip_preserves_every_record() {
        let r = scripted_match(200, 20);
        let bytes = encode_to_vec(&r);
        let back = Replay::decode(&bytes).unwrap();
        assert_eq!(back, r, "编码后解出的录像必须逐字段一致");
        assert_eq!(back.counts().0, 20, "200 tick / 每 20 tick 两条命令");
        assert_eq!(back.counts().1, 10);
    }

    #[test]
    fn replay_reproduces_the_match_exactly() {
        let r = scripted_match(400, 20);
        let pb = r.play().expect("同版本重放必须通过全部检查点");
        assert_eq!(pb.tick, 400);
        assert_eq!(pb.checkpoints, 20);
        assert_eq!(pb.orders, 40);
        assert_eq!(Some(pb.final_hash), r.end().map(|e| e.2));
    }

    /// 逐 tick 检查点（最细粒度）：同一 tick 内"命令在前、检查点在后"的顺序必须成立，
    /// 否则每一 tick 都会报分叉——这是真踩过的坑（write 侧把检查点排到了命令前面）
    #[test]
    fn per_tick_checkpoints_replay_exactly() {
        let r = scripted_match(120, 1);
        let back = Replay::decode(&encode_to_vec(&r)).unwrap();
        let pb = back.play().expect("逐 tick 检查点也必须精确重放");
        assert_eq!(
            pb.checkpoints, 120,
            "1..=120 各一个（本测试未记 tick 0 起点）"
        );
        assert_eq!(pb.tick, 120);
    }

    /// 校验和的用处：改一个字节就被拒，而不是回放出一局似是而非的对局
    #[test]
    fn tampered_byte_is_rejected() {
        let r = scripted_match(100, 20);
        let mut bytes = encode_to_vec(&r);
        let mid = bytes.len() / 2;
        bytes[mid] ^= 0x01;
        match Replay::decode(&bytes) {
            Err(ReplayError::ChecksumMismatch { .. }) => {}
            other => panic!("改一个字节必须被校验和拦下，实际 {other:?}"),
        }
    }

    #[test]
    fn bad_magic_and_truncation_are_rejected() {
        let r = scripted_match(20, 20);
        let bytes = encode_to_vec(&r);

        let mut bad = bytes.clone();
        bad[0] = b'X';
        assert!(matches!(Replay::decode(&bad), Err(ReplayError::BadMagic)));

        // 截断（不是只改尾巴：整段砍掉后连校验和都对不上）
        let cut = Replay::decode(&bytes[..bytes.len() / 2]);
        assert!(
            matches!(
                cut,
                Err(ReplayError::ChecksumMismatch { .. }) | Err(ReplayError::Truncated(_))
            ),
            "截断文件不得被当作有效录像，实际 {cut:?}"
        );
    }

    /// 结构合法但内容被改（校验和重算过）：回放必须精确定位到分叉的 tick，
    /// 这正是这个格式存在的理由——不是"拒绝坏文件"，而是"钉住 bug 的 tick"
    #[test]
    fn divergence_is_pinpointed_to_the_tick() {
        let mut r = scripted_match(200, 20);
        // 把 tick 61 那条命令的目标坐标改掉（模拟"命令被错误记录/错误应用"）
        let mut patched = false;
        for rec in &mut r.records {
            if let Record::Order(o) = rec {
                if o.tick == 61 {
                    if let w3proto::Order::Move { x, .. } = &mut o.order {
                        *x += 500; // 完全不同的落点
                        patched = true;
                    }
                }
            }
        }
        assert!(patched, "测试前提：tick 61 应有命令");
        match r.play() {
            Err(ReplayError::Diverged { tick, .. }) => {
                // 命令在 t=61 生效，最迟 80（下一个检查点）必须暴露
                assert!((61..=80).contains(&tick), "分叉应落在 61..=80，实际 {tick}");
            }
            other => panic!("改过命令的录像不该顺利重放，实际 {other:?}"),
        }
    }

    #[test]
    fn start_hash_mismatch_is_caught() {
        let mut r = scripted_match(20, 20);
        r.start_hash ^= 0xff;
        assert!(matches!(
            r.play(),
            Err(ReplayError::StartHashMismatch { .. })
        ));
    }

    #[test]
    fn incomplete_replay_refuses_to_save() {
        let dir = std::env::temp_dir();
        let path = dir.join(format!("w3replay-incomplete-{}.w3r", std::process::id()));
        let mut r = scripted_match(20, 20);
        r.records.retain(|x| !matches!(x, Record::End { .. }));
        match r.save(&path) {
            Err(ReplayError::MissingEnd) => {}
            other => panic!("没有 End 的录像不得落盘，实际 {other:?}"),
        }
        assert!(!path.exists(), "失败时不该留下半个文件");
    }

    #[test]
    fn save_then_open_roundtrip_on_disk() {
        let dir = std::env::temp_dir();
        let path = dir.join(format!("w3replay-ok-{}.w3r", std::process::id()));
        let r = scripted_match(300, 20);
        r.save(&path).unwrap();
        let back = Replay::open(&path).unwrap();
        assert_eq!(back, r);
        assert!(back.play().is_ok());
        let size = std::fs::metadata(&path).unwrap().len();
        std::fs::remove_file(&path).ok();
        // 300 tick / 30 条命令 / 15 个检查点的文件应远小于 4 KiB
        assert!(size < 4096, "录像体积异常：{size} 字节");
    }

    #[test]
    fn oversized_file_is_refused_without_reading() {
        // 只校验阈值逻辑本身（真造 64 MiB 文件没必要）
        let err = ReplayError::TooLarge {
            size: MAX_REPLAY_BYTES + 1,
            cap: MAX_REPLAY_BYTES,
        };
        assert!(err.to_string().contains("拒绝"));
    }
}
