//! E-0093 证据检查：Storm 查档/查文件核心产品化（E-0048 转录）。
//!
//! 期望值来源：docs/evidence/e0048.md + evidence/summaries/e0048-storm-path-match.txt
//! （断言 93/93：批 G 探查环手解循环体、批 H HashString 负证据、批 I/J ret1/ret0、
//! 批 D/E/F 本地盘）与 docs/EVIDENCE.md E-0006 真档登记锚。
//! 合成用例按批 G 语义直接构造 hash 表；真档锚取 E-0006 登记值。
//! 语料缺失=红不跳过。

use std::path::Path;
use war3::mpq::lookup::{
    block_access_rejected, local_basename_path, lookup, probe, query_exists, resolve_local,
    LocaleKey, Node, Outcome, ProbeHit, LAST_ERROR_BLOCK_REJECTED, LAST_ERROR_FILE_NOT_FOUND,
    LOCAL_CHECK_BASENAME, LOCAL_CHECK_RELATIVE, QUERY_FLAG_STREAM,
};
use war3::mpq::{
    crypt::CryptTable, Archive, BlockEntry, HashEntry, HASH_ENTRY_DELETED, HASH_ENTRY_FREE,
};

const WAR3_MPQ: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../testdata/WarcraftIIIFrozenThrone/war3.mpq"
);

const TOC: &[u8] = b"UI\\FrameDef\\FrameDef.toc";

/// 合成表：n 槽全 free。
fn free_table(n: usize) -> Vec<HashEntry> {
    vec![
        HashEntry {
            name1: 0,
            name2: 0,
            locale_platform: 0,
            block_index: HASH_ENTRY_FREE
        };
        n
    ]
}

/// 在指定槽放置名字匹配条目（name1/type1、name2/type2，locale_platform 自定）。
fn put_entry(
    crypt: &CryptTable,
    table: &mut [HashEntry],
    slot: usize,
    name: &[u8],
    locale_platform: u32,
    block_index: u32,
) {
    table[slot] = HashEntry {
        name1: crypt.hash_string(name, 1),
        name2: crypt.hash_string(name, 2),
        locale_platform,
        block_index,
    };
}

/// 批 H 负证据：HashString 折叠仅 toupper，无 '/'↔'\\' 分隔符折叠。
#[test]
fn hash_string_folds_case_only() {
    let c = CryptTable::new();
    for t in 0..3u8 {
        assert_eq!(
            c.hash_string(b"abc", t),
            c.hash_string(b"ABC", t),
            "type{} 未折叠大小写",
            t
        );
        assert_ne!(
            c.hash_string(b"a/b", t),
            c.hash_string(b"a\\b", t),
            "type{} 出现分隔符折叠（批 H 负证据被违反）",
            t
        );
    }
}

/// locale_platform dword 布局：低 16 位 locale、+0xa 平台字节。
#[test]
fn locale_key_entry_word_layout() {
    let k = LocaleKey::from_entry_word(0x0001_0404);
    assert_eq!(k.locale, 0x404);
    assert_eq!(k.platform, 1);
    assert_eq!(
        LocaleKey::NEUTRAL,
        LocaleKey {
            locale: 0,
            platform: 0
        }
    );
}

/// 批 G：严格命中立即返回，且早于它出现的宽限候选不生效（020a0e 直接出口）。
#[test]
fn strict_return_beats_earlier_grace_candidate() {
    let c = CryptTable::new();
    let name = b"Strict\\Beats.txt";
    let mut t = free_table(16);
    let start = (c.hash_string(name, 0) & 0xf) as usize;
    // A：locale 0 + platform 0 → 对查询 (0x404,1) 只够宽限（locale==0 短路）。
    put_entry(&c, &mut t, start, name, 0, 100);
    // B：紧邻探查环下一槽（空槽会终止探查，批 G），locale/platform 全等 → 严格。
    let b = (start + 1) & 0xf;
    put_entry(&c, &mut t, b, name, 0x404 | (1 << 16), 200);

    let key = LocaleKey {
        locale: 0x404,
        platform: 1,
    };
    assert_eq!(
        probe(&c, &t, name, key),
        Some(ProbeHit::Exact(b)),
        "严格命中未被立即返回"
    );
    // 同一表对全零键查询：A 即严格（0==0 && 0==0）。
    assert_eq!(
        probe(&c, &t, name, LocaleKey::NEUTRAL),
        Some(ProbeHit::Exact(start))
    );
}

