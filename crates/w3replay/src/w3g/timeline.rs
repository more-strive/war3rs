//! 4.3 本体 v1：w3g 命令流时间线（ReplayData 走读）。
//!
//! 0x19 GameStartRecord 之后是逐帧记录流（§5），本模块按自述长度走读：
//! - **TimeSlot（0x1F）**：{u16 长 n, u16 时间增量, n-2 字节命令块串}；
//!   命令块 {u8 玩家, u16 动作长, 动作字节}——时刻取所在 TimeSlot 累计值；
//! - **Chat（0x20）**：{u8 玩家, u16 长 n, 载荷 n 字节}——**id 后先 u8 玩家
//!   再 u16 长**（格式文档写 {u16 长, u8 玩家}，真语料实证顺序相反）；
//!   载荷 = `20 xx 00 00 [00]` 前缀（玩家聊天 5B / 系统消息 4B，三样本
//!   定案）+ 文本 cstr；文本容非 UTF-8 字节；
//! - **Checksum（0x22）**：{u8 恒 4, u32 校验}——**长度字段是 u8 不是
//!   u16**（真语料实证：恒 `22 04`+4 字节；格式文档此处与 0x1F/0x20 的
//!   u16 不同构，是野外坑）；
//! - **LeaveGame（0x17）**：定长 14 字节（单样本定帧、全语料走通佐证；
//!   离场玩家归属与字段语义不猜——假设档）；
//! - **零垫尾**：末记录后可跟全零垫尾（真语料实证）——遇 id 0x00 且余下
//!   全零即收束，余下非全零则报 `UnknownRecord`；
//! - **0x1A/0x1B/0x1C**：{u32} 定长 5 字节——真语料实证首个 TimeSlot 前
//!   成串出现（匹配局 3 条全出，普通局可无），语义未定案只计数；
//! - **0x1E**：≤1.02 残留的空 TimeSlot，按长跳过不动时钟；
//! - 未知 id → [`W3gError::UnknownRecord`]。1.26 真语料（testdata/replays
//!   + 本机 Logs/09Game/LastReplay 共 40+ 局）定案上述七类；撞新 id 即数据说话。
//!
//! 命令块只出**包络**（玩家/时刻/动作长）：动作负载的逐 id 切分在
//! [`actions`](super::actions)（长度表 + 整文件 [`walk_actions`]）。

use super::{Cursor, W3gError, W3gSeed};

/// 一条玩家命令块（TimeSlot 内）：动作字节的时刻与归属
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CommandBlock {
    /// 所在 TimeSlot 的累计时刻（毫秒）
    pub ms: u32,
    /// 玩家槽
    pub player: u8,
    /// 动作负载字节数
    pub action_len: u16,
}

/// 一条聊天记录（0x20）
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChatEntry {
    /// id 后的 u8——玩家槽（真语料与邻命令块玩家互证）
    pub player: u8,
    /// 载荷前缀后的 cstr（玩家聊天 5B 前缀 / 系统消息 4B——按前导零自适应），UTF-8 宽松解码
    pub text: String,
}

/// 命令流时间线：种子 + 命令块包络 + 聊天 + 事件计数
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct W3gTimeline {
    pub seed: W3gSeed,
    /// 最后 TimeSlot 的累计时刻（毫秒）
    pub end_ms: u32,
    pub commands: Vec<CommandBlock>,
    pub chat: Vec<ChatEntry>,
    /// LeaveGame（0x17）次数
    pub leave_count: usize,
    /// Checksum（0x22）次数
    pub checksum_count: usize,
    /// 0x1A/0x1B/0x1C 尾记录总出现次数（语义未定案）
    pub tail_count: usize,
}

/// 记录走读产物（[`parse_timeline`] 与 [`walk_actions`](super::actions::walk_actions)
/// 共用同一次走读：包络给时间线，字节区间给动作解码）
pub(super) struct StreamWalk {
    pub end_ms: u32,
    pub chat: Vec<ChatEntry>,
    pub leave_count: usize,
    pub checksum_count: usize,
    pub tail_count: usize,
    /// (时刻, 玩家, 动作字节在流内的区间)
    pub commands: Vec<(u32, u8, std::ops::Range<usize>)>,
}

