//! ADPCM 合成流单测：流头解析、0x80 重复、普通样本手算、0x81 步进、stereo 头。

use super::*;

/// 手算锚：STEP_SIZE[0x2C] = 494（表第 44 项）
#[test]
fn step_size_anchor() {
    assert_eq!(STEP_SIZE[INITIAL_STEP_INDEX], 494);
    assert_eq!(STEP_SIZE[88], 32767);
    assert_eq!(NEXT_STEP.len(), 32);
}

#[test]
fn mono_header_and_hold_marker() {
    // BitShift=3、初始样本 0x1234；0x80 = 步进-1 且重复上一预测样本
    let stream = [0x00, 0x03, 0x34, 0x12, 0x80, 0x80, 0x80];
    let out = decompress(&stream, 1).unwrap();
    let samples: Vec<i16> = out
        .as_chunks::<2>()
        .0
        .iter()
        .map(|c| i16::from_le_bytes(*c))
        .collect();
    assert_eq!(samples, vec![0x1234, 0x1234, 0x1234, 0x1234]);
}

#[test]
fn mono_plain_sample_hand_computed() {
    // encoded=0x00：无幅值位、无符号位 → diff = 494>>3 = 61，预测 0x1234+61=4721
    let stream = [0x00, 0x03, 0x34, 0x12, 0x00];
    let out = decompress(&stream, 1).unwrap();
    let samples: Vec<i16> = out
        .as_chunks::<2>()
        .0
        .iter()
        .map(|c| i16::from_le_bytes(*c))
        .collect();
    assert_eq!(samples, vec![0x1234, 4721]);
}

#[test]
fn step_index_marker_same_channel() {
    // 0x81（步进+8）不产样本；其后 0x80 重复——步进索引变了但预测样本不变
    let base = [0x00, 0x03, 0x34, 0x12];
    let mut with_marker = base.to_vec();
    with_marker.extend_from_slice(&[0x81, 0x80]);
    let out = decompress(&with_marker, 1).unwrap();
    let samples: Vec<i16> = out
        .as_chunks::<2>()
        .0
        .iter()
        .map(|c| i16::from_le_bytes(*c))
        .collect();
    assert_eq!(samples, vec![0x1234, 0x1234]);
}

#[test]
fn stereo_header_two_channels() {
    // stereo 头：两个初始样本；0x80 先落左声道（首字节翻转 0→1? 不——
    // 初始 channel=1，首字节翻转为 0=左）。第一枚 0x80 作用于左声道
    let stream = [0x00, 0x03, 0x34, 0x12, 0xCD, 0xAB, 0x80, 0x80];
    let out = decompress(&stream, 2).unwrap();
    let samples: Vec<i16> = out
        .as_chunks::<2>()
        .0
        .iter()
        .map(|c| i16::from_le_bytes(*c))
        .collect();
    // 输出交织：L0 R0，然后 0x80(L)=L0、0x80(R)=R0
    assert_eq!(samples, vec![0x1234, -21555, 0x1234, -21555]);
}

#[test]
fn rejects_broken_forms() {
    // 流头不完整
    assert!(decompress(&[0x00, 0x03, 0x34], 1).is_err());
    // 声道数非法
    assert!(decompress(&[0x00, 0x03, 0x34, 0x12], 0).is_err());
    assert!(decompress(&[0x00, 0x03, 0x34, 0x12], 3).is_err());
    // BitShift 越界（fuzz 抓获的移位溢出 panic，回归锁——报错不炸）
    assert!(decompress(&[0x00, 0x20, 0x34, 0x12, 0x40], 1).is_err());
    assert!(decompress(&[0x00, 0xFF, 0x34, 0x12, 0x40], 2).is_err());
}

#[test]
fn no_panic_on_arbitrary_bytes() {
    // w3fuzz no-panic 契约：任意字节流不 panic（输出可能无意义，但必须有界）
    let junk = [0xFF, 0x07, 0xEE, 0xEE, 0x55, 0xAA, 0x80, 0x81, 0x00, 0x40];
    for channels in [1, 2] {
        let out = decompress(&junk, channels).unwrap();
        assert!(out.len() <= junk.len() * 2 + 8);
    }
}
