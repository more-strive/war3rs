//! E-0241 消费测试：war3mapUnits.doo 正式解析器 × 五图闭合账本 oracle。
//!
//! 预期权威 = `evidence/summaries/parallel-ev-unitdoo-20261116-unitsledger.txt`
//! §二账本（五图 ver/sub/count/size/表填充度/kinds/尾 id uniq）+ §一布局
//! 契约；逐记录钉值（off/len/row/flags/floats 分布）取自登记探针 v2
//! `evidence/parsers/parallel-ev-unitdoo-20261116_walk.py` 本窗复跑输出
//! （断言 20/20）。门序原文=raw e0229o/e0229x（本窗复核）。
//!
//! 红线：解析器完成≠单位初始化完成——本测试零实例化、零装载接线；
//! 附加段字段一律 raw 断言（语义未证=e0241 未决②）。

use std::collections::{BTreeMap, HashSet};
use std::path::Path;
use std::sync::atomic::{AtomicU32, Ordering};

use war3::mapload::{
    base_record_len, parse_units_doo_file, MapArchive, UnitsDooError, UnitsKindPayload,
};
use war3::mpq::{Archive, CryptTable};

const CORPUS: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../testdata/WarcraftIIIFrozenThrone"
);

/// 五图容器源（对齐账本行序；DotA 缺档不入）。
const MAPS: &[(&str, &str, &str)] = &[
    ("roc-melee-2p-BootyBay", "war3.mpq", "(2)BootyBay.w3m"),
    (
        "roc-melee-8p-Battleground",
        "war3.mpq",
        "(8)Battleground.w3m",
    ),
    (
        "roc-campaign-Human01",
        "war3.mpq",
        "Maps\\Campaign\\Human01.w3m",
    ),
    ("tft-melee-4p-LostTemple", "War3x.mpq", "(4)LostTemple.w3x"),
    ("tft-melee-6p-GnollWood", "War3x.mpq", "(6)GnollWood.w3x"),
];

/// 五图账本行（§二：ver/sub/count/size/表填充度 ga组/ga条/tb/tc/kd/kinds
/// 分布/flags 分布/尾 id 域；row 分布=探针复跑全值）。
struct Ledger {
    disp: &'static str,
    version: u32,
    sub: u32,
    count: usize,
    size: usize,
    ga_groups: usize,
    ga_entries: usize,
    tb: usize,
    tc: usize,
    kd: usize,
    kinds: &'static [(i64, usize)],
    flags: &'static [(u8, usize)],
    rows: &'static [(u8, usize)],
    tail_max: u32,
}

const LEDGER: &[Ledger] = &[
    Ledger {
        disp: "roc-melee-2p-BootyBay",
        version: 7,
        sub: 9,
        count: 61,
        size: 5947,
        ga_groups: 12,
        ga_entries: 12,
        tb: 0,
        tc: 14,
        kd: 0,
        kinds: &[(-1, 44), (0, 17)],
        flags: &[(2, 61)],
        rows: &[(0, 1), (1, 1), (12, 36), (15, 23)],
        tail_max: 75,
    },
    Ledger {
        disp: "roc-melee-8p-Battleground",
        version: 7,
        sub: 9,
        count: 152,
        size: 15000,
        ga_groups: 48,
        ga_entries: 48,
        tb: 0,
        tc: 20,
        kd: 0,
        kinds: &[(-1, 68), (0, 84)],
        flags: &[(2, 152)],
        rows: &[
            (0, 1),
            (1, 1),
            (2, 1),
            (3, 1),
            (4, 1),
            (5, 1),
            (6, 1),
            (7, 1),
            (12, 124),
            (15, 20),
        ],
        tail_max: 151,
    },
    Ledger {
        disp: "roc-campaign-Human01",
        version: 7,
        sub: 9,
        count: 161,
        size: 15183,
        ga_groups: 4,
        ga_entries: 3,
        tb: 0,
        tc: 10,
        kd: 0,
        kinds: &[(-1, 72), (0, 89)],
        flags: &[(2, 157), (3, 4)],
        rows: &[
            (0, 8),
            (1, 7),
            (2, 28),
            (3, 1),
            (8, 16),
            (9, 12),
            (12, 7),
            (15, 82),
        ],
        tail_max: 168,
    },
    Ledger {
        disp: "tft-melee-4p-LostTemple",
        version: 8,
        sub: 11,
        count: 113,
        size: 12919,
        ga_groups: 36,
        ga_entries: 36,
        tb: 0,
        tc: 0,
        kd: 0,
        kinds: &[(-1, 18), (0, 95)],
        flags: &[(2, 113)],
        rows: &[(0, 1), (1, 1), (2, 1), (3, 1), (12, 92), (15, 17)],
        tail_max: 133,
    },
    Ledger {
        disp: "tft-melee-6p-GnollWood",
        version: 8,
        sub: 11,
        count: 144,
        size: 16096,
        ga_groups: 46,
        ga_entries: 46,
        tb: 0,
        tc: 0,
        kd: 2,
        kinds: &[(-1, 118), (0, 25), (2, 1)],
        flags: &[(2, 144)],
        rows: &[
            (0, 1),
            (1, 1),
            (2, 1),
            (3, 1),
            (4, 1),
            (5, 1),
            (12, 98),
            (15, 40),
        ],
        tail_max: 148,
    },
];

