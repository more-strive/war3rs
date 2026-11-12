//! E-0130 P0 收口：MPQ 覆盖序**生效文件集清单**（SHA-256 级）终核验。
//!
//! 装载序契约消费：E-0003（归档闸装载序）/E-0044（开档插入序键 War3=0/War3X=1/
//! War3XLocal=3/War3Patch=8；档案链按键值降序=查找优先序；"(teen)" 分支）/
//! E-0098（档案链生命周期）/E-0093（严格/宽限探查环）。抽取走**产品面**
//! `mpq::Archive::read_file`（E-0006/E-0007/E-0043 转录：zlib/explode/stored/
//! 单块单元/扇区CRC/密钥族），与真实消费路径同一代码——产品显式不支持面
//! （多法链式、单法 0x01/0x40/0x80）镜像为逐文件 ERR，不猜实现。
//!
//! 互证基线：E-0042 `[presence]` 119 条按名重验（口径注记见输出）。
//! 内存教训（mpq list≠全貌）：存在性一律按名哈希探查；未命名存量逐档计数登记。
//!
//! 输出：本测试 stdout 即清单全文（确定性：BTreeMap/全表排序、无时间戳）。
//! 生成方式：`cargo test -p war3 --test mpq_effective_e0130 -- --nocapture 2>nul`，
//! 连续两次运行 stdout 同 sha256。
//! 语料缺失=测试红（诚实失败），不做跳过。

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use war3::mpq::lookup::{probe, LocaleKey, ProbeHit};
use war3::mpq::{Archive, BlockEntry, CryptTable, HashEntry};

const CORPUS: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../testdata/WarcraftIIIFrozenThrone"
);
const E0042_SUMMARY: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../evidence/summaries/e0042-uidref.txt"
);

/// E-0044 键序：链按键值降序=查找优先序，故按键值降序行走。
const CHAIN: [(&str, i32); 4] = [
    ("War3Patch.mpq", 8),
    ("War3xLocal.mpq", 3),
    ("War3x.mpq", 1),
    ("war3.mpq", 0),
];
/// "(teen)" 偏好分支（E-0044）：命中则 tx.mpq(0x13)→t.mpq(0x12) 先入链。
const TEEN: [&str; 2] = ["tx.mpq", "t.mpq"];

// ---------------------------------------------------------------------------
// 自足 SHA-256（FIPS 180-4；crate 无 sha2 依赖，测试内实现并自校验）
// ---------------------------------------------------------------------------

const K: [u32; 64] = [
    0x428a2f98, 0x71374491, 0xb5c0fbcf, 0xe9b5dba5, 0x3956c25b, 0x59f111f1, 0x923f82a4, 0xab1c5ed5,
    0xd807aa98, 0x12835b01, 0x243185be, 0x550c7dc3, 0x72be5d74, 0x80deb1fe, 0x9bdc06a7, 0xc19bf174,
    0xe49b69c1, 0xefbe4786, 0x0fc19dc6, 0x240ca1cc, 0x2de92c6f, 0x4a7484aa, 0x5cb0a9dc, 0x76f988da,
    0x983e5152, 0xa831c66d, 0xb00327c8, 0xbf597fc7, 0xc6e00bf3, 0xd5a79147, 0x06ca6351, 0x14292967,
    0x27b70a85, 0x2e1b2138, 0x4d2c6dfc, 0x53380d13, 0x650a7354, 0x766a0abb, 0x81c2c92e, 0x92722c85,
    0xa2bfe8a1, 0xa81a664b, 0xc24b8b70, 0xc76c51a3, 0xd192e819, 0xd6990624, 0xf40e3585, 0x106aa070,
    0x19a4c116, 0x1e376c08, 0x2748774c, 0x34b0bcb5, 0x391c0cb3, 0x4ed8aa4a, 0x5b9cca4f, 0x682e6ff3,
    0x748f82ee, 0x78a5636f, 0x84c87814, 0x8cc70208, 0x90befffa, 0xa4506ceb, 0xbef9a3f7, 0xc67178f2,
];

struct Sha256 {
    state: [u32; 8],
    buf: [u8; 64],
    buflen: usize,
    total: u64,
}

impl Sha256 {
    fn new() -> Self {
        Sha256 {
            state: [
                0x6a09e667, 0xbb67ae85, 0x3c6ef372, 0xa54ff53a, 0x510e527f, 0x9b05688c, 0x1f83d9ab,
                0x5be0cd19,
            ],
            buf: [0; 64],
            buflen: 0,
            total: 0,
        }
    }

