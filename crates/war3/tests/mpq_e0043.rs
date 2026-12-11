//! E-0043 产品锚：MPQ 压缩槽与分发表。
//!
//! 证据：docs/EVIDENCE.md E-0043（分发表逐字节定案 + 四档语料标记直方图）。
//! 基准：war3.mpq sha256 0516a94a…74799c / War3x.mpq / War3xLocal.mpq / War3Patch.mpq。
//!
//! 三件事，都要能反复跑：
//! 1. `0x01000000` 单块单元（整文件一条 `{标记,载荷}`，无扇区表）能抽出来——语料 58 例，
//!    此前按扇区族读必然越界，这 58 个文件一律打不开；
//! 2. `0x04000000` 扇区 CRC 的表体是 `4*(n+2)`（多一个全档 CRC dword），偏移项仍是前 n+1 个；
//! 3. **负证据（首扇区口径）**：四档 10050 个压缩单元的第 0 扇区标记只有 `0x02`/`0x08`，
//!    `0x01`/`0x40`/`0x80` 与链式多法**零出现**。口径须说清楚：E-0043 当年据此判「三槽
//!    有表项、无解码器」；E-0182 增补 + E-0237 已勘正——**全扇区**口径下这三位有 2863 名
//!    音频（265,272,294 B），解码器已落码，此处只剩「首扇区看不到」这一形态事实。

use std::collections::HashMap;
use std::fs::File;
use std::io::{Read, Seek, SeekFrom};

use war3::mpq::{
    marker_entry_rva, Archive, BlockEntry, CryptTable, FLAG_COMPRESS, FLAG_ENCRYPTED, FLAG_EXISTS,
    FLAG_FIX_KEY, FLAG_SECTOR_CRC, FLAG_SINGLE_UNIT,
};

const ARCHIVES: [&str; 4] = ["war3.mpq", "War3x.mpq", "War3xLocal.mpq", "War3Patch.mpq"];

/// 基准语料绝对路径（与 mpq_e0006 同做法：以 crate 根为锚，不吃 CWD）。
fn corpus(name: &str) -> std::path::PathBuf {
    std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../testdata/WarcraftIIIFrozenThrone")
        .join(name)
}

fn open(name: &str) -> Archive {
    Archive::open(&corpus(name)).expect("打开基准档")
}

/// 首扇区/单元的标记字节读取结果。
#[derive(Debug, PartialEq, Eq, Hash)]
enum Slot {
    /// 压缩族为 0，或扇区/单元与实物等长（原样存储）。
    Stored,
    /// 0x200 族扇区首字节标记。
    Marker(u8),
    /// 0x01000000 单块单元首字节标记。
    SingleUnit(u8),
    /// real_size == 0 的空档。
    Empty,
}

impl Slot {
    fn of_marker(kind: Kind, m: u8) -> Self {
        match kind {
            Kind::Sector => Slot::Marker(m),
            Kind::SingleUnit => Slot::SingleUnit(m),
        }
    }
}

#[derive(Clone, Copy)]
enum Kind {
    Sector,
    SingleUnit,
}

/// 单档直方图（与 `evidence/parsers/probe_e0043_markers.py` 同口径的第二实现）。
struct Hist {
    counts: HashMap<Slot, usize>,
    /// 一扇区多法（marker 置位 >1）的块数。
    chained: usize,
    /// 加密块里因缺名无法算密钥、因而未判定标记的块数。
    no_name: usize,
}

fn base_name(name: &[u8]) -> &[u8] {
    let mut p = name;
    if let Some(i) = p.iter().rposition(|&b| b == b':') {
        p = &p[i + 1..];
    }
    if let Some(i) = p.iter().rposition(|&b| b == b'\\') {
        p = &p[i + 1..];
    }
    p
}

fn file_key(crypt: &CryptTable, name: &[u8], b: &BlockEntry) -> u32 {
    let mut key = crypt.hash_string(base_name(name), 3);
    if b.flags & FLAG_FIX_KEY != 0 {
        key = b.offset.wrapping_add(key) ^ b.real_size; // archive_pos 恒 0（四档 magic 均在档首）
    }
    key
}

/// 块 → 名字映射：只靠 `(listfile)`，不给未列名块编名。
fn name_map(a: &mut Archive, crypt: &CryptTable) -> HashMap<u32, Vec<u8>> {
    let raw = a.read_file(crypt, b"(listfile)").expect("(listfile) 可读");
    let mut out = HashMap::new();
    for line in raw.split(|&c| c == b'\n') {
        let line: Vec<u8> = line.iter().copied().filter(|&c| c != b'\r').collect();
        if line.is_empty() {
            continue;
        }
        if let Some((_, bi)) = a.find(crypt, &line) {
            out.entry(bi).or_insert(line);
        }
    }
    out
}