/// 批 G：宽限候选「后者覆盖前者」（0209e8 mov edi,ecx 无条件覆盖）。
#[test]
fn grace_later_candidate_overrides_earlier() {
    let c = CryptTable::new();
    let name = b"Grace\\Override.txt";
    let mut t = free_table(16);
    let start = (c.hash_string(name, 0) & 0xf) as usize;
    // locale 0x404 匹配、platform 0 → 仅宽限；候选须连续在环上（空槽终止探查）。
    put_entry(&c, &mut t, start, name, 0x404, 100);
    let b = (start + 1) & 0xf;
    put_entry(&c, &mut t, b, name, 0x404, 200);
    let key = LocaleKey {
        locale: 0x404,
        platform: 2,
    };
    assert_eq!(probe(&c, &t, name, key), Some(ProbeHit::Grace(b)));
}

/// 批 G 宽限链：locale==0 通配但 platform 需 0 或全等；两条皆不满足则不记候选。
#[test]
fn grace_locale_zero_wildcard_needs_platform_match() {
    let c = CryptTable::new();
    let name = b"Wild\\Card.txt";
    let mut t = free_table(16);
    let start = (c.hash_string(name, 0) & 0xf) as usize;
    put_entry(&c, &mut t, start, name, 7 << 16, 100); // locale 0、platform 7
    let key = LocaleKey {
        locale: 0x404,
        platform: 1,
    };
    assert_eq!(
        probe(&c, &t, name, key),
        None,
        "locale==0 但 platform 既非 0 也非查询值 → 不得记候选"
    );
    let key2 = LocaleKey {
        locale: 0x404,
        platform: 7,
    };
    assert_eq!(probe(&c, &t, name, key2), Some(ProbeHit::Grace(start)));
}

/// 批 G：删除槽（0xFFFFFFFE）继续探查且永不参与匹配（0209bf..0209c3）。
#[test]
fn deleted_slot_skipped_not_candidate() {
    let c = CryptTable::new();
    let name = b"Deleted\\Gone.txt";
    let mut t = free_table(16);
    let start = (c.hash_string(name, 0) & 0xf) as usize;
    put_entry(&c, &mut t, start, name, 0, HASH_ENTRY_DELETED);
    assert_eq!(
        probe(&c, &t, name, LocaleKey::NEUTRAL),
        None,
        "删除槽不得作为候选"
    );
    // 删除槽后的真条目仍可命中。
    let next = (start + 1) & 0xf;
    put_entry(&c, &mut t, next, name, 0, 42);
    assert_eq!(
        probe(&c, &t, name, LocaleKey::NEUTRAL),
        Some(ProbeHit::Exact(next))
    );
}

/// 批 G：遇空槽退出——空槽之后的匹配条目不可达（0209fd..020a09）。
#[test]
fn free_slot_terminates_probe() {
    let c = CryptTable::new();
    let name = b"Free\\Stops.txt";
    let mut t = free_table(16);
    let start = (c.hash_string(name, 0) & 0xf) as usize;
    // start 放一个名字不匹配的非空条目，start+1 空槽，start+2 放严格匹配。
    t[start] = HashEntry {
        name1: 0xdead_0001,
        name2: 0xbeef_0002,
        locale_platform: 0,
        block_index: 1,
    };
    let hit = (start + 2) & 0xf;
    put_entry(&c, &mut t, hit, name, 0, 300);
    assert_eq!(
        probe(&c, &t, name, LocaleKey::NEUTRAL),
        None,
        "空槽必须终止探查"
    );
}

