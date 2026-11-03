//! war3map.j 抽取研究线探针（M4 硬阻塞）
//!
//! 对保护图做四层取证：
//! 1. 名字变体探测（scripts\ 前缀、大小写、lua 等）
//! 2. 哈希表统计（locale/platform 分布、有效条目数）
//! 3. 块表 flags 直方图 + 头字节嗅探（明文/zlib/加密分类）
//! 4. 对可读块做 JASS 内容指纹检测
//!
//! 用法：`cargo run -p w3mpq --example hunt -- <map.w3x>`

use std::collections::BTreeMap;
use w3mpq::archive::FLAG_ENCRYPTED;
use w3mpq::Archive;

fn main() {
    let path = std::env::args()
        .nth(1)
        .unwrap_or_else(|| "../../testdata/DotA v6.83d.w3x".into());
    let raw = std::fs::read(&path).expect("读地图失败");
    let arc = Archive::from_bytes(raw.clone()).expect("非 MPQ");
    println!(
        "== 头 ==\nmpq@{:#x} hash={} block={} sector={} size={}",
        arc.mpq_offset(),
        arc.hash_table_size(),
        arc.block_count(),
        arc.sector_size(),
        arc.archive_size()
    );

    // ---- 1) 名字变体探测 ----
    println!("\n== 名字变体 ==");
    let variants = [
        "war3map.j",
        "scripts\\war3map.j",
        "scripts\\war3map.lua",
        "war3map.lua",
        "(listfile)",
        "(attributes)",
        "(signature)",
        "war3map.w3i",
    ];
    for v in variants {
        match arc.find(v) {
            Some(i) => println!("HIT   {v:24} -> block #{i}"),
            None => println!("miss  {v}"),
        }
    }

    // ---- 1b) 同名条目全表列举（find 只回链上首个，可能有同名多块）----
    println!("\n== 同名全表扫描 ==");
    for probe in ["war3map.j", "scripts\\war3map.j", "war3map.w3i"] {
        let h1 = w3mpq::crypt::hash_string(probe, w3mpq::crypt::hash_type::NAME_A);
        let h2 = w3mpq::crypt::hash_string(probe, w3mpq::crypt::hash_type::NAME_B);
        let matches: Vec<(usize, usize)> = arc
            .hash_entries()
            .filter(|(_, e)| e.is_valid() && e.name1 == h1 && e.name2 == h2)
            .map(|(b, e)| (b, e.block_index as usize))
            .collect();
        println!("{probe:24}: {matches:?}");
    }

    // ---- 1c) 密钥 oracle：单扇区压缩文件偏移表明文必为 [8, stored] ----
    println!("\n== 密钥候选试验（块 #808）==");
    key_oracle(&arc, &raw, 808);

    // ---- 2) 哈希表统计 ----
    println!("\n== 哈希表 ==");
    let mut n_free = 0usize;
    let mut n_del = 0usize;
    let mut n_valid = 0usize;
    let mut loc_hist: BTreeMap<(u16, u16), usize> = BTreeMap::new();
    let mut bad_block_ref = 0usize;
    for (_, e) in arc.hash_entries() {
        if e.is_free() {
            n_free += 1;
        } else if e.is_deleted() {
            n_del += 1;
        } else {
            n_valid += 1;
            *loc_hist.entry((e.locale, e.platform)).or_default() += 1;
            if e.block_index as usize >= arc.block_count() {
                bad_block_ref += 1;
            }
        }
    }
    println!("valid={n_valid} free={n_free} deleted={n_del} 越界引用={bad_block_ref}");
    for ((loc, plat), n) in loc_hist {
        println!("  locale={loc} platform={plat}: {n}");
    }

    // ---- 3) 块表 flags + 头字节嗅探 ----
    println!("\n== 块表 ==");
    let mut flag_hist: BTreeMap<u32, usize> = BTreeMap::new();
    let mut head_class: BTreeMap<&str, usize> = BTreeMap::new();
    let mut sample: BTreeMap<&str, Vec<usize>> = BTreeMap::new();
    for (i, b) in arc.blocks().enumerate() {
        *flag_hist.entry(b.flags).or_default() += 1;
        let start = arc.mpq_offset() + b.file_position as usize;
        let end = (start + 16).min(raw.len());
        let head: &[u8] = &raw[start.min(end)..end];
        let class = classify(head);
        *head_class.entry(class).or_default() += 1;
        sample.entry(class).or_default().push(i);
    }
    for (flags, n) in &flag_hist {
        println!("flags={flags:#010x}: {n}");
    }
    for (class, idxs) in &head_class {
        let shown: Vec<String> = sample
            .get(class)
            .map(|v| v.iter().take(6).map(|i| format!("#{i}")).collect())
            .unwrap_or_default();
        println!("{class:12}: {:>5}  {}", idxs, shown.join(","));
    }

    // ---- 4) 可读块 JASS 指纹 ----
    println!("\n== JASS 猎犬（对可读块跑内容检测）==");
    let mut hits = 0usize;
    let mut unreadable = 0usize;
    let mut top: Vec<(usize, u32)> = Vec::new();
    for (i, b) in arc.blocks().enumerate() {
        if !b.exists() {
            continue;
        }
        top.push((i, b.file_size));
        match arc.read_block(i) {
            Ok(d) => {
                if looks_like_jass(&d) {
                    println!(
                        "JASS? block #{i}: {} B, 前 80 字节: {:?}",
                        d.len(),
                        String::from_utf8_lossy(&d[..d.len().min(80)])
                    );
                    hits += 1;
                }
            }
            Err(_) => unreadable += 1,
        }
    }
    println!("JASS 候选={hits} 不可读(加密)={unreadable}");
    top.sort_by_key(|&(_, sz)| std::cmp::Reverse(sz));
    println!("\n按原始大小 Top 15：");
    for (i, sz) in top.iter().take(15) {
        let b = arc.block(*i).unwrap();
        println!(
            "  #{i:4} file={sz:>9} stored={:>9} enc={} @{:#010x}",
            b.compressed_size,
            b.flags & FLAG_ENCRYPTED != 0,
            b.file_position
        );
    }
}

