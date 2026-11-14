//! E-0229 消费注记六 消费测试：doo 放置记录→实体实例快照（实体实例化窗）。
//!
//! 预期权威 = `docs/evidence/e0229.md` 勘误三（读体 FUN_6f7567e0/写体
//! FUN_6f75b530 记录序镜像）+ 消费注记五①/六（六图头对位与步长算术钉值）。
//! 语料：testdata 生效链（造物/装饰族带）+ 六图 war3map.doo（档哈希锚=
//! `evidence/summaries/e0212-mapfmt.txt`）+ DotA w3b/w3d。
//!
//! 验收红线（任务边界）：放置实例=raw 快照审计面，**零行为**——无移动/
//! 寻路/攻击/动画/AI/碰撞/生命值断言；不接入 TickRuntime。

#[path = "../src/entity_store.rs"]
mod entity_store;
#[path = "../src/world_entities.rs"]
mod world_entities;

use std::path::Path;
use std::sync::atomic::{AtomicU32, Ordering};

use entity_store::{DooFamilyBands, EntityStore, PlacementDomains};
use war3::mapload::{
    self, parse_doo_file, DooFile, DooHeader, DooParseError, DooRecord, MapArchive,
};
use war3::mpq::{Archive, CryptTable};
use war3::objdata::{parse_object_file_auto, W3uFile, W3uMod, W3uRecord};
use war3::objdb::{EffectChain, UnitObjDb};
use world_entities::{
    DooDefinitionRef, DooFamily, EntitySource, PlacementError, PlacementFields,
    PLACEMENT_PENDING_FIELDS, PLACEMENT_SOURCE_FILE,
};

const CORPUS: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../testdata/WarcraftIIIFrozenThrone"
);

/// 六图容器源（对齐 mapload_e0212 SAMPLES 前 5+DotA 磁盘直读）。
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

// These tests run in parallel.  A fixed temp path lets one test truncate or
// remove another test's container while MapArchive is still opening it,
// producing an intermittent UnexpectedEof.  Keep the source label for
// diagnostics, but make every materialized container path unique.
static TEMP_SEQ: AtomicU32 = AtomicU32::new(0);

fn container_bytes(mpq_name: &str, inner: &str) -> Vec<u8> {
    let p = Path::new(CORPUS).join(mpq_name);
    assert!(p.exists(), "缺基准语料 {mpq_name}");
    let mut archive = Archive::open(&p).expect("mpq 打开");
    let crypt = CryptTable::new();
    archive.read_file(&crypt, inner.as_bytes()).expect("提取")
}

/// 六图 war3map.doo（容器字节→MapArchive→按名读取→parse_doo_file）。
fn map_doo(disp: &str) -> DooFile {
    let blob = match MAPS.iter().find(|m| m.0 == disp) {
        Some(&(_, mpq, inner)) => container_bytes(mpq, inner),
        None => std::fs::read(Path::new(CORPUS).join("../DotA v6.83d.w3x"))
            .unwrap_or_else(|e| panic!("{disp} 读取失败: {e}")),
    };
    let seq = TEMP_SEQ.fetch_add(1, Ordering::Relaxed);
    let tmp = std::env::temp_dir().join(format!("world_entities_doo_e0229_{disp}_{seq}.tmp"));
    std::fs::write(&tmp, &blob).expect("临时容器写盘");
    let mut map = MapArchive::open(&tmp).expect("打开");
    let _ = std::fs::remove_file(&tmp);
    let bytes = map.read(b"war3map.doo").expect("doo 在档");
    parse_doo_file(&bytes).expect("doo 解析")
}

fn open_db() -> UnitObjDb {
    let mut chain = EffectChain::open(Path::new(CORPUS)).expect("生效链打开");
    UnitObjDb::load(&mut chain).expect("单位/物品族装载")
}

fn open_families() -> DooFamilyBands {
    let mut chain = EffectChain::open(Path::new(CORPUS)).expect("生效链打开");
    DooFamilyBands::load(&mut chain).expect("族带装载")
}