/// 批 G：环满回起点——无候选返回哨兵（None）；有候选返回候选。
#[test]
fn ring_full_returns_candidate_or_miss() {
    let c = CryptTable::new();
    let name = b"Ring\\Full.txt";
    let other = b"Other\\Name.txt";
    let mut t = free_table(4);
    // 全部非空且无名字匹配 → 环满 → None。
    for slot in 0..4 {
        put_entry(&c, &mut t, slot, other, 0, slot as u32 + 1);
    }
    assert_eq!(probe(&c, &t, name, LocaleKey::NEUTRAL), None);
    // start 为宽限候选、其余非匹配非空 → 环满返回候选。
    let mut t2 = free_table(4);
    let start = (c.hash_string(name, 0) & 0x3) as usize;
    put_entry(&c, &mut t2, start, name, 0x404, 9);
    for slot in 0..4 {
        if slot != start {
            put_entry(&c, &mut t2, slot, other, 0, slot as u32 + 1);
        }
    }
    let key = LocaleKey {
        locale: 0x404,
        platform: 5,
    };
    assert_eq!(probe(&c, &t2, name, key), Some(ProbeHit::Grace(start)));
}

/// 批 I：block 门——bit31 跳检；flags bit2 × 0x1FF00 → 拒收。
/// 真档锚（E-0006 登记）：block_table[0].flags=0x30200（拒收）、
/// FrameDef.toc 0x8000_0200（bit31 跳过）。
#[test]
fn block_gate_matches_evidence() {
    assert!(
        block_access_rejected(QUERY_FLAG_STREAM, 0x0003_0200),
        "bit2×0x200 须拒收"
    );
    assert!(!block_access_rejected(0, 0x0003_0200), "无 bit2 不拒收");
    assert!(
        !block_access_rejected(QUERY_FLAG_STREAM, 0x8000_0200),
        "bit31 跳过全部检查"
    );
    assert!(!block_access_rejected(QUERY_FLAG_STREAM, 0x8000_0000));
    assert!(!block_access_rejected(QUERY_FLAG_STREAM, 0));
}

/// 批 D/E/F：flags&3==0 不做本地检查；命中=存在且非目录。
#[test]
fn local_disk_flags_and_directory_gate() {
    let base = std::env::temp_dir().join(format!("war3_e0093_local_{}", std::process::id()));
    let gamedir = base.join("gamedir\\");
    std::fs::create_dir_all(gamedir.join("sub")).expect("建临时目录");
    std::fs::write(gamedir.join("plain.txt"), b"x").expect("写临时文件");
    std::fs::create_dir_all(gamedir.join("adir")).expect("建目录占名");

    let name = b"plain.txt";
    // flags&3==0：文件在也 miss。
    assert_eq!(resolve_local(name, 0, gamedir.to_str().unwrap()), None);
    // bit0 相对形：命中；缺失 miss；目录占名 miss（非目录门）。
    let hit = resolve_local(name, LOCAL_CHECK_RELATIVE, gamedir.to_str().unwrap());
    assert!(hit.is_some(), "存在的相对名须命中");
    assert_eq!(
        resolve_local(
            b"missing.txt",
            LOCAL_CHECK_RELATIVE,
            gamedir.to_str().unwrap()
        ),
        None
    );
    assert_eq!(
        resolve_local(b"adir", LOCAL_CHECK_RELATIVE, gamedir.to_str().unwrap()),
        None,
        "目录须被 shr4/not/and1 归一化判 miss"
    );
    // 相对子路径：gamedir+整名。
    assert!(resolve_local(
        b"sub\\deep.txt",
        LOCAL_CHECK_RELATIVE,
        gamedir.to_str().unwrap()
    )
    .is_none());
    std::fs::write(gamedir.join("sub\\deep.txt"), b"x").expect("写嵌套文件");
    assert!(resolve_local(
        b"sub\\deep.txt",
        LOCAL_CHECK_RELATIVE,
        gamedir.to_str().unwrap()
    )
    .is_some());

    // bit1 basename 形：取 strrchr '\\' 之后。
    let gd = gamedir.to_str().unwrap().to_string();
    assert_eq!(
        local_basename_path("X:\\whatever\\plain.txt", &gd),
        format!("{}plain.txt", gd)
    );
    assert!(resolve_local(b"X:\\whatever\\plain.txt", LOCAL_CHECK_BASENAME, &gd).is_some());
    // bit0 绝对形（含 ":\\"）原样检查。
    let abs = std::path::absolute(gamedir.join("plain.txt")).unwrap();
    let abs = abs.to_str().unwrap().to_string();
    assert!(resolve_local(abs.as_bytes(), LOCAL_CHECK_RELATIVE, &gd).is_some());
    // 首字节 '\\'：绝对形原样 → 根路径无此文件 → miss。
    assert_eq!(
        resolve_local(b"\\plain.txt", LOCAL_CHECK_RELATIVE, &gd),
        None
    );
    // bit1 先于 bit0（批 E 门序）：两位置位时 basename 路先命中。
    assert!(resolve_local(name, LOCAL_CHECK_BASENAME | LOCAL_CHECK_RELATIVE, &gd).is_some());

    let _ = std::fs::remove_dir_all(&base);
}