/// 临时容器路径并发安全（沿 world_entities_doo_e0229 配方）。
static TEMP_SEQ: AtomicU32 = AtomicU32::new(0);

/// 容器字节→临时盘→MapArchive→按名读取 war3mapUnits.doo。
fn units_doo_bytes(disp: &str) -> Vec<u8> {
    let (_, mpq, inner) = MAPS.iter().find(|m| m.0 == disp).expect("五图名");
    let p = Path::new(CORPUS).join(mpq);
    assert!(p.exists(), "缺基准语料 {mpq}");
    let mut archive = Archive::open(&p).expect("mpq 打开");
    let crypt = CryptTable::new();
    let blob = archive.read_file(&crypt, inner.as_bytes()).expect("提取");
    let seq = TEMP_SEQ.fetch_add(1, Ordering::Relaxed);
    let tmp = std::env::temp_dir().join(format!("units_doo_e0241_{disp}_{seq}.tmp"));
    std::fs::write(&tmp, &blob).expect("临时容器写盘");
    let mut map = MapArchive::open(&tmp).expect("打开");
    let _ = std::fs::remove_file(&tmp);
    map.read(b"war3mapUnits.doo")
        .unwrap_or_else(|e| panic!("{disp} war3mapUnits.doo 读取失败: {e}"))
}

fn counter<T: Ord>(vals: impl Iterator<Item = T>) -> BTreeMap<T, usize> {
    let mut m = BTreeMap::new();
    for v in vals {
        *m.entry(v).or_insert(0) += 1;
    }
    m
}

fn kind_key(kind: u32) -> i64 {
    if kind == 0xFFFF_FFFF {
        -1
    } else {
        kind as i64
    }
}