    fn compress(&mut self, block: &[u8]) {
        let mut w = [0u32; 64];
        for i in 0..16 {
            w[i] = u32::from_be_bytes([
                block[i * 4],
                block[i * 4 + 1],
                block[i * 4 + 2],
                block[i * 4 + 3],
            ]);
        }
        for i in 16..64 {
            let s0 = w[i - 15].rotate_right(7) ^ w[i - 15].rotate_right(18) ^ (w[i - 15] >> 3);
            let s1 = w[i - 2].rotate_right(17) ^ w[i - 2].rotate_right(19) ^ (w[i - 2] >> 10);
            w[i] = w[i - 16]
                .wrapping_add(s0)
                .wrapping_add(w[i - 7])
                .wrapping_add(s1);
        }
        let mut h = self.state;
        for i in 0..64 {
            let s1 = h[4].rotate_right(6) ^ h[4].rotate_right(11) ^ h[4].rotate_right(25);
            let ch = (h[4] & h[5]) ^ ((!h[4]) & h[6]);
            let t1 = h[7]
                .wrapping_add(s1)
                .wrapping_add(ch)
                .wrapping_add(K[i])
                .wrapping_add(w[i]);
            let s0 = h[0].rotate_right(2) ^ h[0].rotate_right(13) ^ h[0].rotate_right(22);
            let maj = (h[0] & h[1]) ^ (h[0] & h[2]) ^ (h[1] & h[2]);
            let t2 = s0.wrapping_add(maj);
            h[7] = h[6];
            h[6] = h[5];
            h[5] = h[4];
            h[4] = h[3].wrapping_add(t1);
            h[3] = h[2];
            h[2] = h[1];
            h[1] = h[0];
            h[0] = t1.wrapping_add(t2);
        }
        for i in 0..8 {
            self.state[i] = self.state[i].wrapping_add(h[i]);
        }
    }

    fn update(&mut self, mut data: &[u8]) {
        self.total = self.total.wrapping_add(data.len() as u64);
        if self.buflen > 0 {
            let need = 64 - self.buflen;
            let take = need.min(data.len());
            self.buf[self.buflen..self.buflen + take].copy_from_slice(&data[..take]);
            self.buflen += take;
            data = &data[take..];
            if self.buflen == 64 {
                let b = self.buf;
                self.compress(&b);
                self.buflen = 0;
            }
        }
        while data.len() >= 64 {
            let (blk, rest) = data.split_at(64);
            self.compress(blk);
            data = rest;
        }
        if !data.is_empty() {
            self.buf[..data.len()].copy_from_slice(data);
            self.buflen = data.len();
        }
    }

    fn finalize(mut self) -> [u8; 32] {
        let bits = self.total.wrapping_mul(8);
        self.update(&[0x80]);
        while self.buflen != 56 {
            self.update(&[0]);
        }
        // 直接追加长度（不走 update，避免 total 再增长）
        let mut blk = self.buf;
        blk[56..64].copy_from_slice(&bits.to_be_bytes());
        self.compress(&blk);
        let mut out = [0u8; 32];
        for i in 0..8 {
            out[i * 4..i * 4 + 4].copy_from_slice(&self.state[i].to_be_bytes());
        }
        out
    }
}

fn sha256_hex(data: &[u8]) -> String {
    let mut h = Sha256::new();
    h.update(data);
    hex(&h.finalize())
}

fn sha256_file(path: &Path) -> String {
    use std::io::Read;
    let mut f = std::fs::File::open(path).expect("打开文件失败");
    let mut h = Sha256::new();
    let mut buf = vec![0u8; 1 << 20];
    loop {
        let n = f.read(&mut buf).expect("读文件失败");
        if n == 0 {
            break;
        }
        h.update(&buf[..n]);
    }
    hex(&h.finalize())
}

fn hex(d: &[u8]) -> String {
    let mut s = String::with_capacity(d.len() * 2);
    for b in d {
        s.push_str(&format!("{:02x}", b));
    }
    s
}

fn display(name: &[u8]) -> String {
    String::from_utf8_lossy(name).into_owned()
}

// ---------------------------------------------------------------------------
// 逐档视图
// ---------------------------------------------------------------------------

struct ArcView {
    label: &'static str,
    /// E-0044 插入序键（文档性字段；行走序已按降序展开于 CHAIN 常量）。
    #[allow(dead_code)]
    key: i32,
    path: PathBuf,
    arch: Archive,
}