/// 真档：E-0006 登记锚（slot 0x1fac / block 7156）+ 与旧 find 逐名一致；
/// 严格命中即 Exact。
#[test]
fn war3_mpq_probe_matches_registered_anchors() {
    let path = Path::new(WAR3_MPQ);
    assert!(
        path.exists(),
        "缺基准语料 war3.mpq（scripts/fetch-testdata.sh）"
    );
    let c = CryptTable::new();
    let arch = Archive::open(path).expect("归档打开失败");

    let hit = arch
        .lookup_slot(&c, TOC, LocaleKey::NEUTRAL)
        .expect("FrameDef.toc 探查未命中");
    assert_eq!(hit, ProbeHit::Exact(0x1fac), "slot 锚与 E-0006 登记不符");
    assert_eq!(
        arch.hash_table[hit.slot()].block_index,
        7156,
        "block 锚与 E-0006 登记不符"
    );

    // 其余三档：与 locale 中性 find 同槽（严格命中路径覆盖真档数据）。
    let names: [&[u8]; 3] = [
        b"UI\\FrameDef\\DateStrings.fdf",
        b"UI\\FrameDef\\GlobalStrings.fdf",
        b"UI\\FrameDef\\Glue\\DialogWar3.fdf",
    ];
    for name in names {
        let legacy = arch.find(&c, name).map(|(s, _)| s);
        let p = arch
            .lookup_slot(&c, name, LocaleKey::NEUTRAL)
            .map(|h| h.slot());
        assert_eq!(
            p,
            legacy,
            "{} 探查与 find 不一致",
            String::from_utf8_lossy(name)
        );
        assert!(p.is_some(), "{} 未命中", String::from_utf8_lossy(name));
    }
}

