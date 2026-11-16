//! E-0229 消费注记六 消费测试：doo 放置记录→实体实例快照（实体实例化窗）。
//!
//! 预期权威 = `docs/evidence/e0229.md` 勘误三（读体 FUN_6f7567e0/写体
//! FUN_6f75b530 记录序镜像）+ 消费注记五①/六（六图头对位与步长算术钉值）。
//! 语料：testdata 生效链（造物/装饰族带）+ 六图 war3map.doo（档哈希锚=
//! `evidence/summaries/e0212-mapfmt.txt`）+ DotA w3b/w3d。
//!
//! 验收红线（任务边界）：放置实例=具名字段快照审计面（增补十三 事实E-2），
//! **零行为**——无移动/寻路/攻击/动画/AI/碰撞断言；生命%=放置档静态字段
//! 非运行期生命变更面；不接入 TickRuntime。

use std::collections::BTreeSet;
use std::path::Path;
use std::sync::atomic::{AtomicU32, Ordering};

use war3::entity_store::{DooFamilyBands, EntityStore, PlacementDomains};
use war3::mapload::{
    self, parse_doo_file, DooFile, DooHeader, DooParseError, DooPlacement, DooRecord, DooRowArea,
    MapArchive,
};
use war3::mpq::{Archive, CryptTable};
use war3::objdata::{parse_object_file_auto, W3uFile, W3uMod, W3uRecord};
use war3::objdb::{EffectChain, UnitObjDb};
use war3::world_entities::{
    DooDefinitionRef, DooFamily, EntitySource, PlacementError, PlacementFields,
    PLACEMENT_FIELD_NAMING, PLACEMENT_PENDING_FIELDS, PLACEMENT_SOURCE_FILE,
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

/// 合成 doo 档（单记录；v7 42B 面——行区=1B 生命、无条目表）。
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
            placement: DooPlacement {
                x: 0.0,
                y: 0.0,
                z: 0.0,
                rotation: 0.0,
                scale_x: 0.0,
                scale_y: 0.0,
                scale_z: 0.0,
            },
            flags: 0,
            row: DooRowArea {
                life_percent: 0x64,
                entry_table: None,
            },
            tail_word: 0,
        }],
        tail_region: war3::mapload::DooTailRegion {
            version_slot: 0,
            entry_count: 0,
            entries: Box::from([]),
        },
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
        // 步长 oracle：16+count×stride+8==size（六图恒等式——语料行区条目数
        // 全 0，变长步行退化为定长；独立于步行器的算术校验）。
        let stride = mapload::doo_record_stride(*version).expect("v7/v8 语料步长");
        assert_eq!(
            16 + count * stride + 8,
            *size,
            "{disp}: 精确 EOF（头+记录区+尾段）"
        );
        // 尾段结构化（事实D-2 段头 {版本槽=0, 条目数=0}→恰 8B）。
        assert_eq!(doo.tail_region.version_slot, 0, "{disp}: 尾段版本槽");
        assert_eq!(doo.tail_region.entry_count, 0, "{disp}: 尾段条目数");
        assert!(doo.tail_region.entries.is_empty(), "{disp}: 尾段零条目");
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
fn v7_record_named_pins() {
    // BootyBay rec0（探针与六图算术互证；字段具名=增补十三 事实E-2）。
    let doo = map_doo("roc-melee-2p-BootyBay");
    let r = &doo.records[0];
    assert_eq!(r.type_id, *b"LTlt");
    assert_eq!(r.variant, 4);
    assert_eq!(
        r.placement.as_raw(),
        [-9088.0, -4160.0, 292.625, 4.7123895, 1.0470535, 1.0470535, 1.0470535]
    );
    assert_eq!(
        r.placement.rotation, 4.7123895,
        "3π/2（270° 编辑器默认）主导位形"
    );
    assert_eq!(r.flags, 0x02);
    assert_eq!(r.row.life_percent, 0x64, "v7 行区 1B=生命值 100%");
    assert!(r.row.entry_table.is_none(), "v7 版本门不读条目表（7>7 假）");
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
    assert_eq!(
        r.placement.as_raw(),
        [-3008.0, 256.0, 1024.0, 4.7123895, 1.1, 1.1, 1.1]
    );
    assert_eq!(r.row.life_percent, 0x64);
    assert!(r.row.entry_table.is_none());
    assert_eq!(r.tail_word, 0x104);
}