fn scan(a: &mut Archive, crypt: &CryptTable, f: &mut File) -> Hist {
    let sector = a.sector_size() as usize;
    let names = name_map(a, crypt);
    let mut counts: HashMap<Slot, usize> = HashMap::new();
    let mut chained = 0usize;
    let mut no_name = 0usize;
    let mut bump = |s: Slot| *counts.entry(s).or_insert(0) += 1;

    for (bi, b) in a.block_table.iter().enumerate() {
        if b.flags & FLAG_EXISTS == 0 {
            continue;
        }
        if b.flags & 0x0000_ff00 == 0 {
            bump(Slot::Stored);
            continue;
        }
        if b.real_size == 0 {
            bump(Slot::Empty);
            continue;
        }
        let enc = b.flags & FLAG_ENCRYPTED != 0;
        let name = names.get(&(bi as u32));
        if enc && name.is_none() {
            no_name += 1;
            continue;
        }
        let key = name.map(|n| file_key(crypt, n, b));

        // 单块单元：偏移处直接是 {标记, 载荷}
        if b.flags & FLAG_SINGLE_UNIT != 0 {
            let mut data = vec![0u8; b.disk_size as usize];
            f.seek(SeekFrom::Start(b.offset as u64)).unwrap();
            f.read_exact(&mut data).unwrap();
            if let (true, Some(k)) = (enc, key) {
                crypt.decrypt(&mut data, k);
            }
            if data.len() == b.real_size as usize {
                bump(Slot::Stored);
            } else {
                let m = data[0];
                note_chain(&mut chained, m);
                bump(Slot::of_marker(Kind::SingleUnit, m));
            }
            continue;
        }

        // 0x200 族：读扇区偏移表（0x04000000 时表体多一个 CRC dword，偏移项不变）
        let n = (b.real_size as usize).div_ceil(sector);
        let tbl_len = 4 * (n + 1);
        let tbl_extra = if b.flags & FLAG_SECTOR_CRC != 0 { 4 } else { 0 };
        let want = (tbl_len + tbl_extra + sector)
            .min(b.disk_size as usize)
            .max(tbl_len);
        let mut raw = vec![0u8; want];
        f.seek(SeekFrom::Start(b.offset as u64)).unwrap();
        f.read_exact(&mut raw).unwrap();
        let mut table: Vec<u32> = raw[..tbl_len]
            .chunks_exact(4)
            .map(|c| u32::from_le_bytes(c.try_into().unwrap()))
            .collect();
        if let (true, Some(k)) = (enc, key) {
            let mut t = raw[..tbl_len].to_vec();
            crypt.decrypt(&mut t, k.wrapping_sub(1));
            table = t
                .chunks_exact(4)
                .map(|c| u32::from_le_bytes(c.try_into().unwrap()))
                .collect();
        }
        let (s, e) = (table[0] as usize, table[1] as usize);
        assert!(0 < s && s < e && e <= raw.len(), "扇区表越界 block#{bi}");
        let mut first = raw[s..e].to_vec();
        let real_first = if n > 1 {
            sector
        } else {
            let tail = b.real_size as usize & (sector - 1);
            if tail == 0 {
                sector
            } else {
                tail
            }
        };
        if first.len() == real_first {
            bump(Slot::Stored);
            continue;
        }
        if let (true, Some(k)) = (enc, key) {
            crypt.decrypt(&mut first, k); // 首扇区 k=0 → 键即文件键
        }
        let m = first[0];
        note_chain(&mut chained, m);
        bump(Slot::of_marker(Kind::Sector, m));
    }
    Hist {
        counts,
        chained,
        no_name,
    }
}

fn note_chain(chained: &mut usize, m: u8) {
    if (m & 0xcb).count_ones() > 1 {
        *chained += 1;
    }
}

fn get(h: &Hist, s: &Slot) -> usize {
    *h.counts.get(s).unwrap_or(&0)
}

/// 逐档直方图 = 探针 `evidence/summaries/e0043-mpq-compression.txt` 的确切数字。
#[test]
fn corpus_marker_histogram_matches_probe() {
    // (档, 扇区 zlib, 扇区 explode, 单块单元 zlib, stored, empty)
    let expect = [
        ("war3.mpq", 6368, 30, 34, 4252, 0),
        ("War3x.mpq", 2612, 3, 24, 3203, 1),
        ("War3xLocal.mpq", 3, 753, 0, 379, 0),
        ("War3Patch.mpq", 709, 0, 0, 61, 0),
    ];
    let crypt = CryptTable::new();
    let (mut t2, mut t8, mut su2, mut stored, mut empty) = (0, 0, 0, 0, 0);
    for (name, m2, m8, s2, st, em) in expect {
        let mut a = open(name);
        let mut f = File::open(corpus(name)).unwrap();
        let h = scan(&mut a, &crypt, &mut f);
        assert_eq!(get(&h, &Slot::Marker(0x02)), m2, "{name} 扇区 zlib");
        assert_eq!(get(&h, &Slot::Marker(0x08)), m8, "{name} 扇区 explode");
        assert_eq!(get(&h, &Slot::SingleUnit(0x02)), s2, "{name} 单块单元 zlib");
        assert_eq!(get(&h, &Slot::Stored), st, "{name} 原样存储");
        assert_eq!(get(&h, &Slot::Empty), em, "{name} 空档");
        assert_eq!(
            h.chained, 0,
            "{name} 首扇区链式多法须为零（全扇区见 E-0237）"
        );
        assert_eq!(h.no_name, 0, "{name} 加密块须全部有名字可算密钥");
        t2 += m2;
        t8 += m8;
        su2 += s2;
        stored += st;
        empty += em;
    }
    assert_eq!(
        (t2, t8, su2, stored, empty),
        (9692, 786, 58, 7895, 1),
        "四档合计"
    );
}