/// 真档：hash 表全分类（16384 槽 = free + deleted + 实体）+ locale 分层计数。
/// E-0006 锚：实体+删除=10684。
#[test]
fn war3_mpq_hash_table_classification() {
    let path = Path::new(WAR3_MPQ);
    assert!(path.exists(), "缺基准语料 war3.mpq");
    let arch = Archive::open(path).expect("归档打开失败");
    let t = &arch.hash_table;
    assert_eq!(t.len(), 16384);
    assert!(
        t.len().is_power_of_two(),
        "容量须 2 的幂（[hdr+0x18] dec 得掩码）"
    );

    let free = t
        .iter()
        .filter(|e| e.block_index == HASH_ENTRY_FREE)
        .count();
    let deleted = t
        .iter()
        .filter(|e| e.block_index == HASH_ENTRY_DELETED)
        .count();
    let used = t
        .iter()
        .filter(|e| e.block_index != HASH_ENTRY_FREE && e.block_index != HASH_ENTRY_DELETED)
        .count();
    assert_eq!(free + deleted + used, 16384);
    assert_eq!(
        free + deleted,
        16384 - 10684,
        "实体+删除槽与 E-0006 登记 10684 不符"
    );

    // locale 分层：严格可行（lp==0）/ 仅宽限（locale==0 且 platform!=0）/
    // 域外（locale!=0）。
    let strict_ok = used_locale_count(t, |lp| lp == 0);
    let grace_only = used_locale_count(t, |lp| lp & 0xffff == 0 && (lp >> 16) & 0xff != 0);
    let foreign = used_locale_count(t, |lp| lp & 0xffff != 0);
    assert_eq!(strict_ok + grace_only + foreign, used, "locale 分层不完备");
    println!(
        "e0093 语料分层：strict_ok={} grace_only={} foreign={} free={} deleted={}",
        strict_ok, grace_only, foreign, free, deleted
    );
    // 基准档为 en-US 纯净语料：域外条目为 0（zh-CN 本地化条目不在此档）。
    assert_eq!(foreign, 0, "语料出现非零 locale 条目，分层锚失真");
}

fn used_locale_count(t: &[HashEntry], f: impl Fn(u32) -> bool) -> usize {
    t.iter()
        .filter(|e| e.block_index != HASH_ENTRY_FREE && e.block_index != HASH_ENTRY_DELETED)
        .filter(|e| f(e.locale_platform))
        .count()
}

/// 0x1f850 编排：前缀拼（+0x154）、skip（+0x258）、本地盘门（+0x114）、
/// block 门（0x3ee）、链尽（SetLastError 2）。
#[test]
fn lookup_orchestration_chain_semantics() {
    let path = Path::new(WAR3_MPQ);
    assert!(path.exists(), "缺基准语料 war3.mpq");
    let c = CryptTable::new();
    let mut arch = Archive::open(path).expect("归档打开失败");

    // ① 前缀拼：prefix="UI\\FrameDef" + name="FrameDef.toc" → 命中真档条目。
    let node = Node {
        volume: Some(war3::mpq::lookup::Volume {
            archive: &arch,
            local_fallback_blocked: false,
        }),
        prefix: Some(b"UI\\FrameDef"),
        skip: false,
    };
    let nodes = [node];
    let out = lookup(&nodes, None, b"FrameDef.toc", 0, LocaleKey::NEUTRAL, "", &c);
    assert_eq!(
        out,
        Outcome::Archive {
            node: 0,
            slot: 0x1fac,
            block_index: 7156
        },
        "前缀拼命中路径不符"
    );
    // 288 形：同链存在性查询。
    assert!(query_exists(
        &nodes,
        b"FrameDef.toc",
        0,
        LocaleKey::NEUTRAL,
        "",
        &c
    ));
    assert!(!query_exists(
        &nodes,
        b"FrameDef\\Missing.toc",
        0,
        LocaleKey::NEUTRAL,
        "",
        &c
    ));

    // ② start=Some(1) 越过唯一节点 → 链尽 miss（「自指定档案起查」）。
    let out = lookup(
        &nodes,
        Some(1),
        b"FrameDef.toc",
        0,
        LocaleKey::NEUTRAL,
        "",
        &c,
    );
    assert_eq!(
        out,
        Outcome::Miss {
            last_error: LAST_ERROR_FILE_NOT_FOUND
        }
    );

    // ③ skip 节点（+0x258>0）整节点跳过后命中第二节点。
    let n0 = Node {
        volume: Some(war3::mpq::lookup::Volume {
            archive: &arch,
            local_fallback_blocked: false,
        }),
        prefix: None,
        skip: true,
    };
    let n1 = Node {
        volume: Some(war3::mpq::lookup::Volume {
            archive: &arch,
            local_fallback_blocked: false,
        }),
        prefix: Some(b"UI\\FrameDef"),
        skip: false,
    };
    let out = lookup(
        &[n0, n1],
        None,
        b"FrameDef.toc",
        0,
        LocaleKey::NEUTRAL,
        "",
        &c,
    );
    assert_eq!(
        out,
        Outcome::Archive {
            node: 1,
            slot: 0x1fac,
            block_index: 7156
        }
    );

    // ④ block 门 0x3ee：合成表指向 bit31 清零且 0x200 置位的 block。
    arch.hash_table = vec![HashEntry {
        name1: c.hash_string(b"Gate\\File.txt", 1),
        name2: c.hash_string(b"Gate\\File.txt", 2),
        locale_platform: 0,
        block_index: 0,
    }];
    arch.block_table = vec![BlockEntry {
        offset: 0,
        disk_size: 0,
        real_size: 0,
        flags: 0x0003_0200,
    }];
    let gate_node = Node {
        volume: Some(war3::mpq::lookup::Volume {
            archive: &arch,
            local_fallback_blocked: true,
        }),
        prefix: None,
        skip: false,
    };
    let gate_chain = [gate_node];
    let out = lookup(
        &gate_chain,
        None,
        b"Gate\\File.txt",
        QUERY_FLAG_STREAM,
        LocaleKey::NEUTRAL,
        "",
        &c,
    );
    assert_eq!(
        out,
        Outcome::Miss {
            last_error: LAST_ERROR_BLOCK_REJECTED
        },
        "bit2×0x200 须整链终止并报 0x3ee"
    );
    let out = lookup(
        &gate_chain,
        None,
        b"Gate\\File.txt",
        0,
        LocaleKey::NEUTRAL,
        "",
        &c,
    );
    assert_eq!(
        out,
        Outcome::Archive {
            node: 0,
            slot: 0,
            block_index: 0
        },
        "无 bit2 时同一 block 须命中"
    );
}

