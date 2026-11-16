//! 标记位 `0x40`/`0x80`：Storm 自有 ADPCM 解码（单通道/双通道）。
//!
//! 证据锚：docs/evidence/e0237.md 事实②（算法体转录 + 语料验证）、
//! docs/evidence/e0182.md 事实①（`FUN_15015820` 全解码、步长表/索引表的 dump 断言）。
//!
//! ## 流形状（`FUN_15015820`，`ret 0xc`）
//!
//! ```text
//! +0    0x00          首字节恒零（压缩器 `WriteByteSample(0)`，解码侧不查）
//! +1    位移量         压缩级别−1；真档语料恒 4
//! +2    预测值[0]      i16 LE，同时作为第 0 个输出样本
//! +4    预测值[1]      i16 LE（仅 0x80 双通道）
//! +..   控制字节序列    见下
//! ```
//!
//! 步长索引**不入流**：每通道初值恒 [`INITIAL_STEP_INDEX`]（`0x2c`），上限
//! [`MAX_STEP_INDEX`]（`0x58`）。控制字节按 bit7 二分（`test bl,bl / jns`）：
//!
//! * **bit7 = 0 → 采样支**（`0x15939`）：取 `step = STEP_TABLE[index]`，
//!   `diff = step >> 位移`，再按 bit0..bit5 逐位 `diff += step >> k`；bit6 为符号
//!   （置位则减）；输出 16 位并钳 `[-0x8000, 0x7fff]`；随后
//!   `index += DELTA_TABLE[v & 0x1f]`（钳 `[0, 0x58]`）。
//! * **bit7 = 1 → 特码支**（`0x158b4`，码 = `v & 0x7f`）：
//!   `0` = 索引 −1（下限 0）后**复制**当前预测值一个样本；`1` = 索引 +8（钳上限）
//!   不产出样本；`2` = 索引 −8（下限 0）不产出样本；`3..0x7f` = **空转**（不产出、
//!   不改索引、不换通道，`0x1591f`）。
//!   `1`/`2` 两码会再翻一次通道索引，故下一字节仍归同一通道。
//!
//! 双通道时样本按通道交替（首个控制字节归通道 1，`ChannelIndex = ChannelCount-1` 起算）。
//!
//! ## 与 StormLib 的分界（照抄会走偏的四处）
//!
//! StormLib `adpcm.cpp` 只认 `0x80`/`0x81` 两个特码的字面值，其余一律当采样解——
//! 于是 `0x82` 会被解成「bit6 置位的采样」而不是「索引 −8」，`0x83..0xff` 会被解成采样
//! 而不是空转。**本实现按 Storm.dll 体走**；语料 66277 扇区里特码只出现 `0x80`/`0x81`，
//! 两条口径在真档上等价（E-0237 事实②），但体级语义以本文件为准。

/// 步长表（`0x15042b50`，89 项）：标准 IMA StepTable 的 Storm 变体——自第 18 项起
/// 偏离（41 vs 40），故不可直接套教科书表。
pub const STEP_TABLE: [i32; 89] = [
    7, 8, 9, 10, 11, 12, 13, 14, 16, 17, 19, 21, 23, 25, 28, 31, 34, 37, 41, 45, 50, 55, 60, 66,
    73, 80, 88, 97, 107, 118, 130, 143, 157, 173, 190, 209, 230, 253, 279, 307, 337, 371, 408, 449,
    494, 544, 598, 658, 724, 796, 876, 963, 1060, 1166, 1282, 1411, 1552, 1707, 1878, 2066, 2272,
    2499, 2749, 3024, 3327, 3660, 4026, 4428, 4871, 5358, 5894, 6484, 7132, 7845, 8630, 9493,
    10442, 11487, 12635, 13899, 15289, 16818, 18500, 20350, 22385, 24623, 27086, 29794, 32767,
];

/// 索引增量表（`0x15042ad0`，32 项）：按 `控制字节 & 0x1f` 取值（含符号位那一档）。
pub const DELTA_TABLE: [i32; 32] = [
    -1, 0, -1, 4, -1, 2, -1, 6, -1, 1, -1, 5, -1, 3, -1, 7, -1, 1, -1, 5, -1, 3, -1, 7, -1, 2, -1,
    4, -1, 6, -1, 8,
];

/// 每通道步长索引初值（`0x2c`，`FUN_15015820` 的 `mov dword [ebp-0x1c+ch*4], 0x2c`）。
pub const INITIAL_STEP_INDEX: i32 = 0x2c;
/// 步长索引上限（`0x58`；`STEP_TABLE` 长度 89 = 0x59，故 `0x58` 是末项下标）。
pub const MAX_STEP_INDEX: i32 = 0x58;
/// 单通道（`0x40`）包装实参。
pub const CHANNELS_MONO: usize = 1;
/// 双通道（`0x80`）包装实参。
pub const CHANNELS_STEREO: usize = 2;
/// 位移量上界：真档恒 4；超出即视为格式错误（`0x15820` 直接用 `shr`，越界无定义）。
pub const MAX_BIT_SHIFT: u8 = 31;

