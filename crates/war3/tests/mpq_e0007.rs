//! E-0007 证据检查：MPQ 文件密钥/扇区加密路径 + FrameDef FDF 63 文件全量语料。
//! 期望值来自 docs/EVIDENCE.md E-0007（probe_e0007_fdf.py v1 实测登记）；
//! 语料缺失=测试红（诚实失败），不做跳过。

mod common;

use common::sha256;
use std::path::Path;
use war3::mpq::{crypt::CryptTable, Archive};

const WAR3_MPQ: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../testdata/WarcraftIIIFrozenThrone/war3.mpq"
);

/// .toc 名单（E-0006 §五）→ 63 个 FDF 全量抽取。
#[test]
fn fdf_corpus_all_63_extract() {
    let path = Path::new(WAR3_MPQ);
    assert!(path.exists(), "缺基准语料 war3.mpq");
    let crypt = CryptTable::new();
    let mut arch = Archive::open(path).expect("归档打开失败");
    let toc = arch
        .read_file(&crypt, b"UI\\FrameDef\\FrameDef.toc")
        .expect("FrameDef.toc 抽取失败");
    let names = std::str::from_utf8(&toc)
        .expect("toc 应为 ASCII")
        .split_whitespace();
    let mut total = 0usize;
    let mut count = 0usize;
    for name in names {
        let data = arch
            .read_file(&crypt, name.as_bytes())
            .unwrap_or_else(|e| panic!("{} 抽取失败: {e}", name));
        total += data.len();
        count += 1;
    }
    assert_eq!(count, 63, "FDF 名单数与登记不符");
    assert_eq!(total, 437_595, "FDF 总实长与登记不符");
}

/// 抽样锚：密钥规则（strrchr 基名 + 0x20000 调整 + 表 key−1/扇区 key+序号）
/// 经三型文件验证——单扇区（DateStrings 861B）、最大文件（GlobalStrings 47867B=12 扇区）、
/// 多扇区 Glue 模板（DialogWar3 3166B）。
#[test]
fn fdf_key_rule_spot_anchors() {
    let crypt = CryptTable::new();
    let mut arch = Archive::open(Path::new(WAR3_MPQ)).expect("归档打开失败");

    let d = arch
        .read_file(&crypt, b"UI\\FrameDef\\DateStrings.fdf")
        .expect("DateStrings.fdf");
    assert_eq!(d.len(), 861);
    assert_eq!(&sha256(&d)[..4], &[0x87, 0x63, 0x85, 0x40]);

    let g = arch
        .read_file(&crypt, b"UI\\FrameDef\\GlobalStrings.fdf")
        .expect("GlobalStrings.fdf");
    assert_eq!(g.len(), 47_867);
    assert_eq!(&sha256(&g)[..4], &[0x2b, 0x58, 0x6c, 0xa9]);
    // UTF-8 BOM + /* 块注释（E-0007 §二；首 8B 实测 ef bb bf 2f 2a 0d 0a 20）
    assert_eq!(&g[..5], b"\xef\xbb\xbf/*");

    let w = arch
        .read_file(&crypt, b"UI\\FrameDef\\Glue\\DialogWar3.fdf")
        .expect("DialogWar3.fdf");
    assert!(w.starts_with(b"// -- INCLUDE FILES"), "Glue 族首行锚缺失");
    // IncludeFile 指令与 Frame 语法摘录锚（E-0007 §二）
    let text = std::str::from_utf8(&w).unwrap();
    assert!(text.contains("IncludeFile \"UI\\FrameDef\\Glue\\StandardTemplates.fdf\""));
    assert!(text.contains("Frame \"DIALOG\" \"DialogWar3\""));
}
