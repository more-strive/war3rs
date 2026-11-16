//! 语料基线口径锁（E-0130 生效文件集口径的**名字级+身份级**快锁）。
//!
//! 口径来源与逐项证据链见 `docs/P4_CORPUS_BASELINE_AUDIT.md`（本班刀②盘整报告）。
//! 本测试把 E-0130 面一清单（`evidence/summaries/e0130-mpq-effective.txt`，
//! 双跑同哈希）里**已登记但尚未被断言钉住的口径计数**转成硬断言：
//! - 身份级：War3.exe/Game.dll/Storm.dll（E-0001/E-0033/E-0038）+ 四档 MPQ
//!   sha256/size/哈希表槽分类（E-0130 清单登记值）；
//! - 名字级：union=17493、胜出（名字级，含生效但内容报错的 MULTI_METHOD_CHAIN
//!   2863 名的归档归属）=War3Patch 770/War3xLocal 998/War3x 5678/war3 10047
//!   〔内容可读口径=E-0130 登记 14630=770/998/5507/7355，归 mpq_effective_e0130
//!   抽取面承载〕、exact=17493 grace=0、四档全缺=0、locale_platform 全 0x0、
//!   各档 listfile 按名命中数（768/1133/5841/10682，陈旧名 0）、未命名存量
//!   每档恰 2、teen 分支死、散文件 33/与档内同名重叠 10
//!   〔33→36=2026-11-13 E-0130 增补重登记（语料装入批带入三件首登）→
//!   36→33=2026-11-16 E-0130 增补回调：2026-11-13 语料清理移除三件观测
//!   遗留物（Maps 两图+Replay\LastReplay.w3g）后常量未随回调，现存 33 件
//!   逐件 size+sha256 与原 33 登记全等；见 e0130.md 增补节〕。
//!   散文件计数范围是 E-0130 登记的安装根文件、Movies 和 redist\miles；
//!   Maps/Replay 是独立地图/回放语料，不属于该散文件基线。
//!
//! 与 `mpq_effective_e0130.rs` 的分工（不重复其断言面）：E-0042 presence 重验
//! 119 条（88/11/20）与内容级 SHA-256 全量清单、抽取错误 2863（MULTI_METHOD_
//! CHAIN）**仍由该测试钉**（它含产品面逐文件抽取）；本测试只做名字级+身份级，
//! 不抽取任何内容文件（除四档 `(listfile)`），使语料漂移在秒级暴露。
//!
//! 依据惯例：语料目录缺席=显式跳过并注明（`mpq_e0025.rs` 先例，eprintln+return）；
//! 路径一律 `CARGO_MANIFEST_DIR` 绝对展开——避免 E-0130 未决①登记过的
//! 「相对路径在 cargo test CWD 下永不命中→静默跳过」坑。目录在但要件缺/数字漂=
//! 测试红（诚实失败），不做降级。

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use war3::mpq::lookup::{probe, LocaleKey, ProbeHit};
use war3::mpq::{Archive, BlockEntry, CryptTable, HashEntry};

const CORPUS: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../testdata/WarcraftIIIFrozenThrone"
);

/// E-0044 键序：链按键值降序=查找优先序（与 mpq_effective_e0130.rs 同表）。
const CHAIN: [(&str, i32); 4] = [
    ("War3Patch.mpq", 8),
    ("War3xLocal.mpq", 3),
    ("War3x.mpq", 1),
    ("war3.mpq", 0),
];
/// teen 分支两档（E-0044；语料实测缺席=分支死，E-0130/E-0132 双面互证）。
const TEEN: [&str; 2] = ["tx.mpq", "t.mpq"];

/// 三二进制身份（EVIDENCE.md 基准表；Storm.dll 出处 E-0038/E-0044）。
const BIN_IDENTITY: [(&str, &str); 3] = [
    (
        "War3.exe",
        "487622dfee2dcdb994fa71ea590e60bd165b6183164dede8dacc2f8c7ee5e0f2",
    ),
    (
        "Game.dll",
        "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a",
    ),
    (
        "Storm.dll",
        "f8f519cfaa6275a5172a014f0abed2212284390a33f1194677155a7d408e63eb",
    ),
];

