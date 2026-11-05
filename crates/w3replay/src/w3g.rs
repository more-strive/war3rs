//! w3g（原版 Warcraft III 录像）读取器——4.3 原版录像库回归的前置
//! （ADR-0007 决策 4 挂账）。种子面（`parse_seed`）出**游戏初始化种子**：
//! 宿主把它喂进 `SetRandomSeed`，配合 2.2b 的原版 PRNG parity 即可复现
//! 原版随机流；时间线面（[`parse_timeline`]，4.3 本体）出命令流包络。
//!
//! **勘误**（随本刀更正 ADR-0007 / rng.rs 措辞）：种子不在「0x1E 块」——
//! 0x1E 是 ≤1.02 的旧 TimeSlot id；种子在 **GameStartRecord（0x19）** 内的
//! RandomSeed dword（w3g 格式文档 v1.18 §4.10/4.12：「引擎初始化种子的
//! 最佳赌注」，custom 局 = 房主 war3.exe 运行毫秒数，ladder 局为服务器
//! 下发值）。TimeSlot 后的 0x22 块是逐帧校验/种子同步，非初始化种子。
//!
//! 格式要点（v1 头，patch ≥1.07——1.26 语料全此版）：
//! - 文件头 0x30 + 子头 0x14（'WAR3'/'W3XP'、版本、build、旗标、时长、
//!   CRC）；`header_size` 字段即首个压缩块偏移；
//! - 压缩块：{u16 压缩长, u16 解压长, u32 校验, zlib 流}×n，解压后拼接
//!   为连续流（与块边界无关）；逐块 Z_SYNC_FLUSH——流可能无终止块，
//!   读已冲刷数据即止；
//! - 启动记录序（§4.0，**总在首块**）：u32 未知(0x110) → 房主
//!   PlayerRecord(0x00) → GameName → null → EncodedString →
//!   PlayerCount/GameType/LanguageID → PlayerList(0x16×n，可无) →
//!   **GameStartRecord(0x19)**：{u16 数据长 n, u8 槽数 s, s×9B
//!   SlotRecord, u32 种子, u8 选择模式, u8 出生点数}，n = 9s + 7
//!   （官方录像 s=0 也满足）。
//!
//! 边界（假设档，真语料已入 testdata/replays 与本机 Logs，逐项定案中）：
//! - 只支持 v1 头（v0 = patch ≤1.06 语料，报错不猜）；
//! - 全块解压（`decompress_all`）：启动段总在块 0，ReplayData 跨块拼接
//!   （跨块玩家表的极端形态未见于真图）；
//! - PlayerRecord 附加数据按 size 字节 1（custom）/ 8（ladder）跳过，
//!   其他值报错；
//! - 0x19 之后的 ReplayData（TimeSlot/命令块/聊天/离场/校验）走读在
//!   [`timeline`]——命令块出**包络**（玩家/时刻/动作长）；动作负载逐
//!   id 切分（长度推断表，4.3 驱动刀前置）在 [`actions`]。

mod actions;
mod orders;
mod timeline;

use std::io::Read;

use thiserror::Error;

pub use actions::{
    action_name, parse_actions, walk_actions, TimedAction, W3gAction, W3gActionTimeline,
};
pub use orders::{order_of, ApmCounter, OrderInfo, OrderKind, SelectionTracker};
pub use timeline::{parse_timeline, ChatEntry, CommandBlock, W3gTimeline};

/// w3g 文件字节上限（与 W3RP 同档：一小时 DotA 级录像远低于此）
pub const MAX_W3G_BYTES: usize = 64 << 20;

/// 魔数："Warcraft III recorded game\x1a\0"（28 字节，§2.0）。
/// pub(crate)：desync 域测试的合成录像复用（w3g::tests 同源）
pub(crate) const MAGIC: &[u8; 28] = b"Warcraft III recorded game\x1a\0";
/// 单压缩块解压上限（§3.0：解压后 8k；留余量防恶意头）
const MAX_BLOCK_OUT: usize = 64 * 1024;

