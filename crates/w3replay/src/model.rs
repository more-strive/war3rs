//! W3RP v1 的记录模型与错误词表：文件常量、Setup/槽位/记录/录像/回放结果
//! 的形状定义，以及 `Replay` 的纯查询面（不落盘、不重放——那分别在
//! writer/reader/playback 域）。

use thiserror::Error;
use w3proto::{EntityId, PlayerId, Tick};
use w3sim::World;

/// 文件魔数
pub const MAGIC: [u8; 4] = *b"W3RP";
/// 格式版本（改动布局时 +1，旧文件会被拒绝而不是误读）
pub const VERSION: u16 = 1;
/// 单个录像文件的字节上限（64 MiB）。一小时的 DotA 级对局也就几 MB
pub const MAX_REPLAY_BYTES: usize = 64 << 20;
/// 单文件记录条数上限（1e6 条命令 ≈ 13 小时满配额刷包，正常对局远低于此）
pub const MAX_RECORDS: usize = 1_000_000;

pub(crate) const TAG_CHECKPOINT: u8 = 0x01;
pub(crate) const TAG_ORDER: u8 = 0x02;
pub(crate) const TAG_END: u8 = 0x03;
pub(crate) const TAG_FOOTER: u8 = 0xFE;
pub(crate) const FOOTER_TRAILER: usize = 8; // 末 8 字节是校验和自身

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
    #[error("脚本局录像：世界由宿主组装链（serve --map 的装载+进场泵）重建，本回放器不持有该链——用 `w3cli replay <file> --map <地图> --game <安装目录>`")]
    ScriptedNeedsHost,
}

/// FNV-1a 64（与模拟层同款：同一族校验，便于人工对读）
#[derive(Debug, Clone)]
pub(crate) struct Fnv(pub(crate) u64);

impl Fnv {
    pub(crate) fn new() -> Self {
        Fnv(0xcbf29ce484222325)
    }
    pub(crate) fn feed(&mut self, bytes: &[u8]) {
        for &b in bytes {
            self.0 ^= b as u64;
            self.0 = self.0.wrapping_mul(0x100000001b3);
        }
    }
}

/// 录像的初始化方式（决定重放时怎么造世界）
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Setup {
    /// 自制单路 3v3（M3 验收图）
    SingleLane3v3,
    /// 自制单路 5v5（DoD 10 人局；组局刀起）
    SingleLane5v5,
    /// 真图脚本局（serve --map：装载链 + config/main + 英雄进场泵组装的
    /// 世界，如 6.83d）。世界无法由本 crate 重建（组装链在 w3cli 侧），
    /// 重放走 `w3cli replay --map --game` 的脚本驱动器
    ScriptedDota,
}

impl Setup {
    pub(crate) fn tag(self) -> u8 {
        match self {
            Setup::SingleLane3v3 => 1,
            Setup::SingleLane5v5 => 2,
            Setup::ScriptedDota => 3,
        }
    }

    pub(crate) fn from_tag(t: u8) -> Result<Self, ReplayError> {
        match t {
            1 => Ok(Setup::SingleLane3v3),
            2 => Ok(Setup::SingleLane5v5),
            3 => Ok(Setup::ScriptedDota),
            other => Err(ReplayError::UnknownSetup(other)),
        }
    }

    /// 按此设置造一个全新的世界（初始哈希必须与录像头一致）。
    /// 脚本局造不出：世界由宿主组装链重建（见 [`ReplayError::ScriptedNeedsHost`]）
    pub fn new_world(self) -> Result<World, ReplayError> {
        match self {
            Setup::SingleLane3v3 => Ok(World::new_single_lane_3v3()),
            Setup::SingleLane5v5 => Ok(World::new_single_lane_5v5()),
            Setup::ScriptedDota => Err(ReplayError::ScriptedNeedsHost),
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

impl Replay {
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
}