/// 四档身份与登记口径（E-0130 面一清单逐档段）：
/// (档名, sha256, size, hash 槽数, block 条数, free, deleted, existing,
///  existing 实长合计 B, listfile 行数, 按名命中数)。
const ARCHIVE_BASELINE: [(
    &str,
    &str,
    u64,
    u32,
    u32,
    usize,
    usize,
    usize,
    u64,
    usize,
    usize,
); 4] = [
    (
        "War3Patch.mpq",
        "873825f51ea7213e6a62a40f52967036d6f980411d1f7d76172febe12723b53f",
        55_646_795,
        2048,
        770,
        1278,
        0,
        770,
        75_140_397,
        768,
        768,
    ),
    (
        "War3xLocal.mpq",
        "973f32a69d4f4587eb386b85cf4a672be2e86e78e06307a4023b9d695094f86e",
        100_480_115,
        2048,
        1135,
        913,
        0,
        1135,
        107_690_286,
        1133,
        1133,
    ),
    (
        "War3x.mpq",
        "511889af46359e9c01dd421c1d61818f0d5ea320f016cd281ef22e68d8bbd5da",
        356_761_476,
        8192,
        5867,
        2349,
        0,
        5843,
        398_875_024,
        5841,
        5841,
    ),
    (
        "war3.mpq",
        "0516a94a2b31ddbf63a305ee59c95e602eee817c1e7f4eb6d1968f522c74799c",
        451_831_950,
        16384,
        10709,
        5700,
        0,
        10684,
        695_852_568,
        10682,
        10682,
    ),
];

/// 生效集口径（E-0130 生效文件集要点+EVIDENCE.md E-0130 索引行）。
///
/// 口径注记：**名字级**胜出分布（本测试探查面，不抽内容）= 内容级登记分布
/// + 该档生效但内容读取报错（MULTI_METHOD_CHAIN）的行数——登记值
/// 770/998/5507/7355（内容可读，合计 14630）+ 0/0/171/2692（合计 2863）＝
/// 770/998/5678/10047（合计 17493=union，四档全缺 0）。错误行归档分布出自
/// 登记清单 `evidence/summaries/e0130-mpq-effective.txt` 逐文件段（E-0130 产物）；
/// 内容级分布与错误数仍由 `mpq_effective_e0130.rs` 抽取面承载。
const UNION_NAMES: usize = 17493;
const WINNER_TOTAL: usize = 17493;
const WINNER_DIST: [(&str, usize); 4] = [
    ("War3Patch.mpq", 770),
    ("War3xLocal.mpq", 998),
    ("War3x.mpq", 5678),
    ("war3.mpq", 10047),
];
const MATCH_EXACT: usize = 17493;
const MATCH_GRACE: usize = 0;
const UNNAMED_PER_ARCHIVE: usize = 2; // 恰为 (listfile)/(attributes) 自身（E-0130 未决③闭合）
/// 33→36=2026-11-13 E-0130 增补重登记（三件装入批带入首登）→36→33=
/// 2026-11-16 E-0130 增补回调（U3 重登记循环后改数）：2026-11-13 09:37
/// 语料清理移除三件观测遗留物（Maps\2_20260811174946.w3x、
/// Maps\DotA v6.83d.w3x、Replay\LastReplay.w3g——380d7a8 处方执行），
/// 常量未随清理回调悬红；现存 33 件逐件 size+sha256 与原 33 登记
/// （summaries/e0130-mpq-effective.txt 散文件段）全等；三件与档内
/// union 零同名→重叠仍 10。见 e0130.md 增补节。
const LOOSE_FILES: usize = 33;
const LOOSE_OVERLAP: usize = 10;