/// w3g 解析结果（最小面：种子 + 版本身份 + 开局三件）
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct W3gSeed {
    /// GameStartRecord RandomSeed——引擎初始化种子（喂 SetRandomSeed）
    pub seed: u32,
    /// 游戏版本（patch 1.xx，子头 dword）
    pub game_version: u32,
    /// build 号（子头 word；官方录像恒 0）
    pub build: u16,
    /// 槽位数（SlotRecord 条数；官方录像 0）
    pub slot_count: u8,
    /// SelectMode（0x00 自由组队 … 0xcc 天梯；§4.10）
    pub select_mode: u8,
    /// 出生点数（官方录像 0xCC）
    pub start_spot_count: u8,
}

/// w3g 解析错误
#[derive(Debug, Error, PartialEq)]
pub enum W3gError {
    #[error("不是 w3g 录像：魔数不符")]
    BadMagic,
    #[error("文件截断：{0}")]
    Truncated(&'static str),
    #[error("只支持 v1 头（patch ≥1.07）；实际 {0}")]
    UnsupportedHeaderVersion(u32),
    #[error("首个压缩块解压失败")]
    BlockDecompress,
    #[error("启动记录流损坏：{0}")]
    Malformed(&'static str),
    #[error("首块内无 GameStartRecord（0x19）——取不到种子")]
    NoGameStart,
    #[error("ReplayData 未知记录 id 0x{0:02X}")]
    UnknownRecord(u8),
    #[error("命令块内未知动作 id 0x{0:02X}")]
    UnknownAction(u8),
    #[error("超过字节上限 {MAX_W3G_BYTES}")]
    TooLarge,
}

/// 游标：解压后的启动记录流（§4.0 顺序走读）
struct Cursor<'a> {
    data: &'a [u8],
    pos: usize,
}

impl Cursor<'_> {
    fn u8(&mut self) -> Result<u8, W3gError> {
        let b = *self
            .data
            .get(self.pos)
            .ok_or(W3gError::Truncated("启动记录流短于期望"))?;
        self.pos += 1;
        Ok(b)
    }

    fn u16(&mut self) -> Result<u16, W3gError> {
        let lo = self.u8()? as u16;
        let hi = self.u8()? as u16;
        Ok(lo | hi << 8)
    }

    fn u32(&mut self) -> Result<u32, W3gError> {
        let lo = self.u16()? as u32;
        let hi = self.u16()? as u32;
        Ok(lo | hi << 16)
    }

    /// 跳过一个 null 终止字符串
    fn cstr(&mut self) -> Result<(), W3gError> {
        while self.u8()? != 0 {}
        Ok(())
    }

    /// 跳过 n 字节（越出流尾即截断；n 来自记录自述长，作数不作数由调用方定）
    fn skip(&mut self, n: usize) -> Result<(), W3gError> {
        if self.pos + n > self.data.len() {
            return Err(W3gError::Truncated("记录声明越出流尾"));
        }
        self.pos += n;
        Ok(())
    }
}

/// PlayerRecord（§4.1）：id + player id + 名字 cstr + 附加数据（1=custom /
/// 8=ladder，其他报错）。房主 id=0x00，PlayerList 条目 id=0x16
fn skip_player_record(c: &mut Cursor<'_>) -> Result<(), W3gError> {
    c.u8()?; // RecordID（0x00/0x16）
    c.u8()?; // PlayerID
    c.cstr()?; // PlayerName
    match c.u8()? {
        1 => {
            c.u8()?; // custom：1 个 null 字节
        }
        8 => {
            for _ in 0..8 {
                c.u8()?;
            }
        }
        _ => return Err(W3gError::Malformed("PlayerRecord 附加数据长度非 1/8")),
    }
    Ok(())
}

/// 从完整文件字节解析游戏初始化种子（走读路径见模块注释）
pub fn parse_seed(data: &[u8]) -> Result<W3gSeed, W3gError> {
    let (header_size, blocks, game_version, build) = header(data)?;
    let stream = decompress_all(data, header_size, blocks)?;
    let (seed, _) = walk_startup(&stream, game_version, build)?;
    Ok(seed)
}

