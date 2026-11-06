//! RIFF/WAVE 走读（A0）：fmt tag / 声道 / 采样率 / 位深 + chunk 目录。
//!
//! 只解析结构不解码样本（PCM 解码归 A1）。War3 安装语料以 PCM（tag 1）
//! 为主流假设待 `audio scan` 实证——tag 名字表覆盖常见非 PCM 形，
//! 遇到未识 tag 只记目录不拒收（前向兼容，直方图点名）。

use std::fmt;

/// RIFF chunk 目录项：四字节 id + 声明长度
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChunkEntry {
    pub id: [u8; 4],
    pub size: u32,
}

/// 一份 WAV 的结构档案
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Wav {
    pub format_tag: u16,
    pub channels: u16,
    pub sample_rate: u32,
    pub byte_rate: u32,
    pub block_align: u16,
    pub bits_per_sample: u16,
    /// fmt 核心字段（16 字节）之后的载荷（cbSize 区），PCM 通常是 None
    pub fmt_extra: Option<Vec<u8>>,
    pub data_offset: usize,
    pub data_len: usize,
    /// chunk 走读目录（按文件序）
    pub chunks: Vec<ChunkEntry>,
    /// 未被任何 chunk 覆盖的尾部字节（RIFF 声明之外的残余 + 块对齐填充）。
    ///
    /// War3 语料里 99% 的 WAV 都带这个尾巴：MPQ 里存的是 **ADPCM 解码后的
    /// 整块对齐样本**，而 `data` 头声明的是原始样本数——多出的几十字节是
    /// 编码块的补齐，原版播放器只认 `data_len`，尾巴直接忽略（见 §5 记档）。
    pub trailing: usize,
}

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("不足 12 字节，不是 RIFF/WAVE（{0} 字节）")]
    TooShort(usize),
    #[error("magic 不是 RIFF：{0:?}")]
    NotRiff([u8; 4]),
    #[error("RIFF 类型不是 WAVE：{0:?}")]
    NotWave([u8; 4]),
    #[error("chunk {0:?} 声明 size {1} 越界（offset {2}，余 {3} 字节）")]
    ChunkOverflow([u8; 4], u32, usize, usize),
    #[error("缺 fmt chunk")]
    MissingFmt,
    #[error("缺 data chunk")]
    MissingData,
    #[error("fmt chunk 只有 {0} 字节，不足 16 字节核心字段")]
    FmtTooShort(usize),
}

impl fmt::Display for ChunkEntry {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}({})", String::from_utf8_lossy(&self.id), self.size)
    }
}

/// fmt tag 的通行证名字（直方图用；未识返回十六进制）
pub fn format_tag_name(tag: u16) -> String {
    match tag {
        1 => "PCM".to_string(),
        2 => "MS_ADPCM".to_string(),
        3 => "IEEE_FLOAT".to_string(),
        6 => "A_LAW".to_string(),
        7 => "MU_LAW".to_string(),
        0x11 => "IMA_ADPCM".to_string(),
        0x31 => "GSM610".to_string(),
        0x40 => "G721_ADPCM".to_string(),
        0x55 => "MP3".to_string(),
        0xFFFE => "EXTENSIBLE".to_string(),
        other => format!("0x{other:04X}"),
    }
}

fn u16le(d: &[u8], o: usize) -> u16 {
    u16::from_le_bytes([d[o], d[o + 1]])
}

fn u32le(d: &[u8], o: usize) -> u32 {
    u32::from_le_bytes([d[o], d[o + 1], d[o + 2], d[o + 3]])
}

/// 走读一份 WAV。chunk 目录全记；`fmt_extra` 只存不解释。
pub fn parse(data: &[u8]) -> Result<Wav, Error> {
    if data.len() < 12 {
        return Err(Error::TooShort(data.len()));
    }
    let magic: [u8; 4] = data[0..4].try_into().unwrap();
    if &magic != b"RIFF" {
        return Err(Error::NotRiff(magic));
    }
    // RIFF 声明长度只做参考：战3 语料里它与真实块覆盖范围并不总一致（块对齐
    // 填充、尾部垃圾），取信的是 chunk 走读结果，故这里不再用它算残余
    let _riff_size = u32le(data, 4);
    let wave: [u8; 4] = data[8..12].try_into().unwrap();
    if &wave != b"WAVE" {
        return Err(Error::NotWave(wave));
    }

    let mut wav = Wav {
        format_tag: 0,
        channels: 0,
        sample_rate: 0,
        byte_rate: 0,
        block_align: 0,
        bits_per_sample: 0,
        fmt_extra: None,
        data_offset: 0,
        data_len: 0,
        chunks: Vec::new(),
        trailing: 0,
    };
    let mut has_fmt = false;
    let mut has_data = false;

    let mut pos = 12usize;
    while pos + 8 <= data.len() {
        let id: [u8; 4] = data[pos..pos + 4].try_into().unwrap();
        let size = u32le(data, pos + 4);
        let body = pos + 8;
        if body + size as usize > data.len() {
            // fmt + data 已齐时，尾巴不是「待走的 chunk」而是编码块填充：
            // 战3 语料的 ADPCM 文件把整块对齐后的样本整段存进来，data 头只
            // 声明原始样本数，多出的几十字节落在 `data` 之后、RIFF 末尾之前。
            // 原版播放器只按 data_len 取样本，尾巴忽略——这里同样只记档不收
            // 拒（否则 3 882 条里 3 881 条会被判「chunk 乱码」）。
            // 数据还没读齐时的越界仍然是硬错（截断/坏档）。
            if has_fmt && has_data {
                break;
            }
            return Err(Error::ChunkOverflow(id, size, pos, data.len() - body));
        }
        wav.chunks.push(ChunkEntry { id, size });
        let body_end = body + size as usize;
        if &id == b"fmt " && !has_fmt {
            if size < 16 {
                return Err(Error::FmtTooShort(size as usize));
            }
            let f = body;
            wav.format_tag = u16le(data, f);
            wav.channels = u16le(data, f + 2);
            wav.sample_rate = u32le(data, f + 4);
            wav.byte_rate = u32le(data, f + 8);
            wav.block_align = u16le(data, f + 12);
            wav.bits_per_sample = u16le(data, f + 14);
            if size > 16 {
                wav.fmt_extra = Some(data[f + 16..body_end].to_vec());
            }
            has_fmt = true;
        } else if &id == b"data" && !has_data {
            wav.data_offset = body;
            wav.data_len = size as usize;
            has_data = true;
        }
        // RIFF 规则：奇数长度 chunk 后补 1 字节 pad
        pos = body_end + (size as usize & 1);
    }

    if !has_fmt {
        return Err(Error::MissingFmt);
    }
    if !has_data {
        return Err(Error::MissingData);
    }
    // 走读停在哪儿，哪儿之后就是没有归属的尾部（RIFF 声明外残余 + 块对齐
    // 填充）；干净文件 pos 恰在文件尾，记 0
    wav.trailing = data.len().saturating_sub(pos);
    Ok(wav)
}

#[cfg(test)]
mod tests;