// ---------------------------------------------------------------------------
// 自足流式 SHA-256（FIPS 180-4；与 mpq_effective_e0130.rs 同实现先例——
// crate 零 sha2 主依赖，测试间不引依赖）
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
        for (i, word) in block.chunks_exact(4).enumerate() {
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
        let (mut a, mut b, mut c, mut d, mut e, mut f, mut g, mut h) = (
            self.state[0],
            self.state[1],
            self.state[2],
            self.state[3],
            self.state[4],
            self.state[5],
            self.state[6],
            self.state[7],
        );
        for i in 0..64 {
            let s1 = e.rotate_right(6) ^ e.rotate_right(11) ^ e.rotate_right(25);
            let ch = (e & f) ^ (!e & g);
            let t1 = h
                .wrapping_add(s1)
                .wrapping_add(ch)
                .wrapping_add(K[i])
                .wrapping_add(w[i]);
            let s0 = a.rotate_right(2) ^ a.rotate_right(13) ^ a.rotate_right(22);
            let maj = (a & b) ^ (a & c) ^ (b & c);
            let t2 = s0.wrapping_add(maj);
            h = g;
            g = f;
            f = e;
            e = d.wrapping_add(t1);
            d = c;
            c = b;
            b = a;
            a = t1.wrapping_add(t2);
        }
        for i in 0..8 {
            self.state[i] = self.state[i].wrapping_add([a, b, c, d, e, f, g, h][i]);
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
        s.push_str(&format!("{b:02x}"));
    }
    s
}

// ---------------------------------------------------------------------------
// 逐档视图（与 mpq_effective_e0130.rs 同形）
// ---------------------------------------------------------------------------

struct ArcView {
    label: &'static str,
    arch: Archive,
}

impl ArcView {
    fn open(label: &'static str, path: PathBuf) -> Self {
        let arch = Archive::open(&path).expect("基准档打不开（语料缺失/已变）");
        ArcView { label, arch }
    }

    /// locale 中性按名命中（E-0042 presence 口径/E-0093 探查形状）。
    fn find_neutral(&self, crypt: &CryptTable, name: &[u8]) -> Option<(u32, u32)> {
        probe(crypt, &self.arch.hash_table, name, LocaleKey::NEUTRAL).map(|hit| {
            let e = self.arch.hash_table[hit.slot()];
            (e.locale_platform, e.block_index)
        })
    }

    /// E-0093 严格/宽限探查（匹配类型 exact/grace 由 ProbeHit 判）。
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

/// 规范拼写：优先序首个含名档的 listfile 拼写；外部锚定名回落小写名自身
/// （与 mpq_effective_e0130.rs::canonical_spelling 同口径）。
fn canonical_spelling<'a>(
    per_arc_named: &BTreeMap<&'static str, BTreeMap<Vec<u8>, Vec<u8>>>,
    low: &[u8],
) -> Vec<u8> {
    for l in CHAIN.iter().map(|(n, _)| *n) {
        if let Some(sp) = per_arc_named[l].get(low) {
            return sp.clone();
        }
    }
    low.to_vec()
}

// ---------------------------------------------------------------------------
// 主测试
// ---------------------------------------------------------------------------

