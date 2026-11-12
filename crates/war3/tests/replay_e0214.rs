//! E-0214 录像 .w3g 容器读侧产品化测试（P2 写码刀2）。
//!
//! 预期权威 = docs/evidence/e0214.md 事实②字段表 + python 原型
//! `evidence/parsers/e0214_w3g_parse.py` v1（构造样本 sha256 登记
//! `16dfcc09a9fb71c0…`）+ 真档 `testdata/WarcraftIIIFrozenThrone/Replay/
//! LastReplay.w3g`（本机语料 2026-11-12 到位，E-0214 环境阻塞#1 部分解除；
//! sha256 `e13d5b0b…`，头字段/块目录实测值见各断言）。

mod common;

use std::path::Path;

use common::sha256;
use war3::replay::{
    build_sample, fold16, gate_dat, parse, Replay, W3gError, KIND_TFT, MAGIC_PX3W, MAGIC_WAR3,
    VERSION,
};
use war3::save::crc32;

const CORPUS: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../testdata/WarcraftIIIFrozenThrone"
);
const LAST_REPLAY: &str = "Replay/LastReplay.w3g";
const LAST_REPLAY_SHA256: &str = "e13d5b0bfb0f9351fa2eb3a56bcddcbf284d42d82bfd0b4edd95037aea70433f";
const SAMPLE_SHA256: &str = "16dfcc09a9fb71c0a4c2ba1b3feb127241748823f1f3d9de212c7b9d34b6d06f";

fn hex(bytes: &[u8]) -> String {
    let mut s = String::with_capacity(bytes.len() * 2);
    for b in bytes {
        s.push_str(&format!("{b:02x}"));
    }
    s
}

/// 构造样本回环：与 python 原型逐字节同（sha256 锁登记值）+ 读侧全门自洽。
#[test]
fn sample_roundtrip() {
    let sample = build_sample();
    assert_eq!(sample.len(), 140);
    assert_eq!(
        hex(&sha256(&sample)),
        SAMPLE_SHA256,
        "构造样本须与 python 原型逐字节一致"
    );
    let r = parse(&sample).expect("样本解析");
    assert_eq!(r.header.kind, KIND_TFT);
    assert_eq!(r.header.sub_kind, 1);
    assert_eq!(r.header.data_pos as usize, 0x44 + 8 + 64);
    assert_eq!(r.header.n_blocks, 1);
    assert_eq!(r.header.magic, MAGIC_WAR3);
    assert_eq!(r.header.version, VERSION);
    assert_eq!(r.header.build, 0x17ab);
    // E-0039 门：WAR3 → DAT=0。
    assert_eq!(gate_dat(r.header.magic), 0);
    assert_eq!(gate_dat(0), 0);
    assert_eq!(gate_dat(MAGIC_PX3W), 1);
    assert_eq!(r.blocks.len(), 1);
    let b = &r.blocks[0];
    assert_eq!((b.entry.c_size, b.entry.u_size), (64, 64));
    assert!(b.entry.is_stored());
    assert_eq!(b.plain().unwrap(), (0..64u8).collect::<Vec<u8>>());
}

/// fold16 与 crc32 锚（FUN_6f2f1fc0：(crc>>16)^crc 低 16）。
#[test]
fn fold16_anchor() {
    // zlib crc32 已由 save_e0082 冻结表锁定；此处钉 fold 形。
    let c = crc32(b"Warcraft III recorded game\x1a\0");
    assert_eq!(fold16(c), (((c >> 16) ^ c) & 0xffff) as u16);
    assert_eq!(fold16(0x0000_1234), 0x1234);
    assert_eq!(fold16(0x1234_0000), 0x1234);
}