/// 验收 1：五图记录数、偏移、表项、EOF 与账本对照。
#[test]
fn five_maps_ledger_eof() {
    for l in LEDGER {
        let bytes = units_doo_bytes(l.disp);
        assert_eq!(bytes.len(), l.size, "{} 文件长", l.disp);
        let file =
            parse_units_doo_file(&bytes).unwrap_or_else(|e| panic!("{} 解析失败: {e}", l.disp));
        assert_eq!(file.header.version, l.version, "{} version", l.disp);
        assert_eq!(file.header.sub_format, l.sub, "{} sub_format", l.disp);
        assert_eq!(file.records.len(), l.count, "{} 记录数", l.disp);
        // EOF 闭合：首记录 @16、逐记录连续、末记录 end==size。
        assert_eq!(file.records[0].offset, 16, "{} 首记录偏移", l.disp);
        for w in file.records.windows(2) {
            assert_eq!(
                w[0].end(),
                w[1].offset,
                "{} 记录连续性 @{}",
                l.disp,
                w[0].offset
            );
        }
        assert_eq!(
            file.records.last().unwrap().end(),
            l.size,
            "{} 精确 EOF",
            l.disp
        );
        // 尾 id 全图 uniq=count，域 [0, max]（账本 §二）。
        let ids: HashSet<u32> = file.records.iter().map(|r| r.record_id).collect();
        assert_eq!(ids.len(), l.count, "{} 尾 id uniq", l.disp);
        assert_eq!(
            file.records.iter().map(|r| r.record_id).max(),
            Some(l.tail_max),
            "{} 尾 id 上界",
            l.disp
        );
        // 零 0xffffffff 型记录（§三定谳）。
        assert!(
            file.records.iter().all(|r| r.type_id != [0xff; 4]),
            "{} 零空类型记录",
            l.disp
        );
        // 七浮点：单位档 sx=sy=sz 恒 1.0（§一）。
        for r in &file.records {
            assert_eq!(r.placement.scale_x, 1.0, "{} rec@{} sx", l.disp, r.offset);
            assert_eq!(r.placement.scale_y, 1.0, "{} rec@{} sy", l.disp, r.offset);
            assert_eq!(r.placement.scale_z, 1.0, "{} rec@{} sz", l.disp, r.offset);
        }
        // 最小记录长==全零表基长（sub9=91/sub11=107）。
        let base = base_record_len(l.sub).expect("基长");
        assert_eq!(
            file.records.iter().map(|r| r.len).min(),
            Some(base),
            "{} 基长",
            l.disp
        );
        // 表填充度（ga组/ga条/tb/tc/kd）。
        let ga_groups: usize = file
            .records
            .iter()
            .map(|r| r.attachment.table_a.len())
            .sum();
        let ga_entries: usize = file
            .records
            .iter()
            .flat_map(|r| r.attachment.table_a.iter())
            .map(|g| g.pairs.len())
            .sum();
        let tb: usize = file
            .records
            .iter()
            .map(|r| r.attachment.table_b.len())
            .sum();
        let tc: usize = file
            .records
            .iter()
            .map(|r| r.attachment.table_c.len())
            .sum();
        let kd: usize = file
            .records
            .iter()
            .filter(|r| matches!(r.attachment.kind_payload, UnitsKindPayload::ObjectChance(_)))
            .map(|r| match &r.attachment.kind_payload {
                UnitsKindPayload::ObjectChance(p) => p.len(),
                _ => 0,
            })
            .sum();
        assert_eq!(
            (ga_groups, ga_entries, tb, tc, kd),
            (l.ga_groups, l.ga_entries, l.tb, l.tc, l.kd),
            "{} 表填充度",
            l.disp
        );
        // kinds / flags / row_raw 分布（探针复跑全值）。
        let kinds = counter(file.records.iter().map(|r| kind_key(r.attachment.kind)));
        let expect_kinds: BTreeMap<i64, usize> = l.kinds.iter().copied().collect();
        assert_eq!(kinds, expect_kinds, "{} kinds 分布", l.disp);
        let flags = counter(file.records.iter().map(|r| r.flags));
        let expect_flags: BTreeMap<u8, usize> = l.flags.iter().copied().collect();
        assert_eq!(flags, expect_flags, "{} flags 分布", l.disp);
        let rows = counter(file.records.iter().map(|r| r.row_raw));
        let expect_rows: BTreeMap<u8, usize> = l.rows.iter().copied().collect();
        assert_eq!(rows, expect_rows, "{} 行区分布", l.disp);
        // sub11 结构差域：e20/kd3 全记录在档（值域钉值见专项测试）。
        if l.sub > 10 {
            assert!(
                file.records
                    .iter()
                    .all(|r| r.attachment.e20.is_some() && r.attachment.kd3.is_some()),
                "{} sub11 域存在",
                l.disp
            );
        } else {
            assert!(
                file.records
                    .iter()
                    .all(|r| r.attachment.e20.is_none() && r.attachment.kd3.is_none()),
                "{} sub9 域缺席",
                l.disp
            );
        }
    }
}