/// DotA 对象档（w3b/w3d——双假设裁决；缺席 None）。
fn dota_object_file(ext: &str) -> Option<W3uFile> {
    let blob = std::fs::read(Path::new(CORPUS).join("../DotA v6.83d.w3x")).expect("DotA 读取");
    let seq = TEMP_SEQ.fetch_add(1, Ordering::Relaxed);
    let tmp = std::env::temp_dir().join(format!("world_entities_doo_e0229_dota_{ext}_{seq}.tmp"));
    std::fs::write(&tmp, &blob).expect("临时容器写盘");
    let mut map = MapArchive::open(&tmp).expect("打开 DotA");
    let _ = std::fs::remove_file(&tmp);
    let name = format!("war3map.{ext}");
    let bytes = map.read(name.as_bytes()).ok()?;
    Some(
        parse_object_file_auto(&bytes)
            .expect("DotA 对象档解析")
            .file,
    )
}

fn cc(s: &str) -> u32 {
    let b = s.as_bytes();
    assert_eq!(b.len(), 4);
    u32::from_le_bytes([b[0], b[1], b[2], b[3]])
}

fn rec(obj: &str, second: &str, mods: Vec<W3uMod>) -> W3uRecord {
    W3uRecord {
        obj_id: cc(obj),
        level: cc(second),
        mods,
    }
}

/// 合成 doo 档（单记录；v7 42B 面）。
fn synth_doo(type_id: &[u8; 4]) -> DooFile {
    DooFile {
        header: DooHeader {
            version: 7,
            sub_format: 9,
            count: 1,
        },
        records: vec![DooRecord {
            type_id: *type_id,
            variant: 0,
            floats: [0.0; 7],
            flags: 0,
            row_area: Box::from(&[0x64][..]),
            tail_word: 0,
        }],
        tail: Box::from(&[0u8; 8][..]),
    }
}

// ---------------------------------------------------------------------------
// ① 六图头与布局钉值（勘误三头对位 + 步长算术 + 尾区形状）
// ---------------------------------------------------------------------------

/// (disp, version, sub_format, count, size, first_4cc)——count/size 钉值=
/// e0229 消费注记六（BootyBay/Human01/LostTemple 三图与注记五① 互证）。
const SIX_PIN: &[(&str, u32, u32, usize, usize, &[u8; 4])] = &[
    ("roc-melee-2p-BootyBay", 7, 9, 2011, 84486, b"LTlt"),
    ("roc-melee-8p-Battleground", 7, 9, 4766, 200196, b"WTtw"),
    ("roc-campaign-Human01", 7, 9, 2372, 99648, b"LTlt"),
    ("tft-melee-4p-LostTemple", 8, 11, 4896, 244824, b"WTst"),
    ("tft-melee-6p-GnollWood", 8, 11, 5596, 279824, b"LTlt"),
    ("custom-DotA683d", 7, 11, 5198, 218340, b"ATtr"),
];

#[test]
fn six_map_doo_header_and_layout_pins() {
    for (disp, version, sub, count, size, first4) in SIX_PIN {
        let doo = map_doo(disp);
        assert_eq!(
            (
                doo.header.version,
                doo.header.sub_format,
                doo.header.count as usize
            ),
            (*version, *sub, *count),
            "{disp}: doo 头（@4 version/@8 子格式/@12 条目数——勘误三对位）"
        );
        assert_eq!(doo.records.len(), *count, "{disp}: 记录数");
        assert_eq!(&doo.records[0].type_id, *first4, "{disp}: 首记录 4CC@16");
        // 步长与精确 EOF：16+count×stride+8（六图恒等式——尾区 8B）。
        let stride = mapload::doo_record_stride(*version).expect("v7/v8 步长");
        assert_eq!(
            doo.tail.len(),
            *size - 16 - count * stride,
            "{disp}: 尾区=尺寸−头−记录区"
        );
        assert_eq!(doo.tail.as_ref(), &[0u8; 8][..], "{disp}: 尾区 8B 全零");
        // 全量记录 4CC 可打印（步长正确性的机械 oracle——错位步长即碎字节）。
        for (i, r) in doo.records.iter().enumerate() {
            assert!(
                r.type_id.iter().all(|&b| b.is_ascii_graphic()),
                "{disp}: 记录 {i} 4CC 非可打印 {:?}（步长假设被证伪）",
                r.type_id
            );
        }
    }
}

