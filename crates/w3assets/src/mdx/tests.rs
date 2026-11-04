//! R0 解析器的全部单测：合成语料即可覆盖目录/定长记录/所有拒绝路径。
//!
//! 真语料 e2e 不在这里——本 crate 刻意不依赖 MPQ（`docs/ART3D.md` §3），
//! 真图/安装目录的扫描在 `w3cli/tests/mdx_corpus.rs`。

use super::*;

fn le32(v: u32) -> [u8; 4] {
    v.to_le_bytes()
}

fn chunk(tag: &[u8; 4], payload: &[u8]) -> Vec<u8> {
    let mut v = tag.to_vec();
    v.extend_from_slice(&le32(payload.len() as u32));
    v.extend_from_slice(payload);
    v
}

/// 拼一份模型：`MDLX` + 可选 `VERS` + 依次的 chunk。
/// 版本号**在 VERS 载荷里**（真语料口径，见模块文档），不在头里。
fn model(version: Option<u32>, chunks: &[Vec<u8>]) -> Vec<u8> {
    let mut v = b"MDLX".to_vec();
    if let Some(ver) = version {
        v.extend_from_slice(&chunk(b"VERS", &le32(ver)));
    }
    for c in chunks {
        v.extend_from_slice(c);
    }
    v
}

fn seq(name: &str, start: u32, end: u32, flags: u32) -> Vec<u8> {
    let mut v = vec![0u8; 132];
    v[..name.len()].copy_from_slice(name.as_bytes());
    v[80..84].copy_from_slice(&le32(start));
    v[84..88].copy_from_slice(&le32(end));
    v[96..100].copy_from_slice(&le32(flags));
    v
}

fn texture(replaceable_id: u32, path: &str) -> Vec<u8> {
    let mut v = vec![0u8; 268];
    v[..4].copy_from_slice(&le32(replaceable_id));
    v[4..4 + path.len()].copy_from_slice(path.as_bytes());
    v
}

fn sample() -> Vec<u8> {
    let mut seqs = seq("Stand", 0, 1333, 0);
    seqs.extend_from_slice(&seq("Walk", 1400, 2333, 0));
    let mut texs = texture(0, "Units\\Human\\Footman\\Footman.blp");
    texs.extend_from_slice(&texture(1, ""));
    model(
        Some(800),
        &[
            chunk(b"SEQS", &seqs),
            chunk(b"TEXS", &texs),
            chunk(b"GLBS", &[0u8; 8]),
            chunk(b"PIVT", &[0u8; 36]),
        ],
    )
}

#[test]
fn parses_header_chunks_and_fixed_records() {
    let m = Mdx::parse(&sample()).expect("合成模型应解析成功");

    assert_eq!(m.version, 800);
    assert_eq!(m.version_label(), "经典 8.x（RoC/TFT 主流）");
    assert_eq!(m.header_offset, 0);
    assert_eq!(m.trailing, 0);
    assert_eq!(m.chunks.len(), 5);
    assert_eq!(m.chunks[0].tag.name(), "VERS");
    assert_eq!(m.chunks[1].tag.name(), "SEQS");
    assert_eq!(m.chunks[1].tag.describe(), Some("动画序列"));

    assert_eq!(m.sequences.len(), 2);
    assert_eq!(m.sequences[0].name, "Stand");
    assert_eq!(m.sequences[1].name, "Walk");
    assert_eq!(m.sequences[0].duration_ms(), 1333);
    assert_eq!(m.sequences[1].start, 1400);

    assert_eq!(m.textures.len(), 2);
    assert_eq!(m.textures[0].path, "Units\\Human\\Footman\\Footman.blp");
    assert!(!m.textures[0].is_replaceable());
    assert!(m.textures[1].is_replaceable());
    assert_eq!(m.textures[1].replaceable_label(), Some("队伍颜色"));

    assert_eq!(m.global_sequences, vec![0, 0]);
    assert_eq!(m.pivots.len(), 3);
}