/// 验收 1 续：逐类型计数 top（账本 §二样例值）。
#[test]
fn five_maps_type_counters() {
    let pins: &[(&str, &[(&str, usize)])] = &[
        (
            "roc-melee-2p-BootyBay",
            &[("nshe", 8), ("ngol", 6), ("nftr", 6)],
        ),
        (
            "roc-melee-8p-Battleground",
            &[("nomg", 20), ("nits", 16), ("ngna", 16)],
        ),
        (
            "roc-campaign-Human01",
            &[("nshe", 14), ("hfoo", 11), ("nban", 11)],
        ),
        (
            "tft-melee-4p-LostTemple",
            &[("nits", 28), ("ngol", 12), ("nanb", 8)],
        ),
        (
            "tft-melee-6p-GnollWood",
            &[("nshe", 20), ("ngns", 20), ("ngst", 12)],
        ),
    ];
    for (disp, expect) in pins {
        let bytes = units_doo_bytes(disp);
        let file = parse_units_doo_file(&bytes).expect("解析");
        let types = counter(file.records.iter().map(|r| r.type_id));
        for (fourcc, n) in *expect {
            assert_eq!(
                types.get(fourcc.as_bytes()),
                Some(n),
                "{disp} 类型 {fourcc} 计数"
            );
        }
    }
}

/// 验收 1 续：BootyBay 逐记录钉值（rec0 基线/变长记录/kind0 载荷）。
#[test]
fn booty_bay_record_pins() {
    let bytes = units_doo_bytes("roc-melee-2p-BootyBay");
    let file = parse_units_doo_file(&bytes).expect("解析");
    let r0 = &file.records[0];
    assert_eq!(r0.type_id, *b"sloc");
    assert_eq!(r0.offset, 16);
    assert_eq!(r0.len, 91);
    assert_eq!(r0.variant, 0);
    assert_eq!(r0.flags, 2);
    assert_eq!(r0.row_raw, 0);
    assert_eq!(r0.placement.x, -8384.0);
    assert_eq!(r0.placement.y, 1792.0);
    assert_eq!(r0.placement.z, 543.375);
    assert!((r0.placement.rotation - 4.712_389).abs() < 1e-5, "3π/2");
    assert_eq!(r0.record_id, 1);
    let a0 = &r0.attachment;
    assert_eq!((a0.e0, a0.e4, a0.e8, a0.ec), (0, 0, 0, 0));
    assert_eq!((a0.e34, a0.e38.to_bits(), a0.e10), (0, 0, 0));
    assert_eq!(a0.e7c, [0xFFFF_FFFF, 0xFFFF_FFFF]);
    assert_eq!(a0.kind, 0xFFFF_FFFF);
    assert_eq!(a0.kind_payload, UnitsKindPayload::None);
    assert!(a0.table_a.is_empty() && a0.table_b.is_empty() && a0.table_c.is_empty());
    assert_eq!(file.records[1].type_id, *b"sloc");
    assert_eq!(file.records[1].record_id, 0);
    assert_eq!(file.records[2].type_id, *b"ngad");
    assert_eq!(file.records[2].record_id, 2);
    // 变长记录：rec011 表 A 单组单条（(0x32495959,100)=('YYI2',100)）。
    let r11 = &file.records[11];
    assert_eq!(r11.offset, 1017);
    assert_eq!(r11.len, 103);
    assert_eq!(r11.type_id, *b"ngnb");
    assert_eq!(r11.attachment.table_a.len(), 1);
    assert_eq!(
        r11.attachment.table_a[0].pairs.as_ref(),
        &[(0x3249_5959, 100)]
    );
    assert_eq!(r11.attachment.kind_payload, UnitsKindPayload::None);
    // rec012 kind=0 载荷 dword=1（语料值域 {0,1}）。
    let r12 = &file.records[12];
    assert_eq!(r12.offset, 1120);
    assert_eq!(r12.len, 95);
    assert_eq!(r12.attachment.kind, 0);
    assert_eq!(r12.attachment.kind_payload, UnitsKindPayload::Dword(1));
    // 末记录 off/len/EOF。
    let last = file.records.last().unwrap();
    assert_eq!((last.offset, last.len), (5852, 95));
    assert_eq!(last.type_id, *b"nftr");
    assert_eq!(last.end(), 5947);
}

