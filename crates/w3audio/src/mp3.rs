//! MP3 帧走读（A0）：ID3v2 跳过 + 帧头直方图，逐帧「恰好耗尽」校验。
//!
//! 只走读不重建样本（解码归 A2）。帧长公式按版本分档：
//! Layer III MPEG1 = 144·br/sr、MPEG2/2.5 = 72·br/sr（+padding）；
//! Layer II 同 III；Layer I = (12·br/sr + pad)·4。尾部不足
//! [`TRAILING_MAX`] 的不成帧残余（ID3v1 "TAG" / 零垫）记 `trailing`
//! 不算失败；成帧区大片同步丢失报错点名（mdx scan 同款纪律——
//! 静默吞错会掩盖格式误判）。

use std::collections::BTreeMap;

/// 一份 MP3 的帧走读档案（分布以「帧数」计数）
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Mp3Info {
    /// ID3v2 头总长（含 10 字节头；无则 0）
    pub id3v2_len: usize,
    pub frames: usize,
    /// MPEG 版本 → 帧数（"MPEG1"/"MPEG2"/"MPEG2.5"）
    pub versions: BTreeMap<&'static str, usize>,
    /// 层 → 帧数（"Layer I"/"Layer II"/"Layer III"）
    pub layers: BTreeMap<&'static str, usize>,
    /// 采样率 → 帧数
    pub sample_rates: BTreeMap<u32, usize>,
    /// 声道式 → 帧数（立体声/联合立体声/双声道/单声道）
    pub channel_modes: BTreeMap<&'static str, usize>,
    /// 比特率（kbps）→ 帧数
    pub bitrates: BTreeMap<u32, usize>,
    /// 尾部无法成帧的残余字节数
    pub trailing: usize,
}

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("不足 {0} 字节，不可能是 MP3")]
    TooShort(usize),
    #[error("ID3v2 头声明长度 {0} 越界（余 {1} 字节）")]
    Id3Overflow(usize, usize),
    #[error("帧同步丢失 @offset {0}（字节 {1:#04x} {2:#04x}，余 {3} 字节）")]
    SyncLost(usize, u8, u8, usize),
    #[error("帧头保留位 @offset {0}：version_bits={1:02b} layer_bits={2:02b} bitrate_idx={3} sr_idx={4}")]
    ReservedHeader(usize, u8, u8, u8, u8),
    #[error("帧 @offset {0} 长度 {1} 越界（余 {2} 字节）")]
    FrameOverflow(usize, usize, usize),
}

// 比特率表（kbps，idx 0/15 = 自由/保留 → 报错不走这里）。
// MPEG1：L3 专用表 + L1/L2 共表；MPEG2/2.5：L2/L3 共表 + L1 专用表。
const BITRATE_L3_V1: [u32; 16] = [
    0, 32, 40, 48, 56, 64, 80, 96, 112, 128, 160, 192, 224, 256, 320, 0,
];
const BITRATE_L12_V1: [u32; 16] = [
    0, 32, 64, 96, 128, 160, 192, 224, 256, 288, 320, 352, 384, 416, 448, 0,
];
const BITRATE_L23_V2: [u32; 16] = [
    0, 8, 16, 24, 32, 40, 48, 56, 64, 80, 96, 112, 128, 144, 160, 0,
];
const BITRATE_L1_V2: [u32; 16] = [
    0, 32, 48, 56, 64, 80, 96, 112, 128, 144, 160, 176, 192, 224, 256, 0,
];

// 采样率表按版本三档（idx 3 = 保留 → 报错）
const SR_MPEG1: [u32; 4] = [44100, 48000, 32000, 0];
const SR_MPEG2: [u32; 4] = [22050, 24000, 16000, 0];
const SR_MPEG2_5: [u32; 4] = [11025, 12000, 8000, 0];

const MODES: [&str; 4] = ["立体声", "联合立体声", "双声道", "单声道"];
/// 尾部不成帧残余的容忍上限：超过它仍无有效帧头 = 同步丢失（非尾巴）。
/// 取值依据：最长帧（L1 32 kbps·32 kHz ≈ 576）+ ID3v1 尾 128 + 富余。
const TRAILING_MAX: usize = 800;

struct FrameHead {
    version: &'static str,
    layer: &'static str,
    sample_rate: u32,
    bitrate: u32,
    /// 帧总长（含 4 字节头）
    frame_len: usize,
}

