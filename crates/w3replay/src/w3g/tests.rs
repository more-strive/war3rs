//! w3g 种子读取器测试：合成 v1 录像锁（按 w3g 格式文档 v1.18 构造）+ 错误路径。
//! 真图 .w3g 语料到位后补真文件锁（4.3 语料获取项）

use super::{parse_seed, W3gError, MAGIC};
use std::io::Write;

/// 按 §4.0 构造启动记录流（1.07+ 槽记录 9 字节）。
/// `pub(crate)`：timeline::tests 复用同一启动段构造器
pub(crate) fn startup_stream(players: &[&str], slots: u8, seed: u32) -> Vec<u8> {
    let mut s = Vec::new();
    s.extend_from_slice(&0x110u32.to_le_bytes()); // 首个未知 dword
                                                  // 房主 PlayerRecord（id 0x00，custom 附加 1 字节）
    s.push(0x00);
    s.push(0x01);
    s.extend_from_slice(b"Host\0");
    s.push(1);
    s.push(0x00);
    s.extend_from_slice(b"DotA Allstars\0"); // GameName
    s.push(0x00); // null 分隔
    s.extend_from_slice(b"\x01\x01\0"); // EncodedString（只求 null 终止）
    s.extend_from_slice(&2u32.to_le_bytes()); // PlayerCount
    s.extend_from_slice(&0x09u32.to_le_bytes()); // GameType（custom）
    s.extend_from_slice(&0u32.to_le_bytes()); // LanguageID
    for (i, name) in players.iter().enumerate() {
        // PlayerList 条目（id 0x16）+ 条目尾未知 dword
        s.push(0x16);
        s.push(i as u8 + 2);
        s.extend_from_slice(name.as_bytes());
        s.push(0);
        s.push(1);
        s.push(0x00);
        s.extend_from_slice(&0u32.to_le_bytes());
    }
    // GameStartRecord（0x19）：n = 9s + 7
    let slots = slots as usize;
    s.push(0x19);
    s.extend_from_slice(&((slots * 9 + 7) as u16).to_le_bytes());
    s.push(slots as u8);
    for i in 0..slots * 9 {
        s.push((i % 0x64) as u8); // SlotRecord 占位（内容不解析）
    }
    s.extend_from_slice(&seed.to_le_bytes());
    s.push(0x00); // SelectMode：自由组队
    s.push(12); // StartSpotCount
    s
}

/// 合成 v1 头 + 单压缩块的 w3g 文件
fn synth_w3g(players: &[&str], slots: u8, seed: u32) -> Vec<u8> {
    let stream = startup_stream(players, slots, seed);
    let mut enc = flate2::write::ZlibEncoder::new(Vec::new(), flate2::Compression::default());
    enc.write_all(&stream).expect("zlib 编码");
    let comp = enc.finish().expect("zlib 收尾");

    let mut f = Vec::new();
    f.extend_from_slice(MAGIC);
    f.extend_from_slice(&0x44u32.to_le_bytes()); // header_size（v1）
    f.extend_from_slice(&0u32.to_le_bytes()); // 压缩总长（本刀不消费）
    f.extend_from_slice(&1u32.to_le_bytes()); // 头版本 1
    f.extend_from_slice(&(stream.len() as u32).to_le_bytes()); // 解压总长
    f.extend_from_slice(&1u32.to_le_bytes()); // 压缩块数
                                              // 子头（§2.2）：W3XP + 版本 26 + build 6052 + 旗标 + 时长 + CRC
    f.extend_from_slice(b"W3XP");
    f.extend_from_slice(&26u32.to_le_bytes());
    f.extend_from_slice(&6052u16.to_le_bytes());
    f.extend_from_slice(&0x8000u16.to_le_bytes());
    f.extend_from_slice(&12345u32.to_le_bytes());
    f.extend_from_slice(&0u32.to_le_bytes());
    debug_assert_eq!(f.len(), 0x44);
    // 首压缩块
    f.extend_from_slice(&(comp.len() as u16).to_le_bytes());
    f.extend_from_slice(&(stream.len() as u16).to_le_bytes());
    f.extend_from_slice(&0u32.to_le_bytes()); // 块校验（不消费）
    f.extend_from_slice(&comp);
    f
}