/// 验收 1 续：Battleground 首记录 raw 域（文件字节面=预置值族）。
#[test]
fn battleground_raw_fields() {
    let bytes = units_doo_bytes("roc-melee-8p-Battleground");
    let file = parse_units_doo_file(&bytes).expect("解析");
    let r0 = &file.records[0];
    assert_eq!(r0.type_id, *b"sloc");
    assert_eq!(r0.placement.x, -4160.0);
    assert_eq!(r0.placement.y, -5760.0);
    assert_eq!(r0.placement.z, 195.0);
    let a0 = &r0.attachment;
    assert_eq!((a0.e8, a0.ec), (0xFFFF_FFFF, 0xFFFF_FFFF));
    assert_eq!(a0.e38, -1.0);
    assert_eq!(a0.e10, 1);
    assert_eq!(r0.record_id, 0);
    // kind0 载荷 dword 值域 {0,1}（账本 §二）。
    for r in &file.records {
        if let UnitsKindPayload::Dword(v) = r.attachment.kind_payload {
            assert!(v == 0 || v == 1, "kind0 载荷值域 @{}", r.offset);
        }
    }
    // 末记录 off/len/EOF。
    let last = file.records.last().unwrap();
    assert_eq!((last.offset, last.len), (14897, 103));
    assert_eq!(last.type_id, *b"nomg");
    assert_eq!(last.end(), 15000);
}

/// 验收 1 续：Human01——flags=3 支、表 A 空组（ga组4>ga条3）、行区分布。
#[test]
fn human01_flags_and_empty_group() {
    let bytes = units_doo_bytes("roc-campaign-Human01");
    let file = parse_units_doo_file(&bytes).expect("解析");
    assert_eq!(
        counter(file.records.iter().map(|r| r.flags)),
        BTreeMap::from([(2, 157), (3, 4)]),
        "flags 分布"
    );
    // 表 A：4 组 3 条 ⇒ 恰一空组（两层表空组语义钉值）。
    let groups: Vec<&_> = file
        .records
        .iter()
        .flat_map(|r| r.attachment.table_a.iter())
        .collect();
    assert_eq!(groups.len(), 4);
    let empty = groups.iter().filter(|g| g.pairs.is_empty()).count();
    assert_eq!(empty, 1, "恰一 n=0 空组");
    assert!(groups.iter().all(|g| g.n as usize == g.pairs.len()));
    // 首记录钉值。
    let r0 = &file.records[0];
    assert_eq!(r0.type_id, *b"sloc");
    assert_eq!(r0.flags, 3);
    assert_eq!(r0.placement.x, 4864.0);
    assert_eq!(r0.placement.y, -4672.0);
    assert_eq!(r0.placement.z, 257.375);
    assert_eq!(r0.record_id, 29);
    assert_eq!(file.records[1].type_id, *b"hfoo");
    assert_eq!(file.records[2].type_id, *b"hfoo");
    let last = file.records.last().unwrap();
    assert_eq!((last.offset, last.len), (15088, 95));
    assert_eq!(last.type_id, *b"ogru");
    assert_eq!(last.end(), 15183);
}

/// 验收 1 续+2：GnollWood sub11 域值 + rec089 非平凡 kind=2 表。
#[test]
fn gnollwood_sub11_and_rec089_kind2() {
    let bytes = units_doo_bytes("tft-melee-6p-GnollWood");
    let file = parse_units_doo_file(&bytes).expect("解析");
    // sub11 结构差域值域：e20=0xffffffff、kd3=(0,0,0) 全记录（探针复跑）。
    for r in &file.records {
        assert_eq!(r.attachment.e20, Some(0xFFFF_FFFF), "e20 @{}", r.offset);
        assert_eq!(r.attachment.kd3, Some([0, 0, 0]), "kd3 @{}", r.offset);
    }
    // rec089：唯一 kind=2 记录（'bDNR'，AUObjectChance 对）。
    let r89 = &file.records[89];
    assert_eq!(r89.offset, 9879);
    assert_eq!(r89.len, 127); // 基长 107+kind2 表头 4+2×8B
    assert_eq!(r89.type_id, *b"bDNR");
    assert_eq!(r89.attachment.kind, 2);
    assert!(r89.attachment.table_a.is_empty());
    assert!(r89.attachment.table_b.is_empty());
    assert!(r89.attachment.table_c.is_empty());
    match &r89.attachment.kind_payload {
        UnitsKindPayload::ObjectChance(pairs) => {
            assert_eq!(
                pairs.as_ref(),
                &[
                    (u32::from_le_bytes(*b"nfoh"), 50),
                    (u32::from_le_bytes(*b"nmoo"), 50),
                ]
            );
        }
        other => panic!("rec089 载荷应为 ObjectChance：{other:?}"),
    }
    // rec088：双组表 A（('YjI3',100)+('YkI1',100)）。
    let r88 = &file.records[88];
    assert_eq!(r88.offset, 9748);
    assert_eq!(r88.len, 131); // 107+2×(4+8)
    assert_eq!(r88.type_id, *b"ngst");
    assert_eq!(r88.attachment.table_a.len(), 2);
    assert_eq!(
        r88.attachment.table_a[0].pairs.as_ref(),
        &[(0x3349_6a59, 100)]
    );
    assert_eq!(
        r88.attachment.table_a[1].pairs.as_ref(),
        &[(0x3149_6b59, 100)]
    );
    // rec091：组对 (0x62657272,100)（LE 读法='rreb'，串域不释义）。
    let r91 = &file.records[91];
    assert_eq!(r91.offset, 10113);
    assert_eq!(r91.len, 119);
    assert_eq!(r91.type_id, *b"ngnw");
    assert_eq!(
        r91.attachment.table_a[0].pairs.as_ref(),
        &[(0x6265_7272, 100)]
    );
    // 首末记录。
    assert_eq!(file.records[0].type_id, *b"sloc");
    assert_eq!(file.records[1].record_id, 0);
    let last = file.records.last().unwrap();
    assert_eq!((last.offset, last.len), (15977, 119));
    assert_eq!(last.type_id, *b"ngnv");
    assert_eq!(last.end(), 16096);
}