/// 解压一段 ADPCM 载荷（标记字节之后的字节），最多产出 `limit` 字节（偶数）。
pub fn decompress(payload: &[u8], limit: usize, channels: usize) -> Result<Vec<u8>, String> {
    if channels != CHANNELS_MONO && channels != CHANNELS_STEREO {
        return Err(format!("ADPCM 通道数 {channels} 非法（0x40→1 / 0x80→2）"));
    }
    if payload.len() < 2 {
        return Err("ADPCM 载荷不足 2 字节：缺「零字节 + 位移量」头".to_string());
    }
    let shift = payload[1];
    if shift > MAX_BIT_SHIFT {
        return Err(format!("ADPCM 位移量 {shift} 越界（上界 {MAX_BIT_SHIFT}）"));
    }
    let mut pos = 2;
    let mut pred = [0i32; CHANNELS_STEREO];
    let mut index = [INITIAL_STEP_INDEX; CHANNELS_STEREO];
    let mut out = Vec::with_capacity(limit.min(1 << 16));
    for ch in 0..channels {
        let bytes = payload
            .get(pos..pos + 2)
            .ok_or_else(|| "ADPCM 头截断：缺通道初值".to_string())?;
        pred[ch] = i16::from_le_bytes([bytes[0], bytes[1]]) as i32;
        pos += 2;
        push_sample(&mut out, pred[ch], limit);
    }
    let mut ch = channels - 1;
    while pos < payload.len() && out.len() + 2 <= limit {
        let v = payload[pos];
        pos += 1;
        ch = (ch + 1) % channels;
        if v & 0x80 == 0 {
            // 采样支（0x15939）：bit0..bit5 逐位加权，bit6 为符号。
            let step = STEP_TABLE[index[ch] as usize];
            let mut diff = step >> shift;
            for k in 0..6 {
                if v & (1 << k) != 0 {
                    diff += step >> k;
                }
            }
            if v & 0x40 != 0 {
                pred[ch] = (pred[ch] - diff).max(-0x8000);
            } else {
                pred[ch] = (pred[ch] + diff).min(0x7fff);
            }
            push_sample(&mut out, pred[ch], limit);
            index[ch] = (index[ch] + DELTA_TABLE[(v & 0x1f) as usize]).clamp(0, MAX_STEP_INDEX);
        } else {
            // 特码支（0x158b4）：bit7 置位，码 = v & 0x7f。
            match v & 0x7f {
                0 => {
                    // 索引 −1（下限 0）后**复制**当前预测值一个样本（0x158fc）。
                    if index[ch] > 0 {
                        index[ch] -= 1;
                    }
                    push_sample(&mut out, pred[ch], limit);
                }
                1 => {
                    // 索引 +8（钳 0x58），不产出样本；下一字节仍归同一通道（0x158d2）。
                    index[ch] = (index[ch] + 8).min(MAX_STEP_INDEX);
                    ch = (ch + 1) % channels;
                }
                2 => {
                    // 索引 −8（下限 0），不产出样本；通道同上（0x158c5）。
                    index[ch] = (index[ch] - 8).max(0);
                    ch = (ch + 1) % channels;
                }
                _ => {
                    // 码 3..0x7f：空转——不产出、不改索引、不换通道（0x1591f，E-0182 未决②）。
                    // 语料 66277 扇区零出现，语义仍按体实现，不猜用途。
                }
            }
        }
    }
    Ok(out)
}