#[test]
fn v8_record_named_pins() {
    // LostTemple rec0：v8 行区变长退化形=9B（life 0x64+条目表 id=−1/count=0——
    // 事实C-2「语料条目数全 0」特例，消费注记六「9B 步长」的结构定谳形）。
    let doo = map_doo("tft-melee-4p-LostTemple");
    let r = &doo.records[0];
    assert_eq!(r.type_id, *b"WTst");
    assert_eq!(r.variant, 8);
    assert_eq!(
        r.placement.as_raw(),
        [7680.0, -7360.0, 120.375, 4.7123895, 0.96512955, 0.96512955, 0.96512955]
    );
    assert_eq!(r.flags, 0x02);
    assert_eq!(r.row.life_percent, 0x64);
    let table = r.row.entry_table.as_ref().expect("v8 版本门读条目表");
    assert_eq!(table.id, u32::MAX, "条目表 id=读体预置 −1");
    assert!(table.entries.is_empty(), "语料条目数全 0");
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
            // 具名字段快照=记录投影（PlacementFields::from 同构）。
            assert_eq!(**fields, PlacementFields::from(&doo.records[0]));
            assert_eq!(fields.variant, 4);
            assert_eq!(fields.flags, 0x02);
            assert_eq!(
                fields.placement.as_raw(),
                [-9088.0, -4160.0, 292.625, 4.7123895, 1.0470535, 1.0470535, 1.0470535]
            );
            assert_eq!(fields.row.life_percent, 0x64);
            assert!(fields.row.entry_table.is_none());
            assert_eq!(fields.tail_word, 0);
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
    // 记录区截断（变长步行）：v7 最小记录 42B；64B 缓冲在记录 1 处截断
    // （记录 0 恰用满 16+42=58B，记录 1 需 58+36=94B 定长前缀）。
    let mut buf = vec![0u8; 64];
    buf[..4].copy_from_slice(b"W3do");
    buf[4..8].copy_from_slice(&7u32.to_le_bytes());
    buf[12..16].copy_from_slice(&100u32.to_le_bytes());
    assert_eq!(
        parse_doo_file(&buf),
        Err(DooParseError::TruncatedRecord {
            index: 1,
            need: 58 + 36,
            have: 64
        })
    );
    // 头解析（勘误对位）与语料步长门。
    assert_eq!(parse_doo(&buf[0..16]).unwrap().count, 100);
    assert_eq!(doo_record_stride(7), Some(42));
    assert_eq!(doo_record_stride(8), Some(50));
    assert_eq!(doo_record_stride(6), None);
    // 尾段截断：单记录 v7 恰 58B 后无尾段头。
    let mut buf = vec![0u8; 58];
    buf[..4].copy_from_slice(b"W3do");
    buf[4..8].copy_from_slice(&7u32.to_le_bytes());
    buf[12..16].copy_from_slice(&1u32.to_le_bytes());
    assert_eq!(
        parse_doo_file(&buf),
        Err(DooParseError::TruncatedTail {
            need: 58 + 8,
            have: 58
        })
    );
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

    // 未决面清单（剩余语义空洞——模块常量纪律）与具名锚表（已名/未决两清单）。
    assert_eq!(PLACEMENT_PENDING_FIELDS.len(), 5);
    assert!(PLACEMENT_PENDING_FIELDS.iter().all(|f| f.contains('=')));
    assert_eq!(PLACEMENT_FIELD_NAMING.len(), 10);
    assert!(PLACEMENT_FIELD_NAMING.iter().all(|f| f.contains('=')));
}

// ---------------------------------------------------------------------------
// ⑧ v8 行区条目表转录向量（合成；语料零样本=落地形态沿留，仅锁伪码转录形状）
// ---------------------------------------------------------------------------

/// v8 行区条目表字节序锁（事实C-2 读体 FUN_6f7571c0 转录：v>6 1B 生命→
/// v>7 {id u32, count u32, count×{n u32, n×(u32,u32)}}——FUN_6f04d460×2+
/// 逐条目 FUN_6f04d460+FUN_6f04d490×2）。语料 v8 条目数全 0=落地形态沿留
/// （增补十三未决面），合成向量只验证「读体伪码→字节布局」的转录一致性。
#[test]
fn v8_row_entry_table_transcription_vector() {
    let mut buf = Vec::new();
    buf.extend_from_slice(b"W3do");
    buf.extend_from_slice(&8u32.to_le_bytes()); // version=8（v>7 门开）
    buf.extend_from_slice(&11u32.to_le_bytes()); // sub_format
    buf.extend_from_slice(&1u32.to_le_bytes()); // count
                                                // 记录 0：type+variant+七浮点+flags+行区{1B+条目表}+tail_word。
    buf.extend_from_slice(b"LTlt");
    buf.extend_from_slice(&0u32.to_le_bytes());
    for f in [1.0f32, 2.0, 3.0, 0.5, 1.0, 1.0, 1.0] {
        buf.extend_from_slice(&f.to_le_bytes());
    }
    buf.push(0x02); // flags
    buf.push(0x64); // 行区：生命值 100%
    buf.extend_from_slice(&u32::MAX.to_le_bytes()); // 条目表 id=−1（读体预置）
    buf.extend_from_slice(&1u32.to_le_bytes()); // 条目数=1
    buf.extend_from_slice(&1u32.to_le_bytes()); // 条目 n=1
    buf.extend_from_slice(&1u32.to_le_bytes()); // 对 (1,2)
    buf.extend_from_slice(&2u32.to_le_bytes());
    buf.extend_from_slice(&7u32.to_le_bytes()); // tail_word（记录序号）
                                                // 尾段：段头 {版本槽 0, 条目数 0}。
    buf.extend_from_slice(&0u32.to_le_bytes());
    buf.extend_from_slice(&0u32.to_le_bytes());

    let file = parse_doo_file(&buf).expect("合成 v8 条目表档解析");
    let table = file.records[0]
        .row
        .entry_table
        .as_ref()
        .expect("v8 条目表在档");
    assert_eq!(table.id, u32::MAX);
    assert_eq!(table.entries.len(), 1);
    assert_eq!(table.entries[0].n, 1);
    assert_eq!(table.entries[0].pairs.as_ref(), &[(1u32, 2u32)][..]);
    assert_eq!(file.records[0].row.life_percent, 0x64);
    assert_eq!(file.records[0].tail_word, 7);
    assert_eq!(file.tail_region.entry_count, 0);
}