/// 验收 1 续：LostTemple（v8/sub11 对照复现图）。
#[test]
fn lost_temple_pins() {
    let bytes = units_doo_bytes("tft-melee-4p-LostTemple");
    let file = parse_units_doo_file(&bytes).expect("解析");
    let r0 = &file.records[0];
    assert_eq!(r0.type_id, *b"sloc");
    assert_eq!(r0.len, 107);
    assert_eq!(r0.placement.x, 1280.0);
    assert_eq!(r0.placement.y, -6848.0);
    assert_eq!(r0.placement.z, 649.625);
    assert_eq!(r0.record_id, 1);
    assert_eq!(file.records[1].type_id, *b"nits");
    assert_eq!(file.records[1].len, 123); // 107+4+2×(4+8)
    assert_eq!(file.records[2].type_id, *b"ngol");
    let last = file.records.last().unwrap();
    assert_eq!((last.offset, last.len), (12796, 123));
    assert_eq!(last.type_id, *b"nits");
    assert_eq!(last.end(), 12919);
}

/// 验收 4：未闭合版本/分支显式拒绝（(7,11) 等零闭合组合不猜）。
#[test]
fn rejects_unclosed_versions_and_magic() {
    let bytes = units_doo_bytes("roc-melee-2p-BootyBay");
    let mut b;
    let patch = |b: &mut Vec<u8>, off: usize, v: u32| {
        b[off..off + 4].copy_from_slice(&v.to_le_bytes());
    };
    b = bytes.clone();
    patch(&mut b, 4, 6); // v6/sub9
    assert_eq!(
        parse_units_doo_file(&b),
        Err(UnitsDooError::UnsupportedVersion {
            version: 6,
            sub_format: 9
        })
    );
    b = bytes.clone();
    patch(&mut b, 8, 10); // v7/sub10
    assert_eq!(
        parse_units_doo_file(&b),
        Err(UnitsDooError::UnsupportedVersion {
            version: 7,
            sub_format: 10
        })
    );
    b = bytes.clone();
    patch(&mut b, 4, 9); // v9/sub9
    assert_eq!(
        parse_units_doo_file(&b),
        Err(UnitsDooError::UnsupportedVersion {
            version: 9,
            sub_format: 9
        })
    );
    let tft = units_doo_bytes("tft-melee-4p-LostTemple");
    let mut b = tft;
    patch(&mut b, 4, 7); // (7,11)：引擎门序可推演但语料零闭合
    assert_eq!(
        parse_units_doo_file(&b),
        Err(UnitsDooError::UnsupportedVersion {
            version: 7,
            sub_format: 11
        })
    );
    // 魔法与头截断。
    let mut bad = bytes.clone();
    bad[0..4].copy_from_slice(b"Xxxx");
    assert_eq!(parse_units_doo_file(&bad), Err(UnitsDooError::BadMagic));
    assert_eq!(
        parse_units_doo_file(&bytes[..15]),
        Err(UnitsDooError::TruncatedHeader)
    );
    assert_eq!(
        parse_units_doo_file(&[]),
        Err(UnitsDooError::TruncatedHeader)
    );
}

