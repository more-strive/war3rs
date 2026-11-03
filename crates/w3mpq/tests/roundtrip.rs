//! 读取器往返测试：用 common 里的测试写入器构建归档，再完整读回校验

mod common;

use common::{build_archive, sample, Mode};
use w3mpq::Archive;

#[test]
fn full_roundtrip() {
    let files = vec![
        ("war3map.j".to_string(), sample(500, 1), Mode::Compressed), // 单扇区
        (
            "war3map.w3e".to_string(),
            sample(15000, 2),
            Mode::Compressed,
        ), // 跨 4 扇区 + 偏移表
        ("stored.bin".to_string(), sample(10000, 3), Mode::Stored),  // 3 个裸扇区
        ("single.dat".to_string(), sample(3000, 4), Mode::SingleUnit),
        (
            "secret.dat".to_string(),
            sample(3000, 5),
            Mode::EncryptedSingleUnit,
        ),
        (
            "fixkey.dat".to_string(),
            sample(2000, 6),
            Mode::FixKeyEncryptedSingleUnit,
        ),
        ("empty.txt".to_string(), Vec::new(), Mode::Stored),
    ];
    let bytes = build_archive(&files);
    let arc = Archive::from_bytes(bytes).expect("打开自建归档");

    assert_eq!(arc.sector_size(), 4096);
    assert_eq!(arc.block_count(), files.len() + 1); // + (listfile)
    assert!(!arc.is_truncated());

    for (name, content, _) in &files {
        assert_eq!(&arc.read(name).unwrap(), content, "往返不一致: {name}");
    }

    let names = arc.file_names();
    for (name, _, _) in &files {
        assert!(names.iter().any(|n| n == name), "file_names 缺少 {name}");
    }
    assert!(arc.find("no_such_file.bin").is_none());
}

#[test]
fn truncated_archive_detected() {
    let files = vec![("war3map.j".to_string(), sample(8000, 7), Mode::Compressed)];
    let bytes = build_archive(&files);
    let cut = Archive::from_bytes(bytes[..bytes.len() - 100].to_vec()).unwrap();
    assert!(cut.is_truncated());
    // 越界读取必须返回错误而不是 panic
    assert!(cut.read("war3map.j").is_err());
}

#[test]
fn garbage_rejected_cleanly() {
    let cases: Vec<Vec<u8>> = vec![
        vec![0u8; 64],
        b"garbage data not an archive at all".to_vec(),
        b"MPQ\x1A".to_vec(),
        b"MPQ\x1A\x20\x00\x00\x00\x10\x00\x00\x00\x00\x00\x00\x00\x00\x00".to_vec(),
    ];
    for bad in cases {
        let result = Archive::from_bytes(bad.clone());
        assert!(result.is_err(), "垃圾数据被接受: {bad:?}");
    }
}

#[test]
fn w3x_style_offset_respected() {
    // 头部放 0x200 的 w3x 前缀（模拟地图文件），MPQ 真身随其后
    let files = vec![("war3map.j".to_string(), sample(500, 8), Mode::Compressed)];
    let mut mpq = build_archive(&files);
    let mut w3x = vec![0u8; 0x200];
    w3x[..4].copy_from_slice(b"HM3W");
    let name = b"TestMap";
    w3x[8..8 + name.len()].copy_from_slice(name);
    // 0x14 flags, 0x18 players, 0x1C mpq_offset
    w3x[0x18] = 10;
    w3x[0x1C..0x20].copy_from_slice(&0x200u32.to_le_bytes());
    w3x.extend_from_slice(&mpq);
    std::mem::swap(&mut w3x, &mut mpq);
    let arc = Archive::from_bytes(mpq).unwrap();
    assert_eq!(arc.mpq_offset(), 0x200);
    assert_eq!(arc.read("war3map.j").unwrap(), files[0].1);
}

#[test]
fn protected_style_basename_key_fallback() {
    // 保护图形态（DotA 6.83d 实证）：哈希条目挂 scripts\ 路径名，
    // 内容密钥却用裸名 war3map.j 推导——read() 须靠裸名回退解开
    let content = sample(3000, 9);
    let files = vec![(
        "scripts\\war3map.j".to_string(),
        content.clone(),
        Mode::PathedBasenameKey,
    )];
    let bytes = build_archive(&files);
    let arc = Archive::from_bytes(bytes).expect("打开自建归档");

    // 根名确实不存在（保护生效），路径名 + 密钥回退后可读回原文
    assert!(arc.find("war3map.j").is_none());
    assert_eq!(
        &arc.read("scripts\\war3map.j").unwrap(),
        &content,
        "裸名密钥回退失败"
    );
    // 正常名字的加密文件不受回退影响（主密钥一次命中）
    let files2 = vec![
        (
            "scripts\\war3map.j".to_string(),
            content.clone(),
            Mode::PathedBasenameKey,
        ),
        (
            "plain\\entry.dat".to_string(),
            sample(2000, 10),
            Mode::Compressed,
        ),
    ];
    let arc2 = Archive::from_bytes(build_archive(&files2)).unwrap();
    assert_eq!(arc2.read("plain\\entry.dat").unwrap(), files2[1].1);
}
