//! E-0006 证据检查：war3.mpq 双表解密、哈希定位与 FrameDef.toc 抽取。
//! 全部期望值来自 docs/EVIDENCE.md E-0006（探针 probe_e0006_decrypt.py v2 对
//! 基准档的实测登记）；语料缺失=测试红（诚实失败），不做跳过。

use std::path::Path;
use war3::mpq::{crypt::CryptTable, Archive};

const WAR3_MPQ: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../testdata/WarcraftIIIFrozenThrone/war3.mpq"
);

/// 测试自带最小 sha256（工作区零依赖；仅用于内容锚比对）。
fn sha256(data: &[u8]) -> [u8; 32] {
    const K: [u32; 64] = [
        0x428a2f98, 0x71374491, 0xb5c0fbcf, 0xe9b5dba5, 0x3956c25b, 0x59f111f1, 0x923f82a4,
        0xab1c5ed5, 0xd807aa98, 0x12835b01, 0x243185be, 0x550c7dc3, 0x72be5d74, 0x80deb1fe,
        0x9bdc06a7, 0xc19bf174, 0xe49b69c1, 0xefbe4786, 0x0fc19dc6, 0x240ca1cc, 0x2de92c6f,
        0x4a7484aa, 0x5cb0a9dc, 0x76f988da, 0x983e5152, 0xa831c66d, 0xb00327c8, 0xbf597fc7,
        0xc6e00bf3, 0xd5a79147, 0x06ca6351, 0x14292967, 0x27b70a85, 0x2e1b2138, 0x4d2c6dfc,
        0x53380d13, 0x650a7354, 0x766a0abb, 0x81c2c92e, 0x92722c85, 0xa2bfe8a1, 0xa81a664b,
        0xc24b8b70, 0xc76c51a3, 0xd192e819, 0xd6990624, 0xf40e3585, 0x106aa070, 0x19a4c116,
        0x1e376c08, 0x2748774c, 0x34b0bcb5, 0x391c0cb3, 0x4ed8aa4a, 0x5b9cca4f, 0x682e6ff3,
        0x748f82ee, 0x78a5636f, 0x84c87814, 0x8cc70208, 0x90befffa, 0xa4506ceb, 0xbef9a3f7,
        0xc67178f2,
    ];
    let mut h: [u32; 8] = [
        0x6a09e667, 0xbb67ae85, 0x3c6ef372, 0xa54ff53a, 0x510e527f, 0x9b05688c, 0x1f83d9ab,
        0x5be0cd19,
    ];
    let mut msg = data.to_vec();
    let bitlen = (data.len() as u64) * 8;
    msg.push(0x80);
    while msg.len() % 64 != 56 {
        msg.push(0);
    }
    msg.extend_from_slice(&bitlen.to_be_bytes());
    for chunk in msg.chunks_exact(64) {
        let mut w = [0u32; 64];
        for (i, word) in chunk.chunks_exact(4).enumerate() {
            w[i] = u32::from_be_bytes(word.try_into().unwrap());
        }
        for i in 16..64 {
            let s0 = w[i - 15].rotate_right(7) ^ w[i - 15].rotate_right(18) ^ (w[i - 15] >> 3);
            let s1 = w[i - 2].rotate_right(17) ^ w[i - 2].rotate_right(19) ^ (w[i - 2] >> 10);
            w[i] = w[i - 16]
                .wrapping_add(s0)
                .wrapping_add(w[i - 7])
                .wrapping_add(s1);
        }
        let (mut a, mut b, mut c, mut d, mut e, mut f, mut g, mut hh) =
            (h[0], h[1], h[2], h[3], h[4], h[5], h[6], h[7]);
        for i in 0..64 {
            let s1 = e.rotate_right(6) ^ e.rotate_right(11) ^ e.rotate_right(25);
            let ch = (e & f) ^ (!e & g);
            let t1 = hh
                .wrapping_add(s1)
                .wrapping_add(ch)
                .wrapping_add(K[i])
                .wrapping_add(w[i]);
            let s0 = a.rotate_right(2) ^ a.rotate_right(13) ^ a.rotate_right(22);
            let maj = (a & b) ^ (a & c) ^ (b & c);
            let t2 = s0.wrapping_add(maj);
            hh = g;
            g = f;
            f = e;
            e = d.wrapping_add(t1);
            d = c;
            c = b;
            b = a;
            a = t1.wrapping_add(t2);
        }
        h[0] = h[0].wrapping_add(a);
        h[1] = h[1].wrapping_add(b);
        h[2] = h[2].wrapping_add(c);
        h[3] = h[3].wrapping_add(d);
        h[4] = h[4].wrapping_add(e);
        h[5] = h[5].wrapping_add(f);
        h[6] = h[6].wrapping_add(g);
        h[7] = h[7].wrapping_add(hh);
    }
    let mut out = [0u8; 32];
    for (i, v) in h.iter().enumerate() {
        out[i * 4..i * 4 + 4].copy_from_slice(&v.to_be_bytes());
    }
    out
}