/// 验收 3：截断面（头/首记录各段/记录区边界）。
#[test]
fn rejects_truncation() {
    let bytes = units_doo_bytes("roc-melee-2p-BootyBay");
    // 首记录字段布局（sub9）：type@16 var@20 floats@24..52 flags@52 row@53
    // e0@54 e4@55 e8@59 ec@63 groups@67 e34@71 e38@75 e10@79 tb@83 tc@87
    // kind@91 e7c@95 tail@103（rec0 全零表 ⇒ 91B）。
    let cases: &[(usize, usize, usize)] = &[
        (16, 0, 4),    // 记录区零字节：type 即缺
        (52, 0, 1),    // flags 缺
        (58, 0, 4),    // e4 中段
        (70, 0, 4),    // groups 后 e34 缺
        (107, 1, 4),   // rec0 完整、rec1 type 缺
        (5946, 60, 4), // 末记录尾 u32 截 1B
    ];
    for &(cut, index, need) in cases {
        let err = parse_units_doo_file(&bytes[..cut]).expect_err("截断必须拒绝");
        assert_eq!(
            err,
            UnitsDooError::TruncatedRecord {
                index,
                need,
                have: cut
            },
            "cut={cut}"
        );
    }
    // sub11 截断（e20/kd3 段）：LostTemple rec0 kd3 尾段截断。
    let tft = units_doo_bytes("tft-melee-4p-LostTemple");
    assert!(matches!(
        parse_units_doo_file(&tft[..100]),
        Err(UnitsDooError::TruncatedRecord { index: 0, .. })
    ));
}

/// 验收 3：异常计数与长度溢出（顺序消费防预分配/回绕）。
#[test]
fn rejects_absurd_counts_and_overflow() {
    let bytes = units_doo_bytes("roc-melee-2p-BootyBay");
    // 头 count=0xffffffff：顺序消费 61 条后在 index 61 截断。
    let mut b = bytes.clone();
    b[12..16].copy_from_slice(&0xFFFF_FFFFu32.to_le_bytes());
    assert!(matches!(
        parse_units_doo_file(&b),
        Err(UnitsDooError::TruncatedRecord { index: 61, .. })
    ));
    // 表 A groups=0xffffffff（rec0 groups@67）。
    let mut b = bytes.clone();
    b[67..71].copy_from_slice(&0xFFFF_FFFFu32.to_le_bytes());
    assert_eq!(
        parse_units_doo_file(&b),
        Err(UnitsDooError::CountBeyondBuffer {
            index: 0,
            count: 0xFFFF_FFFF,
            item_bytes: 4,
            have: bytes.len() - 71
        })
    );
    // 表 B n=0xffffffff（rec0 tb@83）。
    let mut b = bytes.clone();
    b[83..87].copy_from_slice(&0xFFFF_FFFFu32.to_le_bytes());
    assert!(matches!(
        parse_units_doo_file(&b),
        Err(UnitsDooError::CountBeyondBuffer {
            index: 0,
            item_bytes: 8,
            ..
        })
    ));
    // 表 C n=0x40000000：×12B≈12.9GB 超余量（长度溢出面，u64 乘法不回绕）。
    let mut b = bytes.clone();
    b[87..91].copy_from_slice(&0x4000_0000u32.to_le_bytes());
    assert!(matches!(
        parse_units_doo_file(&b),
        Err(UnitsDooError::CountBeyondBuffer {
            index: 0,
            item_bytes: 12,
            ..
        })
    ));
    // 表 A 组内 n=0xffffffff：Battleground rec011（off=1017）组计数段——
    // 38B 定长前缀+13B（e0/e4/e8/ec）⇒ groups@1068、首组 n@1072。
    let bg = units_doo_bytes("roc-melee-8p-Battleground");
    let mut b = bg;
    b[1072..1076].copy_from_slice(&0xFFFF_FFFFu32.to_le_bytes());
    assert!(matches!(
        parse_units_doo_file(&b),
        Err(UnitsDooError::CountBeyondBuffer {
            index: 11,
            item_bytes: 8,
            ..
        })
    ));
}

