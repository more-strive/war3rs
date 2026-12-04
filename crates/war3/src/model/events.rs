//! 模型事件、声音通知与声音发射器的记录及分节解析。

use super::nodes::parse_gen_object;
use super::reader::{f32_at, fixed_str_at, u32_at};
use super::tracks::read_key_track;
use super::{GenObject, KeyTrackF32, MdlxError};

/// 事件对象（EVTS：FUN_6f8387e0——gen 核+**恰一**尾子块（节记录界内：
/// KEVT 纯帧轨或未知跳段；真档 15 记录全 KEVT）；id 表注册 typeId
/// 0x70000000；越界「EventObject section overran read buffer.」）。
#[derive(Debug, Clone, PartialEq)]
pub struct EventObject {
    pub node: GenObject,
    /// KEVT（FUN_6f838740：`[count][globalSeqId]`+n×u32 时间帧，无值域）。
    pub event: Option<(u32, Vec<u32>)>,
}

/// 声音发射器（SNEM：FUN_6f83cf00——gen 核+恰一尾子块〔KSEK「sound
/// keys」整型值轨 FUN_6f83c930 或未知跳段〕；id 表注册 typeId
/// 0x40000000；**四档语料零样本**按体转录——合成面验证）。
#[derive(Debug, Clone, PartialEq)]
pub struct SoundEmitterNode {
    pub node: GenObject,
    /// KSEK（整型值族 FUN_6f83c930：dim1 字节模板同构、值域=int 按位承载）。
    pub sound: Option<KeyTrackF32>,
}

/// 声音通知（SNDS：FUN_6f83c390——定长 0x110 记录：`[路径 0x104][f32×2]
/// [u32]`；整除门「Invalid SNDX section detected in model --
/// nonintegral number of sounds.」〔原版 SNDX 讹拼在库〕；四档语料零样本
/// 按体转录）。
#[derive(Debug, Clone, PartialEq)]
pub struct SoundNotification {
    pub path: String,
    pub floats: [f32; 2],
    pub dword: u32,
}

/// EVTS 节（FUN_6f8387e0 转录：gen 核+恰一尾子块〔KEVT 或未知跳段〕）。
pub(super) fn parse_events(section: &[u8], out: &mut Vec<EventObject>) -> Result<(), MdlxError> {
    let mut p = 0usize;
    let len = section.len();
    while p < len {
        let node = parse_gen_object(section, &mut p, u32::from_le_bytes(*b"EVTS"))?;
        let mut event = None;
        // 恰一尾子块（原版 `if (local_8 < in_EDX)` 单读一门；真档全 KEVT）。
        if p + 4 <= len {
            let subtag = u32_at(section, p);
            p += 4;
            match subtag {
                // KEVT（0x5456454b：纯帧轨 [count][globalSeqId]+n×u32）。
                0x5456_454b => {
                    if p + 8 > len {
                        return Err(MdlxError::Truncated { offset: p });
                    }
                    let count = u32_at(section, p) as usize;
                    let global_seq_id = u32_at(section, p + 4);
                    p += 8;
                    if p + count * 4 > len {
                        return Err(MdlxError::Truncated { offset: p });
                    }
                    let mut times = Vec::with_capacity(count);
                    for _ in 0..count {
                        times.push(u32_at(section, p));
                        p += 4;
                    }
                    event = Some((global_seq_id, times));
                }
                _ => {
                    if p + 4 > len {
                        return Err(MdlxError::Truncated { offset: p });
                    }
                    let l = u32_at(section, p);
                    p += 4;
                    let want = l.wrapping_sub(4) as usize;
                    let skip = want.min(len - p);
                    p += skip;
                }
            }
        }
        out.push(EventObject { node, event });
    }
    Ok(())
}

/// SNDS 节（FUN_6f83c390 转录：定长 0x110 记录+整除门）。
pub(super) fn parse_sounds(
    section: &[u8],
    out: &mut Vec<SoundNotification>,
) -> Result<(), MdlxError> {
    if section.len() % 0x110 != 0 {
        return Err(MdlxError::NonIntegralSounds {
            length: section.len() as u32,
        });
    }
    let mut p = 0usize;
    while p < section.len() {
        let path = fixed_str_at(section, p, 0x104);
        let floats = [f32_at(section, p + 0x104), f32_at(section, p + 0x108)];
        let dword = u32_at(section, p + 0x10c);
        p += 0x110;
        out.push(SoundNotification {
            path,
            floats,
            dword,
        });
    }
    Ok(())
}

/// SNEM 节（FUN_6f83cf00 转录：gen 核+恰一尾子块〔KSEK 整型值轨或未知
/// 跳段〕——EVTS 同形；语料零样本）。
pub(super) fn parse_sound_emitters(
    section: &[u8],
    out: &mut Vec<SoundEmitterNode>,
) -> Result<(), MdlxError> {
    let mut p = 0usize;
    let len = section.len();
    while p < len {
        let node = parse_gen_object(section, &mut p, u32::from_le_bytes(*b"SNEM"))?;
        let mut sound = None;
        if p + 4 <= len {
            let subtag = u32_at(section, p);
            p += 4;
            match subtag {
                // KSEK（0x4b45534b：dim1 整型值轨——字节模板同构按位承载）。
                0x4b45_534b => {
                    let mut consumed = 0usize;
                    sound = Some(read_key_track(section, &mut p, &mut consumed, 1, subtag)?);
                }
                _ => {
                    if p + 4 > len {
                        return Err(MdlxError::Truncated { offset: p });
                    }
                    let l = u32_at(section, p);
                    p += 4;
                    let want = l.wrapping_sub(4) as usize;
                    let skip = want.min(len - p);
                    p += skip;
                }
            }
        }
        out.push(SoundEmitterNode { node, sound });
    }
    Ok(())
}