fn classify(head: &[u8]) -> &'static str {
    if head.len() < 2 {
        return "空";
    }
    if head[0] == 0x02 && head[1] == 0x78 {
        return "zlib遮罩";
    }
    if head[0] == 0x78 && matches!(head[1], 0x01 | 0x5E | 0x9C | 0xBB | 0xDA) {
        return "zlib裸";
    }
    if head.starts_with(b"MPQ") {
        return "嵌套MPQ";
    }
    if head
        .iter()
        .take(8)
        .all(|c| c.is_ascii_graphic() || *c == b' ')
    {
        return "文本?";
    }
    "其他"
}

fn looks_like_jass(d: &[u8]) -> bool {
    if d.len() < 64 {
        return false;
    }
    let s = String::from_utf8_lossy(&d[..d.len().min(4096)]).to_ascii_lowercase();
    let score = [
        s.contains("function main"),
        s.contains("function config"),
        s.contains("endfunction"),
        s.contains("globals"),
        s.contains("call set"),
        s.contains("call init"),
    ]
    .iter()
    .filter(|x| **x)
    .count();
    score >= 3
}

/// 单扇区（16MB 扇区位移）压缩加密文件的密钥 oracle：
/// 偏移表明文必为 `[8, stored_size]`（2 项表，扇区数据紧随其后）。
/// 对候选密钥逐个试解前 8 字节，命中则该密钥正确。
fn key_oracle(arc: &Archive, raw: &[u8], block_idx: usize) {
    use w3mpq::crypt::{self, hash_type};
    let b = arc.block(block_idx).unwrap();
    let start = arc.mpq_offset() + b.file_position as usize;
    let stored = b.compressed_size as usize;
    let head = &raw[start..start + 8];

    let candidates: Vec<(String, u32)> = vec![
        (
            "scripts\\war3map.j".into(),
            crypt::hash_string("scripts\\war3map.j", hash_type::FILE_KEY),
        ),
        (
            "war3map.j".into(),
            crypt::hash_string("war3map.j", hash_type::FILE_KEY),
        ),
        (
            "\\scripts\\war3map.j".into(),
            crypt::hash_string("\\scripts\\war3map.j", hash_type::FILE_KEY),
        ),
        (
            "scripts\\war3map.w3x".into(),
            crypt::hash_string("scripts\\war3map.w3x", hash_type::FILE_KEY),
        ),
    ];
    println!(
        "块 #{block_idx}: file={} stored={stored}，偏移表期望明文 [8, {stored}]",
        b.file_size
    );
    for (name, key) in &candidates {
        let mut buf = head.to_vec();
        crypt::decrypt_block(&mut buf, key.wrapping_sub(1));
        let o0 = u32::from_le_bytes(buf[0..4].try_into().unwrap());
        let o1 = u32::from_le_bytes(buf[4..8].try_into().unwrap());
        let mark = if o0 == 8 && o1 as usize == stored {
            "  <<<< 命中"
        } else {
            ""
        };
        println!("  key({name:22})={key:#010x} -> [{o0:#x}, {o1:#x}]{mark}");
    }
}