#[test]
fn war3_mpq_dual_tables_decrypt() {
    let path = Path::new(WAR3_MPQ);
    assert!(
        path.exists(),
        "缺基准语料 war3.mpq（scripts/fetch-testdata.sh）"
    );
    let arch = Archive::open(path).expect("归档打开失败");
    assert_eq!(arch.hash_table.len(), 16384);
    assert_eq!(arch.block_table.len(), 10709);
    // E-0006 §四：解密自洽锚
    assert_eq!(
        arch.hash_table[0],
        war3::mpq::HashEntry {
            name1: 0x229f832e,
            name2: 0x0bd20fdb,
            locale_platform: 0,
            block_index: 0x1742
        }
    );
    assert_eq!(
        arch.block_table[0],
        war3::mpq::BlockEntry {
            offset: 0x20,
            disk_size: 0x7e9654,
            real_size: 0xe33b,
            flags: 0x30200
        }
    );
    let used = arch
        .hash_table
        .iter()
        .filter(|e| e.block_index != 0xffff_ffff)
        .count();
    assert_eq!(used, 10684, "hash 非空槽位数与登记不符");
    let bad = arch
        .block_table
        .iter()
        .filter(|b| b.offset >= arch.header.archive_size)
        .count();
    assert_eq!(bad, 0, "block 偏移越界条目数与登记不符");
}

#[test]
fn framedef_toc_locates_and_extracts() {
    let path = Path::new(WAR3_MPQ);
    assert!(path.exists(), "缺基准语料 war3.mpq");
    let crypt = CryptTable::new();
    let mut arch = Archive::open(path).expect("归档打开失败");

    // E-0006 §五：定位锚
    let (slot, bi) = arch
        .find(&crypt, b"UI\\FrameDef\\FrameDef.toc")
        .expect("FrameDef.toc 未命中");
    assert_eq!(slot, 0x1fac);
    assert_eq!(bi, 7156);
    let b = arch.block_table[bi as usize];
    assert_eq!(
        b,
        war3::mpq::BlockEntry {
            offset: 0x1209_ea4c,
            disk_size: 524,
            real_size: 2355,
            flags: 0x8000_0200
        }
    );

    // E-0006 §五：抽取锚（zlib 0x02 标记单扇区）
    let data = arch
        .read_file(&crypt, b"UI\\FrameDef\\FrameDef.toc")
        .expect("抽取失败");
    assert_eq!(data.len(), 2355);
    assert_eq!(
        sha256(&data),
        *b"\xe2\x15\x28\x61\x4f\xe6\xc2\x3a\xc4\x83\x62\x81\x0e\xe7\x1d\xeb\x29\x2c\xf7\x6c\x6f\xbd\x00\xf9\xf3\x5d\x37\x68\x45\x19\xb1\x6e"
    );
    let text = std::str::from_utf8(&data).expect("toc 应为 ASCII 文本");
    let lines: Vec<&str> = text.split_whitespace().collect();
    assert!(
        text.contains("UI\\FrameDef\\GlobalStrings.fdf"),
        "首行锚缺失"
    );
    assert!(
        text.contains("UI\\FrameDef\\UI\\GameSaveSplashDialog.fdf"),
        "末行锚缺失"
    );
    assert_eq!(lines.len(), 63, "toc 行数与登记不符");
}

#[test]
fn teen_marker_absent_in_war3mpq() {
    // E-0006 §五："(teen)" 未命中——E-0003 Ordinal_267("(teen)") 探测在本档必失败。
    let crypt = CryptTable::new();
    let arch = Archive::open(Path::new(WAR3_MPQ)).expect("归档打开失败");
    assert!(arch.find(&crypt, b"(teen)").is_none());
}