// ---------------------------------------------------------------------------
// ② v7/v8 记录 raw 钉值（读体逐读序位：u32×2+7f+1B+行区+u32）
// ---------------------------------------------------------------------------

#[test]
fn v7_record_raw_pins() {
    // BootyBay rec0（探针与六图算术互证；raw 透出零语义断言）。
    let doo = map_doo("roc-melee-2p-BootyBay");
    let r = &doo.records[0];
    assert_eq!(r.type_id, *b"LTlt");
    assert_eq!(r.variant, 4);
    assert_eq!(
        r.floats,
        [-9088.0, -4160.0, 292.625, 4.7123895, 1.0470535, 1.0470535, 1.0470535]
    );
    assert_eq!(r.flags, 0x02);
    assert_eq!(r.row_area.as_ref(), &[0x64][..], "v7 行区 1B");
    assert_eq!(r.tail_word, 0);
    // rec1：尾 u32 非零样本（v>3 段存在性）。
    let r = &doo.records[1];
    assert_eq!(r.type_id, *b"LTlt");
    assert_eq!(r.variant, 6);
    assert_eq!(r.tail_word, 0x5aa);
    // DotA rec0（v7/子格式 11——子格式与 version 非绑定）。
    let doo = map_doo("custom-DotA683d");
    let r = &doo.records[0];
    assert_eq!((doo.header.version, doo.header.sub_format), (7, 11));
    assert_eq!(r.type_id, *b"ATtr");
    assert_eq!(r.variant, 2);
    assert_eq!(r.floats, [-3008.0, 256.0, 1024.0, 4.7123895, 1.1, 1.1, 1.1]);
    assert_eq!(r.row_area.as_ref(), &[0x64][..]);
    assert_eq!(r.tail_word, 0x104);
}

#[test]
fn v8_record_raw_pins() {
    // LostTemple rec0：v8 行区 9B（0x64+ff×4+00×4——vt+0x60 区 raw）。
    let doo = map_doo("tft-melee-4p-LostTemple");
    let r = &doo.records[0];
    assert_eq!(r.type_id, *b"WTst");
    assert_eq!(r.variant, 8);
    assert_eq!(
        r.floats,
        [7680.0, -7360.0, 120.375, 4.7123895, 0.96512955, 0.96512955, 0.96512955]
    );
    assert_eq!(r.flags, 0x02);
    assert_eq!(
        r.row_area.as_ref(),
        &[0x64, 0xff, 0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00][..],
        "v8 行区 9B"
    );
    assert_eq!(r.tail_word, 0x8c4);
    // GnollWood rec0（v8 第二图）。
    let doo = map_doo("tft-melee-6p-GnollWood");
    let r = &doo.records[0];
    assert_eq!(r.type_id, *b"LTlt");
    assert_eq!(r.variant, 3);
    assert_eq!(r.tail_word, 0xb45);
}

// ---------------------------------------------------------------------------
// ③ 放置实例化：族带通道（Booty Bay=零对象档会话；造物+装饰双族）
// ---------------------------------------------------------------------------

