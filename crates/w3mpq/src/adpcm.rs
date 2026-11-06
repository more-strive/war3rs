//! MPQ WAVE 专用 ADPCM 解码（mask 0x40 mono / 0x80 stereo）。
//!
//! 蓝本 StormLib `src/adpcm/adpcm.cpp`（Tom Amigo 原型）。**不是标准 IMA
//! ADPCM**：每个编码样本占一整字节（6 位幅值 + 符号位 0x40），另有两种
//! 标记字节——0x80 步进索引减 1（重复上一预测样本）、0x81 步进 +8（同
//! 声道续行）；步进调整表是 32 项（按 `样本 & 0x1F` 索引）；初始步进索引
//! **0x2C**（非标）。流头：`[0x00][BitShift]` + 每声道初始样本 i16。

use crate::error::{MpqError, Result};

/// 初始步进索引（storm.dll 非标值）
const INITIAL_STEP_INDEX: usize = 0x2C;
/// 步进索引钳制上限
const MAX_STEP_INDEX: usize = 0x58;

/// 步进调整表（32 项，按 EncodedSample & 0x1F 索引——与标准 IMA 的 16 项表不同族）
const NEXT_STEP: [i32; 32] = [
    -1, 0, -1, 4, -1, 2, -1, 6, -1, 1, -1, 5, -1, 3, -1, 7, -1, 1, -1, 5, -1, 3, -1, 7, -1, 2, -1,
    4, -1, 6, -1, 8,
];

/// 步长表（89 项，与标准 IMA 同表）
const STEP_SIZE: [i32; 89] = [
    7, 8, 9, 10, 11, 12, 13, 14, 16, 17, 19, 21, 23, 25, 28, 31, 34, 37, 41, 45, 50, 55, 60, 66,
    73, 80, 88, 97, 107, 118, 130, 143, 157, 173, 190, 209, 230, 253, 279, 307, 337, 371, 408, 449,
    494, 544, 598, 658, 724, 796, 876, 963, 1060, 1166, 1282, 1411, 1552, 1707, 1878, 2066, 2272,
    2499, 2749, 3024, 3327, 3660, 4026, 4428, 4871, 5358, 5894, 6484, 7132, 7845, 8630, 9493,
    10442, 11487, 12635, 13899, 15289, 16818, 18500, 20350, 22385, 24623, 27086, 29794, 32767,
];

fn clamp_i16(v: i32) -> i16 {
    v.clamp(i16::MIN as i32, i16::MAX as i32) as i16
}

/// 解码一个普通样本：幅值位累加步长差分，符号位定方向
fn decode_sample(predicted: i32, encoded: u8, step_size: i32, base_diff: i32) -> i32 {
    let mut diff = base_diff;
    if encoded & 0x01 != 0 {
        diff += step_size;
    }
    if encoded & 0x02 != 0 {
        diff += step_size >> 1;
    }
    if encoded & 0x04 != 0 {
        diff += step_size >> 2;
    }
    if encoded & 0x08 != 0 {
        diff += step_size >> 3;
    }
    if encoded & 0x10 != 0 {
        diff += step_size >> 4;
    }
    if encoded & 0x20 != 0 {
        diff += step_size >> 5;
    }
    if encoded & 0x40 != 0 {
        predicted - diff
    } else {
        predicted + diff
    }
}

/// 解码一条 ADPCM 流。`channels` = 1（mono）/ 2（stereo）；返回 i16 PCM 样本字节。
pub fn decompress(input: &[u8], channels: usize) -> Result<Vec<u8>> {
    if channels != 1 && channels != 2 {
        return Err(MpqError::UnsupportedCompression(
            channels as u8,
            "ADPCM 声道数",
        ));
    }
    // 流头：[0x00][BitShift] + 每声道初始样本
    if input.len() < 2 + 2 * channels {
        return Err(MpqError::Corrupt("ADPCM 流过短（流头不完整）".into()));
    }
    let bit_shift = input[1] as u32;
    // 移位宽度硬界（fuzz 抓获，2026-11-06）：BitShift 是裸字节（0..=255），
    // ≥32 直接喂 `>>` 会 panic；C 蓝本在 x86 上被硬件掩成 5 位静默吞掉。
    // 真语料恒小值（A1 语料档 =2），越界 = 坏流/错 key——显式报错。
    if bit_shift > 31 {
        return Err(MpqError::Corrupt(
            "ADPCM BitShift 越界（坏流或错 key）".into(),
        ));
    }

    let mut pos = 2usize;
    let mut predicted = [0i32; 2];
    let mut step_index = [INITIAL_STEP_INDEX; 2];
    let mut out: Vec<u8> = Vec::with_capacity(input.len() * 2);
    for predicted_ch in predicted.iter_mut().take(channels) {
        let sample = i16::from_le_bytes([input[pos], input[pos + 1]]);
        pos += 2;
        *predicted_ch = sample as i32;
        out.extend_from_slice(&sample.to_le_bytes());
    }

    let mut channel = channels - 1;
    while pos < input.len() {
        let encoded = input[pos];
        pos += 1;
        // 双声道样本轮转
        channel = (channel + 1) % channels;

        if encoded == 0x80 {
            // 步进 -1：重复上一预测样本
            if step_index[channel] != 0 {
                step_index[channel] -= 1;
            }
            out.extend_from_slice(&clamp_i16(predicted[channel]).to_le_bytes());
        } else if encoded == 0x81 {
            // 步进 +8：同声道续行（先翻转再翻转回来）
            step_index[channel] = (step_index[channel] + 8).min(MAX_STEP_INDEX);
            if channels == 2 {
                channel = (channel + 1) % channels;
            }
        } else {
            let step_size = STEP_SIZE[step_index[channel]];
            let decoded = decode_sample(
                predicted[channel],
                encoded,
                step_size,
                step_size >> bit_shift,
            );
            predicted[channel] = clamp_i16(decoded) as i32;
            out.extend_from_slice(&clamp_i16(predicted[channel]).to_le_bytes());
            let next = step_index[channel] as i32 + NEXT_STEP[(encoded & 0x1F) as usize];
            step_index[channel] = next.clamp(0, MAX_STEP_INDEX as i32) as usize;
        }
    }
    Ok(out)
}

#[cfg(test)]
mod tests;