/// 验收 3：记录区后残余字节（units 无尾段——EOF 不闭合即拒）。
#[test]
fn rejects_trailing_bytes() {
    let bytes = units_doo_bytes("roc-melee-2p-BootyBay");
    let mut b = bytes.clone();
    b.push(0);
    assert_eq!(
        parse_units_doo_file(&b),
        Err(UnitsDooError::TrailingBytes {
            records_end: 5947,
            len: 5948
        })
    );
}

/// kind1 臂（语料零样本——臂形=FUN_6f757310 伪码直译 d460×2）合成验证
/// + kind 出四值域拒绝 + count=0 机械面（引擎循环跳过=直接推演，非猜格式）。
#[test]
fn synthetic_kind_arms_and_zero_records() {
    fn rec(kind: u32, payload: &[u8]) -> Vec<u8> {
        let mut r = Vec::new();
        r.extend_from_slice(b"nabc"); // type 4CC
        r.extend_from_slice(&0u32.to_le_bytes()); // variant
        for f in [0.0f32, 0.0, 0.0, 4.712_389, 1.0, 1.0, 1.0] {
            r.extend_from_slice(&f.to_bits().to_le_bytes());
        }
        r.push(2); // flags
        r.push(0); // row_raw
        r.extend_from_slice(&[0; 13]); // e0/e4/e8/ec
        r.extend_from_slice(&0u32.to_le_bytes()); // 表 A groups=0
        r.extend_from_slice(&0u32.to_le_bytes()); // e34
        r.extend_from_slice(&0f32.to_bits().to_le_bytes()); // e38
        r.extend_from_slice(&0u32.to_le_bytes()); // e10
        r.extend_from_slice(&0u32.to_le_bytes()); // 表 B n=0
        r.extend_from_slice(&0u32.to_le_bytes()); // 表 C n=0
        r.extend_from_slice(&kind.to_le_bytes());
        r.extend_from_slice(payload);
        r.extend_from_slice(&0xFFFF_FFFFu32.to_le_bytes()); // e7c 双 dword
        r.extend_from_slice(&0xFFFF_FFFFu32.to_le_bytes());
        r.extend_from_slice(&7u32.to_le_bytes()); // 尾 u32 记录序号
        r
    }
    fn file(body: &[u8]) -> Vec<u8> {
        let mut f = Vec::new();
        f.extend_from_slice(b"W3do");
        f.extend_from_slice(&7u32.to_le_bytes()); // version
        f.extend_from_slice(&9u32.to_le_bytes()); // sub_format
        f.extend_from_slice(&1u32.to_le_bytes()); // count
        f.extend_from_slice(body);
        f
    }
    // kind=1：双 dword 载荷（d460×2 直译；记录长 91+8=99）。
    let body = rec(1, &[0x11, 0x11, 0, 0, 0x22, 0x22, 0, 0]);
    let buf = file(&body);
    let parsed = parse_units_doo_file(&buf).expect("kind1 合成解析");
    assert_eq!(parsed.records.len(), 1);
    let r = &parsed.records[0];
    assert_eq!(r.len, 99);
    assert_eq!(r.end(), buf.len());
    assert_eq!(
        r.attachment.kind_payload,
        UnitsKindPayload::DwordPair([0x1111, 0x2222])
    );
    // kind=3：出四值域（引擎 else 无读静默；探针 ValueError 语义=拒绝）。
    let buf = file(&rec(3, &[]));
    assert_eq!(
        parse_units_doo_file(&buf),
        Err(UnitsDooError::BadKind { index: 0, kind: 3 })
    );
    // count=0：记录循环跳过、无尾段 ⇒ 16B 恰 EOF（引擎门序直接推演）。
    let mut header_only = b"W3do".to_vec();
    header_only.extend_from_slice(&7u32.to_le_bytes());
    header_only.extend_from_slice(&9u32.to_le_bytes());
    header_only.extend_from_slice(&0u32.to_le_bytes());
    let parsed = parse_units_doo_file(&header_only).expect("count=0");
    assert!(parsed.records.is_empty());
}