/// 真档对拍：LastReplay.w3g 头字段/块目录/双 crc16/zlib 展开。
#[test]
fn last_replay_real_corpus() {
    let path = Path::new(CORPUS).join(LAST_REPLAY);
    assert!(path.exists(), "缺基准语料 {LAST_REPLAY}");
    let data = std::fs::read(&path).expect("读取失败");
    assert_eq!(
        hex(&sha256(&data)),
        LAST_REPLAY_SHA256,
        "真档身份漂移（新身份须先登记）"
    );
    let r = parse(&data).expect("真档解析（头校验/块目录双 crc16 全过）");
    // 头字段（e0214 认领块实测值）。
    assert_eq!(r.header.kind, KIND_TFT);
    assert_eq!(r.header.sub_kind, 1);
    assert_eq!(r.header.data_pos, 0x1d8e); // = 文件长 7566（位置界）
    assert_eq!(r.header.n_blocks, 2);
    assert_eq!(r.header.magic, MAGIC_PX3W); // "PX3W"（FUN_6f30e2b0 DAT=1 位形）
    assert_eq!(r.header.version, 0x1b); // 27
    assert_eq!(
        r.header.build, 0x8000_17ab,
        "构建=0x17ab|0x80000000 旗标位（写侧 +0x1c74 非零支，事实③）"
    );
    assert_eq!(gate_dat(r.header.magic), 1);
    // 块目录（实测：blk0 4122/8192、blk1 3360/8192；zlib 流 0x7801 头）。
    assert_eq!(r.blocks.len(), 2);
    let expects = [(4122u16, 8192u16), (3360, 8192)];
    for (i, (c, u)) in expects.iter().enumerate() {
        let b = &r.blocks[i];
        assert_eq!((b.entry.c_size, b.entry.u_size), (*c, *u), "块{i} 尺寸");
        assert!(!b.entry.is_stored(), "块{i} 压缩态");
        assert_eq!(&b.data[..2], &[0x78, 0x01], "块{i} zlib 流头");
        // 目录项/数据 crc16 已在 parse 内复核定过（mismatch 即 Err）；
        // 展开须得满 usize。
        let plain = b.plain().expect("块{i} zlib 流段展开");
        assert_eq!(plain.len(), *u as usize, "块{i} 展开量");
    }
}

/// 错误面：逐门（前缀/kind/sub 组合/头校验/块尺寸门）。
#[test]
fn error_gates() {
    let sample = build_sample();
    // 前缀（0xc）。
    let mut bad = sample.clone();
    bad[0] = b'X';
    assert_eq!(parse(&bad), Err(W3gError::Prefix));
    // kind（0xb）。
    let mut bad = sample.clone();
    bad[0x1c] = 0x42; // 0x42 ∉ {0x40,0x44}
    assert_eq!(parse(&bad), Err(W3gError::Kind));
    // sub 与 kind 组合（0xf）：kind=0x40 ∧ sub=1 → 矛盾。
    let mut bad = sample.clone();
    bad[0x1c..0x20].copy_from_slice(&0x40u32.to_le_bytes());
    assert_eq!(parse(&bad), Err(W3gError::SubKind));
    // 头校验（0xd）：+0x34 篡改一字节。
    let mut bad = sample.clone();
    bad[0x34] ^= 0xff;
    assert_eq!(parse(&bad), Err(W3gError::HeadCrc));
    // 块尺寸门：usize<csize。
    let mut bad = sample.clone();
    bad[0x44 + 2..0x44 + 4].copy_from_slice(&1u16.to_le_bytes()); // usize=1 < csize=64
    assert_eq!(parse(&bad), Err(W3gError::BlockSize { index: 0 }));
    // 块数据 crc16：篡改数据体一字节（目录项不变）。
    let mut bad = sample.clone();
    let last = bad.len() - 1;
    bad[last] ^= 0xff;
    assert_eq!(parse(&bad), Err(W3gError::BlockCrc { index: 0 }));
}

/// zlib 流段形态（E-0214 增补面）：Z_SYNC_FLUSH 截断段（无 final/adler）可解。
#[test]
fn zlib_segment_shape() {
    use war3::mpq::inflate::{zlib_decompress, zlib_decompress_segment};
    // python zlib.compressobj(1); compress(b"A"*4096+b"B"*4096)+flush(Z_SYNC_FLUSH)
    // 产出（61B，内嵌——仓外临时文件版在刀2 收尾清理后失依赖，本刀补勘）。
    let hexs = "7801ecd0810c0000000230b6f287caa3fd084f3060c0800103060c183060c080010306de078a0103060c183060c0800103060c1830703f30000000ffff";
    let raw: Vec<u8> = (0..hexs.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(&hexs[i..i + 2], 16).unwrap())
        .collect();
    assert_eq!(raw.len(), 61);
    // 严格 Z_FINISH 语义应拒（无 final/adler）；流段语义应解出 8192。
    assert!(
        zlib_decompress(&raw, 8192).is_err(),
        "完整流语义应拒未终结段"
    );
    let out = zlib_decompress_segment(&raw, 8192).expect("流段展开");
    assert_eq!(out.len(), 8192);
    assert_eq!(&out[..3], b"AAA");
    assert_eq!(&out[4093..4096], b"AAA");
    // 尾部 sync 空块形态（对齐后 00 00 FF FF）在流段尾。
    assert_eq!(&raw[raw.len() - 4..], &[0x00, 0x00, 0xff, 0xff]);
}

