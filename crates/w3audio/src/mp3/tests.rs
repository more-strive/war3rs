//! MP3 帧走读单测：手造帧流锁分布、恰好耗尽与拒收形。
//!
//! 帧长手工推导（A0 口径）：MPEG1 L3 128 kbps·44 100 Hz = 144·128000/44100
//! = 417（+pad 418）；MPEG2 L3 64 kbps·22 050 Hz = 72·64000/22050 = 208。

use super::*;

/// 造一帧：4 字节头 + 填充体，返回 (字节, 帧总长)
fn frame(b1: u8, b2: u8, b3: u8, frame_len: usize) -> Vec<u8> {
    let mut v = vec![0xFF, b1, b2, b3];
    v.resize(frame_len, 0x77);
    v
}

/// MPEG1 Layer III、128 kbps、44 100 Hz、无 pad、立体声（mode bits = 00）
fn mpeg1_l3_128k(pad: bool) -> Vec<u8> {
    let b2 = 0x90 | (pad as u8) << 1;
    let len = 144 * 128_000 / 44_100 + pad as usize;
    frame(0xFB, b2, 0x00, len)
}

/// MPEG2 Layer III、64 kbps、22 050 Hz、单声道
fn mpeg2_l3_64k() -> Vec<u8> {
    // b1: sync111 + version10 + layer01 + prot0 = 0xF2；b2: idx8<<4 | sr00
    let len = 72 * 64_000 / 22_050;
    frame(0xF2, 0x80, 0xC3, len)
}

/// ID3v2.3 头（声明 size=100 → 总长 110）
fn id3v2() -> Vec<u8> {
    let mut v = vec![b'I', b'D', b'3', 3, 0, 0];
    v.extend_from_slice(&[0, 0, 0, 100]); // syncsafe 100
    v.resize(110, 0);
    v
}

#[test]
fn mpeg1_frames_histogram() {
    let mut data = id3v2();
    data.extend(mpeg1_l3_128k(false));
    data.extend(mpeg1_l3_128k(true));
    let m = probe(&data).unwrap();
    assert_eq!(m.id3v2_len, 110);
    assert_eq!(m.frames, 2);
    assert_eq!(m.versions.get("MPEG1"), Some(&2));
    assert_eq!(m.layers.get("Layer III"), Some(&2));
    assert_eq!(m.sample_rates.get(&44_100), Some(&2));
    assert_eq!(m.channel_modes.get("立体声"), Some(&2));
    assert_eq!(m.bitrates.get(&128), Some(&2));
    assert_eq!(m.trailing, 0);
}

#[test]
fn mpeg2_single_channel_frame() {
    let data = mpeg2_l3_64k();
    let m = probe(&data).unwrap();
    assert_eq!(m.frames, 1);
    assert_eq!(m.versions.get("MPEG2"), Some(&1));
    assert_eq!(m.sample_rates.get(&22_050), Some(&1));
    assert_eq!(m.channel_modes.get("单声道"), Some(&1));
    assert_eq!(m.bitrates.get(&64), Some(&1));
}

#[test]
fn id3v1_tail_recorded_as_trailing() {
    let mut data = mpeg1_l3_128k(false);
    data.extend_from_slice(b"TAG");
    data.extend(std::iter::repeat_n(0u8, 125));
    let m = probe(&data).unwrap();
    assert_eq!(m.frames, 1);
    assert_eq!(m.trailing, 128);
}

#[test]
fn zero_pad_tail_recorded() {
    let mut data = mpeg1_l3_128k(false);
    data.extend(std::iter::repeat_n(0u8, 3));
    let m = probe(&data).unwrap();
    assert_eq!(m.frames, 1);
    assert_eq!(m.trailing, 3);
}

#[test]
fn rejects_broken_forms() {
    assert!(matches!(probe(&[0xFF, 0xFB]), Err(Error::TooShort(2))));
    // 保留位：version_bits=01（b1 = 111_01_01_0 = 0xEA）
    let mut bad = vec![0xFF, 0xEA, 0x90, 0xC0];
    bad.resize(417, 0);
    assert!(matches!(probe(&bad), Err(Error::ReservedHeader(..))));
    // 帧长越界：声明 320 kbps 但文件只有半帧
    let mut fat = vec![0xFF, 0xFB, 0xE0, 0xC0];
    fat.resize(100, 0);
    assert!(matches!(probe(&fat), Err(Error::FrameOverflow(..))));
    // ID3 声明越界
    let mut id3_bad = vec![b'I', b'D', b'3', 3, 0, 0, 0x7F, 0x7F, 0x7F, 0x7F];
    id3_bad.resize(2000, 0);
    assert!(matches!(probe(&id3_bad), Err(Error::Id3Overflow(..))));
}

#[test]
fn big_garbage_is_sync_lost_not_tail() {
    // 帧后跟 900 字节非零垃圾：超出容忍域 = 点名报错，不静默吞
    let mut data = mpeg1_l3_128k(false);
    data.extend(std::iter::repeat_n(0xAA, 900));
    assert!(matches!(probe(&data), Err(Error::SyncLost(..))));
}
