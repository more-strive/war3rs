//! w3replay w3g 读取面 fuzz：录像文件同样是用户塞进来的不可信字节
//! （头校验 + zlib 逐块解压 + 启动记录行走）。真 .w3g 语料未到位
//! （4.3 语料获取项挂账），种子走合成 v1 录像——构造器自 w3g/tests.rs
//! 复制精简（跨 crate 无法引用 #[cfg(test)] 代码，仓库既有惯例）。

mod common;

use common::{assert_no_panic, iters};
use std::io::Write;
use w3fuzz::mutate::Mutator;
use w3replay::w3g::parse_seed;

const SEED: u64 = 0x5733_475F_667A_7A7A; // "W3G_fzzz"

/// 合成 v1 头 + 单 zlib 压缩块（块内 = 最小启动记录流，含 0x19 种子记录）
fn synth_w3g() -> Vec<u8> {
    let mut stream = Vec::new();
    stream.extend_from_slice(&0x110u32.to_le_bytes());
    stream.push(0x00);
    stream.push(0x01);
    stream.extend_from_slice(b"Host\0");
    stream.push(1);
    stream.push(0x00);
    stream.extend_from_slice(b"DotA Allstars\0");
    stream.push(0x00);
    stream.extend_from_slice(b"\x01\x01\0");
    stream.extend_from_slice(&2u32.to_le_bytes());
    stream.extend_from_slice(&0x09u32.to_le_bytes());
    stream.extend_from_slice(&0u32.to_le_bytes());
    stream.push(0x16);
    stream.push(2);
    stream.extend_from_slice(b"Bob\0");
    stream.push(1);
    stream.push(0x00);
    stream.extend_from_slice(&0u32.to_le_bytes());
    // GameStartRecord（0x19）：n = 9s + 7
    stream.push(0x19);
    stream.extend_from_slice(&((2 * 9 + 7) as u16).to_le_bytes());
    stream.push(2);
    for i in 0..2 * 9 {
        stream.push((i % 0x64) as u8);
    }
    stream.extend_from_slice(&12345u32.to_le_bytes());
    stream.push(0x00);
    stream.push(12);

    let mut enc = flate2::write::ZlibEncoder::new(Vec::new(), flate2::Compression::default());
    enc.write_all(&stream).expect("zlib 编码");
    let comp = enc.finish().expect("zlib 收尾");

    let mut f = Vec::new();
    f.extend_from_slice(b"Warcraft III recorded game\x1a\0");
    f.extend_from_slice(&0x44u32.to_le_bytes()); // header_size（v1）
    f.extend_from_slice(&0u32.to_le_bytes()); // 压缩总长（不消费）
    f.extend_from_slice(&1u32.to_le_bytes()); // 头版本
    f.extend_from_slice(&(stream.len() as u32).to_le_bytes()); // 解压总长
    f.extend_from_slice(&1u32.to_le_bytes()); // 压缩块数
    f.extend_from_slice(b"W3XP");
    f.extend_from_slice(&26u32.to_le_bytes());
    f.extend_from_slice(&6052u16.to_le_bytes());
    f.extend_from_slice(&0x8000u16.to_le_bytes());
    f.extend_from_slice(&12345u32.to_le_bytes());
    f.extend_from_slice(&0u32.to_le_bytes());
    debug_assert_eq!(f.len(), 0x44);
    f.extend_from_slice(&(comp.len() as u16).to_le_bytes());
    f.extend_from_slice(&(stream.len() as u16).to_le_bytes());
    f.extend_from_slice(&0u32.to_le_bytes());
    f.extend_from_slice(&comp);
    f
}

#[test]
fn w3g_parse_seed_never_panic() {
    let synth = synth_w3g();
    // 合成种子先自证可解析（构造器漂移时立刻暴露，而不是静默变 Err 空转）
    assert!(parse_seed(&synth).is_ok(), "合成 w3g 种子应解析成功");
    for i in 0..iters(250) {
        let mut m = Mutator::new(SEED.wrapping_add(i as u64));
        let data = m.variant(&synth, 6, 4096);
        assert_no_panic("w3g", SEED, i, || {
            let _ = parse_seed(&data);
        });
    }
    // 纯随机小缓冲（畸形/截断头形状）
    for i in 0..iters(300) {
        let mut m = Mutator::new(SEED.wrapping_mul(31).wrapping_add(i as u64));
        let data = m.small_buffer(96);
        assert_no_panic("w3g-rand", SEED, i, || {
            let _ = parse_seed(&data);
        });
    }
}