/// v1 头解析：`(首块偏移, 压缩块数, 游戏版本, build)`（字段偏移见 §2.0/2.2）
fn header(data: &[u8]) -> Result<(usize, usize, u32, u16), W3gError> {
    if data.len() > MAX_W3G_BYTES {
        return Err(W3gError::TooLarge);
    }
    if data.len() < 0x44 || &data[..28] != MAGIC {
        return Err(W3gError::BadMagic);
    }
    let header_size = u32::from_le_bytes(data[0x1C..0x20].try_into().unwrap()) as usize;
    let header_version = u32::from_le_bytes(data[0x24..0x28].try_into().unwrap());
    if header_version != 1 {
        return Err(W3gError::UnsupportedHeaderVersion(header_version));
    }
    let blocks = u32::from_le_bytes(data[0x2C..0x30].try_into().unwrap()) as usize;
    if blocks == 0 {
        return Err(W3gError::Truncated("压缩块数为 0"));
    }
    // 子头（§2.2）：'WAR3'/'W3XP' + 版本 dword + build word
    let game_version = u32::from_le_bytes(data[0x34..0x38].try_into().unwrap());
    let build = u16::from_le_bytes(data[0x38..0x3A].try_into().unwrap());
    Ok((header_size, blocks, game_version, build))
}

/// 全量解压：走完 blocks 个压缩块，拼接为连续流（ReplayData 与块边界无关）
pub(super) fn decompress_all(
    data: &[u8],
    header_size: usize,
    blocks: usize,
) -> Result<Vec<u8>, W3gError> {
    let mut out = Vec::new();
    let mut pos = header_size;
    for _ in 0..blocks {
        if pos_bad(pos, data.len()) {
            return Err(W3gError::Truncated("压缩块头越界"));
        }
        let csize = u16::from_le_bytes(data[pos..pos + 2].try_into().unwrap()) as usize;
        let dsize = u16::from_le_bytes(data[pos + 2..pos + 4].try_into().unwrap()) as usize;
        if dsize > MAX_BLOCK_OUT || pos + 8 + csize > data.len() {
            return Err(W3gError::Truncated("压缩块声明越界"));
        }
        if out.len() + dsize > MAX_W3G_BYTES {
            return Err(W3gError::TooLarge);
        }
        // 读满 dsize 即止：逐块独立 zlib 流，Z_SYNC_FLUSH 可无终止块（§3.0）
        let mut buf = vec![0u8; dsize];
        flate2::read::ZlibDecoder::new(&data[pos + 8..pos + 8 + csize])
            .read_exact(&mut buf)
            .map_err(|_| W3gError::BlockDecompress)?;
        out.extend_from_slice(&buf);
        pos += 8 + csize;
    }
    Ok(out)
}

/// 块头 8 字节是否完整落在文件内
fn pos_bad(pos: usize, len: usize) -> bool {
    pos + 8 > len
}

/// 走读启动记录流（§4.0 顺序）至 GameStartRecord，取种子与开局三件；
/// 返回 `(种子, ReplayData 起点偏移)`
pub(super) fn walk_startup(
    stream: &[u8],
    game_version: u32,
    build: u16,
) -> Result<(W3gSeed, usize), W3gError> {
    let mut c = Cursor {
        data: stream,
        pos: 0,
    };
    c.u32()?; // 未知 0x00000110
    skip_player_record(&mut c)?; // 房主（id 0x00）
    c.cstr()?; // GameName
    c.u8()?; // null 分隔
    c.cstr()?; // EncodedString（GameSettings + 图名/房主名，整体跳过）
    c.u32()?; // PlayerCount
    c.u32()?; // GameType
    c.u32()?; // LanguageID
    while c.data.get(c.pos).copied() == Some(0x16) {
        skip_player_record(&mut c)?;
        c.u32()?; // PlayerList 条目尾的未知 dword
    }
    if c.u8()? != 0x19 {
        return Err(W3gError::Malformed("PlayerList 后不是 GameStartRecord"));
    }
    let n = c.u16()? as usize;
    let slots = c.u8()? as usize;
    if n != slots * 9 + 7 {
        return Err(W3gError::Malformed("GameStartRecord 长度与槽数不符"));
    }
    for _ in 0..slots * 9 {
        c.u8()?;
    }
    let seed = c.u32()?;
    let select_mode = c.u8()?;
    let start_spot_count = c.u8()?;
    Ok((
        W3gSeed {
            seed,
            game_version,
            build,
            slot_count: slots as u8,
            select_mode,
            start_spot_count,
        },
        c.pos,
    ))
}

#[cfg(test)]
// pub(crate)：desync 域测试复用启动段构造器（timeline::tests 同款先例）
pub(crate) mod tests;