/// 本地盘门与 MPQ 探查的先后（批 D：本地盘先于探查）+ +0x114 禁本地盘。
#[test]
fn local_gate_precedes_probe_and_blocked_flag() {
    let path = Path::new(WAR3_MPQ);
    assert!(path.exists(), "缺基准语料 war3.mpq");
    let c = CryptTable::new();
    let arch = Archive::open(path).expect("归档打开失败");

    let base = std::env::temp_dir().join(format!("war3_e0093_gate_{}", std::process::id()));
    let gamedir = base.join("gd\\");
    std::fs::create_dir_all(&gamedir).expect("建临时目录");
    let gd = gamedir.to_str().unwrap().to_string();
    // 档内不存在的名字，落一个本地盘同名文件。
    let name = b"zz_e0093_local_only.fdf";
    std::fs::write(gamedir.join("zz_e0093_local_only.fdf"), b"x").expect("写临时文件");

    let mk = |blocked: bool| Node {
        volume: Some(war3::mpq::lookup::Volume {
            archive: &arch,
            local_fallback_blocked: blocked,
        }),
        prefix: None,
        skip: false,
    };
    let flags3 = LOCAL_CHECK_RELATIVE | LOCAL_CHECK_BASENAME;
    // 本地盘先命中 → Local。
    let out = lookup(
        &[mk(false)],
        None,
        name,
        flags3,
        LocaleKey::NEUTRAL,
        &gd,
        &c,
    );
    assert!(
        matches!(out, Outcome::Local { .. }),
        "本地盘命中须先于 MPQ 探查"
    );
    // +0x114 非零 → 本地盘门跳过 → 链尽 miss(2)。
    let out = lookup(&[mk(true)], None, name, flags3, LocaleKey::NEUTRAL, &gd, &c);
    assert_eq!(
        out,
        Outcome::Miss {
            last_error: LAST_ERROR_FILE_NOT_FOUND
        }
    );
    // flags&3==0 → 本地盘门关（文件在也 miss）。
    let out = lookup(&[mk(false)], None, name, 0, LocaleKey::NEUTRAL, &gd, &c);
    assert_eq!(
        out,
        Outcome::Miss {
            last_error: LAST_ERROR_FILE_NOT_FOUND
        }
    );

    let _ = std::fs::remove_dir_all(&base);
}