// ---------------------------------------------------------------------------
// ⑨ 六图具名字段值域对拍（摘要=`evidence/summaries/e0229-doo-corpus-vtdoo.txt`
//    值域普查为权威预期——变体/旋转/缩放/生命/记录序号五面聚合 oracle）
// ---------------------------------------------------------------------------

/// (disp, 缩放域下界, 上界, 记录序号上界)——值域=摘要普查行（float4 min/max、
/// tails min/max）。
const SIX_DOMAINS: &[(&str, f32, f32, u32)] = &[
    ("roc-melee-2p-BootyBay", 0.8, 1.2, 2015),
    ("roc-melee-8p-Battleground", 0.8, 1.2, 6871),
    ("roc-campaign-Human01", 0.727722, 1.35, 2373),
    ("tft-melee-4p-LostTemple", 0.8, 1.2, 5284),
    ("tft-melee-6p-GnollWood", 0.8, 1.2, 5976),
    ("custom-DotA683d", 0.75, 1.2051, 5784),
];

#[test]
fn six_map_named_field_domain_audit() {
    const TAU: f32 = std::f32::consts::TAU;
    for (disp, scale_lo, scale_hi, tail_max) in SIX_DOMAINS {
        let doo = map_doo(disp);
        let mut rotations = (f32::INFINITY, f32::NEG_INFINITY);
        let mut scales = (f32::INFINITY, f32::NEG_INFINITY);
        let mut tails: BTreeSet<u32> = BTreeSet::new();
        for r in &doo.records {
            // 旋转角：语料值域 [0,2π)（引擎 random 回卷+度→弧度归一）。
            rotations.0 = rotations.0.min(r.placement.rotation);
            rotations.1 = rotations.1.max(r.placement.rotation);
            // 缩放：per-type 区间钳制——语料域[下界,上界]（摘要 float4 行）。
            scales.0 = scales.0.min(r.placement.scale_x);
            scales.1 = scales.1.max(r.placement.scale_x);
            // 记录序号：唯一 id（语料 uniq=count）。
            assert!(
                tails.insert(r.tail_word),
                "{disp}: tail_word 重复 {:#x}",
                r.tail_word
            );
            // 变体：语料 0..9（per-type 上限列未装载=沿留，值域不作上限断言面）。
            assert!(r.variant < 10, "{disp}: variant={} 越语料普查域", r.variant);
            // 旗标：语料值域 {0,2,3,4,6}⊂位0..2（高位零）。
            assert_eq!(r.flags & !0x07, 0, "{disp}: flags={:#x} 高位非零", r.flags);
            // 生命值：造物 {0,100}+装饰哨兵 0xff。
            assert!(
                matches!(r.row.life_percent, 0x00 | 0x64 | 0xff),
                "{disp}: life={:#x} 越语料域",
                r.row.life_percent
            );
            match (&r.row.entry_table, doo.header.version) {
                (None, 7) => {}
                (Some(t), 8) => {
                    assert_eq!(t.id, u32::MAX, "{disp}: v8 条目表 id");
                    assert!(
                        t.entries.is_empty(),
                        "{disp}: v8 条目数>0 越语料普查（落地形态沿留）"
                    );
                }
                other => panic!("{disp}: 行区/版本不配 {other:?}"),
            }
        }
        assert!(
            rotations.0 >= 0.0 && rotations.1 < TAU,
            "{disp}: 旋转域 [{},{}] ⊄ [0,2π)",
            rotations.0,
            rotations.1
        );
        assert!(
            (scales.0 - scale_lo).abs() < 1e-3 && (scale_hi - scales.1).abs() < 1e-3,
            "{disp}: 缩放域 [{},{}] ≠ 摘要 [{},{}]",
            scales.0,
            scales.1,
            scale_lo,
            scale_hi
        );
        assert_eq!(tails.len(), doo.header.count as usize, "{disp}: uniq=count");
        assert_eq!(*tails.iter().min().unwrap(), 0, "{disp}: 序号下界 0");
        assert_eq!(
            *tails.iter().max().unwrap(),
            *tail_max,
            "{disp}: 序号上界钉值"
        );
    }
}