/// 解析结构整型（PartialEq 全字段比对不炸 Debug）。
#[test]
fn parse_struct_shape() {
    let r: Replay = parse(&build_sample()).unwrap();
    let r2 = parse(&build_sample()).unwrap();
    assert_eq!(r, r2);
}

/// 刀10：写侧构造器 round-trip——builder→parse 全字段闭环+严格读侧接受。
#[test]
fn builder_roundtrip() {
    use war3::replay::{parse, W3gBuilder, KIND_TFT, MAGIC_PX3W, VERSION};
    // 两块（块数≥2 真档形态）+旗标位+field3c。
    let blob = {
        let mut b = W3gBuilder::new();
        b.push_stored(&[0x75u8, 0x01, 0xaa]); // ArrowKey 命令流样本
        b.push_stored(&(0..64u8).collect::<Vec<_>>());
        b.field3c(7);
        b.build_flag(true);
        b.build(MAGIC_PX3W)
    };
    let r = parse(&blob).expect("构造容器须过严格读侧");
    assert_eq!(r.header.kind, KIND_TFT);
    assert_eq!(r.header.sub_kind, 1);
    assert_eq!(r.header.magic, MAGIC_PX3W);
    assert_eq!(r.header.version, VERSION);
    assert_eq!(r.header.build, 0x8000_17ab, "旗标位形态");
    assert_eq!(r.header.field3c, 7);
    assert_eq!(r.header.n_blocks, 2);
    assert_eq!(r.header.data_pos as usize, blob.len(), "pos=尾位置");
    assert_eq!(r.header.field28 as usize, 3 + 64, "展开量合计");
    assert_eq!(r.blocks.len(), 2);
    assert!(r.blocks.iter().all(|b| b.entry.is_stored()));
    assert_eq!(r.blocks[0].plain().unwrap(), vec![0x75u8, 0x01, 0xaa]);
    assert_eq!(r.blocks[1].plain().unwrap(), (0..64u8).collect::<Vec<u8>>());
    // 篡改即拒（头 CRC 门）。
    let mut bad = blob.clone();
    bad[0x34] ^= 0xff;
    assert!(parse(&bad).is_err());
}

/// 刀13（E-0219 事实②）：外层帧头解析+LastReplay 块 1 语料锚。
#[test]
fn record_head_outer_layer() {
    use war3::replay::{parse, RecordHead, SUBCODE_TIME_SLOT};
    // 构造：单帧头提取。
    let head = RecordHead::read_at(&[0x1f, 0x02, 0x00, 0xaa], 0).unwrap();
    assert_eq!(head.subcode, SUBCODE_TIME_SLOT);
    assert_eq!(head.time_increment_ms, Some(2));
    assert_eq!(head.head_len(), 3);
    let head = RecordHead::read_at(&[0x17, 0x02, 0x00], 0).unwrap();
    assert_eq!(head.subcode, 0x17);
    assert_eq!(head.time_increment_ms, None, "非 0x1e/0x1f 无时间增量域");
    assert_eq!(head.head_len(), 1);
    assert!(RecordHead::read_at(&[0x1f], 0).is_none(), "时间增量截断");

    // 真档语料锚（E-0219 取证轮实测）：块 1 的 0x09..0x82=11 条 11B 周期
    // 0x1f 帧（帧头 3B+载荷 8B——8B 为本批样本实测非引擎定界，未决①），
    // 第 12 帧头 @0x82 时间增量变 0x24。
    let data = std::fs::read(Path::new(CORPUS).join(LAST_REPLAY)).unwrap();
    let r = parse(&data).unwrap();
    let b = r.blocks[1].plain().unwrap();
    for k in 0..11 {
        let pos = 0x09 + k * 11;
        let head = RecordHead::read_at(&b, pos).unwrap_or_else(|| panic!("帧头 {k} @ {pos:#x}"));
        assert_eq!(head.subcode, SUBCODE_TIME_SLOT, "帧 {k}");
        assert_eq!(head.time_increment_ms, Some(2), "帧 {k} 时间增量 2ms");
    }
    let head = RecordHead::read_at(&b, 0x82).unwrap();
    assert_eq!(head.subcode, SUBCODE_TIME_SLOT);
    assert_eq!(head.time_increment_ms, Some(0x24), "第 12 帧时间增量变化");
}