#[test]
fn synthetic_v1_seed_roundtrip() {
    let f = synth_w3g(&["Blue", "Red"], 2, 0xDEAD_BEEF);
    let got = parse_seed(&f).expect("合成录像应解析");
    assert_eq!(got.seed, 0xDEAD_BEEF);
    assert_eq!(got.game_version, 26);
    assert_eq!(got.build, 6052);
    assert_eq!(got.slot_count, 2);
    assert_eq!(got.select_mode, 0x00);
    assert_eq!(got.start_spot_count, 12);
}

/// 无 PlayerList 条目（单人 custom）+ 官方录像形态 s=0（n=7）
#[test]
fn no_playerlist_and_zero_slots() {
    let f = synth_w3g(&[], 0, 42);
    let got = parse_seed(&f).expect("无玩家表/零槽也应解析");
    assert_eq!(got.seed, 42);
    assert_eq!(got.slot_count, 0);
}

#[test]
fn bad_magic_rejected() {
    let mut f = synth_w3g(&[], 1, 1);
    f[0] = b'X';
    assert_eq!(parse_seed(&f), Err(W3gError::BadMagic));
}

#[test]
fn v0_header_rejected() {
    let mut f = synth_w3g(&[], 1, 1);
    f[0x24..0x28].copy_from_slice(&0u32.to_le_bytes());
    assert_eq!(parse_seed(&f), Err(W3gError::UnsupportedHeaderVersion(0)));
}

/// 启动流被砍在 0x19 之前 → 截断错误（不是 NoGameStart——走读先撞短读）
#[test]
fn truncated_stream_rejected() {
    let f = synth_w3g(&["Blue"], 1, 7);
    // 重造：只保留头 + 空块头（块声明在文件内、流为空）
    let mut g = f[..0x44].to_vec();
    let hs = g.len() as u32;
    g[0x1C..0x20].copy_from_slice(&hs.to_le_bytes());
    g.extend_from_slice(&0u16.to_le_bytes()); // csize 0
    g.extend_from_slice(&8u16.to_le_bytes()); // dsize（任意非零）
    g.extend_from_slice(&0u32.to_le_bytes());
    // comp 为空 → zlib 流不完整 → BlockDecompress 或空流走读 Truncated
    match parse_seed(&g) {
        Err(W3gError::BlockDecompress) | Err(W3gError::Truncated(_)) => {}
        o => panic!("应报解压/截断错误，实际 {o:?}"),
    }
}

/// 0x19 长度与槽数不符 → Malformed
#[test]
fn malformed_start_record_rejected() {
    let mut stream = startup_stream(&[], 1, 5);
    // 篡改槽数声明（n=16 对应 s=1，改成 s=2 破坏 n=9s+7）
    let s_pos = stream.len() - 9 - 7; // s 字节在 9 槽记录 + 种子/模式/点位 6 字节之前
    stream[s_pos] = 2;
    let mut enc = flate2::write::ZlibEncoder::new(Vec::new(), flate2::Compression::default());
    enc.write_all(&stream).unwrap();
    let comp = enc.finish().unwrap();
    let mut f = synth_w3g(&[], 0, 0); // 借头
    f.truncate(0x44);
    f.extend_from_slice(&(comp.len() as u16).to_le_bytes());
    f.extend_from_slice(&(stream.len() as u16).to_le_bytes());
    f.extend_from_slice(&0u32.to_le_bytes());
    f.extend_from_slice(&comp);
    assert_eq!(
        parse_seed(&f),
        Err(W3gError::Malformed("GameStartRecord 长度与槽数不符"))
    );
}