/// 三个目标槽在**首扇区口径**下**一例都没有**——E-0043 当年正是据此判「不实现解码器」。
///
/// 口径勘正（E-0237 事实④）：本测试的 `scan` 只取每块**第 0 扇区**。语料的音频文件是
/// 「首扇区 stored/zlib + 后续扇区 `0x41`/`0x81`」形态，故首扇区直方图里看不到
/// `0x01`/`0x40`/`0x80`；**全扇区口径**下它们有 2863 名、265,272,294 B（E-0130/E-0182
/// 增补），解码器已按 E-0237 落码。此处只钉「首扇区无这三槽」这一仍然成立的事实，
/// 不再当作「语料零样本」的依据。
#[test]
fn first_sector_slots_have_zero_samples() {
    let crypt = CryptTable::new();
    let mut seen: Vec<u8> = Vec::new();
    for name in ARCHIVES {
        let mut a = open(name);
        let mut f = File::open(corpus(name)).unwrap();
        let h = scan(&mut a, &crypt, &mut f);
        for slot in h.counts.keys() {
            match slot {
                Slot::Marker(m) | Slot::SingleUnit(m) => {
                    if !seen.contains(m) {
                        seen.push(*m);
                    }
                }
                Slot::Stored | Slot::Empty => {}
            }
        }
    }
    seen.sort_unstable();
    assert_eq!(
        seen,
        vec![0x02, 0x08],
        "首扇区只出现 zlib 与 explode 两种标记"
    );
    for m in [0x01u8, 0x40, 0x80] {
        assert!(
            !seen.contains(&m),
            "标记 {m:#x} 出现在首扇区——音频面形态变了，E-0237 的链普查须重做"
        );
    }
}

/// 单块单元：58 例里的代表，内容与长度双锚。
#[test]
fn single_unit_files_decode() {
    let crypt = CryptTable::new();
    let mut a = open("war3.mpq");
    let menu = a
        .read_file(&crypt, b"(PC)BNetMenu.html")
        .expect("单块单元可读");
    assert_eq!(menu.len(), 2918);
    assert!(menu.starts_with(b"<!DOCTYPE HTML PUBLIC"), "HTML 头");
    let fore = a
        .read_file(&crypt, b"(PC)Foreword.html")
        .expect("单块单元可读");
    assert_eq!(fore.len(), 954);
    // War3x.mpq 有一例 real_size=0 的空档（war3x.txt 占位）
    let mut x = open("War3x.mpq");
    let empty = x.read_file(&crypt, b"war3x.txt").expect("空档可读");
    assert!(empty.is_empty());
}

/// 扇区 CRC：`(listfile)` 与 `(attributes)` 都是 `0x84000200`，表体 4*(n+2)。
#[test]
fn sector_crc_archives_read() {
    let crypt = CryptTable::new();
    let mut a = open("war3.mpq");
    let listfile = a.read_file(&crypt, b"(listfile)").expect("(listfile) 可读");
    assert_eq!(listfile.len(), 529368);
    let lines = listfile
        .split(|&c| c == b'\n')
        .filter(|l| !l.is_empty())
        .count();
    assert_eq!(lines, 10682);
    assert_eq!(
        &listfile[..lines_prefix_len(&listfile)],
        b"(1)TheDeathSheep.w3m",
        "首行"
    );
    let attrs = a
        .read_file(&crypt, b"(attributes)")
        .expect("(attributes) 可读");
    assert_eq!(attrs.len(), 299860);
    assert_eq!(
        &attrs[..8],
        &[0x64, 0, 0, 0, 0x07, 0, 0, 0],
        "版本 100 / flags 7"
    );
}

fn lines_prefix_len(data: &[u8]) -> usize {
    data.iter().position(|&c| c == b'\r' || c == b'\n').unwrap()
}

/// 分发表事实：五个槽的入口 RVA（表体 0x15042190..=0x150421b7 逐字节读出）。
#[test]
fn dispatch_table_entries_are_pinned() {
    assert_eq!(marker_entry_rva(0x01), Some(0x1_4980));
    assert_eq!(marker_entry_rva(0x02), Some(0x1_47d0));
    assert_eq!(marker_entry_rva(0x08), Some(0x1_4700));
    assert_eq!(marker_entry_rva(0x40), Some(0x1_4850));
    assert_eq!(marker_entry_rva(0x80), Some(0x1_48d0));
    for m in [0x04u8, 0x10, 0x20] {
        assert_eq!(marker_entry_rva(m), None, "非法位不在表内");
    }
    // 编译期常量：0x100 族与 0x200 族互斥位
    assert_eq!(FLAG_COMPRESS & 0x0000_ff00, FLAG_COMPRESS);
}
