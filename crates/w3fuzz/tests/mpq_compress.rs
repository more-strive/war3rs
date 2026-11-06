//! w3mpq 压缩面直靶 fuzz：A1 两件解压器（Huffman FGK / 非标 IMA ADPCM）
//! 与 [`decompress_masked`] 全路由的变异 no-panic 契约——177 刀新代码
//!（`huffman.rs`/`adpcm.rs`）入册。
//!
//! **为什么直靶**：整图变异（`mpq.rs`）要先穿过归档头/表校验才摸到扇区
//! 解压，命中压缩流的密度低；这里把压缩流本体当攻击面。**种子**：合成
//! 结构种子——真实压缩扇区无公共取数面（`Archive::read` 只回解压结果；
//! 块表/扇区检索面公开后升级真种子，记余量）。头几字节按各流格式合成
//!（huffman 首字节 DataType 选九权重表 / adpcm `[0x00][BitShift]` +
//! 每声道 i16 流头），一次变异即进深路径。
//!
//! **expected/out_size 有界（≤4096）**：生产侧期望值来自归档元数据
//!（扇区尺寸天然有界）；fuzz 侧防 `Vec::with_capacity` 巨额分配拖死
//! 测试进程——契约是「任意字节 + 任意有界期望」不 panic。

mod common;

use common::{assert_no_panic, iters};
use w3fuzz::mutate::Mutator;
use w3mpq::adpcm;
use w3mpq::decompress::{decompress_masked, mask};
use w3mpq::huffman;

const SEED: u64 = 0x4144_5043_4D5A_5A7A; // "ADPCMZZz"
/// 期望输出上界（真扇区 4096；见模块注释的有界纪律）
const OUT_MAX: usize = 4096;

/// huffman 结构种子：首字节 DataType——0x00（稀疏表）/1..=8（九权重表）
/// /0x0F（坏表号 Err 快路径）× 五种本体形（空/单字节/全 FF/递增/交替）
fn huffman_seeds() -> Vec<Vec<u8>> {
    let bodies: [&[u8]; 5] = [&[], &[0x00], &[0xFF; 16], &[], &[0x55, 0xAA]];
    let mut out = Vec::new();
    for dt in [0x00u8, 0x01, 0x02, 0x03, 0x04, 0x05, 0x06, 0x07, 0x08, 0x0F] {
        for b in bodies {
            let mut s = vec![dt];
            s.extend_from_slice(b);
            out.push(s);
        }
    }
    out
}

/// huffman 直靶：FGK 建树（九表 + 坏表号）→ 逐符号解码 → NYT 插叶 →
/// 权重重平衡——变异体在项池/链表/权重序三处深路径上打转
#[test]
fn huffman_streams_never_panic() {
    let seeds = huffman_seeds();
    assert_eq!(seeds.len(), 50, "十 DataType × 五本体");
    for i in 0..iters(300) {
        let mut m = Mutator::new(SEED.wrapping_add(i as u64));
        let data = m.variant(&seeds[i % seeds.len()], 4, 512);
        // 1..=OUT_MAX：0 是空快路径（单元测已有），fuzz 打非平凡预算
        let out = 1 + i % OUT_MAX;
        assert_no_panic("huffman", SEED, i, || {
            let _ = huffman::decompress(&data, out);
        });
    }
}

/// adpcm 结构种子：流头 `[0x00][BitShift]` + 每声道 i16 初始样本 +
/// 本体（普通样本码 / 0x80 步进−1 重复 / 0x81 步进+8 续行混排）——
/// 单声道与双声道各一组头
fn adpcm_seeds() -> Vec<Vec<u8>> {
    let bodies: [&[u8]; 4] = [
        &[],
        &[0x12, 0x34],
        &[0x80, 0x80, 0x80, 0x2C, 0x2D, 0x2E],
        &[0x81, 0x00, 0x40, 0x81, 0x1F, 0x20],
    ];
    let mut out = Vec::new();
    for channels in [1usize, 2] {
        for body in bodies {
            let mut s = vec![0x00, 0x02]; // BitShift=2（真语料常见档）
            for ch in 0..channels {
                s.extend_from_slice(&(ch as i16 * 100 - 50).to_le_bytes());
            }
            s.extend_from_slice(body);
            out.push(s);
        }
    }
    out
}

/// adpcm 直靶：声道 1/2 全路径 + 3（Unsupported 快路径一并锁）；
/// 步进表钳界与双声道轮转是变异的深打点
#[test]
fn adpcm_streams_never_panic() {
    let seeds = adpcm_seeds();
    assert_eq!(seeds.len(), 8, "单/双声道 × 四本体");
    let channels_of = |i: usize| [1usize, 2, 3][i % 3];
    for i in 0..iters(300) {
        let mut m = Mutator::new(SEED.wrapping_mul(3).wrapping_add(i as u64));
        let data = m.variant(&seeds[i % seeds.len()], 4, 512);
        let channels = channels_of(i);
        assert_no_panic("adpcm", SEED, i, || {
            let _ = adpcm::decompress(&data, channels);
        });
    }
}

/// masked 全路由直靶：0x41/0x81 组合（huffman 层吃掉后 adpcm 层——两层
/// 串联的最深路径）、0x01/0x40/0x80 单层、0x08 DCL、0x02 zlib、
/// 0x7F 未知掩码。种子体取 huffman/adpcm 种子交叉（组合掩码的内层是
/// huffman 流、外层才是 adpcm 流）
#[test]
fn masked_units_never_panic() {
    let huff = huffman_seeds();
    let adp = adpcm_seeds();
    let masks = [
        mask::HUFFMAN,
        mask::ZLIB,
        mask::PKWARE_DCL,
        mask::ADPCM_MONO,
        mask::ADPCM_STEREO,
        mask::ADPCM_MONO | mask::HUFFMAN,   // 0x41
        mask::ADPCM_STEREO | mask::HUFFMAN, // 0x81
        0x7F,
    ];
    for i in 0..iters(400) {
        let mut m = Mutator::new(SEED ^ 0x4D41_534B_0000_0000 ^ i as u64); // "MASK"
        let inner = if i % 2 == 0 {
            &huff[i % huff.len()]
        } else {
            &adp[i % adp.len()]
        };
        let mut data = vec![masks[i % masks.len()]];
        let body = m.variant(inner, 4, 512);
        data.extend_from_slice(&body);
        let expected = 1 + i % OUT_MAX;
        assert_no_panic("masked", SEED, i, || {
            let _ = decompress_masked(&data, expected);
        });
    }
}