#[test]
fn placement_family_channel_booty_bay() {
    let db = open_db();
    let families = open_families();
    let doo = map_doo("roc-melee-2p-BootyBay");
    let mut store = EntityStore::new();
    let domains = PlacementDomains {
        db: &db,
        families: &families,
        w3b: None,
        w3d: None,
    };

    // rec0 LTlt=造物族带行（语料族普查：Booty Bay 1411 造物+600 装饰+0 未解）。
    let id = store
        .instantiate_placement(&domains, &doo, 0)
        .expect("LTlt 放置实例化");
    assert_eq!(id.get(), 0);
    let inst = store.entity(id).unwrap();
    assert_eq!(inst.obj_id, *b"LTlt");
    assert_eq!(inst.source_file(), PLACEMENT_SOURCE_FILE);
    assert!(inst.map_source().is_none(), "放置路径无对象表来源");
    match &inst.source {
        EntitySource::Doo {
            definition,
            record_index,
            fields,
        } => {
            assert_eq!(
                *definition,
                DooDefinitionRef::FamilyBand(DooFamily::Destructable)
            );
            assert_eq!(*record_index, 0);
            // 原始字段快照=记录 raw（PlacementFields::from 同构）。
            assert_eq!(**fields, PlacementFields::from(&doo.records[0]));
            assert_eq!(fields.variant, 4);
            assert_eq!(fields.flags, 0x02);
        }
        other => panic!("Doo 来源期望，实得 {other:?}"),
    }
    // 零字段模板：字段查询恒 None；unresolved 空（未决面在 PLACEMENT_PENDING）。
    assert!(store.field(id, cc("uhpm")).is_none());
    assert!(inst.unresolved.is_empty());
    assert_eq!(store.template_count(), 1);

    // 装饰族：Booty Bay 首个装饰记录（普查 600 条）。
    let idx = doo
        .records
        .iter()
        .position(|r| families.resolve(&r.type_id) == Some(DooFamily::Doodad))
        .expect("Booty Bay 应有装饰记录");
    let id2 = store
        .instantiate_placement(&domains, &doo, idx)
        .expect("装饰放置实例化");
    match &store.entity(id2).unwrap().source {
        EntitySource::Doo { definition, .. } => {
            assert_eq!(*definition, DooDefinitionRef::FamilyBand(DooFamily::Doodad));
        }
        other => panic!("Doo 来源期望，实得 {other:?}"),
    }
    // 同对象两实例共享零字段模板；不同对象新模板。
    assert_eq!(store.template_count(), 2);
    assert_eq!(store.len(), 2);
    assert_eq!(store.by_object(b"LTlt"), [id].as_slice());
}

// ---------------------------------------------------------------------------
// ④ 放置实例化：地图对象档通道（DotA 自定义 D 族类型=w3d 双表命中）
// ---------------------------------------------------------------------------

#[test]
fn placement_map_object_channel_dota() {
    let db = open_db();
    let families = open_families();
    let doo = map_doo("custom-DotA683d");
    let w3b = dota_object_file("w3b");
    let w3d = dota_object_file("w3d");
    assert!(
        w3b.is_some() && w3d.is_some(),
        "DotA w3b/w3d 在档（e0229 对拍）"
    );

    // 族带普查钉值（语料算术：3871/1061/266——D 族=标准带未解）。
    let (mut nd, mut ndd, mut nn) = (0usize, 0usize, 0usize);
    for r in &doo.records {
        match families.resolve(&r.type_id) {
            Some(DooFamily::Destructable) => nd += 1,
            Some(DooFamily::Doodad) => ndd += 1,
            None => nn += 1,
        }
    }
    assert_eq!((nd, ndd, nn), (3871, 1061, 266));

    // 首个 D 族记录 → 定义门走 w3b/w3d 通道（w3b 先查；D 族=装饰自定义）。
    let idx = doo
        .records
        .iter()
        .position(|r| families.resolve(&r.type_id).is_none())
        .expect("DotA 应有 D 族记录");
    let obj = doo.records[idx].type_id;
    let mut store = EntityStore::new();
    let domains = PlacementDomains {
        db: &db,
        families: &families,
        w3b: w3b.as_ref(),
        w3d: w3d.as_ref(),
    };
    let id = store
        .instantiate_placement(&domains, &doo, idx)
        .expect("D 族放置经地图对象档定义");
    match &store.entity(id).unwrap().source {
        EntitySource::Doo { definition, .. } => match definition {
            DooDefinitionRef::MapObject { ext, record } => {
                assert_eq!(*ext, ".w3d", "D 族=装饰自定义（DotA w3d 修改表）");
                // 事实X-1：修改表 +4 键命中、base=+0。
                let w3d_file = w3d.as_ref().unwrap();
                assert_eq!(
                    w3d_file.custom[record.record_index].level.to_le_bytes(),
                    obj
                );
            }
            other => panic!("MapObject 期望，实得 {other:?}"),
        },
        other => panic!("Doo 来源期望，实得 {other:?}"),
    }
    assert_eq!(store.entity(id).unwrap().obj_id, obj);
}