impl ArcView {
    fn open(label: &'static str, key: i32, path: PathBuf) -> Self {
        let arch = Archive::open(&path).expect("基准档打不开（语料缺失/已变）");
        ArcView {
            label,
            key,
            path,
            arch,
        }
    }

    /// locale 中性按名命中（E-0042 presence 口径）：非删除、双 hash 全等。
    fn find_neutral(&self, crypt: &CryptTable, name: &[u8]) -> Option<(u32, u32)> {
        probe(crypt, &self.arch.hash_table, name, LocaleKey::NEUTRAL).map(|hit| {
            let e = self.arch.hash_table[hit.slot()];
            (e.locale_platform, e.block_index)
        })
    }

    /// E-0093 严格/宽限探查（查询键显式传参）。
    fn probe_key(
        &self,
        crypt: &CryptTable,
        name: &[u8],
        key: LocaleKey,
    ) -> Option<(ProbeHit, u32, u32)> {
        probe(crypt, &self.arch.hash_table, name, key).map(|hit| {
            let e = self.arch.hash_table[hit.slot()];
            (hit, e.locale_platform, e.block_index)
        })
    }
}

// ---------------------------------------------------------------------------
// 主测试：stdout = 清单全文
// ---------------------------------------------------------------------------

#[test]
fn e0130_effective_inventory() {
    // SHA-256 自校验（FIPS 180-4 标准向量）——实现错了就硬红，不让坏哈希入库。
    assert_eq!(
        sha256_hex(b""),
        "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
    );
    assert_eq!(
        sha256_hex(b"abc"),
        "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
    );

    let corpus = Path::new(CORPUS);
    assert!(corpus.is_dir(), "缺基准语料目录 {CORPUS}");
    let mut out: Vec<String> = Vec::new();
    let mut a = |s: String| out.push(s);

    // ---- 0. 基准身份复核（AGENTS：开工先核目标哈希）----
    a(format!(
        "E-0130 MPQ 覆盖序生效文件集清单终核验（tests/mpq_effective_e0130.rs，产品面抽取，零桥）"
    ));
    a(format!("语料目录: {}", corpus.to_string_lossy()));
    for bin in ["War3.exe", "Game.dll", "Storm.dll"] {
        let p = corpus.join(bin);
        assert!(p.is_file(), "缺基准二进制 {bin}");
        a(format!("  {bin}: sha256 {}", sha256_file(&p)));
    }
    a(
        "  基准断言: War3.exe=487622df…/Game.dll=e04d1716…/Storm.dll=f8f519cf…（docs/EVIDENCE.md）"
            .into(),
    );
    assert_eq!(
        sha256_file(&corpus.join("War3.exe")),
        "487622dfee2dcdb994fa71ea590e60bd165b6183164dede8dacc2f8c7ee5e0f2",
        "War3.exe 哈希与基准身份不符"
    );
    assert_eq!(
        sha256_file(&corpus.join("Game.dll")),
        "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a",
        "Game.dll 哈希与基准身份不符"
    );
    a("装载序契约: E-0003/E-0044（键 8>3>1>0 降序=查找优先序；teen 分支见下）/E-0098；查档 E-0093；抽取=mpq 产品面 read_file".into());
    a(format!(
        "查询 locale/platform: LocaleKey::NEUTRAL（en-US 中性 word=0）；非零 locale 条目单列不并入生效集"
    ));
    a(String::new());

    // ---- teen 分支语料核查 ----
    a("teen 分支（\"(teen)\" 偏好命中时 tx.mpq(0x13)→t.mpq(0x12) 先入链）:".into());
    for n in TEEN {
        let present = corpus.join(n).is_file();
        a(format!(
            "  {n}: {}",
            if present {
                "存在（需登记未决）"
            } else {
                "缺席（分支结构性失活）"
            }
        ));
        assert!(
            !present,
            "语料出现 teen 档 {n}，装载序需按 teen 链重算——登记未决"
        );
    }
    a(format!(
        "本清单生效链: {}",
        CHAIN
            .iter()
            .map(|(n, k)| format!("{n}(key={k})"))
            .collect::<Vec<_>>()
            .join(" -> ")
    ));
    a(String::new());

    // ---- 1. 四档打开与表统计 ----
    let crypt = CryptTable::new();
    let mut archs: Vec<ArcView> = Vec::new();
    for (label, key) in CHAIN {
        let p = corpus.join(label);
        assert!(p.is_file(), "基准档缺席 {label}");
        archs.push(ArcView::open(label, key, p));
    }

    let mut per_arc_named: BTreeMap<&'static str, BTreeMap<Vec<u8>, Vec<u8>>> = BTreeMap::new();
    let mut per_arc_named_blocks: BTreeMap<&'static str, std::collections::BTreeSet<u32>> =
        BTreeMap::new();
    let mut union: BTreeMap<Vec<u8>, ()> = BTreeMap::new();

    for idx in 0..archs.len() {
        let arc = &mut archs[idx];
        a(format!("[{}]", arc.label));
        a(format!(
            "  sha256={} size={}",
            sha256_file(&arc.path),
            arc.path.metadata().unwrap().len()
        ));
        let h = &arc.arch.header;
        a(format!(
            "  头: ver={} shift={}(扇区={}) hash@{:#x}({}槽) block@{:#x}({}条)",
            h.format_version,
            h.block_size_shift,
            arc.arch.sector_size(),
            h.hash_table_pos,
            h.hash_size,
            h.block_table_pos,
            h.block_count
        ));
        let mut free = 0usize;
        let mut dele = 0usize;
        let mut exist: Vec<(&HashEntry, &BlockEntry)> = Vec::new();
        for e in &arc.arch.hash_table {
            if e.block_index == 0xffff_ffff {
                free += 1;
            } else if e.block_index == 0xffff_fffe {
                dele += 1;
            } else {
                let b = &arc.arch.block_table[e.block_index as usize];
                if b.flags & 0x8000_0000 != 0 {
                    exist.push((e, b));
                }
            }
        }
        a(format!(
            "  hash 槽分类: free={free} deleted={dele} existing={}",
            exist.len()
        ));
        let mut lp_dist: BTreeMap<u32, usize> = BTreeMap::new();
        for (e, _) in &exist {
            *lp_dist.entry(e.locale_platform).or_default() += 1;
        }
        let lp_str: Vec<String> = lp_dist.iter().map(|(k, v)| format!("{k:#x}={v}")).collect();
        a(format!(
            "  locale_platform 字分布(existing): {}",
            lp_str.join(" ")
        ));
        let mut flags_dist: BTreeMap<u32, usize> = BTreeMap::new();
        for (_, b) in &exist {
            *flags_dist.entry(b.flags).or_default() += 1;
        }
        let fstr: Vec<String> = flags_dist
            .iter()
            .map(|(k, v)| format!("{k:#010x}={v}"))
            .collect();
        a(format!("  block flags 分布(existing): {}", fstr.join(" ")));
        let total_real: u64 = exist.iter().map(|(_, b)| b.real_size as u64).sum();
        a(format!("  existing 实长合计={total_real} B"));

        // (listfile)
        let raw = arc
            .arch
            .read_file(&crypt, b"(listfile)")
            .expect("(listfile) 抽取失败——基准档结构异常");
        let mut named: BTreeMap<Vec<u8>, Vec<u8>> = BTreeMap::new();
        let mut stale = 0usize;
        for line in raw.split(|&b| b == b'\n') {
            let line = if line.ends_with(b"\r") {
                &line[..line.len() - 1]
            } else {
                line
            };
            if line.is_empty() {
                continue;
            }
            let low = line.to_ascii_lowercase();
            if named.contains_key(&low) {
                continue;
            }
            if arc.find_neutral(&crypt, line).is_none() {
                stale += 1;
                continue;
            }
            named.insert(low, line.to_vec());
        }
        let nlines = raw.split(|&b| b == b'\n').filter(|l| !l.is_empty()).count();
        a(format!(
            "  (listfile): {nlines} 行 → 本档按名命中 {} 名（listfile 陈旧名 {stale}）",
            named.len()
        ));
        let blocks: std::collections::BTreeSet<u32> = named
            .values()
            .filter_map(|sp| arc.find_neutral(&crypt, sp).map(|(_, bi)| bi))
            .collect();
        per_arc_named.insert(arc.label, named.clone());
        per_arc_named_blocks.insert(arc.label, blocks);
        for low in named.keys() {
            union.entry(low.clone()).or_insert(());
        }
        a(String::new());
    }
    // 外部名单锚定的档内元数据文件（listfile 内容不含其名，但按名可达=生效面的一部分）：
    // "(listfile)"/"(attributes)" 四档均在档（special 探查+主清单 special 段）；
    // "(signature)"/"(user data)" 四档全缺（[嵌套档案候选] special 探查段留档）。
    for extra in [&b"(listfile)".to_vec()[..], b"(attributes)"] {
        union.insert(extra.to_vec(), ());
    }

    // ---- 2. 未命名存量 ----
    a("[未命名存量]（现有 hash 条目 − 该档可按名命中条目；本语料实测恰为 (listfile)/(attributes) 两元数据文件自身（已由外部名单锚定并入 union，见逐文件清单 \"(\" 开头行），故此处计数即两文件块的复核）".into());
    for arc in &archs {
        let mut exist_blocks = std::collections::BTreeSet::new();
        for e in &arc.arch.hash_table {
            if e.block_index != 0xffff_ffff && e.block_index != 0xffff_fffe {
                if arc.arch.block_table[e.block_index as usize].flags & 0x8000_0000 != 0 {
                    exist_blocks.insert(e.block_index);
                }
            }
        }
        let named_b = &per_arc_named_blocks[arc.label];
        let unnamed: Vec<u32> = exist_blocks.difference(named_b).copied().collect();
        let size: u64 = unnamed
            .iter()
            .map(|b| arc.arch.block_table[*b as usize].real_size as u64)
            .sum();
        a(format!(
            "  {}: existing 块 {}，本档 listfile 覆盖 {}，未命名 {} 块（实长 {size} B）",
            arc.label,
            exist_blocks.len(),
            exist_blocks.intersection(named_b).count(),
            unnamed.len()
        ));
    }
    a(String::new());

    // ---- 3. 生效文件集解析 ----
    struct Row {
        low: Vec<u8>,
        sp: Vec<u8>,
        winner: &'static str,
        match_kind: &'static str,
        lp: u32,
        real: u64,
        sha_or_err: String,
    }
    let mut rows: Vec<Row> = Vec::new();
    let mut err_hist: BTreeMap<String, usize> = BTreeMap::new();
    let mut absent: Vec<Vec<u8>> = Vec::new();
    let order: Vec<&'static str> = CHAIN.iter().map(|(n, _)| *n).collect();
    for (low, _) in &union {
        // 规范拼写：优先取优先序首个含名档的 listfile 拼写；外部锚定名（(listfile)/
        // (attributes)，不在任何 listfile 内容里）回落到小写名自身。
        let sp = canonical_spelling(&per_arc_named, &order, low);
        let mut done = false;
        for ai in 0..archs.len() {
            let arc = &mut archs[ai];
            let hit = arc.probe_key(&crypt, &sp, LocaleKey::NEUTRAL);
            let Some((hit, lp, bi)) = hit else { continue };
            let kind = match hit {
                ProbeHit::Exact(_) => "exact",
                ProbeHit::Grace(_) => "grace",
            };
            let real = arc.arch.block_table[bi as usize].real_size as u64;
            match arc.arch.read_file(&crypt, &sp) {
                Ok(data) => {
                    assert_eq!(data.len() as u64, real, "{}: 抽取长度≠实长", display(&sp));
                    rows.push(Row {
                        low: low.clone(),
                        sp: sp.clone(),
                        winner: arc.label,
                        match_kind: kind,
                        lp,
                        real,
                        sha_or_err: sha256_hex(&data),
                    });
                }
                Err(e) => {
                    let msg = e.to_string();
                    let class = if msg.contains("法链式") {
                        "MULTI_METHOD_CHAIN".to_string()
                    } else if msg.contains("无解码器") {
                        format!("NO_DECODER({})", {
                            // 无解码器文案携带标记字节：压缩标记 {other:#x} 无解码器
                            let seg = msg.split("压缩标记 ").nth(1).unwrap_or("?");
                            seg.split(" ").next().unwrap_or("?").trim_end().to_string()
                        })
                    } else {
                        format!("OTHER({})", msg.chars().take(60).collect::<String>())
                    };
                    *err_hist.entry(class.clone()).or_default() += 1;
                    rows.push(Row {
                        low: low.clone(),
                        sp: sp.clone(),
                        winner: arc.label,
                        match_kind: kind,
                        lp,
                        real,
                        sha_or_err: format!("ERR:{class}"),
                    });
                }
            }
            done = true;
            break;
        }
        if !done {
            absent.push(low.clone());
            rows.push(Row {
                low: low.clone(),
                sp: sp.clone(),
                winner: "-",
                match_kind: "-",
                lp: 0,
                real: 0,
                sha_or_err: "ABSENT".into(),
            });
        }
    }
    assert!(
        absent.is_empty(),
        "四档全缺名 {} 个（listfile 陈旧名）",
        absent.len()
    );
    let ok_n = rows
        .iter()
        .filter(|r| !r.sha_or_err.starts_with("ERR:"))
        .count();
    let err_n: usize = err_hist.values().sum();
    a(
        "[生效文件集] 优先序行走（War3Patch→War3xLocal→War3x→war3；严格/宽限=LocaleKey::NEUTRAL）"
            .into(),
    );
    a(format!(
        "  union 名总数={}; 胜出={}; 四档全缺={}; 抽取错误={}",
        union.len(),
        ok_n,
        absent.len(),
        err_n
    ));
    let estr: Vec<String> = err_hist.iter().map(|(k, v)| format!("{k}={v}")).collect();
    a(format!(
        "  错误分布: {}",
        if estr.is_empty() {
            "无".into()
        } else {
            estr.join(" ")
        }
    ));
    let mut wd: BTreeMap<&'static str, usize> = BTreeMap::new();
    let mut wb: BTreeMap<&'static str, u64> = BTreeMap::new();
    for r in &rows {
        if r.winner != "-" && !r.sha_or_err.starts_with("ERR:") {
            *wd.entry(r.winner).or_default() += 1;
            *wb.entry(r.winner).or_default() += r.real;
        }
    }
    let order: Vec<&'static str> = CHAIN.iter().map(|(n, _)| *n).collect();
    let wdstr: Vec<String> = order
        .iter()
        .filter(|l| wd.contains_key(**l))
        .map(|l| format!("{l}={}({:.1}MB)", wd[l], wb[l] as f64 / 1048576.0))
        .collect();
    a(format!("  胜出档分布: {}", wdstr.join(" ")));
    let exact_n = rows.iter().filter(|r| r.match_kind == "exact").count();
    let grace_n = rows.iter().filter(|r| r.match_kind == "grace").count();
    a(format!("  匹配类型: exact={exact_n} grace={grace_n}"));
    let mut nonneutral: std::collections::BTreeSet<u32> = std::collections::BTreeSet::new();
    for r in &rows {
        if r.winner != "-" && r.lp != 0 {
            nonneutral.insert(r.lp);
        }
    }
    let nnstr: Vec<String> = nonneutral.iter().map(|v| format!("{v:#x}")).collect();
    a(format!(
        "  胜出条目非零 locale word: {}",
        if nnstr.is_empty() {
            "无（全 0=en-US 中性）".into()
        } else {
            nnstr.join(" ")
        }
    ));
    assert!(
        nonneutral.is_empty(),
        "胜出条目含非零 locale word——生效集依赖查询 locale，登记未决"
    );
    a("  ---- 逐文件清单（name|胜出档|匹配|locale_word|实长B|sha256；按名排序）----".into());
    let mut sorted_rows: Vec<&Row> = rows.iter().collect();
    sorted_rows.sort_by(|x, y| x.low.cmp(&y.low));
    for r in &sorted_rows {
        a(format!(
            "{}|{}|{}|{:#x}|{}|{}",
            display(&r.sp),
            r.winner,
            r.match_kind,
            r.lp,
            r.real,
            r.sha_or_err
        ));
    }
    a(String::new());

    // ---- 4. E-0042 presence 重验 ----
    let text42 = std::fs::read_to_string(E0042_SUMMARY).expect("E-0042 摘要在库缺失");
    let mut pres: Vec<Vec<String>> = Vec::new();
    let mut in_sec = false;
    for ln in text42.lines() {
        if ln.trim() == "[presence]" {
            in_sec = true;
            continue;
        }
        if in_sec {
            if ln.starts_with('[') {
                break;
            }
            if ln.starts_with('#') || ln.trim().is_empty() {
                continue;
            }
            pres.push(ln.split('\t').map(|s| s.to_string()).collect());
        }
    }
    a("[E-0042 presence 重验] 逐名哈希探查（locale 中性口径=E-0042 presence()）".into());
    a("  口径注记: E-0042 [presence] archive 列=其行走序（war3→War3x→War3xLocal→War3Patch，低优先序先报）首个命中档；本重验核「状态一致 + 记录档确含该名」，另按 E-0044 键序报生效档（覆盖源勘正单列，不算不一致）".into());
    let mut mism = 0usize;
    let mut st_exact = 0usize;
    let mut st_variant = 0usize;
    let mut st_missing = 0usize;
    let mut refined = 0usize;
    let mut win42: BTreeMap<&'static str, usize> = BTreeMap::new();
    for parts in &pres {
        let state = parts[0].as_str();
        let rec_arc = parts[1].as_str();
        let path = parts[2].clone();
        let pb = path.as_bytes().to_vec();
        let mut present: BTreeMap<&'static str, &'static str> = BTreeMap::new();
        let var: Option<Vec<u8>> = if path.to_lowercase().ends_with(".mdl") {
            let mut v = pb[..pb.len() - 4].to_vec();
            v.extend_from_slice(b".mdx");
            Some(v)
        } else {
            None
        };
        for arc in &archs {
            if arc.find_neutral(&crypt, &pb).is_some() {
                present.insert(arc.label, "exact");
            } else if let Some(v) = &var {
                if arc.find_neutral(&crypt, v).is_some() {
                    present.insert(arc.label, "variant");
                }
            }
        }
        let new_state = if present.is_empty() {
            "missing"
        } else if present.values().any(|s| *s == "exact") {
            "exact"
        } else {
            "variant"
        };
        match new_state {
            "exact" => st_exact += 1,
            "variant" => st_variant += 1,
            _ => st_missing += 1,
        }
        let mut ok = new_state == state;
        if state != "missing" {
            ok &= present.get(rec_arc).copied() == Some(state);
        }
        if !present.is_empty() {
            let winner = *order.iter().find(|l| present.contains_key(**l)).unwrap();
            *win42.entry(winner).or_default() += 1;
            if winner != rec_arc {
                refined += 1;
                a(format!(
                    "  覆盖源勘正: {path} E-0042 记 {rec_arc}（该档确含），生效档={winner}（多档同名）"
                ));
            }
        }
        if !ok {
            mism += 1;
            let cur: Vec<String> = present.keys().map(|k| k.to_string()).collect();
            a(format!(
                "  MISMATCH: {path} 原={state}/{rec_arc} 现={new_state}/{}",
                cur.join(",")
            ));
        }
    }
    a(format!(
        "  重验 {} 条：exact={st_exact} variant={st_variant} missing={st_missing}；状态/记录档不一致 {mism} 条；覆盖源勘正（生效档≠记录档）{refined} 条",
        pres.len()
    ));
    let wstr: Vec<String> = order
        .iter()
        .filter(|l| win42.contains_key(**l))
        .map(|l| format!("{l}={}", win42[l]))
        .collect();
    a(format!("  119 条生效档分布: {}", wstr.join(" ")));
    assert_eq!(pres.len(), 119, "E-0042 [presence] 行数≠119，库基线已变");
    assert_eq!(mism, 0, "E-0042 presence 重验出现不一致");
    assert_eq!(
        (st_exact, st_variant, st_missing),
        (88, 11, 20),
        "E-0042 状态分布漂移"
    );
    a("  断言: 119 条状态逐一吻合 E-0042（88 exact + 11 variant + 20 missing）且记录档确含该名 = 通过".into());
    a(String::new());

    // ---- 5. 光标面档案侧 ----
    a("[光标面档案侧]（按名哈希探查；消费面证据见 docs/evidence/e0130.md）".into());
    let mut cursor_names: Vec<&Vec<u8>> = union
        .keys()
        .filter(|n| n.to_ascii_lowercase().windows(6).any(|w| w == b"cursor"))
        .collect();
    cursor_names.sort();
    a(format!(
        "  union 中含 \"cursor\" 的名: {}",
        cursor_names.len()
    ));
    for low in cursor_names {
        let sp = canonical_spelling(&per_arc_named, &order, low);
        let mut hits: Vec<String> = Vec::new();
        for arc in &archs {
            if let Some((_, lp, bi)) = arc.probe_key(&crypt, &sp, LocaleKey::NEUTRAL) {
                hits.push(format!("{}(lp={lp:#x},bi={bi})", arc.label));
            }
        }
        a(format!(
            "    {} -> {}",
            display(&sp),
            if hits.is_empty() {
                "四档全缺".into()
            } else {
                hits.join(", ")
            }
        ));
    }
    for pn in [
        &b"war3skins\\cursors"[..],
        b"BlizzardCursor.cur",
        b"war3skins\\cursors\\cursor.blp",
    ] {
        let mut hits = Vec::new();
        for arc in &archs {
            if arc.find_neutral(&crypt, pn).is_some() {
                hits.push(arc.label);
            }
        }
        a(format!(
            "  按名探查 {}: {}",
            display(pn),
            if hits.is_empty() {
                "四档全缺".into()
            } else {
                hits.join(", ")
            }
        ));
    }
    let mut skins: Vec<&Vec<u8>> = union
        .keys()
        .filter(|n| n.to_ascii_lowercase().starts_with(b"war3skins"))
        .collect();
    skins.sort();
    a(format!("  war3skins 前缀名: {} 个", skins.len()));
    let cap = skins.len().min(60);
    for low in &skins[..cap] {
        let sp = canonical_spelling(&per_arc_named, &order, low);
        for arc in &archs {
            if arc.find_neutral(&crypt, &sp).is_some() {
                a(format!("    {} -> {}", display(&sp), arc.label));
                break;
            }
        }
    }
    if skins.len() > 60 {
        a(format!(
            "    …（其余 {} 个略，全量见上方逐文件清单 war3skins 行）",
            skins.len() - 60
        ));
    }
    a(String::new());

    // ---- 6. 嵌套档案候选 ----
    a(
        "[嵌套档案候选] union 内 .mpq/.w3mod 后缀名 + 已知嵌套名按名探查（E-0098 嵌套挂载面）"
            .into(),
    );
    let mut nested: Vec<&Vec<u8>> = union
        .keys()
        .filter(|n| {
            let l = n.to_ascii_lowercase();
            l.ends_with(b".mpq") || l.ends_with(b".w3mod")
        })
        .collect();
    nested.sort();
    for low in nested {
        let sp = canonical_spelling(&per_arc_named, &order, low);
        let mut hits: Vec<String> = Vec::new();
        for arc in &archs {
            if arc.find_neutral(&crypt, &sp).is_some() {
                hits.push(arc.label.to_string());
            }
        }
        a(format!(
            "    {} -> {}",
            display(&sp),
            if hits.is_empty() {
                "四档全缺".into()
            } else {
                hits.join(", ")
            }
        ));
    }
    for cand in [
        &b"war3.mpq"[..],
        b"War3x.mpq",
        b"war3xlocal.mpq",
        b"w3mod.mpq",
        b"(attributes)",
        b"(signature)",
        b"(user data)",
    ] {
        let mut hits = Vec::new();
        for arc in &archs {
            if arc.find_neutral(&crypt, cand).is_some() {
                hits.push(arc.label);
            }
        }
        a(format!(
            "  按名探查 {}: {}",
            display(cand),
            if hits.is_empty() {
                "四档全缺".into()
            } else {
                hits.join(", ")
            }
        ));
    }
    a(String::new());

    // ---- 7. 散文件层 ----
    a("[散文件层]（安装根本地盘文件；E-0093: mode&3 非零时本地盘门先于各档 MPQ 探查，命中即覆盖同路径档内条目；门开关=注册表 Allow Local Files 运行态，非本清单可定）".into());
    let mut loose: Vec<(String, u64, String)> = Vec::new();
    fn walk(dir: &Path, base: &Path, acc: &mut Vec<(String, u64, String)>) {
        let mut entries: Vec<_> = std::fs::read_dir(dir)
            .expect("read_dir 失败")
            .filter_map(|e| e.ok())
            .collect();
        entries.sort_by_key(|e| e.file_name());
        for e in entries {
            let p = e.path();
            if p.is_dir() {
                walk(&p, base, acc);
            } else if p.is_file() {
                let rel = p
                    .strip_prefix(base)
                    .unwrap()
                    .to_string_lossy()
                    .replace('/', "\\");
                acc.push((rel, p.metadata().unwrap().len(), sha256_file(&p)));
            }
        }
    }
    walk(corpus, corpus, &mut loose);
    loose.sort();
    let mut overlap = 0usize;
    for (rel, size, h) in &loose {
        let mut mark = "";
        if union.contains_key(&rel.to_lowercase().into_bytes()) {
            overlap += 1;
            mark = " [与档内同名路径重叠——门开则覆盖]";
        }
        a(format!("  {rel}|{size}|{h}{mark}"));
    }
    a(format!(
        "  散文件合计 {} 个；与档内 union 同名路径 {overlap} 个",
        loose.len()
    ));

    let summary = out.join("\n") + "\n";
    print!("{summary}");
    // 汇总数自洽断言
    assert_eq!(rows.len(), union.len(), "行数与 union 数不一致");
    assert_eq!(ok_n + err_n, union.len(), "胜出+错误≠union");
}

fn canonical_spelling<'a>(
    per_arc_named: &BTreeMap<&'static str, BTreeMap<Vec<u8>, Vec<u8>>>,
    order: &[&'static str],
    low: &[u8],
) -> Vec<u8> {
    for l in order {
        if let Some(sp) = per_arc_named[l].get(low) {
            return sp.clone();
        }
    }
    low.to_vec()
}