fn push_sample(out: &mut Vec<u8>, sample: i32, limit: usize) {
    if out.len() + 2 > limit {
        return;
    }
    out.extend_from_slice(&(sample as i16).to_le_bytes());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tables_match_storm_dll() {
        assert_eq!(STEP_TABLE.len(), 89);
        assert_eq!(&STEP_TABLE[..7], &[7, 8, 9, 10, 11, 12, 13]);
        assert_eq!(STEP_TABLE[89 - 1], 32767);
        // Storm 变体：第 18 项（下标 18）为 41，标准 IMA 表为 40——这是不能套教科书的钉点。
        assert_eq!(STEP_TABLE[18], 41);
        assert_eq!(DELTA_TABLE.len(), 32);
        assert_eq!(
            &DELTA_TABLE[..16],
            &[-1, 0, -1, 4, -1, 2, -1, 6, -1, 1, -1, 5, -1, 3, -1, 7]
        );
        // 索引初值/上限必须落在表内（0x2c=44 / 0x58=88，表长 89）。
        assert!(INITIAL_STEP_INDEX as usize <= MAX_STEP_INDEX as usize);
        assert_eq!(MAX_STEP_INDEX as usize, STEP_TABLE.len() - 1);
        assert_eq!(STEP_TABLE[INITIAL_STEP_INDEX as usize], 494);
    }

    #[test]
    fn header_only_yields_initial_sample() {
        // 头 = {0x00, 0x04} + 初值 0x1234（单通道）：只产出该样本。
        let payload = [0x00, 0x04, 0x34, 0x12];
        let out = decompress(&payload, 64, CHANNELS_MONO).expect("解");
        assert_eq!(out, vec![0x34, 0x12]);
    }

    #[test]
    fn control_byte_0x80_duplicates_and_0x81_stays() {
        // 0x80：索引 −1 并复制当前样本；0x81：索引 +8、不产出样本、通道不切换。
        let payload = [0x00, 0x04, 0x00, 0x00, 0x80, 0x81, 0x80];
        let out = decompress(&payload, 64, CHANNELS_MONO).expect("解");
        let want: Vec<u8> = [0i16, 0, 0].iter().flat_map(|s| s.to_le_bytes()).collect();
        assert_eq!(out, want, "0x80 出样本、0x81 不出");
    }

    #[test]
    fn control_byte_0x82_steps_index_down_without_sample() {
        // 0x82（码 2）：索引 −8、不产出样本；0x83（码 3）：空转。
        // 索引初值 44 → −8 = 36；随后的采样支用 STEP[36]=230 而非 STEP[44]=494。
        let base = [0x00u8, 0x04, 0x00, 0x00];
        let mut with82 = base.to_vec();
        with82.extend_from_slice(&[0x82, 0x01]);
        let out = decompress(&with82, 64, CHANNELS_MONO).expect("解");
        // 只多出一个样本：diff = 230>>4 = 14，bit0 → +230 → 244。
        assert_eq!(out.len(), 4, "0x82 不产出样本");
        let last = i16::from_le_bytes([out[2], out[3]]);
        assert_eq!(last, 244, "索引已 −8（STEP[36]）");

        let mut with83 = base.to_vec();
        with83.extend_from_slice(&[0x83, 0x01]);
        let out = decompress(&with83, 64, CHANNELS_MONO).expect("解");
        // 0x83 空转：索引不动，下一个字节仍按 STEP[44] 解 → 494>>4=30，+494 = 524。
        let last = i16::from_le_bytes([out[2], out[3]]);
        assert_eq!(last, 524, "0x83 不改索引");
    }

    #[test]
    fn sample_reconstruction_matches_bit_weights() {
        // 初值 0、索引初值 44（STEP[44]=494）、位移 4：diff = 494>>4 = 30；
        // 控制字节 0x01 → 再 + (494>>0)=494 → 524；bit6 未置 → 加。
        let payload = [0x00, 0x04, 0x00, 0x00, 0x01];
        let out = decompress(&payload, 64, CHANNELS_MONO).expect("解");
        let last = i16::from_le_bytes([out[out.len() - 2], out[out.len() - 1]]);
        assert_eq!(last, 524);
        // 同一字节置 bit6（0x41）→ 减 524 → −524。
        let payload = [0x00, 0x04, 0x00, 0x00, 0x41];
        let out = decompress(&payload, 64, CHANNELS_MONO).expect("解");
        let last = i16::from_le_bytes([out[out.len() - 2], out[out.len() - 1]]);
        assert_eq!(last, -524);
    }

    #[test]
    fn stereo_interleaves_channels() {
        // 双通道：初值 A=1、B=2；控制字节 0x80 归通道 0（自 ChannelCount-1 起算后 +1）。
        let payload = [0x00, 0x04, 0x01, 0x00, 0x02, 0x00, 0x80];
        let out = decompress(&payload, 64, CHANNELS_STEREO).expect("解");
        let samples: Vec<i16> = out
            .chunks_exact(2)
            .map(|c| i16::from_le_bytes([c[0], c[1]]))
            .collect();
        assert_eq!(samples, vec![1, 2, 1], "头两样本 + 通道 0 复制");
    }

    #[test]
    fn length_is_clamped_to_limit_even_bytes() {
        let payload = [0x00, 0x04, 0x00, 0x00, 0x80, 0x80, 0x80];
        let out = decompress(&payload, 5, CHANNELS_MONO).expect("解");
        assert_eq!(out.len(), 4, "限长 5 → 只能落 2 个 16 位样本");
    }

    #[test]
    fn malformed_headers_are_errors() {
        assert!(decompress(&[0x00], 16, CHANNELS_MONO).is_err(), "缺位移量");
        assert!(
            decompress(&[0x00, 0x04], 16, CHANNELS_MONO).is_err(),
            "缺通道初值"
        );
        assert!(
            decompress(&[0x00, 0x20], 16, CHANNELS_MONO).is_err(),
            "位移量越界"
        );
        assert!(
            decompress(&[0x00, 0x04, 0, 0], 16, 3).is_err(),
            "通道数非法"
        );
    }
}