#[test]
fn baseline_corpus_audit_e0130() {
    // ---- 0. SHA-256 自校验（FIPS 180-4 标准向量）——实现错了就硬红 ----
    assert_eq!(
        sha256_hex(b""),
        "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
    );
    assert_eq!(
        sha256_hex(b"abc"),
        "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
    );

    // ---- 1. 语料在档性：目录缺席=显式跳过并注明（不做静默假绿） ----
    let corpus = Path::new(CORPUS);
    if !corpus.is_dir() {
        eprintln!(
            "跳过：基准语料目录不在本机（{CORPUS}）——语料基线口径锁不适用；\
             目录存在但内容缺失/漂移仍会红（诚实失败）"
        );
        return;
    }

    // ---- 2. 三二进制身份（EVIDENCE 基准表） ----
    for (bin, want) in BIN_IDENTITY {
        let p = corpus.join(bin);
        assert!(p.is_file(), "缺基准二进制 {bin}");
        let got = sha256_file(&p);
        assert_eq!(got, want, "{bin} 哈希与基准身份不符（语料已变？）");
    }

    // ---- 3. teen 分支死（E-0044 分支/E-0130+E-0132 双面互证） ----
    for n in TEEN {
        assert!(
            !corpus.join(n).is_file(),
            "语料出现 teen 档 {n}，装载序需按 teen 链重算——登记未决"
        );
    }

    // ---- 4. 四档：身份 + 表统计 + locale 全零 ----
    let crypt = CryptTable::new();
    let mut archs: Vec<ArcView> = Vec::new();
    let mut per_arc_named: BTreeMap<&'static str, BTreeMap<Vec<u8>, Vec<u8>>> = BTreeMap::new();
    let mut per_arc_named_blocks: BTreeMap<&'static str, BTreeSet<u32>> = BTreeMap::new();
    let mut union: BTreeSet<Vec<u8>> = BTreeSet::new();

    for (
        label,
        want_sha,
        want_size,
        want_hash_slots,
        want_blocks,
        want_free,
        want_dele,
        want_exist,
        want_real,
        want_lines,
        want_named,
    ) in ARCHIVE_BASELINE
    {
        let p = corpus.join(label);
        assert!(p.is_file(), "基准档缺席 {label}");
        assert_eq!(
            p.metadata().expect("stat 失败").len(),
            want_size,
            "{label} 文件大小与登记基线不符"
        );
        assert_eq!(sha256_file(&p), want_sha, "{label} 哈希与登记基线不符");

        let mut arc = ArcView::open(label, p);
        let h = &arc.arch.header;
        assert_eq!(h.hash_size, want_hash_slots, "{label} hash 槽数漂移");
        assert_eq!(h.block_count, want_blocks, "{label} block 条数漂移");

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
        assert_eq!(free, want_free, "{label} free 槽数漂移");
        assert_eq!(dele, want_dele, "{label} deleted 槽数漂移");
        assert_eq!(exist.len(), want_exist, "{label} existing 槽数漂移");
        let total_real: u64 = exist.iter().map(|(_, b)| b.real_size as u64).sum();
        assert_eq!(total_real, want_real, "{label} existing 实长合计漂移");
        // locale 维定案（E-0130）：existing 条目 locale_platform 全 0x0=en-US 中性。
        for (e, _) in &exist {
            assert_eq!(
                e.locale_platform, 0,
                "{label} 出现非零 locale_platform 条目——E-0130 语言维定案被推翻，登记未决"
            );
        }

        // (listfile) 抽取 + 按名命中（陈旧名计数）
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
        assert_eq!(nlines, want_lines, "{label} (listfile) 行数漂移");
        assert_eq!(named.len(), want_named, "{label} listfile 按名命中数漂移");
        assert_eq!(stale, 0, "{label} listfile 陈旧名非零（E-0130 登记 0）");

        let blocks: BTreeSet<u32> = named
            .values()
            .filter_map(|sp| arc.find_neutral(&crypt, sp).map(|(_, bi)| bi))
            .collect();
        per_arc_named.insert(arc.label, named);
        per_arc_named_blocks.insert(arc.label, blocks);
        for low in per_arc_named[arc.label].keys() {
            union.insert(low.clone());
        }
        archs.push(arc);
    }

    // 外部名单锚定的档内元数据文件并入 union（E-0130：listfile 内容不含其名但按名可达）。
    union.insert(b"(listfile)".to_vec());
    union.insert(b"(attributes)".to_vec());

    // ---- 5. 未命名存量：每档恰 2 块（(listfile)/(attributes) 自身；E-0130 未决③闭合） ----
    for arc in &archs {
        let mut exist_blocks = BTreeSet::new();
        for e in &arc.arch.hash_table {
            if e.block_index != 0xffff_ffff && e.block_index != 0xffff_fffe {
                if arc.arch.block_table[e.block_index as usize].flags & 0x8000_0000 != 0 {
                    exist_blocks.insert(e.block_index);
                }
            }
        }
        let named_b = &per_arc_named_blocks[arc.label];
        let unnamed = exist_blocks.difference(named_b).count();
        assert_eq!(
            unnamed, UNNAMED_PER_ARCHIVE,
            "{} 未命名存量≠{UNNAMED_PER_ARCHIVE}（E-0130 定案=两元数据文件自身）",
            arc.label
        );
    }

    // ---- 6. 生效集名字级口径：union / 胜出分布 / 匹配类型 / 四档全缺 ----
    assert_eq!(
        union.len(),
        UNION_NAMES,
        "union 名总数漂移（E-0130 登记 {UNION_NAMES}）——语料或覆盖序已变，走 E-0130 重登记"
    );
    let mut wd: BTreeMap<&'static str, usize> = BTreeMap::new();
    let mut exact_n = 0usize;
    let mut grace_n = 0usize;
    let mut absent: Vec<Vec<u8>> = Vec::new();
    for low in &union {
        let sp = canonical_spelling(&per_arc_named, low);
        let mut done = false;
        for arc in &archs {
            if let Some((hit, _lp, _bi)) = arc.probe_key(&crypt, &sp, LocaleKey::NEUTRAL) {
                match hit {
                    ProbeHit::Exact(_) => exact_n += 1,
                    ProbeHit::Grace(_) => grace_n += 1,
                }
                *wd.entry(arc.label).or_default() += 1;
                done = true;
                break;
            }
        }
        if !done {
            absent.push(low.clone());
        }
    }
    assert!(
        absent.is_empty(),
        "四档全缺名 {} 个（listfile 陈旧名/外部锚定名失效）",
        absent.len()
    );
    let winner_total: usize = wd.values().sum();
    assert_eq!(
        winner_total, WINNER_TOTAL,
        "胜出总数漂移（E-0130 登记 {WINNER_TOTAL}）"
    );
    for (label, want) in WINNER_DIST {
        assert_eq!(
            wd.get(label).copied().unwrap_or(0),
            want,
            "{label} 胜出数漂移（E-0130 登记 {want}）"
        );
    }
    assert_eq!(
        (exact_n, grace_n),
        (MATCH_EXACT, MATCH_GRACE),
        "匹配类型漂移（E-0130 登记 exact={MATCH_EXACT} grace={MATCH_GRACE}）"
    );

    // ---- 7. 散文件层：合计/与档内同名重叠（E-0093 本地盘门覆盖候选面） ----
    let mut loose = 0usize;
    let mut overlap = 0usize;
    // E-0130 的 33 件散文件登记覆盖安装根文件、Movies 和 redist\miles。
    // Maps 下的地图与 Replay 下的 LastReplay.w3g 是其他测试/运行期语料，
    // 不进入安装根散文件基线；递归扫描时显式跳过这两个目录。
    let mut stack = vec![corpus.to_path_buf()];
    while let Some(dir) = stack.pop() {
        let mut entries: Vec<_> = std::fs::read_dir(&dir)
            .expect("read_dir 失败")
            .filter_map(|e| e.ok())
            .collect();
        entries.sort_by_key(|e| e.file_name());
        for e in entries {
            let p = e.path();
            if p.is_dir() {
                let rel_dir = p
                    .strip_prefix(corpus)
                    .expect("strip_prefix 失败")
                    .to_string_lossy()
                    .replace('/', "\\")
                    .to_ascii_lowercase();
                if rel_dir == "maps" || rel_dir == "replay" {
                    continue;
                }
                stack.push(p);
            } else if p.is_file() {
                loose += 1;
                let rel = p
                    .strip_prefix(corpus)
                    .expect("strip_prefix 失败")
                    .to_string_lossy()
                    .replace('/', "\\")
                    .to_ascii_lowercase()
                    .into_bytes();
                if union.contains(&rel) {
                    overlap += 1;
                }
            }
        }
    }
    assert_eq!(
        loose, LOOSE_FILES,
        "散文件合计漂移（E-0130 登记 {LOOSE_FILES}）——语料目录内容已变，走 E-0130 重登记"
    );
    assert_eq!(
        overlap, LOOSE_OVERLAP,
        "散文件与档内 union 同名路径数漂移（E-0130 登记 {LOOSE_OVERLAP}）"
    );

    eprintln!(
        "语料基线口径锁通过：身份 7 件全等；union={UNION_NAMES} 胜出={WINNER_TOTAL}\
         （Patch {0}/Local {1}/X {2}/war3 {3}）exact={MATCH_EXACT} grace={MATCH_GRACE}；\
         未命名存量 {UNNAMED_PER_ARCHIVE}×4；散文件 {LOOSE_FILES}（重叠 {LOOSE_OVERLAP}）",
        WINNER_DIST[0].1, WINNER_DIST[1].1, WINNER_DIST[2].1, WINNER_DIST[3].1
    );
}