/// ReplayData 走读：0x19 之后按自述长度逐记录推进（记录面见模块注释）
pub(super) fn walk_stream(stream: &[u8], replay_pos: usize) -> Result<StreamWalk, W3gError> {
    let mut c = Cursor {
        data: stream,
        pos: replay_pos,
    };
    let mut ms = 0u32;
    let mut commands = Vec::new();
    let mut chat = Vec::new();
    let mut leave_count = 0usize;
    let mut checksum_count = 0usize;
    let mut tail_count = 0usize;
    while c.pos < stream.len() {
        let id = c.u8()?;
        match id {
            // 尾记录：id + u32 定长（真语料实证，无长度前缀）
            0x1A..=0x1C => {
                tail_count += 1;
                c.skip(4)?;
            }
            // Checksum：u8 恒 4 + u32（长度字段 u8——真语料实证的野外坑）
            0x22 => {
                let n = c.u8()? as usize;
                if n != 4 {
                    return Err(W3gError::Malformed("Checksum 长度非 4"));
                }
                checksum_count += 1;
                c.skip(4)?;
            }
            other => match other {
                // TimeSlot：{u16 n, u16 时间增量, n-2 字节命令块串}（块长自限于段内）
                0x1F => {
                    let n = c.u16()? as usize;
                    if n < 2 {
                        return Err(W3gError::Malformed("TimeSlot 长度小于 2"));
                    }
                    ms = ms.saturating_add(c.u16()? as u32);
                    let end = c.pos + (n - 2);
                    // 段端钳在流内（与 Chat 分支同款）：自述 n 越出解压流时，
                    // 末块若恰好排满越界段，循环会在流外正常退出、Ok 带回
                    // 越界 span——walk_actions 切片即 panic（fuzz 真语料
                    // 深跑实抓的区间守卫缺口，第一百零五刀）
                    if end > stream.len() {
                        return Err(W3gError::Malformed("TimeSlot 段越出解压流"));
                    }
                    while c.pos < end {
                        let player = c.u8()?;
                        let len = c.u16()? as usize;
                        if c.pos + len > end {
                            return Err(W3gError::Malformed("命令块长越出 TimeSlot"));
                        }
                        commands.push((ms, player, c.pos..c.pos + len));
                        c.pos += len;
                    }
                }
                // 聊天：{u8 玩家, u16 n} + 载荷（前缀 4~5B，见 ChatEntry 注）
                0x20 => {
                    let player = c.u8()?;
                    let n = c.u16()? as usize;
                    let seg_end = c.pos + n;
                    if n < 5 || seg_end > stream.len() {
                        return Err(W3gError::Malformed("Chat 段长非法"));
                    }
                    let bytes = &stream[c.pos..seg_end];
                    // 三样本定案：载荷 = `20 xx 00 00 [00] 文本\0`——前 4B
                    // 前缀后去前导零再切首个零，玩家/系统聊天两形通吃
                    let text = bytes[4..]
                        .iter()
                        .skip_while(|&&b| b == 0)
                        .copied()
                        .take_while(|&b| b != 0)
                        .collect::<Vec<_>>();
                    chat.push(ChatEntry {
                        player,
                        text: String::from_utf8_lossy(&text).into_owned(),
                    });
                    c.pos = seg_end;
                }
                // LeaveGame：定长 14B（id + 13），字段语义不猜
                0x17 => {
                    leave_count += 1;
                    c.skip(13)?;
                }
                // ≤1.02 残留空 TimeSlot：{u16 长}——按长跳过，不动时钟
                0x1E => {
                    let n = c.u16()? as usize;
                    c.skip(n)?;
                }
                // 零垫尾：余下全零即 EOF（真语料实证）；有杂即布局漂移
                0x00 => {
                    if stream[c.pos..].iter().all(|&b| b == 0) {
                        break;
                    }
                    return Err(W3gError::UnknownRecord(0));
                }
                unknown => return Err(W3gError::UnknownRecord(unknown)),
            },
        }
    }
    Ok(StreamWalk {
        end_ms: ms,
        chat,
        leave_count,
        checksum_count,
        tail_count,
        commands,
    })
}

/// 从完整文件字节解析命令流时间线（头 + 全块解压 + 启动段 + ReplayData 走读）
pub fn parse_timeline(data: &[u8]) -> Result<W3gTimeline, W3gError> {
    let (header_size, blocks, game_version, build) = super::header(data)?;
    let stream = super::decompress_all(data, header_size, blocks)?;
    let (seed, replay_pos) = super::walk_startup(&stream, game_version, build)?;
    let walk = walk_stream(&stream, replay_pos)?;
    Ok(W3gTimeline {
        seed,
        end_ms: walk.end_ms,
        commands: walk
            .commands
            .iter()
            .map(|&(ms, player, ref span)| CommandBlock {
                ms,
                player,
                action_len: (span.end - span.start) as u16,
            })
            .collect(),
        chat: walk.chat,
        leave_count: walk.leave_count,
        checksum_count: walk.checksum_count,
        tail_count: walk.tail_count,
    })
}

#[cfg(test)]
mod tests;