// ---------------------------------------------------------------------------
// ⑤ 两段门失败面（结构化；不猜测回退）
// ---------------------------------------------------------------------------

#[test]
fn placement_gates_structured_errors() {
    let db = open_db();
    let families = open_families();
    let mut store = EntityStore::new();

    // 来源门：记录区外下标。
    let doo = synth_doo(b"LTlt");
    let domains = PlacementDomains {
        db: &db,
        families: &families,
        w3b: None,
        w3d: None,
    };
    let err = store
        .instantiate_placement(&domains, &doo, 1)
        .expect_err("下标越界应拒");
    assert_eq!(
        err,
        PlacementError::NoPlacementRecord { index: 1, count: 1 }
    );
    assert_eq!(err.reason(), "放置记录不存在（来源门）");
    assert!(store.is_empty(), "拒绝路径零登记");

    // 定义门：族带与对象档全缺（合成 XXXX 类型+空对象档）。
    let doo = synth_doo(b"XXXX");
    let err = store
        .instantiate_placement(&domains, &doo, 0)
        .expect_err("未知类型应拒");
    match err {
        PlacementError::UnknownObject { id, ref missing } => {
            assert_eq!(id, *b"XXXX");
            assert_eq!(
                missing,
                &[
                    "Units\\DestructableData",
                    "Doodads\\Doodads",
                    "war3map.w3b",
                    "war3map.w3d",
                ]
            );
        }
        other => panic!("UnknownObject 期望，实得 {other:?}"),
    }
    assert_eq!(err.reason(), "类型定义域全缺（定义门）");

    // 定义门·w3d 通道正例：合成装饰自定义（AOob→dZ99，基=装饰带行）。
    let w3d = W3uFile {
        version: 1,
        original: vec![],
        custom: vec![rec("AOob", "dZ99", vec![])],
    };
    let domains = PlacementDomains {
        db: &db,
        families: &families,
        w3b: None,
        w3d: Some(&w3d),
    };
    let doo = synth_doo(b"dZ99");
    let id = store
        .instantiate_placement(&domains, &doo, 0)
        .expect("自定义类型经 w3d 定义");
    match &store.entity(id).unwrap().source {
        EntitySource::Doo { definition, .. } => match definition {
            DooDefinitionRef::MapObject { ext, record } => {
                assert_eq!(*ext, ".w3d");
                assert_eq!(record.table, war3::objdb::ModTable::Custom);
                assert_eq!(
                    record.base_id, *b"AOob",
                    "修改表 +4 键命中、base=+0（事实X-1）"
                );
                assert_eq!(record.record_index, 0);
            }
            other => panic!("MapObject 期望，实得 {other:?}"),
        },
        other => panic!("Doo 来源期望，实得 {other:?}"),
    }
}

// ---------------------------------------------------------------------------
// ⑥ doo 解析错误面（版本门/tag 门/记录区界）
// ---------------------------------------------------------------------------

