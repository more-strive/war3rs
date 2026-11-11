//! MPQ 头解析证据检查：对基准档 war3.mpq（E-0003 装载序之第一归档）。
//! 语料缺失=测试红（诚实失败），不做跳过。

use std::path::Path;

const WAR3_MPQ: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../testdata/WarcraftIIIFrozenThrone/war3.mpq"
);

#[test]
fn war3_mpq_header_parses() {
    let path = Path::new(WAR3_MPQ);
    assert!(
        path.exists(),
        "缺基准语料 war3.mpq（scripts/fetch-testdata.sh）"
    );
    let mut f = std::fs::File::open(path).unwrap();
    use std::io::{Read, Seek, SeekFrom};
    let end = f.seek(SeekFrom::End(0)).unwrap();
    assert_eq!(end, 451_831_950, "档体量与登记不符，语料已变");
    let mut head = [0u8; 32];
    f.seek(SeekFrom::Start(0)).unwrap();
    f.read_exact(&mut head).unwrap();
    let h = war3::mpq::parse_header_v0(&head).expect("MPQ magic/头解析失败");
    assert_eq!(h.format_version, 0, "1.27 基线档应为 v0 头");
    // 哈希表槽数恒为 2 的幂（MPQ 格式约束）
    assert!(
        h.hash_size.is_power_of_two(),
        "hash_size 非 2 的幂: {}",
        h.hash_size
    );
    assert!(h.block_count >= 1);
    assert!(h.block_size_shift >= 3);
}

#[test]
fn header_rejects_non_mpq() {
    assert!(war3::mpq::parse_header_v0(b"RIFFxxxx").is_none());
    assert!(war3::mpq::parse_header_v0(&[0u8; 8]).is_none());
}