fn frame_head(b: &[u8], offset: usize) -> Result<FrameHead, Error> {
    let (b0, b1, b2) = (b[offset], b[offset + 1], b[offset + 2]);
    if b0 != 0xFF || b1 & 0xE0 != 0xE0 {
        let b1n = b.get(offset + 1).copied().unwrap_or(0);
        return Err(Error::SyncLost(offset, b0, b1n, b.len() - offset));
    }
    let version_bits = (b1 >> 3) & 0b11;
    let layer_bits = (b1 >> 1) & 0b11;
    let bitrate_idx = b2 >> 4;
    let sr_idx = (b2 >> 2) & 0b11;
    if version_bits == 0b01
        || layer_bits == 0b00
        || bitrate_idx == 0
        || bitrate_idx == 15
        || sr_idx == 3
    {
        return Err(Error::ReservedHeader(
            offset,
            version_bits,
            layer_bits,
            bitrate_idx,
            sr_idx,
        ));
    }
    let padding = (b2 & 0b10 != 0) as usize;

    let (version, sample_rate, is_v1) = match version_bits {
        0b11 => ("MPEG1", SR_MPEG1[sr_idx as usize], true),
        0b10 => ("MPEG2", SR_MPEG2[sr_idx as usize], false),
        _ => ("MPEG2.5", SR_MPEG2_5[sr_idx as usize], false),
    };
    // (层名, 比特率, 每帧时长系数)：L3 按版本分 144/72，L2 恒 144，
    // L1 是 12·4 采样成帧、长度单位不同
    let (layer, bitrate, frame_len) = match layer_bits {
        0b01 => {
            let br = if is_v1 { BITRATE_L3_V1 } else { BITRATE_L23_V2 }[bitrate_idx as usize];
            let unit = if is_v1 { 144 } else { 72 };
            let len = unit * br * 1000 / sample_rate + padding as u32;
            ("Layer III", br, len as usize)
        }
        0b10 => {
            let br = if is_v1 {
                BITRATE_L12_V1
            } else {
                BITRATE_L23_V2
            }[bitrate_idx as usize];
            let len = 144 * br * 1000 / sample_rate + padding as u32;
            ("Layer II", br, len as usize)
        }
        _ => {
            let br = if is_v1 { BITRATE_L12_V1 } else { BITRATE_L1_V2 }[bitrate_idx as usize];
            let len = (12 * br * 1000 / sample_rate + padding as u32) * 4;
            ("Layer I", br, len as usize)
        }
    };
    Ok(FrameHead {
        version,
        layer,
        sample_rate,
        bitrate,
        frame_len,
    })
}

/// ID3v2 头总长（10 字节头：`ID3` ver ver flags size⁴——size 是 syncsafe，每字节低 7 位）
fn id3v2_len(data: &[u8]) -> Result<usize, Error> {
    if data.len() < 10 {
        return Err(Error::TooShort(data.len()));
    }
    let size = data[6..10]
        .iter()
        .fold(0usize, |acc, b| (acc << 7) | (b & 0x7F) as usize);
    let total = 10 + size;
    if total >= data.len() {
        return Err(Error::Id3Overflow(total, data.len()));
    }
    Ok(total)
}

/// 走读一份 MP3：逐帧消费到尾，尾部残余 ≤ [`TRAILING_MAX`] 记 trailing。
pub fn probe(data: &[u8]) -> Result<Mp3Info, Error> {
    if data.len() < 4 {
        return Err(Error::TooShort(data.len()));
    }
    let mut info = Mp3Info::default();
    let mut pos = 0usize;
    if &data[0..3] == b"ID3" {
        pos = id3v2_len(data)?;
        info.id3v2_len = pos;
    }

    loop {
        let remaining = data.len() - pos;
        if remaining == 0 {
            break;
        }
        if remaining < 4 {
            // 1..=3 字节的尾巴恒在容忍域内（不足一个帧头）
            info.trailing = remaining;
            break;
        }
        let (b0, b1) = (data[pos], data[pos + 1]);
        if b0 != 0xFF || b1 & 0xE0 != 0xE0 {
            // 无有效帧头：短尾（TAG/零垫）收进 trailing；大片不成帧 = 同步丢失
            if remaining <= TRAILING_MAX {
                info.trailing = remaining;
                break;
            }
            return Err(Error::SyncLost(pos, b0, b1, remaining));
        }
        let head = frame_head(data, pos)?;
        if pos + head.frame_len > data.len() {
            return Err(Error::FrameOverflow(pos, head.frame_len, data.len() - pos));
        }
        info.frames += 1;
        *info.versions.entry(head.version).or_default() += 1;
        *info.layers.entry(head.layer).or_default() += 1;
        *info.sample_rates.entry(head.sample_rate).or_default() += 1;
        *info
            .channel_modes
            .entry(MODES[(data[pos + 3] >> 6) as usize])
            .or_default() += 1;
        *info.bitrates.entry(head.bitrate).or_default() += 1;
        pos += head.frame_len;
    }
    Ok(info)
}

#[cfg(test)]
mod tests;