/// 版本号来自 VERS 载荷——头里没有版本字段（真语料实证）
#[test]
fn version_comes_from_vers_chunk() {
    let data = model(Some(900), &[]);
    let m = Mdx::parse(&data).unwrap();
    assert_eq!(m.version, 900);
    assert_eq!(m.version_label(), "TFT 9.x");
    // 头只有 4 字节 magic，chunk 流紧接其后
    assert_eq!(m.chunks[0].size, 4);
}

#[test]
fn missing_vers_is_zero_not_error() {
    let m = Mdx::parse(&model(None, &[chunk(b"MODL", &[0u8; 4])])).unwrap();
    assert_eq!(m.version, 0);
    assert_eq!(m.version_label(), "未声明（无 VERS）");
    assert_eq!(m.chunks.len(), 1);
}

#[test]
fn chunk_offsets_point_at_payloads() {
    let data = sample();
    let m = Mdx::parse(&data).unwrap();
    for c in &m.chunks {
        let head = c.offset - 8;
        assert_eq!(&data[head..head + 4], &c.tag.0);
        assert_eq!(data[c.offset..c.offset + c.size].len(), c.size);
    }
    // VERS 载荷就在 magic 之后 8 字节处
    assert_eq!(m.chunks[0].offset, 12);
    assert_eq!(&data[12..16], &le32(800));
}

#[test]
fn tolerates_four_byte_prefix() {
    let mut data = vec![0xDE, 0xAD, 0xBE, 0xEF];
    data.extend_from_slice(&sample());
    let m = Mdx::parse(&data).expect("前置垃圾应被容忍");
    assert_eq!(m.header_offset, 4);
    assert_eq!(m.sequences.len(), 2);
    // 偏移是绝对偏移，指向真实载荷
    assert_eq!(&data[m.chunks[1].offset..][..4], b"Stan");
}

#[test]
fn rejects_bad_magic() {
    let err = Mdx::parse(b"NOPE\x00\x00\x00\x00").unwrap_err();
    assert!(matches!(
        err,
        FormatError::BadMagic {
            expected: "MDLX",
            ..
        }
    ));
}

#[test]
fn rejects_truncated_chunk() {
    let mut data = model(Some(800), &[]);
    data.extend_from_slice(b"GEOS");
    data.extend_from_slice(&le32(9999));
    data.extend_from_slice(&[0u8; 16]);
    assert!(matches!(
        Mdx::parse(&data).unwrap_err(),
        FormatError::UnexpectedEof(9999, 16)
    ));
}

#[test]
fn rejects_misaligned_records() {
    let mut seqs = seq("Stand", 0, 100, 0);
    seqs.push(0);
    let data = model(Some(800), &[chunk(b"SEQS", &seqs)]);
    let msg = Mdx::parse(&data).unwrap_err().to_string();
    assert!(msg.contains("SEQS"), "错误应点名 chunk：{msg}");

    let mut texs = texture(0, "a.blp");
    texs.push(0);
    let data = model(Some(800), &[chunk(b"TEXS", &texs)]);
    assert!(Mdx::parse(&data).unwrap_err().to_string().contains("TEXS"));
}

#[test]
fn rejects_short_vers_payload() {
    let data = model(None, &[chunk(b"VERS", &[1, 2])]);
    assert!(Mdx::parse(&data).unwrap_err().to_string().contains("VERS"));
}

#[test]
fn keeps_unknown_chunk_and_records_trailing() {
    let mut data = model(Some(1200), &[chunk(b"CORN", &[1, 2, 3, 4])]);
    data.extend_from_slice(&[7, 7, 7]);
    let m = Mdx::parse(&data).expect("未知 chunk 与尾巴都不该判死");
    assert_eq!(m.chunks[1].tag.describe(), Some("粒子（重制）"));
    assert_eq!(m.trailing, 3);
}

#[test]
fn sequence_lookup_is_case_insensitive() {
    let m = Mdx::parse(&sample()).unwrap();
    assert!(m.sequence("walk").is_some());
    assert!(m.sequence("Stand").is_some());
    assert!(m.sequence("Death").is_none());
}

#[test]
fn chunk_lookup_by_tag() {
    let m = Mdx::parse(&sample()).unwrap();
    assert_eq!(m.chunk(b"SEQS").map(|c| c.size), Some(264));
    assert!(m.chunk(b"BONE").is_none());
}
