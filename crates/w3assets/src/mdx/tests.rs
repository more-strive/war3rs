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

// ---- R5.6 TXAN（贴图动画）------------------------------------------------

fn kat_vec3(tag: &[u8; 4], interp: u32, gs: i32, keys: &[(u32, [f32; 3])]) -> Vec<u8> {
    let mut v = tag.to_vec();
    v.extend_from_slice(&le32(keys.len() as u32));
    v.extend_from_slice(&le32(interp));
    v.extend_from_slice(&gs.to_le_bytes());
    for (frame, val) in keys {
        v.extend_from_slice(&le32(*frame));
        for c in val {
            v.extend_from_slice(&c.to_le_bytes());
        }
        // Hermite/Bezier 才带切线
        if interp >= 2 {
            for _ in 0..2 {
                for _ in 0..3 {
                    v.extend_from_slice(&0f32.to_le_bytes());
                }
            }
        }
    }
    v
}

fn kat_quat(interp: u32, gs: i32, keys: &[(u32, [f32; 4])]) -> Vec<u8> {
    let mut v = b"KTAR".to_vec();
    v.extend_from_slice(&le32(keys.len() as u32));
    v.extend_from_slice(&le32(interp));
    v.extend_from_slice(&gs.to_le_bytes());
    for (frame, q) in keys {
        v.extend_from_slice(&le32(*frame));
        for c in q {
            v.extend_from_slice(&c.to_le_bytes());
        }
        if interp >= 2 {
            for _ in 0..2 {
                for _ in 0..4 {
                    v.extend_from_slice(&0f32.to_le_bytes());
                }
            }
        }
    }
    v
}

/// 一条动画：`inclusiveSize` 覆盖自己那 4 字节 + 全部轨道
fn txan_entry(tracks: &[Vec<u8>]) -> Vec<u8> {
    let body: Vec<u8> = tracks.concat();
    let mut v = le32(body.len() as u32 + 4).to_vec();
    v.extend_from_slice(&body);
    v
}

/// 真语料形态：**没有总数**，条目首尾相接，每条动画自带 KTAT/KTAR/KTAS
#[test]
fn txan_has_no_count_and_entries_are_self_sized() {
    let a0 = txan_entry(&[
        kat_vec3(
            b"KTAT",
            1,
            -1,
            &[(0, [0.0, 0.0, 0.0]), (1000, [1.0, 0.0, 0.0])],
        ),
        kat_vec3(b"KTAS", 1, -1, &[(0, [1.0, 1.0, 1.0])]),
    ]);
    let a1 = txan_entry(&[kat_vec3(b"KTAT", 1, 0, &[(0, [0.0, 0.5, 0.0])])]);
    let anims = texture_anim::parse(&[a0.clone(), a1.clone()].concat()).unwrap();

    assert_eq!(anims.len(), 2, "两条动画应按 inclusiveSize 切开");
    assert_eq!(anims[0].translation.keys.len(), 2);
    assert_eq!(anims[0].translation.keys[1].value, [1.0, 0.0, 0.0]);
    assert_eq!(anims[0].scaling.keys[0].value, [1.0, 1.0, 1.0]);
    assert!(anims[0].rotation.is_empty());
    // 全局序列号原样保留（0 是合法值，不是 -1）
    assert_eq!(anims[1].translation.global_sequence, 0);
    assert_eq!(anims[1].translation.keys[0].value, [0.0, 0.5, 0.0]);
    // 84 = 4 包围 + KTAT(16+2×16) + KTAS(16+16)；36 = 4 包围 + KTAT(16+16)
    assert_eq!(
        (a0.len(), a1.len()),
        (84, 36),
        "条目长度必须与轨道字节数一致"
    );
}

/// `KTAR` 是四元数不是单角度：Hermite 每帧 52 字节（4+16+16+16）
#[test]
fn txan_rotation_keys_are_quaternions() {
    let root2 = std::f32::consts::FRAC_1_SQRT_2;
    let a = txan_entry(&[kat_quat(
        2,
        -1,
        &[(0, [0.0, 0.0, 0.0, 1.0]), (250, [0.0, 0.0, -root2, root2])],
    )]);
    let anims = texture_anim::parse(&a).unwrap();
    assert_eq!(anims.len(), 1);
    let rot = &anims[0].rotation;
    assert_eq!(rot.keys.len(), 2);
    assert_eq!(rot.keys[0].value, [0.0, 0.0, 0.0, 1.0], "恒等旋转");
    assert!((rot.keys[1].value[2] + root2).abs() < 1e-6, "绕 Z 转 -90°");
    // 中点插值出来的四元数尚未单位化（归一化是渲染侧的事），但方向必须在
    // 恒等与 -90° 之间：z 分量为负、w 分量仍大于 0
    let (_, q, _) = anims[0].at(125.0);
    assert!(
        q[2] < 0.0 && q[3] > 0.0,
        "中段旋转应落在 0..-90° 之间：{q:?}"
    );
    assert!(q[2] > -root2, "不该越过 -90° 那个端点：{q:?}");
}

/// 条目内出现未知轨道时，按条目边界整段跳过——不连累后面的动画
#[test]
fn txan_unknown_track_is_skipped_by_entry_boundary() {
    let mut junk = b"KTZZ".to_vec();
    junk.extend_from_slice(&le32(1));
    let a0 = txan_entry(&[kat_vec3(b"KTAT", 1, -1, &[(0, [0.0, 0.0, 0.0])]), junk]);
    let a1 = txan_entry(&[kat_vec3(b"KTAS", 1, -1, &[(0, [2.0, 2.0, 2.0])])]);
    let anims = texture_anim::parse(&[a0, a1].concat()).unwrap();
    assert_eq!(anims.len(), 2);
    assert_eq!(anims[0].translation.keys.len(), 1, "已知轨道要保住");
    assert_eq!(
        anims[1].scaling.keys[0].value,
        [2.0, 2.0, 2.0],
        "下一条不许受连累"
    );
}

/// 条目声明超长 → 报错，不读穿到后面的 chunk
#[test]
fn txan_rejects_entry_overrun() {
    let mut bad = le32(999).to_vec();
    bad.extend_from_slice(&kat_vec3(b"KTAT", 1, -1, &[(0, [0.0; 3])]));
    let err = texture_anim::parse(&bad).unwrap_err();
    assert!(
        format!("{err}").contains("TXAN"),
        "错误要指出是哪一块：{err}"
    );
}

/// 端到端：模型层级里 `texture_animation_id` 能按 TXAN 下标取到动画
#[test]
fn txan_is_reachable_from_layer_id() {
    let a0 = txan_entry(&[kat_vec3(b"KTAT", 1, -1, &[(0, [0.0, 0.0, 0.0])])]);
    let bytes = model(Some(800), &[chunk(b"TXAN", &a0)]);
    let mdx = Mdx::parse(&bytes).unwrap();
    assert_eq!(mdx.texture_anims.len(), 1);
    assert!(mdx.texture_anim(0).is_some());
    assert!(
        mdx.texture_anim(1).is_none(),
        "越界要返回 None 而不是 panic"
    );
    assert!(mdx.texture_anim(-1).is_none(), "负下标表示没有动画");
}