#[test]
fn doo_parse_error_face() {
    use war3::mapload::{doo_record_stride, parse_doo};

    // 头不足。
    assert_eq!(
        parse_doo_file(b"W3do\x07"),
        Err(DooParseError::TruncatedHeader)
    );
    // tag 门。
    let mut buf = vec![0u8; 64];
    buf[..4].copy_from_slice(b"W3dx");
    assert_eq!(parse_doo_file(&buf), Err(DooParseError::BadMagic));
    // 版本门：v6/v9（<16B 头已覆盖者用 64B 缓冲）。
    for ver in [6u32, 9] {
        let mut buf = vec![0u8; 64];
        buf[..4].copy_from_slice(b"W3do");
        buf[4..8].copy_from_slice(&ver.to_le_bytes());
        assert_eq!(
            parse_doo_file(&buf),
            Err(DooParseError::UnsupportedVersion(ver)),
            "v{ver} 不在语料门 {{7,8}}"
        );
    }
    // 记录区越界：count=100 但缓冲不足。
    let mut buf = vec![0u8; 64];
    buf[..4].copy_from_slice(b"W3do");
    buf[4..8].copy_from_slice(&7u32.to_le_bytes());
    buf[12..16].copy_from_slice(&100u32.to_le_bytes());
    assert_eq!(
        parse_doo_file(&buf),
        Err(DooParseError::RecordsOutOfRange {
            need: 16 + 100 * 42,
            have: 64
        })
    );
    // 头解析（勘误对位）与步长门。
    assert_eq!(parse_doo(&buf[0..16]).unwrap().count, 100);
    assert_eq!(doo_record_stride(7), Some(42));
    assert_eq!(doo_record_stride(8), Some(50));
    assert_eq!(doo_record_stride(6), None);
}

// ---------------------------------------------------------------------------
// ⑦ 双路径共存与稳定查询面（同一仓；GameTick 前置只读 API）
// ---------------------------------------------------------------------------

#[test]
fn two_paths_coexist_and_query_face() {
    let db = open_db();
    let families = open_families();

    // w3u 路径（合成档：hfoo 原版表）。
    let map = W3uFile {
        version: 1,
        original: vec![rec("hfoo", "\0\0\0\0", vec![])],
        custom: vec![],
    };
    // doo 路径（合成：LTlt 族带行）。
    let doo = synth_doo(b"LTlt");
    let domains = PlacementDomains {
        db: &db,
        families: &families,
        w3b: None,
        w3d: None,
    };
    let mut store = EntityStore::new();
    let a = store
        .instantiate(&db, &map, b"hfoo", &[cc("uhpm")])
        .expect("w3u 路径");
    let b = store
        .instantiate_placement(&domains, &doo, 0)
        .expect("doo 路径");
    let c = store
        .instantiate_placement(&domains, &doo, 0)
        .expect("doo 路径二次（同记录同对象）");
    assert_eq!((a.get(), b.get(), c.get()), (0, 1, 2), "ID 单调连续");

    // 来源分流：w3u=对象表；doo=放置。
    assert_eq!(store.entity(a).unwrap().source_file(), ".w3u");
    assert_eq!(store.entity(b).unwrap().source_file(), "war3map.doo");
    assert!(store.entity(a).unwrap().placement_fields().is_none());
    assert!(store.entity(b).unwrap().placement_fields().is_some());

    // 模板签名分流：hfoo×{uhpm} 一模板；LTlt×{} 一模板（两实例共享）。
    assert_eq!(
        store.entity(b).unwrap().template_id,
        store.entity(c).unwrap().template_id
    );
    assert_eq!(store.template_count(), 2);

    // 反查与迭代。
    assert_eq!(store.by_object(b"hfoo"), [a].as_slice());
    assert_eq!(store.by_object(b"LTlt"), [b, c].as_slice());
    assert_eq!(store.len(), 3);
    let ids: Vec<_> = store.entities().map(|e| e.entity_id).collect();
    assert_eq!(ids, vec![a, b, c]);

    // 未决面清单（放置 raw 语义空洞——模块常量纪律）。
    assert_eq!(PLACEMENT_PENDING_FIELDS.len(), 5);
    assert!(PLACEMENT_PENDING_FIELDS.iter().all(|f| f.contains('=')));
}
